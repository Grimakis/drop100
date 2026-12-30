# DROP100 1.0.1

By George M. Rimakis

Music A now loads `MUSA.DO` and music B loads `MUSB.DO`. Both files contain the game with one embedded score. Only the selected file loads. Keep the launcher and game files from the same release together. The disk error message now reads **CHECK DISK**.

Use a writable copy of [the DVI disk](DROP100-1.0.1.m100dvi.img). [HFE](DROP100-1.0.1.HFE) encodes the same disk for compatible floppy emulators. Choose one format. The disk starts with an empty scoreboard. Keep your old disk if you want to retain its scores.

Save your BASIC work and boot Disk BASIC. With the game disk in drive 1, enter `RUN"1:DROP"`. For drive 0 use `RUN"0:DROP"`. See the [player guide](../relocatable/README.md) for controls and setup.

The release targets the 32 KB Model 100 and 102 with stock DVI firmware. Verification uses emulated hardware. Physical testing remains open. [Checksums](SHA256SUMS) apply before saving scores.
