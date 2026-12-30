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
    return assemble(origin, origin + 0x900, 'entry:', compact=True)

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
        patches.append(pos)
        stub[pos:pos+2] = symbols[name].to_bytes(2, 'little')
    else:
        stub[pos:pos+width] = int(name).to_bytes(width,'little')
# D%(1) is the destination in LXI D.
assert stub[:4]==bytes([0x4f,0x11,0,0])
# Single-dimensional integer arrays have an eight-byte header on
# both target ROMs. Check the predicted address before every game write.
gap = ((len(stub)+1)//2)*2 + 8
last = labels['state_end'] - gap - 1
size = labels['state_end']+255
for t in range(256):
    p = (t+gap+255) & ~255
    allocated = ((p-t+last)//2+1)*2
    assert t+gap <= p and p+labels['state_end'] <= t+gap+allocated
    assert allocated <= size
# A damaged record can emit at most one byte per input byte. Even in
# that case the last write must stay within the game array.
record_length = 194
block = 166
records = (len(body)+block-1)//block
assert (records-1)*block + record_length <= labels['state_end']
assert size % 2 == 0
# Declare every scalar before DIM. Adding one later would shift both arrays.
# The program is already in BASIC memory when the free-space check runs.
# Pack the exact hook bytes and decoder into one quoted tokenized literal.
# A constant bias avoids BASIC and file delimiters.
packed = vectors + hooks + stub + bytes(patches)
for bias in range(256):
    literal = bytes((v + bias) & 255 for v in packed)
    if not set(literal).intersection([0,10,13,26,34,58,255]):
        break
else:
    raise ValueError("No safe byte bias")
placeholder = "K" * len(literal)
bootstrap, offsets, operands = bytearray(), {}, []
asm.assemble(Path('src/unpack.asm').read_text(),bootstrap,offsets,'',operands)
offsets['payload'] = len(bootstrap)+10
for pos,width,_,name in operands:
    # INR H in the bootstrap adds back 256. The adjustment keeps zero
    # bytes out of the quoted code. Verify both source offsets below.
    if name in offsets:
        value = (offsets[name]+8-256) & 65535
    elif name == 'bias':
        value = bias
    elif name == 'count':
        value = len(patches)
    elif name == 'length':
        value = len(stub)
    else:
        value = int(name,0)
    bootstrap[pos:pos+width] = value.to_bytes(width,'little')
print(len(bootstrap), "setup bytes,", len(stub), "decoder bytes")
assert not set(bootstrap).intersection([0,10,13,26,34])
# Keep branches short. NEW must only run on the unsaved disk workspace.
# F67C is the current BASIC start and F99A the unsaved BASIC slot address.
lines = [
    f'1 S$="{"J"*len(bootstrap)}"',
    f'2 S$="{placeholder}"',
    '3 DEFINT A-Z:X!=PEEK(-2436)+256!*PEEK(-2435):IF MAXRAM<>58263 OR HIMEM>MAXRAM THEN 20',
    '4 IF FRE(0)<3750 THEN PRINT "LOW RAM":GOTO 19',
    f'5 P=0:T=0:I=0:W=PEEK(-2500):R=PEEK(-2501):DIM D({(len(stub)-1)//2}):T=VARPTR(D(0)):P=(T+{gap+255})AND -256:DIM G((P-T+{last})\\2):CALL X!+8,0,T:IF D(0)=0 THEN 20',
    # D and G are adjacent. A new scalar would slide both.
    f'10 OPEN "1:CARGO.DO" FOR INPUT AS 1:FOR I=0 TO {records-1}:LINE INPUT #1,S$:'
    f'IF LEN(S$)<>{record_length} OR T+{gap}<>VARPTR(G(0)) THEN 21',
    f'12 D(1)=P+I*{block}:CALL T,PEEK(VARPTR(P)+1),VARPTR(S$):S$="":NEXT:CLOSE 1:IF D(7)<>CHECKSUM THEN 21',
    '13 SCREEN 1:WIDTH 80:CALL P:IF W=40 THEN WIDTH 40',
    '14 IF R=8 THEN SCREEN 0',
    '19 IF X!=PEEK(-1638)+256!*PEEK(-1637) THEN NEW ELSE CLEAR:END',
    '20 PRINT "CHECK HOOKS":GOTO 19',
    '21 PRINT "CHECK CARGO":GOTO 19',
]
# WRITE.BA runs only in the disposable build machine. No data statements
# or second copy of the encoded game are needed on the player machine.
writer = [
    '10 OPEN "1:CARGO.DO" FOR OUTPUT AS 1',
    f'20 FOR I=1 TO {records}:READ S$:PRINT #1,S$:S$="":NEXT',
    '30 CLOSE 1:PRINT "WRITTEN":END',
]
lo = hi = 0
rows = []
for i in range(records):
    # Most values rotate into 35..236, safe for quoted Disk BASIC I/O.
    # 237 ends a row, 238 escapes a literal, 239..254 relocate addresses.
    row = bytearray()
    for j in range(i*block, min(len(body), (i+1)*block)):
        v = body[j]
        if j in pages:
            row.append(239 + v)
        elif (v+62)%256 < 202:
            row.append(35 + (v+62)%256)
        else:
            row.extend([238, ((v+97) & 255) ^ 128])
    assert len(row) <= record_length, (i,len(row))
    row.extend([237]*(record_length-len(row)))
    assert min(row) >= 35 and max(row) <= 254
    rows.append(row)
    for byte in row:
        lo = (lo + byte) & 255
        hi = (hi + lo) & 255
    writer.append(f'{700+i} DATA "'+'K'*record_length+'"')
checksum = int.from_bytes(bytes([lo,hi]), 'little', signed=True)
lines = [line.replace('CHECKSUM', str(checksum)) for line in lines]
# Tokenize compact Model 100 syntax. Quoted text is significant.
def compact(line):
    number, text = line.split(' ', 1)
    return number + ' ' + '"'.join(
        part if i % 2 else part.replace(' ', '')
        for i, part in enumerate(text.split('"'))
    )

lines = list(map(compact, lines))
for name, program in [('DROP', lines), ('WRITE', writer)]:
    assert max(map(len, program)) < 250
    # Both DO files are templates. Patch the binary literals after tokenization.
    source = OUT / ('DROP.template.DO' if name == 'DROP' else 'WRITE.template.DO')
    tokenized = OUT / (name + '.BA')
    source.write_bytes(('\r\n'.join(program)+'\r\n').encode())
    subprocess.run(['node','../VSC-M100-BASIC/packages/cli/dist/main.js','tokenize',
                    source,'--out',tokenized,'--base','8001'],check=True)
    data = tokenized.read_bytes()
    if name == 'DROP':
        assert data.count(placeholder.encode()) == 1
        assert data.index(b'J'*len(bootstrap))==8
        assert data.index(placeholder.encode())==offsets['payload']+8
        data = bytearray(data)
        data[8:8+len(bootstrap)] = bootstrap
        start = offsets['payload'] + 8
        data[start:start+len(literal)] = literal
        assert len(data) + 2 <= 800, "DROP loader exceeded 800 bytes"
    else:
        parts = data.split(b'K'*record_length)
        assert len(parts) == len(rows) + 1
        data = parts[0] + b''.join(row + part for row, part in zip(rows, parts[1:]))
        (OUT/'cargo.raw').write_bytes(b''.join(rows))
    tokenized.write_bytes(data + bytes(2))
    print(name, len(data) + 2, 'bytes including final link')
(OUT/'bay.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
(OUT/'bay.bin').write_bytes(body)
(OUT/'bay.pages').write_text(' '.join(map(str,pages)))
print(len(body),'native bytes,',len(pages),'page fixups,',size,'array bytes')
