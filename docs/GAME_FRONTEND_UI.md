# Game Center Frontend UI

## Product direction

Game Center is the first screen of a handheld image. The boot flow opens a
platform carousel, then a game library, then the selected game launch action.
The phone image keeps the normal Cheip Home screen unless its session enables
handheld mode.

The visual direction follows the useful parts of Pegasus Frontend and the
Chinese Tianma integrations built on it. Pegasus is an open-source frontend
that browses a library and launches user-installed emulators. Its theme layer
can replace the complete screen layout, animations, effects and metadata
presentation. Cheip uses the interaction model and visual hierarchy as
inspiration. It does not copy third-party artwork, ROMs, BIOS files or
proprietary theme assets.

## Screen flow

### Boot

The handheld session sets `CHEIP_HANDHELD=1` in `/var/lib/cheip/shell.env`.
`CHEIP_BOOT_APP=game-center` is an equivalent one-app override. After the
first date and time setup, Cheip opens Game Center directly. On later boots it
opens Game Center as soon as the shell is ready.

The initial Game Center state is the system chooser. A missing emulator is
shown as an empty state with a scan action. The screen never downloads or
installs an emulator automatically.

### Platform carousel

The focused platform has the strongest visual weight. It shows a platform
name, a short status, a ready or unavailable state, and a clear confirm action.
Neighbouring platforms can be added as the configured platform registry grows.
The first supported platform is GBA.

The top status area keeps time and device status visible. The main panel uses
one dominant artwork or abstract platform mark, a restrained gradient, and a
small platform counter. The UI should feel like a console launcher rather
than a settings page.

### Game library

Confirming a platform enters its library. The default layout is a cover-first
list that works with a gamepad and a keyboard. A future detailed layout may
show cover art, logo, preview video, description, genre, developer, rating,
play count and last-played time when the user supplies that metadata.

The library has explicit empty, loading, unavailable-emulator and launch-error
states. A scan only reads user-owned ROM directories.

## Controls

- D-pad or arrow keys move the focused item.
- A, Enter or Space confirms the focused platform or game.
- B or Escape returns to the previous level.
- Start opens the Game Center options menu when that menu is available.
- S rescans the configured library during desktop development.

Touch targets remain large enough for a handheld screen. Focused items use a
visible outline, a small scale or elevation change, and a stable accent color.
The focused state must remain understandable in high contrast and reduced
motion modes.

## Current implementation

- Handheld boot opens Game Center directly.
- The first chooser page discovers user-configured `mgba`, `mgba-qt` and
  `retroarch` commands, plus commands in the Game Center config file.
- GBA ROMs are scanned from `~/Games/roms/gba`.
- Launching uses an argument-safe process command with no shell interpolation.
- The current visual shell has a hero header, system-select state, focused
  platform card and library state.
- Only GBA is a real platform today. The carousel is the foundation for NES,
  SNES, PS1 and other platforms that later receive explicit configuration and
  tests.

## Constraints for future AI changes

1. Keep handheld boot behind `CHEIP_HANDHELD=1` or `CHEIP_BOOT_APP=game-center`
   so phone images retain their existing Home behavior.
2. Do not add ROMs, BIOS files, emulator binaries, scraped game art or
   copyrighted videos to the repository or image.
3. Keep emulator discovery and process launching in Rust controller code. Slint
   files should express state and interaction only.
4. Add a visible state for every new failure path. Silent launch failures are
   not acceptable on a handheld.
5. Add a headless screenshot or a focused test when changing the boot flow,
   platform chooser, game list or emulator launch path.
6. Preserve keyboard and gamepad navigation while improving touch visuals.

## References

- [Pegasus Frontend](https://github.com/mmatyas/pegasus-frontend)
- [Pegasus official site](https://pegasus-frontend.org/)
- [Pegasus theme documentation](https://pegasus-frontend.org/docs/themes/example-simple-ch1/)
- [EmulationStation theme documentation](https://github.com/ROCKNIX/emulationstation/blob/main/THEMES.md)
