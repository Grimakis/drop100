"""Generate a streaming Disk BASIC loader and a build-only disk writer."""
from pathlib import Path
import subprocess
from game import assemble, asm, OUT

# Stock 1984 Disk BASIC vectors from fresh 100 and 102 boots.
vectors = bytes.fromhex('c3 e8 e6 fb c9 00 c9 00 00 c9 00 00 c3 31 14')
hooks = bytes.fromhex("""
87 e4 b3 e4 1c e7 f3 7f 5b e5 9f e6 96 e9 de e4
f3 7f e2 e4 d6 e4 f3 7f f3 7f f3 7f d1 e4 cd e4
da e4 fc e4 bb eb 00 e5 f3 7f f3 7f f3 7f ba e4
f3 7f f3 7f f3 7f f3 7f f3 7f 10 e5 ff e5 76 e6
5c e6 db 08 66 e6 db 08 db 08 db 08 db 08 ed f2
c7 f2 e6 e4 f4 e4 f8 e4 ea e4 ef e4 84 f3 d3 f3
""")

# Each resolved symbol gets one fixup. Leave numeric addresses alone.
def image(origin):
    return assemble(origin, origin + 0xd00, 'entry:')

body, labels, pages = image(0)
assert max(body[i] for i in pages) < 16
assert len(set(pages)) == len(pages)
bases = range(0x8000, 0xe397 - labels['state_end'] + 1, 256)
for base in bases:
    linked = body.copy()
    for i in pages:
        linked[i] += base >> 8
    assert linked == image(base)[0]

print('Checked', len(bases), 'page origins against separate assemblies')

stub, symbols, refs = bytearray(), {}, []
asm.assemble(Path('src/decode.asm').read_text(),stub,symbols,'',refs)
symbols['sums'] = symbols['sumloop'] - 2
assert symbols['sums'] == 14
patches = []
for pos,width,_,name in refs:
    if name in symbols:
        assert width == 2 and pos % 2 == 0, (pos,name)
        patches.append(f'D({pos//2})=T+{symbols[name]}')
    else:
        stub[pos:pos+width] = int(name).to_bytes(width,'little')
# D%(1) is the destination in LXI D.
assert stub[:4]==bytes([0x4f,0x11,0,0])
size = labels['state_end']+255
block = 96
records = (len(body)+block-1)//block
assert records * block <= labels['desired']
assert size % 2 == 0
# Declare every scalar before DIM. Adding one later would shift both arrays.
# The program is already in BASIC memory when the free-space check runs.
# Pack the exact hook bytes and decoder into one quoted tokenized literal.
# A constant bias avoids BASIC and file delimiters.
packed = vectors + hooks + stub
for bias in range(256):
    literal = bytes((v + bias) & 255 for v in packed)
    if not set(literal).intersection([0,10,13,26,34,58,255]):
        break
else:
    raise ValueError("No safe byte bias")
placeholder = "K" * len(literal)
lines = [
    '10 DEFINT A-Z:IF MAXRAM<>58263 OR HIMEM>MAXRAM THEN 500',
    '20 IF FRE(0)<4800 THEN PRINT "DROP NEEDS MORE RAM":END',
    '30 P=0:H=0:I=0:V=0:T=0:W=PEEK(63036):R=PEEK(63035)',
    f'40 S$="{placeholder}"',
    f'50 DIM D({(len(stub)-1)//2}),G({size//2-1}):T=VARPTR(D(0)):P=(VARPTR(G(0))+255)AND -256',
    f'60 FOR I=1 TO {len(literal)}:V=(ASC(MID$(S$,I,1))-{bias})AND 255',
    '70 IF I<16 THEN IF PEEK(I-2571)<>V THEN 500 ELSE 100',
    '80 IF I<112 THEN IF PEEK(I-1334)<>V THEN 500 ELSE 100',
    '90 POKE T+I-112,V',
    '100 NEXT:S$="":H=PEEK(VARPTR(P)+1)',
    '110 '+':'.join(patches),
    '115 OPEN "1:CARGO.DO" FOR INPUT AS 1',
    f'120 FOR I=0 TO {records-1}:LINE INPUT #1,S$:IF LEN(S$)<>192 THEN 510',
    '125 IF T<>VARPTR(D(0)) OR P<>((VARPTR(G(0))+255)AND -256) THEN 510',
    '130 D(1)=P+I*96:CALL T,H,VARPTR(S$):S$="":NEXT',
    '135 CLOSE 1:IF D(7)<>CHECKSUM THEN 510',
    '140 SCREEN 1:WIDTH 80:CALL P',
    '145 IF W=40 THEN WIDTH 40',
    '147 IF R=8 THEN SCREEN 0',
    '150 CLEAR:END',
    '500 PRINT "DROP: CHECK DISK BASIC AND HOOKS":GOTO 150',
    '510 PRINT "CHECK CARGO":GOTO 150',
]
# WRITE.BA runs only in the disposable build machine. No data statements
# or second copy of the encoded game are needed on the player machine.
writer = [
    '10 OPEN "1:CARGO.DO" FOR OUTPUT AS 1',
    f'20 FOR I=1 TO {records}:READ S$:PRINT #1,S$:S$="":NEXT',
    '30 CLOSE 1:PRINT "WRITTEN":END',
]
lo = hi = 0
for i in range(records):
    row = ''
    for j in range(i*block,(i+1)*block):
        v = body[j] if j<len(body) else 0
        row += ('Q' if j in pages else chr(65+(v>>4))) + chr(65+(v&15))
    for byte in row.encode():
        lo = (lo + byte) & 255
        hi = (hi + lo) & 255
    writer.append(f'{700+i} DATA "{row}"')
checksum = int.from_bytes(bytes([lo,hi]), 'little', signed=True)
lines = [line.replace('CHECKSUM', str(checksum)) for line in lines]
for name, program in [('BAY', lines), ('WRITE', writer)]:
    assert max(map(len, program)) < 250
    # BAY.DO is a template. Only the patched BA goes on the game disk.
    source = OUT / ('BAY.template.DO' if name == 'BAY' else 'WRITE.DO')
    tokenized = OUT / (name + '.BA')
    source.write_bytes(('\r\n'.join(program)+'\r\n').encode())
    subprocess.run(['node','../VSC-M100-BASIC/packages/cli/dist/main.js','tokenize',
                    source,'--out',tokenized,'--base','8001'],check=True)
    data = tokenized.read_bytes()
    if name == 'BAY':
        assert data.count(placeholder.encode()) == 1
        data = data.replace(placeholder.encode(), literal)
        assert len(data) + 2 <= 1024, "BAY loader exceeded 1 KiB"
    tokenized.write_bytes(data + bytes(2))
    print(name, len(data) + 2, 'bytes including final link')
(OUT/'bay.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
(OUT/'bay.bin').write_bytes(body)
(OUT/'bay.pages').write_text(' '.join(map(str,pages)))
print(len(body),'native bytes,',len(pages),'page fixups,',size,'array bytes')
