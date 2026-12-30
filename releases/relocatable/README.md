# DROP100 • Relocatable M3 prototype

Use this build when the usual 49152 address is occupied. The game runs below the **existing** HIMEM. A 798-byte BASIC launcher streams the game from disk into temporary memory. The compact build preserves the [fixed build](../m3/README.md) controls and rules.

Start at level 00 and advance one level every ten cleared rows. Level 20 begins at 200 rows. The game continues at top speed until the bay fills.

## Play from disk

1. Back up RAM and save your current BASIC program. **Disk RUN replaces the current program and clears variables before DROP can check anything.** This applies even if the loader subsequently refuses to play.
2. Start with an already working 32 KB Model 100 or 102 running stock 1984 Disk BASIC. Leave its system disk in drive 0. Mount [PLAY.DAT](PLAY.DAT) as the raw 184,320-byte data disk in drive 1. Use a copy or a separate disk. Writing a whole image over another disk destroys its files.
3. At the BASIC prompt, enter the following command. Skip all fixed-build CLEAR, LOADM and CALL steps.

```basic
RUN"1:DROP"
```

Leave the disk mounted and wait for **SPACE TO START**. Fresh emulator boots took about 6 seconds on both models. Press **Space** to start. Use [the usual controls](../m3/README.md#controls). Press **Q**, then **Y** to return to BASIC. Normal exit frees the arrays and removes the temporary loader. Use `RUN"1:DROP"` again to replay. The launcher restores the tested LCD 40 or CRT 80 mode. It does not preserve screen contents, typeahead, variables or a suspended BASIC session.

No installation or RAM filename is required. [DROP.BA](DROP.BA) is included for emulator testing. If explicitly installed as a named RAM file, it stays installed. Use the disk command above for automatic removal. Use the matching disk for this release. The CARGO.DO encoding has changed. Do not mix versions or edit the tokenized loader.

## Compatibility limits

- Budget about 5 KB free in BASIC before launch. The loader and game occupy at most 4,062 bytes, depending on alignment. BASIC needs additional working room. DROP tests for 3,750 bytes free **after** loading. BASIC can run out of space before it reaches that test. If memory is short, stop. Never raise HIMEM to force a fit.
- If you see **CHECK CARGO** or a disk error, check that drive 1 has the matching disk with CARGO.DO. Use a known good copy.
- A hook warning means the loader could not verify its environment. Leave the hooks alone. There is no fallback to a fixed address.
- The protection assumes installed programs have properly reserved their memory. Software hidden below HIMEM in BASIC's free space, patches outside the checked ranges, and residents that depend on fixed RAM file addresses remain risks. BASIC can move files as programs change size. Starting Disk BASIC itself can affect an existing installation. DROP has no control over that step.
- Tested with emulated CPUs, system ROMs and DVI firmware. Physical hardware, Gotek, arbitrary active extensions and interrupted launches remain unverified. See [relocation research and tests](../../docs/relocation.md).
