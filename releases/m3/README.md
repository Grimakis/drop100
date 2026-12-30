# DROP100 • Central Freight • M3

The night shift has started. Guide each arriving load into Dock 07. When all twelve spaces in a row are occupied, the warehouse dispatches the row and lowers everything above it. Keep the top of the bay clear for the next delivery.

## Start on the development Mac

Double-click [Play.command](../../Play.command) in Finder or run `make play` in the project root. The launcher builds from source with the sibling emulator and ROMs listed in the [project README](../../README.md). It starts a disposable 32 KB Model 100. The built-in screen reference uses the Model 100 legends. On the Mac use the physical US key positions. Keep the game window in focus and pause before changing applications.

## Controls

| Key | Function |
|---|---|
| Space | Start a shift, place the current cargo immediately, or start again after a full bay |
| A, D | Move left or right one space. Hold for automatic movement. |
| Z | Quarter turn counterclockwise |
| W or X | Quarter turn clockwise |
| S | Accelerate descent |
| P | Pause and resume |
| M | Toggle the game's rotation and placement clicks |
| Q | Request exit. Y confirms and N cancels. |

Each shape keeps its own M17 character from preview through placement. The next load appears on the right. Each shuffled group contains I, O, T, J, L, S and Z exactly once. When the next load cannot enter, the bay is full. Press Space for another shift. The best score survives retries in the same session and resets on exit.

![The seven cargo patterns and their hexadecimal codes](../../docs/tiles.png)

Every placement earns 10. Dispatching one, two, three or four rows adds 100, 400, 900 or 1,600 points. Each prior consecutive scoring placement adds another 50. A placement with no dispatch breaks the chain. Every fifth row raises the speed, up to level 100. Clear 495 rows to reach top speed. Play continues at that speed until the bay fills. A new shift starts at level 001.

## Native files and Disk BASIC

[DROP.CO](DROP.CO) includes a six-byte Model 100 header. [DROP.DAT](DROP.DAT) is a 184,320-byte raw **data disk** with one machine-language file. It needs the original boot disk separately. It is not an HFE, a boot disk or a file to copy directly into BASIC.

**Use a fresh emulator for the verified procedure.** A physical Model 100 and Gotek have not been tested. On an existing machine, back up RAM and disks first. CLEAR discards BASIC variables. LOADM writes into memory before the game's entry checks run. Do not load if any resident extension or user data occupies the reservation, or if the storage layout is unknown. Never increase a lower HIMEM to make this fit.

1. Mount the original 1984 system disk in drive 0 and DROP.DAT in drive 1. Boot a 32 KB Model 100 into Disk BASIC.
2. On a clean test machine type each command below, waiting for Ok each time. Stop on any error. Check that LOADM reports Top 49152, End 52241, Exe 49152 before CALL.

```basic
CLEAR 256,49152
SCREEN 1
WIDTH 80
LOADM"1:DROP"
CALL 49152
```

3. Q then Y returns to the CRT BASIC prompt. In the Mac launcher the window closes. In Disk BASIC use `CALL 49152` again while the reservation remains intact. To leave BASIC, use `SCREEN 0` and `MENU`. The game does not restore a previous HIMEM or start MENU automatically.

This milestone uses a session record, basic click effects and a single CRT. Disk-backed scores, the full effects set, LCD enhancements and the release installer remain future work. No original ROMs or system disks are supplied.
