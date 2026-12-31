# Cheip OS Game Mode

## Goal

Cheip OS gains a lightweight game mode for Linux handheld devices. Users can
scan ROMs, launch emulators, configure controls, save state, and return to the
Cheip Shell.

The first implementation is desktop-first. It must work without a physical
phone so that the UI, launcher, and input mapping can be developed and tested
on a PC.

## First supported platform

- Game Boy Advance
- Desktop keyboard input during development
- One or more user-configured emulator commands
- Real hardware testing after the desktop flow works

The current Game Center implementation opens an emulator picker, scans
`~/Games/roms/gba`, and launches the selected user-installed emulator.
Configuration details are in
[GAME_EMULATOR_CONFIG.md](GAME_EMULATOR_CONFIG.md).

## Handheld boot mode

Set `CHEIP_HANDHELD=1` or `CHEIP_BOOT_APP=game-center` in the device session
environment to open the Game Center immediately after boot. The first-boot
date and time setup still runs before the launcher. A handheld image can place
the setting in `/var/lib/cheip/shell.env`.

```sh
CHEIP_HANDHELD=1
```

## Non-goals for the first milestone

- Bundled ROMs
- Bundled copyrighted BIOS files
- PS2, GameCube, Wii, or other demanding 3D systems
- GPU driver development
- A replacement for the existing Cheip Shell
- Online game metadata or cloud saves

## Design principles

- Keep game logic independent from Slint UI code.
- Reuse the existing Store, application, Wayland, and update mechanisms.
- Treat hardware capabilities as device data, not hard-coded assumptions.
- Prefer a small working feature over a broad incomplete frontend.
