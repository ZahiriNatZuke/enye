//! Hand-written declarations of the Win32 calls the agent uses (x64 only).
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms, dead_code)]

use std::ffi::c_void;

pub type HANDLE = isize;
pub type HWND = isize;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;
pub type HOOKPROC = unsafe extern "system" fn(i32, usize, isize) -> isize;
pub type WINEVENTPROC = unsafe extern "system" fn(HANDLE, u32, HWND, i32, i32, u32, u32);

pub const WH_KEYBOARD_LL: i32 = 13;
pub const LLKHF_EXTENDED: u32 = 0x01;
/// The key was sent by a program, not typed; the second flag is for a program with fewer rights.
pub const LLKHF_INJECTED: u32 = 0x10;
pub const LLKHF_LOWER_IL_INJECTED: u32 = 0x02;

pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_MOUSEACTIVATE: u32 = 0x0021;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;
pub const MA_NOACTIVATE: isize = 3;
pub const PM_REMOVE: u32 = 1;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub const CS_DROPSHADOW: u32 = 0x0002_0000;
pub const HWND_TOPMOST: HWND = -1;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SW_HIDE: i32 = 0;
pub const SW_RESTORE: i32 = 9;

pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x1;
pub const KEYEVENTF_KEYUP: u32 = 0x2;
pub const KEYEVENTF_UNICODE: u32 = 0x4;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 1;
pub const NIF_ICON: u32 = 2;
pub const NIF_TIP: u32 = 4;
pub const MF_STRING: u32 = 0x0;
pub const MF_CHECKED: u32 = 0x8;
pub const MF_SEPARATOR: u32 = 0x800;
pub const TPM_RIGHTBUTTON: u32 = 0x2;
pub const TPM_RETURNCMD: u32 = 0x100;

pub const EVENT_SYSTEM_FOREGROUND: u32 = 3;
/// Another desktop took the screen: the elevation prompt, the lock screen.
pub const EVENT_SYSTEM_DESKTOPSWITCH: u32 = 0x0020;
pub const WINEVENT_SKIPOWNPROCESS: u32 = 2;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const QUNS_RUNNING_D3D_FULL_SCREEN: i32 = 3;
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const DT_CENTER: u32 = 0x1;
pub const DT_VCENTER: u32 = 0x4;
pub const DT_SINGLELINE: u32 = 0x20;
pub const DT_NOCLIP: u32 = 0x100;
pub const DT_NOPREFIX: u32 = 0x800;
pub const TRANSPARENT: i32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const DEFAULT_CHARSET: u32 = 1;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
pub const DWMWA_BORDER_COLOR: u32 = 34;
pub const IMAGE_ICON: u32 = 1;
pub const SM_CXSMICON: i32 = 49;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const ERROR_ACCESS_DENIED: u32 = 5;
pub const MSGFLT_ALLOW: u32 = 1;
pub const VK_PACKET: u32 = 0xE7;
pub const MB_ICONERROR: u32 = 0x10;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HANDLE,
    pub hIcon: HANDLE,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HANDLE,
}

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: u32,
    pub scanCode: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MOUSEINPUT {
    pub dx: i32,
    pub dy: i32,
    pub mouseData: u32,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union INPUT_DATA {
    pub ki: KEYBDINPUT,
    pub mi: MOUSEINPUT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct INPUT {
    pub kind: u32,
    pub data: INPUT_DATA,
}

#[repr(C)]
pub struct LASTINPUTINFO {
    pub cbSize: u32,
    pub dwTime: u32,
}

#[repr(C)]
pub struct GUITHREADINFO {
    pub cbSize: u32,
    pub flags: u32,
    pub hwndActive: HWND,
    pub hwndFocus: HWND,
    pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND,
    pub hwndMoveSize: HWND,
    pub hwndCaret: HWND,
    pub rcCaret: RECT,
}

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HANDLE,
    pub fErase: i32,
    pub rcPaint: RECT,
    pub fRestore: i32,
    pub fIncUpdate: i32,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [u32; 1],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HANDLE,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HANDLE,
}

#[repr(C)]
pub struct OSVERSIONINFOW {
    pub dwOSVersionInfoSize: u32,
    pub dwMajorVersion: u32,
    pub dwMinorVersion: u32,
    pub dwBuildNumber: u32,
    pub dwPlatformId: u32,
    pub szCSDVersion: [u16; 128],
}

#[repr(C)]
pub struct PROCESS_MEMORY_COUNTERS_EX {
    pub cb: u32,
    pub PageFaultCount: u32,
    pub PeakWorkingSetSize: usize,
    pub WorkingSetSize: usize,
    pub QuotaPeakPagedPoolUsage: usize,
    pub QuotaPagedPoolUsage: usize,
    pub QuotaPeakNonPagedPoolUsage: usize,
    pub QuotaNonPagedPoolUsage: usize,
    pub PagefileUsage: usize,
    pub PeakPagefileUsage: usize,
    pub PrivateUsage: usize,
}

#[link(name = "user32")]
extern "system" {
    pub fn GetClassLongPtrW(hwnd: HWND, index: i32) -> usize;
    pub fn LoadCursorW(instance: HANDLE, name: *const u16) -> HANDLE;
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HANDLE,
        instance: HANDLE,
        param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub fn DestroyWindow(hwnd: HWND) -> i32;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    pub fn PeekMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32, remove: u32) -> i32;
    pub fn TranslateMessage(msg: *const MSG) -> i32;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn SetWindowsHookExW(id: i32, proc: HOOKPROC, module: HANDLE, thread: u32) -> HANDLE;
    pub fn UnhookWindowsHookEx(hook: HANDLE) -> i32;
    pub fn CallNextHookEx(hook: HANDLE, code: i32, wparam: usize, lparam: isize) -> isize;
    pub fn SendInput(count: u32, inputs: *const INPUT, size: i32) -> u32;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, proc: usize) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> i32;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetForegroundWindow(hwnd: HWND) -> i32;
    pub fn SetWinEventHook(min: u32, max: u32, module: HANDLE, proc: WINEVENTPROC, pid: u32, thread: u32, flags: u32) -> HANDLE;
    pub fn UnhookWinEvent(hook: HANDLE) -> i32;
    pub fn GetGUIThreadInfo(thread: u32, info: *mut GUITHREADINFO) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HANDLE;
    pub fn GetMonitorInfoW(monitor: HANDLE, info: *mut MONITORINFO) -> i32;
    pub fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    pub fn IsWindowVisible(hwnd: HWND) -> i32;
    pub fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: i32) -> i32;
    pub fn BeginPaint(hwnd: HWND, paint: *mut PAINTSTRUCT) -> HANDLE;
    pub fn EndPaint(hwnd: HWND, paint: *const PAINTSTRUCT) -> i32;
    pub fn DrawTextW(hdc: HANDLE, text: *const u16, len: i32, rect: *mut RECT, format: u32) -> i32;
    pub fn CreatePopupMenu() -> HANDLE;
    pub fn AppendMenuW(menu: HANDLE, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(menu: HANDLE, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const RECT) -> i32;
    pub fn DestroyMenu(menu: HANDLE) -> i32;
    pub fn GetCursorPos(point: *mut POINT) -> i32;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
    pub fn LoadImageW(instance: HANDLE, name: *const u16, kind: u32, cx: i32, cy: i32, flags: u32) -> HANDLE;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, text: *mut u16, max: i32) -> i32;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
    pub fn IsIconic(hwnd: HWND) -> i32;
    pub fn GetLastInputInfo(info: *mut LASTINPUTINFO) -> i32;
    pub fn GetWindowThreadProcessId(hwnd: HWND, process: *mut u32) -> u32;
    pub fn ClientToScreen(hwnd: HWND, point: *mut POINT) -> i32;
    pub fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    pub fn MonitorFromRect(rect: *const RECT, flags: u32) -> HANDLE;
    pub fn AllowSetForegroundWindow(process: u32) -> i32;
    pub fn ChangeWindowMessageFilterEx(hwnd: HWND, message: u32, action: u32, result: *mut c_void) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HANDLE) -> HANDLE;
    pub fn CreateDIBSection(
        hdc: HANDLE,
        info: *const BITMAPINFO,
        usage: u32,
        bits: *mut *mut c_void,
        section: HANDLE,
        offset: u32,
    ) -> HANDLE;
    pub fn SelectObject(hdc: HANDLE, object: HANDLE) -> HANDLE;
    pub fn DeleteObject(object: HANDLE) -> i32;
    pub fn BitBlt(dst: HANDLE, x: i32, y: i32, w: i32, h: i32, src: HANDLE, sx: i32, sy: i32, rop: u32) -> i32;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HANDLE;
    pub fn SetTextColor(hdc: HANDLE, color: u32) -> u32;
    pub fn SetBkMode(hdc: HANDLE, mode: i32) -> i32;
    pub fn GetTextExtentPoint32W(hdc: HANDLE, text: *const u16, len: i32, size: *mut SIZE) -> i32;
    pub fn GdiFlush() -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GetModuleHandleW(name: *const u16) -> HANDLE;
    pub fn GetTickCount64() -> u64;
    pub fn Sleep(ms: u32);
    fn GetStdHandle(which: u32) -> HANDLE;
    fn AttachConsole(process: u32) -> i32;
    pub fn GetUserDefaultUILanguage() -> u16;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn K32GetProcessMemoryInfo(process: HANDLE, counters: *mut PROCESS_MEMORY_COUNTERS_EX, size: u32) -> i32;
    pub fn LoadLibraryExW(name: *const u16, file: HANDLE, flags: u32) -> HANDLE;
    pub fn GetProcAddress(module: HANDLE, name: *const u8) -> *const c_void;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> i32;
    pub fn SHQueryUserNotificationState(state: *mut i32) -> i32;
}

#[link(name = "shcore")]
extern "system" {
    pub fn GetDpiForMonitor(monitor: HANDLE, kind: u32, x: *mut u32, y: *mut u32) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(hwnd: HWND, attribute: u32, value: *const c_void, size: u32) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    pub fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> i32;
}

/// Lets the command-line options answer in the terminal they were typed in: a windowed program
/// has no console of its own. Output already sent to a file or a pipe is left alone.
pub fn attach_parent_console() {
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    // SAFETY: plain calls without pointers.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        if output == 0 || output == -1 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

pub fn now() -> u64 {
    // SAFETY: no arguments, no preconditions.
    unsafe { GetTickCount64() }
}

pub fn key_down(vk: u32) -> bool {
    // SAFETY: plain query.
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Private memory of this process, in bytes.
pub fn private_bytes() -> usize {
    // SAFETY: the struct is zeroed and carries its own size.
    unsafe {
        let mut counters: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb);
        counters.PrivateUsage
    }
}

/// Windows 11 or later (DWM rounds the corners of popups there).
pub fn windows_11() -> bool {
    // SAFETY: the struct is zeroed and carries its own size, as the call requires.
    unsafe {
        let mut info: OSVERSIONINFOW = std::mem::zeroed();
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        RtlGetVersion(&mut info) == 0 && info.dwBuildNumber >= 22000
    }
}

/// Struct sizes the system expects on x64; a wrong layout here would corrupt memory.
pub fn layout_errors() -> Vec<String> {
    use std::mem::size_of;
    let checks = [
        ("INPUT", size_of::<INPUT>(), 40),
        ("KBDLLHOOKSTRUCT", size_of::<KBDLLHOOKSTRUCT>(), 24),
        ("MSG", size_of::<MSG>(), 48),
        ("WNDCLASSEXW", size_of::<WNDCLASSEXW>(), 80),
        ("GUITHREADINFO", size_of::<GUITHREADINFO>(), 72),
        ("MONITORINFO", size_of::<MONITORINFO>(), 40),
        ("PAINTSTRUCT", size_of::<PAINTSTRUCT>(), 72),
        ("BITMAPINFOHEADER", size_of::<BITMAPINFOHEADER>(), 40),
        ("NOTIFYICONDATAW", size_of::<NOTIFYICONDATAW>(), 976),
        ("OSVERSIONINFOW", size_of::<OSVERSIONINFOW>(), 276),
        ("PROCESS_MEMORY_COUNTERS_EX", size_of::<PROCESS_MEMORY_COUNTERS_EX>(), 80),
    ];
    checks
        .iter()
        .filter(|(_, got, want)| got != want)
        .map(|(name, got, want)| format!("{name}: {got} bytes, expected {want}"))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn struct_layouts_match_the_system() {
        assert_eq!(super::layout_errors(), Vec::<String>::new());
    }
}
