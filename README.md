# DROP100

A falling-block puzzle game by **George M. Rimakis**, written in 8085 assembly for the TRS-80 Model 100 and Tandy 102 with the original Disk/Video Interface.

[Download DROP100 1.1.1](https://github.com/Grimakis/drop100/releases/tag/v1.1.1) · [Player guide](releases/relocatable/README.md) · [Build notes](docs/development.md)

![DROP100 gameplay on the emulated Model 100 and DVI](docs/game.png)

## Play

You’ll need **at least 16 KB of RAM**, an 80-column CRT, and about 5 KB free in Disk BASIC. Save your BASIC work first.

1. Boot Disk BASIC with your system disk.
2. Mount a writable copy of the game disk in drive 1. Use the DVI image or the HFE, whichever your setup supports.
3. Enter `RUN"1:DROP"`. For drive 0, use `RUN"0:DROP"`.
4. Choose a level with **A/D** and music with **M**. Press **Space** to load and again to start.

## Controls

| Key | Action |
| --- | --- |
| A / D | Move left / right |
| J / K | Rotate left / right |
| S / Space | Soft drop / hard drop |
| Enter | Hold or swap |
| P / M | Pause / toggle sound |
| Q then Y | End the round |
| Q on the menu | Exit to BASIC |

The top ten scores are saved on the game disk. Keep your old disk when upgrading to preserve its scores.
