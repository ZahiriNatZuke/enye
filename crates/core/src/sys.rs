//! The few Windows calls shared by the agent and the settings window, declared by hand.

use std::collections::HashSet;
use std::ffi::c_void;

use crate::{AGENT_WINDOW_CLASS, MSG_RELOAD};

type Handle = isize;

const HKEY_CURRENT_USER: Handle = 0x8000_0001_u32 as i32 as isize;
const KEY_READ: u32 = 0x20019;
const RRF_RT_REG_SZ: u32 = 0x2;
const RRF_RT_REG_DWORD: u32 = 0x10;
const REG_SZ: u32 = 1;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where the Startup page of the Task Manager and of Settings keeps what the user turned off.
const STARTUP_APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// Host process of the Store applications that share a frame: the window is its own, the program is not.
const FRAME_HOST: &str = "applicationframehost.exe";
const RUN_VALUE: &str = "Enye";
const GAMES_KEY: &str = r"System\GameConfigStore\Children";

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(key: Handle, sub: *const u16, options: u32, access: u32, out: *mut Handle) -> i32;
    fn RegCloseKey(key: Handle) -> i32;
    fn RegEnumKeyExW(
        key: Handle,
        index: u32,
        name: *mut u16,
        name_len: *mut u32,
        reserved: *mut u32,
        class: *mut u16,
        class_len: *mut u32,
        written: *mut u64,
    ) -> i32;
    fn RegGetValueW(key: Handle, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, len: *mut u32) -> i32;
    fn RegSetKeyValueW(key: Handle, sub: *const u16, value: *const u16, kind: u32, data: *const c_void, len: u32) -> i32;
    fn RegDeleteKeyValueW(key: Handle, sub: *const u16, value: *const u16) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> Handle;
    fn PostMessageW(hwnd: Handle, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: Handle, pid: *mut u32) -> u32;
    fn EnumWindows(callback: unsafe extern "system" fn(Handle, isize) -> i32, lparam: isize) -> i32;
    fn IsWindowVisible(hwnd: Handle) -> i32;
    fn GetWindowTextW(hwnd: Handle, text: *mut u16, max: i32) -> i32;
    fn FindWindowExW(parent: Handle, after: Handle, class: *const u16, title: *const u16) -> Handle;
    fn IsIconic(hwnd: Handle) -> i32;
    fn ShowWindowAsync(hwnd: Handle, command: i32) -> i32;
    fn MessageBoxW(hwnd: Handle, text: *const u16, caption: *const u16, flags: u32) -> i32;
    fn SetPropW(hwnd: Handle, name: *const u16, value: Handle) -> i32;
    fn GetPropW(hwnd: Handle, name: *const u16) -> Handle;
    fn SetForegroundWindow(hwnd: Handle) -> i32;
    fn GetKeyboardLayout(thread: u32) -> Handle;
    fn MapVirtualKeyExW(code: u32, kind: u32, layout: Handle) -> u32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmGetWindowAttribute(hwnd: Handle, attribute: u32, value: *mut c_void, size: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn QueryFullProcessImageNameW(process: Handle, flags: u32, name: *mut u16, size: *mut u32) -> i32;
    fn GetCurrentProcessId() -> u32;
    fn GetUserDefaultUILanguage() -> u16;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> Handle;
    fn SetDefaultDllDirectories(flags: u32) -> i32;
    fn GetSystemWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
    fn GetLastError() -> u32;
}

/// `OSVERSIONINFOW`, as `RtlGetVersion` fills it.
#[repr(C)]
struct OsVersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    service_pack: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
    fn NtQueryInformationProcess(process: Handle, class: i32, info: *mut c_void, size: u32, read: *mut u32) -> i32;
}

/// The process that started `pid`, or 0 if Windows does not say.
fn parent_process(pid: u32) -> u32 {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const BASIC_INFORMATION: i32 = 0;
    // `PROCESS_BASIC_INFORMATION`: six fields of the size of a pointer; the last one is the parent.
    let mut info = [0usize; 6];
    // SAFETY: the buffer is ours and `size` says how long it is; the handle is closed once.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process == 0 {
            return 0;
        }
        let size = std::mem::size_of_val(&info) as u32;
        let status = NtQueryInformationProcess(process, BASIC_INFORMATION, info.as_mut_ptr().cast(), size, std::ptr::null_mut());
        CloseHandle(process);
        if status < 0 {
            return 0;
        }
    }
    info[5] as u32
}

/// The pages of the browser (WebView2) that the program of `front` started in a window apart. Some
/// programs, such as WhatsApp, show the page inside their own window while the browser keeps
/// another one, in the same place of the screen, and only that one knows where the text caret is.
pub fn web_pages_of(front: isize) -> Vec<isize> {
    let mut pages = Vec::new();
    let mut program = 0;
    // SAFETY: plain queries by window handle and by NUL-terminated class names.
    unsafe {
        GetWindowThreadProcessId(front, &mut program);
        let (browser, page) = (wide("Chrome_WidgetWin_1"), wide("Chrome_RenderWidgetHostHWND"));
        let mut window = 0;
        if program == 0 {
            return pages;
        }
        loop {
            window = FindWindowExW(0, window, browser.as_ptr(), std::ptr::null());
            if window == 0 {
                break;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(window, &mut pid);
            if IsWindowVisible(window) == 0 || pid == program || parent_process(pid) != program {
                continue;
            }
            let found = FindWindowExW(window, 0, page.as_ptr(), std::ptr::null());
            if found != 0 && process_path(pid).to_lowercase().ends_with("\\msedgewebview2.exe") {
                pages.push(found);
            }
        }
    }
    pages
}

/// Build number of the running Windows, or 0 if it cannot be read. 22000 is the first Windows 11.
pub fn windows_build() -> u32 {
    let mut info = OsVersionInfo {
        size: std::mem::size_of::<OsVersionInfo>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        service_pack: [0; 128],
    };
    // SAFETY: `info` is a writable, correctly sized OSVERSIONINFOW and `size` says so.
    if unsafe { RtlGetVersion(&mut info) } == 0 {
        info.build
    } else {
        0
    }
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn read_string(key: Handle, sub: &str, value: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = std::mem::size_of_val(&buf) as u32;
    // SAFETY: the buffer and its size in bytes are passed together; the strings are NUL-terminated.
    let status = unsafe {
        RegGetValueW(
            key,
            wide(sub).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    (status == 0).then(|| from_wide(&buf))
}

/// Reads a DWORD value under HKEY_CURRENT_USER.
pub fn read_user_dword(sub: &str, value: &str) -> Option<u32> {
    let mut data = 0u32;
    let mut len = 4u32;
    // SAFETY: `data` is 4 bytes and `len` says so.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(sub).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut len,
        )
    };
    (status == 0).then_some(data)
}

/// Lowercase full paths of the executables Windows (Game Bar) has recorded as games.
pub fn known_games() -> HashSet<String> {
    let mut games = HashSet::new();
    let mut key: Handle = 0;
    // SAFETY: plain registry enumeration with buffers sized as declared; the key is closed below.
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, wide(GAMES_KEY).as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return games;
        }
        for index in 0..5000u32 {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            let status = RegEnumKeyExW(
                key,
                index,
                name.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if status != 0 {
                break;
            }
            if let Some(path) = read_string(key, &from_wide(&name), "MatchedExeFullPath") {
                if !path.is_empty() {
                    games.insert(path.to_lowercase());
                }
            }
        }
        RegCloseKey(key);
    }
    games
}

/// Full path of the program of a process, or an empty string.
pub fn process_path(pid: u32) -> String {
    // SAFETY: the process handle is opened with the minimum right and always closed.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process == 0 {
            return String::new();
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

/// Full path of the executable that owns a window, or an empty string if it cannot be read
/// (a window of an elevated or protected process, seen from a normal one).
///
/// Many Store applications live inside a frame that belongs to `ApplicationFrameHost.exe`. For
/// those the program is the owner of the content window inside the frame; without this, all of
/// them would look like the same program.
pub fn window_exe_path(hwnd: isize) -> String {
    let mut pid = 0u32;
    // SAFETY: plain queries on window handles; the class name is NUL-terminated.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return String::new();
        }
        let path = process_path(pid);
        if !path.to_lowercase().ends_with(FRAME_HOST) {
            return path;
        }
        let content = FindWindowExW(hwnd, 0, wide("Windows.UI.Core.CoreWindow").as_ptr(), std::ptr::null());
        let mut inner = 0u32;
        if content != 0 {
            GetWindowThreadProcessId(content, &mut inner);
        }
        match inner {
            0 => path,
            inner if inner == pid => path,
            inner => Some(process_path(inner)).filter(|p| !p.is_empty()).unwrap_or(path),
        }
    }
}

/// Windows keeps some windows "visible" while hiding them (other virtual desktops, suspended Store
/// applications). They are not something the user can see and pick.
fn cloaked(hwnd: Handle) -> bool {
    const DWMWA_CLOAKED: u32 = 14;
    let mut value = 0u32;
    // SAFETY: a 4-byte out value with its size.
    unsafe { DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut value as *mut u32).cast(), 4) == 0 && value != 0 }
}

/// Full path of the program behind the running agent, or an empty string.
pub fn agent_exe_path() -> String {
    // SAFETY: the class name is NUL-terminated.
    let hwnd = unsafe { FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null()) };
    if hwnd == 0 {
        String::new()
    } else {
        window_exe_path(hwnd)
    }
}

/// What a gesture key types on the keyboard layout in use, in lower case. The key names of the
/// configuration follow a US keyboard; on another layout the same key carries another sign.
pub fn key_label(vk: u32) -> Option<char> {
    const MAPVK_VK_TO_CHAR: u32 = 2;
    // SAFETY: plain queries. Bit 31 of the result marks a dead key; the character is in the low bits.
    let code = unsafe { MapVirtualKeyExW(vk, MAPVK_VK_TO_CHAR, GetKeyboardLayout(0)) } & 0x7FFF_FFFF;
    char::from_u32(code)
        .filter(|c| !c.is_control() && *c != ' ')
        .map(|c| c.to_lowercase().next().unwrap_or(c))
}

pub struct RunningApp {
    pub exe: String,
    pub path: String,
    pub title: String,
}

/// Class and title of the settings window, as the library that draws it names them.
const SETTINGS_WINDOW_CLASS: &str = "Tauri Window";
pub const SETTINGS_WINDOW_TITLE: &str = "Enye";

/// Name of the mark a settings window carries: which settings folder it edits.
const SETTINGS_WINDOW_MARK: &str = "EnyeSettingsFolder";

/// A number that stands for a settings folder: the same folder always gives the same one.
pub fn settings_tag(dir: &std::path::Path) -> u64 {
    let folder = dir.display().to_string().to_lowercase();
    folder.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The mark for a folder, as a window can carry it: never zero, which means "no mark".
fn settings_mark(tag: u64) -> Handle {
    ((tag as u32) | 1) as Handle
}

/// Marks a settings window with the settings folder it edits, so that an installed Enye and a
/// portable one, each with its window open, bring their own to the front and not the other's.
pub fn mark_settings_window(hwnd: isize, tag: u64) {
    // SAFETY: a window of this process and a NUL-terminated name.
    unsafe { SetPropW(hwnd, wide(SETTINGS_WINDOW_MARK).as_ptr(), settings_mark(tag)) };
}

/// Brings the settings window of that settings folder to the front if it is open. Returns whether
/// there was one.
pub fn show_settings_window(tag: u64) -> bool {
    const SW_RESTORE: i32 = 9;
    let (class, title, mark) = (wide(SETTINGS_WINDOW_CLASS), wide(SETTINGS_WINDOW_TITLE), wide(SETTINGS_WINDOW_MARK));
    // SAFETY: window lookup and activation with NUL-terminated strings.
    unsafe {
        let mut open = 0;
        // No more windows than a desktop can hold with that name: the loop ends on its own, the limit is a belt.
        for _ in 0..64 {
            open = FindWindowExW(0, open, class.as_ptr(), title.as_ptr());
            if open == 0 || GetPropW(open, mark.as_ptr()) == settings_mark(tag) {
                break;
            }
        }
        if open == 0 || GetPropW(open, mark.as_ptr()) != settings_mark(tag) {
            return false;
        }
        if IsIconic(open) != 0 {
            // Asked, not waited for: a settings window that does not answer must not hold the caller,
            // which can be the thread every key goes through.
            ShowWindowAsync(open, SW_RESTORE);
        }
        SetForegroundWindow(open);
        true
    }
}

/// From here on, a library asked for by name alone is looked for in the Windows system folder and
/// nowhere else: not next to the program, not in the current folder, not along the path. The
/// libraries the program is linked against are already loaded that way (a linker option); this
/// covers the ones that a dependency loads later by name. Called first thing in `main`.
pub fn load_libraries_from_the_system_only() {
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0800;
    // SAFETY: plain call that changes how this process looks for libraries.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
}

/// Shows a message in a window, in Spanish or English as Windows is set. For a program that has
/// no window of its own to say it in.
pub fn say(spanish: &str, english: &str) {
    const MB_ICONERROR: u32 = 0x10;
    let text = if ui_language_is_spanish() { spanish } else { english };
    // SAFETY: NUL-terminated strings.
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Enye").as_ptr(), MB_ICONERROR) };
}

/// Asks a yes-or-no question in a window, in Spanish or English as Windows is set.
pub fn ask(spanish: &str, english: &str) -> bool {
    const MB_YESNO_QUESTION: u32 = 0x04 | 0x20;
    const IDYES: i32 = 6;
    let text = if ui_language_is_spanish() { spanish } else { english };
    // SAFETY: NUL-terminated strings.
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Enye").as_ptr(), MB_YESNO_QUESTION) == IDYES }
}

/// The folder Windows is installed in, without a final separator; empty if it cannot be known.
pub fn windows_dir() -> String {
    let mut buffer = [0u16; 260];
    // SAFETY: the buffer and its length go together.
    let len = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if len == 0 || len >= buffer.len() {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..len]).trim_end_matches('\\').to_string()
}

/// The window of the running agent and the process it belongs to, found in one look so that both
/// are of the same program; zeros if no agent runs.
pub fn agent_window() -> (isize, u32) {
    let mut pid = 0u32;
    // SAFETY: the class name is NUL-terminated; a window that is not there leaves `pid` at 0.
    let hwnd = unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        if hwnd != 0 {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        hwnd
    };
    (hwnd, pid)
}

/// Whether a window refuses a message from this process because its program has more rights.
/// Windows decides that from the two programs themselves, so a program without those rights
/// cannot arrange it for a window of its own.
pub fn window_refuses_messages(hwnd: isize) -> bool {
    const ERROR_ACCESS_DENIED: u32 = 5;
    // SAFETY: plain values. The message is one no Enye handles.
    unsafe { hwnd != 0 && PostMessageW(hwnd, crate::MSG_NOTHING, 0, 0) == 0 && GetLastError() == ERROR_ACCESS_DENIED }
}

/// A path as other programs expect it: `C:\...` and not the `\\?\C:\...` that resolving links gives.
pub fn plain_path(path: std::path::PathBuf) -> std::path::PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(plain) if plain.as_bytes().get(1) == Some(&b':') => std::path::PathBuf::from(plain),
        _ => path.clone(),
    }
}

/// Process id of the running agent, or 0.
pub fn agent_pid() -> u32 {
    let mut pid = 0u32;
    // SAFETY: the class name is NUL-terminated; a window that is not there leaves `pid` at 0.
    unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        if hwnd != 0 {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
    }
    pid
}

/// Takes a name only one process of this session can hold. False if another one has it already.
/// The name stays taken until this process ends.
pub fn single_instance(name: &str) -> bool {
    const ERROR_ALREADY_EXISTS: u32 = 183;
    // SAFETY: NUL-terminated name; the handle is kept open on purpose for the life of the process.
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 0, wide(name).as_ptr());
        let taken = GetLastError() == ERROR_ALREADY_EXISTS;
        if mutex != 0 && taken {
            // Somebody else's: holding it too would keep the name taken after they end.
            CloseHandle(mutex);
        }
        mutex != 0 && !taken
    }
}

unsafe extern "system" fn collect_window(hwnd: Handle, lparam: isize) -> i32 {
    // SAFETY: `lparam` is the `&mut Vec` passed by `visible_apps`, alive for the whole enumeration.
    let apps = unsafe { &mut *(lparam as *mut Vec<RunningApp>) };
    let mut title = [0u16; 200];
    let mut pid = 0u32;
    // SAFETY: the buffer length is passed along with it.
    unsafe {
        if IsWindowVisible(hwnd) == 0 || cloaked(hwnd) || GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) == 0 {
            return 1;
        }
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId() {
            return 1;
        }
    }
    let path = window_exe_path(hwnd);
    let exe = path.rsplit('\\').next().unwrap_or_default().to_string();
    // A frame whose content could not be resolved stands for many programs: not something to pick.
    let pickable = !exe.is_empty() && !exe.eq_ignore_ascii_case(FRAME_HOST);
    if pickable && !apps.iter().any(|a| a.exe.eq_ignore_ascii_case(&exe)) && apps.len() < 200 {
        apps.push(RunningApp {
            exe,
            path,
            title: from_wide(&title),
        });
    }
    1
}

/// Applications with a visible window right now, to pick one to exclude.
pub fn visible_apps() -> Vec<RunningApp> {
    let mut apps: Vec<RunningApp> = Vec::new();
    // SAFETY: the callback only uses the pointer during this call.
    unsafe { EnumWindows(collect_window, &mut apps as *mut Vec<RunningApp> as isize) };
    apps.sort_by_key(|a| a.exe.to_lowercase());
    apps
}

/// Tells a running agent to reload its configuration. Returns whether an agent was found.
pub fn notify_agent() -> bool {
    // SAFETY: both calls take plain values; the class name is NUL-terminated.
    unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        hwnd != 0 && PostMessageW(hwnd, MSG_RELOAD, 0, 0) != 0
    }
}

/// Asks a running agent to exit in an orderly way. Returns whether an agent was found.
pub fn close_agent() -> bool {
    const WM_CLOSE: u32 = 0x0010;
    // SAFETY: as above.
    unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        hwnd != 0 && PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0
    }
}

pub fn agent_running() -> bool {
    // SAFETY: as above.
    unsafe { FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null()) != 0 }
}

/// What the running agent says about itself. It reads the title of the agent's window, which sends
/// that window no message: this never waits for the agent.
pub fn agent_status() -> crate::status::Agent {
    let mut title = [0u16; 256];
    // SAFETY: the buffer and its length go together; the class name is NUL-terminated.
    let found = unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        (hwnd != 0).then(|| GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32))
    };
    let text = found.map(|len| String::from_utf16_lossy(&title[..len.clamp(0, title.len() as i32) as usize]));
    crate::status::read(text.as_deref())
}

/// Posts a command (`CMD_*`) to the running agent. Returns whether an agent was found.
pub fn agent_command(command: usize) -> bool {
    // SAFETY: plain values; the class name is NUL-terminated.
    unsafe {
        let hwnd = FindWindowW(wide(AGENT_WINDOW_CLASS).as_ptr(), std::ptr::null());
        hwnd != 0 && PostMessageW(hwnd, crate::MSG_COMMAND, command, 0) != 0
    }
}

/// The command stored in the Run key of the current user, if any.
pub fn startup_command() -> Option<String> {
    read_string(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE)
}

/// The Run key holds exactly this program, so "start with Windows" is on and still works.
pub fn startup_points_to(exe_path: &str) -> bool {
    startup_command().is_some_and(|command| command.trim().trim_matches('"').eq_ignore_ascii_case(exe_path))
}

/// The user turned Enye off in the Startup page of the Task Manager or of Settings. Windows keeps
/// the Run entry and records the decision aside: a first byte that is odd means "disabled".
pub fn startup_disabled_by_windows() -> bool {
    let mut data = [0u8; 16];
    let mut len = data.len() as u32;
    const RRF_RT_REG_BINARY: u32 = 0x8;
    // SAFETY: the buffer and its size are passed together; the strings are NUL-terminated.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(STARTUP_APPROVED_KEY).as_ptr(),
            wide(RUN_VALUE).as_ptr(),
            RRF_RT_REG_BINARY,
            std::ptr::null_mut(),
            data.as_mut_ptr().cast(),
            &mut len,
        )
    };
    status == 0 && len > 0 && data[0] & 1 == 1
}

/// The path is on a disk that stays in this computer. On a removable or network drive the same
/// path can later hold somebody else's program, so nothing there is started on its own.
pub fn on_fixed_drive(path: &str) -> bool {
    const DRIVE_FIXED: u32 = 3;
    let mut letters = path.chars();
    match (letters.next(), letters.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => {
            let root = wide(&format!("{letter}:\\"));
            // SAFETY: NUL-terminated root path.
            unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
        }
        _ => false,
    }
}

/// The path starts with the letter of a drive that is a folder of another computer.
pub fn on_network_drive(path: &str) -> bool {
    const DRIVE_REMOTE: u32 = 4;
    let mut letters = path.chars();
    match (letters.next(), letters.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => {
            let root = wide(&format!("{letter}:\\"));
            // SAFETY: NUL-terminated root path. Asking the kind of a drive connects to nothing.
            unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_REMOTE }
        }
        _ => false,
    }
}

/// Adds or removes Enye from the programs that start with Windows (current user only).
pub fn set_startup(exe_path: Option<&str>) -> bool {
    let (sub, value) = (wide(RUN_KEY), wide(RUN_VALUE));
    // SAFETY: the data pointer and its byte length describe the same buffer.
    unsafe {
        match exe_path {
            Some(path) => {
                let data = wide(&format!("\"{path}\""));
                let bytes = (data.len() * 2) as u32;
                // Turning it on here also undoes a "disabled" left in the Task Manager: otherwise the
                // switch would say on and Windows would still not start it.
                RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(STARTUP_APPROVED_KEY).as_ptr(), value.as_ptr());
                RegSetKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), value.as_ptr(), REG_SZ, data.as_ptr().cast(), bytes) == 0
            }
            None => {
                let status = RegDeleteKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), value.as_ptr());
                status == 0 || status == 2
            }
        }
    }
}

/// The Windows display language is Spanish (primary language 0x0A).
pub fn ui_language_is_spanish() -> bool {
    // SAFETY: plain query.
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x0A }
}

/// The accent colour chosen in Windows, as `#rrggbb`.
pub fn accent_color() -> String {
    // The registry keeps it as 0xAABBGGRR.
    let abgr = read_user_dword(r"Software\Microsoft\Windows\DWM", "AccentColor").unwrap_or(0x00C0_6700);
    format!("#{:02x}{:02x}{:02x}", abgr & 0xFF, (abgr >> 8) & 0xFF, (abgr >> 16) & 0xFF)
}
