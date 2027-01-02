//! Settings window of Enye. It edits the configuration file and tells the agent to reload it.
#![windows_subsystem = "windows"]

mod updates;

use std::path::PathBuf;

use enye_core::config::{self, Config};
use enye_core::status::Agent;
use enye_core::{game, import, keys, sys, tables, CMD_PAUSE, CMD_PUBLISH, CMD_RESUME};
use serde::Serialize;
use tauri::Manager;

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
    /// The keys that carry another sign on the keyboard layout in use: name of the key, its sign.
    key_labels: std::collections::BTreeMap<String, String>,
    /// The programs are on a removable or network drive, where starting with Windows is refused.
    startup_blocked: bool,
    agent: AgentInfo,
    #[serde(flatten)]
    fresh: Fresh,
    accent: String,
    system_spanish: bool,
    config_dir: String,
    portable: bool,
    /// The saved settings were not a configuration and were replaced by the defaults.
    config_reset: bool,
    /// The saved settings are there but could not be read right now. Nothing may be saved over them.
    config_unreadable: bool,
    /// Whether Windows draws the Mica backdrop behind the window (Windows 11).
    mica: bool,
    version: &'static str,
}

/// What can change while the window is open without the window doing it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Fresh {
    startup: bool,
    /// Enye is in the list of programs that start with Windows, and Windows has it turned off there.
    startup_disabled: bool,
    agent_found: bool,
    powertoys_found: bool,
    powertoys_active: bool,
    games_known: usize,
    /// Changes when the saved configuration changes.
    stamp: String,
}

/// What the running copy of Enye says about itself.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct AgentInfo {
    /// `stopped`, `older` (a copy from before 0.2.0, which says nothing else), `running`, `paused` or `off`.
    state: &'static str,
    tray_icon: bool,
    listening: bool,
    /// Why Enye did not listen the last time it held back, and in which program.
    held_why: Option<&'static str>,
    held_program: Option<String>,
    triggers: u32,
    bars: u32,
    picks: u32,
    focus_lost: u32,
    fullscreen: u32,
    /// The copy that runs does so as administrator.
    elevated: bool,
    factory: bool,
    /// Path of the copy that runs, when it is not the one next to this window: it reads other settings.
    other_copy: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Saved {
    config: Config,
    /// False when Enye is running and could not be told to read the change.
    applied: bool,
    stamp: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportResult {
    #[serde(flatten)]
    saved: Saved,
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

fn fresh(dir: &std::path::Path) -> Fresh {
    let neighbour = agent_path().map(|path| path.display().to_string());
    Fresh {
        startup: neighbour.as_deref().is_some_and(sys::startup_points_to) && !sys::startup_disabled_by_windows(),
        startup_disabled: neighbour.as_deref().is_some_and(sys::startup_points_to) && sys::startup_disabled_by_windows(),
        agent_found: neighbour.is_some(),
        powertoys_found: powertoys_settings().is_some(),
        powertoys_active: powertoys_quick_accent_active(),
        games_known: sys::known_games().len(),
        stamp: config::stamp(dir).to_string(),
    }
}

fn agent_info() -> AgentInfo {
    let status = match sys::agent_status() {
        Agent::Stopped => {
            return AgentInfo {
                state: "stopped",
                ..AgentInfo::default()
            }
        }
        Agent::Older => None,
        Agent::Running(status) => Some(status),
    };
    let running = sys::agent_exe_path();
    let neighbour = agent_path().map(|path| path.display().to_string());
    // An elevated copy does not tell its path to a normal window: unknown is not "another copy".
    let other_copy = (!running.is_empty() && neighbour.is_some_and(|path| !path.eq_ignore_ascii_case(&running))).then_some(running);
    let Some(status) = status else {
        return AgentInfo {
            state: "older",
            tray_icon: true,
            other_copy,
            ..AgentInfo::default()
        };
    };
    let (held_why, held_program) = status.held.map_or((None, None), |(why, program)| (Some(why.code()), Some(program)));
    AgentInfo {
        state: match (status.enabled, status.paused) {
            (false, _) => "off",
            (true, true) => "paused",
            (true, false) => "running",
        },
        tray_icon: status.tray_icon,
        listening: status.listening,
        held_why,
        held_program,
        triggers: status.counts.triggers,
        bars: status.counts.bars,
        picks: status.counts.picks,
        focus_lost: status.counts.focus_lost,
        fullscreen: status.counts.fullscreen,
        // What the window says is checked with Windows: a title is text any program can write.
        elevated: status.elevated && enye_core::token::agent_elevated() == Some(true),
        factory: status.factory,
        other_copy,
    }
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
    let key_names = keys::all_key_names();
    let key_labels = key_names
        .iter()
        .filter(|name| name.chars().count() > 1)
        .filter_map(|name| Some((name.clone(), sys::key_label(keys::key_from_name(name)?)?.to_string())))
        .collect();
    State {
        config,
        sets,
        key_names,
        key_labels,
        startup_blocked: !on_fixed_drive(),
        agent: agent_info(),
        fresh: fresh(&dir),
        accent: sys::accent_color(),
        system_spanish: sys::ui_language_is_spanish(),
        config_dir: dir.display().to_string(),
        portable: config::is_portable(),
        config_reset: status == config::LoadStatus::Invalid || config::reset_pending(&dir),
        config_unreadable: status == config::LoadStatus::Unreadable,
        mica: sys::windows_build() >= FIRST_WINDOWS_11_BUILD,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// What the window looks at again when it gets the focus back.
#[tauri::command]
fn refresh() -> Fresh {
    fresh(&config::config_dir())
}

/// The state of the running copy. The window asks once a second while it is visible: it is the
/// title of a window, read without waking Enye up.
#[tauri::command]
fn agent_state(counts: bool) -> AgentInfo {
    if counts {
        // The counters are published when something else changes; ask for them as they are now.
        sys::agent_command(CMD_PUBLISH);
    }
    agent_info()
}

#[tauri::command]
fn pause_agent(paused: bool) -> bool {
    sys::agent_command(if paused { CMD_PAUSE } else { CMD_RESUME })
}

#[tauri::command]
fn quit_agent() -> bool {
    sys::close_agent()
}

fn store(config: Config) -> Result<Saved, String> {
    let dir = config::config_dir();
    let config = config.sanitize();
    config::save(&dir, &config).map_err(|e| e.to_string())?;
    let applied = !sys::agent_running() || sys::notify_agent();
    Ok(Saved {
        config,
        applied,
        stamp: config::stamp(&dir).to_string(),
    })
}

/// Saves what the window shows. `stamp` is the one the window got with the configuration it is
/// editing: if the file changed since, or cannot be read right now, nothing is written over it.
#[tauri::command]
fn save_config(config: Config, stamp: String) -> Result<Saved, String> {
    let dir = config::config_dir();
    if config::load(&dir).1 == config::LoadStatus::Unreadable {
        return Err("unreadable".to_string());
    }
    if config::stamp(&dir).to_string() != stamp {
        return Err("changed".to_string());
    }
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

/// The open programs an entry of the excluded list would match, to show how far a short name reaches.
#[tauri::command]
fn entry_matches(entry: String) -> Vec<String> {
    if entry.chars().count() > 260 {
        return Vec::new();
    }
    sys::visible_apps()
        .into_iter()
        .filter(|app| game::matches_entry(&app.path.to_lowercase(), &entry))
        .map(|app| app.exe)
        .take(12)
        .collect()
}

/// Whether a folder the user just added is there, to point out a typing mistake. A folder on
/// another computer is not looked at: asking would connect to that computer, and Enye's own code
/// never starts a connection. It is taken as being there.
#[tauri::command(async)]
fn folder_exists(path: String) -> bool {
    let mut first = path.chars();
    let (one, two) = (first.next(), first.next());
    let separator = |c: Option<char>| matches!(c, Some('\\' | '/'));
    // Another computer, however the two separators are written, or a drive letter that stands for
    // a folder of another computer.
    if (separator(one) && separator(two)) || sys::on_network_drive(&path) {
        return true;
    }
    path.chars().count() <= 260 && std::path::Path::new(&path).is_dir()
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
    let (current, status) = config::load(&config::config_dir());
    if status == config::LoadStatus::Unreadable {
        return Err("unreadable".to_string());
    }
    let imported = import::from_powertoys(&text, &current)?;
    Ok(ImportResult {
        saved: store(imported.config)?,
        skipped_sets: imported.skipped_sets,
    })
}

#[tauri::command]
fn start_agent() -> bool {
    agent_path().is_some_and(|path| std::process::Command::new(path).spawn().is_ok())
}

/// Opens one of the two addresses of this program in the default browser, through the system's own `explorer.exe`.
fn open_address(address: &'static str) -> bool {
    let Some(root) = std::env::var_os("SystemRoot") else { return false };
    std::process::Command::new(PathBuf::from(root).join("explorer.exe"))
        .arg(address)
        .spawn()
        .is_ok()
}

#[tauri::command]
fn open_guide() -> bool {
    open_address(GUIDE_URL)
}

#[tauri::command]
fn open_releases() -> bool {
    open_address(updates::RELEASES_PAGE)
}

/// Both wait for the network, so they run outside the thread that draws the window.
#[tauri::command(async)]
fn find_update() -> Result<updates::Found, String> {
    updates::find()
}

#[tauri::command(async)]
fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    updates::install()?;
    app.exit(0);
    Ok(())
}

/// The window was minimised and has nothing unsaved: with Enye running and its icon in the
/// notification area, the window closes and the icon is what stays. Returns false, and the window
/// stays minimised, when there would be nothing left to open it again from.
#[tauri::command]
fn close_to_tray(app: tauri::AppHandle) -> bool {
    let reachable = matches!(sys::agent_status(), Agent::Running(status) if status.tray_icon) || sys::agent_status() == Agent::Older;
    if reachable {
        app.exit(0);
    }
    reachable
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

/// The window was already shown: it is done once, so that a late call never brings back one that was
/// minimised since.
static REVEALED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How long the page may take to be drawn before the window is shown anyway.
const REVEAL_LIMIT: std::time::Duration = std::time::Duration::from_secs(3);

fn reveal(window: &tauri::WebviewWindow) {
    if !REVEALED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// The page is drawn, with its theme: now the window can be seen.
#[tauri::command]
fn page_ready(window: tauri::WebviewWindow) {
    reveal(&window);
}

fn main() {
    sys::load_libraries_from_the_system_only();
    // One window per configuration: two would overwrite each other's changes. The second one
    // brings the first to the front and ends.
    // This window never works with more rights than the desktop (run as administrator): it writes
    // a folder that any program of the user can point somewhere else. Started so, it starts itself
    // again with the rights of the desktop and ends; its page is never shown with those rights.
    if enye_core::token::boundary() {
        let again = std::env::current_exe()
            .ok()
            .and_then(|exe| enye_core::token::spawn_with_desktop_rights(&exe, &std::env::args().skip(1).collect::<Vec<_>>()));
        if again.is_none() {
            sys::say(
                "La configuración de Enye no se abre como administrador, y no se pudo abrir con los permisos normales del escritorio. Ábrela sin «Ejecutar como administrador».",
                "Enye's settings do not open as administrator, and could not be opened with the normal rights of the desktop. Open them without \"Run as administrator\".",
            );
        }
        return;
    }
    let tag = sys::settings_tag(&config::config_dir());
    let name = format!("Local\\EnyeSettings-{tag:016x}");
    let mut alone = sys::single_instance(&name);
    // After an update the window that installed it is still ending: it is waited for, not brought back.
    if std::env::args().nth(1).as_deref() == Some(updates::UPDATED) {
        for _ in 0..100 {
            if alone {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            alone = sys::single_instance(&name);
        }
    }
    if !alone {
        sys::show_settings_window(tag);
        return;
    }
    updates::clean_up();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_state,
            refresh,
            save_config,
            set_startup,
            running_apps,
            entry_matches,
            folder_exists,
            import_powertoys,
            start_agent,
            agent_state,
            pause_agent,
            quit_agent,
            close_to_tray,
            open_guide,
            set_window_theme,
            page_ready,
            open_releases,
            find_update,
            install_update
        ])
        .on_window_event(|window, event| {
            // Minimising asks the page, which knows whether something is still unsaved or half typed.
            if matches!(event, tauri::WindowEvent::Resized(_)) && window.is_minimized().unwrap_or(false) {
                if let Some(webview) = window.app_handle().get_webview_window(window.label()) {
                    let _ = webview.eval("window.enyeMinimized && window.enyeMinimized()");
                }
            }
        })
        .setup(move |app| {
            // The window is created here, not from the configuration file, so that in portable mode
            // the browser engine keeps its own files next to the program too.
            let window = app.config().app.windows.first().ok_or("no window is configured")?;
            let mut builder = tauri::WebviewWindowBuilder::from_config(app.handle(), window)?
                // Seen only once its page is drawn: its background is translucent, and an empty one flickers.
                .visible(false)
                // The window shows its own page and nothing else: it never goes anywhere.
                .on_navigation(|url| matches!(url.scheme(), "tauri" | "about") || url.host_str() == Some("tauri.localhost"));
            if config::is_portable() {
                builder = builder.data_directory(config::config_dir().join(WEBVIEW_FOLDER));
            }
            let built = builder.build()?;
            // Says which settings this window edits, for whoever wants to bring it to the front.
            if let Ok(hwnd) = built.hwnd() {
                sys::mark_settings_window(hwnd.0 as isize, tag);
            }
            // A page that fails to start must not leave a program running with no window.
            std::thread::spawn(move || {
                std::thread::sleep(REVEAL_LIMIT);
                reveal(&built);
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start the settings window");
}
