//! Decides whether the foreground application is a game or an excluded application.

use std::collections::HashSet;

use crate::config::Config;

/// Folders that game launchers use for their libraries (lowercase, with separators).
pub const LIBRARY_MARKERS: &[&str] = &[
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\gog galaxy\\games\\",
    "\\gog games\\",
    "\\xboxgames\\",
    "\\riot games\\",
    "\\ubisoft game launcher\\games\\",
    "\\ea games\\",
    "\\battle.net\\games\\",
];

/// Programs that live inside a library folder and are not games: the launcher and the editor.
const NOT_GAMES: &[&str] = &["\\epic games\\launcher\\", "\\epic games\\ue_"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    /// In the user's list of excluded applications (applies even with game mode off).
    Excluded,
    /// Windows has this executable in its list of games.
    WindowsGame,
    /// The executable lives in a game library folder.
    GameFolder,
}

impl Verdict {
    pub fn suppresses(self) -> bool {
        self != Verdict::Allow
    }

    pub fn code(self) -> &'static str {
        match self {
            Verdict::Allow => "allow",
            Verdict::Excluded => "excluded",
            Verdict::WindowsGame => "windows-game",
            Verdict::GameFolder => "game-folder",
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// An entry with a path separator is searched in the whole path; otherwise only in the file name.
fn matches_entry(path_lower: &str, entry: &str) -> bool {
    let entry = entry.trim().to_lowercase().replace('/', "\\");
    if entry.is_empty() {
        return false;
    }
    if entry.contains('\\') {
        path_lower.contains(&entry)
    } else {
        file_name(path_lower).contains(&entry)
    }
}

/// `known_games` holds lowercase full paths from the Windows list of games.
pub fn classify(cfg: &Config, known_games: &HashSet<String>, exe_path: &str) -> Verdict {
    let path = exe_path.to_lowercase().replace('/', "\\");
    if path.is_empty() {
        return Verdict::Allow;
    }
    if cfg.excluded_apps.iter().any(|e| matches_entry(&path, e)) {
        return Verdict::Excluded;
    }
    if !cfg.game_mode {
        return Verdict::Allow;
    }
    if cfg.detect_windows_games && known_games.contains(&path) {
        return Verdict::WindowsGame;
    }
    if cfg.detect_game_folders {
        let in_user_folder = cfg.game_folders.iter().any(|f| {
            let mut folder = f.trim().to_lowercase().replace('/', "\\");
            if !folder.ends_with('\\') {
                folder.push('\\');
            }
            path.starts_with(&folder)
        });
        let in_library = LIBRARY_MARKERS.iter().any(|m| path.contains(m)) && !NOT_GAMES.iter().any(|m| path.contains(m));
        if in_user_folder || in_library {
            return Verdict::GameFolder;
        }
    }
    Verdict::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(paths: &[&str]) -> HashSet<String> {
        paths.iter().map(|p| p.to_lowercase()).collect()
    }

    #[test]
    fn excluded_apps_match_by_file_name_fragment_or_path() {
        let cfg = Config {
            excluded_apps: vec!["ShooterGame".into(), "Racer.exe".into(), "tools\\old".into()],
            game_mode: false,
            ..Config::default()
        };
        let none = HashSet::new();
        let v = |p| classify(&cfg, &none, p);
        assert_eq!(v(r"D:\Games\Shooter\ShooterGame-Win64-Shipping.exe"), Verdict::Excluded);
        assert_eq!(v(r"D:\Games\racer\racer.exe"), Verdict::Excluded);
        assert_eq!(v(r"C:\Tools\Old\app.exe"), Verdict::Excluded);
        assert_eq!(v(r"C:\Racer.exe.files\notes.exe"), Verdict::Allow);
        assert_eq!(v(r"C:\Windows\notepad.exe"), Verdict::Allow);
        assert_eq!(v(""), Verdict::Allow);
    }

    #[test]
    fn detects_games_by_windows_list_and_library_folder() {
        let cfg = Config {
            game_folders: vec![r"D:\MyGames".into()],
            ..Config::default()
        };
        let games = known(&[r"D:\Other\Shooter.exe"]);
        let v = |p| classify(&cfg, &games, p);
        assert_eq!(v(r"d:\other\shooter.EXE"), Verdict::WindowsGame);
        assert_eq!(v(r"E:\SteamLibrary\steamapps\common\Game\game.exe"), Verdict::GameFolder);
        assert_eq!(v(r"D:\MyGames\Thing\thing.exe"), Verdict::GameFolder);
        assert_eq!(v(r"C:\Program Files\Epic Games\Racer\Racer.exe"), Verdict::GameFolder);
        assert_eq!(
            v(r"C:\Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe"),
            Verdict::Allow
        );
        assert_eq!(
            v(r"C:\Program Files\Epic Games\UE_5.4\Engine\Binaries\Win64\UnrealEditor.exe"),
            Verdict::Allow
        );
        assert_eq!(v(r"D:\MyGamesOther\thing.exe"), Verdict::Allow);
        assert_eq!(v(r"C:\Program Files\Steam\steam.exe"), Verdict::Allow);
        assert_eq!(v(r"C:\Program Files\Microsoft VS Code\Code.exe"), Verdict::Allow);
    }

    #[test]
    fn each_signal_can_be_turned_off() {
        let games = known(&[r"D:\Other\Shooter.exe"]);
        let steam = r"E:\steamapps\common\Game\game.exe";
        let off = Config {
            game_mode: false,
            ..Config::default()
        };
        assert_eq!(classify(&off, &games, r"D:\Other\Shooter.exe"), Verdict::Allow);
        assert_eq!(classify(&off, &games, steam), Verdict::Allow);
        let no_list = Config {
            detect_windows_games: false,
            ..Config::default()
        };
        assert_eq!(classify(&no_list, &games, r"D:\Other\Shooter.exe"), Verdict::Allow);
        let no_folders = Config {
            detect_game_folders: false,
            ..Config::default()
        };
        assert_eq!(classify(&no_folders, &games, steam), Verdict::Allow);
    }
}
