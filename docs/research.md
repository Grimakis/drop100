# Hardware and design log • 29 December 2026

## M0 — Evidence and reuse

* Radio Shack's [DVI owner’s manual](https://ftp.whtech.com/club100/doc/dvi.pdf), printed pp. 13, 25–26 and appendix B pp. 60–62, covers SCREEN and WIDTH, the Disk BASIC reservation, filename limits and the character tables. SCREEN 1 suppresses the labels. SCREEN 1,1 requests labels. WIDTH 80 gives 25 rows. MENU remains on the portable LCD. The six-character stem rules out DROP100 (seven). Use DROP.CO in RAM and account for Disk BASIC's machine-language separator when building installation media.
* [Service manual, chapter 4](https://manualzz.com/doc/19742277/radio-shack-disk-video-interface-service-manual), especially the clock generator, CRT controller and figures 4-8 through 4-12, describes the 16 MHz source, 4 MHz Z80, M17 addressing, attribute logic and access gating. Its retrace prose is ambiguous. Timing sensitivity is quantified in [the bench log](bench.md).
* The sibling rust-m100-core/docs/hardware/dvi.md identifies the [M17 CG.bin dump](https://tandy.wiki/File:M17_CG.bin) locally as roms/dvi/m17.rom. It also identifies the [M40 boot ROM](https://tandy.wiki/File:M40_P.bin) and 1984 disk. M40 boots the DVI. The display handler runs from Z80 RAM loaded from disk. Replacing the disk firmware would change the experiment.
* DVI-Scroll/stock is the reconstructed Z80 disassembly. Each build assembles its 19 modules and compares the 128-byte loader at disk 0080h and 3,072-byte payload at 1300h with DVI.DAT, then checks the complete disk. No scrolling patch, overlay or CP/M layer is used. No separate CP/M project was apparent among the sibling checkouts.
* GTDVI/terminal.asm showed the host ready mask, direct display path, separate Disk BASIC cursor bookkeeping and output ring. history.asm showed mode-1 readback. tests/main.rs demonstrated stock boot and keyboard playback. We use its assembler as a build dependency. The probe owns the CRT temporarily and avoids GTDVI's option-ROM gate and serial ring.
* TextSweeper at 20a9b454a5f87065fa07b36554ea0bf261c37129 uses a BASIC front end and mode-dependent board sizing in src/TSWEEP.DO. Its 64 × 24 option is a game layout, not a hardware limit. VirtualT/src/m100rom.h supplies system symbols checked against the ROM and running machine. The local Rust core provides the loop including CPU, RTC, keypad, PPI, floppy and CRT. Its sibling checkout lacks Git metadata. Pin the hashes below for comparison.

### SHA-256 inventory

| File | SHA-256 |
|---|---|
| m17.rom | 511227ffb694b7e9fc2d48754c68c44e76218bac7cfc38626c7a91e503fcfa14 |
| m40.rom | 08c84138e082ce31cfc226dce3268edc6e911180bad63961fec00397b122527b |
| DVI.DAT | 4002041c78fb658e15591e3a033dc5c4a0d35cfff85764f0b6aa8e634c4efd1b |
| M100rom.bin | b09d6363c6dd01d785e9ae113d38c65f81e41023e6d1fbb6cb3cbd034e39bec3 |
| M102rom.bin | 7496a8e45305e2b81de44659a18bc06f726893a1d333ef627d26b9b9106c3766 |
| model100-core/src/lib.rs | c56f3a94506decb648408bc581172aabbb74912e9c887452c6289e32b23e6bbf |
| tandy-dvi/src/lib.rs | 3bccb088539ba20785f81b643ca0f03a4ab913551608907a540fa1d8c16fbaa1 |

## M0 — M17 and the actual display

The 4,096 bytes contain two different 256-slot banks. The first has 219 distinct rasters, the second 218. A0–A2 select the scanline and A3–A10 select the character. The service manual specifies 2 KiB in use. The emulator reads the lower half. Neither the firmware nor the model exposes a bank selector. Treat [bank 1](m17-1.png) as inventory only. Confirm the board strap and font against an actual CRT before claiming physical verification.

[Bank 0](m17-0.png) uses byte offset 8 × code + row, top to bottom, bit 7 at left. Each 8 × 8 cell can light all 64 dots. Capital A occupies 6 × 7, with side bearings and a blank bottom row. Lowercase descenders can reach row 8. No extra dots or scanlines separate cells. EFh fills all eight rows, F1h joins neighboring horizontal lines. The emulator and ROM decoder agree on every extended cell in both widths. This checks implementation consistency, not physical wiring.

| Bytes | Stock mode 0 |
|---|---|
| 00–1F | Control dispatch or ignored. Blank ROM slots. 1B starts an escape. |
| 20–7E | ASCII range with M17 artwork. |
| 7F | Erase previous character. |
| 80–DF | Symbols, arrows, suits, fractions and accented characters. |
| E0–EF | Blank, quadrant combinations, halves and solid. |
| F0–FA | Line junctions and corners. |
| FB–FE, FF | Four triangles and alternating AA/55 stipple. |

All 128 high bytes reached character RAM unchanged through the PPI in 40 and 80 columns. This does not establish the same through BASIC PRINT. The stock tables and parser in display.asm, escape.asm and tables.asm send 20–7E and 80–FF directly to print_glyph. Attribute RAM at C000h and character RAM at E000h are separate 2 KiB planes **on the Z80**. Attribute bit 1 XORs the raster and bit 0 low enables blink. ESC p/q set/clear inverse for subsequent writes. ESC e/f enable/disable blink. ESC Q/P hide/show the cursor. ESC Y takes row then column with a 20h bias. ESC c/d reset 40/80-column geometry. ESC T/U reserve/release the last row and ESC V/W inhibit/allow scrolling. The program uses ESC V to fill the final position without scrolling.

The CRTC tables set R1 to 40 or 80, R6 to 25 and R9 to 7. Dividing the 16 MHz dot clock by two in 40 columns doubles horizontal pitch. The active rasters are 320 × 200 and 640 × 200. A 4:3 active picture gives a character width/height of 25 × 4 / (3 × columns). Two characters at 80 columns give 0.833, three give 1.25, one at 40 gives 0.833. A 2.4-character average could be square but alternating widths would change silhouettes during motion. Choose the uniform two-character unit, then check physical active area and overscan. CRT tint, focus and geometry are illustrative.

## M1 — Decisions and open work

1. Use the stock 8255 display stream. Wait for (IN 82h AND A7h) = 80h, write mode 0 to 81h, then the byte to 80h. link.asm queues up to 43 bytes. Mode 1 reads a line with k or a screen with K. Mode 3's command table provides disk operations and a no-op. No supported bulk VRAM write was found. ESC E can clear faster than sending spaces. Keep it out of gameplay.
2. Select [Dock](dock.png) for the prototype only. [Wide](wide.png) uses three columns with inverse spaces and ASCII patterns. [Manifest](manifest.png) uses a left bay and matched punctuation. Dock gives stronger contrast with a shorter write. Stipple may shimmer on composite video. Verify it alongside solid, paired brackets and E5/E6 on a CRT.
3. Keep the native renderer independent of the scripted trajectory. It compares 228 repeated-glyph entries to 228 shadow entries, maps logical (x,y) to (28+2x,3+y), and emits one ESC Y per contiguous changed run. A dirty run can include both erases and solids. Two full-screen character planes alone cost 4,000 bytes, before attributes. In M1 the static pile is part of the panel beneath the movement region. The 84 sets of five offsets are generated offline. A future game should supply tile indices for the entire field, including placed cargo, with a two-glyph lookup for unequal pairs. Keep the cold panel separate.
4. An initial readback and pacing gap produced a 42.6 ms key sample in development. Poll between rows, before byte submission, periodically during handshake waits and readback, and during pacing. Keep ROM interrupts enabled outside short matrix transactions. Defer repeat policy, ghosting tests, simultaneous controls, independent gravity and shutdown testing to M2. The ROM divider changes are useful for this demo but lose time under load. Evaluate an elapsed-tick accumulator before choosing the game clock.
5. Direct output bypasses the LCD and the BASIC cursor mirror. A separate LCD status surface is plausible from GTDVI's precedent. Keep the CRT self-contained. Confirm LCD calls, speaker latch sharing and restoration before adding them. Defer writable disk tests to a scratch image and native file operations. No scores are persisted here.
