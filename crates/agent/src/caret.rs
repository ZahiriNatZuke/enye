//! Where the text caret is, for the option that shows the bar next to it.
//!
//! Classic programs have a system caret and Windows says where it is at once. Browsers and the
//! programs built on them draw their own; they only tell through accessibility, and that question
//! is a message to the other program, which may answer late or never. Browsers answer the older
//! kind of accessibility; File Explorer, the search of Windows and Telegram only the newer one (see
//! `uia`), which is asked second. So it is asked from a second
//! thread: the bar is already on screen at its fixed place and moves if the answer comes in time.
//! The keyboard never waits for it.

use crate::uia;
use crate::win::*;
use enye_core::place::Rect;
use enye_core::sys::wide;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};

/// One question for the worker: which gesture asks, and the windows to ask (focus, then active).
#[derive(Clone, Copy)]
struct Request {
    gesture: u32,
    focus: HWND,
    active: HWND,
    reply_to: HWND,
    message: u32,
}

/// The newest question. A newer one replaces an unanswered one: only the last gesture matters.
static PENDING: Mutex<Option<Request>> = Mutex::new(None);
static WAKE: Condvar = Condvar::new();
/// Skips the older accessibility, so the self-test can exercise the newer one on a plain text box.
static NEWER_ONLY: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
/// The last answer, picked up by the window procedure when the message arrives.
static ANSWER: Mutex<Option<(u32, Rect)>> = Mutex::new(None);

/// The windows with the keyboard in the foreground program: (focus, active).
pub fn focus_windows(front: HWND) -> (HWND, HWND) {
    // SAFETY: the struct carries its size; plain queries that send no message.
    unsafe {
        let thread = GetWindowThreadProcessId(front, std::ptr::null_mut());
        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if thread == 0 || GetGUIThreadInfo(thread, &mut gui) == 0 {
            return (0, front);
        }
        (gui.hwndFocus, if gui.hwndActive != 0 { gui.hwndActive } else { front })
    }
}

/// The system caret of the foreground program, in screen pixels. Answers at once and sends nothing
/// to the other program. `None` where the program draws its own caret.
pub fn system(front: HWND) -> Option<Rect> {
    // SAFETY: as in `focus_windows`; the points are ours.
    unsafe {
        let thread = GetWindowThreadProcessId(front, std::ptr::null_mut());
        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if thread == 0 || GetGUIThreadInfo(thread, &mut gui) == 0 || gui.hwndCaret == 0 {
            return None;
        }
        let mut top_left = POINT {
            x: gui.rcCaret.left,
            y: gui.rcCaret.top,
        };
        let mut bottom_right = POINT {
            x: gui.rcCaret.right,
            y: gui.rcCaret.bottom,
        };
        if ClientToScreen(gui.hwndCaret, &mut top_left) == 0 || ClientToScreen(gui.hwndCaret, &mut bottom_right) == 0 {
            return None;
        }
        Some(Rect {
            left: top_left.x,
            top: top_left.y,
            right: bottom_right.x,
            bottom: bottom_right.y,
        })
    }
}

/// Asks the worker for the caret of these windows. Returns at once; the answer, if any, arrives as
/// `message` posted to `reply_to` and is read with `take_answer`.
/// Whether the second thread was ever started (self-test).
pub fn started() -> bool {
    STARTED.load(Ordering::Relaxed)
}

pub fn ask(gesture: u32, front: HWND, reply_to: HWND, message: u32) {
    // A restricted Enye takes nothing from another program through accessibility.
    if enye_core::config::restricted() {
        return;
    }
    let (focus, active) = focus_windows(front);
    let Ok(mut pending) = PENDING.lock() else {
        return;
    };
    *pending = Some(Request {
        gesture,
        focus,
        active,
        reply_to,
        message,
    });
    drop(pending);
    if start() {
        WAKE.notify_one();
    }
}

/// Starts the second thread if it is not running yet. Called when the option is turned on, so
/// that the first gesture does not pay for starting a thread and loading the accessibility
/// libraries. With the option off this is never called: Enye has one thread and loads neither.
/// The thread is never joined: it may be waiting for a program that does not answer, and closing
/// Enye must not wait for that.
pub fn start() -> bool {
    if enye_core::config::restricted() {
        return false;
    }
    if STARTED.swap(true, Ordering::Relaxed) {
        return true;
    }
    let started = std::thread::Builder::new().name("caret".to_string()).spawn(worker).is_ok();
    if !started {
        STARTED.store(false, Ordering::Relaxed);
    }
    started
}

/// Asks only through UI Automation (self-test).
pub fn newer_only(on: bool) {
    NEWER_ONLY.store(on, Ordering::Relaxed);
}

/// The answer to `gesture`, once.
pub fn take_answer(gesture: u32) -> Option<Rect> {
    let mut answer = ANSWER.lock().ok()?;
    match answer.take() {
        Some((asked, rect)) if asked == gesture => Some(rect),
        _ => None,
    }
}

type AccessibleObjectFromWindow = unsafe extern "system" fn(HWND, u32, *const Guid, *mut *mut c_void) -> i32;
type CoInitializeEx = unsafe extern "system" fn(*const c_void, u32) -> i32;

#[repr(C)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

/// `VARIANT` holding a small value (24 bytes on 64-bit Windows).
#[repr(C)]
pub struct Variant {
    kind: u16,
    reserved: [u16; 3],
    value: i64,
    padding: u64,
}

impl Variant {
    /// The logical value "true".
    pub fn yes() -> Variant {
        const VT_BOOL: u16 = 11;
        Variant {
            kind: VT_BOOL,
            reserved: [0; 3],
            value: 0xFFFF,
            padding: 0,
        }
    }
}

/// The start of the method table of `IAccessible`: only the three methods of every COM object and
/// `accLocation`, the 23rd, are used.
#[repr(C)]
struct AccessibleMethods {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    skipped: [*const c_void; 19],
    location: unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, Variant) -> i32,
}

const IID_ACCESSIBLE: Guid = Guid(0x6187_36E0, 0x3C3D, 0x11CF, [0x81, 0x0C, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71]);
const OBJID_CARET: u32 = 0xFFFF_FFF8;
pub const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
const COINIT_MULTITHREADED: u32 = 0;
const VT_I4: u16 = 3;

fn worker() {
    // SAFETY: the two functions are looked up by their documented names in system libraries, loaded
    // from System32 only, and called with their documented signatures. A missing one ends the thread.
    let from_window: AccessibleObjectFromWindow = unsafe {
        let ole = LoadLibraryExW(wide("ole32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        let oleacc = LoadLibraryExW(wide("oleacc.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        if ole == 0 || oleacc == 0 {
            return;
        }
        let init = GetProcAddress(ole, c"CoInitializeEx".as_ptr().cast());
        let from_window = GetProcAddress(oleacc, c"AccessibleObjectFromWindow".as_ptr().cast());
        if init.is_null() || from_window.is_null() {
            return;
        }
        let init: CoInitializeEx = std::mem::transmute(init);
        if init(std::ptr::null(), COINIT_MULTITHREADED) < 0 {
            return;
        }
        std::mem::transmute(from_window)
    };
    let automation = uia::Automation::new();
    loop {
        let request = {
            let Ok(mut pending) = PENDING.lock() else {
                return;
            };
            loop {
                if let Some(request) = pending.take() {
                    break request;
                }
                pending = match WAKE.wait(pending) {
                    Ok(guard) => guard,
                    Err(_) => return,
                };
            }
        };
        let found = [request.focus, request.active]
            .into_iter()
            .filter(|window| *window != 0 && !NEWER_ONLY.load(Ordering::Relaxed))
            .filter_map(|window| accessible_caret(from_window, window))
            .find(|caret| crate::bar::believable(*caret))
            .or_else(|| automation.as_ref().and_then(|automation| newer_caret(automation, request.active)));
        let Some(rect) = found else {
            continue;
        };
        if let Ok(mut answer) = ANSWER.lock() {
            *answer = Some((request.gesture, rect));
        }
        // SAFETY: a message to the agent's own window.
        unsafe { PostMessageW(request.reply_to, request.message, request.gesture as usize, 0) };
    }
}

/// The caret through UI Automation. Programs built on a browser (WhatsApp) only start to answer after
/// they are asked for the first time, so a question without an answer is made again a few times.
fn newer_caret(automation: &uia::Automation, active: HWND) -> Option<Rect> {
    for wait in [0, 120, 300, 600] {
        std::thread::sleep(std::time::Duration::from_millis(wait));
        // Nobody waits any more for a question that a newer one replaced.
        if PENDING.lock().map_or(true, |pending| pending.is_some()) {
            return None;
        }
        let caret = automation.caret().or_else(|| {
            enye_core::sys::web_pages_of(active)
                .into_iter()
                .find_map(|page| automation.caret_in(page))
        });
        if caret.is_some() {
            return caret;
        }
    }
    None
}

fn accessible_caret(from_window: AccessibleObjectFromWindow, window: HWND) -> Option<Rect> {
    let mut object: *mut c_void = std::ptr::null_mut();
    // SAFETY: on success `object` is a COM object whose first field points to its method table; it
    // is released exactly once, also when it gives no location.
    unsafe {
        if from_window(window, OBJID_CARET, &IID_ACCESSIBLE, &mut object) < 0 || object.is_null() {
            return None;
        }
        let methods = *(object as *const *const AccessibleMethods);
        let (mut left, mut top, mut width, mut height) = (0i32, 0i32, 0i32, 0i32);
        let itself = Variant {
            kind: VT_I4,
            reserved: [0; 3],
            value: 0,
            padding: 0,
        };
        let status = ((*methods).location)(object, &mut left, &mut top, &mut width, &mut height, itself);
        ((*methods).release)(object);
        (status == 0 && height > 0).then(|| Rect {
            left,
            top,
            right: left.saturating_add(width.max(1)),
            bottom: top.saturating_add(height),
        })
    }
}
