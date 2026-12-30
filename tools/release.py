"""Archive tested disk images without overwriting an existing release."""
from hashlib import sha256
from pathlib import Path

from game import OUT, version
from gotek import decode

dest = Path('releases') / version
images = {f'DROP100-{version}.{ext}': (OUT / f'DROP100.{ext}').read_bytes()
          for ext in ('m100dvi.img', 'HFE')}
raw, hfe = images.values()
assert len(raw) == 184320 and decode(hfe) == raw == (OUT / 'PLAY.DAT').read_bytes()
images['SHA256SUMS'] = ''.join(f'{sha256(data).hexdigest()}  {name}\n'
                                for name, data in images.items()).encode()
dest.mkdir(exist_ok=True)
for name, data in images.items():
    path = dest / name
    if path.exists() and path.read_bytes() != data:
        raise SystemExit(f'{path} differs. Choose a new release version in Cargo.toml.')
for name, data in images.items():
    path = dest / name
    if not path.exists():
        with path.open('xb') as output:
            output.write(data)
print(f'DROP100 {version} verified in {dest}')
