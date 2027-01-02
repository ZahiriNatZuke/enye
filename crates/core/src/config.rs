//! The configuration file: shape, defaults, validation and atomic save.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::keys::key_from_name;
use crate::tables::set_exists;

pub const CONFIG_FILE: &str = "config.json";
const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_LIST: usize = 200;
const MAX_CUSTOM_PER_KEY: usize = 24;
const MAX_CUSTOM_CHARS: usize = 8;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Trigger {
    #[default]
    Space,
    Arrows,
    Both,
    Hold,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    TopLeft,
    #[default]
    TopCenter,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    Auto,
    Es,
    En,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    Auto,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub trigger: Trigger,
    /// Time the letter and the trigger must stay held before the bar appears.
    pub input_delay_ms: u32,
    /// Hold time of the letter alone, used by the `hold` trigger.
    pub hold_delay_ms: u32,
    pub position: Position,
    /// Show the bar next to the text caret when the program in front reports one; `position` is the fallback.
    pub at_caret: bool,
    pub sets: Vec<String>,
    pub custom: BTreeMap<String, Vec<String>>,
    pub sort_by_usage: bool,
    pub start_from_left: bool,
    pub show_description: bool,
    pub game_mode: bool,
    pub detect_windows_games: bool,
    pub detect_game_folders: bool,
    pub detect_fullscreen: bool,
    pub game_folders: Vec<String>,
    pub excluded_apps: Vec<String>,
    pub language: Language,
    pub theme: Theme,
    /// Show the icon in the notification area. Without it Enye keeps working.
    pub tray_icon: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            trigger: Trigger::Space,
            input_delay_ms: 300,
            hold_delay_ms: 500,
            position: Position::TopCenter,
            at_caret: false,
            sets: vec!["es".to_string()],
            custom: BTreeMap::new(),
            sort_by_usage: true,
            start_from_left: true,
            show_description: false,
            game_mode: true,
            detect_windows_games: true,
            detect_game_folders: true,
            detect_fullscreen: true,
            game_folders: Vec::new(),
            excluded_apps: Vec::new(),
            language: Language::Auto,
            theme: Theme::Auto,
            tray_icon: true,
        }
    }
}

/// Direction marks and overrides: invisible, they come along when a path is copied from a
/// Properties dialog, and they can make a file name read as a different one on screen.
fn is_direction_control(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn clean_list(list: &mut Vec<String>) {
    let mut out: Vec<String> = Vec::new();
    for item in list.drain(..) {
        // What "Copy as path" and the Properties dialog add around a path is dropped, not the entry.
        let item: String = item.chars().filter(|c| !is_direction_control(*c)).collect();
        let item = item.trim().trim_matches('"').trim().to_string();
        let valid = !item.is_empty() && item.chars().count() <= 260 && !item.chars().any(char::is_control);
        if valid && !out.iter().any(|o| o.eq_ignore_ascii_case(&item)) && out.len() < MAX_LIST {
            out.push(item);
        }
    }
    *list = out;
}

impl Config {
    /// Brings every field into its valid range. Applied to anything read from disk or from the UI.
    pub fn sanitize(mut self) -> Self {
        self.version = 1;
        self.input_delay_ms = self.input_delay_ms.clamp(100, 1000);
        self.hold_delay_ms = self.hold_delay_ms.clamp(200, 2000);

        let mut sets: Vec<String> = Vec::new();
        for id in self.sets.drain(..) {
            if set_exists(&id) && !sets.contains(&id) {
                sets.push(id);
            }
        }
        self.sets = sets;

        let mut custom = BTreeMap::new();
        for (key, chars) in std::mem::take(&mut self.custom) {
            if key_from_name(&key).is_none() {
                continue;
            }
            let mut kept: Vec<String> = Vec::new();
            for c in chars {
                let c = c.trim().to_string();
                let len = c.chars().count();
                let valid = (1..=MAX_CUSTOM_CHARS).contains(&len) && !c.chars().any(char::is_control);
                if valid && !kept.contains(&c) && kept.len() < MAX_CUSTOM_PER_KEY {
                    kept.push(c);
                }
            }
            if !kept.is_empty() {
                custom.insert(key, kept);
            }
        }
        self.custom = custom;

        clean_list(&mut self.excluded_apps);
        clean_list(&mut self.game_folders);
        self
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str::<Config>(text)
            .map(Config::sanitize)
            .map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadStatus {
    Loaded,
    Missing,
    /// The file could not be used; it was kept aside as `config.json.bad`.
    Invalid,
}

/// An empty file with this name next to the executables turns on portable mode.
pub const PORTABLE_MARKER: &str = "portable";
/// Folder, next to the executables, that holds the settings in portable mode.
pub const PORTABLE_DATA_DIR: &str = "data";

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Where the settings live, in order: an explicit override, the `data` folder next to the
/// executables when the `portable` marker is there, and otherwise the user's profile.
pub fn resolve_config_dir(override_dir: Option<PathBuf>, exe_dir: Option<&Path>, profile_dir: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = override_dir.filter(|d| !d.as_os_str().is_empty()) {
        return dir;
    }
    if let Some(dir) = exe_dir.filter(|d| d.join(PORTABLE_MARKER).is_file()) {
        return dir.join(PORTABLE_DATA_DIR);
    }
    profile_dir.unwrap_or_else(std::env::temp_dir).join("Enye")
}

/// Folder of the configuration: `ENYE_CONFIG_DIR` if set, `data` next to the executables in
/// portable mode, otherwise `%APPDATA%\Enye`.
pub fn config_dir() -> PathBuf {
    resolve_config_dir(
        std::env::var_os("ENYE_CONFIG_DIR").map(PathBuf::from),
        exe_dir().as_deref(),
        std::env::var_os("APPDATA").map(PathBuf::from),
    )
}

/// Portable mode is on: the settings travel with the program folder.
pub fn is_portable() -> bool {
    std::env::var_os("ENYE_CONFIG_DIR").is_none_or(|d| d.is_empty()) && exe_dir().is_some_and(|d| d.join(PORTABLE_MARKER).is_file())
}

pub fn load(dir: &Path) -> (Config, LoadStatus) {
    let path = dir.join(CONFIG_FILE);
    let too_big = fs::metadata(&path).map(|m| m.len() > MAX_FILE_BYTES).unwrap_or(false);
    let text = match fs::read_to_string(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (Config::default(), LoadStatus::Missing),
        Ok(text) if !too_big => text,
        _ => String::new(),
    };
    match Config::from_json(text.trim_start_matches('\u{feff}')) {
        Ok(cfg) => (cfg, LoadStatus::Loaded),
        Err(_) => {
            let _ = fs::rename(&path, dir.join("config.json.bad"));
            (Config::default(), LoadStatus::Invalid)
        }
    }
}

/// The settings were found damaged and replaced by the defaults, and nothing was saved since:
/// the damaged file is still the newest thing in the folder.
pub fn reset_pending(dir: &Path) -> bool {
    let modified = |name: &str| fs::metadata(dir.join(name)).and_then(|m| m.modified()).ok();
    match (modified("config.json.bad"), modified(CONFIG_FILE)) {
        (Some(bad), Some(current)) => bad > current,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

/// Writes a file through a temporary one so a crash never leaves it half written.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

pub fn save(dir: &Path, cfg: &Config) -> io::Result<()> {
    write_atomic(&dir.join(CONFIG_FILE), &cfg.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("enye-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn round_trips_through_disk() {
        let dir = temp_dir("roundtrip");
        let cfg = Config {
            trigger: Trigger::Both,
            position: Position::BottomRight,
            at_caret: true,
            tray_icon: false,
            sets: vec!["es".into(), "currency".into()],
            custom: BTreeMap::from([("z".to_string(), vec!["ž".to_string()])]),
            excluded_apps: vec!["game.exe".into()],
            ..Config::default()
        };
        save(&dir, &cfg).unwrap();
        assert_eq!(load(&dir), (cfg, LoadStatus::Loaded));
        assert!(!dir.join("config.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn config_folder_follows_override_then_portable_marker_then_profile() {
        let exe = temp_dir("portable");
        let profile = PathBuf::from("P:/profile");
        let resolve = |over: Option<&str>| resolve_config_dir(over.map(PathBuf::from), Some(&exe), Some(profile.clone()));
        assert_eq!(resolve(None), profile.join("Enye"), "no marker: the profile");
        fs::write(exe.join(PORTABLE_MARKER), "").unwrap();
        assert_eq!(resolve(None), exe.join(PORTABLE_DATA_DIR), "marker: next to the program");
        assert_eq!(resolve(Some("X:/custom")), PathBuf::from("X:/custom"), "the override wins");
        assert_eq!(resolve(Some("")), exe.join(PORTABLE_DATA_DIR), "an empty override is ignored");
        fs::create_dir(exe.join("sub")).unwrap();
        fs::create_dir(exe.join("sub").join(PORTABLE_MARKER)).unwrap();
        let in_sub = resolve_config_dir(None, Some(&exe.join("sub")), Some(profile.clone()));
        assert_eq!(in_sub, profile.join("Enye"), "a folder named portable is not a marker");
        fs::remove_dir_all(&exe).unwrap();
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = temp_dir("missing");
        assert_eq!(load(&dir), (Config::default(), LoadStatus::Missing));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_file_is_kept_aside() {
        let dir = temp_dir("broken");
        fs::write(dir.join(CONFIG_FILE), "{ not json").unwrap();
        assert_eq!(load(&dir), (Config::default(), LoadStatus::Invalid));
        assert!(dir.join("config.json.bad").exists());
        assert!(!dir.join(CONFIG_FILE).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn partial_file_fills_the_rest_with_defaults() {
        let cfg = Config::from_json(r#"{"trigger":"arrows","unknownField":1}"#).unwrap();
        assert_eq!(cfg.trigger, Trigger::Arrows);
        assert_eq!(cfg.input_delay_ms, 300);
        assert_eq!(cfg.sets, ["es"]);
    }

    /// A file written by 0.1.x has neither field: the bar stays where it was and the icon stays.
    #[test]
    fn a_file_from_an_older_version_keeps_the_old_behaviour() {
        let cfg = Config::from_json(r#"{"version":1,"position":"bottom-center"}"#).unwrap();
        assert!(!cfg.at_caret);
        assert!(cfg.tray_icon);
        let text = serde_json::to_string(&Config::default()).unwrap();
        assert!(text.contains(r#""atCaret":false"#) && text.contains(r#""trayIcon":true"#), "{text}");
    }

    #[test]
    fn sanitize_clamps_and_drops_invalid_values() {
        let text = r#"{
            "inputDelayMs": 5, "holdDelayMs": 999999,
            "sets": ["es", "nope", "es", "pt"],
            "custom": {"n": ["ñ", "", "ñ", "123456789", "a\u0007"], "enter": ["x"], "q": []},
            "excludedApps": ["  Game.exe ", "game.exe", "", "bad\u0000name", "photo\u202egpj.exe"],
            "gameFolders": ["\"D:\\My Games\"", "\u202aE:\\Library"]
        }"#;
        let cfg = Config::from_json(text).unwrap();
        assert_eq!(cfg.input_delay_ms, 100);
        assert_eq!(cfg.hold_delay_ms, 2000);
        assert_eq!(cfg.sets, ["es", "pt"]);
        assert_eq!(cfg.custom.len(), 1);
        assert_eq!(cfg.custom["n"], ["ñ"]);
        assert_eq!(
            cfg.excluded_apps,
            ["Game.exe", "photogpj.exe"],
            "hidden direction marks are removed"
        );
        assert_eq!(
            cfg.game_folders,
            ["D:\\My Games", "E:\\Library"],
            "pasted quotes and marks are removed"
        );
    }

    #[test]
    fn wrong_types_are_rejected() {
        assert!(Config::from_json(r#"{"trigger":"jump"}"#).is_err());
        assert!(Config::from_json(r#"{"inputDelayMs":"fast"}"#).is_err());
    }
}
