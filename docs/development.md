# DROP100 development notes

## Versioning

The package version in [Cargo.toml](../Cargo.toml) sets the menu, title bar and release filenames. Use semantic versions. Increment the patch for fixes, the minor version for compatible features and the major version for incompatible changes to disk, save or launch behavior. Update the package entry in Cargo.lock with Cargo before a locked build.

Run `make release` to build and test the disk and archive both encodings with SHA-256 checksums in `releases/<version>/`. The archive step refuses to replace different contents at an existing version. Use a writable copy for play so high scores stay separate from the release.

## Playing with resident software

If 49152 is occupied, use the [relocatable prototype](../releases/relocatable/README.md) and [PLAY.DAT](../releases/relocatable/PLAY.DAT). Save your BASIC program first. Disk BASIC `RUN"1:DROP"` replaces the current program and leaves HIMEM unchanged. Exiting after the score prompt frees the game and disk loader. Use the same disk command to play again. [Research and emulator checks](../docs/relocation.md)

## Play locally

The local shortcut runs the fixed build with a single tune and session-only best. Open [Play.command](../Play.command) from Finder in this workspace, or run `make play`. Press **Space** to start. This launches a fresh Model 100 and DVI in the local emulator. The Mac window sends keys and displays the guest framebuffer. The entire game runs on the emulated 8085.

Archived pre-music build · [Player guide and disk instructions](../releases/m3/README.md) · [DROP.CO](../releases/m3/DROP.CO) · [Drive 1 data disk](../releases/m3/DROP.DAT) · [M2/M3 test results](../docs/playable.md)

![Gameplay captured on the Model 100 and DVI emulator](../docs/game.png)

Place pieces to fill 12-block lines. Each placement earns 10 points. Clearing one, two, three or four lines adds 100, 400, 900 or 1,600 points. Each prior consecutive clearing placement adds 50 more, capped at 99. The level rises every ten lines until level 20.

| Keys | Action |
|---|---|
| A / D | Move left / right |
| S / Space | Soft drop / hard drop |
| J / K | Turn counterclockwise / clockwise |
| Enter | Hold or swap once per placement |
| P / M | Pause or resume / toggle music and clicks |
| Q then Y or N | End the round or cancel |

Hold **S** to drop quickly. While holding **S**, press **A** or **D** to slide at normal gravity. Release the direction to resume soft drop. A piece locks when the next downward step is blocked. **Space** places it immediately. Release and press **S** again to soft drop a new piece.

Z still turns left. X and W turn right. First hold takes the next piece. Swapping leaves Next alone. Returning pieces start at the top in their original orientation.

## Earlier M0 and M1 experiment

The five-crate animation below is the original scripted performance probe. The playable build above replaces that trajectory with seven four-crate shapes and real keyboard controls.

[Watch the firmware capture](../docs/motion.png) · [Native probe](../lab/PROBE.CO) · [Technical log](../docs/research.md) · [Measurement method](../docs/bench.md)

![Firmware capture at frame 18](../docs/capture.png)

### Layout study

Use **Dock**, a central 12 × 19 bay with two character positions per crate. The solid EFh pair has the same ink coverage as two reversed spaces. It leaves the attribute state alone. FFh stipple and bracket pairs distinguish stored cargo. Keep the edge rows decorative until a CRT overscan check.

| Candidate | Design tradeoff |
|---|---|
| [Dock](../docs/dock.png) | Centered sightline, 24 columns of cargo, short dirty spans. |
| [Wide](../docs/wide.png) | Three columns per crate, with reversed spaces. Wider than square, less clearance for instruments. |
| [Manifest](../docs/manifest.png) | Bay on the left and a separate dispatch desk. ASCII pairs keep individual crates legible but weaken the moving silhouette. |

[M17 active bank](../docs/m17-0.png) · [Alternate bank](../docs/m17-1.png). Each hex label identifies one normal and one inverted image. The labels also use M17.

### Probe measurements

| Run | Mean updates/s | Median movement to readback | Slowest movement to readback |
|---|---:|---:|---:|
| [Model 100](../docs/100.md) | 25.52 | 16.923 ms | 19.376 ms |
| [Model 102](../docs/102.md) | 25.48 | 16.941 ms | 20.421 ms |
| [Model 100 with a shorter video window](../docs/stress.md) | 22.57 | 23.591 ms | 29.683 ms |

Each run checks 84 complete rasters and 84 byte streams, both widths with all extended codes, a 2,000-character fill, return to the BASIC prompt and unchanged disk contents. The animation is an APNG of the Model 100 emulator's framebuffer at the measured intervals. The display is scaled to 4:3 and tinted amber for presentation. No physical machine has been timed.

## Reproduce on macOS

The Mac launcher uses Swift, AppKit and AudioToolbox. Run from the repository root with Make, Python 3.10+ and Rust with edition 2024 and let-chain support. Tested with Python 3.14.4 and Cargo 1.95.0. Python uses the standard library. Cargo.lock pins cell80-z80. Cargo may need network access on its first run.

Keep these local dependencies next to drop100. Disk builds also require Node.js and a built VSC-M100-BASIC CLI as described in the [disk build notes](relocation.md#verification). The build does not fetch ROMs.

| Sibling | Inputs |
|---|---|
| GTDVI | build.py assembler, revision ed327554b80324e91f9a80a5f5ad6624dd43d329 |
| DVI-Scroll | stock.py, z80.py and stock/ at 543b3650877ea038ebb5d4b6840b03eb4e72efe2 |
| rust-m100-core | crates/{cpu8085,model100-core,model100-session,tandy-dvi} and roms/dvi/{m17.rom,m40.rom,DVI.DAT} |
| VirtualT | ROMs/M100rom.bin and ROMs/M102rom.bin |

```sh
make play
make game
make disk
make graphics
make probe
make test
make release
```

Use `python3 tools/crt.py "/path/to/M17 CG.bin"` for the standalone contact sheets. The test runner uses a fresh emulated 32 KiB machine per run. It types BASIC commands, checks HIMEM, loads the CO body into reserved emulator RAM and types CALL. No physical or saved RAM image is opened. The stock disk remains in memory. The alternate timing experiment copies four Rust source trees into ignored build storage and changes only its local copy of one status-bit expression.

**Do not install this probe over a live RAM configuration.** Its C000h origin is specific to the disposable test setup. There is no on-device memory ownership check or resident-extension detection. See the [memory map and test procedure](../docs/bench.md) before any bench work. The M3 executable has separate [launch requirements](../releases/m3/README.md).
