"""Build stand-alone Model 100 BASIC speaker loops. No game dependencies."""
from pathlib import Path
import struct
import subprocess
import sys
import wave

OUT = Path('build/tunes')
OUT.mkdir(parents=True, exist_ok=True)
from score import songs, divisor

def build(name, title, bars, unit):
    events = []
    for bar in bars:
        notes = bar.split()
        assert len(notes) == 8
        for i, note in enumerate(notes):
            if note in ('.','-'):
                continue
            end = i+1
            while end < len(notes) and notes[end] == '-':
                end += 1
            gap = 1 if end == i+1 else 5
            events.append((divisor(note), (end-i)*unit-gap))
            while end < len(notes) and notes[end] == '.':
                gap += unit
                end += 1
            events.append((0, gap))
        if notes[0] == '.':
            # The leading rest belongs before the first note of this bar.
            raise ValueError('use a bass pickup')
    assert all(0<=p<=16383 and 0<d<256 for p,d in events)
    # Play the last rest directly so READ overhead offsets the loop restart.
    data = events[:-1]
    # ROM ticks calibrated for 1.5x total tempo including BASIC interpreter time.
    fast = {1:1, 5:3, 6:3, 9:6, 15:15, 19:16}
    table = ':'.join(f'T({d})={v}' for d,v in fast.items())
    lines = [
        '10 CLS:PRINT "' + title + '":PRINT "SPACE NORMAL   M 1.5X   Q QUIT"',
        '20 K$=INKEY$:IF K$="Q" OR K$="q" THEN END',
        '25 IF K$="M" OR K$="m" THEN 91',
        '30 IF K$<>" " THEN 20',
        '40 PRINT "PLAYING":DEFINT A-Z',

        f'50 RESTORE:FOR I=1 TO {len(data)}',
        '70 IF INKEY$<>"" THEN END',
        '80 READ P,D:SOUND P,D:NEXT',
        f'90 SOUND 0,{events[-1][1]}:GOTO 50',
        '91 PRINT "PLAYING 1.5X":DEFINT A-Z:DIM T(19):'+table,
        f'92 RESTORE:FOR I=1 TO {len(data)}',
        '93 IF INKEY$<>"" THEN END',
        '94 READ P,D:SOUND P,T(D):NEXT',
        f'95 SOUND 0,{fast[events[-1][1]]}:GOTO 92',
    ]
    for n in range(0,len(data),12):
        lines.append(f'{100+n} DATA '+','.join(str(v) for pair in data[n:n+12] for v in pair))
    source = Path('music') / (name+'.DO')
    source.write_bytes(('\r\n'.join(lines)+'\r\n').encode())
    dest = OUT/(name+'.BA')
    subprocess.run(['node','../VSC-M100-BASIC/packages/cli/dist/main.js','tokenize',source,
                    '--out',dest,'--base','8001'],check=True)
    dest.write_bytes(dest.read_bytes()+bytes(2))
    (OUT/(name+'FAST.events')).write_text(''.join(f'{p} {fast[d]}\n' for p,d in events))
    (OUT/(name+'.events')).write_text(''.join(f'{p} {d}\n' for p,d in events))

for name, (title, bars, unit) in songs.items():
    if 'wav' not in sys.argv:
        build(name,title,bars,unit)
        continue
    for name in (name, name+'FAST'):
        pcm = (OUT/(name+'.pcm')).read_bytes()
        with wave.open('music/'+name+'.wav','wb') as w:
            w.setparams((1,2,48000,0,'NONE',''))
            w.writeframes(pcm)
        # Mark the whole capture as an infinite forward loop in WAV samplers.
        loop = struct.pack('<15I', 0, 0, round(1e9/48000), 60, 0, 0, 0, 1, 0,
                           0, 0, 0, len(pcm)//2-1, 0, 0)
        with open('music/'+name+'.wav','r+b') as f:
            f.seek(0, 2)
            f.write(b'smpl'+struct.pack('<I', len(loop))+loop)
            size = f.tell()-8
            f.seek(4)
            f.write(struct.pack('<I', size))
        print(name, len(pcm)/96000, 'seconds')
