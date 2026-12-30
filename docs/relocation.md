# Running DROP100 alongside resident software

## Why the loader matters

The M3 CO header names C000h as both load and execution address. Disk BASIC places the bytes there before the entry check runs. Even a relocator inside that CO would start too late. HIMEM at C000h can mean somebody else owns that region. A directory listing also cannot establish ownership of high RAM. See the [Disk/Video Interface manual, Disk BASIC commands](https://ftp.whtech.com/club100/doc/dvi.pdf#page=29).

Three approaches informed the prototype.

- [Portable 100, November 1990, p. 24](https://ftp.whtech.com/club100/doc/p100-9011.pdf#page=24) describes HXFER relocating machine language before loading it at the destination. Pointers in data deserve attention alongside instruction operands. We have source, so we can record the assembler's symbol references directly.
- The sibling TextSweeper source in `src/TSWEEP.DO` uses DIM, VARPTR, DATA and CALL for native routines. See lines 52010, 52410, 55100, 56200 and 56510. [Hidden Powers of the TRS-80 Model 100, pp. 60–61](https://www.club100.org/ftp/m100-hiddenpowers-1.pdf#page=35) covers VARPTR. BASIC owns the arrays and places them after RAM files. Creating another scalar can move the arrays, so DROP creates all scalars first and rechecks the addresses before decoding each record.
- GTDVI's `switch.asm` checks known Disk BASIC hooks before offering its launcher. Its dedicated scratch area in `launcher.asm` is specific to that program. DROP borrows the hook check and keeps its decoder in an array.

## Implementation

[The generator](../tools/relocate.py) builds a separate BASIC container from the same assembly as DROP.CO. The fixed-only HIMEM guard lives in [fixed.asm](../src/fixed.asm). The shared entry still checks for 80 columns. BASIC checks MAXRAM = E397h, HIMEM at or below MAXRAM and free space, then compares F5F6h–F604h and FADAh–FB39h against fresh Disk BASIC boots on both models. This is a conservative compatibility check. It cannot enumerate all resident software.

The 800-byte DROP.BA reads CARGO.DO from drive 1 using sequential LINE INPUT. Combining BASIC statements, removing spaces outside quotes and sharing the hook loop reduced the previous 913-byte loader by 113 bytes, including the new cleanup logic. Disk overhead and startup time are the tradeoffs. Launches read the data again each time. Both fresh ROM boots took about 15 emulated seconds to reach the title. The harness measured 14.3 to 14.7 seconds from the end of the command helper, which waits 250 ms after playback. It polls every 100 ms. The file is closed before gameplay.

The [67-byte decoder](../src/decode.asm) lives in a 68-byte integer array. The generator packs the decoder and exact hook bytes into one quoted literal with a byte bias to avoid control delimiters. BASIC patches four branch targets and one checksum address, then passes the game page and a string descriptor through CALL. Each of 33 records represents 96 bytes. A through P encode nibbles. Q in the high position adds the destination page to the low nibble. The 381 marked bytes are the high bytes of internal addresses. Numeric ROM and I/O references stay fixed. The page alignment preserves low-byte indexing. The last record pads through 0C5Fh. The loader verifies record lengths and rechecks the array addresses. The decoder tracks a running byte sum and a sum of those sums, each modulo 256. BASIC checks the pair against a build-time constant before calling the game. This catches common data errors, with possible collisions. Use a trusted disk image. No gameplay logic runs in the interpreter.

| Offset from the first aligned page in G% | Use |
|---|---|
| 0000–0C03 | 3,076 bytes of native code and tables |
| 0C04–0CFF | Padding and gap |
| 0D00–0DE3 | Desired board, 228 bytes |
| 0E00–0EE3 | Rendered board, 228 bytes |
| 0F00–0F40 | State, 65 bytes |

G% holds 3,905 bytes plus up to 255 bytes for alignment. BASIC supplies the stack. On stock boots the first free address moved from 8004h to 93DFh during play, a 5,083-byte increase. Of this, BASIC variables and arrays account for 4,285 bytes. The program adds 798 bytes because the empty program already occupies two bytes. This measures the BASIC allocation pointer, excluding stack and temporary string usage. Leave headroom for the 4,800-byte free-space test after loading. On normal return and handled refusals, BASIC compares the current program pointer at F67Ch with the unsaved BASIC slot pointer at F99Ah. If they match, NEW releases the temporary program and arrays. Otherwise CLEAR releases the arrays and leaves the named RAM file and separate draft intact. An unconditional NEW erased a test draft in the named RAM case. No file is deleted by name. The loader never assigns HIMEM.

After normal disk exit on each stock ROM, the first free address was back at 8004h and the current BASIC program was empty. This frees storage for reuse. It does not erase stale bytes or recover unsaved work displaced by Disk BASIC before the launcher ran. An interrupted run or a BASIC I/O error can bypass cleanup.

## Verification

Run `make relocate` with the [usual sibling repositories](../README.md), Node and sibling VSC-M100-BASIC at `5dc15a45aa76cf402c1e68a4f1eb0afe345910cb`. Build the CLI there with `npm ci` and `npm run build`. The generator tokenizes DROP.template.DO and fills the literal in DROP.BA. The template is incomplete by design. The emulator formats a blank in-memory data disk and saves DROP using Disk BASIC. A build-only WRITE.BA uses PRINT # to write the 33 records to CARGO.DO. Only DROP and CARGO ship on the disk. No user RAM image or physical disk is opened. The project distributes no system ROMs.

The build compared all 85 possible page origins from 8000h through D400h with independent assemblies. These are arithmetic checks. Actual closed-loop launches in [the test harness](../src/bin/relocation/mod.rs) gave the following results on **both** system ROMs.

| Fixture | HIMEM | Game base | Last state byte |
|---|---|---|---|
| Fresh Disk BASIC, disk RUN | E397 | 8400 | 9340 |
| Disk RUN with existing DROP at C000 | C000 | 8A00 | 9940 |
| RAM RUN with existing DROP at C000 | BB53 | 8600 | 9540 |

The two occupied fixtures use different amounts of RAM file storage. They seed the entire reservation through E396h with a pattern and the fixed M3 body, then compare it byte for byte. Each runs twice, checks the native image, exercises movement, rotation and hard drop, compares the DVI character plane with game state and verifies the score. Tests check HIMEM, monitored hooks, display dimensions, array release, disk contents and saved BASIC, NOTES.DO and TOOL.CO files. The disk case starts with an unrelated DROP.BA selected in RAM, and the named RAM case includes KEEP.BA and a disposable draft. Both runs must return the BASIC allocation pointer to its initial address. After MENU the directory must point at the correct text and machine-language data. File contents survive even when addresses change.

Earlier disk tests confirmed that disk RUN replaces an unsaved BASIC draft. Always save work first. An additional Model 100 test launched twice at 8500h with HIMEM 9C00h and a 100-byte notes fixture. HIMEM 9600h left too little memory and the loader refused to play. Flipping one bit in the first disk record also caused a refusal before the game ran. A 102 with one changed byte at F600h behind a RET also refused. These tests cover a passive reservation and a hook mismatch. They do not demonstrate coexistence with every executing extension.
