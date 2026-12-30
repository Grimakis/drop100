# DROP100 1.1.1

By George M. Rimakis

## Bug fixes

- **Q then Y** ends the round and returns to the start menu after score handling. A zero score goes straight to the menu. If you qualify, **Space** skips initials without changing the top ten. Press **Q** on the menu to exit to BASIC.
- The cursor stays hidden on the menu and during play. It blinks while you enter initials and is restored on exit.

The game and loader still occupy 3,909 bytes on a fresh launch and at most 4,093 bytes with alignment. Allow about 5 KB free for BASIC.

Use a writable copy of [the DVI disk](DROP100-1.1.1.m100dvi.img). [HFE](DROP100-1.1.1.HFE) encodes the same disk for compatible floppy emulators. Choose one format. The disk starts with an empty scoreboard. Keep your old disk if you want to retain its scores.

Save your BASIC work and boot Disk BASIC. With the game disk in drive 1, enter `RUN"1:DROP"`. For drive 0 use `RUN"0:DROP"`. See the [player guide](../relocatable/README.md) for controls and setup.

The minimum is 16 KB of installed RAM with stock DVI firmware. Emulator tests covered the Model 100 with 16, 24 and 32 KB and the Tandy 102 with 32 KB. Physical testing remains open. [Checksums](SHA256SUMS) apply before saving scores.
