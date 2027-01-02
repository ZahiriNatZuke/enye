//! Looks for a newer version of Enye and installs it when the person says so.
//!
//! Only this window does it: `enye.exe`, which sees the keyboard, has no network code. The request
//! is made by the `curl.exe` of Windows to fixed addresses on GitHub and carries nothing about the
//! computer. A download is used only if its signature, made with the key of the releases, is good
//! for that version and that file; the version in use is removed once the new one is in place.

use std::ffi::c_void;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use enye_core::sys::{self, wide};
use serde::{Deserialize, Serialize};

const LATEST: &str = "https://github.com/ZahiriNatZuke/enye/releases/latest/download/latest.json";
const DOWNLOADS: &str = "https://github.com/ZahiriNatZuke/enye/releases/download";
pub const RELEASES_PAGE: &str = "https://github.com/ZahiriNatZuke/enye/releases/latest";
/// Public half of the key of the releases (P-256, X and Y). The other half is a secret of the release job.
const PUBLIC_KEY: &str = include_str!("../release-key.pub");
const PROGRAMS: [&str; 2] = ["enye.exe", "enye-settings.exe"];
/// Folder of the download, next to the programs so that the swap is a rename.
const WORK_FOLDER: &str = ".enye-update";
/// Says that the folder above was made here: without it, it is somebody else's and stays.
const MARK: &str = "made-by-enye";
const OLD: &str = "old";
const MAX_MANIFEST: &str = "65536";
const MAX_ZIP: &str = "67108864";
/// Passed to the new window: the one that started it is about to end.
pub const UPDATED: &str = "--updated";

#[derive(Deserialize)]
struct Manifest {
    version: String,
    sha256: String,
    signature: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// The newer version, or nothing when this one is the latest.
    version: Option<String>,
}

/// `1.2.3` and nothing else: it becomes part of an address and of a file name.
fn version_of(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.').map(|part| {
        let plain = !part.is_empty() && part.len() <= 6 && part.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| part.parse::<u32>().ok()).flatten()
    });
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

fn newer(offered: &str, current: &str) -> bool {
    matches!((version_of(offered), version_of(current)), (Some(offered), Some(current)) if offered > current)
}

fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    let hex = hex.trim();
    if !hex.len().is_multiple_of(2) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

/// What is signed: the version goes with the file, so an old signed file cannot pass for a new one.
fn signed_text(version: &str, sha256: &str) -> String {
    format!("enye {version} {sha256}\n")
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(out: *mut *mut c_void, name: *const u16, provider: *const u16, flags: u32) -> i32;
    fn BCryptCloseAlgorithmProvider(algorithm: *mut c_void, flags: u32) -> i32;
    fn BCryptHash(
        algorithm: *mut c_void,
        secret: *const u8,
        secret_len: u32,
        input: *const u8,
        len: u32,
        out: *mut u8,
        out_len: u32,
    ) -> i32;
    fn BCryptImportKeyPair(
        algorithm: *mut c_void,
        import_key: *mut c_void,
        kind: *const u16,
        out: *mut *mut c_void,
        blob: *const u8,
        len: u32,
        flags: u32,
    ) -> i32;
    fn BCryptVerifySignature(
        key: *mut c_void,
        padding: *const c_void,
        hash: *const u8,
        hash_len: u32,
        signature: *const u8,
        len: u32,
        flags: u32,
    ) -> i32;
    fn BCryptDestroyKey(key: *mut c_void) -> i32;
}

/// An algorithm of Windows, closed when dropped.
struct Algorithm(*mut c_void);

impl Algorithm {
    fn open(name: &str) -> Option<Algorithm> {
        let mut handle = std::ptr::null_mut();
        // SAFETY: NUL-terminated name and an out value of ours.
        let status = unsafe { BCryptOpenAlgorithmProvider(&mut handle, wide(name).as_ptr(), std::ptr::null(), 0) };
        (status == 0).then(|| Algorithm(handle))
    }
}

impl Drop for Algorithm {
    fn drop(&mut self) {
        // SAFETY: opened by `open` and closed once.
        unsafe { BCryptCloseAlgorithmProvider(self.0, 0) };
    }
}

fn sha256(data: &[u8]) -> Option<[u8; 32]> {
    let algorithm = Algorithm::open("SHA256")?;
    let mut hash = [0u8; 32];
    let len = u32::try_from(data.len()).ok()?;
    // SAFETY: both buffers are ours and go with their lengths.
    let status = unsafe { BCryptHash(algorithm.0, std::ptr::null(), 0, data.as_ptr(), len, hash.as_mut_ptr(), 32) };
    (status == 0).then_some(hash)
}

/// Whether `signature` (r and s, in hexadecimal) is the one of `text` by the owner of `key`.
fn signed_by(key: &str, text: &str, signature: &str) -> Option<()> {
    const PUBLIC_P256: u32 = 0x3153_4345;
    let point = bytes_of(key).filter(|point| point.len() == 64)?;
    let signature = bytes_of(signature).filter(|signature| signature.len() == 64)?;
    let hash = sha256(text.as_bytes())?;
    let mut blob = Vec::with_capacity(72);
    blob.extend_from_slice(&PUBLIC_P256.to_le_bytes());
    blob.extend_from_slice(&32u32.to_le_bytes());
    blob.extend_from_slice(&point);
    let algorithm = Algorithm::open("ECDSA_P256")?;
    let mut handle = std::ptr::null_mut();
    // SAFETY: every buffer is ours and goes with its length; the key is destroyed once.
    unsafe {
        let kind = wide("ECCPUBLICBLOB");
        if BCryptImportKeyPair(
            algorithm.0,
            std::ptr::null_mut(),
            kind.as_ptr(),
            &mut handle,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        ) != 0
        {
            return None;
        }
        let status = BCryptVerifySignature(handle, std::ptr::null(), hash.as_ptr(), 32, signature.as_ptr(), 64, 0);
        BCryptDestroyKey(handle);
        (status == 0).then_some(())
    }
}

/// A program of Windows by its full path, with no console window.
fn system_tool(name: &str) -> Command {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(Path::new(&sys::windows_dir()).join("System32").join(name));
    command.creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null());
    command
}

/// Only HTTPS, also after a redirection, and nothing from a configuration file of `curl`.
fn curl(address: &str, limit: &str, seconds: &str) -> Command {
    let mut command = system_tool("curl.exe");
    command.args(["-q", "--fail", "--silent", "--location", "--max-redirs", "5", "--proto", "=https"]);
    command.args([
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "10",
        "--max-time",
        seconds,
        "--max-filesize",
        limit,
    ]);
    command.args(["--user-agent", "enye", address]);
    command
}

fn manifest() -> Result<Manifest, String> {
    let output = curl(LATEST, MAX_MANIFEST, "20").output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("network".to_string());
    }
    let manifest: Manifest = serde_json::from_slice(&output.stdout).map_err(|_| "manifest".to_string())?;
    version_of(&manifest.version).ok_or("manifest")?;
    signed_by(PUBLIC_KEY, &signed_text(&manifest.version, &manifest.sha256), &manifest.signature).ok_or("signature")?;
    Ok(manifest)
}

pub fn find() -> Result<Found, String> {
    let manifest = manifest()?;
    Ok(Found {
        version: newer(&manifest.version, env!("CARGO_PKG_VERSION")).then_some(manifest.version),
    })
}

fn folder() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.parent().map(Path::to_path_buf).ok_or_else(|| "folder".to_string())
}

/// Removes what an update leaves: the download and the programs it replaced.
fn clean(folder: &Path) -> bool {
    let work = folder.join(WORK_FOLDER);
    let mut done = !work.join(MARK).is_file() || fs::remove_dir_all(&work).is_ok();
    for name in PROGRAMS {
        let old = folder.join(name).with_extension(OLD);
        // Only what this program left: an `.old` next to a program that is missing is the way back.
        if old.exists() && folder.join(name).exists() {
            done = fs::remove_file(&old).is_ok() && done;
        }
    }
    done
}

/// Called when the window starts: the program it replaced may take a moment to end.
pub fn clean_up() {
    std::thread::spawn(|| {
        let Ok(folder) = folder() else { return };
        for _ in 0..40 {
            if clean(&folder) {
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

/// Puts the programs of `from` in `folder`. If one cannot be placed everything goes back.
fn swap(from: &Path, folder: &Path) -> Result<(), String> {
    let mut moved: Vec<&str> = Vec::new();
    let result = PROGRAMS.iter().try_for_each(|name| {
        let (program, old) = (folder.join(name), folder.join(name).with_extension(OLD));
        if program.exists() {
            let _ = fs::remove_file(&old);
            // A program that is running can be renamed, not replaced.
            fs::rename(&program, &old)?;
        }
        moved.push(name);
        fs::rename(from.join(name), &program)
    });
    if let Err(error) = result {
        for name in moved {
            let (program, old) = (folder.join(name), folder.join(name).with_extension(OLD));
            if old.exists() {
                let _ = fs::remove_file(&program);
                let _ = fs::rename(&old, &program);
            }
        }
        return Err(error.to_string());
    }
    Ok(())
}

/// Downloads, checks and installs the newest version, and starts it. This window has to end then.
pub fn install() -> Result<(), String> {
    let manifest = manifest()?;
    if !newer(&manifest.version, env!("CARGO_PKG_VERSION")) {
        return Err("manifest".to_string());
    }
    let folder = folder()?;
    let work = folder.join(WORK_FOLDER);
    clean(&folder);
    fs::create_dir(&work)
        .and_then(|()| fs::write(work.join(MARK), ""))
        .map_err(|_| "folder".to_string())?;
    let result = download(&manifest, &work).and_then(|programs| replace(&programs, &folder, &manifest.version));
    if result.is_err() {
        clean(&folder);
    }
    result
}

fn download(manifest: &Manifest, work: &Path) -> Result<PathBuf, String> {
    let version = &manifest.version;
    let zip = work.join("enye.zip");
    let address = format!("{DOWNLOADS}/v{version}/Enye-{version}-portable-x64.zip");
    let got = curl(&address, MAX_ZIP, "300")
        .arg("--output")
        .arg(&zip)
        .status()
        .map_err(|e| e.to_string())?;
    if !got.success() {
        return Err("network".to_string());
    }
    let hash = fs::read(&zip).ok().and_then(|data| sha256(&data)).ok_or("signature")?;
    if bytes_of(&manifest.sha256).as_deref() != Some(&hash[..]) {
        return Err("signature".to_string());
    }
    let unpacked = system_tool("tar.exe").arg("-xf").arg(&zip).arg("-C").arg(work).status();
    let programs = work.join("Enye");
    if !unpacked.is_ok_and(|status| status.success()) || !PROGRAMS.iter().all(|name| programs.join(name).is_file()) {
        return Err("package".to_string());
    }
    Ok(programs)
}

/// The list of installed programs of Windows shows the new version, if the installer put Enye there.
fn registered_version(version: &str) {
    const ENTRY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Enye";
    let listed = system_tool("reg.exe")
        .args(["query", ENTRY])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if listed.is_ok_and(|status| status.success()) {
        let _ = system_tool("reg.exe")
            .args(["add", ENTRY, "/v", "DisplayVersion", "/d", version, "/f"])
            .stdout(Stdio::null())
            .status();
    }
}

fn replace(programs: &Path, folder: &Path, version: &str) -> Result<(), String> {
    let agent = folder.join(PROGRAMS[0]);
    let running = sys::agent_exe_path();
    // Another copy, from another folder, is not this one's to close.
    let ours = !running.is_empty() && Path::new(&running.to_lowercase()) == Path::new(&agent.to_string_lossy().to_lowercase());
    if ours {
        sys::close_agent();
        let limit = Instant::now() + Duration::from_secs(5);
        while sys::agent_running() && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let result = swap(programs, folder);
    if ours {
        let _ = Command::new(&agent).spawn();
    }
    result?;
    registered_version(version);
    Command::new(folder.join(PROGRAMS[1]))
        .arg(UPDATED)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key made for this test only, and its signature of `signed_text("9.8.7", "ab")`.
    const KEY: &str =
        "6fd52c222a2e3c6cc5be1541170f7e29fe9ea6c78b954ec09c7fc4a91be67798f2b244d353075c72e0ef6e5b80b772074d8c497c356cff278d491ff3851d6f8c";
    const SIGNATURE: &str =
        "f1db164e74e185b45b92195b46bf85c9e6e2540669a8faa8eb08e6a583b0b95f6ce26eb103ef4216631d37ed2c63148af35774577baba78215d9f24bb8df703e";

    #[test]
    fn only_a_newer_plain_version_is_offered() {
        assert!(newer("0.4.1", "0.4.0") && newer("0.10.0", "0.9.9") && newer("1.0.0", "0.99.99"));
        assert!(!newer("0.4.0", "0.4.0") && !newer("0.3.9", "0.4.0"));
        for odd in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1..3",
            "+1.2.3",
            "1.2.3-beta",
            "1.2.3/../x",
            "99999999999.0.0",
        ] {
            assert!(version_of(odd).is_none(), "{odd}");
        }
    }

    #[test]
    fn a_signature_is_good_only_for_its_version_its_file_and_its_key() {
        assert!(signed_by(KEY, &signed_text("9.8.7", "ab"), SIGNATURE).is_some());
        assert!(signed_by(KEY, &signed_text("9.8.8", "ab"), SIGNATURE).is_none(), "another version");
        assert!(signed_by(KEY, &signed_text("9.8.7", "ac"), SIGNATURE).is_none(), "another file");
        assert!(
            signed_by(PUBLIC_KEY, &signed_text("9.8.7", "ab"), SIGNATURE).is_none(),
            "another key"
        );
        assert!(signed_by(KEY, &signed_text("9.8.7", "ab"), "").is_none(), "no signature");
        assert!(signed_by(KEY, &signed_text("9.8.7", "ab"), &"0".repeat(128)).is_none(), "zeros");
    }

    #[test]
    fn the_key_of_the_releases_is_a_key() {
        assert_eq!(bytes_of(PUBLIC_KEY).map(|key| key.len()), Some(64));
    }

    #[test]
    fn the_hash_is_sha_256() {
        let hash = sha256(b"abc").unwrap();
        assert_eq!(hash[..4], [0xba, 0x78, 0x16, 0xbf]);
    }

    fn place(name: &str) -> (PathBuf, PathBuf) {
        let folder = std::env::temp_dir().join(format!("enye-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let from = folder.join(WORK_FOLDER).join("Enye");
        fs::create_dir_all(&from).unwrap();
        for program in PROGRAMS {
            fs::write(folder.join(program), "before").unwrap();
            fs::write(from.join(program), "after").unwrap();
        }
        fs::write(folder.join(WORK_FOLDER).join(MARK), "").unwrap();
        fs::write(folder.join("config.json"), "mine").unwrap();
        (folder, from)
    }

    #[test]
    fn an_update_replaces_the_programs_and_leaves_nothing_behind() {
        let (folder, from) = place("whole");
        swap(&from, &folder).unwrap();
        assert!(clean(&folder));
        let mut left: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        left.sort();
        assert_eq!(left, ["config.json", "enye-settings.exe", "enye.exe"]);
        assert_eq!(fs::read_to_string(folder.join("enye.exe")).unwrap(), "after");
        assert_eq!(fs::read_to_string(folder.join("config.json")).unwrap(), "mine");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_folder_that_enye_did_not_make_is_left_alone() {
        let (folder, _) = place("foreign");
        fs::remove_file(folder.join(WORK_FOLDER).join(MARK)).unwrap();
        assert!(clean(&folder));
        assert!(folder.join(WORK_FOLDER).join("Enye").join("enye.exe").is_file());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn an_update_that_cannot_finish_puts_the_programs_back() {
        let (folder, from) = place("half");
        fs::remove_file(from.join(PROGRAMS[1])).unwrap();
        assert!(swap(&from, &folder).is_err());
        for program in PROGRAMS {
            assert_eq!(fs::read_to_string(folder.join(program)).unwrap(), "before", "{program}");
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
