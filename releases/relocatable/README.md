# DROP100 1.1.1 for the Model 100 and 102

By George M. Rimakis

[Game disk](DROP100.m100dvi.img) · [Menu](../../docs/menu.png) · [Example scoreboard](../../docs/scores.png)

The game runs below the existing HIMEM. Save your BASIC work before launching. Use a writable copy of the game image and back it up before replacing it with a new version.

## Menu and scores

- **A / D** select level 0–20. Every ten cleared lines raises the level by one until level 20.
- **M** switches music A/B. Only the selected version loads.
- **H** shows the top ten. **Space** returns.
- **Space** loads the game. Press **Space** again at the title to start. **Q** leaves the menu.

Press **Space** at game over to submit that round and return to the menu. **Q then Y** ends the current round and returns to the menu after score handling. Press **Q** on the menu to exit to BASIC. A positive score higher than the last slot qualifies. Earlier entries win ties. The cursor blinks only when entering initials. Type three letters to save automatically, use Backspace before the third letter or press Space to skip. All levels share the same ten places. The released table starts empty.

Leave the game disk mounted until the menu or BASIC prompt returns. Disk BASIC reads and rewrites D100HI.DO on the launch drive outside gameplay. A missing or invalid table disables saving. A disk error during saving can lose scores. Keep a spare copy. Never swap disks while the game is running.

## Controls and scoring

Place pieces to fill 12-block lines. Each placement earns 10 points. Clearing one, two, three or four lines adds 100, 400, 900 or 1,600 points. Each prior consecutive clearing placement adds 50 more, capped at 99. The level rises every ten lines until level 20.

| Keys | Action |
|---|---|
| A / D | Move left / right |
| S / Space | Soft drop / hard drop |
| J / K | Turn counterclockwise / clockwise |
| Enter | Hold or swap once per placement |
| P / M | Pause or resume / toggle music and clicks |
| Q then Y or N | End the round or cancel |

Hold **S** to drop quickly. While holding **S**, press **A** or **D** to slide at normal gravity. Release the direction to resume soft drop. A piece locks when the next downward step is blocked. **Space** places it immediately. Release and press **S** again to soft drop a new piece.

Z still turns left. X and W turn right. First hold takes the next piece. Swapping leaves Next alone. Returning pieces start at the top in their original orientation.

## Music and effects

[Music A loop](koro.wav) · [Music B loop](sugar.wav) · [Four-line clear](clear4.wav)

Each theme plays its own game-over ending once at normal tempo. [Hear A](endA.wav) or [hear B](endB.wav) coming out of fast play. Space can skip the ending.

A four-line clear briefly interrupts the music with a rising sound. The music resumes from the same position.

[Listen to a Model 100 emulator capture](row14.wav). Music starts with the game. At about 7 seconds a placement reaches row 14 and switches to 1.5×. At about 13 seconds a clear drops the stack to row 13 and restores normal speed. Rows count from the bottom. The falling piece does not count. Listen for the short rotation clicks around 1.5 and 3 seconds and the longer placement click at 7 seconds. M toggles music and clicks together. P pauses both game and music. Avoid simultaneous serial transfers because the timer drives the speaker.

## Gotek

Use [DROP100.m100dvi.img](DROP100.m100dvi.img) with the m100dvi profile in either slot. [HFE](DROP100.HFE) is another encoding of this disk. Copy only one file to the USB stick. This is a data disk. Save your BASIC work and boot Disk BASIC with your system disk first.

- **Drive 0** — Wait until the drive is idle, switch to DROP100 and enter `RUN"0:DROP"`. Reselect the system disk before rebooting.
- **Drive 1** — Keep the system disk in drive 0, select DROP100 in drive 1 and enter `RUN"1:DROP"`.

The launcher reads the menu and the chosen game into the same memory. The menu reloads from disk before score entry, including on quit. Allow a few seconds after pressing Y.

Run `make gotek` to build the disk in build/. The generator follows the DVI FORMAT interleave and emits writable [HFE v1](https://hxc2001.com/floppy_drive_emulator/HFE-file-format.html) with 40 single-sided MFM tracks at 250 kbit/s and 300 rpm. It checks both CRCs for every sector and compares the decoded image with the raw disk. Both slots were tested in emulation. Physical Gotek playback remains unverified.

## Play from disk

1. Back up RAM and save your current BASIC program. **Disk RUN replaces the current program and clears variables before DROP can check anything.** This applies even if the loader subsequently refuses to play.
2. Start with a Model 100 or 102 with at least 16 KB of RAM and about 5 KB free in stock 1984 Disk BASIC. Leave its system disk in drive 0. Mount [PLAY.DAT](PLAY.DAT) as the raw 184,320-byte data disk in drive 1. Use a copy or a separate disk. Writing a whole image over another disk destroys its files.
3. At the BASIC prompt, enter the following command. Skip all fixed-build CLEAR, LOADM and CALL steps.

```basic
RUN"1:DROP"
```

Choose a level and music. After Space, loading to **SPACE TO START** took about 7.1 seconds in emulation. Press **Space** to start. Use the controls above. Press **Q**, then **Y** to end a round. From the menu press **Q** to return to BASIC. Normal exit frees the arrays and removes the temporary loader. Use `RUN"1:DROP"` again to replay. The launcher restores the tested LCD 40 or CRT 80 mode. It does not preserve screen contents, typeahead, variables or a suspended BASIC session.

No installation or RAM filename is required. [DROP.BA](DROP.BA) is included for emulator testing. If explicitly installed as a named RAM file, it stays installed and uses drive 1 for all disk files. Use the disk command above for automatic removal. Use the matching disk for this release. Music A loads MUSA.DO and music B loads MUSB.DO. Each file includes the game and its selected score. Do not mix versions or edit the tokenized loader.

## Compatibility limits

- **Minimum installed RAM is 16 KB.** We tested the Model 100 in emulation with 16, 24 and 32 KB and the Tandy 102 with 32 KB. The 8 KB Model 100 could not launch the game. An 8 KB Model 100 with one Radio Shack 8 KB upgrade (26-3816) meets the minimum. [1984 Radio Shack catalog](https://www.worldradiohistory.com/Archive-Catalogs/Radio-Shack/Radio-Shack-1984-367.pdf#page=180)

- Budget about 5 KB free in BASIC before launch. The loader and game occupy at most 4,093 bytes, depending on alignment. BASIC needs additional working room. DROP tests for 3,750 bytes free **after** loading. BASIC can run out of space before it reaches that test. If memory is short, stop. Never raise HIMEM to force a fit.
- If you see **CHECK DISK** or a disk error, check that the selected drive has the matching disk with UI.DO and both game files. Use a known good copy.
- A hook warning means the loader could not verify its environment. Leave the hooks alone. There is no fallback to a fixed address.
- The protection assumes installed programs have properly reserved their memory. Software hidden below HIMEM in BASIC's free space, patches outside the checked ranges, and residents that depend on fixed RAM file addresses remain risks. BASIC can move files as programs change size. Starting Disk BASIC itself can affect an existing installation. DROP has no control over that step.
- Tested with emulated CPUs, system ROMs and DVI firmware. Physical hardware, Gotek, arbitrary active extensions and interrupted launches remain unverified. See [relocation research and tests](../../docs/relocation.md).
