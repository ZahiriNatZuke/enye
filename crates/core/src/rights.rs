//! The decisions behind running as administrator, with no Windows call in them.
//!
//! "Boundary" means: this process has more rights than the programs of the desktop it serves.
//! With a boundary Enye is restricted: everything a program with fewer rights controls is taken
//! away as an input, and nothing Enye does can reach where that program could not.
//! `token` gathers the facts from Windows; this module only decides, and decides against the
//! process whenever a fact is missing.

/// Integrity level of a normal program of the desktop (`SECURITY_MANDATORY_MEDIUM_RID`).
pub const MEDIUM_INTEGRITY: u32 = 0x2000;

/// What Windows says about the token of this process. `None` is "could not be read".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Own {
    pub elevated: Option<bool>,
    /// The elevation type is `Full`: a token that has a normal twin, so a boundary by definition.
    pub full: Option<bool>,
    pub integrity: Option<u32>,
    pub ui_access: Option<bool>,
    /// The account of the token is the account that owns the session.
    pub session_account: Option<bool>,
}

/// The program that draws the desktop (the Explorer), as compared with this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Desktop {
    pub same_account: bool,
    pub elevated: bool,
    pub integrity: u32,
}

/// Whether this process has more rights than the desktop it serves.
///
/// `uac_off` is the machine-wide setting (`EnableLUA` is 0): with it nobody has a split token.
/// `desktop` is `None` when there is no such program or it could not be looked at.
pub fn boundary(own: &Own, uac_off: Option<bool>, desktop: Option<&Desktop>) -> bool {
    let (Some(elevated), Some(full), Some(integrity), Some(ui_access), Some(session_account)) =
        (own.elevated, own.full, own.integrity, own.ui_access, own.session_account)
    else {
        return true;
    };
    if full || ui_access || !session_account {
        return true;
    }
    if !elevated && integrity <= MEDIUM_INTEGRITY {
        return false;
    }
    if uac_off == Some(true) {
        return false;
    }
    match desktop {
        Some(desktop) => !(desktop.same_account && desktop.elevated && desktop.integrity >= integrity),
        None => true,
    }
}

/// The components of a path, lower-cased, without the `\\?\` prefix and without empty parts.
fn components(path: &str) -> Vec<String> {
    let path = path.replace('/', "\\");
    let path = path.strip_prefix("\\\\?\\").unwrap_or(&path);
    path.split('\\').filter(|part| !part.is_empty()).map(str::to_lowercase).collect()
}

/// Whether `path` is strictly below `root`, component by component: `C:\Program Files Evil` is not
/// below `C:\Program Files`.
pub fn below(path: &str, root: &str) -> bool {
    let (path, root) = (components(path), components(root));
    !root.is_empty() && path.len() > root.len() && path[..root.len()] == root[..]
}

/// The protected root `path` is below, if any.
pub fn root_of<'a>(path: &str, roots: &'a [String]) -> Option<&'a str> {
    roots.iter().map(String::as_str).find(|root| below(path, root))
}

/// The file and every folder from it up to `root`, root included, nearest first. Empty when the
/// path is not below the root.
pub fn chain_to_root(path: &str, root: &str) -> Vec<String> {
    if !below(path, root) {
        return Vec::new();
    }
    let depth = components(root).len();
    let mut chain = Vec::new();
    let mut current = std::path::PathBuf::from(path);
    loop {
        let text = current.display().to_string();
        let parts = components(&text).len();
        if parts < depth {
            break;
        }
        chain.push(text);
        if parts == depth || !current.pop() {
            break;
        }
    }
    chain
}

// Rights that let their holder change a file or a folder, or take it over.
const FILE_WRITE_DATA: u32 = 0x0002;
const FILE_APPEND_DATA: u32 = 0x0004;
const FILE_WRITE_EA: u32 = 0x0010;
const FILE_DELETE_CHILD: u32 = 0x0040;
const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
const DELETE: u32 = 0x0001_0000;
const WRITE_DAC: u32 = 0x0004_0000;
const WRITE_OWNER: u32 = 0x0008_0000;
const GENERIC_ALL: u32 = 0x1000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const CHANGES: u32 = FILE_WRITE_DATA
    | FILE_APPEND_DATA
    | FILE_WRITE_EA
    | FILE_DELETE_CHILD
    | FILE_WRITE_ATTRIBUTES
    | DELETE
    | WRITE_DAC
    | WRITE_OWNER
    | GENERIC_ALL
    | GENERIC_WRITE;

const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
const ACCESS_DENIED_ACE_TYPE: u8 = 1;
const INHERIT_ONLY_ACE: u8 = 0x08;

/// One entry of a permission list, as far as the decision needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub mask: u32,
    /// It applies to what is created below, not to the object itself.
    pub inherit_only: bool,
    /// The account or group it is for, as Windows stores it.
    pub sid: Vec<u8>,
}

/// Administrators, SYSTEM and TrustedInstaller: those who can change a protected folder anyway.
pub fn trusted(sid: &[u8]) -> bool {
    const SYSTEM: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
    const ADMINISTRATORS: [u8; 16] = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0x20, 0x02, 0, 0];
    let mut trusted_installer = vec![1u8, 6, 0, 0, 0, 0, 0, 5];
    for part in [80u32, 956_008_885, 3_418_522_649, 1_831_038_044, 1_853_292_631, 2_271_478_464] {
        trusted_installer.extend(part.to_le_bytes());
    }
    sid == SYSTEM || sid == ADMINISTRATORS || sid == trusted_installer.as_slice()
}

/// Reads a permission list (`ACL`) from its bytes. `None` when it is not one this code
/// understands: an entry of a kind other than plain "allow" and "deny", or a size that does not
/// add up. Entries that deny are left out: the decision counts only what is granted.
pub fn read_list(bytes: &[u8]) -> Option<Vec<Entry>> {
    let u16_at = |at: usize| Some(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
    let (size, count) = (usize::from(u16_at(2)?), u16_at(4)?);
    if size < 8 || size > bytes.len() {
        return None;
    }
    let mut entries = Vec::new();
    let mut at = 8;
    for _ in 0..count {
        let (kind, flags, length) = (*bytes.get(at)?, *bytes.get(at + 1)?, usize::from(u16_at(at + 2)?));
        // Header, mask and the smallest account there is: 4 + 4 + 8 bytes.
        if length < 16 || at + length > size {
            return None;
        }
        let mask = u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?);
        let sid = bytes.get(at + 8..at + length)?;
        let sid_length = 8 + 4 * usize::from(*sid.get(1)?);
        match kind {
            ACCESS_ALLOWED_ACE_TYPE => entries.push(Entry {
                mask,
                inherit_only: flags & INHERIT_ONLY_ACE != 0,
                sid: sid.get(..sid_length)?.to_vec(),
            }),
            ACCESS_DENIED_ACE_TYPE => {}
            _ => return None,
        }
        at += length;
    }
    Some(entries)
}

/// Whether a file or a folder can be changed only by administrators, SYSTEM and TrustedInstaller:
/// its owner is one of them, and no entry gives anybody else a right to write, delete, or change
/// permissions or owner. `list` is `None` when the object has no list, which lets everybody in.
pub fn only_administrators_change(owner: &[u8], list: Option<&[Entry]>) -> bool {
    let Some(list) = list else {
        return false;
    };
    trusted(owner)
        && list
            .iter()
            .all(|entry| entry.inherit_only || entry.mask & CHANGES == 0 || trusted(&entry.sid))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIGH: u32 = 0x3000;

    fn own(elevated: bool, full: bool, integrity: u32) -> Own {
        Own {
            elevated: Some(elevated),
            full: Some(full),
            integrity: Some(integrity),
            ui_access: Some(false),
            session_account: Some(true),
        }
    }

    fn desktop(same_account: bool, elevated: bool, integrity: u32) -> Desktop {
        Desktop {
            same_account,
            elevated,
            integrity,
        }
    }

    #[test]
    fn a_normal_program_has_no_boundary_with_or_without_a_desktop_program() {
        let normal = own(false, false, MEDIUM_INTEGRITY);
        assert!(!boundary(&normal, Some(false), Some(&desktop(true, false, MEDIUM_INTEGRITY))));
        assert!(!boundary(&normal, Some(false), None), "the Explorer is not running");
        assert!(!boundary(&normal, None, None), "the machine setting could not be read");
        assert!(
            !boundary(&own(false, false, 0x1000), Some(false), None),
            "a sandboxed copy has fewer rights, not more"
        );
    }

    #[test]
    fn elevated_by_the_prompt_is_always_a_boundary() {
        let elevated = own(true, true, HIGH);
        assert!(boundary(&elevated, Some(false), Some(&desktop(true, false, MEDIUM_INTEGRITY))));
        assert!(boundary(&elevated, Some(false), None));
        // An Explorer that was itself started elevated does not take the normal programs away.
        assert!(boundary(&elevated, Some(false), Some(&desktop(true, true, HIGH))));
        // The setting was changed and the computer not restarted: the token is still split.
        assert!(boundary(&elevated, Some(true), Some(&desktop(true, true, HIGH))));
    }

    #[test]
    fn with_user_account_control_off_or_at_the_administrators_own_desktop_there_is_none() {
        let administrator = own(true, false, HIGH);
        assert!(
            !boundary(&administrator, Some(true), None),
            "machine-wide setting, no Explorer needed"
        );
        assert!(
            !boundary(&administrator, Some(false), Some(&desktop(true, true, HIGH))),
            "built-in Administrator at their desktop"
        );
        assert!(boundary(&administrator, Some(false), None), "elevated and nothing to compare with");
        assert!(boundary(&administrator, None, None));
    }

    #[test]
    fn another_account_is_a_boundary_elevated_or_not() {
        let mut other = own(true, false, HIGH);
        other.session_account = Some(false);
        assert!(
            boundary(&other, Some(true), Some(&desktop(false, false, MEDIUM_INTEGRITY))),
            "SYSTEM, or another administrator"
        );
        let mut other = own(false, false, MEDIUM_INTEGRITY);
        other.session_account = Some(false);
        assert!(boundary(&other, Some(false), None), "run as another user without elevation");
        // The Explorer of another account is nothing to compare with.
        assert!(boundary(&own(true, false, HIGH), Some(false), Some(&desktop(false, true, HIGH))));
    }

    #[test]
    fn rights_that_are_not_called_elevation_count_too() {
        let mut access = own(false, false, MEDIUM_INTEGRITY);
        access.ui_access = Some(true);
        assert!(boundary(&access, Some(true), None), "UI access");
        let high = own(false, false, HIGH);
        assert!(
            boundary(&high, Some(false), Some(&desktop(true, false, MEDIUM_INTEGRITY))),
            "high integrity without elevation"
        );
        assert!(
            boundary(&own(true, false, 0x4000), Some(false), Some(&desktop(true, true, HIGH))),
            "more integrity than the desktop"
        );
    }

    #[test]
    fn what_cannot_be_read_counts_as_a_boundary() {
        let normal = own(false, false, MEDIUM_INTEGRITY);
        for broken in [
            Own { elevated: None, ..normal },
            Own { full: None, ..normal },
            Own { integrity: None, ..normal },
            Own { ui_access: None, ..normal },
            Own {
                session_account: None,
                ..normal
            },
            Own::default(),
        ] {
            assert!(boundary(&broken, Some(true), Some(&desktop(true, true, HIGH))), "{broken:?}");
        }
    }

    #[test]
    fn below_compares_whole_components() {
        let root = r"C:\Program Files";
        assert!(below(r"C:\Program Files\Enye\enye.exe", root));
        assert!(below(r"\\?\c:\program files\ENYE\enye.exe", root), "prefix and case");
        assert!(below(r"C:/Program Files/Enye/deep/er/enye.exe", root));
        assert!(!below(r"C:\Program Files Evil\enye.exe", root), "a sibling that starts the same");
        assert!(!below(r"C:\Program Files", root), "the root itself is not below it");
        assert!(!below(r"D:\Program Files\Enye\enye.exe", root));
        assert!(!below(r"C:\Elsewhere\Program Files\Enye\enye.exe", root));
        assert!(!below(r"C:\anything", ""), "no root");
        let roots = [r"C:\Program Files".to_string(), r"C:\Program Files (x86)".to_string()];
        assert_eq!(
            root_of(r"C:\Program Files (x86)\Enye\enye.exe", &roots),
            Some(r"C:\Program Files (x86)")
        );
        assert_eq!(root_of(r"C:\Elsewhere\enye.exe", &roots), None);
    }

    #[test]
    fn the_chain_goes_from_the_file_to_the_root() {
        let chain = chain_to_root(r"C:\Program Files\Enye\bin\enye.exe", r"C:\Program Files");
        assert_eq!(
            chain,
            [
                r"C:\Program Files\Enye\bin\enye.exe",
                r"C:\Program Files\Enye\bin",
                r"C:\Program Files\Enye",
                r"C:\Program Files"
            ]
        );
        assert!(chain_to_root(r"C:\Elsewhere\enye.exe", r"C:\Program Files").is_empty());
    }

    const SYSTEM: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
    const ADMINISTRATORS: [u8; 16] = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0x20, 0x02, 0, 0];
    const USERS: [u8; 16] = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0x21, 0x02, 0, 0];
    const CREATOR_OWNER: [u8; 12] = [1, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0];
    const READ_AND_EXECUTE: u32 = 0x0012_00A9;
    const MODIFY: u32 = 0x0013_01BF;
    const FULL: u32 = 0x001F_01FF;

    fn entry(mask: u32, inherit_only: bool, sid: &[u8]) -> Entry {
        Entry {
            mask,
            inherit_only,
            sid: sid.to_vec(),
        }
    }

    #[test]
    fn the_usual_permissions_of_program_files_pass() {
        let list = [
            entry(FULL, false, &SYSTEM),
            entry(MODIFY, false, &ADMINISTRATORS),
            entry(GENERIC_ALL, true, &ADMINISTRATORS),
            entry(READ_AND_EXECUTE, false, &USERS),
            entry(GENERIC_ALL, true, &CREATOR_OWNER),
        ];
        assert!(only_administrators_change(&ADMINISTRATORS, Some(&list)));
        assert!(trusted(&SYSTEM) && trusted(&ADMINISTRATORS) && !trusted(&USERS) && !trusted(&CREATOR_OWNER) && !trusted(&[]));
    }

    #[test]
    fn a_right_to_change_given_to_anybody_else_fails() {
        for mask in [
            FILE_WRITE_DATA,
            FILE_APPEND_DATA,
            FILE_DELETE_CHILD,
            DELETE,
            WRITE_DAC,
            WRITE_OWNER,
            GENERIC_WRITE,
            GENERIC_ALL,
            MODIFY,
        ] {
            let list = [entry(FULL, false, &SYSTEM), entry(READ_AND_EXECUTE | mask, false, &USERS)];
            assert!(!only_administrators_change(&ADMINISTRATORS, Some(&list)), "{mask:#x}");
        }
        let fine = [entry(READ_AND_EXECUTE, false, &USERS)];
        assert!(
            !only_administrators_change(&USERS, Some(&fine)),
            "an owner that is not an administrator can rewrite the list"
        );
        assert!(
            !only_administrators_change(&ADMINISTRATORS, None),
            "no list at all lets everybody in"
        );
        let creator = [entry(GENERIC_ALL, false, &CREATOR_OWNER)];
        assert!(
            !only_administrators_change(&ADMINISTRATORS, Some(&creator)),
            "not inherit-only: it applies here"
        );
    }

    fn list_bytes(entries: &[(u8, u8, u32, &[u8])]) -> Vec<u8> {
        let mut body = Vec::new();
        for (kind, flags, mask, sid) in entries {
            body.extend([*kind, *flags]);
            body.extend(((8 + sid.len()) as u16).to_le_bytes());
            body.extend(mask.to_le_bytes());
            body.extend(*sid);
        }
        let mut bytes = vec![2u8, 0];
        bytes.extend(((8 + body.len()) as u16).to_le_bytes());
        bytes.extend((entries.len() as u16).to_le_bytes());
        bytes.extend([0, 0]);
        bytes.extend(body);
        bytes
    }

    #[test]
    fn a_permission_list_is_read_from_its_bytes() {
        let bytes = list_bytes(&[
            (0, 0, FULL, &SYSTEM),
            (1, 0, FULL, &USERS),
            (0, INHERIT_ONLY_ACE | 0x03, GENERIC_ALL, &CREATOR_OWNER),
            (0, 0, READ_AND_EXECUTE, &USERS),
        ]);
        let list = read_list(&bytes).unwrap();
        assert_eq!(
            list,
            [
                entry(FULL, false, &SYSTEM),
                entry(GENERIC_ALL, true, &CREATOR_OWNER),
                entry(READ_AND_EXECUTE, false, &USERS)
            ]
        );
        assert!(only_administrators_change(&SYSTEM, Some(&list)));
        assert_eq!(read_list(&list_bytes(&[])), Some(Vec::new()), "an empty list grants nothing");
    }

    #[test]
    fn a_list_this_code_does_not_understand_is_refused() {
        assert_eq!(read_list(&list_bytes(&[(5, 0, FULL, &USERS)])), None, "an entry for an object type");
        assert_eq!(read_list(&list_bytes(&[(9, 0, FULL, &USERS)])), None, "a conditional entry");
        let mut short = list_bytes(&[(0, 0, FULL, &SYSTEM)]);
        short.truncate(12);
        assert_eq!(read_list(&short), None, "cut in the middle");
        let mut lying = list_bytes(&[(0, 0, FULL, &SYSTEM)]);
        lying[4] = 3;
        assert_eq!(read_list(&lying), None, "says three entries and has one");
        assert_eq!(read_list(&[]), None);
        assert_eq!(read_list(&[2, 0, 4, 0, 0, 0, 0, 0]), None, "a size smaller than its own header");
    }
}
