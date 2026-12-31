# Game Center hard constraints

These constraints apply to every Game Center, emulator, input, graphics, and
handheld integration change. They are release requirements.

## Content and licensing

- Do not commit, publish, package, or download ROMs.
- Do not commit, publish, package, or download proprietary BIOS files.
- Do not copy game assets into screenshots, fixtures, demos, or test data.
- Do not add emulator binaries or emulator source as a hidden vendored asset.
- Do not make the build, installer, OTA image, or first boot fetch game assets.
- The repository may contain only code, documentation, tests, and user-facing
  configuration for launching software installed by the user.

## Process boundary

- Cheip Shell may scan user-owned ROM directories and pass a selected path to a
  user-configured executable.
- Cheip Shell must never install an emulator, modify a user's emulator files,
  or fetch a ROM or BIOS.
- Booting into the Game Center changes the initial screen only. It does not
  change the process boundary or add any bundled game content.
- Emulator launch must use structured process arguments. Shell interpolation,
  `sh -c`, and string-built command lines are forbidden.
- A missing emulator must produce a clear setup message and leave the Shell
  running.

## AI change gate

Before accepting a change, the author must answer all of these questions.

1. Does the diff add a ROM, BIOS, emulator binary, or download URL for one?
2. Does any build, installer, OTA, or first-run path fetch game content?
3. Does the launcher pass arguments without a shell?
4. Does the change preserve user ownership of ROMs and emulator settings?
5. Does the test use synthetic files instead of copyrighted game data?

Any answer that violates the first two rules blocks the change. The check in
`scripts/check-game-assets.sh` runs in CI and must remain green.
