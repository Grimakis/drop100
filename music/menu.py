"""Package the emulated menu screens and the single-speaker recording."""
from pathlib import Path
import wave
import crt

for name in ('menu', 'scores', 'title'):
    crt.png(f'docs/{name}.png', Path(f'build/{name}.raw').read_bytes(), 640, 1280, 960)
for clip in ('koro', 'clear4', 'sugar', 'endA', 'endB'):
    with wave.open(f'build/{clip}.wav', 'wb') as out:
        out.setparams((1, 2, 48000, 0, 'NONE', ''))
        out.writeframes(Path(f'build/{clip}.pcm').read_bytes())

# Compare the actual normal-speed recording against the transcribed score.
# Short isolated placement clicks are shorter than the shortest note.
from array import array
import nes
import score

audio = array('h', Path('build/sugar.pcm').read_bytes())
runs = []
last = -1000
for i, sample in enumerate(audio):
    if abs(sample) > 2000:
        # Split after 5 ms of silence. A placement click can precede
        # the actual note by less than the old 12 ms grouping interval.
        if i - last > 240:
            runs.append([i, i])
        runs[-1][1] = last = i
tones = iter((x, y) for x, y in runs if y-x > 1800)
units = 0
tested = 0
for section in nes.sequence:
    for bar in nes.parts[section]:
        for token in bar.split():
            key = token.rstrip('qst')
            if key != '.':
                start, end = next(tones)
                assert abs(start / 48000 - units / 512) < .015, (start, key)
                hz = 2457600 / score.divisor(key)
                cycles = sum(audio[i] <= 0 < audio[i+1] for i in range(start, end))
                assert abs(cycles - hz * (end-start) / 48000) < 3, (start, key, cycles)
                tested += 1
            units += {'s':51, 't':68, '':102, 'q':204}[token[len(key):]]
restart, _ = next(tones)
assert tested == 271 and abs(restart / 48000 - units / 512) < .015
print(f'B capture: {tested} notes checked, restart at {restart / 48000:.3f} s')
