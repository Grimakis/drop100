"""Show the actual DROP.CO preview data and M17 tile assignments."""
from pathlib import Path
import crt

crt.load('../rust-m100-core/roms/dvi/m17.rom')
code = Path('build/DROP.CO').read_bytes()[6:]
offset = {k:int(v,16)-0xc000 for k,v in
          (line.split() for line in Path('build/drop.map').read_text().splitlines())}
width = 7*80
buf = bytearray([1])*width*56
for i,name in enumerate('IOTJLSZ'):
    x = i*80
    tile = code[offset['tiles']+i]
    start = offset['previews'] + 2*i
    crt.glyph(buf,width,x+36,4,ord(name))
    for j in range(16):
        c = tile if code[start+j//8] & (128 >> (j%8)) else 32
        crt.glyph(buf,width,x+8+(j%8)*8,16+(j//8)*8,c)
    for j,c in enumerate(f'{tile:02X}'):
        crt.glyph(buf,width,x+32+j*8,40,ord(c))
crt.png('docs/tiles.png',buf,width,1120,224)
