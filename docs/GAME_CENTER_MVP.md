# Game Center MVP

## Scope

Implement a Game Center screen inside Cheip Shell.

The MVP must:

1. Show installed games.
2. Scan `~/Games/roms/gba`.
3. Display a title derived from each ROM filename.
4. Launch a configured emulator with the selected ROM path.
5. Show a loading or launching state.
6. Return to the game list after the emulator exits.
7. Support keyboard controls on the desktop build.
8. Work when the ROM directory does not exist.
9. Work without a physical phone.

## Out of scope

- Cover art
- Online metadata
- Multiple emulator packages
- Controller hot-plugging
- Per-game graphics tuning
- Cloud saves
- Hardware-specific kernel changes

## Desktop keyboard controls

- Up and Down move the selected game.
- Home and End jump to the first or last game.
- PageUp and PageDown move by five games.
- Enter or Space launches the selected game.
- `S` scans the ROM directory again.

## Expected files

- `shell/ui/game_center.slint` for the page UI
- `shell/src/ctl_game_center.rs` for Shell wiring
- A small Rust module for ROM scanning and launcher data
- The existing application registration in `shell/src/controller.rs`

Follow the patterns used by existing `ctl_*.rs` modules before adding new
helpers or dependencies.

## Acceptance criteria

- `cargo check` succeeds for the desktop build.
- Existing library tests remain green.
- An empty or missing ROM directory shows an empty state instead of an error.
- Files with unsupported extensions are ignored.
- Selecting a game produces the expected emulator command and ROM path.
- The page renders at 360x640 and 1280x720.
- No emulator, ROM, or BIOS is shipped in the repository.

## Test commands

```bash
cd shell
cargo test --no-default-features --features screens --lib
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```
