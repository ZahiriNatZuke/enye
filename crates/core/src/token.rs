//! What Windows says about the rights of this process and of the desktop, and the few things Enye
//! does with the rights of the desktop instead of its own. Declared by hand, as the rest.
//!
//! The decisions are in `rights`; this module feeds them and answers against the process whenever
//! something cannot be read.

use std::ffi::c_void;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use crate::rights::{self, Desktop, Own, MEDIUM_INTEGRITY};
use crate::sys::{self, wide};

type Handle = isize;

const TOKEN_ASSIGN_PRIMARY: u32 = 0x0001;
const TOKEN_DUPLICATE: u32 = 0x0002;
const TOKEN_IMPERSONATE: u32 = 0x0004;
const TOKEN_QUERY: u32 = 0x0008;
const TOKEN_ADJUST_DEFAULT: u32 = 0x0080;
const TOKEN_ADJUST_SESSIONID: u32 = 0x0100;
// Classes of `GetTokenInformation`.
const TOKEN_USER: u32 = 1;
const TOKEN_SESSION_ID: u32 = 12;
const TOKEN_ELEVATION_TYPE: u32 = 18;
const TOKEN_ELEVATION: u32 = 20;
const TOKEN_INTEGRITY_LEVEL: u32 = 25;
const TOKEN_UI_ACCESS: u32 = 26;
const ELEVATION_TYPE_FULL: u32 = 2;
const SECURITY_IMPERSONATION: u32 = 2;
const TOKEN_KIND_PRIMARY: u32 = 1;
const TOKEN_KIND_IMPERSONATION: u32 = 2;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0800;
const HKEY_LOCAL_MACHINE: Handle = 0x8000_0002_u32 as i32 as isize;
const RRF_RT_REG_SZ: u32 = 0x2;
const RRF_RT_REG_DWORD: u32 = 0x10;

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: Handle, access: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(token: Handle, class: u32, info: *mut c_void, len: u32, needed: *mut u32) -> i32;
    fn DuplicateTokenEx(token: Handle, access: u32, attributes: *const c_void, level: u32, kind: u32, new: *mut Handle) -> i32;
    fn IsValidSid(sid: *const c_void) -> i32;
    fn GetLengthSid(sid: *const c_void) -> u32;
    fn LookupAccountSidW(
        system: *const u16,
        sid: *const c_void,
        name: *mut u16,
        name_len: *mut u32,
        domain: *mut u16,
        domain_len: *mut u32,
        kind: *mut u32,
    ) -> i32;
    fn ImpersonateLoggedOnUser(token: Handle) -> i32;
    fn RevertToSelf() -> i32;
    #[allow(clippy::too_many_arguments)]
    fn GetNamedSecurityInfoW(
        name: *const u16,
        kind: u32,
        information: u32,
        owner: *mut *mut c_void,
        group: *mut *mut c_void,
        list: *mut *mut c_void,
        audit: *mut *mut c_void,
        descriptor: *mut *mut c_void,
    ) -> u32;
    #[allow(clippy::too_many_arguments)]
    fn CreateProcessWithTokenW(
        token: Handle,
        logon: u32,
        application: *const u16,
        command_line: *mut u16,
        creation: u32,
        environment: *const c_void,
        directory: *const u16,
        startup: *const StartupInfo,
        information: *mut ProcessInformation,
    ) -> i32;
    fn RegGetValueW(key: Handle, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, len: *mut u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn GetCurrentProcessId() -> u32;
    fn ProcessIdToSessionId(process: u32, session: *mut u32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
    fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
    fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
    fn FreeLibrary(module: Handle) -> i32;
    fn GetFileType(file: Handle) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn GetShellWindow() -> Handle;
    fn GetWindowThreadProcessId(hwnd: Handle, pid: *mut u32) -> u32;
}

/// `STARTUPINFOW`: its size and the desktop are filled in.
#[repr(C)]
struct StartupInfo {
    size: u32,
    reserved: *mut u16,
    desktop: *mut u16,
    title: *mut u16,
    position_and_flags: [u32; 8],
    show: u16,
    reserved_size: u16,
    reserved_bytes: *mut u8,
    std_handles: [Handle; 3],
}

/// `PROCESS_INFORMATION`.
#[repr(C)]
struct ProcessInformation {
    process: Handle,
    thread: Handle,
    process_id: u32,
    thread_id: u32,
}

/// An access token, closed when dropped.
pub struct Token(Handle);

impl Drop for Token {
    fn drop(&mut self) {
        // SAFETY: the handle is owned by this value and closed once.
        unsafe { CloseHandle(self.0) };
    }
}

// SAFETY: a token handle is a number the kernel resolves; it is not tied to the thread that opened it.
unsafe impl Send for Token {}

impl Token {
    /// The token of this process.
    pub fn own() -> Option<Token> {
        let mut token: Handle = 0;
        // SAFETY: the pseudo-handle of the current process; the out handle is owned by the result.
        let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &mut token) };
        (opened != 0 && token != 0).then_some(Token(token))
    }

    /// The token of another process, to look at only.
    fn of_process(pid: u32) -> Option<Token> {
        // SAFETY: the process handle is closed here; the token handle is owned by the result.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process == 0 {
                return None;
            }
            let mut token: Handle = 0;
            let opened = OpenProcessToken(process, TOKEN_QUERY | TOKEN_DUPLICATE, &mut token);
            CloseHandle(process);
            (opened != 0 && token != 0).then_some(Token(token))
        }
    }

    /// A four-byte fact about the token.
    fn number(&self, class: u32) -> Option<u32> {
        let (mut value, mut needed) = (0u32, 0u32);
        // SAFETY: the out value is 4 bytes and its size is passed.
        let read = unsafe { GetTokenInformation(self.0, class, (&mut value as *mut u32).cast(), 4, &mut needed) };
        (read != 0 && needed == 4).then_some(value)
    }

    pub fn elevated(&self) -> Option<bool> {
        self.number(TOKEN_ELEVATION).map(|value| value != 0)
    }

    /// The elevation type is `Full`: the token has a normal twin.
    pub fn full(&self) -> Option<bool> {
        self.number(TOKEN_ELEVATION_TYPE).map(|value| value == ELEVATION_TYPE_FULL)
    }

    pub fn ui_access(&self) -> Option<bool> {
        self.number(TOKEN_UI_ACCESS).map(|value| value != 0)
    }

    pub fn session(&self) -> Option<u32> {
        self.number(TOKEN_SESSION_ID)
    }

    /// The bytes of the account or label a class of information starts with (`SID_AND_ATTRIBUTES`).
    fn sid(&self, class: u32) -> Option<Vec<u8>> {
        // Aligned for the pointer the structure starts with; far larger than any account.
        let mut buffer = [0u64; 40];
        let mut needed = 0u32;
        // SAFETY: the buffer's size in bytes is passed; the pointer read back points inside it and
        // is checked by Windows before its length is trusted.
        unsafe {
            if GetTokenInformation(
                self.0,
                class,
                buffer.as_mut_ptr().cast(),
                std::mem::size_of_val(&buffer) as u32,
                &mut needed,
            ) == 0
            {
                return None;
            }
            let sid = buffer[0] as *const c_void;
            let (start, end) = (buffer.as_ptr() as usize, buffer.as_ptr() as usize + std::mem::size_of_val(&buffer));
            if (sid as usize) < start || (sid as usize) >= end || IsValidSid(sid) == 0 {
                return None;
            }
            let length = GetLengthSid(sid) as usize;
            if sid as usize + length > end {
                return None;
            }
            Some(std::slice::from_raw_parts(sid.cast::<u8>(), length).to_vec())
        }
    }

    /// The account the token belongs to, as Windows stores it.
    pub fn account(&self) -> Option<Vec<u8>> {
        self.sid(TOKEN_USER)
    }

    /// The integrity level: the last number of the token's label.
    pub fn integrity(&self) -> Option<u32> {
        let label = self.sid(TOKEN_INTEGRITY_LEVEL)?;
        let last = label.len().checked_sub(4)?;
        (label.len() >= 12).then(|| u32::from_le_bytes([label[last], label[last + 1], label[last + 2], label[last + 3]]))
    }

    /// The account as a name and the computer or domain it is from, lower-cased.
    fn account_name(&self) -> Option<(String, String)> {
        let sid = self.account()?;
        let (mut name, mut domain) = ([0u16; 257], [0u16; 257]);
        let (mut name_len, mut domain_len, mut kind) = (name.len() as u32, domain.len() as u32, 0u32);
        // SAFETY: both buffers go with their lengths; the account bytes were validated when read.
        let found = unsafe {
            LookupAccountSidW(
                std::ptr::null(),
                sid.as_ptr().cast(),
                name.as_mut_ptr(),
                &mut name_len,
                domain.as_mut_ptr(),
                &mut domain_len,
                &mut kind,
            )
        };
        let text = |buffer: &[u16], length: u32| String::from_utf16_lossy(&buffer[..(length as usize).min(buffer.len())]).to_lowercase();
        (found != 0).then(|| (text(&name, name_len), text(&domain, domain_len)))
    }

    fn same_account(&self, other: &Token) -> Option<bool> {
        Some(self.account()? == other.account()?)
    }

    /// A copy of the token: one a new process can be started with, or one a thread can act as.
    fn copy(&self, for_a_process: bool) -> Option<Token> {
        let (access, kind) = if for_a_process {
            (
                TOKEN_ASSIGN_PRIMARY | TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT | TOKEN_ADJUST_SESSIONID,
                TOKEN_KIND_PRIMARY,
            )
        } else {
            (TOKEN_QUERY | TOKEN_IMPERSONATE, TOKEN_KIND_IMPERSONATION)
        };
        let mut copy: Handle = 0;
        // SAFETY: the out handle is owned by the result.
        let copied = unsafe { DuplicateTokenEx(self.0, access, std::ptr::null(), SECURITY_IMPERSONATION, kind, &mut copy) };
        (copied != 0 && copy != 0).then_some(Token(copy))
    }
}

/// The token of the program that draws the desktop (the Explorer), if there is one and it can be
/// looked at. The window is asked for again after its process is opened: a window that went away
/// in between, whose process number could by then be another program's, gives nothing.
fn desktop_token() -> Option<Token> {
    // SAFETY: plain queries; the out value is a local.
    unsafe {
        let shell = GetShellWindow();
        let mut pid = 0u32;
        if shell == 0 || GetWindowThreadProcessId(shell, &mut pid) == 0 || pid == 0 {
            return None;
        }
        let token = Token::of_process(pid)?;
        let mut again = 0u32;
        (GetShellWindow() == shell && GetWindowThreadProcessId(shell, &mut again) != 0 && again == pid).then_some(token)
    }
}

fn own_session() -> Option<u32> {
    let mut session = 0u32;
    // SAFETY: the out value is a local.
    (unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) } != 0).then_some(session)
}

/// The name and the computer or domain of the account that owns this session, lower-cased, asked
/// of the terminal services library. It is loaded for this one question and let go: a normal Enye
/// with an Explorer running never needs it.
fn session_account_name() -> Option<(String, String)> {
    const WTS_CURRENT_SESSION: u32 = 0xFFFF_FFFF;
    const WTS_USER_NAME: u32 = 5;
    const WTS_DOMAIN_NAME: u32 = 7;
    type Query = unsafe extern "system" fn(Handle, u32, u32, *mut *mut u16, *mut u32) -> i32;
    type Free = unsafe extern "system" fn(*mut c_void);
    // SAFETY: the library is loaded from the system folder only and freed here; the two functions
    // are looked up by their documented names and called with their documented signatures; every
    // string returned is copied before it is freed, within the length Windows reports.
    unsafe {
        let library = LoadLibraryExW(wide("wtsapi32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library == 0 {
            return None;
        }
        let (query, free) = (
            GetProcAddress(library, c"WTSQuerySessionInformationW".as_ptr().cast()),
            GetProcAddress(library, c"WTSFreeMemory".as_ptr().cast()),
        );
        let mut answer = None;
        if !query.is_null() && !free.is_null() {
            let (query, free) = (
                std::mem::transmute::<*const c_void, Query>(query),
                std::mem::transmute::<*const c_void, Free>(free),
            );
            let read = |class: u32| {
                let (mut text, mut bytes) = (std::ptr::null_mut::<u16>(), 0u32);
                if query(0, WTS_CURRENT_SESSION, class, &mut text, &mut bytes) == 0 || text.is_null() {
                    return None;
                }
                let units = std::slice::from_raw_parts(text, bytes as usize / 2);
                let value = String::from_utf16_lossy(units.split(|unit| *unit == 0).next().unwrap_or_default()).to_lowercase();
                free(text.cast());
                Some(value)
            };
            answer = match (read(WTS_USER_NAME), read(WTS_DOMAIN_NAME)) {
                (Some(name), Some(domain)) if !name.is_empty() => Some((name, domain)),
                _ => None,
            };
        }
        FreeLibrary(library);
        answer
    }
}

/// User Account Control is off for the whole computer (`EnableLUA` is 0): nobody has a split
/// token. Only an administrator can change it. The slider at "never notify" is not this.
fn uac_off() -> Option<bool> {
    let (mut value, mut size) = (0u32, 4u32);
    // SAFETY: the out value is 4 bytes and its size is passed; the names are NUL-terminated.
    let read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System").as_ptr(),
            wide("EnableLUA").as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        )
    };
    (read == 0).then_some(value == 0)
}

/// The facts behind the answer, for the self-test and the diagnostics.
#[derive(Clone, Copy, Debug)]
pub struct Facts {
    pub own: Own,
    pub uac_off: Option<bool>,
    pub desktop: Option<Desktop>,
}

pub fn facts() -> Facts {
    let own = Token::own();
    let desktop = desktop_token();
    // The account of the session is the Explorer's when there is one; without it, the name the
    // session is registered under.
    let session_account = own.as_ref().and_then(|own| match &desktop {
        Some(desktop) => own.same_account(desktop),
        None => Some(own.account_name()? == session_account_name()?),
    });
    let fact = |read: fn(&Token) -> Option<bool>| own.as_ref().and_then(read);
    Facts {
        own: Own {
            elevated: fact(Token::elevated),
            full: fact(Token::full),
            integrity: own.as_ref().and_then(Token::integrity),
            ui_access: fact(Token::ui_access),
            session_account,
        },
        uac_off: uac_off(),
        desktop: desktop.as_ref().and_then(|desktop| {
            Some(Desktop {
                same_account: own.as_ref()?.same_account(desktop)?,
                elevated: desktop.elevated()?,
                integrity: desktop.integrity()?,
            })
        }),
    }
}

/// Whether this process has more rights than the programs of the desktop it serves. Asked of
/// Windows once; whatever cannot be read counts as "yes". See `rights::boundary`.
pub fn boundary() -> bool {
    static ANSWER: OnceLock<bool> = OnceLock::new();
    *ANSWER.get_or_init(|| {
        let facts = facts();
        rights::boundary(&facts.own, facts.uac_off, facts.desktop.as_ref())
    })
}

/// The token of the desktop, when it is one Enye can step down to: of the same account as this
/// process, not elevated, of medium integrity or lower, without UI access and of this session.
pub fn desktop_rights() -> Option<Token> {
    let (own, desktop) = (Token::own()?, desktop_token()?);
    let fits = own.same_account(&desktop)?
        && !desktop.elevated()?
        && desktop.integrity()? <= MEDIUM_INTEGRITY
        && !desktop.ui_access()?
        && desktop.session()? == own_session()?;
    fits.then_some(desktop)
}

/// Whether another process runs with an elevated token. `None` when it cannot be looked at.
pub fn process_elevated(pid: u32) -> Option<bool> {
    Token::of_process(pid)?.elevated()
}

/// Whether the agent that is running really has administrator rights, whatever its window says
/// about itself; `None` when no agent runs. A title is text any program can write, so this asks
/// Windows: the token of that process when it can be read, and otherwise whether its window
/// refuses a message from here, which only a program with more rights than this one does.
pub fn agent_elevated() -> Option<bool> {
    let (hwnd, pid) = crate::sys::agent_window();
    (pid != 0).then(|| window_elevated(hwnd, pid))
}

/// The same for a window and the process it belongs to, as one look found them.
pub fn window_elevated(hwnd: isize, pid: u32) -> bool {
    process_elevated(pid).unwrap_or_else(|| crate::sys::window_refuses_messages(hwnd))
}

/// The Program Files folders, as the computer records them where only an administrator can write,
/// never as an environment variable says. With links resolved.
pub fn protected_roots() -> Vec<String> {
    let mut roots = Vec::new();
    for value in ["ProgramFilesDir", "ProgramFilesDir (x86)", "ProgramW6432Dir"] {
        let mut text = [0u16; 520];
        let mut size = std::mem::size_of_val(&text) as u32;
        // SAFETY: the buffer's size in bytes is passed; the names are NUL-terminated.
        let read = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                wide(r"SOFTWARE\Microsoft\Windows\CurrentVersion").as_ptr(),
                wide(value).as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                text.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if read != 0 {
            continue;
        }
        let folder = String::from_utf16_lossy(text.split(|unit| *unit == 0).next().unwrap_or_default());
        if let Ok(real) = std::fs::canonicalize(&folder) {
            let real = real.display().to_string();
            if !roots.contains(&real) {
                roots.push(real);
            }
        }
    }
    roots
}

/// Whether only administrators, SYSTEM and TrustedInstaller can change that file or folder.
/// False when its owner and permissions cannot be read.
fn only_administrators_change(path: &str) -> bool {
    const SE_FILE_OBJECT: u32 = 1;
    const OWNER_AND_LIST: u32 = 0x1 | 0x4;
    let (mut owner, mut list, mut descriptor) = (
        std::ptr::null_mut::<c_void>(),
        std::ptr::null_mut::<c_void>(),
        std::ptr::null_mut::<c_void>(),
    );
    // SAFETY: the name is NUL-terminated; the owner and the list point into the descriptor, which
    // is freed here after both were copied; their sizes come from Windows (the account) and from
    // the list's own header, which `rights::read_list` checks again against the bytes it is given.
    unsafe {
        if GetNamedSecurityInfoW(
            wide(path).as_ptr(),
            SE_FILE_OBJECT,
            OWNER_AND_LIST,
            &mut owner,
            std::ptr::null_mut(),
            &mut list,
            std::ptr::null_mut(),
            &mut descriptor,
        ) != 0
        {
            return false;
        }
        let owner_bytes = (!owner.is_null() && IsValidSid(owner) != 0)
            .then(|| std::slice::from_raw_parts(owner.cast::<u8>(), GetLengthSid(owner) as usize).to_vec());
        let list_bytes = (!list.is_null()).then(|| {
            let size = usize::from(list.cast::<u8>().add(2).cast::<u16>().read_unaligned());
            std::slice::from_raw_parts(list.cast::<u8>(), size).to_vec()
        });
        LocalFree(descriptor);
        let Some(owner) = owner_bytes else {
            return false;
        };
        match list_bytes {
            // No list at all lets everybody in.
            None => rights::only_administrators_change(&owner, None),
            // A list that cannot be understood is refused.
            Some(bytes) => rights::read_list(&bytes).is_some_and(|entries| rights::only_administrators_change(&owner, Some(&entries))),
        }
    }
}

/// Why a program file is not in a place where it may run with a boundary.
#[derive(Debug, PartialEq, Eq)]
pub enum Unprotected {
    /// Its real path could not be worked out.
    Unknown,
    /// It is not below a Program Files folder.
    Elsewhere,
    /// It is, but somebody who is not an administrator can change this file or folder.
    Changeable(String),
}

/// Whether a program file is where it may run with a boundary: below a Program Files folder, by
/// its real path, with the file and every folder up to that root changeable by administrators only.
pub fn protected(program: &Path) -> Result<(), Unprotected> {
    // Said from the text alone, before anything is opened: a path on another computer, or on a
    // drive that is not a disk of this one, is never looked at with these rights.
    let text = crate::sys::plain_path(program.to_path_buf()).to_string_lossy().into_owned();
    if !crate::sys::on_fixed_drive(&text) {
        return Err(Unprotected::Elsewhere);
    }
    let real = std::fs::canonicalize(program)
        .map_err(|_| Unprotected::Unknown)?
        .display()
        .to_string();
    let roots = protected_roots();
    let root = rights::root_of(&real, &roots).ok_or(Unprotected::Elsewhere)?;
    match rights::chain_to_root(&real, root)
        .into_iter()
        .find(|step| !only_administrators_change(step))
    {
        Some(step) => Err(Unprotected::Changeable(step)),
        None => Ok(()),
    }
}

/// While this lives, the thread acts with the rights of a token instead of the process's own.
/// If those rights cannot be given back, the process ends: it must never go on half changed.
struct Acting;

impl Acting {
    fn with(token: &Token) -> Option<Acting> {
        let copy = token.copy(false)?;
        // SAFETY: a token made for a thread to act as; undone in `drop`.
        (unsafe { ImpersonateLoggedOnUser(copy.0) } != 0).then_some(Acting)
    }
}

impl Drop for Acting {
    fn drop(&mut self) {
        // SAFETY: plain call that ends what `with` started on this thread.
        if unsafe { RevertToSelf() } == 0 {
            std::process::abort();
        }
    }
}

/// A read is in progress, or was left waiting for a file that never answered.
static READING: AtomicBool = AtomicBool::new(false);

/// Reads a file with the rights of `token`, not with the process's own: what it can read is what
/// the owner of that token can read, whatever the path is and wherever a link in it leads.
///
/// The path is taken as given and must be on a disk that stays in this computer. Acting as the
/// token, the file is opened, checked to be a file on disk, and read up to `max` bytes; nothing
/// else happens meanwhile. All of it on a thread of its own, waited for up to `limit`: a file that
/// never answers leaves that thread behind and is not asked again until it comes back.
pub fn read_as(token: Token, path: PathBuf, max: u64, limit: Duration) -> io::Result<Vec<u8>> {
    if !sys::on_fixed_drive(&path.display().to_string()) {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "not on a fixed local disk"));
    }
    if READING.swap(true, Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::WouldBlock, "an earlier read has not come back"));
    }
    let (result, answer) = std::sync::mpsc::channel();
    let reader = std::thread::Builder::new().name("read".to_string()).spawn(move || {
        let read = (|| {
            let _acting = Acting::with(&token).ok_or_else(|| io::Error::other("the rights of the desktop could not be taken"))?;
            read_disk_file(&path, max)
        })();
        READING.store(false, Ordering::Relaxed);
        let _ = result.send(read);
    });
    if reader.is_err() {
        READING.store(false, Ordering::Relaxed);
        return Err(io::Error::other("no thread to read on"));
    }
    answer
        .recv_timeout(limit)
        .unwrap_or_else(|_| Err(io::Error::new(io::ErrorKind::TimedOut, "the file did not answer in time")))
}

/// Opens a path, makes sure it is a file on disk (not a pipe, a device or a console) and reads it
/// whole, refusing one larger than `max`.
pub fn read_disk_file(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    use std::io::Read;
    use std::os::windows::io::AsRawHandle;
    const FILE_TYPE_DISK: u32 = 1;
    let file = std::fs::File::open(path)?;
    // SAFETY: the handle belongs to `file`, which outlives the call.
    if unsafe { GetFileType(file.as_raw_handle() as Handle) } != FILE_TYPE_DISK {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "not a file on disk"));
    }
    if file.metadata()?.len() > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file too big"));
    }
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file too big"));
    }
    Ok(bytes)
}

/// The token of this process, for the self-test: acting as it changes nothing, and lets the whole
/// path of `read_as` run where the desktop has the same rights as the test.
pub fn own_rights() -> Option<Token> {
    Token::own()
}

/// Starts a program with the rights of the desktop, not with those of this process. It is how a
/// restricted Enye starts its settings window: nothing it starts may carry its rights or what is
/// in its environment.
///
/// The new process gets the token of the desktop (`desktop_rights`), an environment built for
/// that token, the folder of the program as working folder and the default desktop. Returns the
/// id of the new process, or `None` when any of it could not be done: the caller then starts
/// nothing.
pub fn spawn_with_desktop_rights(program: &Path, arguments: &[String]) -> Option<u32> {
    const CREATE_UNICODE_ENVIRONMENT: u32 = 0x0400;
    type Create = unsafe extern "system" fn(*mut *mut c_void, Handle, i32) -> i32;
    type Destroy = unsafe extern "system" fn(*mut c_void) -> i32;
    // The program's path in quotes, then each argument in quotes. Enye's own arguments carry no quotes.
    if arguments.iter().any(|argument| argument.contains('"')) {
        return None;
    }
    let mut line = format!("\"{}\"", program.display());
    for argument in arguments {
        line.push_str(&format!(" \"{argument}\""));
    }
    let folder = program.parent()?.display().to_string();
    let (application, mut line, folder, mut desktop) = (
        wide(&program.display().to_string()),
        wide(&line),
        wide(&folder),
        wide("winsta0\\default"),
    );
    let token = desktop_rights()?.copy(true)?;
    // SAFETY: the library comes from the system folder only and is freed here; its two functions
    // are looked up by their documented names and called with their documented signatures; the
    // structures are zeroed and carry their size; the strings are NUL-terminated and outlive the
    // call; the environment block is destroyed after the call; the two handles of the new process
    // are closed.
    unsafe {
        let library = LoadLibraryExW(wide("userenv.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library == 0 {
            return None;
        }
        let (create, destroy) = (
            GetProcAddress(library, c"CreateEnvironmentBlock".as_ptr().cast()),
            GetProcAddress(library, c"DestroyEnvironmentBlock".as_ptr().cast()),
        );
        let mut started = None;
        if !create.is_null() && !destroy.is_null() {
            let (create, destroy) = (
                std::mem::transmute::<*const c_void, Create>(create),
                std::mem::transmute::<*const c_void, Destroy>(destroy),
            );
            let mut environment = std::ptr::null_mut::<c_void>();
            // Built for the token, with nothing of this process's own environment in it.
            if create(&mut environment, token.0, 0) != 0 && !environment.is_null() {
                let startup = StartupInfo {
                    size: std::mem::size_of::<StartupInfo>() as u32,
                    desktop: desktop.as_mut_ptr(),
                    ..std::mem::zeroed()
                };
                let mut information: ProcessInformation = std::mem::zeroed();
                if CreateProcessWithTokenW(
                    token.0,
                    0,
                    application.as_ptr(),
                    line.as_mut_ptr(),
                    CREATE_UNICODE_ENVIRONMENT,
                    environment,
                    folder.as_ptr(),
                    &startup,
                    &mut information,
                ) != 0
                {
                    CloseHandle(information.thread);
                    CloseHandle(information.process);
                    started = Some(information.process_id);
                }
                destroy(environment);
            }
        }
        FreeLibrary(library);
        started
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structures_have_the_size_windows_expects() {
        assert_eq!(std::mem::size_of::<StartupInfo>(), 104);
        assert_eq!(std::mem::offset_of!(StartupInfo, desktop), 16);
        assert_eq!(std::mem::offset_of!(StartupInfo, show), 64);
        assert_eq!(std::mem::offset_of!(StartupInfo, reserved_bytes), 72);
        assert_eq!(std::mem::offset_of!(StartupInfo, std_handles), 80);
        assert_eq!(std::mem::size_of::<ProcessInformation>(), 24);
    }

    #[test]
    fn the_token_of_this_process_can_be_read() {
        let own = Token::own().unwrap();
        assert!(own.elevated().is_some() && own.full().is_some() && own.ui_access().is_some() && own.session().is_some());
        let integrity = own.integrity().unwrap();
        assert!((0x1000..=0x4000).contains(&integrity), "{integrity:#x}");
        let account = own.account().unwrap();
        assert!(account.len() >= 12 && account[0] == 1, "an account as Windows stores it");
        assert_eq!(own.same_account(&Token::own().unwrap()), Some(true));
        let (name, _) = own.account_name().unwrap();
        assert!(!name.is_empty());
        assert_eq!(own.session(), own_session());
    }

    #[test]
    fn a_test_run_has_no_boundary_and_the_facts_say_why() {
        // Tests run as a normal program, or as an administrator where User Account Control is off.
        let facts = facts();
        assert!(!rights::boundary(&facts.own, facts.uac_off, facts.desktop.as_ref()), "{facts:?}");
    }

    #[test]
    fn program_files_is_protected_and_the_temporary_folder_is_not() {
        let roots = protected_roots();
        assert!(!roots.is_empty());
        for root in &roots {
            assert!(only_administrators_change(root), "{root}");
        }
        let scratch = std::env::temp_dir().join(format!("enye-test-protected-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let file = scratch.join("program.exe");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(protected(&file), Err(Unprotected::Elsewhere));
        assert!(
            !only_administrators_change(&file.display().to_string()),
            "a file its owner can change"
        );
        assert_eq!(protected(&scratch.join("missing.exe")), Err(Unprotected::Unknown));
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn a_path_on_another_computer_is_refused_without_opening_it() {
        for path in [
            r"\\server\share\enye.exe",
            r"\\?\UNC\server\share\enye.exe",
            "enye.exe",
            r"\\.\pipe\x",
        ] {
            assert!(matches!(protected(Path::new(path)), Err(Unprotected::Elsewhere)), "{path}");
        }
    }

    #[test]
    fn a_file_is_read_with_the_rights_of_a_token_and_only_if_it_is_a_file_on_disk() {
        let scratch = std::env::temp_dir().join(format!("enye-test-read-as-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let file = scratch.join("settings.json");
        std::fs::write(&file, "{}").unwrap();
        let limit = Duration::from_secs(5);
        assert_eq!(read_as(own_rights().unwrap(), file.clone(), 100, limit).unwrap(), b"{}");
        assert_eq!(
            read_as(own_rights().unwrap(), file.clone(), 1, limit).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            read_as(own_rights().unwrap(), scratch.join("missing.json"), 100, limit)
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        let share = PathBuf::from(r"\\127.0.0.1\share\settings.json");
        assert_eq!(
            read_as(own_rights().unwrap(), share, 100, limit).unwrap_err().kind(),
            io::ErrorKind::Unsupported,
            "never opened"
        );
        assert_eq!(
            read_disk_file(Path::new("NUL"), 100).unwrap_err().kind(),
            io::ErrorKind::Unsupported,
            "a device"
        );
        assert!(read_disk_file(&scratch, 100).is_err(), "a folder is not a file");
        std::fs::remove_dir_all(&scratch).unwrap();
    }
}
