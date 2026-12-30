# Running DROP100 alongside resident software

## Why the loader matters

The M3 CO header names C000h as both load and execution address. Disk BASIC places the bytes there before the entry check runs. Even a relocator inside that CO would start too late. HIMEM at C000h can mean somebody else owns that region. A directory listing also cannot establish ownership of high RAM. See the [Disk/Video Interface manual, Disk BASIC commands](https://ftp.whtech.com/club100/doc/dvi.pdf#page=29).

Three approaches informed the prototype.

- [Portable 100, November 1990, p. 24](https://ftp.whtech.com/club100/doc/p100-9011.pdf#page=24) describes HXFER relocating machine language before loading it at the destination. Pointers in data deserve attention alongside instruction operands. We have source, so we can record the assembler's symbol references directly.
- The sibling TextSweeper source in `src/TSWEEP.DO` uses DIM, VARPTR, DATA and CALL for native routines. See lines 52010, 52410, 55100, 56200 and 56510. [Hidden Powers of the TRS-80 Model 100, pp. 60–61](https://www.club100.org/ftp/m100-hiddenpowers-1.pdf#page=35) covers VARPTR. BASIC owns the arrays and places them after RAM files. Creating another scalar can move the arrays, so BAY creates all scalars first and rechecks the addresses before decoding each record.
- GTDVI's `switch.asm` checks known Disk BASIC hooks before offering its launcher. Its dedicated scratch area in `launcher.asm` is specific to that program. BAY borrows the hook check and keeps its decoder in an array.

## Implementation

[The generator](../tools/relocate.py) builds a separate BASIC container from the same assembly as DROP.CO. The fixed-only HIMEM guard lives in [fixed.asm](../src/fixed.asm). The shared entry still checks for 80 columns. BASIC checks MAXRAM = E397h, HIMEM at or below MAXRAM, F5F6h–F604h and FADAh–FB39h against fresh Disk BASIC boots on both models, then free space. This is a conservative compatibility check. It cannot enumerate all resident software.

The [41-byte decoder](../src/decode.asm) lives in a 42-byte integer array. BASIC patches its three branch targets and passes the game page and a string descriptor through CALL. Each of 33 records represents 96 bytes. A through P encode nibbles. Q in the high position adds the destination page to the low nibble. The 381 marked bytes are the high bytes of internal addresses. Numeric ROM and I/O references stay fixed. The page alignment preserves low-byte indexing. The last record pads through 0C5Fh. No gameplay logic runs in the interpreter.

| Offset from the first aligned page in G% | Use |
|---|---|
| 0000–0C03 | 3,076 bytes of native code and tables |
| 0C04–0CFF | Padding and gap |
| 0D00–0DE3 | Desired board, 228 bytes |
| 0E00–0EE3 | Rendered board, 228 bytes |
| 0F00–0F40 | State, 65 bytes |

G% holds 3,905 bytes plus up to 255 bytes for alignment. BASIC supplies the stack. The wrapper pays for portability by retaining the encoded program during play. Plain CLEAR on normal return releases variables and arrays without specifying a new HIMEM. BAY neither installs interrupt handlers nor writes a high-memory launcher.

## Verification

Run `make relocate` with the [usual sibling repositories](../README.md), Node and sibling VSC-M100-BASIC at `5dc15a45aa76cf402c1e68a4f1eb0afe345910cb`. Build the CLI there with `npm ci` and `npm run build`. The generator writes BAY.DO and BAY.BA under build. The emulator formats a blank in-memory data disk and uses Disk BASIC SAVE to create BAY.DAT. No user RAM image or physical disk is opened. The project distributes no system ROMs.

The build compared all 85 possible page origins from 8000h through D400h with independent assemblies. These are arithmetic checks. Actual closed-loop launches in [the test harness](../src/bin/relocation/mod.rs) gave the following results on **both** system ROMs.

| Fixture | HIMEM | Game base | Last state byte |
|---|---|---|---|
| Fresh Disk BASIC, disk RUN | E397 | A000 | AF40 |
| Disk RUN with existing DROP at C000 | C000 | A500 | B440 |
| RAM RUN with existing DROP at C000 | BB53 | A100 | B040 |

The two occupied fixtures use different amounts of RAM file storage. They seed the entire reservation through E396h with a pattern and the fixed M3 body, then compare it byte for byte. Each runs twice, checks the native image, exercises movement, rotation and hard drop, compares the DVI character plane with game state and verifies the score. Tests check HIMEM, monitored hooks, display dimensions, array release, disk contents and saved KEEP.BA, NOTES.DO and TOOL.CO. After MENU the directory must point at the correct text and machine-language data. File contents survive even when addresses change.

The disposable unsaved BASIC line survived RAM RUN in these fixtures. Disk RUN replaced it. Always save work first. A Model 100 with HIMEM B000h and too little free space refused to play. A 102 with one changed byte at F600h behind a RET also refused. These tests cover a passive reservation and a hook mismatch. They do not demonstrate coexistence with every executing extension.
