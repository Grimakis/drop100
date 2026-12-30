# Running DROP100 alongside resident software

## Why the loader matters

The M3 CO header names C000h as both load and execution address. Disk BASIC places the bytes there before the entry check runs. Even a relocator inside that CO would start too late. HIMEM at C000h can mean somebody else owns that region. A directory listing also cannot establish ownership of high RAM. See the [Disk/Video Interface manual, Disk BASIC commands](https://ftp.whtech.com/club100/doc/dvi.pdf#page=29).

Three approaches informed the prototype.

- [Portable 100, November 1990, p. 24](https://ftp.whtech.com/club100/doc/p100-9011.pdf#page=24) describes HXFER relocating machine language before loading it at the destination. Pointers in data deserve attention alongside instruction operands. We have source, so we can record the assembler's symbol references directly.
- The sibling TextSweeper source in `src/TSWEEP.DO` uses DIM, VARPTR, DATA and CALL for native routines. See lines 52010, 52410, 55100, 56200 and 56510. [Hidden Powers of the TRS-80 Model 100, pp. 60–61](https://www.club100.org/ftp/m100-hiddenpowers-1.pdf#page=35) covers VARPTR. BASIC owns the arrays and places them after RAM files. Creating another scalar can move the arrays, so DROP creates all scalars first and checks the predicted start of the game array before decoding each record.
- GTDVI's `switch.asm` checks known Disk BASIC hooks before offering its launcher. Its dedicated scratch area in `launcher.asm` is specific to that program. DROP borrows the hook check and keeps its decoder in an array.

## Implementation

[The generator](../tools/relocate.py) builds a separate BASIC container from the same assembly as DROP.CO. The fixed-only HIMEM guard lives in [fixed.asm](../src/fixed.asm). The shared entry still checks for 80 columns. BASIC checks MAXRAM = E397h, HIMEM at or below MAXRAM and free space, then compares F5F6h–F604h and FADAh–FB39h against fresh Disk BASIC boots on both models. This is a conservative compatibility check. It cannot enumerate all resident software.

The 798-byte DROP.BA uses the [137-byte setup routine](../src/unpack.asm) in its first quoted literal. It accesses the literals relative to the current program start, compares all 111 hook bytes, then copies the [73-byte decoder](../src/decode.asm) into a 74-byte integer array and relocates six internal addresses. The second literal holds the expected bytes, decoder and fixup list with a constant bias to avoid BASIC delimiters. Use the tokenized file as built. Reformatting or editing the BASIC program can invalidate the entry address.

BASIC reads CARGO.DO sequentially with LINE INPUT. Each of 17 records carries up to 166 native bytes in 194 encoded bytes. Values 35–236 represent one literal byte after subtracting 97 modulo 256. Code 237 ends the record. Code 238 introduces a literal with bit 7 toggled before subtraction. Codes 239–254 add the destination page to a four-bit offset. The 392 marked bytes are the high bytes of internal addresses. Numeric ROM and I/O references stay fixed. Page alignment preserves low-byte indexing. Keep CARGO.DO intact as binary data.

The loader verifies record lengths and checks that G starts exactly 82 bytes after the saved D address before each decode. D and G are adjacent and move together when a scalar is created. The generator bounds the last write even if a corrupt record emits all 194 bytes. The decoder tracks a running byte sum and a sum of those sums, each modulo 256. BASIC checks the pair against a build-time constant before calling the game. This catches common errors, with possible collisions. Use a trusted disk image. The file closes before gameplay.

## Load timing

Fresh emulated 32 KiB machines running the stock ROMs gave these times to **SPACE TO START**. Each measurement begins after the command helper finishes, including its 250 ms settling delay before the timer starts. The harness samples the CRT every 10 emulated milliseconds. These are individual deterministic boot tests. Disk timing can vary with the starting state.

| System | Previous disk (2837496) | New disk | Reduction |
|---|---:|---:|---:|
| Model 100 | 14.65 s | 5.85 s | 60% |
| Model 102 | 14.25 s | 5.85 s | 59% |

On the 100, the interval from BASIC line 5 to line 10 fell from 3.72 s to 0.13 s. The interval from line 10 to line 13, covering file access and decoding, fell from 9.75 s to 4.54 s. Payload size excluding record separators fell from 6,336 to 3,298 bytes. To repeat the comparison after running `make relocate`, use the same harness for both images.

```sh
git show 2837496:releases/relocatable/PLAY.DAT > build/previous.dat
target/release/drop relocate profile build/previous.dat
target/release/drop relocate profile build/PLAY.DAT
```

## Memory layout

The compact disk build reuses two pages across startup and gameplay. The [panel routine](../src/panel.asm) expands repeated glyphs and common cursor sequences directly to the DVI, reducing the 684-byte stream to 467 bytes on the host. After it returns, the board buffers can overwrite that routine and its data. The [collision routine](../src/packed.asm) reads each cell from a single byte containing two 2-bit coordinates. This saves 112 bytes of shape data. The fixed CO retains its original layout.

| Offset from the first aligned page in G% | Use |
|---|---|
| 0000–08F3 | Code and tables retained throughout play |
| 08F4–0AFB | Startup only, panel routine and terminated data |
| 0900–09E3 | Desired board, 228 bytes |
| 0A00–0AE3 | Rendered board, 228 bytes |
| 0B00–0B40 | State, 65 bytes |

The native image occupies 2,812 bytes on arrival. The shared region means the 2,881-byte native footprint already includes its two rendering buffers and state. The loader computes the next page boundary from the decoder array address plus its 74 bytes and the next 8-byte array header. It dimensions G to the smallest even size covering that alignment gap and the native footprint. The build checks all 256 possible alignments.

| Allocation in bytes | Fresh disk launch | Largest alignment cost |
|---|---:|---:|
| Tokenized loader | 798 | 798 |
| Variables, decoder and array headers | 128 | 128 |
| Game including board and state | 2,881 | 2,881 |
| Alignment and word rounding | 97 | 255 |
| Total including the entire loader | 3,904 | 4,062 |
| Increase over an empty two-byte BASIC program | **3,902** | **4,060** |

On fresh boots of both models the first free pointer moved from 8004h to 8F42h. A Model 100 with a 1,295-byte notes fixture reached the 3,264-byte maximum for variables and arrays. These counts exclude temporary strings and stack use within BASIC's existing reserves. The 3,750-byte post-load free-space check retains extra working room. A machine with only 4 KiB free may therefore refuse to start.

On normal return and handled refusals, BASIC compares the current program pointer at F67Ch with the unsaved BASIC slot pointer at F99Ah. If they match, NEW releases the temporary program and arrays. Otherwise CLEAR releases the arrays and leaves the named RAM file and separate draft intact. An unconditional NEW erased a test draft in the named RAM case. No file is deleted by name. The loader never assigns HIMEM.

After normal disk exit on each stock ROM, the first free address was back at 8004h and the current BASIC program was empty. This frees storage for reuse. It does not erase stale bytes or recover unsaved work displaced by Disk BASIC before the launcher ran. An interrupted run or a BASIC I/O error can bypass cleanup.

## Verification

Run `make relocate` with the [usual sibling repositories](../README.md), Node and sibling VSC-M100-BASIC at `5dc15a45aa76cf402c1e68a4f1eb0afe345910cb`. Build the CLI there with `npm ci` and `npm run build`. The generator tokenizes DROP.template.DO and fills the two literals in DROP.BA. The template is incomplete by design. The emulator formats a blank in-memory data disk and saves DROP using Disk BASIC. A build-only WRITE.BA uses PRINT # to write the 17 records to CARGO.DO. Only DROP and CARGO ship on the disk. No user RAM image or physical disk is opened. The project distributes no system ROMs.

The build compared all 89 possible page origins from 8000h through D800h with independent assemblies. These are arithmetic checks. Actual closed-loop launches in [the test harness](../src/bin/relocation/mod.rs) gave the following results on **both** system ROMs.

| Fixture | HIMEM | Game base | Last state byte |
|---|---|---|---|
| Fresh Disk BASIC, disk RUN | E397 | 8400 | 8F40 |
| Disk RUN with existing DROP at C000 | C000 | 8A00 | 9540 |
| RAM RUN with existing DROP at C000 | BB53 | 8600 | 9140 |

The tests capture the relocated bytes before panel drawing, compare the complete title framebuffer against the fixed CO and exercise all 28 orientations, occupied cells, 200 randomized compactions, all 100 levels and one to four simultaneous dispatches on stock clones.

The two occupied fixtures use different amounts of RAM file storage. They seed the entire reservation through E396h with a pattern and the fixed M3 body, then compare it byte for byte. Each runs twice, checks the native image, exercises movement, rotation and hard drop, compares the DVI character plane with game state and verifies the score. Tests check HIMEM, monitored hooks, display dimensions, array release, disk contents and saved BASIC, NOTES.DO and TOOL.CO files. The disk case starts with an unrelated DROP.BA selected in RAM, and the named RAM case includes KEEP.BA and a disposable draft. Both runs must return the BASIC allocation pointer to its initial address. After MENU the directory must point at the correct text and machine-language data. File contents survive even when addresses change.

Earlier disk tests confirmed that disk RUN replaces an unsaved BASIC draft. Always save work first. An additional Model 100 test launched twice at 8500h with HIMEM 9600h and a 100-byte notes fixture. HIMEM 9200h left too little memory and the loader refused to play. Flipping one bit in the first disk record also caused a refusal before the game ran. A 102 with one changed byte at F600h behind a RET also refused. These tests cover a passive reservation and a hook mismatch. They do not demonstrate coexistence with every executing extension.
