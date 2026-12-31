# Game Mode Architecture

## Layers

```text
Game Center UI
    ↓
Shell game controller
    ↓
Game catalog and launcher
    ↓
Wayland application process
    ↓
Emulator and Mesa graphics stack
```

The Game Center owns cataloging, selection, launch state, and return-to-Shell
behavior. The emulator owns emulation, video output, audio, and save formats.

## Data model

The initial model should stay small:

```rust
pub struct Emulator {
    pub id: String,
    pub name: String,
    pub command: String,
    pub platforms: Vec<String>,
}

pub struct GameEntry {
    pub title: String,
    pub path: std::path::PathBuf,
    pub platform: String,
    pub emulator_id: String,
}
```

## Launch contract

The launcher passes the selected ROM as an argument:

```text
<emulator-command> <rom-path>
```

Arguments must be passed without shell string interpolation. Paths containing
spaces must work. A launch failure must produce a user-visible error and must
not crash the Shell.

## Integration boundary

The first implementation should use the existing Linux application and
Wayland launch path. Do not add emulator-specific code to the kernel, Smithay,
or the shared renderer unless a later task explicitly requires it.
