"""Wrap the uninterrupted Model 100 game capture in a mono PCM WAV."""
from pathlib import Path
import wave

with wave.open('build/row14.wav', 'wb') as out:
    out.setparams((1, 2, 48000, 0, 'NONE', ''))
    out.writeframes(Path('build/row14.pcm').read_bytes())
