//! Settings window of Enye. It edits the configuration file and tells the agent to reload it.
#![windows_subsystem = "windows"]

use std::path::PathBuf;

use enye_core::config::{self, Config};
use enye_core::{import, keys, sys, tables};
use serde::Serialize;

const AGENT_EXE: &str = "enye.exe";
const MAX_IMPORT_BYTES: u64 = 1024 * 1024;
/// Older builds have no Mica backdrop, so the window paints its own background there.
const FIRST_WINDOWS_11_BUILD: u32 = 22000;
/// Where the browser engine that draws the window keeps its cache in portable mode, inside `data`.
const WEBVIEW_FOLDER: &str = "webview";
/// The only address the window can open; it is never taken from the interface.
const GUIDE_URL: &str = "https://github.com/ZahiriNatZuke/enye/wiki";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetInfo {
    id: &'static str,
    name_es: &'static str,
    name_en: &'static str,
    entries: Vec<(&'static str, Vec<&'static str>)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct State {
    config: Config,
    sets: Vec<SetInfo>,
    key_names: Vec<String>,
    startup: bool,
    /// The programs are on a removable or network drive, where starting with Windows is refused.
    startup_blocked: bool,
    agent_running: bool,
    agent_found: bool,
    powertoys_found: bool,
    powertoys_active: bool,
    games_known: usize,
    accent: String,
    system_spanish: bool,
    config_dir: String,
    portable: bool,
    /// The saved settings could not be read and were replaced by the defaults.
    config_reset: bool,
    /// Whether Windows draws the Mica backdrop behind the window (Windows 11).
    mica: bool,
    version: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportResult {
    config: Config,
    skipped_sets: Vec<String>,
}

#[derive(Serialize)]
struct AppInfo {
    exe: String,
    title: String,
}

fn agent_path() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.parent()?.join(AGENT_EXE);
    path.is_file().then_some(path)
}

fn powertoys_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Microsoft").join("PowerToys"))
}

fn read_small(path: &std::path::Path) -> Option<String> {
    let small = std::fs::metadata(path).ok()?.len() <= MAX_IMPORT_BYTES;
    small.then(|| std::fs::read_to_string(path).ok()).flatten()
}

fn powertoys_quick_accent_active() -> bool {
    powertoys_dir()
        .and_then(|dir| read_small(&dir.join("settings.json")))
        .and_then(|text| serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')).ok())
        .and_then(|root| root.get("enabled")?.get("QuickAccent")?.as_bool())
        .unwrap_or(false)
}

fn powertoys_settings() -> Option<String> {
    read_small(&powertoys_dir()?.join("QuickAccent").join("settings.json"))
}

#[tauri::command]
fn load_state() -> State {
    let dir = config::config_dir();
    let (config, status) = config::load(&dir);
    let sets = tables::SETS
        .iter()
        .map(|set| SetInfo {
            id: set.id,
            name_es: set.name_es,
            name_en: set.name_en,
            entries: set.entries.iter().map(|(key, chars)| (*key, chars.to_vec())).collect(),
        })
        .collect();
    State {
        config,
        sets,
        key_names: keys::all_key_names(),
        startup: agent_path().is_some_and(|path| sys::startup_points_to(&path.display().to_string())),
        startup_blocked: !on_fixed_drive(),
        agent_running: sys::agent_running(),
        agent_found: agent_path().is_some(),
        powertoys_found: powertoys_settings().is_some(),
        powertoys_active: powertoys_quick_accent_active(),
        games_known: sys::known_games().len(),
        accent: sys::accent_color(),
        system_spanish: sys::ui_language_is_spanish(),
        config_dir: dir.display().to_string(),
        portable: config::is_portable(),
        config_reset: status == config::LoadStatus::Invalid || config::reset_pending(&dir),
        mica: sys::windows_build() >= FIRST_WINDOWS_11_BUILD,
        version: env!("CARGO_PKG_VERSION"),
    }
}

fn store(config: Config) -> Result<Config, String> {
    let config = config.sanitize();
    config::save(&config::config_dir(), &config).map_err(|e| e.to_string())?;
    sys::notify_agent();
    Ok(config)
}

#[tauri::command]
fn save_config(config: Config) -> Result<Config, String> {
    store(config)
}

fn on_fixed_drive() -> bool {
    std::env::current_exe().is_ok_and(|path| sys::on_fixed_drive(&path.display().to_string()))
}

#[tauri::command]
fn set_startup(enabled: bool) -> bool {
    match (enabled, agent_path()) {
        (true, _) if !on_fixed_drive() => false,
        (true, Some(path)) => sys::set_startup(Some(&path.display().to_string())),
        (true, None) => false,
        (false, _) => sys::set_startup(None),
    }
}

#[tauri::command]
fn running_apps() -> Vec<AppInfo> {
    sys::visible_apps()
        .into_iter()
        .map(|app| AppInfo {
            exe: app.exe,
            title: app.title,
        })
        .collect()
}

#[tauri::command]
fn import_powertoys() -> Result<ImportResult, String> {
    let text = powertoys_settings().ok_or("not-found")?;
    let (current, _) = config::load(&config::config_dir());
    let imported = import::from_powertoys(&text, &current)?;
    Ok(ImportResult {
        config: store(imported.config)?,
        skipped_sets: imported.skipped_sets,
    })
}

#[tauri::command]
fn start_agent() -> bool {
    agent_path().is_some_and(|path| std::process::Command::new(path).spawn().is_ok())
}

/// Opens the guide in the default browser, through the system's own `explorer.exe`.
#[tauri::command]
fn open_guide() -> bool {
    let Some(root) = std::env::var_os("SystemRoot") else { return false };
    std::process::Command::new(PathBuf::from(root).join("explorer.exe"))
        .arg(GUIDE_URL)
        .spawn()
        .is_ok()
}

#[tauri::command]
fn agent_running() -> bool {
    sys::agent_running()
}

#[tauri::command]
fn set_window_theme(window: tauri::WebviewWindow, theme: String) {
    let theme = match theme.as_str() {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    };
    let _ = window.set_theme(theme);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_config,
            set_startup,
            running_apps,
            import_powertoys,
            start_agent,
            agent_running,
            open_guide,
            set_window_theme
        ])
        .setup(|app| {
            // The window is created here, not from the configuration file, so that in portable mode
            // the browser engine keeps its own files next to the program too.
            let window = app.config().app.windows.first().ok_or("no window is configured")?;
            let mut builder = tauri::WebviewWindowBuilder::from_config(app.handle(), window)?;
            if config::is_portable() {
                builder = builder.data_directory(config::config_dir().join(WEBVIEW_FOLDER));
            }
            builder.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start the settings window");
}
