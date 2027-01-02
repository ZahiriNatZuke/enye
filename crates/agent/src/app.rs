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
use enye_core::status::{Counts, Held, Status};
use enye_core::sys::{self, wide};
use enye_core::usage::{Usage, USAGE_FILE};
use enye_core::{tables, AGENT_WINDOW_CLASS, CMD_OPEN_SETTINGS, CMD_PAUSE, CMD_PUBLISH, CMD_RESUME, MSG_COMMAND, MSG_RELOAD};

use crate::bar;
use crate::caret;
use crate::win::*;

/// Marks the keys Enye sends, so its own hook ignores them.
pub const TAG: usize = 0x454E_5945;
const TIMER_ID: usize = 1;
const MSG_TRAY: u32 = WM_APP + 2;
/// Posted by this process to itself, to do outside the keyboard hook what must not run inside it.
const MSG_PUBLISH: u32 = WM_APP + 3;
const MSG_REHOOK: u32 = WM_APP + 4;
/// A configuration read on another thread is ready, in `RELOADED`.
const MSG_RELOADED: u32 = WM_APP + 5;
/// The caret of a gesture was found by the second thread; `wparam` is the number of the gesture.
const MSG_CARET: u32 = WM_APP + 6;
/// The usage counters are written this long after the last pick, once the typing has paused.
const USAGE_TIMER_ID: usize = 2;
const USAGE_SAVE_DELAY_MS: u32 = 3000;
/// Windows can remove a low-level hook without telling its owner, and a change of window can go
/// unannounced. At this pace, and only if the user did something since the last look, the program
/// in front is looked at again and the hook is put back.
const WATCHDOG_TIMER_ID: usize = 3;
const WATCHDOG_MS: u32 = 5_000;
/// A foreground notice that arrived before Windows finished the change is asked again this much later.
const FOREGROUND_RETRY_TIMER_ID: usize = 4;
const FOREGROUND_RETRY_MS: u32 = 200;
/// A key that took this long to go through every keyboard listener may have cost Enye its hook.
const SLOW_HOOK_MICROS: u64 = 200_000;
/// In "just hold the letter" every press of a letter would ask about full screen; one answer serves this long.
const FULLSCREEN_CACHE_MS: u64 = 1000;
const GAMES_REFRESH_MS: u64 = 60_000;
const SETTINGS_EXE: &str = "enye-settings.exe";

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_ICON: AtomicIsize = AtomicIsize::new(0);
/// The icon is in the notification area right now.
static TRAY_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A configuration read on another thread, waiting for the window procedure to take it. The
/// message that announces it carries nothing: a pointer in a message could be forged by any
/// program of the same user.
static RELOADED: std::sync::Mutex<Option<(Config, config::LoadStatus)>> = std::sync::Mutex::new(None);
/// A read is on its way; a request that arrives meanwhile is done once, after it.
static RELOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RELOAD_AGAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How many times the watchdog ran.
static WATCH_TICKS: AtomicU32 = AtomicU32::new(0);
/// Skips the system caret, so the self-test can exercise the accessibility path on a plain text box.
static ACCESSIBLE_CARET_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn accessible_caret_only(on: bool) {
    ACCESSIBLE_CARET_ONLY.store(on, Ordering::Relaxed);
}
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
    /// The counters are on disk but could not be read: nothing is written over them until they are.
    usage_unread: bool,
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
    /// Window in front when the letter that may own a gesture was typed.
    armed_window: HWND,
    /// The last program in which Enye did not listen, and why: what the settings window shows.
    last_held: Option<(Held, String)>,
    /// A refusal by exclusive full screen seen inside the hook; its program is named later.
    refused_window: HWND,
    /// The key whose hold was refused in full screen, until it is released: its repeats are the
    /// same refusal, not new ones.
    refused_key: Option<Key>,
    /// Full path of the program in `last_held`, to ask again when the settings change.
    last_held_path: String,
    counts: Counts,
    /// What was last published, so the window title is only written when it changes.
    published: String,
    /// The configuration could not be read (another program held the file): try again soon.
    config_unread: bool,
    /// Tick of the last input the watchdog knew about.
    input_seen: u32,
    /// Number of the bar on screen: a caret found for an earlier one is ignored.
    gesture_id: u32,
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
                    app.gesture_id = app.gesture_id.wrapping_add(1);
                    app.counts.bars = app.counts.bars.saturating_add(1);
                    let look = bar::Look {
                        position: app.cfg.position,
                        describe: app.cfg.show_description,
                        theme: app.cfg.theme,
                    };
                    (look, app.cfg.at_caret.then_some((app.gesture_window, app.gesture_id)))
                });
                if let Some((look, follow)) = look {
                    // The system caret is known at once. Where there is none, the bar opens at its
                    // fixed place and the second thread is asked: the gesture never waits for it.
                    // A system caret that cannot be believed (no height, off the screen) is as good
                    // as none: the program may draw its own, and accessibility is asked.
                    let caret = follow
                        .filter(|_| !ACCESSIBLE_CARET_ONLY.load(Ordering::Relaxed))
                        .and_then(|(front, _)| caret::system(front))
                        .filter(|caret| bar::believable(*caret));
                    let found = caret.is_some();
                    // Naming the program in front opens its process: fine here, this is not the hook.
                    let front = with_app(|app| app.gesture_window).unwrap_or(0);
                    let avoid = Some(front)
                        .filter(|front| *front != 0 && start_surface(&sys::window_exe_path(*front)))
                        .and_then(bar::window_rect);
                    bar::show(chars, selected, look, caret, avoid);
                    if let Some((front, gesture)) = follow.filter(|_| !found) {
                        caret::ask(gesture, front, hwnd, MSG_CARET);
                    }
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
                    app.counts.picks = app.counts.picks.saturating_add(1);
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
    // Text sent by another program (dictation, the emoji panel, a remote control) is not a key of
    // the keyboard: it passes untouched. Swallowing it and sending it again would lose its text.
    if info.vkCode == VK_PACKET {
        return false;
    }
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
        if !event.down && app.refused_key == Some(event.key) {
            app.refused_key = None;
        }
        // SAFETY: plain query.
        let front = unsafe { GetForegroundWindow() };
        if app.machine.would_trigger(&event) {
            if !app.forced && front != app.armed_window {
                // The letter was typed in another window: what is held now is not a gesture here.
                app.machine.reset();
                return None;
            }
            app.counts.triggers = app.counts.triggers.saturating_add(1);
            if watch_fullscreen && exclusive_fullscreen() {
                app.machine.reset();
                app.counts.fullscreen = app.counts.fullscreen.saturating_add(1);
                app.refused_window = front;
                return None;
            }
            app.gesture_window = front;
        } else if watch_fullscreen && app.machine.would_arm_hold(&event, &source) {
            // "Just hold the letter" has no trigger key to ask at, and holding a letter is how games
            // move: ask before the first repeat is swallowed.
            if app.fullscreen_at == 0 || event.time.saturating_sub(app.fullscreen_at) > FULLSCREEN_CACHE_MS {
                app.fullscreen = exclusive_fullscreen();
                app.fullscreen_at = event.time;
            }
            if app.fullscreen {
                app.machine.reset();
                if app.refused_key != Some(event.key) {
                    app.refused_key = Some(event.key);
                    app.counts.fullscreen = app.counts.fullscreen.saturating_add(1);
                    app.refused_window = front;
                }
                return None;
            }
        }
        let held = app.machine.held_letter();
        let step = app.machine.on_key(event, &source);
        if app.machine.held_letter().is_some_and(|letter| Some(letter) != held) {
            app.armed_window = front;
        }
        Some(step)
    });
    match step.flatten() {
        Some(step) => {
            run_actions(step.actions);
            step.swallow
        }
        None => {
            if with_app(|app| app.refused_window != 0) == Some(true) {
                // Naming the program means opening its process: after the hook returns.
                // SAFETY: a message to our own window.
                unsafe { PostMessageW(MAIN_HWND.load(Ordering::Relaxed), MSG_PUBLISH, 0, 0) };
            }
            false
        }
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
            let chain = started.elapsed().as_micros() as u64;
            SLOWEST_CHAIN.fetch_max(chain, Ordering::Relaxed);
            if chain > SLOW_HOOK_MICROS {
                // Windows drops, without a word, a hook whose call takes too long, and the time of
                // the listeners after Enye counts against Enye. Put the hook back right away.
                // SAFETY: a message to our own window.
                unsafe { PostMessageW(MAIN_HWND.load(Ordering::Relaxed), MSG_REHOOK, 0, 0) };
            }
            return result;
        }
    }
    // SAFETY: forwarding the unchanged arguments.
    unsafe { CallNextHookEx(0, code, wparam, lparam) }
}

fn on_timer() {
    let actions = with_app(|app| {
        // SAFETY: plain query.
        let front = unsafe { GetForegroundWindow() };
        if !app.forced && !app.machine.active() && app.machine.held_letter().is_some() && front != app.armed_window {
            // "Just hold the letter": the window changed while the key was held.
            return app.machine.cancel(now());
        }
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
    publish();
}

/// Writes the state where other programs can read it: the title of the agent's window.
fn publish() {
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    let refused = with_app(|app| std::mem::take(&mut app.refused_window)).unwrap_or(0);
    // Opening the process of that window is done here, never inside the hook.
    let refused_program = (refused != 0).then(|| file_name(&sys::window_exe_path(refused)));
    let title = with_app(|app| {
        if let Some(program) = refused_program {
            app.last_held = Some((Held::Fullscreen, program));
        }
        let status = Status {
            paused: app.paused,
            enabled: app.cfg.enabled,
            tray_icon: TRAY_SHOWN.load(Ordering::Relaxed),
            listening: app.hook != 0,
            held: app.last_held.clone(),
            counts: app.counts,
        };
        let title = status.to_title();
        (title != app.published).then(|| {
            app.published.clone_from(&title);
            title
        })
    });
    if let Some(Some(title)) = title {
        // SAFETY: our own window and a NUL-terminated string; the state is not borrowed here.
        unsafe { SetWindowTextW(hwnd, wide(&title).as_ptr()) };
    }
}

fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// The Start menu and the search panel are two programs that hand the keyboard to each other
/// while the user types: for a gesture they are one place.
fn start_surface(path: &str) -> bool {
    matches!(
        file_name(path).to_lowercase().as_str(),
        "searchhost.exe" | "startmenuexperiencehost.exe" | "searchapp.exe" | "shellexperiencehost.exe"
    )
}

fn on_foreground(window: HWND) {
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    // SAFETY: plain query and timers on our own window.
    unsafe {
        if window == 0 || window != GetForegroundWindow() {
            // The notice came before Windows finished the change, or for a window that is no longer
            // in front. Nothing may follow it, so ask again shortly instead of keeping the old verdict.
            SetTimer(hwnd, FOREGROUND_RETRY_TIMER_ID, FOREGROUND_RETRY_MS, 0);
            return;
        }
        KillTimer(hwnd, FOREGROUND_RETRY_TIMER_ID);
    }
    let path = sys::window_exe_path(window);
    let gesture_path = with_app(|app| (app.machine.active() && window != app.gesture_window).then_some(app.gesture_window))
        .flatten()
        .map(sys::window_exe_path);
    let actions = with_app(|app| {
        let time = now();
        if app.games_read_at == 0 || time - app.games_read_at > GAMES_REFRESH_MS {
            app.games = sys::known_games();
            app.games_read_at = time;
        }
        app.verdict = game::classify(&app.cfg, &app.games, &path);
        if let Some(held) = held_for(app.verdict) {
            app.last_held = Some((held, file_name(&path)));
            app.last_held_path.clone_from(&path);
        }
        match &gesture_path {
            Some(from) if start_surface(from) && start_surface(&path) => {
                app.gesture_window = window;
                app.armed_window = window;
                Vec::new()
            }
            Some(_) => {
                app.counts.focus_lost = app.counts.focus_lost.saturating_add(1);
                app.machine.cancel(time)
            }
            None => {
                if app.machine.held_letter().is_some() && start_surface(&path) {
                    // The letter was typed into Start, which is handing over to Search.
                    app.armed_window = window;
                }
                Vec::new()
            }
        }
    });
    run_actions(actions.unwrap_or_default());
    sync_hook();
}

/// Why a verdict keeps Enye from listening, as the settings window names it.
fn held_for(verdict: Verdict) -> Option<Held> {
    match verdict {
        Verdict::Allow => None,
        Verdict::Excluded => Some(Held::Excluded),
        Verdict::WindowsGame => Some(Held::WindowsGame),
        Verdict::GameFolder => Some(Held::GameFolder),
    }
}

/// Takes a configuration that was read on another thread, if one is waiting.
fn take_reloaded() {
    let loaded = RELOADED.lock().ok().and_then(|mut slot| slot.take());
    if let Some(loaded) = loaded {
        RELOADING.store(false, Ordering::Relaxed);
        reloaded(loaded);
        if RELOAD_AGAIN.swap(false, Ordering::Relaxed) {
            reload();
        }
    }
}

/// Every few seconds, and only if the user did something since the last time (a key, the mouse):
/// look again at the program in front, because a change of window can go unannounced, and put the
/// hook back, because Windows removes a hook without telling its owner. With nobody at the
/// computer it does nothing.
fn watchdog() {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: the struct carries its size.
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        info.dwTime = now() as u32;
    }
    let (active, unread) = with_app(|app| {
        let active = info.dwTime != app.input_seen;
        app.input_seen = info.dwTime;
        if app.usage_unread {
            // One quick look, only while the counters on disk are still to be read.
            if let Some(usage) = Usage::load_checked(&app.dir, false) {
                app.usage = usage;
                app.usage_unread = false;
                app.usage_dirty = false;
            }
        }
        (active, app.config_unread)
    })
    .unwrap_or((false, false));
    // A read whose announcement was lost (a full message queue) is taken here, so that reloading
    // never stays waiting for it.
    take_reloaded();
    if unread {
        reload();
    }
    // An icon that could not be added is tried again every time. One that is there is looked at
    // once a minute, and only with someone at the computer: Windows can drop it without a word,
    // and asking the notification area every few seconds is work for nothing.
    let icon_missing = tray_enabled() && with_app(|app| app.cfg.tray_icon) == Some(true) && !TRAY_SHOWN.load(Ordering::Relaxed);
    let tick = WATCH_TICKS.fetch_add(1, Ordering::Relaxed);
    if icon_missing || (active && tick.is_multiple_of(12)) {
        tray_sync();
    }
    if active {
        // SAFETY: plain query.
        on_foreground(unsafe { GetForegroundWindow() });
    }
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
        if cfg.at_caret {
            caret::start();
        }
        // What was said about the last program Enye held back in came from the old settings: it is
        // asked again with the new ones, and stays only if it is still true.
        self.last_held = match self.last_held.take() {
            Some((Held::Fullscreen, program)) => (cfg.game_mode && cfg.detect_fullscreen).then_some((Held::Fullscreen, program)),
            Some((_, program)) => held_for(game::classify(&cfg, &self.games, &self.last_held_path)).map(|held| (held, program)),
            None => None,
        };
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
        if !app.usage_dirty || app.usage_unread {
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

/// Reads the configuration on another thread (a slow disk or an antivirus must not hold the thread
/// every key goes through) and hands it over with a message.
fn reload() {
    let Some(dir) = with_app(|app| app.dir.clone()) else {
        return;
    };
    if RELOADING.swap(true, Ordering::Relaxed) {
        // One read at a time, however many requests arrive: the newest state is read once more after it.
        RELOAD_AGAIN.store(true, Ordering::Relaxed);
        return;
    }
    let hwnd = MAIN_HWND.load(Ordering::Relaxed);
    let spawned = std::thread::Builder::new().spawn(move || {
        let loaded = config::load(&dir);
        if let Ok(mut slot) = RELOADED.lock() {
            *slot = Some(loaded);
        }
        // SAFETY: a message to the agent's own window.
        unsafe { PostMessageW(hwnd, MSG_RELOADED, 0, 0) };
    });
    if spawned.is_err() {
        RELOADING.store(false, Ordering::Relaxed);
    }
}

fn reloaded(loaded: (Config, config::LoadStatus)) {
    let (cfg, status) = loaded;
    let actions = with_app(|app| {
        app.config_unread = status == config::LoadStatus::Unreadable;
        if app.config_unread {
            // Another program holds the file. What is in memory stays; the watchdog tries again.
            return Vec::new();
        }
        let actions = app.machine.cancel(now());
        app.apply_config(cfg);
        actions
    });
    run_actions(actions.unwrap_or_default());
    save_usage();
    tray_sync();
    // SAFETY: plain query.
    on_foreground(unsafe { GetForegroundWindow() });
    sync_hook();
}

/// Adds, updates or removes the icon so that it matches the setting. A failed attempt (the
/// notification area is not there yet) is tried again by the watchdog.
fn tray_sync() {
    if !tray_enabled() {
        return;
    }
    let wanted = with_app(|app| app.cfg.tray_icon).unwrap_or(true);
    let shown = TRAY_SHOWN.load(Ordering::Relaxed);
    match (wanted, shown) {
        (true, false) => tray_update(NIM_ADD),
        (true, true) => tray_update(NIM_MODIFY),
        (false, true) => tray_remove(),
        (false, false) => {}
    }
    publish();
}

/// What the pause entry of the menu reads: the action while Enye works, the state while paused.
fn pause_label(paused: bool, es: bool) -> &'static str {
    match (paused, es) {
        (false, true) => "Pausar",
        (true, true) => "Pausado",
        (false, false) => "Pause",
        (true, false) => "Paused",
    }
}

fn set_paused(paused: bool) {
    with_app(|app| app.paused = paused);
    sync_hook();
    tray_sync();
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
        let done = Shell_NotifyIconW(message, &data) != 0;
        if message == NIM_ADD {
            TRAY_SHOWN.store(done, Ordering::Relaxed);
        } else if !done {
            // The icon is gone (the Explorer restarted without saying): add it again next time.
            TRAY_SHOWN.store(false, Ordering::Relaxed);
        }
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
    TRAY_SHOWN.store(false, Ordering::Relaxed);
}

fn open_settings() {
    let es = with_app(|app| spanish(&app.cfg)).unwrap_or(false);
    let tag = with_app(|app| sys::settings_tag(&app.dir)).unwrap_or(0);
    if sys::show_settings_window(tag) {
        return;
    }
    let exe = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join(SETTINGS_EXE)));
    // Starting a program can take a while (an antivirus reading a new file): not on the keyboard thread.
    std::thread::spawn(move || {
        let child = exe.and_then(|path| std::process::Command::new(path).spawn().ok());
        let started = child.is_some();
        if let Some(child) = child {
            // SAFETY: plain call. Passes on the right to come to the front, when this copy has it.
            unsafe { AllowSetForegroundWindow(child.id()) };
        }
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
        ["Configuración…", pause_label(paused, true), "Salir"]
    } else {
        ["Settings…", pause_label(paused, false), "Exit"]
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
        2 => set_paused(!paused),
        // SAFETY: our own window; WM_DESTROY does the cleanup.
        3 => unsafe {
            DestroyWindow(hwnd);
        },
        _ => {}
    }
}

fn shutdown() {
    let app = APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut guard| guard.take()));
    // The keyboard is let go of before anything that can take time (the notification area is
    // another program): a key pressed while Enye closes must not wait for it.
    if let Some(app) = &app {
        // SAFETY: handles created by this process.
        unsafe {
            if app.hook != 0 {
                UnhookWindowsHookEx(app.hook);
            }
            if app.event_hook != 0 {
                UnhookWinEvent(app.event_hook);
            }
        }
    }
    tray_remove();
    bar::hide();
    if let Some(mut app) = app {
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
        // Anybody can post this number; it only means "look in the slot", which is empty unless
        // this process filled it.
        MSG_RELOADED => take_reloaded(),
        MSG_COMMAND => match wparam {
            CMD_PAUSE => set_paused(true),
            CMD_RESUME => set_paused(false),
            CMD_OPEN_SETTINGS => open_settings(),
            CMD_PUBLISH => publish(),
            _ => {}
        },
        MSG_PUBLISH => publish(),
        MSG_REHOOK => sync_hook(),
        MSG_CARET => {
            let current = with_app(|app| app.machine.active() && app.cfg.at_caret && app.gesture_id == wparam as u32);
            if current == Some(true) {
                if let Some(caret) = caret::take_answer(wparam as u32) {
                    bar::move_to_caret(caret);
                }
            }
        }
        WM_TIMER if wparam == USAGE_TIMER_ID => save_usage(),
        WM_TIMER if wparam == WATCHDOG_TIMER_ID => watchdog(),
        WM_TIMER if wparam == FOREGROUND_RETRY_TIMER_ID => {
            // SAFETY: timer on our own window; plain query.
            unsafe {
                KillTimer(hwnd, FOREGROUND_RETRY_TIMER_ID);
                let front = GetForegroundWindow();
                if front != 0 {
                    on_foreground(front);
                }
            }
        }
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
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            // The Explorer started again: whatever icon there was is gone.
            TRAY_SHOWN.store(false, Ordering::Relaxed);
            tray_sync();
        }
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
            let mutex = CreateMutexW(std::ptr::null(), 0, wide("Local\\EnyeAgentInstance").as_ptr());
            let error = GetLastError();
            // No handle at all, or "access denied", is what a copy running as administrator gives to
            // one that is not: also "already running".
            if mutex == 0 || error == ERROR_ALREADY_EXISTS || error == ERROR_ACCESS_DENIED || sys::agent_running() {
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
        let (cfg, status) = config::load(&dir);
        if !cfg.sort_by_usage && status != config::LoadStatus::Unreadable {
            // Promised: with sorting by usage off nothing about the picks stays on disk, also when
            // it was turned off while Enye was not running.
            let _ = std::fs::remove_file(dir.join(USAGE_FILE));
        }
        if cfg.at_caret {
            caret::start();
        }
        let usage = Usage::load_checked(&dir, true);
        let app = App {
            hook: 0,
            event_hook: 0,
            keys: tables::active_keys(&cfg),
            usage_unread: usage.is_none(),
            usage: usage.unwrap_or_default(),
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
            armed_window: 0,
            last_held: None,
            refused_window: 0,
            refused_key: None,
            last_held_path: String::new(),
            counts: Counts::default(),
            published: String::new(),
            config_unread: status == config::LoadStatus::Unreadable,
            input_seen: 0,
            gesture_id: 0,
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
            ChangeWindowMessageFilterEx(hwnd, TASKBAR_CREATED.load(Ordering::Relaxed), MSGFLT_ALLOW, std::ptr::null_mut());
            tray_sync();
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

/// Runs the resident copy. `open` also shows the settings window: it is how the shortcut in the
/// Start menu starts Enye, so that the user sees something happen.
pub fn run(open: bool) -> i32 {
    if sys::elevated_by_prompt() {
        // Enye is never run as administrator: see `sys::elevated_by_prompt`. The rights are looked
        // at before anything else, so that a copy started so never becomes the resident one. With
        // an Enye already running it does what a second start always does, and ends.
        if sys::agent_running() {
            // SAFETY: plain call; it lets the running copy bring its window to the front.
            unsafe { AllowSetForegroundWindow(sys::agent_pid()) };
            sys::agent_command(CMD_OPEN_SETTINGS);
            return 0;
        }
        sys::say_not_as_administrator();
        return 1;
    }
    if init(true).is_err() {
        // Enye is already running: starting it again is how the settings are opened, above all
        // when the icon is hidden. The copy that runs opens them, so a second copy from another
        // folder never edits a configuration that is not the one in use.
        // SAFETY: plain call; it lets the running copy bring its window to the front.
        unsafe { AllowSetForegroundWindow(sys::agent_pid()) };
        sys::agent_command(CMD_OPEN_SETTINGS);
        return 0;
    }
    if open {
        open_settings();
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

/// `enye --state`: what the running copy says about itself, one fact per line. Exit code 0 if a
/// copy is running, 1 if none is.
pub fn print_state() -> i32 {
    use enye_core::status::Agent;
    // The counts are published when something changes; ask for them as they are now.
    if sys::agent_command(CMD_PUBLISH) {
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    match sys::agent_status() {
        Agent::Stopped => {
            println!("stopped");
            1
        }
        Agent::Older => {
            println!("running\nversion\tolder than 0.2.0: it does not say more");
            0
        }
        Agent::Running(status) => {
            let state = match (status.enabled, status.paused) {
                (false, _) => "off",
                (true, true) => "paused",
                (true, false) => "running",
            };
            let yes = |on: bool| if on { "yes" } else { "no" };
            println!("{state}");
            let program = sys::agent_exe_path();
            // The folder the running copy reads, which is not this one's when they are two copies.
            let settings = config::resolve_config_dir(
                std::env::var_os("ENYE_CONFIG_DIR").map(PathBuf::from),
                std::path::Path::new(&program).parent(),
                std::env::var_os("APPDATA").map(PathBuf::from),
            );
            println!("program\t{program}");
            println!("settings\t{}", settings.display());
            println!("listening\t{}", yes(status.listening));
            println!("tray icon\t{}", yes(status.tray_icon));
            match status.held {
                Some((why, program)) => println!("last not listening in\t{program}\t{}", why.code()),
                None => println!("last not listening in\t-"),
            }
            let c = status.counts;
            println!(
                "since it started\ttriggers {}\tbars {}\tinserted {}\tdropped by a window change {}\trefused in full screen {}",
                c.triggers, c.bars, c.picks, c.focus_lost, c.fullscreen
            );
            0
        }
    }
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

#[cfg(test)]
mod tests {
    use super::{pause_label, start_surface};

    #[test]
    fn the_pause_entry_names_the_action_while_working_and_the_state_while_paused() {
        assert_eq!(pause_label(false, true), "Pausar");
        assert_eq!(pause_label(true, true), "Pausado");
        assert_eq!(pause_label(false, false), "Pause");
        assert_eq!(pause_label(true, false), "Paused");
    }

    #[test]
    fn start_and_search_are_one_place_for_a_gesture() {
        assert!(start_surface(
            r"C:\Windows\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe"
        ));
        assert!(start_surface(
            r"C:\Windows\SystemApps\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\StartMenuExperienceHost.exe"
        ));
        assert!(!start_surface(r"C:\Windows\explorer.exe"));
        assert!(!start_surface(""));
    }
}
