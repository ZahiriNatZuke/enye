//! `enye --selftest [space|arrows]`: types into a small window of its own through the real hook
//! and checks what arrives. It only runs if that window gets the keyboard focus.

use enye_core::keys::{VK_ESCAPE, VK_LEFT, VK_LSHIFT, VK_RIGHT, VK_SPACE};
use enye_core::sys::wide;

use crate::app::{self, TAG};
use crate::bar;
use crate::caret;
use crate::win::*;
use enye_core::place::Rect;

const N: u32 = 0x4E;
const E: u32 = 0x45;
const X: u32 = 0x58;
const U: u32 = 0x55;
const UNASSIGNED_KEY: u32 = 0xE8;
const WATCHDOG_SECS: u64 = 60;

struct Test {
    /// Keys are handed to Enye as the keyboard would deliver them, instead of being sent through
    /// Windows: the only way to drive an Enye that ignores keys sent by programs.
    fed: bool,
    edit: HWND,
    focus_lost: bool,
    slowest_send_ms: u64,
    failures: u32,
}

fn pump(ms: u64) {
    let end = now() + ms;
    // SAFETY: standard message pump on this thread.
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        loop {
            while PeekMessageW(&mut message, 0, 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            if now() >= end {
                break;
            }
            Sleep(5);
        }
    }
}

fn raw_key(vk: u32, down: bool, tag: usize) -> u32 {
    let extended = if vk == VK_RIGHT || vk == VK_LEFT {
        KEYEVENTF_EXTENDEDKEY
    } else {
        0
    };
    let flags = extended | if down { 0 } else { KEYEVENTF_KEYUP };
    let input = INPUT {
        kind: INPUT_KEYBOARD,
        data: INPUT_DATA {
            ki: KEYBDINPUT {
                wVk: vk as u16,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: tag,
            },
        },
    };
    // SAFETY: one valid INPUT with its size.
    unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) }
}

impl Test {
    /// Sends a key as if it came from the keyboard (without Enye's tag).
    fn key(&mut self, vk: u32, down: bool) {
        // SAFETY: plain query.
        if self.focus_lost || unsafe { GetForegroundWindow() } != self.edit {
            self.focus_lost = true;
            return;
        }
        let start = now();
        if self.fed {
            // What Enye lets through is typed with Enye's own mark, as the keyboard would have typed it.
            if !app::feed_key(vk, down) {
                raw_key(vk, down, TAG);
            }
        } else if raw_key(vk, down, 0) != 1 {
            self.failures += 1;
            println!("FAIL  SendInput rejected a key");
        }
        let took = now() - start;
        if took > 15 {
            println!("NOTE  key {vk:#04x} {} took {took} ms", if down { "down" } else { "up" });
        }
        self.slowest_send_ms = self.slowest_send_ms.max(took);
    }

    /// A key-up delivered whatever window is in front. Only for key-ups: they type nothing.
    fn release_anywhere(&mut self, vk: u32) {
        if !self.fed {
            raw_key(vk, false, 0);
        } else if !app::feed_key(vk, false) {
            raw_key(vk, false, TAG);
        }
    }

    fn text(&self) -> String {
        let mut buffer = [0u16; 64];
        // SAFETY: buffer and length go together.
        let len = unsafe { GetWindowTextW(self.edit, buffer.as_mut_ptr(), buffer.len() as i32) };
        String::from_utf16_lossy(&buffer[..len.max(0) as usize])
    }

    fn clear(&mut self) {
        pump(80);
        // SAFETY: our own window.
        unsafe { SetWindowTextW(self.edit, wide("").as_ptr()) };
        pump(20);
    }

    fn check(&mut self, name: &str, ok: bool, detail: String) {
        if !ok {
            self.failures += 1;
        }
        println!("{}  {name}: {detail}", if ok { "PASS" } else { "FAIL" });
    }

    fn expect_text(&mut self, name: &str, wanted: &str) {
        pump(150);
        let got = self.text();
        self.check(name, got == wanted, format!("text {got:?}, expected {wanted:?}"));
        self.clear();
    }
}

/// Makes the test box complete file system paths the way the Run box and the address bar of the
/// Explorer do: the rest of the name appears selected after what was typed. Returns false where
/// Windows cannot do it. The libraries are loaded here, from System32, so the resident agent never
/// carries them.
fn complete_paths(edit: HWND) -> bool {
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const SHACF_FILESYSTEM: u32 = 0x1;
    const SHACF_AUTOSUGGEST_FORCE_OFF: u32 = 0x2000_0000;
    const SHACF_AUTOAPPEND_FORCE_ON: u32 = 0x4000_0000;
    type CoInitializeEx = unsafe extern "system" fn(*const std::ffi::c_void, u32) -> i32;
    type ShAutoComplete = unsafe extern "system" fn(HWND, u32) -> i32;
    // SAFETY: both functions are looked up by their documented names in system libraries and called
    // with their documented signatures; a missing one ends the attempt.
    unsafe {
        let ole = LoadLibraryExW(wide("ole32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        let shell = LoadLibraryExW(wide("shlwapi.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        if ole == 0 || shell == 0 {
            return false;
        }
        let init = GetProcAddress(ole, c"CoInitializeEx".as_ptr().cast());
        let complete = GetProcAddress(shell, c"SHAutoComplete".as_ptr().cast());
        if init.is_null() || complete.is_null() {
            return false;
        }
        let init: CoInitializeEx = std::mem::transmute(init);
        let complete: ShAutoComplete = std::mem::transmute(complete);
        init(std::ptr::null(), COINIT_APARTMENTTHREADED) >= 0
            && complete(edit, SHACF_FILESYSTEM | SHACF_AUTOAPPEND_FORCE_ON | SHACF_AUTOSUGGEST_FORCE_OFF) >= 0
    }
}

/// The bar is right above or right below the caret's line and over it horizontally.
fn next_to(bar: Rect, caret: Rect) -> bool {
    let over = bar.left <= caret.left && caret.left < bar.right;
    let above = bar.bottom <= caret.top && caret.top - bar.bottom <= 40;
    let below = bar.top >= caret.bottom && bar.top - caret.bottom <= 40;
    over && (above || below)
}

/// One gesture with the bar left open long enough to be placed; returns where the bar was.
fn bar_place(t: &mut Test, trigger: u32) -> Option<Rect> {
    bar_place_when(t, trigger, 500, |_| false)
}

/// One gesture with the bar left open until it is where `there` says, or until `wait_ms` at most.
/// The answer of another program has no fixed time: the check waits for the bar to move, within a limit.
fn bar_place_when(t: &mut Test, trigger: u32, wait_ms: u64, there: impl Fn(Rect) -> bool) -> Option<Rect> {
    t.key(N, true);
    t.key(trigger, true);
    let end = now() + wait_ms;
    let mut place = None;
    while now() < end {
        pump(50);
        place = bar::rect().filter(|_| bar::visible());
        if place.is_some_and(&there) {
            break;
        }
    }
    t.key(trigger, false);
    t.key(N, false);
    pump(100);
    place
}

/// A window that takes the keyboard and then stops answering for a while, as a hung program does.
fn hung_window(silent_ms: u32) -> Option<(HWND, std::thread::JoinHandle<()>)> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || {
        // SAFETY: a window of this thread, created, pumped for a moment and destroyed here.
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST,
                wide("EDIT").as_ptr(),
                wide("").as_ptr(),
                WS_CAPTION | WS_VISIBLE,
                520,
                60,
                300,
                90,
                0,
                0,
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            );
            SetForegroundWindow(hwnd);
            let _ = sender.send(hwnd);
            pump(300);
            Sleep(silent_ms);
            DestroyWindow(hwnd);
        }
    });
    let hwnd = receiver
        .recv_timeout(std::time::Duration::from_secs(2))
        .ok()
        .filter(|hwnd| *hwnd != 0)?;
    Some((hwnd, thread))
}

/// The bar next to the text caret: by the system caret, by accessibility, and in front of a
/// program that does not answer.
fn caret_cases(t: &mut Test, dir: &std::path::Path, trigger: u32, space: bool) {
    let config = format!(
        r#"{{"trigger":"{}","inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false,"atCaret":true,"position":"bottom-right"}}"#,
        if space { "space" } else { "arrows" }
    );
    if std::fs::write(dir.join("config.json"), config).is_err() || !enye_core::sys::notify_agent() {
        t.check(
            "the bar can be asked to follow the caret",
            false,
            "could not apply the setting".to_string(),
        );
        return;
    }
    pump(200);
    let edit = t.edit;

    let caret = caret::system(edit);
    let place = bar_place(t, trigger);
    let ok = matches!((place, caret), (Some(bar), Some(caret)) if next_to(bar, caret));
    t.check(
        "the bar opens next to the system caret",
        ok,
        format!("bar {place:?}, caret {caret:?}"),
    );
    t.clear();

    app::accessible_caret_only(true);
    let place = bar_place_when(t, trigger, 3000, |bar| caret.is_some_and(|caret| next_to(bar, caret)));
    let ok = matches!((place, caret), (Some(bar), Some(caret)) if next_to(bar, caret));
    t.check(
        "the bar moves next to a caret found by accessibility",
        ok,
        format!("bar {place:?}, caret {caret:?}"),
    );
    t.clear();

    caret::newer_only(true);
    let place = bar_place_when(t, trigger, 3000, |bar| caret.is_some_and(|caret| next_to(bar, caret)));
    let ok = matches!((place, caret), (Some(bar), Some(caret)) if next_to(bar, caret));
    t.check(
        "the bar moves next to a caret found by UI Automation",
        ok,
        format!("bar {place:?}, caret {caret:?}"),
    );
    caret::newer_only(false);
    t.clear();
    t.check(
        "the mouse over the bar is the normal arrow",
        bar::has_arrow(),
        "the bar window has another cursor or none".to_string(),
    );

    // A program that does not answer: the question waits on the second thread, the bar opens at
    // its fixed place and no key is held up.
    let fixed = match hung_window(1500) {
        Some((hung, thread)) => {
            pump(350);
            // SAFETY: plain query.
            let in_front = unsafe { GetForegroundWindow() } == hung;
            let slowest_before = t.slowest_send_ms;
            t.slowest_send_ms = 0;
            t.edit = hung;
            let place = bar_place(t, trigger);
            let slowest = t.slowest_send_ms;
            t.slowest_send_ms = slowest_before.max(slowest);
            t.edit = edit;
            t.focus_lost = false;
            while !thread.is_finished() {
                pump(50);
            }
            let _ = thread.join();
            // SAFETY: our own window.
            unsafe { SetForegroundWindow(edit) };
            pump(300);
            if in_front {
                t.check(
                    "in front of a program that does not answer the bar still opens and no key waits",
                    place.is_some() && slowest < 50,
                    format!("bar {place:?}, slowest key {slowest} ms"),
                );
            } else {
                println!("SKIP  the silent window could not take the keyboard");
            }
            place
        }
        None => {
            println!("SKIP  the silent window could not be created");
            None
        }
    };
    t.clear();

    // The second thread is free again once that program went away.
    let place = bar_place_when(t, trigger, 3000, |bar| caret.is_some_and(|caret| next_to(bar, caret)));
    let ok = matches!((place, caret), (Some(bar), Some(caret)) if next_to(bar, caret));
    t.check(
        "after that the caret is found again",
        ok,
        format!("bar {place:?}, fixed place was {fixed:?}"),
    );
    app::accessible_caret_only(false);
    t.clear();
}

/// Opens the test text box and takes the keyboard focus. Returns the box and the window that had it.
fn open_text_box() -> (HWND, HWND) {
    // SAFETY: a top-level EDIT control of our own, and focus calls on it.
    unsafe {
        let previous = GetForegroundWindow();
        let edit = CreateWindowExW(
            WS_EX_TOPMOST,
            wide("EDIT").as_ptr(),
            wide("").as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            60,
            60,
            420,
            90,
            0,
            0,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        if GetForegroundWindow() != edit {
            // Input from this process lets Windows accept the focus change. The key-up of an
            // unassigned key does nothing anywhere (Alt would open a menu).
            raw_key(UNASSIGNED_KEY, false, TAG);
            SetForegroundWindow(edit);
        }
        (edit, previous)
    }
}

/// Saves new settings the way the settings window does and waits for Enye to take them. A
/// restricted Enye reads them on another thread, with the rights of the desktop.
fn reconfigure(t: &mut Test, dir: &std::path::Path, settings: &str) {
    let saved = std::fs::write(dir.join("config.json"), settings).is_ok() && enye_core::sys::notify_agent();
    if !saved {
        t.failures += 1;
        println!("FAIL  the test settings could not be saved");
    }
    pump(if t.fed { 2600 } else { 200 });
    t.clear();
}

/// Every gesture with one activation key (`trigger`): what the person types and what must arrive.
fn battery(t: &mut Test, dir: &std::path::Path, trigger: u32, space: bool) {
    t.key(N, true);
    t.key(trigger, true);
    pump(400);
    let shown = bar::visible();
    t.check("bar appears after the delay", shown, format!("visible {shown}"));
    t.key(trigger, false);
    t.key(N, false);
    let hidden = !bar::visible();
    t.check("bar closes on release", hidden, format!("hidden {hidden}"));
    t.expect_text("letter + trigger inserts the accent", "ñ");

    t.key(N, true);
    t.key(trigger, true);
    t.key(N, false);
    t.key(trigger, false);
    t.expect_text("false start keeps what was typed", if space { "n " } else { "n" });

    t.key(N, true);
    t.key(trigger, true);
    t.key(E, true);
    t.key(N, false);
    t.key(trigger, false);
    t.key(E, false);
    t.expect_text("fast rollover keeps the order", if space { "n e" } else { "ne" });

    if !space {
        // The left arrow must land between the two letters: "n", caret left, "e" gives "en".
        t.key(N, true);
        t.key(VK_LEFT, true);
        t.key(E, true);
        t.key(N, false);
        t.key(VK_LEFT, false);
        t.key(E, false);
        t.expect_text("a swallowed key is sent again in its place", "en");
    }

    t.key(VK_LSHIFT, true);
    t.key(N, true);
    t.key(trigger, true);
    pump(400);
    t.key(trigger, false);
    t.key(N, false);
    t.key(VK_LSHIFT, false);
    t.expect_text("shift gives the uppercase accent", "Ñ");

    t.key(N, true);
    t.key(trigger, true);
    pump(400);
    t.key(VK_ESCAPE, true);
    t.key(VK_ESCAPE, false);
    t.key(trigger, false);
    t.key(N, false);
    t.expect_text("escape keeps the plain letter", "n");

    t.key(N, true);
    t.key(trigger, true);
    pump(400);
    t.key(X, true);
    t.key(X, false);
    t.key(trigger, false);
    t.key(N, false);
    t.expect_text("another key inserts the selection first", "ñx");

    // Holding the letter a little too long repeats it; all the copies are replaced.
    t.key(N, true);
    t.key(N, true);
    t.key(N, true);
    t.key(trigger, true);
    pump(400);
    t.key(trigger, false);
    t.key(N, false);
    t.expect_text("the repeats of a held letter are replaced too", "ñ");

    // A second tap before the bar is up is already a step through the choices, not typing.
    t.key(U, true);
    t.key(trigger, true);
    t.key(trigger, false);
    t.key(trigger, true);
    pump(400);
    t.key(trigger, false);
    t.key(U, false);
    // Both triggers start at the first choice ("start from the left" is on by default) and step to the second.
    t.expect_text("a second tap before the bar opens moves the selection", "ü");

    t.key(N, true);
    t.key(trigger, true);
    t.key(VK_ESCAPE, true);
    t.key(VK_ESCAPE, false);
    pump(400);
    let closed = !bar::visible();
    t.key(trigger, false);
    t.key(N, false);
    t.check("escape during the wait cancels", closed, format!("bar hidden {closed}"));
    t.expect_text("escape during the wait types nothing else", "n");

    window_change_cases(t, trigger);

    // Following the text cursor through accessibility is what a restricted Enye never does.
    if !t.fed {
        caret_cases(t, dir, trigger, space);
    }

    // A box that completes what is typed leaves its suggestion selected after the letter: here
    // `C:\u` becomes `C:\users` with `sers` selected. A lone backspace would only remove `sers`.
    if complete_paths(t.edit) {
        const EM_SETSEL: u32 = 0x00B1;
        // SAFETY: our own window.
        unsafe {
            SetWindowTextW(t.edit, wide("C:\\").as_ptr());
            PostMessageW(t.edit, EM_SETSEL, 3, 3);
        }
        pump(80);
        t.key(U, true);
        t.key(trigger, true);
        pump(700);
        let offered = t.text();
        t.key(trigger, false);
        t.key(U, false);
        if offered.chars().count() > 4 {
            t.expect_text("a box that completes what is typed gets one character", "C:\\ú");
        } else {
            println!("SKIP  the text box did not complete the path: it read {offered:?}");
            t.clear();
        }
    } else {
        println!("SKIP  this Windows could not make the text box complete paths");
    }
}

/// The other two ways to open the bar: "just hold the letter" and "Space or arrows".
fn other_trigger_cases(t: &mut Test, dir: &std::path::Path) {
    reconfigure(
        t,
        dir,
        r#"{"trigger":"hold","holdDelayMs":300,"inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false}"#,
    );
    t.key(N, true);
    // The keyboard repeats a key that is held.
    for _ in 0..6 {
        pump(40);
        t.key(N, true);
    }
    pump(350);
    let shown = bar::visible();
    t.check("just hold the letter: the bar opens by itself", shown, format!("visible {shown}"));
    t.key(VK_RIGHT, true);
    t.key(VK_RIGHT, false);
    t.key(N, false);
    t.expect_text("just hold the letter: the choice replaces the letter", "ñ");

    t.key(N, true);
    pump(30);
    t.key(N, false);
    pump(450);
    let quiet = !bar::visible();
    t.check("just hold the letter: a tap opens nothing", quiet, format!("bar hidden {quiet}"));
    t.expect_text("just hold the letter: a tap types the letter", "n");

    t.key(N, true);
    pump(500);
    t.key(N, false);
    t.expect_text("just hold the letter: released without moving, the first one is typed", "ñ");

    t.key(N, true);
    pump(500);
    t.key(VK_ESCAPE, true);
    t.key(VK_ESCAPE, false);
    t.key(N, false);
    t.expect_text("just hold the letter: Esc keeps the letter", "n");

    reconfigure(
        t,
        dir,
        r#"{"trigger":"both","inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false}"#,
    );
    for (name, key) in [("Space", VK_SPACE), ("an arrow", VK_RIGHT)] {
        t.key(N, true);
        t.key(key, true);
        pump(400);
        let shown = bar::visible();
        t.key(key, false);
        t.key(N, false);
        t.check(&format!("Space or arrows: {name} opens the bar"), shown, format!("visible {shown}"));
        t.expect_text(&format!("Space or arrows: {name} inserts the accent"), "ñ");
    }
}

/// The bar in its three sizes. The middle one is the size it always had.
fn size_cases(t: &mut Test, dir: &std::path::Path) {
    let mut sizes = Vec::new();
    for size in ["small", "medium", "large"] {
        reconfigure(
            t,
            dir,
            &format!(r#"{{"trigger":"space","barSize":"{size}","inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false}}"#),
        );
        sizes.push(bar_place(t, VK_SPACE).map(|bar| (bar.right - bar.left, bar.bottom - bar.top)));
        t.clear();
    }
    let grows = match sizes[..] {
        [Some(small), Some(medium), Some(large)] => small.0 < medium.0 && medium.0 < large.0 && small.1 < medium.1 && medium.1 < large.1,
        _ => false,
    };
    t.check(
        "the bar is drawn in three sizes: small, medium, large",
        grows,
        format!("width and height {sizes:?}"),
    );
}

/// A second window of this test, brought to the front: the "other program" of a change of window.
fn other_window() -> HWND {
    // SAFETY: a top-level EDIT control of our own, and a focus call on it.
    unsafe {
        let other = CreateWindowExW(
            WS_EX_TOPMOST,
            wide("EDIT").as_ptr(),
            wide("").as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            520,
            60,
            320,
            90,
            0,
            0,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        SetForegroundWindow(other);
        other
    }
}

fn window_text(window: HWND) -> String {
    let mut buffer = [0u16; 64];
    // SAFETY: buffer and length go together.
    let len = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}

/// Whatever Enye sends goes to the window of the gesture, or nowhere: another window is brought
/// to the front while a key waits to be sent again, and while the bar is open.
fn window_change_cases(t: &mut Test, trigger: u32) {
    for (name, wait_ms) in [("while a key waits to be sent again", 0u64), ("while the bar is open", 400)] {
        if t.focus_lost {
            return;
        }
        let before = app::held_back();
        t.key(N, true);
        t.key(trigger, true);
        pump(wait_ms);
        let other = other_window();
        // SAFETY: plain query.
        let in_front = unsafe { GetForegroundWindow() } == other;
        if in_front {
            // Typed only while a window of this test is in front. The hook answers inside these calls:
            // the foreground is the other window and no notice of the change has been handled yet.
            t.release_anywhere(N);
            t.release_anywhere(trigger);
        }
        pump(150);
        let (got_other, got_edit) = (window_text(other), t.text());
        // SAFETY: closing our own window and giving the focus back to the test box.
        unsafe {
            DestroyWindow(other);
            SetForegroundWindow(t.edit);
        }
        pump(150);
        if !in_front {
            println!("SKIP  another window comes to the front {name}: it did not take the focus");
        } else {
            let held_back = app::held_back() - before;
            t.check(
                &format!("another window comes to the front {name}: nothing is sent to it"),
                got_other.is_empty() && got_edit == "n" && held_back >= 1,
                format!("other window {got_other:?}, test box {got_edit:?}, groups held back {held_back}"),
            );
        }
        // SAFETY: plain query.
        if unsafe { GetForegroundWindow() } != t.edit {
            t.focus_lost = true;
        }
        t.clear();
    }
}

/// One line with what Windows says about the rights of this process: it tells, on any machine the
/// test runs on, why it was judged to have or not to have more rights than the desktop.
pub fn print_rights() {
    let facts = enye_core::token::facts();
    println!(
        "INFO  rights: boundary {}, elevated {:?}, split token {:?}, integrity {:x?}, UI access {:?}, session's account {:?}, User Account Control off {:?}, desktop program {:?}",
        enye_core::token::boundary(),
        facts.own.elevated,
        facts.own.full,
        facts.own.integrity,
        facts.own.ui_access,
        facts.own.session_account,
        facts.uac_off,
        facts.desktop
    );
}

/// The agent with every restriction on, as it runs with more rights than the desktop. Keys sent
/// through Windows are injected keys and must do nothing; the gesture itself is delivered inside
/// the process as keyboard keys.
fn run_restricted() -> i32 {
    print_rights();
    let dir = std::env::temp_dir().join(format!("enye-selftest-{}", std::process::id()));
    // A folder of its own, made before anything else: the one thing a restricted run writes, and
    // only here, where there is no boundary.
    let config = r#"{"trigger":"space","inputDelayMs":150,"sets":["es"],"sortByUsage":true,"gameMode":false,"atCaret":true,"custom":{"n":["C:\\x","ab","ṅ"]}}"#;
    if std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join("config.json"), config))
        .is_err()
    {
        println!("FAIL  could not write the test configuration");
        return 1;
    }
    std::env::set_var("ENYE_CONFIG_DIR", &dir);
    if let Err(error) = app::init(false) {
        println!("FAIL  init: {error}");
        return 1;
    }
    let (edit, previous) = open_text_box();
    pump(250);
    let mut t = Test {
        edit,
        fed: false,
        focus_lost: false,
        slowest_send_ms: 0,
        failures: 0,
    };
    // SAFETY: plain query.
    let focused = edit != 0 && unsafe { GetForegroundWindow() } == edit;
    if focused {
        let restricted = enye_core::config::restricted();
        t.check("the restrictions are on", restricted, format!("{restricted}"));
        println!("INFO  settings read while acting as a copy of this process's own token (there is no boundary here)");
        let own = app::chars_of(N);
        t.check(
            "the settings arrive through the restricted read, with only one-letter own characters",
            own.iter().any(|c| c == "ṅ") && own.iter().any(|c| c == "ñ") && !own.iter().any(|c| c.chars().count() > 1),
            format!("{own:?}"),
        );

        // Keys sent through Windows: a program's keys. They reach the box as typed and Enye stays out.
        t.key(N, true);
        t.key(VK_SPACE, true);
        pump(400);
        let shown = bar::visible();
        t.key(VK_SPACE, false);
        t.key(N, false);
        pump(150);
        let (typed, triggers) = (t.text(), app::counts().triggers);
        t.check(
            "a gesture injected by a program opens no bar and changes nothing",
            !shown && typed == "n " && triggers == 0,
            format!("bar {shown}, text {typed:?}, triggers {triggers}"),
        );
        t.clear();

        // The same gesture as keys of the keyboard. A key Enye lets through is typed into the box
        // with Enye's own mark, as the keyboard would have typed it.
        let keyboard = |t: &mut Test, vk: u32, down: bool| {
            if !app::feed_key(vk, down) && !t.focus_lost {
                raw_key(vk, down, TAG);
            }
        };
        keyboard(&mut t, N, true);
        keyboard(&mut t, VK_SPACE, true);
        pump(400);
        let shown = bar::visible();
        t.check(
            "the same gesture from the keyboard opens the bar",
            shown,
            format!("visible {shown}"),
        );
        // SAFETY: plain query by a NUL-terminated name.
        let accessibility = unsafe { GetModuleHandleW(wide("oleacc.dll").as_ptr()) } != 0;
        t.check(
            "with the bar at the text cursor on, no other program is asked through accessibility",
            !caret::started() && !accessibility,
            format!("caret thread {}, accessibility library loaded {accessibility}", caret::started()),
        );
        keyboard(&mut t, VK_SPACE, false);
        keyboard(&mut t, N, false);
        // The person's own character comes first in the bar.
        t.expect_text("and the pick is typed", "ṅ");

        // An injected release of the letter the person holds must not end the gesture.
        keyboard(&mut t, N, true);
        keyboard(&mut t, VK_SPACE, true);
        pump(400);
        t.key(N, false);
        pump(250);
        let still = bar::visible();
        t.check(
            "an injected release of the held letter does not close the bar",
            still,
            format!("visible {still}"),
        );
        keyboard(&mut t, VK_SPACE, false);
        keyboard(&mut t, N, false);
        t.expect_text("and the gesture ends when the keyboard says so", "ṅ");

        // Ctrl sent by a program and left down: the backspaces Enye sends would arrive as
        // Ctrl+Backspace. The gesture must not start, and nothing must be sent.
        let before = (app::counts().triggers, app::held_back());
        t.key(enye_core::keys::VK_CONTROL, true);
        pump(50);
        app::feed_key(N, true);
        app::feed_key(VK_SPACE, true);
        pump(400);
        let shown = bar::visible();
        app::feed_key(VK_SPACE, false);
        app::feed_key(N, false);
        t.key(enye_core::keys::VK_CONTROL, false);
        pump(100);
        let after = (app::counts().triggers, app::held_back());
        t.check(
            "with a Ctrl that a program sent and left down, no gesture starts and nothing is sent",
            !shown && after == before,
            format!("bar {shown}, triggers and groups held back {before:?} then {after:?}"),
        );
        t.clear();

        // The same Ctrl arriving with the bar already open: the pick must not be sent.
        let before = app::held_back();
        keyboard(&mut t, N, true);
        keyboard(&mut t, VK_SPACE, true);
        pump(400);
        let shown = bar::visible();
        t.key(enye_core::keys::VK_CONTROL, true);
        pump(50);
        app::feed_key(VK_SPACE, false);
        app::feed_key(N, false);
        pump(150);
        t.key(enye_core::keys::VK_CONTROL, false);
        pump(100);
        let (typed, held_back) = (t.text(), app::held_back() - before);
        t.check(
            "a Ctrl that a program sends with the bar open keeps the pick from being sent",
            shown && typed == "n" && held_back >= 1,
            format!("bar was open {shown}, text {typed:?}, groups held back {held_back}"),
        );
        t.clear();

        // Nothing on disk: the picks are counted ("sort by usage" is on) and never saved, and a
        // damaged settings file is left where it is.
        pump(3600);
        let saved = dir.join("usage.json").exists();
        let damaged = std::fs::write(dir.join("config.json"), "{ not json").is_ok() && enye_core::sys::notify_agent();
        pump(2600);
        let renamed = dir.join("config.json.bad").exists();
        let files: Vec<String> = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        t.check(
            "nothing is written, renamed or removed in the settings folder",
            !saved && damaged && !renamed && files == ["config.json"],
            format!("usage.json {saved}, config.json.bad {renamed}, folder {files:?}"),
        );

        // A reload goes through the same restricted read.
        let changed = r#"{"trigger":"space","inputDelayMs":150,"sets":["es"],"gameMode":false,"custom":{"n":["ǹ","x"]}}"#;
        let written = std::fs::write(dir.join("config.json"), changed).is_ok() && enye_core::sys::notify_agent();
        pump(2600);
        let own = app::chars_of(N);
        t.check(
            "saved settings are read again, restricted as before",
            written && own.iter().any(|c| c == "ǹ") && !own.iter().any(|c| c == "x" || c == "ṅ"),
            format!("{own:?}"),
        );

        // Everything the normal self-test asks, typed as the keyboard would: each activation key,
        // the repeats of a held letter, Shift, Escape, another key, a change of window.
        t.fed = true;
        for (name, trigger, space) in [("space", VK_SPACE, true), ("arrows", VK_RIGHT, false)] {
            println!("INFO  the whole battery with keys of the keyboard, activation key: {name}");
            reconfigure(
                &mut t,
                &dir,
                &format!(r#"{{"trigger":"{name}","inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false}}"#),
            );
            battery(&mut t, &dir, trigger, space);
        }
        other_trigger_cases(&mut t, &dir);
        size_cases(&mut t, &dir);
    }
    // SAFETY: restoring the focus and closing our own windows.
    unsafe {
        if previous != 0 {
            SetForegroundWindow(previous);
        }
        DestroyWindow(edit);
    }
    app::quit();
    pump(50);
    let _ = std::fs::remove_dir_all(&dir);
    if !focused || t.focus_lost {
        println!("SKIP  the test window did not keep the keyboard focus; nothing else was typed");
        return 2;
    }
    println!("{}", if t.failures == 0 { "RESULT ok" } else { "RESULT failed" });
    i32::from(t.failures != 0)
}

fn watchdog(seconds: u64) {
    // If anything blocks, leave: a stuck process must not keep a keyboard hook alive.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
        println!("FAIL  timed out after {seconds} s");
        std::process::exit(3);
    });
}

/// `enye --probe [space|arrows] [letter] [hold ms]`: a plain text box without any hook of its own.
/// It performs the gesture with ordinary keys and prints what the box received, so it shows what
/// the agent that is already running does with another process. The bar belongs to that agent.
pub fn probe(args: &[String]) -> i32 {
    watchdog(WATCHDOG_SECS);
    let trigger = if args.first().map(String::as_str) == Some("arrows") {
        VK_RIGHT
    } else {
        VK_SPACE
    };
    let letter = args
        .get(1)
        .and_then(|name| enye_core::keys::key_from_name(&name.to_lowercase()))
        .unwrap_or(N);
    let hold_ms = args.get(2).and_then(|ms| ms.parse::<u64>().ok()).unwrap_or(700).clamp(200, 10_000);
    let (edit, previous) = open_text_box();
    pump(500);
    let mut t = Test {
        edit,
        fed: false,
        focus_lost: false,
        slowest_send_ms: 0,
        failures: 0,
    };
    t.key(letter, true);
    t.key(trigger, true);
    pump(hold_ms);
    // SAFETY: looking up the bar of the running agent by its class name.
    let bar_shown = unsafe {
        let bar = FindWindowW(wide("EnyeBar").as_ptr(), std::ptr::null());
        bar != 0 && IsWindowVisible(bar) != 0
    };
    t.key(trigger, false);
    t.key(letter, false);
    pump(250);
    let text = t.text();
    // SAFETY: restoring the focus and closing our own window.
    unsafe {
        if previous != 0 {
            SetForegroundWindow(previous);
        }
        DestroyWindow(edit);
    }
    if t.focus_lost {
        println!("SKIP  the text box did not keep the keyboard focus");
        return 2;
    }
    println!("PROBE text={text:?} bar={bar_shown} slowest_key_ms={}", t.slowest_send_ms);
    0
}

pub fn run(mode: Option<&str>) -> i32 {
    // The restricted run goes through the battery twice and waits for each restricted read.
    watchdog(if mode == Some("restricted") { 180 } else { WATCHDOG_SECS });
    if enye_core::sys::agent_running() {
        // Two hooks would react to the same keys and the results would mean nothing.
        println!("SKIP  an Enye agent is running; close it first with `enye --quit`");
        return 2;
    }
    if mode == Some("restricted") {
        return run_restricted();
    }
    let space = mode == Some("space");
    let trigger = if space { VK_SPACE } else { VK_RIGHT };
    print_rights();

    let layout = layout_errors();
    for error in &layout {
        println!("FAIL  layout {error}");
    }
    if !layout.is_empty() {
        return 1;
    }
    println!("PASS  struct layouts");

    let dir = std::env::temp_dir().join(format!("enye-selftest-{}", std::process::id()));
    let config = format!(
        r#"{{"trigger":"{}","inputDelayMs":150,"sets":["es"],"sortByUsage":false,"gameMode":false}}"#,
        if space { "space" } else { "arrows" }
    );
    if std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join("config.json"), config))
        .is_err()
    {
        println!("FAIL  could not write the test configuration");
        return 1;
    }
    std::env::set_var("ENYE_CONFIG_DIR", &dir);

    if let Err(error) = app::init(false) {
        println!("FAIL  init: {error}");
        return 1;
    }
    let (edit, previous) = open_text_box();
    pump(250);

    let mut t = Test {
        edit,
        fed: false,
        focus_lost: false,
        slowest_send_ms: 0,
        failures: 0,
    };
    // SAFETY: plain query.
    let focused = edit != 0 && unsafe { GetForegroundWindow() } == edit;
    if focused {
        let hooked = app::hook_installed();
        t.check("keyboard hook installed", hooked, format!("{hooked}"));

        battery(&mut t, &dir, trigger, space);
        other_trigger_cases(&mut t, &dir);
        size_cases(&mut t, &dir);

        // The settings window saves the file and posts this same message.
        let emptied = r#"{"trigger":"arrows","inputDelayMs":150,"sets":[],"sortByUsage":false,"gameMode":false}"#;
        let written = std::fs::write(dir.join("config.json"), emptied).is_ok();
        let notified = enye_core::sys::notify_agent();
        pump(100);
        t.key(N, true);
        t.key(VK_RIGHT, true);
        pump(400);
        let quiet = written && notified && !bar::visible();
        t.check(
            "a saved configuration is applied without restarting",
            quiet,
            format!("written {written}, notified {notified}, bar visible {}", bar::visible()),
        );
        t.key(VK_RIGHT, false);
        t.key(N, false);
        t.clear();

        println!(
            "INFO  private memory after the whole run: {:.1} MB",
            private_bytes() as f64 / 1_048_576.0
        );
        // Who spent the time: Enye deciding, Windows delivering what Enye sends (the 1 ms pause after
        // Backspace lasts one timer tick, about 16 ms), or other programs that also listen to keys.
        let times = app::hook_times();
        let (decision, send, chain) = (times.decision_micros / 1000, times.send_micros / 1000, times.chain_micros / 1000);
        println!(
            "INFO  slowest step, in ms: reaching Enye {}, Enye deciding {decision}, sending keys {send}, other keyboard listeners {chain}, whole key {}",
            times.arrival_ms, t.slowest_send_ms
        );
        t.check("Enye decides on a key without waiting", decision < 40, format!("{decision} ms"));
        if t.slowest_send_ms >= 100 {
            println!(
                "WARN  a key took {} ms to go through all keyboard listeners; Enye's part was {decision} ms",
                t.slowest_send_ms
            );
        }
    }

    // SAFETY: restoring the focus and closing our own windows.
    unsafe {
        if previous != 0 {
            SetForegroundWindow(previous);
        }
        DestroyWindow(edit);
    }
    app::quit();
    pump(50);
    let _ = std::fs::remove_dir_all(&dir);

    if !focused || t.focus_lost {
        println!("SKIP  the test window did not keep the keyboard focus; nothing else was typed");
        return 2;
    }
    println!("{}", if t.failures == 0 { "RESULT ok" } else { "RESULT failed" });
    i32::from(t.failures != 0)
}
