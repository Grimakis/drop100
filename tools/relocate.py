"""Generate a streaming Disk BASIC loader and a build-only disk writer."""
from pathlib import Path
import subprocess
from game import assemble, asm, OUT, rates, version, byline
from music_a import alternative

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
record_length = 208
block = 157
records = (len(body)+block-1)//block
assert (records-1)*block + record_length <= labels['state_end']
assert size % 2 == 0
# Declare every scalar before DIM. Adding one later would shift both arrays.
# The program is already in BASIC memory when the free-space check runs.
# Pack the decoder and fixup list into one quoted tokenized literal.
# A constant bias avoids BASIC and file delimiters.
packed = stub + bytes(patches)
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
    '3 DEFINT A-Z:X!=PEEK(-2436)+256!*PEEK(-2435):K=X!<>PEEK(-1638)+256!*PEEK(-1637):IF MAXRAM<>58263 OR HIMEM>MAXRAM THEN 23',
    '4 IF FRE(0)<3750 THEN PRINT "LOW RAM":GOTO 20',
    f'5 F$="":H$="":N$="":V$="":U$="":Z$="":P=0:L=0:M=0:C=0:N=0:J=0:B=0:T=0:I=0:W=0:R=0:DIM D({(len(stub)-1)//2}):T=VARPTR(D(0)):P=(T+{gap+255})AND -256:DIM G((P-T+{last})\\2):CALL X!+8,0,T',
    # D and G are adjacent. A new scalar would slide both.
    # Stock Disk BASIC FC89h holds the unit selected by RUN.
    # K is -1 for a named RAM program and zero for disk RUN.
    # Named RAM has no disk origin and retains the previous drive 1 default.
    '6 F$=CHR$(48-(K OR -PEEK(-887)))+":"',
    '7 U$="UI.DO":C=SUMUI:N=LASTUI',
    '8 D(7)=0:ON ERROR GOTO 80',
    '10 OPEN F$+U$ FOR INPUT AS 1:FOR I=0 TO N:LINE INPUT #1,S$:'
    f'IF LEN(S$)<>{record_length} OR T+{gap}<>VARPTR(G(0)) THEN 21',
    f'12 D(1)=P+I*{block}:CALL T,PEEK(VARPTR(P)+1),VARPTR(S$):S$="":NEXT:CLOSE:IF D(7)<>C THEN 21',
    '13 CALL P:GOTO 7',
    '18 ON ERROR GOTO 0:IF W=40 THEN WIDTH W',
    '19 IF R=8 THEN SCREEN 0',
    '20 IF K THEN CLEAR:END ELSE NEW',
    '21 CLOSE:PRINT "\x1bPCHECK DISK":GOTO 18',

    '23 PRINT "BAD HOOKS":GOTO 20',
    '60 RESUME 61',
    '61 CLOSE:RETURN',
    '80 RESUME 21',
]
# UI.DO lives in the same G array as gameplay, below the shared state.
# Stock DVI ESC Q hides the cursor, ESC P restores it for initials or BASIC.
# Both round exits (loss or confirmed quit) go through the same menu path.
heading = 'D R O P  1 0 0   v' + version
ui = [
    '89 IF PEEK(P+3) THEN 23',
    '90 IF R=0 THEN W=PEEK(-2500):R=PEEK(-2501)',
    f'91 V$="":FOR I=1 TO 6:V$=V$+CHR$(PEEK(P+{labels["score"]-1}+I)):NEXT',
    '92 IF V$>"000000" AND J THEN GOSUB 200',
    '94 H$="000000":J=0:Z$="":GOSUB 100',
    '95 Z$="":IF M<0 THEN 18',
    f'96 CALL P+44:FOR I=1 TO 6:POKE P+{labels["best"]-1}+I,ASC(MID$(H$,I,1)):NEXT:POKE P+{labels["best"]+6},0',
    f'97 POKE P+{labels["speed"]},PEEK(P+RATEOFF+L):POKE P+{labels["speed"]+1},L',
    f'98 PRINT "LOADING":N={records-1}:GOTO 8',
    '100 SCREEN 1:WIDTH 80:PRINT "\x1bQ";:ON ERROR GOTO 60',
    '101 GOSUB 300:IF J THEN H$=MID$(Z$,5,6)',
    f'110 ON ERROR GOTO 0:CLS:PRINT:PRINT TAB({(80-len(heading))//2});"{heading}":PRINT TAB(30);"{byline}"',
    '111 PRINT TAB(27);"--------------------------":PRINT',
    '112 PRINT TAB(29);"HIGH SCORE     ";H$:PRINT',
    '113 PRINT TAB(29);"LEVEL          ";L:PRINT',
    '114 PRINT TAB(29);"MUSIC          ";CHR$(65+M):PRINT',
    '115 PRINT TAB(27);"--------------------------":PRINT',
    '116 PRINT TAB(27);"A / D     LEVEL  0 - 20":PRINT TAB(27);"M         CHANGE MUSIC"',
    '117 PRINT TAB(27);"SPACE     LOAD":PRINT TAB(27);"Q         QUIT":PRINT',
    '118 PRINT TAB(27);"H         TOP 10"',
    '119 IF J=0 THEN PRINT TAB(27);"SCORES UNAVAILABLE"',
    '120 S$=INKEY$:IF S$="" THEN 120',
    '121 IF S$=" " THEN 150',
    '122 C=ASC(S$) AND 223:IF C=81 THEN CLS:PRINT "\x1bP";:M=-1:RETURN',
    # PRINT @ uses zero-based offsets in the 80-column Disk BASIC window.
    # Row 9 col 44 is the music letter. Row 7 col 45 starts the two digits.
    # Park output below the menu for LOADING and exit.
    '123 IF C=77 THEN M=1-M:PRINT @764,CHR$(65+M);:GOTO 149',
    '124 IF C=65 THEN L=(L+20) MOD 21:GOTO 148',
    '125 IF C=68 THEN L=(L+1) MOD 21:GOTO 148',
    '126 IF C<>72 OR J=0 THEN 120',
    '127 CLS:PRINT:PRINT TAB(32);"D R O P  1 0 0":PRINT:PRINT TAB(34);"T O P   1 0":PRINT',
    '128 FOR I=0 TO 9:B=5+9*I:PRINT TAB(29);I+1;TAB(35);MID$(Z$,B+6,3);"    ";MID$(Z$,B,6):NEXT',
    '129 PRINT:PRINT TAB(30);"SPACE     RETURN"',
    '130 IF INKEY$<>" " THEN 130 ELSE CALL P+12',
    '148 PRINT @605,MID$(STR$(L)+" ",2,2);',
    '149 PRINT @1680,"";:GOTO 120',
    '150 IF M=0 THEN U$="MUSA.DO":C=SUMA:RETURN',
    '151 U$="MUSB.DO":C=SUMB:RETURN',
    '200 ON ERROR GOTO 60:GOSUB 300:IF J=0 THEN 221',
    '201 FOR B=5 TO 86 STEP 9:IF V$>MID$(Z$,B,6) THEN 203',
    '202 NEXT:RETURN',
    '203 CLS:PRINT:PRINT TAB(30);"TOP 10     ";V$:PRINT',
    '204 PRINT TAB(25);"INITIALS (A-Z) OR SPACE TO SKIP":PRINT:PRINT TAB(38);"\x1bP";:N$=""',
    '205 S$=INKEY$:IF S$="" THEN 205',
    '206 IF S$=" " THEN RETURN',
    '207 C=ASC(S$):IF C=8 AND LEN(N$)>0 THEN N$=LEFT$(N$,LEN(N$)-1):PRINT CHR$(8);" ";CHR$(8);:GOTO 205',
    '208 IF C>=97 AND C<=122 THEN C=C-32',
    '209 IF C<65 OR C>90 THEN 205',
    '210 N$=N$+CHR$(C):PRINT CHR$(C);:IF LEN(N$)<3 THEN 205',
    '211 PRINT:PRINT:PRINT TAB(31);"\x1bQSAVING":J=0:GOSUB 213:IF J=0 THEN 221',
    '212 RETURN',
    '213 OPEN F$+"D100HI.DO" FOR OUTPUT AS 1',
    '214 PRINT #1,LEFT$(Z$,B-1);V$;N$;:IF B<86 THEN PRINT #1,MID$(Z$,B,86-B);',
    '215 PRINT #1,"":CLOSE 1:J=1:RETURN',
    '221 CLOSE:PRINT "SCORE NOT SAVED":RETURN',
    '300 J=0:OPEN F$+"D100HI.DO" FOR INPUT AS 1:LINE INPUT #1,Z$:CLOSE 1',
    '301 IF LEN(Z$)<>94 OR LEFT$(Z$,4)<>"D100" THEN RETURN',
    '302 FOR B=5 TO 86 STEP 9:IF B>5 THEN IF MID$(Z$,B,6)>MID$(Z$,B-9,6) THEN RETURN',
    '303 FOR I=B TO B+5:C=ASC(MID$(Z$,I,1)):IF C<48 OR C>57 THEN RETURN',
    '304 NEXT:IF MID$(Z$,B,9)="000000---" THEN 307',
    '305 FOR I=B+6 TO B+8:C=ASC(MID$(Z$,I,1)):IF C<65 OR C>90 THEN RETURN',
    '306 NEXT',
    '307 NEXT:J=1:RETURN',
]
writer = ['10 OPEN "1:MUSB.DO" FOR OUTPUT AS 1',
          f'20 FOR I=1 TO {records}:READ S$:PRINT #1,S$:S$="":NEXT:CLOSE 1',
          '30 OPEN "1:MUSA.DO" FOR OUTPUT AS 1',
          f'40 FOR I=1 TO {records}:READ S$:PRINT #1,S$:S$="":NEXT:CLOSE 1',
          f'50 OPEN "1:D100HI.DO" FOR OUTPUT AS 1:PRINT #1,"D100{"000000---"*10}":CLOSE 1',
          '60 OPEN "1:UI.DO" FOR OUTPUT AS 1',
          '61 FOR I=1 TO LASTUI:READ S$:PRINT #1,S$:S$="":NEXT:CLOSE 1',
          '62 PRINT "WRITTEN":END']
rows = []
def encode(body, prefix, fixups):
    lo = hi = 0
    first = len(rows)
    for i in range((len(body)+block-1)//block):
        # Most values rotate into 35..236, safe for quoted Disk BASIC I/O.
        # 237 ends a row, 238 escapes a literal, 239..254 relocate addresses.
        row = bytearray()
        for j in range(i*block, min(len(body), (i+1)*block)):
            v = body[j]
            if j in fixups:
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
        writer.append(f'{700+len(rows)} DATA "'+'K'*record_length+'"')
    checksum = int.from_bytes(bytes([lo,hi]), 'little', signed=True)
    (OUT/(prefix+'.raw')).write_bytes(b''.join(rows[first:]))
    return str(checksum)
sum_b = encode(body,'musb',pages)
alt = body.copy()
alternative(alt,labels)
sum_a = encode(alt,'musa',pages)
heading = 'D R O P  1 0 0   v' + version
ui = [line.replace('SUMA',sum_a).replace('SUMB',sum_b) for line in ui]
(OUT/'alt.bin').write_bytes(alt)
# Tokenize compact Model 100 syntax. Quoted text is significant.
def compact(line):
    number, text = line.split(' ', 1)
    return number + ' ' + '"'.join(
        part if i % 2 else part.replace(' ', '')
        for i, part in enumerate(text.split('"'))
    )

# CALL saves its BASIC text pointer above the native return address.
# Replace just that pointer with the preceding zero of a tokenized line.
# Forward GOTO searches the following lines. Backward destinations in the
# overlay need explicit entries since the program base stays unchanged.
targets = [89,110,120,130,205]
entry = {n:4+i*8 for i,n in enumerate(targets)}
def menu_image():
    code = bytearray()
    symbols = {}
    refs = []
    asm.assemble(Path('src/menu.asm').read_text(),code,symbols,'',refs)
    assert symbols['prepare']==44 and labels['state_end']-labels['saved']==71
    symbols['state']=labels['saved']
    symbols['defaults']=len(code)
    state=bytearray(71)
    for field,value in dict(rng=b'\x1d\x43',sound=b'\x01',mode=b'\x04',
                            quota=b'\x0a',tempo=b'\x02',score=b'000000',lines=b'000').items():
        at=labels[field]-symbols['state']
        state[at:at+len(value)]=value
    code.extend(state)
    symbols['expected']=len(code)
    code.extend(vectors+hooks)
    rate=len(code)
    code.extend(rates)
    code.append(0)
    program=[]
    import re
    for line in ui:
        num=int(line.split()[0])
        def branch(m):
            n=int(m[2])
            if n not in entry or n>num:
                return m[0]
            return ('THEN ' if m[1]=='THEN' else '')+'CALL P+'+str(entry[n])
        line=re.sub(r'(THEN|GOTO) (\d+)',branch,line)
        program.append(compact(line.replace('RATEOFF',str(rate)).replace('LASTUI','00')))
    source=OUT/'UI.template.DO'
    source.write_bytes(('\r\n'.join(program)+'\r\n').encode())
    subprocess.run(['node','../VSC-M100-BASIC/packages/cli/dist/main.js','tokenize',
                    source,'--out',OUT/'UI.BA','--base','8001'],check=True)
    raw=(OUT/'UI.BA').read_bytes()
    start=len(code)
    code.extend(raw+bytes(2))
    pos=start
    fixups=[]
    while pos<start+len(raw):
        end=start+int.from_bytes(code[pos:pos+2],'little')-0x8001
        assert pos<end<=start+len(raw)
        n=int.from_bytes(code[pos+2:pos+4],'little')
        symbols['line'+str(n)]=pos-1
        code[pos:pos+2]=end.to_bytes(2,'little')
        fixups.append(pos+1)
        pos=end
    for pos,width,_,name in refs:
        if name in symbols:
            value=symbols[name]
            fixups.append(pos+1)
        else:
            value=int(name,0)
        code[pos:pos+width]=value.to_bytes(width,'little')
    assert len(code)<labels['saved']
    return code,fixups
menu,fixups=menu_image()
count=(len(menu)+block-1)//block
print('Menu',len(menu),count)
sum_ui=encode(menu,'ui',fixups)
lines=[l.replace('SUMUI',sum_ui).replace('LASTUI',str(count-1)) for l in lines]
writer=[l.replace('LASTUI',str(count)) for l in writer]

lines = list(map(compact, lines))
assert lines == sorted(lines, key=lambda line:int(line.split()[0]))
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
        assert len(data)+2+199+size < 4096

    else:
        parts = data.split(b'K'*record_length)
        assert len(parts) == len(rows) + 1
        data = parts[0] + b''.join(row + part for row, part in zip(rows, parts[1:]))

    tokenized.write_bytes(data + bytes(2))
    print(name, len(data) + 2, 'bytes including final link')
(OUT/'bay.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
(OUT/'bay.bin').write_bytes(body)
(OUT/'bay.pages').write_text(' '.join(map(str,pages)))
print(len(body),'native bytes,',len(pages),'page fixups,',size,'array bytes')
