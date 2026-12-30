"""Single-speaker reduction of the two supplied Korobeiniki scores.

Opening from the Asger Rosendal Thorn transcription, bridge from bars 9-16
of the Jane Stavrinoudis arrangement. Fold accompaniment into the lead's
register where necessary. Each stored phrase spans two bars.
"""
import struct
from game import score, nes


def alternative(body, labels):
    bars = [
        'E5- E4- B4- C5- D5- E5 D5 C5- B4-',
        'A4- A3- A4- C5- E5- A3- D5- C5-',
        'B4- E4- B4- C5- D5- E4- E5- E4-',
        'C5- A3- A4- A3- A4- A3- B4- C4-',
        'D5- D5- D5- F5- A5- C5 C5 G5- F5-',
        'E5- C4- E5- C5- E5- A4 G4 D5- C5-',
        'B4- E4- B4- C5- D5- G4- E5- G4-',
        'C5- E4- A4- A3- A4- A3- A4- A3-',
        'E5- A3- C5- A4- C5- A3- A4- A3-',
        'D5- G#4- B4- E4- B4- E4- G#4- E4-',
        'C5- A3- A4- A3- A4- E4- E4- C4-',
        'G#4- E4- G#4- B4- B4- E4- .- .-',
        # Bars 13-14 reuse the first bridge phrase.
        'A3- A4- C4- A4- E4- A4- A4- A3-',
        'G#4- E4- G#4- E4- G#4- E4- .- .-',
    ]
    pitches = sorted({n.rstrip('-') for p in bars for n in p.split()} - {'.'})
    # Frequent long notes get low indices to avoid disk record escapes.
    pitches.sort(key=lambda p: -sum(b.split().count(p+"-") for b in bars))
    offsets, notes = [], bytearray()
    for i, part in enumerate(bars):
        if i % 2 == 0:
            offsets.append(len(notes))
        assert sum(1 + n.endswith('-') for n in part.split()) == 16
        for n in part.split():
            pitch = 0 if n == '.-' else 2 + 2*pitches.index(n.rstrip('-'))
            notes.append(pitch + 128*n.endswith('-'))
        if i % 2:
            notes.append(0)
    order = bytes(offsets[i] for i in [0,1,2,3,0,1,2,3,4,5,4,6])
    start = labels['tables']
    body[start:start+12] = order
    # Both versions reserve the same span. Only the pitch base changes.
    ending = 'D#5 A#4 B4 C#5 B4 A#4 G#4 G#4 G#4 G#4'
    pitches.extend(sorted(set(ending.split()) - set(pitches)))
    assert len(notes) <= 225
    notes = notes.ljust(225, b'\0') + nes.coda(pitches, ending)
    dest = labels['tune'] + len(notes)
    old = labels['pitches']
    ref = body.index(b'\x21'+struct.pack('<H',old), labels['lengthset'], labels['turnclick'])
    body[ref+1:ref+3] = struct.pack('<H',dest)
    divisors = b''.join(struct.pack('<H', score.divisor(n)|0x4000) for n in pitches)
    size = labels['startup'] - labels['tune']
    assert len(notes)+len(divisors) <= size, (len(notes),len(divisors),size)
    body[labels['tune']:labels['startup']] = (notes+divisors).ljust(size,b'\0')
