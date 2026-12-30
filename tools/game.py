"""Build DROP.CO with the GTDVI assembler and data for the stock DVI."""
import re
import sys
import struct
from pathlib import Path
import layout

sys.path.insert(0, '../GTDVI')
import build as asm

BASE = 0xc000
OUT = Path('build')
OUT.mkdir(exist_ok=True)
def workspace(start):
    labels = dict(desired=start, shadow=start+256)
    fields = """saved:2 rng:2 sound best:7 phase held edge aux extra gravity repeat soft
    mode prior count bag:7 piece upcoming x y turn tx ty tr cells:4 test:4
    dirty events options speed level quota chain lines:4 score:7
    removed""".split()
    p = start+512
    for field in fields:
        key, _, n = field.partition(':')
        labels[key] = p
        p += int(n or 1)
    assert p <= start+768
    labels['state_end'] = p
    labels['score10'] = labels['score'] + 4
    labels['lines1'] = labels['lines'] + 2
    return labels

# Four normalized orientations per shape. Rotation preserves the bounding
# box's top left, with horizontal wall kicks handled by the 8085.
shapes = ['####', '##/##', '.#./###', '#../###', '..#/###', '.##/##.', '##./.##']
# I, O, T, J, L, S, Z. One M17 code per load, repeated twice per cell.
tiles = bytes([0xff, ord('#'), ord('X'), 0xe5, 0xeb, 0xef, 0x84])
assert len(set(tiles)) == len(shapes)
points = bytearray()
previews = bytearray()
for shape, tile in zip(shapes, tiles):
    rows = shape.split('/')
    for r in range(4):
        cells = [(x,y) for y,row in enumerate(rows) for x,c in enumerate(row) if c=='#']
        assert len(cells)==4
        for x,y in cells:
            points.extend([x,y])
        if r==0:
            for row in (rows+[''])[:2]:
                previews.extend(b''.join(bytes([tile])*2 if c=='#' else b'  ' for c in row).center(8))
        rows = [''.join(row) for row in zip(*rows[::-1])]

screen = layout.layout('dock')
def write(y,x,s,inv=False):
    screen[y][x:x+len(s)] = [(ord(c),inv) for c in s]

for y in range(3,22):
    write(y,28,' '*24)
for y in [5,8,12,15,18]:
    write(y,12,' '*8)
write(0,2,' DROP100     /     CENTRAL FREIGHT                       NIGHT SHIFT   01'.ljust(76),True)
write(7,4,'SHIFT BEST')
write(4,57,' NEXT CARGO'.ljust(16),True)
for y in [6,7]:
    write(y,57,' '*16)
for y, legend in enumerate(['A / D     SHIFT', 'W / X   TURN CW', 'Z      TURN CCW',
                            'S         LOWER', 'SPACE      DROP', 'P         PAUSE',
                            'M         SOUND', 'Q          QUIT'], 11):
    write(y,57,legend.ljust(16))
write(20,4,' '*16)
write(21,4,' '*16)
write(24,4,'DOCK  07')
write(24,62,'SPEAKER  ON ')
# Normal A-Type gravity in frames per row. See docs/playable.md.
frames = (53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3)
rates = bytes(round(n * 256 / 59.73) for n in frames)
data = dict(rates=rates, panel=b'\x1bd\x1bQ\x1bU\x1bV'+layout.compile_screen(screen),
            goodbye=b'\x1bW\x1bq\x1bE\x1bU\x1bP',
            shapes=points, previews=previews, tiles=tiles,
            initial=b'000000', intro=layout.pos(20,4)+b'\x1bp SPACE TO START \x1bq',
            on=layout.pos(24,71)+b'ON ', off=layout.pos(24,71)+b'OFF')
for name,s in [('runmsg','IN TRANSIT'),('paused','P TO RESUME'),('confirm','QUIT?  Y / N'),
               ('lost','SPACE TO RETRY')]:
    data[name] = layout.pos(20,4)+b'\x1bp'+(' '+s).ljust(16).encode()+b'\x1bq'
data['lost'] += layout.pos(21,4)+b'    BAY FULL    '
data['runmsg'] += layout.pos(21,4)+b' '*16
for name,y,x in [('pointspos',5,12),('bestpos',8,12),('linepos',12,12),('levelpos',15,12),
                 ('chainpos',18,12),('nextpos',6,61),('nextrowpos',7,61)]:
    data[name]=layout.pos(y,x)

source = '\n'.join(Path('src/'+n+'.asm').read_text() for n in ['game','input','pieces','dock','render'])
source += '\n'+Path('src/dvi.asm').read_text().split('; Isolated PA6')[0]
def pack_panel(raw):
    # This encoding is private to the initial screen. DVI receives the
    # original byte stream, including all cursor and attribute commands.
    assert not any(0 <= v < 27 or 128 <= v <= 152 for v in raw)
    cursors = re.sub(rb'\x1bY([ -8])', lambda m: bytes([m[1][0]+96]), raw)
    def run(m):
        assert len(m[0]) <= 26
        return bytes([len(m[0]), m[0][0]])
    return re.sub(rb'(.)\1{2,}', run, cursors)


def program(compact):
    coords = 'packed' if compact else 'coordinates'
    text = source.replace('    ; @coordinates', Path(f'src/{coords}.asm').read_text())
    assets = data.copy()
    if compact:
        assets.pop('panel')
        assets['shapes'] = bytes(x | (y << 2) for x,y in zip(points[::2], points[1::2]))
    else:
        text = text.replace('CALL show_panel', 'CALL stream')
    for name,raw in assets.items():
        text += f'\n{name}:\n.hex {raw.hex()}00\n'
    if compact:
        text += Path('src/panel.asm').read_text()
        text += '\npanel:\n.hex ' + pack_panel(data['panel']).hex() + '00\n'
    return text


def assemble(base, board, prologue, compact=False):
    labels = workspace(board)
    code = bytearray(base)
    refs = []
    asm.assemble(prologue + '\n' + program(compact), code, labels, '', refs)
    pages = []
    for addr, width, _, sym in refs:
        if sym in labels:
            assert width == 2
            value = labels[sym]
            pages.append(addr + 1 - base)
        else:
            value = int(sym, 0)
        code[addr:addr+width] = value.to_bytes(width, 'little')
    if compact:
        assert labels['show_panel'] <= board, labels['show_panel'] - base
        assert len(code) <= labels['saved'], len(code) - base
    else:
        assert len(code) <= board
    return code[base:], labels, pages


if __name__ == '__main__':
    body, labels, _ = assemble(BASE, 0xd400, Path('src/fixed.asm').read_text())
    (OUT/'DROP.CO').write_bytes(struct.pack('<HHH',BASE,len(body),BASE)+body)
    (OUT/'drop.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
    print(f"DROP.CO {len(body)} bytes at C000..{BASE+len(body)-1:04X}, state ends {labels['state_end']-1:04X}")
