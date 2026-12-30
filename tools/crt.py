"""M17 raster tools. Pixel values match tandy-dvi (zero is ink)."""
from pathlib import Path
from hashlib import sha256
from struct import pack
from zlib import compress, crc32
import sys

def load(path):
    global rom
    rom = Path(path).read_bytes()
    if sha256(rom).hexdigest() != '511227ffb694b7e9fc2d48754c68c44e76218bac7cfc38626c7a91e503fcfa14':
        raise ValueError('Expected the 4096-byte M17 CG.bin dump')

def png(path, pixels, w, width, height):
    def chunk(tag, data):
        return pack('>I', len(data)) + tag + data + pack('>I', crc32(tag+data))
    h = len(pixels)//w
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        start = y*h//height*w
        rows.extend(pixels[start+x*w//width] for x in range(width))
    data = chunk(b'IHDR', pack('>2I5B',width,height,8,3,0,0,0))
    data += chunk(b'PLTE', bytes.fromhex('ffe4a0 100f0c 805e38 241e16'))
    Path(path).write_bytes(b'\x89PNG\r\n\x1a\n'+data+chunk(b'IDAT',compress(rows,9))+chunk(b'IEND',b''))

def glyph(buf,w,x,y,code,inv=False,base=0):
    for r,v in enumerate(rom[8*code:8*code+8]):
        for b in range(8):
            buf[(y+r)*w+x+b] = base + (((v>>(7-b))&1)^1^inv)

def sheet(bank):
    w = 16*32
    buf = bytearray([1])*w*16*22
    for n in range(256):
        x,y = n%16*32,n//16*22
        for i,c in enumerate('%02X'%n):
            glyph(buf,w,x+8+i*8,y+12,ord(c),base=2)
        glyph(buf,w,x+7,y+2,bank*256+n)
        glyph(buf,w,x+17,y+2,bank*256+n,True)
    png(f'docs/m17-{bank}.png',buf,w,w*3,16*22*3)

if __name__=='__main__':
    load(sys.argv[1])
    for bank in range(2):
        sheet(bank)
