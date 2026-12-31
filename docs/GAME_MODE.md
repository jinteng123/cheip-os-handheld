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
- One configurable emulator command
- Real hardware testing after the desktop flow works

The current Game Center implementation scans `~/Games/roms/gba` and launches
the configured emulator. Configuration details are in
[GAME_EMULATOR_CONFIG.md](GAME_EMULATOR_CONFIG.md).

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
