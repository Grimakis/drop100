# Running DROP100 alongside resident software

## Why the loader matters

The M3 CO header names C000h as both load and execution address. Disk BASIC places the bytes there before the entry check runs. Even a relocator inside that CO would start too late. HIMEM at C000h can mean somebody else owns that region. A directory listing also cannot establish ownership of high RAM. See the [Disk/Video Interface manual, Disk BASIC commands](https://ftp.whtech.com/club100/doc/dvi.pdf#page=29).

Three approaches informed the prototype.

- [Portable 100, November 1990, p. 24](https://ftp.whtech.com/club100/doc/p100-9011.pdf#page=24) describes HXFER relocating machine language before loading it at the destination. Pointers in data deserve attention alongside instruction operands. We have source, so we can record the assembler's symbol references directly.
- The sibling TextSweeper source in `src/TSWEEP.DO` uses DIM, VARPTR, DATA and CALL for native routines. See lines 52010, 52410, 55100, 56200 and 56510. [Hidden Powers of the TRS-80 Model 100, pp. 60–61](https://www.club100.org/ftp/m100-hiddenpowers-1.pdf#page=35) covers VARPTR. BASIC owns the arrays and places them after RAM files. Creating another scalar can move the arrays, so DROP creates all scalars first and checks the predicted start of the game array before decoding each record.
- GTDVI's `switch.asm` checks known Disk BASIC hooks before offering its launcher. Its dedicated scratch area in `launcher.asm` is specific to that program. DROP borrows the hook check and keeps its decoder in an array.

## Disk overlays

The [generator](../tools/relocate.py) builds a 752-byte tokenized launcher. The [72-byte setup routine](../src/unpack.asm) copies the [73-byte decoder](../src/decode.asm) into a 74-byte integer array and fixes its internal addresses. The second integer array holds a single overlay at a page-aligned address. All scalars are created before DIM. Creating another scalar would slide both arrays. BASIC verifies the distance from the saved D pointer to G before decoding each record.

The loader checks MAXRAM, HIMEM and BASIC free space, then loads UI.DO. The [menu entry](../src/menu.asm) checks the 111 bytes at F5F6h–F604h and FADAh–FB39h against fresh Disk BASIC boots before changing display mode. The first disk read relies on a functioning Disk BASIC installation. The checks cannot enumerate all resident software.

UI.DO contains 2,303 bytes of 8085 code, constants and tokenized BASIC. The ROM CALL handler at 1DFAh restores the BASIC text pointer from the stack. The overlay changes just this saved pointer to resume at a tokenized line in G. The BASIC program base stays unchanged. Forward searches follow relocated links in G. Backward jumps inside the overlay use entry points at fixed offsets. Backward jumps to launcher lines use ordinary GOTO. This depends on the tested ROMs. Keep the launcher and its overlays together.

Disk BASIC stores the active drive at FC89h. A disk launch uses the drive selected by RUN. A named RAM copy defaults to drive 1. The same loader reads 15 records for UI.DO or 18 for the selected game. Each 208-byte record carries up to 157 decoded bytes. Values 35–236 represent literals after subtracting 97 modulo 256. Code 237 ends a record, 238 escapes one byte, and 239–254 relocate the high byte of an address. Both game images use the same 388 fixups. The build checks that even a record producing 208 bytes fits. The two rolling byte sums detect common damage but can collide. Only use trusted images.

## Menu and scores

A and D update the two level columns at offset 605. M changes the single music letter at offset 764. Disk BASIC uses PRINT @ with a trailing semicolon and parks the cursor below the menu at offset 1680. The level string includes a trailing space for single digits so returning from 10 to 9 erases the old units digit. Opening the menu or returning from the top ten still draws the whole menu.

In patch 1.1.1, the UI sends ESC Q after selecting 80 columns and the game keeps the cursor hidden on return. ESC P shows it for initials and restores it before exit. Clearing the menu on exit also prevents a stale menu from appearing during a later disk launch. The [replay test](../src/bin/relocation/replay.rs) compares 12 framebuffer samples over 600 ms per screen. It checks for one blinking 8×8 cell during initials and no blinking on the menu, title, board or game-over screen. After a first score is saved it checks the disk contents after a zero-point quit and after skipping a qualifying score.

The regression test samples the DVI text plane every millisecond during setting changes and checks every OUT to port 80h. Two cursor positions and the value take 10 bytes for level and 9 for music. The menu still occupies 15 disk records and shares the existing game array.

Before loading the selected game, the menu copies the 71-byte initial state into 0B00h–0B46h. It sets the best at 0B06h and starting speed and level at 0B32h–0B33h. This frees the native initialization code for score data. Returning from native code reloads UI.DO below the final score and exit mode. No disk access occurs during active play. From menu selection to the title takes about 7.1 seconds in emulation. The menu also loads on launch and after the round.

D100HI.DO is a single 94-character line with a D100 marker and ten descending six-digit score plus three-letter records. Empty slots contain `000000---`. Disk BASIC validates the table before the menu and reads it again after a round. Insertion precedes the first strictly lower score. The last record falls off. Game-over Space returns from native code with mode 3 and reloads the menu. Confirmed quit returns with mode 2 and follows the same ranking and menu path. A zero score skips initials. Only Q in the menu exits to BASIC during normal operation. No disk access occurs during active play. A missing or malformed table disables writes. Rewriting the file is not atomic. Use a writable copy and avoid disk changes or power loss during saving.

## Memory layout

At startup, the [panel routine](../src/panel.asm) expands repeated glyphs and cursor sequences. It draws both side rails in a single loop, freeing panel storage for the version and author credit. The loader places gravity and tile data directly after the shadow board. Startup copies the 20 bytes of music order, durations and effect state before clearing the shadow board. On Space, the [round setup routine](../src/start.asm) puts the spawn address on the stack and jumps to the board clear. The clear erases setup and returns directly to spawn.

| Offset from the first aligned page in G% | Use |
|---|---|
| 0000–08FF | Code and tables retained throughout play |
| 0900–0ADD | Startup only, initialization, panel routine and terminated data |
| 0900–09E3 | Desired board, 228 bytes |
| 09E4–09E5 | Held piece and hold-used flag |
| 09E6–09F9 | Phrase order, duration table, padding and clear timer |
| 09FA | Mode saved during quit confirmation |
| 0A00–0AE3 | Rendered board, 228 bytes |
| 0AE4–0AFF | Gravity table and glyphs |
| 0B00–0B46 | State, 71 bytes |

The native image occupies 2,816 bytes on arrival. The shared region means the 2,887-byte native footprint already includes its two rendering buffers and state. The loader computes the next page boundary from the decoder array address plus its 74 bytes and the next 8-byte array header. It dimensions G to the smallest even size covering that alignment gap and the native footprint. The build checks all 256 possible alignments.

| Allocation in bytes | Fresh disk launch | Largest alignment cost |
|---|---:|---:|
| Tokenized loader | 752 | 752 |
| Variables, decoder and array headers | 199 | 199 |
| Game including board and state | 2,887 | 2,887 |
| Alignment and word rounding | 71 | 255 |
| Total including the entire loader | 3,909 | 4,093 |
| Increase over an empty two-byte BASIC program | **3,907** | **4,091** |

On fresh boots of both models the first free pointer moved from 8004h to 8F47h. The emulator measured 199 bytes for variables, decoder and headers. The upper bound includes 255 bytes of possible alignment and rounding. These counts exclude temporary strings and stack use within BASIC's existing reserves. The 3,750-byte post-load free-space check retains extra working room. A machine with only 4 KiB free may therefore refuse to start.

Before allocation, BASIC compares the current program pointer at F67Ch with the unsaved BASIC slot pointer at F99Ah. If they match, NEW releases the temporary program and arrays. Otherwise CLEAR releases the arrays and leaves the named RAM file and separate draft intact. An unconditional NEW erased a test draft in the named RAM case. No file is deleted by name. The loader never assigns HIMEM.

After normal disk exit on each stock ROM, the first free address was back at 8004h and the current BASIC program was empty. This frees storage for reuse. It does not erase stale bytes or recover unsaved work displaced by Disk BASIC before the launcher ran. An interrupted run or a BASIC I/O error can bypass cleanup.

## Background music

[Native playback](../src/music.asm) uses the existing timer with a 256 Hz clock. Each payload has one score. A uses the two supplied sheets and loops after the eight-bar bridge. Its 24 bars take about 38.25 seconds by the timer calculation. [B](../music/nes.py) follows the melody between the two square channels on the supplied four pages. The four-bar opening plays twice. Two statements of the main melody share everything after their first beat. The game stores 216 events, nine terminators, 12 order entries, four durations and 46 pitch bytes. The 72-bar loop expands to 284 events including 13 rests. The high two bits select lengths of 51, 68, 102 or 204 units. This includes six notes in two beats and the extra beat in source bar 59. The low six bits select the pitch divisor. The final bar includes a quarter rest. Both use 12 phrase offsets. A four-line clear freezes the music position and sweeps the timer upwards for 112 ticks (about 0.44 seconds). Input and gravity continue. The emulator checks increasing positive-going crossings in four 40 ms windows, silence when muted, resumed music, and that clears of one to three rows leave the effect off.

In 1.1.0 the top six rows (board indices 0–71) trigger fast playback after line removal. A blocked spawn cancels any clear effect and starts the selected ten-note ending at byte 225 of the tune. The engine counts one unit per tick for this sequence, so 51, 102 and 204 ticks give eighth, quarter and half notes at about 150 BPM. It leaves a 12-tick articulation gap and stops at the zero terminator. The ending shares the pitch table and requires no additional disk access. The emulator tests obstruct a spawn after a row-14 placement, verify the pitches, attack timing, gaps, final silence and mute on both models, and capture both transitions.

The [audio test](../src/bin/relocation/audio.rs) runs on the relocated game with both ROMs. It checks speaker transitions on both rotations and placement during a note and a rest, plus silence under mute. It locks pieces at heights 13, 14, 15, 16 and 19, clears back to 13, checks silence and position during pause, mute and quit confirmation, and verifies B’s 271 audible notes, the opening pitches and phrase order through the loop at each speed. With 10 ms sampling the two models measured 57.77 s and 38.51–38.52 s. The [continuous capture](../releases/relocatable/row14.wav) uses a seeded board, four turns and two Space presses. The recording includes no host-generated sound.

## Verification

Run `make gotek` with the [usual sibling repositories](../README.md), Node and sibling VSC-M100-BASIC at `5dc15a45aa76cf402c1e68a4f1eb0afe345910cb`. Build the CLI there with `npm ci` and `npm run build`. The generator tokenizes DROP.template.DO and fills the two literals in DROP.BA. The template is incomplete by design. The emulator formats a blank in-memory data disk and saves DROP using Disk BASIC. A build-only WRITE.BA writes UI.DO, MUSA.DO, MUSB.DO and the empty D100HI.DO using Disk BASIC. No user RAM image or physical disk is opened. The project distributes no system ROMs.

The build compared all 89 possible page origins from 8000h through D800h with independent assemblies. These are arithmetic checks. Actual closed-loop launches in [the test harness](../src/bin/relocation/mod.rs) gave the following results on **both** system ROMs.

| Fixture | HIMEM | Game base | Last state byte |
|---|---|---|---|
| Fresh Disk BASIC, disk RUN | E397 | 8400 | 8F46 |
| Disk RUN with existing DROP at C000 | C000 | 8A00 | 9546 |
| RAM RUN with existing DROP at C000 | BB53 | 8600 | 9146 |

The tests capture the relocated bytes before panel drawing, compare the complete title framebuffer against the fixed CO and exercise all 28 orientations, occupied cells, 200 randomized compactions, all 21 levels and one to four simultaneous dispatches on stock clones.

The two occupied fixtures use different amounts of RAM file storage. They seed the entire reservation through E396h with a pattern and the fixed M3 body, then compare it byte for byte. Each runs twice, checks the native image, exercises movement, rotation and hard drop, compares the DVI character plane with game state and verifies the score. Tests check HIMEM, monitored hooks, display dimensions, array release, disk contents and saved BASIC, NOTES.DO and TOOL.CO files. The disk case starts with an unrelated DROP.BA selected in RAM, and the named RAM case includes KEEP.BA and a disposable draft. Both runs must return the BASIC allocation pointer to its initial address. After MENU the directory must point at the correct text and machine-language data. File contents survive even when addresses change.

Earlier disk tests confirmed that disk RUN replaces an unsaved BASIC draft. Always save work first. An additional Model 100 test launched twice at 8500h with HIMEM 9600h and a 100-byte notes fixture. HIMEM 9000h left too little memory and the loader refused to play. Flipping one bit in the first disk record also caused a refusal before the game ran. A 102 with one changed byte at F600h behind a RET also refused. These tests cover a passive reservation and a hook mismatch. They do not demonstrate coexistence with every executing extension.
