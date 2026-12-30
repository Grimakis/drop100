"""Alternate timing hypothesis, isolated from both the reference tree and normal build."""
from pathlib import Path
import shutil, subprocess

src = Path('../rust-m100-core/crates')
tmp = Path('build/sensitivity')
tmp.mkdir(parents=True,exist_ok=True)
for crate in ('cpu8085','model100-core','model100-session','tandy-dvi'):
    dest = tmp/'crates'/crate
    shutil.copytree(src/crate/'src',dest/'src',dirs_exist_ok=True)
    shutil.copyfile(src/crate/'Cargo.toml',dest/'Cargo.toml')
board = tmp/'crates/tandy-dvi/src/lib.rs'
s = board.read_text()
assert s.count('CYCLES_PER_FIELD < 4_096')==1
board.write_text(s.replace('CYCLES_PER_FIELD < 4_096','CYCLES_PER_FIELD < 51_200'))
(tmp/'Cargo.toml').write_text(Path('Cargo.toml').read_text().replace('../rust-m100-core/','')+"""
[[bin]]
name="sensitivity"
path="../../src/main.rs"

[workspace]
members=["crates/*"]
[workspace.package]
version="0.1.0"
edition="2024"
[workspace.lints.rust]
unsafe_code="forbid"
""")
shutil.copyfile('Cargo.lock',tmp/'Cargo.lock')
subprocess.run(['cargo','run','--manifest-path',str(tmp/'Cargo.toml'),'--locked','--offline','--release','--','100','stress'],check=True)
