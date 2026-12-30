"""Compare raw emulator video and actual 8085 OUT traffic to the design."""
import csv
import sys
from pathlib import Path
from statistics import median, mean
from itertools import groupby
from struct import pack
from zlib import crc32, compress
import crt
import layout

HZ = 2457600
model = sys.argv[1]
crt.load('../rust-m100-core/roms/dvi/m17.rom')

def read(name):
    return Path(f'build/{name}').read_bytes()

for width, name in [(320,'narrow'), (640,'extended')]:
    buf = bytearray([1])*width*200
    for i in range(128):
        crt.glyph(buf,width,i*8%width,i*8//width*8,i+128)
    assert buf == read(name+'.raw'), name

def expected_wire(old,new):
    changes = sorted((y,x) for x,y in old^new)
    result = bytearray()
    for _,run in groupby(enumerate(changes),lambda item:(item[1][0],item[1][1]-item[0])):
        cells = [pair for index,pair in run]
        y,x = cells[0]
        result.extend(layout.pos(y+3,x*2+28))
        for y,x in cells:
            result.extend(b'\xef\xef' if (x,y) in new else b'  ')
    return result

old = set()
background = layout.raster(layout.layout('dock'))
sizes = []
frames = []
for i in range(84):
    new = set(layout.frame(i))
    assert len(new)==5 and all(0<=x<12 and 0<=y<13 for x,y in new)
    wire = read(f'{i}.wire')
    assert expected_wire(old,new)==wire, (i,wire)
    sizes.append(len(wire))
    target = background.copy()
    for x,y in new:
        for dx in range(2):
            crt.glyph(target,640,(28+2*x+dx)*8,(y+3)*8,239)
    raw = read(f'{i}.raw')
    assert raw == target, i
    frames.append(raw)
    old = new
print(model,'84 framebuffers and streams matched, bytes min/mean/max',min(sizes),mean(sizes),max(sizes))

def rows(suffix=''):
    with open(f'docs/{model}{suffix}.csv') as f:
        return list(csv.DictReader(f))

def ms(t):
    return t*1000/HZ

results = rows()
keys = rows('-keys')
times = [int(r['start'])+int(r['ack']) for r in results if r['test']=='animate']
intervals = [ms(b-a) for a,b in zip(times,times[1:])]
table = [f'# {model} simulation', '',
    'All durations in milliseconds. Raw CSV values are host T-states.', '',
    '| Operation | n | Median submit | Median ack | Max ack | Max poll gap through submit |',
    '|---|---:|---:|---:|---:|---:|']
for name in dict.fromkeys(r['test'] for r in results):
    records = [r for r in results if r['test']==name]
    def values(k):
        return [ms(int(r[k])) for r in records]
    ack = values('ack')
    table.append(f"| {name} | {len(ack)} | {median(values('submit')):.3f} | {median(ack):.3f} | {max(ack):.3f} | {max(values('max_poll_gap')):.3f} |")
    if name in ['sequential','rom64']:
        print(name,round(64000/median(ack)),'chars/s')
table += ['', f'{1000/mean(intervals):.2f} updates/s over 83 ack intervals. Median {median(intervals):.2f} ms, maximum {max(intervals):.2f} ms.',
    '', 'Matrix injection to RAM, including the two long-gap replays, took '
    f"{ms(median(int(k['latency']) for k in keys)):.3f} ms median and {ms(max(int(k['latency']) for k in keys)):.3f} ms maximum.",'']
Path(f'docs/{model}.md').write_text('\n'.join(table))
print(*table[-4:])

# APNG made exclusively from emulator frames. Nearest-neighbor 4:3 presentation.
def chunk(tag,data):
    return pack('>I',len(data))+tag+data+pack('>I',crc32(tag+data))

def movie():
    data = bytearray(b'\x89PNG\r\n\x1a\n')
    data += chunk(b'IHDR',pack('>2I5B',640,480,8,3,0,0,0))
    data += chunk(b'PLTE',bytes.fromhex('ffe4a0 100f0c'))
    data += chunk(b'acTL',pack('>II',len(frames),0))
    seq = 0
    for frame,delay in zip(frames,intervals+[median(intervals)]):
        data += chunk(b'fcTL',pack('>5I2H2B',seq,640,480,0,0,round(delay*10),10000,0,0))
        seq += 1
        pixels = b''.join(b'\x00'+frame[j:j+640] for j in (y*200//480*640 for y in range(480)))
        if seq==1:
            data += chunk(b'IDAT',compress(pixels))
        else:
            data += chunk(b'fdAT',pack('>I',seq)+compress(pixels))
            seq += 1
    Path('docs/motion.png').write_bytes(data+chunk(b'IEND',b''))

if model=='100':
    crt.png('docs/capture.png',frames[18],640,1280,960)
    movie()
