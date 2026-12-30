# DROP100 1.1.0

By George M. Rimakis

The music speeds up at row 14, counting settled blocks from the bottom after line clears. It returns to normal when the stack falls below that row.

Each music choice now plays a different ending once at normal tempo on game over. [A](../relocatable/endA.wav) ends with four strikes on the same note. [B](../relocatable/endB.wav) descends to a low final note. Space skips ahead to score handling. Mute applies to both endings.

The game and loader still occupy 3,909 bytes on a fresh launch and at most 4,093 bytes with alignment. Allow about 5 KB free for BASIC.

Use a writable copy of [the DVI disk](DROP100-1.1.0.m100dvi.img). [HFE](DROP100-1.1.0.HFE) encodes the same disk for compatible floppy emulators. Choose one format. The disk starts with an empty scoreboard. Keep your old disk if you want to retain its scores.

Save your BASIC work and boot Disk BASIC. With the game disk in drive 1, enter `RUN"1:DROP"`. For drive 0 use `RUN"0:DROP"`. See the [player guide](../relocatable/README.md) for controls and setup.

The release targets the 32 KB Model 100 and 102 with stock DVI firmware. Verification uses emulated hardware. Physical testing remains open. [Checksums](SHA256SUMS) apply before saving scores.
