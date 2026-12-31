//! Desktop-first Game Center. It scans user ROMs and launches a configured
//! emulator without making the Shell depend on a particular emulator package.

use std::path::{Path, PathBuf};

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::{AppWindow, GameCenter, GameEntry};

fn rom_dir() -> PathBuf {
    crate::files::home().join("Games/roms/gba")
}

fn title(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled game")
        .replace(['_', '-'], " ")
}

fn scan_roms() -> Vec<GameEntry> {
    #[cfg(target_arch = "wasm32")]
    return Vec::new();

    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir = rom_dir();
        let Ok(read) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut games: Vec<GameEntry> = read
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("gba"))
            })
            .map(|path| GameEntry {
                title: title(&path).into(),
                path: path.to_string_lossy().to_string().into(),
                platform: "GBA".into(),
            })
            .collect();
        games.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        games
    }
}

fn push(ui: &AppWindow) {
    let g = ui.global::<GameCenter>();
    let games = scan_roms();
    g.set_games(ModelRc::new(VecModel::from(games)));
    g.set_rom_dir(rom_dir().to_string_lossy().to_string().into());
    let emulator = std::env::var("CHEIP_GBA_EMULATOR").unwrap_or_else(|_| "Not configured".into());
    g.set_emulator(emulator.into());
    g.set_status(String::new().into());
}

fn launch(ui: &AppWindow, index: i32) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = index;
        ui.global::<GameCenter>()
            .set_status("Desktop emulator launch is unavailable in the web demo".into());
        return;
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let g = ui.global::<GameCenter>();
        let Some(game) = g.get_games().row_data(index.max(0) as usize) else {
            return;
        };
        let Ok(command) = std::env::var("CHEIP_GBA_EMULATOR") else {
            g.set_status("Set CHEIP_GBA_EMULATOR to an emulator command".into());
            return;
        };
        if command.trim().is_empty() {
            g.set_status("Set CHEIP_GBA_EMULATOR to an emulator command".into());
            return;
        }
        match std::process::Command::new(command.trim())
            .arg(game.path.as_str())
            .spawn()
        {
            Ok(_) => g.set_status(format!("Launching {}", game.title).into()),
            Err(e) => g.set_status(format!("Could not launch emulator: {e}").into()),
        }
    }
}

pub fn wire(ui: &AppWindow) {
    push(ui);
    let weak = ui.as_weak();
    ui.global::<GameCenter>().on_scan(move || {
        if let Some(ui) = weak.upgrade() {
            push(&ui);
        }
    });
    let weak = ui.as_weak();
    ui.global::<GameCenter>().on_launch(move |index| {
        if let Some(ui) = weak.upgrade() {
            launch(&ui, index);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::title;
    use std::path::Path;

    #[test]
    fn title_uses_filename_without_extension() {
        assert_eq!(title(Path::new("/tmp/My_Game.gba")), "My Game");
    }
}
