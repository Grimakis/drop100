# M2 and M3 engineering log

## M2 • Timing and input

The US Model 100 and 102 timer handler at 1B32h decrements F92Fh and reloads 125. The emulator delivers RST 7.5 from the RTC at 256 Hz. The game subtracts successive samples modulo 125 and saturates independent horizontal repeat, soft drop and gravity countdowns at zero. Its idle loop and DVI waits poll the same clock. A stalled interval of 125 ticks or more can lose time. A delayed update takes one step rather than catching up multiple steps. The first normal fall takes 184 ticks, the fastest 12. A held direction repeats after 50 ticks and then every 16 ticks. S repeats after 11 ticks. Rotation and placement use press edges. Pausing blocks movement and resume starts a fresh gravity interval.

Each shift starts at level 001. Every five dispatched rows, the gravity interval decreases by three ticks through level 025, two through level 050 and one through level 100. Later clears still score. The HUD prints three digits at every level.

| Level | Rows cleared | Timer ticks per step | Nominal ms per step |
|---|---:|---:|---:|
| 001 | 0 | 184 | 719 |
| 025 | 120 | 112 | 438 |
| 050 | 245 | 62 | 242 |
| 075 | 370 | 37 | 145 |
| 100 | 495 | 12 | 47 |

The game strobes active-low port B9h and reads E8h, restoring the latch before enabling interrupts. PA1 bits 0–2 carry A, S and D. PA2 bit 1 is W. PA0 bit 6 is M. PA6 bit 0 is Space. The code accumulates edge bits during display traffic and handles rotation, motion and descent together. Rapid identical edges can merge within one rendering pass. A and D cancel when sampled together. The stock ROM scan continues and its typeahead counter FFAAh is cleared to avoid replaying game commands at the BASIC prompt. The two small interrupt-masked sections keep the ROM scanner off the shared latch during each transaction. Ghosting, switch bounce and electrical settling need a physical test. The Rust matrix model combines the selected strobes without ghost paths.

The game uses paired ROM 7676h speaker transitions with a short pulse interval. M gates these clicks. The ROM's own keyboard sound setting is untouched. No music, timer vector changes, power configuration writes or raw disk access occur in gameplay. The existing ROM auto-off path and timer renewal routine at 1BB1h remain in control. Test extended idle, suspend and resume on hardware before release. The Mac client uses a bounded audio worker so an unavailable audio device cannot stall video. Audible output has not been confirmed here.

### Measured latency in simulation

The harness closes the A key at 32 offsets separated by 317 requested CPU cycles, both at the main loop and after entering the renderer for a clockwise turn. It observes the sampled held bit, then checks for the complete shifted four-crate footprint on the DVI character plane approximately every 0.1 ms. Measurements include CPU, interrupt and firmware time. Mac event delivery, desktop refresh and CRT scanout are outside the measurement.

| Host and path | Median sample | Maximum sample | Median visible | Maximum visible |
|---|---:|---:|---:|---:|
| [100](input-100.csv) idle | 2.20 ms | 4.53 ms | 9.66 ms | 11.30 ms |
| 100 turning | 2.69 ms | 4.22 ms | 15.03 ms | 21.25 ms |
| [102](input-102.csv) idle | 2.20 ms | 6.47 ms | 11.44 ms | 13.66 ms |
| 102 turning | 3.07 ms | 5.08 ms | 25.90 ms | 27.91 ms |

## M3 • Native game

The seven tetrominoes have four normalized orientations each. The build generates coordinates and previews from the [seven unique tile assignments](tiles.png). The harness verifies every shape retains its preview glyph while moving, rotating and after locking. The 8085 draws randomly without replacement from a bag using a 16-bit Galois LFSR advanced while waiting for Space. This is timing-dependent and repeatable with identical input. The collision routine validates four candidate indices before committing any position. Rotation tries the current origin, then horizontal offsets of −1, +1, −2 and −3. A failed descent locks immediately. A drop pressed during a lock before the new cargo is presented is discarded. A bottom-up compactor handles several rows in one pass. Scoring uses ASCII decimal carries. The six-digit score and three-digit shipment counter wrap at their field limits.

The renderer temporarily stamps the live piece into the settled board, compares the entire bay with the shadow and removes the temporary ink from RAM. This preserves collision data. Changes on the same row share a cursor command. The instrument panel updates at spawn. No diagnostic readback runs in the frame loop. A final fence completes exit to the Disk BASIC caller.

| Portable addresses | Purpose |
|---|---|
| C000–C720 | 1,825 bytes of native code, entry C000h |
| C721–CC11 | 1,265 bytes of panel, shapes, preview and UI data |
| D400–D4E3 | 228-byte settled board and temporary active layer |
| D500–D5E3 | 228-byte shadow |
| D600–D640 | 65 bytes of timer, key, bag, pose, score and game state |

The body is 3,090 bytes and workspace totals 521 bytes. BASIC owns the stack below C000h. No dedicated stack is allocated or high-water mark established. CLEAR reserves more than the used region. The code checks HIMEM C000h and width 80 before touching workspace. These checks do not validate memory ownership before loading. See the [map](../releases/m3/drop.map) and [installation notes](../releases/m3/README.md).

## Verification

Run `make check-game` for the game suite, `make test` to include the M1 benchmarks, or `make build/Play && ./build/Play --smoke` for the self-closing Mac window test. Disk generation formats a new in-memory drive 1 using the original FORMAT utility, then uses SAVEM. A fresh Model 100 loaded the file with LOADM, matched every byte and reached the start screen. The Model 102 tests used the CO payload directly.

Both ROM runs checked all 28 orientations against independent coordinates, out-of-bounds and occupied positions, 100 shuffled bags, 200 randomized compactions, simultaneous keys, rapid taps, held movement, gravity, pause, confirmation, sound state, one through four rows, a two-placement chain, all 100 levels and their displayed digits through 505 simulated row clears, the level cap, restart at 001, invalid entry conditions and two exits with relaunch. Forced positions and compaction cases use cloned RAM fixtures. In 240 keyboard-driven iterations per ROM the harness compared committed board, shadow, DVI text, preview, score and shipments. The 100 ran 239 hard drops and 12 restarts. The 102 ran 240 hard drops and 13 restarts. The tests check intact executable bytes, vectors and original drive 0 contents on exit. The [screenshot](game.png) comes from the actual emulator framebuffer. The Mac smoke run completed start, move, rotate, drop and confirmed quit in 58 frame requests. Physical verification remains open.
