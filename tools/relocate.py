"""Generate a standalone Disk BASIC launcher without a fixed CO destination."""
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
patches = []
for pos,width,_,name in refs:
    if name in symbols:
        assert width == 2 and pos % 2 == 0, (pos,name)
        patches.append(f'D%({pos//2})=T%+{symbols[name]}')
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
lines = [
    '10 IF MAXRAM<>58263 OR HIMEM>MAXRAM THEN 500',
    '20 FOR I=62966 TO 62980:READ V%:IF PEEK(I)<>V% THEN 500',
    '30 NEXT',
    '40 FOR I=64218 TO 64313:READ V%:IF PEEK(I)<>V% THEN 500',
    '50 NEXT',
    '60 IF FRE(0)<4800 THEN PRINT "DROP NEEDS MORE RAM":END',
    '70 I%=0:P%=0:T%=0:H%=0:S$="":W%=PEEK(63036):R%=PEEK(63035)',
    '75 SCREEN 1:WIDTH 80',
    f'80 DIM D%({(len(stub)-1)//2}),G%({size//2-1})',
    '90 P%=(VARPTR(G%(0))+255) AND -256:T%=VARPTR(D%(0)):H%=PEEK(VARPTR(P%)+1)',
    f'95 IF P%<VARPTR(G%(0)) OR P%+{labels["state_end"]-1}>VARPTR(G%({size//2-1}))+1 THEN 500',
    f'100 FOR I%=0 TO {len(stub)-1}:READ V%:POKE T%+I%,V%:NEXT',
    '110 '+':'.join(patches),
    f'120 FOR I%=0 TO {records-1}:READ S$:IF LEN(S$)<>192 THEN 500',
    '125 IF T%<>VARPTR(D%(0)) OR P%<>((VARPTR(G%(0))+255) AND -256) THEN 500',
    '130 D%(1)=P%+I%*96:CALL T%,H%,VARPTR(S$):S$="":NEXT',
    '140 CALL P%',
    '145 IF W%=40 THEN WIDTH 40',
    '147 IF R%=8 THEN SCREEN 0',
    '150 CLEAR:END',
    '500 PRINT "DROP: CHECK DISK BASIC AND HOOKS":END',
]
for i,seq in enumerate((vectors,hooks[:48],hooks[48:],stub)):
    lines.append(f"{600+i} DATA "+','.join(map(str,seq)))
for i in range(records):
    row = ''
    for j in range(i*block,(i+1)*block):
        v = body[j] if j<len(body) else 0
        row += ('Q' if j in pages else chr(65+(v>>4))) + chr(65+(v&15))
    lines.append(f'{700+i} DATA "{row}"')
assert max(map(len,lines)) < 250
(OUT/'BAY.DO').write_bytes(('\r\n'.join(lines)+'\r\n').encode())
subprocess.run(['node','../VSC-M100-BASIC/packages/cli/dist/main.js','tokenize',
                'build/BAY.DO','--out','build/BAY.BA','--base','8001'],check=True)
# Complete the in-memory BASIC file with its zero link.
with (OUT/'BAY.BA').open('ab') as f:
    f.write(bytes(2))
(OUT/'bay.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
(OUT/'bay.bin').write_bytes(body)
(OUT/'bay.pages').write_text(' '.join(map(str,pages)))
print(len(body),'native bytes,',len(pages),'page fixups,',size,'array bytes')
