//! Virtual-key codes and the key names used in the configuration file.

pub const VK_BACK: u32 = 0x08;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12;
pub const VK_CAPITAL: u32 = 0x14;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_LEFT: u32 = 0x25;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;

/// Punctuation keys that can own a gesture, by their position on a US keyboard.
const NAMED: &[(&str, u32)] = &[
    ("semicolon", 0xBA),
    ("plus", 0xBB),
    ("comma", 0xBC),
    ("minus", 0xBD),
    ("period", 0xBE),
    ("slash", 0xBF),
    ("backslash", 0xDC),
    ("quote", 0xDE),
];

/// Maps a configuration key name (`"a"`, `"1"`, `"comma"`) to its virtual-key code.
pub fn key_from_name(name: &str) -> Option<u32> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return match c {
            'a'..='z' => Some(c as u32 - 'a' as u32 + 0x41),
            '0'..='9' => Some(c as u32),
            _ => None,
        };
    }
    NAMED.iter().find(|(n, _)| *n == name).map(|(_, vk)| *vk)
}

pub fn key_name(vk: u32) -> Option<String> {
    match vk {
        0x41..=0x5A => Some(String::from(((vk - 0x41) as u8 + b'a') as char)),
        0x30..=0x39 => Some(String::from((vk as u8) as char)),
        _ => NAMED.iter().find(|(_, v)| *v == vk).map(|(n, _)| (*n).to_string()),
    }
}

/// Every key name the configuration accepts, in display order.
pub fn all_key_names() -> Vec<String> {
    let letters = ('a'..='z').map(String::from);
    let digits = ('0'..='9').map(String::from);
    letters.chain(digits).chain(NAMED.iter().map(|(n, _)| (*n).to_string())).collect()
}

pub fn is_shift(vk: u32) -> bool {
    matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for name in ["a", "z", "0", "9", "comma", "slash"] {
            let vk = key_from_name(name).unwrap();
            assert_eq!(key_name(vk).as_deref(), Some(name));
        }
        assert_eq!(key_from_name("A"), None);
        assert_eq!(key_from_name("ñ"), None);
        assert_eq!(key_from_name("enter"), None);
    }
}
