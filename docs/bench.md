# M1 benchmark and verification

## Scope

The program under test is [PROBE.CO](../lab/PROBE.CO). The Rust observer times guest instruction addresses in [the map](../lab/probe.map) at 2,457,600 host T-states/s. The DVI runs original M40 startup and disk-loaded code on a simulated 4 MHz Z80. The host executes the actual Model 100 or 102 ROM with RTC interrupts. Wall time on the Mac is irrelevant.

| Profile | Results | Operation traces | Key traces |
|---|---|---|---|
| Model 100 | [summary](100.md) | [CSV](100.csv) | [CSV](100-keys.csv) |
| Model 102 | [summary](102.md) | [CSV](102.csv) | [CSV](102-keys.csv) |
| Short write window | [summary](stress.md) | [CSV](stress.csv) | [CSV](stress-keys.csv) |

**Submit** runs from operation entry until the final host routine returns to its end marker, including local setup, loops, keyboard work and waits. **Ack** runs from the same start through receipt of the width byte from a mode-1 lowercase k request. A mode change waits for queued display work. This includes synchronization and position-dependent line lookup. It bounds completion in the firmware and cannot measure the beam, phosphor or key-to-photon latency. Baseline sends an empty stream. No baseline was subtracted. Each read then consumes the complete line and attribute payload. That remaining cost and the pacing wait are included in successive frame intervals. Remove diagnostic readback from the eventual hot path.

## Workloads and interpretation

* Eight passes each time one A, absolute (row 12, column 28), ESC p then ESC q, that pair surrounding two spaces, two EFh blocks, 24 X characters, 64 S characters directly, then 64 R characters through ROM 4B44h with the Disk BASIC hook active. Both 64-byte loops include matrix polling. Margins, cursor bookkeeping and interrupts are part of this workload. This is a comparison of usable paths, not intrinsic per-byte bus timing.
* Model 100 medians to ack give 4,528 characters/s for direct bursts and 1,240 through the ROM. The EFh pair took 0.890 ms against 1.763 ms for inverse spaces. A full redraw homes and writes 2,000 F bytes, checked across all 25 rows. It took 428.145 ms once. ESC E clears in 22.357 ms median across three trials. Drawing the static panel once took 178.474 ms. Repeat long operations on physical hardware before relying on these values.
* Motion includes erasing five old entries, stamping five new ones, comparing all 228 and writing just the differences. Actual display traffic ranged from 22 to 36 bytes, averaging 31.17 per frame. The observer compares the byte sequence with an independently grouped set difference, then compares all 128,000 pixels against a reference built directly from the intended scene and M17. This catches wrong coordinates, stale cells, extra cursor positioning, attributes and cursor ink. The trajectory and expected scene share design data. This test does not validate collision or rotation rules.
* The display rate uses the first and last ack across 83 intervals. Each frame waits four changes of FF8Fh after readback. ROM 7055h decrements this keyboard-scan divider and reloads 3. No interrupt vector is replaced. A rate from the reciprocal of a single render duration would overstate sustainable performance.
* Key tests clone the running machine at the first full, animate, sequential and rom64 operations. PA6/KR0 closes after requested delays of 0, 250, 1,000, 5,000, 12,000 and 20,000 T-states, rounded to instruction boundaries. Two more replays inject immediately after the sample beginning the longest observed internal gap during fill and motion respectively. The observer measures cycles to storage of the active bit at CEE4h. The poll saves port B9h, selects BFh, reads E8h active low, and restores B9h with interrupts masked briefly. No key debounce or response action is included. The gap column covers entry through submit including edges. A sampled maximum is not a universal worst case. The matrix model lacks electrical ghosting and settling.
* Stock tandy-dvi asserts status bit 5 for 4,096 of 66,556 Z80 cycles per field. The firmware defers dequeue while that bit is high. The [service manual](https://manualzz.com/doc/19742277/radio-shack-disk-video-interface-service-manual) describes a display interlock. As a sensitivity check, tools/stress.py asserts the bit for 200 visible lines × 256 cycles per line (128 character clocks × 8 dots at 16 MHz, with a 4 MHz Z80). All ROMs and firmware remain unchanged. The alternate result of 22.57 updates/s and a 1.022 s full fill shows the risk in long redraws. Neither profile establishes actual signal polarity, BUSRQ waits or CRT timing.

## Lab memory map

Hex addresses refer to the portable. The CO header is six little-endian bytes for load, size and entry. The 2,211-byte body starts and enters at C000h. The file is 2,217 bytes.

| Range | Bytes | Use |
|---|---:|---|
| C000–C22E | 559 | 8085 routines and generated workload wrappers |
| C22F–C6F9 | 1,227 | Initializers, test data and panel stream |
| C6FA–C8A2 | 425 | Previous empty stamp plus 84 five-entry frames |
| CC00–CCE3 | 228 | Desired moving layer |
| CD00–CDE3 | 228 | Previous moving layer |
| CEE0–CEE4 | 5 | Caller SP, trials, frame countdown, sampled keys |

The remaining gaps are unused. Workspace totals 461 bytes. No private stack is allocated. The probe borrows BASIC's stack below C000h, saves SP for link timeout recovery and returns with RET. The observed SP at finish was BCE0h (decimal 48352). Deepest ROM/interrupt stack usage is unmeasured. Disk BASIC starts at E397h in the manual's Model 100 diagram. The test reserves C000h up to that boundary, a larger reservation than the bytes used. The CO loader itself does not reserve workspace.

## Launch boundaries

Run `make test` on the Mac for the verified procedure. On each fresh virtual machine the harness boots the disk, enters BASIC, issues `CLEAR 256,49152`, `SCREEN 1`, `WIDTH 80`, checks F5F4h and columns, then injects just the CO payload into reserved RAM and types `CALL 49152`. A bounded run must finish with an empty CRT except for Ok and a byte-identical disk. Normal exit leaves 80 columns, cursor shown, normal ink, scrolling enabled and labels off. Timeouts unwind the caller stack but cannot repair an interrupted readback. The on-machine probe does not print timing figures. The observer supplies those.

Never issue this CLEAR sequence blindly on a populated machine. It discards BASIC variables and can conflict with other code or files. There is no tested physical loader, ownership preflight, general state restoration, MENU exit or inactivity handling yet. For physical validation use a backed-up dedicated test configuration only after verifying the entire reservation and loader. Compare the extended chart, corner visibility, font bank and checker pattern in both widths. Time identical bursts and PA6 transitions externally if instrumentation is available. Check the last row, scroll lock, cursor, keyboard state and file inventory before and after repeated runs. No disk writes are needed for these display tests.
