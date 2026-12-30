# M2 and M3 engineering log

## M2 • Timing and input

The US Model 100 and 102 timer handler at 1B32h decrements F92Fh and reloads 125. The emulator delivers RST 7.5 from the RTC at 256 Hz. The game subtracts successive samples modulo 125 and saturates independent horizontal repeat, soft drop and gravity countdowns at zero. Its idle loop and DVI waits poll the same clock. A stalled interval of 125 ticks or more can lose time. A delayed update takes one step rather than catching up multiple steps. The first normal fall takes 227 ticks, the fastest 13. A held direction repeats after 50 ticks and then every 16 ticks. S repeats after 11 ticks. Rotation and placement use press edges. Pausing blocks movement and resume starts a fresh gravity interval.

Each shift starts at level 00. The level equals the lifetime row count for that shift divided by ten, rounded down and capped at 20. A clear from 8 to 12 rows leaves 8 to reach level 02. Clearing 200 rows reaches the top speed. Further clears still score and the level stays at 20 even if the three-digit shipment counter wraps.

The reference is normal Game Boy A-Type v1.1. [TetrisWiki](https://tetris.wiki/Tetris_%28Game_Boy%29) gives the frame intervals and first promotion threshold of ten times the starting level plus ten lines. [The version comparison](https://gamertagmythras.com/blog/tetris/tetris-game-boy-explained) distinguishes the earlier Japanese release. DROP100 always starts at zero. [The build](../tools/game.py) multiplies each interval by 256 / 59.73 and rounds once to the nearest timer tick. Levels 14–15, 16–17 and 18–19 intentionally share rates. The table gives nominal intervals before rendering delays.

| Level | Cleared rows | Reference frames per row | DROP100 ticks | DROP100 ms per row |
|---|---:|---:|---:|---:|
| 00 | 0 | 53 | 227 | 887 |
| 05 | 50 | 33 | 141 | 551 |
| 10 | 100 | 10 | 43 | 168 |
| 15 | 150 | 6 | 26 | 102 |
| 20 | 200 | 3 | 13 | 51 |

The game strobes active-low port B9h and reads E8h, restoring the latch before enabling interrupts. PA1 bits 0–2 carry A, S and D. PA2 bit 1 is W. PA0 bit 6 is M. PA6 bit 0 is Space. The code accumulates edge bits during display traffic and handles rotation, motion and descent together. Rapid identical edges can merge within one rendering pass. A and D cancel when sampled together. The stock ROM scan continues and its typeahead counter FFAAh is cleared to avoid replaying game commands at the BASIC prompt. The two small interrupt-masked sections keep the ROM scanner off the shared latch during each transaction. Ghosting, switch bounce and electrical settling need a physical test. The Rust matrix model combines the selected strobes without ghost paths.

The game uses paired ROM 7676h speaker transitions with a short pulse interval. M gates these clicks. The ROM's own keyboard sound setting is untouched. No music, timer vector changes, power configuration writes or raw disk access occur in gameplay. The existing ROM auto-off path and timer renewal routine at 1BB1h remain in control. Test extended idle, suspend and resume on hardware before release. The Mac client uses a bounded audio worker so an unavailable audio device cannot stall video. Audible output has not been confirmed here.

### Measured latency in simulation

The harness closes the A key at 32 offsets separated by 317 requested CPU cycles, both at the main loop and after entering the renderer for a clockwise turn. It observes the sampled held bit, then checks for the complete shifted four-crate footprint on the DVI character plane approximately every 0.1 ms. Measurements include CPU, interrupt and firmware time. Mac event delivery, desktop refresh and CRT scanout are outside the measurement.

| Host and path | Median sample | Maximum sample | Median visible | Maximum visible |
|---|---:|---:|---:|---:|
| [100](input-100.csv) idle | 2.20 ms | 4.53 ms | 9.65 ms | 11.29 ms |
| 100 turning | 2.69 ms | 4.22 ms | 14.79 ms | 16.79 ms |
| [102](input-102.csv) idle | 2.20 ms | 6.47 ms | 11.54 ms | 13.52 ms |
| 102 turning | 2.96 ms | 4.97 ms | 25.85 ms | 27.85 ms |

## M3 • Native game

The seven tetrominoes have four normalized orientations each. The build generates coordinates and previews from the [seven unique tile assignments](tiles.png). The harness verifies every shape retains its preview glyph while moving, rotating and after locking. The 8085 draws randomly without replacement from a bag using a 16-bit Galois LFSR advanced while waiting for Space. This is timing-dependent and repeatable with identical input. The collision routine validates four candidate indices before committing any position. Rotation tries the current origin, then horizontal offsets of −1, +1, −2 and −3. A failed descent locks immediately. A drop pressed during a lock before the new cargo is presented is discarded. A bottom-up compactor handles several rows in one pass. Scoring uses ASCII decimal carries. The six-digit score and three-digit shipment counter wrap at their field limits.

The renderer temporarily stamps the live piece into the settled board, compares the entire bay with the shadow and removes the temporary ink from RAM. This preserves collision data. Changes on the same row share a cursor command. The instrument panel updates at spawn. No diagnostic readback runs in the frame loop. A final fence completes exit to the Disk BASIC caller.

| Portable addresses | Purpose |
|---|---|
| C000–C708 | 1,801 bytes of native code, entry C000h |
| C709–CC0F | 1,287 bytes of gravity, panel, shapes, preview and UI data |
| D400–D4E3 | 228-byte settled board and temporary active layer |
| D500–D5E3 | 228-byte shadow |
| D600–D640 | 65 bytes of timer, key, bag, pose, score and game state |

The body is 3,088 bytes and workspace totals 521 bytes. BASIC owns the stack below C000h. No dedicated stack is allocated or high-water mark established. CLEAR reserves more than the used region. The code checks HIMEM C000h and width 80 before touching workspace. These checks do not validate memory ownership before loading. See the [map](../releases/m3/drop.map) and [installation notes](../releases/m3/README.md).

## Verification

Run `make check-game` for the game suite, `make test` to include the M1 benchmarks, or `make build/Play && ./build/Play --smoke` for the self-closing Mac window test. Disk generation formats a new in-memory drive 1 using the original FORMAT utility, then uses SAVEM. A fresh Model 100 loaded the file with LOADM, matched every byte and reached the start screen. The Model 102 tests used the CO payload directly.

Both ROM runs checked all 28 orientations against independent coordinates, out-of-bounds and occupied positions, 100 shuffled bags, 200 randomized compactions, simultaneous keys, rapid taps, held movement, gravity, pause, confirmation, sound state, one through four rows, a two-placement chain, all 21 levels and their displayed digits through 210 simulated row clears, the level cap, restart at 00, invalid entry conditions and two exits with relaunch. Forced positions and compaction cases use cloned RAM fixtures. In 240 keyboard-driven iterations per ROM the harness compared committed board, shadow, DVI text, preview, score and shipments. The 100 ran 240 hard drops and 12 restarts. The 102 ran 240 hard drops and 13 restarts. The tests check intact executable bytes, vectors and original drive 0 contents on exit. The [screenshot](game.png) comes from the actual emulator framebuffer. The Mac smoke run completed start, move, rotate, drop and confirmed quit in 58 frame requests. Physical verification remains open.
