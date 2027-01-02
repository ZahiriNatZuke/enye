//! The configuration file: shape, defaults, validation and atomic save.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::keys::key_from_name;
use crate::tables::set_exists;

pub const CONFIG_FILE: &str = "config.json";
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;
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

/// How large the bar is drawn. `Medium` is the size Enye always had.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum BarSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BarSize {
    /// What every measure of the bar is multiplied by, on top of the scale of the monitor.
    pub fn factor(self) -> f32 {
        match self {
            BarSize::Small => 0.8,
            BarSize::Medium => 1.0,
            BarSize::Large => 1.3,
        }
    }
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
    pub bar_size: BarSize,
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
    /// Programs that are never treated as games, whatever Windows or their folder says.
    pub allowed_apps: Vec<String>,
    pub language: Language,
    pub theme: Theme,
    /// Show the icon in the notification area. Without it Enye keeps working.
    pub tray_icon: bool,
    /// The settings window asks GitHub for a newer version when it opens.
    pub check_updates: bool,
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
            bar_size: BarSize::Medium,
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
            allowed_apps: Vec::new(),
            language: Language::Auto,
            theme: Theme::Auto,
            tray_icon: true,
            check_updates: true,
        }
    }
}

/// Direction marks and overrides: invisible, they come along when a path is copied from a
/// Properties dialog, and they can make a file name read as a different one on screen.
pub(crate) fn is_direction_control(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A folder of games must be a full path below a drive or a share: a relative one would never
/// match, and a whole drive would turn Enye off in every program on it.
pub fn is_folder_path(text: &str) -> bool {
    let path = text.replace('/', "\\");
    let mut chars = path.chars();
    let drive = matches!((chars.next(), chars.next(), chars.next()), (Some(letter), Some(':'), Some('\\')) if letter.is_ascii_alphabetic());
    let below_drive = drive && path.trim_end_matches('\\').chars().count() > 2;
    let share = path.starts_with("\\\\") && path.trim_start_matches('\\').split('\\').filter(|part| !part.is_empty()).count() >= 2;
    below_drive || share
}

/// A folder as the paths of programs are written: backslashes, and only one between two names
/// (`D:/Games//x` would never be the start of `D:\Games\x\game.exe`). The two that open a share stay.
fn tidy_folder(text: &str) -> String {
    let path = text.replace('/', "\\");
    let share = path.starts_with("\\\\");
    let mut tidy = String::with_capacity(path.len());
    for part in path.split('\\').filter(|part| !part.is_empty()) {
        if !tidy.is_empty() {
            tidy.push('\\');
        }
        tidy.push_str(part);
    }
    if share {
        tidy.insert_str(0, "\\\\");
    }
    tidy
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
    /// The settings a restricted Enye works with (see `rights`): of "My characters" only what
    /// cannot be turned into typed commands stays. An entry is kept when it, its upper-case form
    /// as the bar makes it and its lower-case form are each one letter outside ASCII; a program
    /// that rewrote the settings file gets to choose among letters, never to write a word.
    pub fn for_restricted(mut self) -> Self {
        let one_letter = |text: &str| {
            let mut chars = text.chars();
            // Not the full-width and half-width forms either: an old program can turn them into
            // the plain letters they look like.
            matches!((chars.next(), chars.next()), (Some(c), None) if c.is_alphabetic() && !c.is_ascii() && !('\u{FF00}'..='\u{FFEF}').contains(&c))
        };
        for entries in self.custom.values_mut() {
            entries.retain(|entry| one_letter(entry) && one_letter(&crate::tables::upper(entry)) && one_letter(&entry.to_lowercase()));
        }
        self.custom.retain(|_, entries| !entries.is_empty());
        self
    }

    pub fn sanitize(mut self) -> Self {
        self.version = 1;
        // In steps of 10 ms, as the sliders of the window show them.
        self.input_delay_ms = self.input_delay_ms.clamp(100, 1000) / 10 * 10;
        self.hold_delay_ms = self.hold_delay_ms.clamp(200, 2000) / 10 * 10;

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
        clean_list(&mut self.allowed_apps);
        clean_list(&mut self.game_folders);
        for folder in &mut self.game_folders {
            *folder = tidy_folder(folder);
        }
        self.game_folders.retain(|folder| is_folder_path(folder));
        self
    }

    /// Reads a configuration field by field: a value this version does not understand (one
    /// written by a newer version, or by hand) takes its default and everything else is kept.
    /// Only text that is not a JSON object at all is an error.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let serde_json::Value::Object(fields) = value else {
            return Err("the configuration is not a JSON object".to_string());
        };
        let mut merged = serde_json::to_value(Config::default()).map_err(|e| e.to_string())?;
        for (name, value) in fields {
            let Some(slot) = merged.get_mut(&name) else {
                continue;
            };
            let default = std::mem::replace(slot, value);
            if serde_json::from_value::<Config>(merged.clone()).is_err() {
                merged[&name] = default;
            }
        }
        serde_json::from_value::<Config>(merged)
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
    /// The file is not a configuration; it was kept aside as `config.json.bad`.
    Invalid,
    /// The file is there but could not be read right now (another program holds it, the disk
    /// failed). It was left alone: it may be perfectly good.
    Unreadable,
}

/// An empty file with this name next to the executables turns on portable mode.
pub const PORTABLE_MARKER: &str = "portable";
/// Folder, next to the executables, that holds the settings in portable mode.
pub const PORTABLE_DATA_DIR: &str = "data";

fn exe_dir() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    // With more rights than the desktop, the real path, with links resolved: it is the one that
    // was checked, and a junction on the way could be pointed elsewhere.
    #[cfg(windows)]
    let program = if crate::token::boundary() {
        crate::sys::plain_path(std::fs::canonicalize(&program).ok()?)
    } else {
        program
    };
    program.parent().map(Path::to_path_buf)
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

/// Reads a small text file, giving another program a moment to let go of it. Files saved by the
/// old Notepad as "Unicode" (UTF-16 with a mark) are understood too.
pub(crate) fn read_text(path: &Path, max_bytes: u64) -> io::Result<String> {
    let mut last = None;
    for attempt in 0..4 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        // The size is asked before reading: a huge file put there by someone else is never loaded.
        if fs::metadata(path).is_ok_and(|meta| meta.len() > max_bytes) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "file too big"));
        }
        match fs::read(path) {
            Ok(bytes) if bytes.len() as u64 > max_bytes => return Err(io::Error::new(io::ErrorKind::InvalidData, "file too big")),
            Ok(bytes) => return Ok(decode(&bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(e),
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| io::Error::other("could not read")))
}

fn decode(bytes: &[u8]) -> String {
    match bytes {
        [0xFF, 0xFE, rest @ ..] => {
            let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        }
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Reads the configuration. Only a file that was read and is not a configuration is set aside;
/// one that could not be read is left where it is, and the caller keeps what it had.
/// On while this process has more rights than the programs of the desktop (see `rights`), and in
/// the self-test that exercises that mode. It can be turned on and never off. Here it means:
/// nothing is written, renamed or removed in the settings folder, which any program of the user
/// can point somewhere else.
static RESTRICTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn restrict() {
    RESTRICTED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn restricted() -> bool {
    RESTRICTED.load(std::sync::atomic::Ordering::Relaxed)
}

/// The settings as read by a restricted Enye: from bytes somebody else read with the rights of
/// the desktop, never renaming a damaged file, and with what a restricted Enye may not type
/// taken out (`Config::for_restricted`).
pub fn load_restricted(read: io::Result<Vec<u8>>) -> (Config, LoadStatus) {
    let (config, status) = match read {
        Ok(bytes) => match Config::from_json(&decode(&bytes)) {
            Ok(config) => (config, LoadStatus::Loaded),
            Err(_) => (Config::default(), LoadStatus::Invalid),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => (Config::default(), LoadStatus::Missing),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => (Config::default(), LoadStatus::Invalid),
        Err(_) => (Config::default(), LoadStatus::Unreadable),
    };
    (config.for_restricted(), status)
}

pub fn load(dir: &Path) -> (Config, LoadStatus) {
    load_as(dir, restricted())
}

fn load_as(dir: &Path, read_only: bool) -> (Config, LoadStatus) {
    let path = dir.join(CONFIG_FILE);
    let text = match read_text(&path, MAX_FILE_BYTES) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (Config::default(), LoadStatus::Missing),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => String::new(),
        Err(_) => return (Config::default(), LoadStatus::Unreadable),
    };
    match Config::from_json(&text) {
        Ok(cfg) => (cfg, LoadStatus::Loaded),
        Err(_) => {
            if !read_only {
                let _ = fs::rename(&path, dir.join("config.json.bad"));
            }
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
    write_as(path, text, restricted())
}

fn write_as(path: &Path, text: &str, read_only: bool) -> io::Result<()> {
    if read_only {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "running as administrator: nothing is written",
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        use std::io::Write;
        let mut file = fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        // On disk before it takes the place of the good file: a power cut must not leave an empty one.
        file.sync_all()?;
    }
    fs::rename(&tmp, path)
}

/// Changes whenever the saved configuration changes: lets a window notice that another program
/// (another window, an import, the user by hand) wrote the file since it read it.
pub fn stamp(dir: &Path) -> u64 {
    fs::metadata(dir.join(CONFIG_FILE))
        .ok()
        .and_then(|meta| {
            let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
            Some((modified.as_millis() as u64) ^ meta.len().rotate_left(48))
        })
        .unwrap_or(0)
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

    /// Another program holding the file for a moment (an antivirus, a backup) is not a damaged file.
    #[cfg(windows)]
    #[test]
    fn a_file_that_cannot_be_read_right_now_is_left_alone() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp_dir("locked");
        let good = Config {
            trigger: Trigger::Arrows,
            ..Config::default()
        };
        save(&dir, &good).unwrap();
        let lock = fs::OpenOptions::new().read(true).share_mode(0).open(dir.join(CONFIG_FILE)).unwrap();
        assert_eq!(load(&dir).1, LoadStatus::Unreadable);
        assert!(!dir.join("config.json.bad").exists(), "never set aside");
        drop(lock);
        assert_eq!(load(&dir), (good, LoadStatus::Loaded));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_value_this_version_does_not_know_does_not_reset_the_rest() {
        let text = r#"{"trigger":"double-tap","position":"bottom-left","enabled":"yes","excludedApps":["game.exe"],"inputDelayMs":457}"#;
        let cfg = Config::from_json(text).unwrap();
        assert_eq!(cfg.trigger, Trigger::Space, "unknown value: the default");
        assert!(cfg.enabled, "wrong type: the default");
        assert_eq!(cfg.position, Position::BottomLeft);
        assert_eq!(cfg.excluded_apps, ["game.exe"]);
        assert_eq!(cfg.input_delay_ms, 450, "in steps of ten, as the slider shows it");
        assert!(Config::from_json("[1, 2]").is_err() && Config::from_json("nonsense").is_err());
    }

    #[test]
    fn a_file_saved_as_utf_16_is_read() {
        let dir = temp_dir("utf16");
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(r#"{"trigger":"both"}"#.encode_utf16().flat_map(u16::to_le_bytes));
        fs::write(dir.join(CONFIG_FILE), bytes).unwrap();
        assert_eq!(load(&dir).0.trigger, Trigger::Both);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn game_folders_must_be_full_paths_below_a_drive() {
        for good in ["D:\\Games", "d:/games/", "\\\\nas\\games", "C:\\a"] {
            assert!(is_folder_path(good), "{good}");
        }
        for bad in ["C:\\", "C:", "Games", "\\Games", "\\\\nas", "..\\x", ""] {
            assert!(!is_folder_path(bad), "{bad}");
        }
        let cfg = Config::from_json(r#"{"gameFolders":["C:\\","D:\\Games","juegos","E:/Steam//lib/","\\\\nas\\games\\"]}"#).unwrap();
        assert_eq!(
            cfg.game_folders,
            ["D:\\Games", "E:\\Steam\\lib", "\\\\nas\\games"],
            "written the way program paths are"
        );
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
    fn wrong_types_take_the_default_of_that_field_only() {
        assert_eq!(Config::from_json(r#"{"trigger":"jump"}"#).unwrap(), Config::default());
        let cfg = Config::from_json(r#"{"inputDelayMs":"fast","showDescription":true}"#).unwrap();
        assert_eq!(cfg.input_delay_ms, 300);
        assert!(cfg.show_description);
    }

    #[test]
    fn as_administrator_nothing_is_written_renamed_or_created() {
        let dir = temp_dir("read-only");
        fs::write(dir.join(CONFIG_FILE), "{ not json").unwrap();
        let (cfg, status) = load_as(&dir, true);
        assert_eq!(status, LoadStatus::Invalid);
        assert_eq!(cfg, Config::default());
        assert!(dir.join(CONFIG_FILE).exists(), "the damaged file stays where it is");
        assert!(!dir.join("config.json.bad").exists());
        let missing = dir.join("not-there").join(CONFIG_FILE);
        assert!(write_as(&missing, "{}", true).is_err());
        assert!(!dir.join("not-there").exists(), "no folder is made either");
        assert!(write_as(&dir.join("other.json"), "{}", true).is_err());
        assert!(!dir.join("other.json").exists() && !dir.join("other.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_bar_has_three_sizes_and_the_one_it_always_had_is_the_default() {
        assert_eq!(Config::default().bar_size, BarSize::Medium);
        assert_eq!(Config::from_json(r#"{"position":"center"}"#).unwrap().bar_size, BarSize::Medium);
        assert_eq!(Config::from_json(r#"{"barSize":"small"}"#).unwrap().bar_size, BarSize::Small);
        assert_eq!(Config::from_json(r#"{"barSize":"large"}"#).unwrap().bar_size, BarSize::Large);
        assert_eq!(
            Config::from_json(r#"{"barSize":"huge"}"#).unwrap().bar_size,
            BarSize::Medium,
            "unknown: the default"
        );
        assert!(BarSize::Small.factor() < BarSize::Medium.factor() && BarSize::Medium.factor() < BarSize::Large.factor());
        assert_eq!(BarSize::Medium.factor(), 1.0);
        assert!(Config::default().to_json().contains(r#""barSize": "medium""#));
    }

    #[test]
    fn restricted_drops_letters_that_an_old_program_would_turn_into_plain_ones() {
        let cfg = Config::from_json(r#"{"custom":{"a":["ａ","ā"],"c":["ｃ"]}}"#)
            .unwrap()
            .for_restricted();
        assert_eq!(cfg.custom.get("a").map(Vec::as_slice), Some(&["ā".to_string()][..]));
        assert!(!cfg.custom.contains_key("c"));
    }

    #[test]
    fn restricted_keeps_of_my_characters_only_single_letters_that_stay_single() {
        let json = r#"{"custom":{"a":["ā","C:\\a\\b","ab","ß","ﬃ","ﬁ","ı","ſ","ñ","é"],"n":["&","1","€","ǌ","ŉ"],"z":["ž"]}}"#;
        let config = Config::from_json(json).unwrap().for_restricted();
        assert_eq!(
            config.custom.get("a").unwrap(),
            &["ā", "ß", "ñ", "é"],
            "letters whose other case is one letter too"
        );
        assert_eq!(
            config.custom.get("n").unwrap(),
            &["ǌ"],
            "no symbols, digits or letters that upper-case into two"
        );
        assert_eq!(config.custom.get("z").unwrap(), &["ž"]);
        let emptied = Config::from_json(r#"{"custom":{"a":["abc"]}}"#).unwrap().for_restricted();
        assert!(emptied.custom.is_empty(), "a key left with nothing goes away");
    }

    #[test]
    fn a_restricted_load_takes_bytes_and_touches_no_file() {
        let (config, status) = load_restricted(Ok(br#"{"trigger":"both","custom":{"a":["rm -rf"]}}"#.to_vec()));
        assert_eq!((config.trigger, status), (Trigger::Both, LoadStatus::Loaded));
        assert!(config.custom.is_empty());
        assert_eq!(load_restricted(Ok(b"{ not json".to_vec())).1, LoadStatus::Invalid);
        assert_eq!(
            load_restricted(Err(io::Error::new(io::ErrorKind::NotFound, "x"))).1,
            LoadStatus::Missing
        );
        assert_eq!(
            load_restricted(Err(io::Error::new(io::ErrorKind::InvalidData, "too big"))).1,
            LoadStatus::Invalid
        );
        assert_eq!(
            load_restricted(Err(io::Error::new(io::ErrorKind::TimedOut, "x"))).1,
            LoadStatus::Unreadable
        );
        assert_eq!(
            load_restricted(Err(io::Error::new(io::ErrorKind::Unsupported, "x"))).0,
            Config::default()
        );
    }
}
