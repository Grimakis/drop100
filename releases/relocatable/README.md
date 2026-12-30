# DROP100 • Relocatable M3 prototype

Use this build when the usual 49152 address is occupied. The game runs below the **existing** HIMEM. It needs more free BASIC memory than the [fixed build](../m3/README.md). Both play the same game.

## Play from disk

1. Back up RAM and save your current BASIC program. **Disk RUN replaces the current program and clears variables before BAY can check anything.** This applies even if the loader subsequently refuses to play.
2. Start with an already working 32 KB Model 100 or 102 running stock 1984 Disk BASIC. Leave its system disk in drive 0. Mount [BAY.DAT](BAY.DAT) as the raw 184,320-byte data disk in drive 1. Use a copy or a separate disk. Writing a whole image over another disk destroys its files.
3. At the BASIC prompt, enter the following command. Skip all fixed-build CLEAR, LOADM and CALL steps.

```basic
RUN"1:BAY"
```

Press **Space** to start. Use [the usual controls](../m3/README.md#controls). Press **Q**, then **Y** to return to BASIC. Plain `RUN` plays again while BAY is current. The working arrays are released on normal exit. The BASIC program stays loaded. The launcher restores the tested LCD 40 or CRT 80 mode. It does not preserve screen contents, typeahead, variables or a suspended BASIC session.

[BAY.BA](BAY.BA) is the tokenized RAM file for emulator import into an unused filename. From BASIC, use `RUN"BAY"` if already installed. Avoid replacing an existing BAY file. Both routes require Disk BASIC and the DVI.

## Compatibility limits

- Budget roughly 13 KB free before loading the disk program. BAY occupies 7,872 bytes as a RAM file and tests for 4,800 bytes free **after** loading. BASIC can run out of space before it reaches that test. If memory is short, stop. Never raise HIMEM to force a fit.
- A hook warning means the loader could not verify its environment. Leave the hooks alone. There is no fallback to a fixed address.
- The protection assumes installed programs have properly reserved their memory. Software hidden below HIMEM in BASIC's free space, patches outside the checked ranges, and residents that depend on fixed RAM file addresses remain risks. BASIC can move files as programs change size. Starting Disk BASIC itself can affect an existing installation. BAY has no control over that step.
- Tested with emulated CPUs, system ROMs and DVI firmware. Physical hardware, Gotek, arbitrary active extensions and interrupted launches remain unverified. See [relocation research and tests](../../docs/relocation.md).
