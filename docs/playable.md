# M2 and M3 engineering log

This log describes the fixed build. The [disk edition](relocation.md) adds a starting level, a music choice and a persistent top ten.

## M2 • Timing and input

The US Model 100 and 102 timer handler at 1B32h decrements F92Fh and reloads 125. The emulator delivers RST 7.5 from the RTC at 256 Hz. The game subtracts successive samples modulo 125 and saturates independent horizontal repeat, soft drop and gravity countdowns at zero. Its idle loop and DVI waits poll the same clock. A stalled interval of 125 ticks or more can lose time. A delayed update takes one step rather than catching up multiple steps. The first normal fall takes 227 ticks, the fastest 13. A held direction repeats after 50 ticks and then every 16 ticks. S repeats after 13 ticks (50.78 ms). Rotation and placement use press edges. Pausing blocks movement and resume starts a fresh gravity interval.

The [reference drop routine](https://github.com/kaspermeerts/tetris/blob/master/tetris.asm#L4954-L5021) checks for Down without either horizontal direction and bypasses the gravity countdown on this path. Its three frames at 59.73 Hz correspond to about 12.86 RTC ticks. DROP100 selects the same clock for both the countdown and the step test. S alone freezes gravity. A or D resumes the remaining gravity interval even if S stays held. Rotation leaves the clock selection unchanged. The first obstructed step locks the piece. Space still drops and locks immediately. A mask in the input scanner suppresses held S across spawn or swap until release.

The emulator tests on both machines sample the first four soft steps, check the gravity remainder during and after S, exercise both horizontal directions and check locks on a stack and on the floor. They also check holding S across a lock and pressing it again after release.

Each shift starts at level 00. The level equals the lifetime row count for that shift divided by ten, rounded down and capped at 20. A clear from 8 to 12 rows leaves 8 to reach level 02. Clearing 200 rows reaches the top speed. Further clears still score and the level stays at 20 even if the three-digit shipment counter wraps.

The reference is normal Game Boy A-Type v1.1. [TetrisWiki](https://tetris.wiki/Tetris_%28Game_Boy%29) gives the frame intervals and first promotion threshold of ten times the starting level plus ten lines. [The version comparison](https://gamertagmythras.com/blog/tetris/tetris-game-boy-explained) distinguishes the earlier Japanese release. DROP100 always starts at zero. [The build](../tools/game.py) multiplies each interval by 256 / 59.73 and rounds once to the nearest timer tick. Levels 14–15, 16–17 and 18–19 intentionally share rates. The table gives nominal intervals before rendering delays.

| Level | Cleared rows | Reference frames per row | DROP100 ticks | DROP100 ms per row |
|---|---:|---:|---:|---:|
| 00 | 0 | 53 | 227 | 887 |
| 05 | 50 | 33 | 141 | 551 |
| 10 | 100 | 10 | 43 | 168 |
| 15 | 150 | 6 | 26 | 102 |
| 20 | 200 | 3 | 13 | 51 |

The game strobes active-low port B9h and reads E8h, restoring the latch before enabling interrupts. PA1 bits 0–2 carry A, S and D. Bits 6 and 7 carry J and K. PA2 bit 1 is W. PA0 bit 6 is M. PA6 bit 0 is Space and bit 7 is Enter. Enter is the only hold key. C has no gameplay action and remains available during initials entry. The code accumulates edge bits during display traffic and handles rotation, motion and descent together. Rapid identical edges can merge within one rendering pass. A and D cancel when sampled together. The stock ROM scan continues and its typeahead counter FFAAh is cleared to avoid replaying game commands at the BASIC prompt. The interrupt-masked scans keep the ROM scanner off the shared latch during each transaction. Ghosting, switch bounce and electrical settling need a physical test. The Rust matrix model combines the selected strobes without ghost paths.

The fixed game uses the [72-bar reduction](../music/nes.py) from the supplied sheets. Polling advances the score by two units per RTC tick or three when the stack reaches row 14. A sixteenth lasts 51 units. The 81C55 generates the pitch independently through BC/BD and B8. Port BA selects the timer output. Rests, pause, mute and exit restore the saved port and call the ROM serial timer routine at 6E83h. The music shares the serial clock, so avoid serial traffic during play. Long interruptions of polling can affect timing. Successful rotations and placements briefly select direct speaker drive on PB2. The routine saves port BA, toggles PB5 two or six times and restores the latch while the pitch timer continues running. Interrupts are masked for approximately 0.4 ms per turn or 1.2 ms per placement, estimated from 32 delay iterations per edge at 2.4576 MHz. M gates both effects and music.

The ROM's own keyboard sound setting is untouched. No timer vector changes, power configuration writes or raw disk access occur in gameplay. The existing ROM auto-off path and timer renewal routine at 1BB1h remain in control. Test extended idle, suspend and resume on hardware before release. The Mac client uses a bounded audio worker so an unavailable audio device cannot stall video. Speaker capture was verified in emulation. Physical listening remains open.

### Measured latency in simulation

The harness closes the A key at 32 offsets separated by 317 requested CPU cycles, both at the main loop and after entering the renderer for a clockwise turn. It observes the sampled held bit, then checks for the complete shifted four-crate footprint on the DVI character plane approximately every 0.1 ms. Measurements include CPU, interrupt and firmware time. Mac event delivery, desktop refresh and CRT scanout are outside the measurement.

| Host and path | Median sample | Maximum sample | Median visible | Maximum visible |
|---|---:|---:|---:|---:|
| [100](input-100.csv) idle | 2.33 ms | 4.70 ms | 3.02 ms | 5.40 ms |
| 100 turning | 2.63 ms | 4.28 ms | 27.89 ms | 30.08 ms |
| [102](input-102.csv) idle | 2.22 ms | 6.54 ms | 2.91 ms | 15.19 ms |
| 102 turning | 2.83 ms | 4.83 ms | 26.18 ms | 28.18 ms |

## M3 • Native game

The seven tetrominoes have four normalized orientations each. The build generates coordinates and previews from the [seven unique tile assignments](tiles.png). The harness verifies every shape retains its preview glyph while moving, rotating and after locking. The 8085 draws randomly without replacement from a bag using a 16-bit Galois LFSR advanced while waiting for Space. This is timing-dependent and repeatable with identical input. The collision routine validates four candidate indices before committing any position. Rotation tries the current origin, then horizontal offsets of −1, +1, −2 and −3. A failed descent locks immediately. A drop pressed during a lock before the new cargo is presented is discarded. A bottom-up compactor handles several rows in one pass. Scoring uses ASCII decimal carries. The six-digit score and three-digit shipment counter wrap at their field limits.

The renderer temporarily stamps the live piece into the settled board, compares the entire bay with the shadow and removes the temporary ink from RAM. This preserves collision data. Changes on the same row share a cursor command. The instrument panel updates at spawn and swap. Hold uses the first two unused bytes after the 228-cell board. The empty slot is 7, with a zero preview mask. Locking re-enables hold. No diagnostic readback runs in the frame loop. A final fence completes exit to the Disk BASIC caller.

| Portable addresses | Purpose |
|---|---|
| C000–C7C2 | 1,987 bytes of native code, entry C000h |
| C7C3–CCD7 | 1,301 bytes of gravity, panel, shapes, preview, sound and UI data |
| D400–D4E3 | 228-byte settled board and temporary active layer |
| D4E4–D4E5 | Held piece and hold-used flag |
| D4F9–D4FA | Four-line effect timer and mode saved on quit confirmation |
| D500–D5E3 | 228-byte shadow |
| D600–D646 | 71 bytes of timer, key, bag, pose, score and game state |

The body is 3,288 bytes and workspace totals 531 bytes. BASIC owns the stack below C000h. No dedicated stack is allocated or high-water mark established. CLEAR reserves more than the used region. The code checks HIMEM C000h and width 80 before touching workspace. These checks do not validate memory ownership before loading. The build generates build/drop.map. The archived M3 release predates music. Use the [relocatable disk](../releases/relocatable/README.md) for the compact version.

## Verification

Run `make check-game` for the game suite, `make test` to include the M1 benchmarks, or `make build/Play && ./build/Play --smoke` for the self-closing Mac window test. Disk generation formats a new in-memory drive 1 using the original FORMAT utility, then uses SAVEM. A fresh Model 100 loaded the file with LOADM, matched every byte and reached the start screen. The Model 102 tests used the CO payload directly.

Both ROM runs checked all 28 orientations against independent coordinates, out-of-bounds and occupied positions, 100 shuffled bags, 200 randomized compactions, simultaneous keys, rapid taps, held movement, gravity, pause, confirmation, sound state, one through four rows, a two-placement chain, all 21 levels and their displayed digits through 210 simulated row clears, the level cap, restart at 00, invalid entry conditions and two exits with relaunch. Forced positions and compaction cases use cloned RAM fixtures. In 240 keyboard-driven iterations per ROM the harness compared committed board, shadow, DVI text, preview, score and shipments. The 100 ran 240 hard drops and 13 restarts. The 102 ran 240 hard drops and 12 restarts. The tests check intact executable bytes, vectors and original drive 0 contents on exit. The [screenshot](game.png) comes from the actual emulator framebuffer. The Mac smoke run completed start, move, rotate, drop and confirmed quit in 58 frame requests. Physical verification remains open.
