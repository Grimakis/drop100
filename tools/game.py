"""Build DROP.CO with the GTDVI assembler and data for the stock DVI."""
import re
import sys
import struct
from pathlib import Path
import layout

# Read the Cargo package version without requiring tomllib on Python 3.10.
version, = re.findall(r'^version = "([^"]+)"$', Path('Cargo.toml').read_text(), re.M)
byline = 'By George M. Rimakis'
assert re.fullmatch(r'(?:0|[1-9][0-9]*)(?:[.](?:0|[1-9][0-9]*)){2}', version)

sys.path.insert(0, 'music')
import score
import nes

sys.path.insert(0, '../GTDVI')
import build as asm

BASE = 0xc000
OUT = Path('build')
OUT.mkdir(exist_ok=True)
def workspace(start):
    labels = dict(desired=start, desiredlast=start+227, shadow=start+256, reserve=start+228, used=start+229)
    fields = """saved:2 rng:2 sound originport best:7 dropguard held aux edge extra gravity repeat soft
    mode phase count bag:7 piece upcoming x y turn cells:4 tx ty tr test:4
    dirty events options speed level quota chain lines:4 score:7
    removed tempo beat note phrase speaker""".split()
    p = start+512
    for field in fields:
        key, _, n = field.partition(':')
        labels[key] = p
        p += int(n or 1)
    assert p <= start+768
    labels['state_end'] = p
    labels['effect'] = start+249
    labels['prior'] = start+250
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
write(0,2,'D R O P  1 0 0'.center(76),True)
write(0,4,byline,True)
write(0,75-len(version),'v'+version,True)
write(2,29,chr(241)*22)
write(7,4,'BEST      ')
write(11,4,'LINES    ')
write(17,4,'COMBO')
for y in range(4,22):
    write(y,57,' '*16)
write(4,57,'NEXT'.center(16),True)
write(9,57,'HOLD'.center(16),True)
for y, legend in enumerate(['A D   MOVE', 'S     SOFT DROP', 'J K   CCW / CW',
                            'ENTER HOLD', 'SPACE HARD DROP', 'P     PAUSE',
                            'M     SOUND', 'Q     QUIT'], 14):
    write(y,57,legend)
write(20,4,' '*16)
write(21,4,' '*16)
write(23,27,' '*26)
write(24,0,' '*80)
write(24,62,'SOUND    ON ')
# Normal A-Type gravity in frames per row. See docs/playable.md.
frames = (53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3)
rates = bytes(round(n * 256 / 59.73) for n in frames)
panel_prefix = b'\x1bd\x1bQ\x1bU\x1bV'
data = dict(rates=rates, panel=panel_prefix+layout.compile_screen(screen),
            goodbye=b'\x1bW\x1bq\x1bE\x1bU\x1bP',
            shapes=points, previews=previews, tiles=tiles,
            initial=b'000000', banner=layout.pos(20,4)+b'\x1bp', plain=b'\x1bq',
            on=layout.pos(24,71)+b'ON ', off=layout.pos(24,71)+b'OFF')
for name,s in [('intro','SPACE TO START'),('runmsg','PLAYING'),('paused','P TO RESUME'),
               ('confirm','QUIT?  Y / N'),('lost','GAME OVER SPACE')]:
    data[name] = (' '+s).ljust(16).encode()

data.update(nes.encode(score.divisor))
data['durations'] = bytes([51,68,102,204])
main, message = Path('src/game.asm').read_text().split('message:')
source = main + '\n'.join(Path('src/'+n+'.asm').read_text() for n in ['input','music','pieces','dock','render'])
driver = Path('src/dvi.asm').read_text().split('; Isolated PA6')[0]
# Let message fall through to the common DVI stream routine.
source += '\n' + driver.replace('stream:', 'message:' + message + 'stream:')
def pack_panel():
    # The disk overlay draws the two vertical rails in a loop after the
    # last stream byte. The fixed build still emits the full screen.
    rows = [row.copy() for row in screen]
    for row in rows[3:22]:
        for col in (27,52):
            assert row[col] == (245,False)
            row[col] = (32,False)
    raw = panel_prefix + layout.compile_screen(rows)
    # This encoding is private to the initial screen. DVI receives the
    # original byte stream, including all cursor and attribute commands.
    assert not any(0 <= v < 27 or 128 <= v <= 152 for v in raw)
    cursors = re.sub(rb'\x1bY([ -8])', lambda m: bytes([m[1][0]+96]), raw)
    def run(m):
        assert len(m[0]) <= 26
        return bytes([len(m[0]), m[0][0]])
    return re.sub(rb'(.)\1{2,25}', run, cursors)


def program(compact):
    coords = 'packed' if compact else 'coordinates'
    text = source.replace('    ; @coordinates', Path(f'src/{coords}.asm').read_text())
    text = text.replace('    ; @best', '' if compact else
                        '    LXI H,initial\n    LXI D,best\n    MVI B,7\n    CALL copy')
    assets = data.copy()
    assets['previews'] = bytes(int(''.join('1' if c!=32 else '0' for c in previews[i:i+8]),2)
                               for i in range(0,len(previews),8)) + bytes(2)
    if compact:
        # The disk overlay returns to the UI. Only the UI exits to BASIC.
        assets['goodbye'] = assets['goodbye'][:-2] + b'\x1bQ'
        assets.pop('panel')
        # The disk menu supplies a fresh round on each launch.
        text = text[:text.index('    LXI H,dropguard')] + text[text.index('    IN 0xba'):]
        text = text.replace('    MVI A,4\n    STA mode\n', '')
        text = text[:text.index('newgame:')] + '''    MOV A,B
    RRC
    JC exit
    JMP newgame
''' + text[text.index('pause:'):]
        text = text[:text.index('zero:')] + text[text.index('empty:'):]
        # Reclaim the unused ends of the 256-byte rendering planes. The
        # source still lives in the one-shot panel area during these copies.
        assets.pop('initial')
        assets.pop('rates')
        assets.pop('tiles')
        intro = assets.pop('intro')
        tail = assets.pop('order') + assets.pop('durations') + bytes(4)
        assert len(tail) == 20
        text = text.replace('CALL show_panel', '''CALL show_panel
    LXI H,tables
    LXI D,order
    MVI B,20
    CALL copy''')
        # Move one-shot initialization to the board overlay. Return before
        # clearing either board, which may overwrite this startup routine.
        init, live = text.split('loop:',1)
        text = '    JMP startup\nloop:' + live
        cells = [x | y<<2 for x,y in zip(points[::2],points[1::2])]
        assets['shapes'] = bytes(x | y<<4 for x,y in zip(cells[::2],cells[1::2]))
    else:
        text = text.replace('CALL show_panel', 'CALL stream')
    for name,raw in assets.items():
        end = '' if name in ('rates','shapes','tiles','previews','tune','order','pitches') else '00'
        text += f'\n{name}:\n.hex {raw.hex()}{end}\n'
    if compact:
        text += '\nstartup:\n' + init + '    JMP loop\n'
        text += '\nintro:\n.hex ' + intro.hex() + '00\n'
        text += Path('src/start.asm').read_text()
        text += Path('src/panel.asm').read_text()
        text += '\npanel:\n.hex ' + pack_panel().hex() + '00\n'
    if compact:
        text += '\ntables:\n.hex ' + tail.hex() + '\n'
    return text


def assemble(base, board, prologue, compact=False):
    labels = workspace(board)
    code = bytearray(base)
    refs = []
    asm.assemble(prologue + '\n' + program(compact), code, labels, '', refs)
    if compact:
        labels.update(rates=board+484,tiles=board+505,order=board+230,durations=board+242,effect=board+249)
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
        assert len(code) <= board+484, (len(code)-base,labels["startup"]-base)
        assert labels['startup'] <= board, (labels['startup'] - base,len(code)-base)
        assert labels['show_panel'] <= board + 228
        # Install rates and tiles directly beyond the last shadow cell.
        code = code.ljust(board + 484, b'\0') + rates + tiles
        assert len(code) == labels['saved']
    else:
        assert len(code) <= board
    return code[base:], labels, pages


if __name__ == '__main__':
    body, labels, _ = assemble(BASE, 0xd400, Path('src/fixed.asm').read_text())
    (OUT/'DROP.CO').write_bytes(struct.pack('<HHH',BASE,len(body),BASE)+body)
    (OUT/'drop.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
    print(f"DROP.CO {len(body)} bytes at C000..{BASE+len(body)-1:04X}, state ends {labels['state_end']-1:04X}")
