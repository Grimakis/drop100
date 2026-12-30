"""Pack the DVI data disk as HFE v1 and as a raw FlashFloppy profile image."""
from binascii import crc_hqx
from pathlib import Path
from struct import pack, unpack_from

OUT = Path('build')
ORDER = [i for start in (1, 2, 3) for i in range(start, 19, 3)]
# HFE transmits least significant bit first. 4489h is A1 with a missing clock.
SYNC = bytes.fromhex('2291') * 3
REV = bytes(int(f'{v:08b}'[::-1], 2) for v in range(256))


def encode(value, prev):
    word = 0
    for shift in range(7, -1, -1):
        bit = (value >> shift) & 1
        word = (word << 2) | (2 if not (prev or bit) else 0) | bit
        prev = bit
    return word.to_bytes(2, 'big').translate(REV)


MFM = [[encode(v, prev) for v in range(256)] for prev in (0, 1)]


def track(raw, cyl):
    buf = bytearray()
    prev = 0

    def emit(data):
        nonlocal prev
        for v in data:
            buf.extend(MFM[prev][v])
            prev = v & 1

    def mark(data):
        nonlocal prev
        buf.extend(SYNC)
        prev = 1
        emit(data + pack('>H', crc_hqx(b'\xa1'*3 + data, 0xffff)))

    # Stock DVI FORMAT write-track template, 300 rpm and 250 kbit/s.
    emit(b'N'*64)
    for sid in ORDER:
        offset = (cyl*18 + sid-1)*256
        emit(bytes(8))
        mark(bytes([0xfe, cyl, 0, sid, 1]))
        emit(b'N'*22 + bytes(12))
        mark(b'\xfb' + raw[offset:offset+256])
        emit(b'N'*24)
    emit(b'N' * (6250-len(buf)//2))
    assert len(buf) == 12500
    return buf


def hfe(raw):
    # HFE v1, MFM, generic Shugart DD, writable, single step.
    header = pack('<8s4BHHBBHBB', b'HXCPICFE', 0, 40, 1, 0, 250, 300, 7, 255, 1, 255, 255)
    lut, data = bytearray(), bytearray()
    for cyl in range(40):
        side = track(raw, cyl)
        lut.extend(pack('<HH', 2+len(data)//512, 2*len(side)))
        for off in range(0, len(side), 256):
            data.extend(side[off:off+256].ljust(512, b'\0'))
    return header.ljust(512,b'\xff') + lut.ljust(512,b'\xff') + data


def decode(image):
    """Reassemble ascending sector IDs after checking both CRCs per sector."""
    assert image[:12] == b'HXCPICFE\0\x28\x01\0'
    raw = bytearray()
    for cyl in range(40):
        start, length = unpack_from('<HH', image, 512+cyl*4)
        pos = start*512
        bits = b''.join(image[i:i+256] for i in range(pos,pos+length,512))[:length//2]
        assert len(bits) == 12500
        fields = bits.split(SYNC)
        assert len(fields) == 37
        sectors = {}
        for i, field in enumerate(fields[1:]):
            count = 7 if i%2 == 0 else 259
            cells = ''.join(f'{b:08b}'[::-1] for b in field[:2*count])
            decoded = int(cells[1::2], 2).to_bytes(count,'big')
            assert crc_hqx(b'\xa1'*3+decoded, 0xffff) == 0
            if i%2 == 0:
                sid = decoded[3]
                assert decoded[:5] == bytes([0xfe, cyl, 0, ORDER[i//2], 1])
            else:
                assert decoded[0] == 0xfb
                sectors[sid] = decoded[1:-2]
        for sid in range(1,19):
            raw.extend(sectors[sid])
    return raw


if __name__ == '__main__':
    original = (OUT/'PLAY.DAT').read_bytes()
    assert len(original) == 184320
    img = OUT/'DROP100.m100dvi.img'
    path = OUT/'DROP100.HFE'
    img.write_bytes(original)
    path.write_bytes(hfe(original))
    assert decode(path.read_bytes()) == img.read_bytes() == original
    print(path, '720 sectors and 1440 CRCs verified')
