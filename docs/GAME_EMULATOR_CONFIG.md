# Game Center emulator configuration

Game Center does not bundle an emulator. It launches the emulator selected by
the user and passes the selected ROM path as one argument.

This boundary is mandatory. The project never installs or downloads an
emulator, ROM, or BIOS, and no such files belong in the repository or system
image. See [GAME_CONSTRAINTS.md](GAME_CONSTRAINTS.md).

## Configuration priority

The launcher checks these sources in order.

1. `CHEIP_GBA_EMULATOR` environment variable
2. `$XDG_CONFIG_HOME/cheip/game-center.conf`
3. `~/.config/cheip/game-center.conf`

The first non-empty value wins. The value must be an executable path or a
command available through the process `PATH`. Game Center passes the ROM path
directly to that executable, without a shell.

## Configuration file

Use one key per line. Blank lines and lines beginning with `#` are ignored.
Both `gba_emulator` and `emulator` are accepted. Multiple entries create the
emulator choices shown at Game Center startup.

```ini
# Example for a user-installed emulator
gba_emulator = /usr/bin/mgba
```

Quoted values are accepted as well.

```ini
emulator = "/opt/emulators/my-gba-emulator"
```

The configuration only selects the executable. Emulator-specific flags belong
in the emulator's own configuration so paths containing spaces remain safe.

## Launch behavior

If no emulator is configured, the Game Center shows a setup message when a
game is selected. If process creation fails, the error is displayed in the
Game Center status area and the Shell remains running.
