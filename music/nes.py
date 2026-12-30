"""Single-speaker reduction of the two square channels in the supplied score.
Repeat the opening four bars. Use enharmonic spellings for the seven flats.
Unmarked notes are eighths, q = quarter, s = sixteenth, t = sextuplet.
"""
intro = ['C#4q C#5q', 'C#4q D#5q', 'C#4q E5q', 'C#4q C5q']
# Source bars 5 and 21 differ only at the downbeat. Store that beat
# separately so both statements can share the remaining seven and a half bars.
lead = ['C#4q E5 C#5',
 'E5q D#5q',
 'C5q C#5q',
 'B4 B4 B4q',
 'A#4 A#4 A#4q',
 'A4 A4 A4q',
 'G#4 C#5 A4 C#5',
 'G#4q E5s D#5s C#5s B4s']
answer = ['A#4q C#5 A#4',
 'C#5q D#5 G#4',
 'D#5q C#5q',
 'E5 E5 E5q',
 'D#5 D#5 D#5q',
 'C#5 C#5 C#5q',
 'C5 D#5 C#5 D#5',
 'C5q G4s G#4s A#4s C5s']
ending = ['G4q C#5 A#4',
 'C#5q G#4s A#4s G#4s F#4s',
 'F4q B4 G#4',
 'B4q F#4s G#4s F#4s F4s',
 'D#4q A4 F#4',
 'A4q G#4q',
 '.q G#4q',
 'C#5q .q']
middle = ['G#4 G#4 A#4 A#4',
 'C5 C5 C#5 C#5',
 'C#5 C#5 A#4 A#4',
 'C5q G#5q',
 'C#4t E4t G#4t C#4t E4t G#4t',
 'C#4t E4t G#4t C#4t E4t G#4t',
 'B3t D#4t F#4t B3t D#4t F#4t',
 'F#4 . B5 .']
bridge = ['G#4 G#4 A#4 A#4',
 'C5 . G#3 .',
 'C#5 C#5 D#5 D#5',
 'E5 . G#3 .',
 'D#5 D#5 E5 E5',
 'F#5 . G#3 .',
 'E5 E5 F#5 F#5 E5q']
finale = ['C4s D#4s F#4s A4s B3s D#4s F#4s G#4s',
 'C4s D#4s F#4s A4s B3s D#4s F#4s G#4s',
 'E4s F#4s A#4s C#5s D#4s F#4s A#4s C5s',
 'E4s C5s F#5s A5s D#4s F#4s A#4s C5s',
 'A#4s F#4s A#4s C5s G#4s C5s F#5s G#5s',
 'A#4s C5s F#5s A5s G#4s C5s F#5s G#5s',
 'A#4s C#5s E5s C#6s F#4s C#5s E5s C6s',
 'A#4s C#5s E5s C#6s F#4s C#5s E5s C6s',
 'G#5q .q']

_, pickup = lead[0].split(' ', 1)
parts = [intro, ['C#4q'], answer, ending, middle, bridge, finale,
         ['C#5q'], [pickup] + lead[1:]]
sequence = [0, 0, 1, 8, 2, 7, 8, 3, 4, 4, 5, 6]
bars = intro * 2 + lead + answer + ['C#5q ' + pickup] + lead[1:] + ending + middle * 2 + bridge + finale

def encode(divisor):
    import struct
    pitches = sorted({n.rstrip('qst') for p in parts for n in ' '.join(p).split()} - {'.'})
    # Bits 7:6 index the tick counts. Low six bits hold a word offset+2.
    # Silence uses offset zero. Only a bare zero ends a phrase.
    durations = {'s':0, 't':1, '':2, 'q':3}
    notes, offsets = bytearray(), []
    for part in parts:
        offsets.append(len(notes))
        for bar in part:
            for n in bar.split():
                key = n.rstrip('qst')
                duration = durations[n[len(key):]]
                pitch = 0 if key == '.' else 2 + 2*pitches.index(key)
                assert pitch < 64 and pitch + duration
                notes.append(pitch | duration << 6)
        notes.append(0)
    assert len(notes) <= 255 and len(sequence) == 12
    assert len(bars) == 72
    assert ' '.join(b for i in sequence for b in parts[i]) == ' '.join(bars)
    for measure, bar in enumerate(bars, 1):
        ticks = sum({'s':51, 't':68, '':102, 'q':204}[n[len(n.rstrip('qst')):]] for n in bar.split())
        assert ticks == (612 if measure == 63 else 408), measure
    assert all(1 <= divisor(n) < 0x4000 for n in pitches)
    assert len(notes) == 225
    notes.extend(coda(pitches, 'C#5 E5 C#5 E5 D#5 C5 C#5 G#4 E4 C#4'))
    return dict(tune=notes, order=bytes(offsets[i] for i in sequence),
                pitches=b''.join(struct.pack('<H', divisor(n)|0x4000) for n in pitches))


def coda(pitches, melody):
    # At tempo 1 the duration indices below give quarter, eighth and half.
    keys = melody.split()
    assert len(keys) == 10
    return bytes((d << 6) | (2 + 2*pitches.index(k))
                 for k,d in zip(keys, (2,0,0,2,0,0,2,0,0,3))) + bytes(1)
