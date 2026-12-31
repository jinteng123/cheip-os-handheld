# AI Development Rules

These rules apply to AI-assisted changes to the Game Mode and Game Center.

1. Read `README.md`, `docs/ARCHITECTURE.md`, and the target task before editing.
2. Inspect existing patterns in `shell/src`, `shell/ui`, and `apps/` before
   creating a new module.
3. Prefer existing dependencies and launch paths.
4. Keep desktop development independent from physical hardware.
5. Do not modify kernel code unless the task explicitly asks for a kernel or
   device-port change.
6. Follow `docs/GAME_CONSTRAINTS.md`. Never add ROMs, BIOS files, emulator
   binaries, emulator downloads, or automatic game-content installation.
7. Make the smallest change that satisfies the acceptance criteria.
8. Keep game catalog logic, input mapping, UI, and process launching separate.
9. Run the test commands listed by the task after editing.
10. Report changed files, test results, and remaining limitations.
11. Never claim hardware support without testing on that hardware.
12. If a requirement is ambiguous, state the assumption in the task result and
    choose the least invasive implementation.

Before committing, run `scripts/check-game-assets.sh` and include its result
in the task report.

## Required task format

Every AI task should state:

- repository context and relevant paths
- exact scope
- explicit non-goals
- data or process interfaces
- acceptance criteria
- test commands
- expected report format
