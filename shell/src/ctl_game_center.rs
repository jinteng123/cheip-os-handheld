//! Desktop-first Game Center. It scans user ROMs and launches a configured
//! emulator without making the Shell depend on a particular emulator package.

use std::path::{Path, PathBuf};

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::{AppWindow, EmulatorEntry, GameCenter, GameEntry};

const EMULATOR_ENV: &str = "CHEIP_GBA_EMULATOR";

fn rom_dir() -> PathBuf {
    crate::files::home().join("Games/roms/gba")
}

fn emulator_config_path() -> PathBuf {
    if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
        if !config_home.trim().is_empty() {
            return PathBuf::from(config_home).join("cheip/game-center.conf");
        }
    }
    crate::files::home().join(".config/cheip/game-center.conf")
}

fn parse_emulator_line(line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    if !matches!(key.trim(), "gba_emulator" | "emulator") {
        return None;
    }
    let value = value.trim().trim_matches(['"', '\'']);
    (!value.is_empty()).then(|| value.to_string())
}

fn parse_emulator_config_all(contents: &str) -> Vec<String> {
    contents.lines().filter_map(parse_emulator_line).collect()
}

fn parse_emulator_config(contents: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let (key, value) = line.split_once('=')?;
        if !matches!(key.trim(), "gba_emulator" | "emulator") {
            return None;
        }
        let value = value.trim().trim_matches(['"', '\'']);
        (!value.is_empty()).then(|| value.to_string())
    })
}

fn configured_emulators() -> Vec<String> {
    let mut result = Vec::new();
    if let Ok(value) = std::env::var(EMULATOR_ENV) {
        if !value.trim().is_empty() {
            result.push(value.trim().to_string());
        }
    }
    if let Ok(contents) = std::fs::read_to_string(emulator_config_path()) {
        result.extend(parse_emulator_config_all(&contents));
    }
    result.sort();
    result.dedup();
    result
}

fn executable_in_path(command: &str) -> bool {
    let path = Path::new(command);
    if path.components().count() > 1 {
        return path.is_file();
    }
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|dir| dir.join(command))
        .any(|candidate| candidate.is_file())
}

fn emulator_name(command: &str) -> String {
    Path::new(command)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(command)
        .to_string()
}

fn discover_emulators() -> Vec<EmulatorEntry> {
    let mut commands = configured_emulators();
    for candidate in ["mgba", "mgba-qt", "retroarch"] {
        if executable_in_path(candidate) {
            commands.push(candidate.to_string());
        }
    }
    commands.sort();
    commands.dedup();
    commands
        .into_iter()
        .map(|command| EmulatorEntry {
            name: emulator_name(&command).into(),
            command: command.clone().into(),
            platform: "GBA".into(),
            available: executable_in_path(&command),
        })
        .collect()
}

fn configured_emulator() -> Option<String> {
    if let Ok(value) = std::env::var(EMULATOR_ENV) {
        if !value.trim().is_empty() {
            return Some(value.trim().to_string());
        }
    }

    std::fs::read_to_string(emulator_config_path())
        .ok()
        .and_then(|contents| parse_emulator_config(&contents))
}

fn title(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled game")
        .replace(['_', '-'], " ")
}

fn scan_roms_in(dir: &Path) -> Vec<GameEntry> {
    let Ok(read) = std::fs::read_dir(dir) else {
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
    games.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    games
}

fn scan_roms() -> Vec<GameEntry> {
    #[cfg(target_arch = "wasm32")]
    return Vec::new();

    #[cfg(not(target_arch = "wasm32"))]
    scan_roms_in(&rom_dir())
}

fn push(ui: &AppWindow) {
    let g = ui.global::<GameCenter>();
    let chooser = g.get_chooser();
    let selected_emulator = g.get_selected_emulator();
    g.set_scanning(true);
    g.set_emulators(ModelRc::new(VecModel::from(discover_emulators())));
    let selected_emulator = if selected_emulator >= 0
        && (selected_emulator as usize) < g.get_emulators().row_count()
    {
        selected_emulator
    } else if g.get_emulators().row_count() > 0 {
        0
    } else {
        -1
    };
    g.set_selected_emulator(selected_emulator);
    g.set_chooser(chooser);
    let games = scan_roms();
    g.set_games(ModelRc::new(VecModel::from(games)));
    g.set_selected_index(0);
    g.set_rom_dir(rom_dir().to_string_lossy().to_string().into());
    let emulator = g
        .get_emulators()
        .row_data(selected_emulator.max(0) as usize)
        .filter(|_| selected_emulator >= 0)
        .map(|entry| entry.command.to_string())
        .or_else(configured_emulator)
        .unwrap_or_else(|| "Not configured".into());
    g.set_emulator(emulator.into());
    g.set_status(String::new().into());
    g.set_scanning(false);
}

fn select_emulator(ui: &AppWindow, index: i32) {
    let g = ui.global::<GameCenter>();
    let Some(emulator) = g.get_emulators().row_data(index.max(0) as usize) else {
        return;
    };
    if !emulator.available {
        g.set_status("Emulator is unavailable. Install it yourself, then rescan.".into());
        return;
    }
    g.set_selected_emulator(index.max(0));
    g.set_emulator(emulator.command.clone());
    g.set_chooser(false);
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
        let command = g
            .get_emulators()
            .row_data(g.get_selected_emulator().max(0) as usize)
            .map(|e| e.command.to_string())
            .or_else(configured_emulator);
        let Some(command) = command else {
            g.set_status("Set CHEIP_GBA_EMULATOR or ~/.config/cheip/game-center.conf".into());
            return;
        };
        match std::process::Command::new(command)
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
    let weak = ui.as_weak();
    ui.global::<GameCenter>().on_select_emulator(move |index| {
        if let Some(ui) = weak.upgrade() {
            select_emulator(&ui, index);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{parse_emulator_config, parse_emulator_config_all, scan_roms_in, title};
    use std::path::Path;

    #[test]
    fn title_uses_filename_without_extension() {
        assert_eq!(title(Path::new("/tmp/My_Game.gba")), "My Game");
    }

    #[test]
    fn scan_filters_extensions_and_sorts_titles() {
        let dir = std::env::temp_dir().join(format!(
            "cheip-game-center-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock is before UNIX epoch")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("create test ROM directory");
        std::fs::write(dir.join("Zelda.gba"), []).expect("write GBA fixture");
        std::fs::write(dir.join("alpha.GBA"), []).expect("write uppercase GBA fixture");
        std::fs::write(dir.join("ignore.zip"), []).expect("write unsupported fixture");
        std::fs::create_dir(dir.join("folder.gba")).expect("write directory fixture");

        let games = scan_roms_in(&dir);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].title, "alpha");
        assert_eq!(games[1].title, "Zelda");

        std::fs::remove_dir_all(dir).expect("remove test ROM directory");
    }

    #[test]
    fn scan_missing_directory_is_empty() {
        let dir =
            std::env::temp_dir().join(format!("cheip-game-center-missing-{}", std::process::id()));
        assert!(scan_roms_in(&dir).is_empty());
    }

    #[test]
    fn config_parser_accepts_comments_and_quotes() {
        let config = "# Cheip Game Center\nother=value\ngba_emulator = \"/usr/bin/mgba\"\n";
        assert_eq!(
            parse_emulator_config(config).as_deref(),
            Some("/usr/bin/mgba")
        );
    }

    #[test]
    fn config_parser_accepts_emulator_alias() {
        assert_eq!(
            parse_emulator_config("emulator='/opt/emulators/gba'"),
            Some("/opt/emulators/gba".to_string())
        );
    }

    #[test]
    fn config_parser_ignores_empty_values() {
        assert_eq!(parse_emulator_config("gba_emulator =  \n"), None);
    }

    #[test]
    fn config_parser_collects_multiple_emulators() {
        let config = "gba_emulator=/usr/bin/mgba\nemulator=/usr/bin/retroarch\n";
        assert_eq!(
            parse_emulator_config_all(config),
            vec!["/usr/bin/mgba", "/usr/bin/retroarch"]
        );
    }
}
