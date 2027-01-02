//! The resident agent: keyboard hook, timer, foreground tracking and tray icon, all on one thread.
//!
//! Rules that keep the single thread safe:
//! - `APP` is never borrowed across a call that can re-enter this thread (`SendInput`,
//!   `TrackPopupMenu`, `SetWindowPos`, `MessageBoxW`). Code borrows, copies what it needs, releases.
//! - The hook uses `try_borrow_mut`; if the state is busy the key simply passes.
//! - Keys are injected inside the hook call. Windows hands physical keys to a low-level hook one at
//!   a time and waits for the answer, so nothing physical can slip between swallowed and sent keys.
//! - Nothing that is typed is stored or logged. Only characters picked from the bar are counted.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use enye_core::config::{self, Config, Language};
use enye_core::game::{self, Verdict};
use enye_core::keys::{VK_BACK, VK_CAPITAL, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT};
use enye_core::machine::{Action, Key, KeyEvent, Machine, Mods, Out, Settings, Source};
use enye_core::sys::{self, wide};
use enye_core::usage::{Usage, USAGE_FILE};
use enye_core::{tables, AGENT_WINDOW_CLASS, MSG_RELOAD};

use crate::bar;
use crate::win::*;

/// Marks the keys Enye sends, so its own hook ignores them.
pub const TAG: usize = 0x454E_5945;
const TIMER_ID: usize = 1;
const MSG_TRAY: u32 = WM_APP + 2;
/// The usage counters are written this long after the last pick, once the typing has paused.
const USAGE_TIMER_ID: usize = 2;
const USAGE_SAVE_DELAY_MS: u32 = 3000;
/// Windows can remove a low-level hook without telling its owner; it is put back at this pace.
const WATCHDOG_TIMER_ID: usize = 3;
const WATCHDOG_MS: u32 = 60_000;
/// In "just hold the letter" every press of a letter would ask about full screen; one answer serves this long.
const FULLSCREEN_CACHE_MS: u64 = 1000;
const GAMES_REFRESH_MS: u64 = 60_000;
const SETTINGS_EXE: &str = "enye-settings.exe";
const SETTINGS_WINDOW_TITLE: &str = "Enye";

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_ICON: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Longest times seen in the hook, in microseconds, split by who spent them: Enye deciding what to
/// do with a key, Windows delivering the keys Enye sends, and the other programs in the hook chain.
/// Only durations are kept, never which key. The self-test reads them.
static SLOWEST_DECISION: AtomicU64 = AtomicU64::new(0);
static SLOWEST_SEND: AtomicU64 = AtomicU64::new(0);
static SLOWEST_CHAIN: AtomicU64 = AtomicU64::new(0);
static SLOWEST_ARRIVAL: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Time spent inside `SendInput` during the key being handled, to leave it out of the decision time.
    static SEND_MICROS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub struct HookTimes {
    pub decision_micros: u64,
    pub send_micros: u64,
    pub chain_micros: u64,
    /// How long a key took to reach this hook after Windows stamped it: time spent before Enye.
    pub arrival_ms: u64,
}

pub fn hook_times() -> HookTimes {
    HookTimes {
        decision_micros: SLOWEST_DECISION.load(Ordering::Relaxed),
        send_micros: SLOWEST_SEND.load(Ordering::Relaxed),
        chain_micros: SLOWEST_CHAIN.load(Ordering::Relaxed),
        arrival_ms: SLOWEST_ARRIVAL.load(Ordering::Relaxed),
    }
}

struct App {
    hook: HANDLE,
    event_hook: HANDLE,
    dir: PathBuf,
    cfg: Config,
    keys: Vec<u32>,
    usage: Usage,
    usage_dirty: bool,
    usage_writer: Option<std::thread::JoinHandle<()>>,
    fullscreen: bool,
    fullscreen_at: u64,
    machine: Machine,
    games: HashSet<String>,
    games_read_at: u64,
    verdict: Verdict,
    paused: bool,
    /// Ignores the foreground verdict (self-test).
    forced: bool,
    gesture_window: HWND,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut guard| guard.as_mut().map(f)))
}

struct Chars<'a> {
    cfg: &'a Config,
    usage: &'a Usage,
    keys: &'a [u32],
}

impl Source for Chars<'_> {
    fn has(&self, vk: u32) -> bool {
        self.keys.contains(&vk)
    }

    fn chars(&self, vk: u32, upper: bool) -> Vec<String> {
        let mut chars = tables::chars_for(self.cfg, vk);
        if self.cfg.sort_by_usage {
            self.usage.sort(&mut chars);
        }
        if upper {
            chars = tables::to_upper_all(chars);
        }
        chars
    }
}

fn machine_settings(cfg: &Config) -> Settings {
    Settings {
        trigger: cfg.trigger,
        input_delay_ms: cfg.input_delay_ms,
        hold_delay_ms: cfg.hold_delay_ms,
        start_from_left: cfg.start_from_left,
    }
}

fn spanish(cfg: &Config) -> bool {
    match cfg.language {
        Language::Es => true,
        Language::En => false,
        // SAFETY: plain query. Primary language 0x0A is Spanish.
        Language::Auto => unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x0A },
    }
}

fn mods() -> Mods {
    Mods {
        shift: key_down(VK_SHIFT),
        // SAFETY: plain query; the low bit is the toggle state.
        caps: unsafe { GetKeyState(VK_CAPITAL as i32) & 1 != 0 },
        blocking: key_down(VK_CONTROL) || key_down(VK_MENU) || key_down(VK_LWIN) || key_down(VK_RWIN),
    }
}

fn exclusive_fullscreen() -> bool {
    let mut state = 0i32;
    // SAFETY: the out pointer is valid for the call.
    unsafe { SHQueryUserNotificationState(&mut state) == 0 && state == QUNS_RUNNING_D3D_FULL_SCREEN }
}

fn key_input(vk: u32, scan: u32, flags: u32) -> INPUT {
    INPUT {
        kind: INPUT_KEYBOARD,
        data: INPUT_DATA {
            ki: KEYBDINPUT {
                wVk: vk as u16,
                wScan: scan as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: TAG,
            },
        },
    }
}

fn flush(batch: &mut Vec<INPUT>) -> bool {
    if batch.is_empty() {
        return true;
    }
    let started = Instant::now();
    // SAFETY: pointer, count and element size describe the same vector.
    let sent = unsafe { SendInput(batch.len() as u32, batch.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    let micros = started.elapsed().as_micros() as u64;
    SLOWEST_SEND.fetch_max(micros, Ordering::Relaxed);
    SEND_MICROS.with(|total| total.set(total.get() + micros));
    let complete = sent as usize == batch.len();
    batch.clear();
    complete
}

/// Sends keys to the focused window. Returns false if Windows rejected any of them.
pub fn send(outs: &[Out]) -> bool {
    let extended = |key: &Key| if key.extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let mut batch: Vec<INPUT> = Vec::with_capacity(8);
    let mut complete = true;
    for (index, out) in outs.iter().enumerate() {
        match out {
            Out::Backspace => {
                batch.push(key_input(VK_BACK, 0x0E, 0));
                batch.push(key_input(VK_BACK, 0x0E, KEYEVENTF_KEYUP));
                // Backspaces in a row travel together; the pause comes once, after the last one.
                if outs.get(index + 1) == Some(&Out::Backspace) {
                    continue;
                }
                complete &= flush(&mut batch);
                // Some terminals drop a character that arrives glued to the backspace.
                // SAFETY: plain sleep.
                unsafe { Sleep(1) };
            }
            Out::Text(text) => {
                for unit in text.encode_utf16() {
                    batch.push(key_input(0, u32::from(unit), KEYEVENTF_UNICODE));
                    batch.push(key_input(0, u32::from(unit), KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
                }
            }
            Out::KeyDown(key) => batch.push(key_input(key.vk, key.scan, extended(key))),
            Out::Tap(key) => {
                batch.push(key_input(key.vk, key.scan, extended(key)));
                batch.push(key_input(key.vk, key.scan, extended(key) | KEYEVENTF_KEYUP));
            }
        }
    }
    complete & flush(&mut batch)
}

fn run_actions(actions: Vec<Action>) {
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    for action in actions {
        match action {
            Action::Inject(outs) => {
                send(&outs);
            }
            Action::Show { chars, selected } => {
                let look = with_app(|app| {
                    // SAFETY: plain query.
                    app.gesture_window = unsafe { GetForegroundWindow() };
                    bar::Look {
                        position: app.cfg.position,
                        describe: app.cfg.show_description,
                        theme: app.cfg.theme,
                    }
                });
                if let Some(look) = look {
                    bar::show(chars, selected, look);
                }
            }
            Action::Select(index) => bar::select(index),
            Action::Hide => bar::hide(),
            // SAFETY: timer on our own window.
            Action::Timer(Some(ms)) => unsafe {
                SetTimer(hwnd, TIMER_ID, ms, 0);
            },
            // SAFETY: as above.
            Action::Timer(None) => unsafe {
                KillTimer(hwnd, TIMER_ID);
            },
            Action::Used(ch) => {
                let counted = with_app(|app| {
                    if app.cfg.sort_by_usage {
                        app.usage.bump(&ch);
                        app.usage_dirty = true;
                    }
                    app.usage_dirty
                });
                if counted == Some(true) {
                    // Saved later and on another thread, never from the hook. Each pick restarts the wait.
                    // SAFETY: timer on our own window.
                    unsafe { SetTimer(hwnd, USAGE_TIMER_ID, USAGE_SAVE_DELAY_MS, 0) };
                }
            }
        }
    }
}

/// Returns true when the key must not reach the application.
fn handle_key(info: &KBDLLHOOKSTRUCT, down: bool) -> bool {
    let event = KeyEvent {
        key: Key {
            vk: info.vkCode,
            scan: info.scanCode,
            extended: info.flags & LLKHF_EXTENDED != 0,
        },
        down,
        time: now(),
        mods: mods(),
    };
    let step = with_app(|app| {
        let source = Chars {
            cfg: &app.cfg,
            usage: &app.usage,
            keys: &app.keys,
        };
        let watch_fullscreen = app.cfg.game_mode && app.cfg.detect_fullscreen;
        if app.machine.would_trigger(&event) {
            if watch_fullscreen && exclusive_fullscreen() {
                app.machine.reset();
                return None;
            }
            // SAFETY: plain query.
            app.gesture_window = unsafe { GetForegroundWindow() };
        } else if watch_fullscreen && app.machine.would_arm_hold(&event, &source) {
            // "Just hold the letter" has no trigger key to ask at, and holding a letter is how games
            // move: ask before the first repeat is swallowed.
            if app.fullscreen_at == 0 || event.time.saturating_sub(app.fullscreen_at) > FULLSCREEN_CACHE_MS {
                app.fullscreen = exclusive_fullscreen();
                app.fullscreen_at = event.time;
            }
            if app.fullscreen {
                app.machine.reset();
                return None;
            }
        }
        Some(app.machine.on_key(event, &source))
    });
    match step.flatten() {
        Some(step) => {
            run_actions(step.actions);
            step.swallow
        }
        None => false,
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == 0 {
        // SAFETY: for code 0 Windows passes a valid KBDLLHOOKSTRUCT in lparam.
        let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        if info.dwExtraInfo != TAG {
            let message = wparam as u32;
            let down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
            let up = message == WM_KEYUP || message == WM_SYSKEYUP;
            if down || up {
                let waited = u64::from((now() as u32).wrapping_sub(info.time));
                // A stamp from another clock gives nonsense; a real wait is never this long.
                if waited < 60_000 {
                    SLOWEST_ARRIVAL.fetch_max(waited, Ordering::Relaxed);
                }
                SEND_MICROS.with(|total| total.set(0));
                let started = Instant::now();
                let swallow = handle_key(info, down);
                let own = (started.elapsed().as_micros() as u64).saturating_sub(SEND_MICROS.with(std::cell::Cell::get));
                SLOWEST_DECISION.fetch_max(own, Ordering::Relaxed);
                if swallow {
                    return 1;
                }
            }
            let started = Instant::now();
            // SAFETY: forwarding the unchanged arguments.
            let result = unsafe { CallNextHookEx(0, code, wparam, lparam) };
            SLOWEST_CHAIN.fetch_max(started.elapsed().as_micros() as u64, Ordering::Relaxed);
            return result;
        }
    }
    // SAFETY: forwarding the unchanged arguments.
    unsafe { CallNextHookEx(0, code, wparam, lparam) }
}

fn on_timer() {
    let actions = with_app(|app| {
        let source = Chars {
            cfg: &app.cfg,
            usage: &app.usage,
            keys: &app.keys,
        };
        app.machine.tick(mods(), &key_down, &source)
    });
    run_actions(actions.unwrap_or_default());
}

/// Installs or removes the keyboard hook according to the current state.
fn sync_hook() {
    let actions = with_app(|app| {
        let wanted = app.forced || (app.cfg.enabled && !app.paused && !app.verdict.suppresses());
        // SAFETY: hook handles are ours; a failed install leaves 0 and is retried on the next change.
        unsafe {
            if !wanted {
                let actions = app.machine.cancel(now());
                app.machine.reset();
                if app.hook != 0 {
                    UnhookWindowsHookEx(app.hook);
                    app.hook = 0;
                }
                return actions;
            }
            // A letter whose key-up never came would keep the machine armed for ever, and the hook
            // would never be put back.
            let actions = app.machine.forget_released(&key_down);
            // Reinstalling while idle also recovers from a silent removal by Windows.
            if app.hook == 0 || app.machine.idle() {
                if app.hook != 0 {
                    UnhookWindowsHookEx(app.hook);
                }
                app.hook = SetWindowsHookExW(WH_KEYBOARD_LL, hook_proc, GetModuleHandleW(std::ptr::null()), 0);
            }
            actions
        }
    });
    run_actions(actions.unwrap_or_default());
}

fn on_foreground(window: HWND) {
    // SAFETY: plain query. Stale events for a window that is no longer in front are ignored.
    if window == 0 || window != unsafe { GetForegroundWindow() } {
        return;
    }
    let path = sys::window_exe_path(window);
    let actions = with_app(|app| {
        let time = now();
        if app.games_read_at == 0 || time - app.games_read_at > GAMES_REFRESH_MS {
            app.games = sys::known_games();
            app.games_read_at = time;
        }
        app.verdict = game::classify(&app.cfg, &app.games, &path);
        if app.machine.active() && window != app.gesture_window {
            app.machine.cancel(time)
        } else {
            Vec::new()
        }
    });
    run_actions(actions.unwrap_or_default());
    sync_hook();
}

unsafe extern "system" fn foreground_proc(_hook: HANDLE, event: u32, window: HWND, object: i32, _child: i32, _thread: u32, _time: u32) {
    if event == EVENT_SYSTEM_FOREGROUND && object == 0 {
        on_foreground(window);
    }
}

impl App {
    fn apply_config(&mut self, cfg: Config) {
        self.keys = tables::active_keys(&cfg);
        self.machine.set_settings(machine_settings(&cfg));
        if !cfg.sort_by_usage && !self.usage.is_empty() {
            self.usage.clear();
            self.usage_dirty = true;
        }
        self.cfg = cfg;
    }
}

/// Writes the counters on a thread of its own: a slow disk (a USB stick, an antivirus looking at
/// the file) must never hold the thread that every key of the system goes through.
fn save_usage() {
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    with_app(|app| {
        // SAFETY: timer on our own window.
        unsafe { KillTimer(hwnd, USAGE_TIMER_ID) };
        if !app.usage_dirty {
            return;
        }
        if app.usage_writer.as_ref().is_some_and(|writer| !writer.is_finished()) {
            // The previous write is still going: try again later instead of waiting for it here.
            // SAFETY: as above.
            unsafe { SetTimer(hwnd, USAGE_TIMER_ID, USAGE_SAVE_DELAY_MS, 0) };
            return;
        }
        app.usage_dirty = false;
        let (usage, dir) = (app.usage.clone(), app.dir.clone());
        app.usage_writer = Some(std::thread::spawn(move || {
            let _ = usage.save(&dir);
        }));
    });
}

fn reload() {
    let actions = with_app(|app| {
        let actions = app.machine.cancel(now());
        let (cfg, _) = config::load(&app.dir);
        app.apply_config(cfg);
        actions
    });
    run_actions(actions.unwrap_or_default());
    save_usage();
    // SAFETY: plain query.
    on_foreground(unsafe { GetForegroundWindow() });
    sync_hook();
    tray_update(NIM_MODIFY);
}

fn tray_update(message: u32) {
    let Some((paused, es)) = with_app(|app| (app.paused, spanish(&app.cfg))).filter(|_| tray_enabled()) else {
        return;
    };
    let tip = match (paused, es) {
        (false, _) => "Enye",
        (true, true) => "Enye · en pausa",
        (true, false) => "Enye · paused",
    };
    // SAFETY: the struct is zeroed, sized and filled before the call; the tip fits its buffer.
    unsafe {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = MAIN_HWND.load(Ordering::Relaxed);
        data.uID = 1;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = MSG_TRAY;
        data.hIcon = TRAY_ICON.load(Ordering::Relaxed);
        for (slot, unit) in data.szTip.iter_mut().zip(tip.encode_utf16().take(127)) {
            *slot = unit;
        }
        Shell_NotifyIconW(message, &data);
    }
}

fn tray_enabled() -> bool {
    TRAY_ICON.load(Ordering::Relaxed) != 0
}

fn tray_remove() {
    if !tray_enabled() {
        return;
    }
    // SAFETY: as in `tray_update`.
    unsafe {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = MAIN_HWND.load(Ordering::Relaxed);
        data.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

fn open_settings() {
    let es = with_app(|app| spanish(&app.cfg)).unwrap_or(false);
    // SAFETY: window lookup and activation with NUL-terminated strings.
    unsafe {
        let open = FindWindowW(wide("Tauri Window").as_ptr(), wide(SETTINGS_WINDOW_TITLE).as_ptr());
        if open != 0 {
            if IsIconic(open) != 0 {
                ShowWindow(open, SW_RESTORE);
            }
            SetForegroundWindow(open);
            return;
        }
    }
    let exe = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join(SETTINGS_EXE)));
    // Starting a program can take a while (an antivirus reading a new file): not on the keyboard thread.
    std::thread::spawn(move || {
        let started = exe.is_some_and(|path| std::process::Command::new(path).spawn().is_ok());
        if !started {
            let text = if es {
                "No se encontró enye-settings.exe junto a enye.exe."
            } else {
                "enye-settings.exe was not found next to enye.exe."
            };
            // SAFETY: NUL-terminated strings; nothing of the agent's state is touched here.
            unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Enye").as_ptr(), MB_ICONERROR) };
        }
    });
}

fn tray_menu() {
    let Some((paused, es)) = with_app(|app| (app.paused, spanish(&app.cfg))) else {
        return;
    };
    let labels = if es {
        ["Configuración…", "En pausa", "Salir"]
    } else {
        ["Settings…", "Paused", "Exit"]
    };
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    // SAFETY: the menu lives only inside this block; the state is not borrowed while it is open.
    let command = unsafe {
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, 1, wide(labels[0]).as_ptr());
        AppendMenuW(menu, MF_STRING | if paused { MF_CHECKED } else { 0 }, 2, wide(labels[1]).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, 3, wide(labels[2]).as_ptr());
        let mut point = POINT::default();
        GetCursorPos(&mut point);
        SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, point.x, point.y, 0, hwnd, std::ptr::null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        command
    };
    match command {
        1 => open_settings(),
        2 => {
            with_app(|app| app.paused = !app.paused);
            sync_hook();
            tray_update(NIM_MODIFY);
        }
        // SAFETY: our own window; WM_DESTROY does the cleanup.
        3 => unsafe {
            DestroyWindow(hwnd);
        },
        _ => {}
    }
}

fn shutdown() {
    tray_remove();
    bar::hide();
    let app = APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut guard| guard.take()));
    if let Some(mut app) = app {
        // SAFETY: handles created by this process.
        unsafe {
            if app.hook != 0 {
                UnhookWindowsHookEx(app.hook);
            }
            if app.event_hook != 0 {
                UnhookWinEvent(app.event_hook);
            }
        }
        if let Some(writer) = app.usage_writer.take() {
            let _ = writer.join();
        }
        if std::mem::take(&mut app.usage_dirty) {
            let _ = app.usage.save(&app.dir);
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_TIMER if wparam == TIMER_ID => on_timer(),
        MSG_RELOAD => reload(),
        WM_TIMER if wparam == USAGE_TIMER_ID => save_usage(),
        WM_TIMER if wparam == WATCHDOG_TIMER_ID => sync_hook(),
        MSG_TRAY => match (lparam as u32) & 0xFFFF {
            WM_RBUTTONUP | WM_CONTEXTMENU => tray_menu(),
            WM_LBUTTONDBLCLK => open_settings(),
            _ => {}
        },
        // wparam 0 means the shutdown was cancelled: keep running.
        WM_ENDSESSION if wparam != 0 => shutdown(),
        WM_DESTROY => {
            shutdown();
            // SAFETY: ends this thread's message loop.
            unsafe { PostQuitMessage(0) };
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => tray_update(NIM_ADD),
        // SAFETY: default handling.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    0
}

/// Creates the windows and the state. `resident` adds the tray icon, the single-instance guard
/// and foreground tracking; without it the hook is always on (self-test).
pub fn init(resident: bool) -> Result<(), &'static str> {
    // SAFETY: standard window setup with NUL-terminated names; the mutex is held until exit.
    unsafe {
        if resident {
            CreateMutexW(std::ptr::null(), 0, wide("Local\\EnyeAgentInstance").as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return Err("already running");
            }
        }
        let instance = GetModuleHandleW(std::ptr::null());
        let class = wide(AGENT_WINDOW_CLASS);
        let info = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&info);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            wide("Enye agent").as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            0,
            0,
            instance,
            std::ptr::null(),
        );
        if hwnd == 0 || !bar::create() {
            return Err("could not create the windows");
        }
        MAIN_HWND.store(hwnd, Ordering::Relaxed);

        let dir = config::config_dir();
        let (cfg, _) = config::load(&dir);
        if !cfg.sort_by_usage {
            // Promised: with sorting by usage off nothing about the picks stays on disk, also when
            // it was turned off while Enye was not running.
            let _ = std::fs::remove_file(dir.join(USAGE_FILE));
        }
        let app = App {
            hook: 0,
            event_hook: 0,
            keys: tables::active_keys(&cfg),
            usage: Usage::load(&dir),
            usage_dirty: false,
            usage_writer: None,
            fullscreen: false,
            fullscreen_at: 0,
            machine: Machine::new(machine_settings(&cfg)),
            games: HashSet::new(),
            games_read_at: 0,
            verdict: Verdict::Allow,
            paused: false,
            forced: !resident,
            gesture_window: 0,
            dir,
            cfg,
        };
        APP.with(|cell| *cell.borrow_mut() = Some(app));

        if resident {
            let small = GetSystemMetrics(SM_CXSMICON);
            TRAY_ICON.store(
                LoadImageW(instance, std::ptr::without_provenance(1), IMAGE_ICON, small, small, 0),
                Ordering::Relaxed,
            );
            TASKBAR_CREATED.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), Ordering::Relaxed);
            tray_update(NIM_ADD);
            let event_hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                0,
                foreground_proc,
                0,
                0,
                WINEVENT_SKIPOWNPROCESS,
            );
            with_app(|app| app.event_hook = event_hook);
            SetTimer(hwnd, WATCHDOG_TIMER_ID, WATCHDOG_MS, 0);
            on_foreground(GetForegroundWindow());
        }
    }
    sync_hook();
    Ok(())
}

pub fn hook_installed() -> bool {
    with_app(|app| app.hook != 0).unwrap_or(false)
}

pub fn quit() {
    // SAFETY: our own window.
    unsafe { DestroyWindow(MAIN_HWND.load(Ordering::Relaxed)) };
}

pub fn run() -> i32 {
    if init(true).is_err() {
        return 0;
    }
    // SAFETY: the classic message loop; `message` is written by GetMessageW before use.
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, 0, 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    0
}

/// Prints how the given executable path would be treated with the current configuration.
pub fn check_game(path: &str) -> i32 {
    let (cfg, _) = config::load(&config::config_dir());
    let games = sys::known_games();
    println!(
        "{}\t{}\t({} games known to Windows)",
        game::classify(&cfg, &games, path).code(),
        path,
        games.len()
    );
    0
}
