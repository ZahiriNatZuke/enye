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

/// Which keys are held, as Enye itself saw them come from the keyboard.
///
/// A restricted Enye (see `rights`) does not ask Windows which keys are down: that answer follows
/// the keys a program injects, and a program without rights could "release" the letter the person
/// is holding, or "hold" Shift, to steer what Enye sends. This table follows only the key events
/// that were not injected.
pub struct Physical {
    down: [bool; 256],
}

impl Default for Physical {
    fn default() -> Self {
        Self::new()
    }
}

impl Physical {
    pub const fn new() -> Self {
        Physical { down: [false; 256] }
    }

    /// Records a key event. An injected one changes nothing.
    pub fn event(&mut self, vk: u32, down: bool, injected: bool) {
        if !injected {
            if let Some(slot) = self.down.get_mut(vk as usize) {
                *slot = down;
            }
        }
    }

    /// Whether the key is held. Shift, Ctrl and Alt answer for either of their two keys, as the
    /// keyboard reports them by side.
    pub fn is_down(&self, vk: u32) -> bool {
        let one = |vk: u32| self.down.get(vk as usize).copied().unwrap_or(false);
        match vk {
            VK_SHIFT => one(VK_SHIFT) || one(VK_LSHIFT) || one(VK_RSHIFT),
            VK_CONTROL => one(VK_CONTROL) || one(0xA2) || one(0xA3),
            VK_MENU => one(VK_MENU) || one(0xA4) || one(0xA5),
            _ => one(vk),
        }
    }

    /// Forgets everything: for when keys may have been released where Enye could not see (another
    /// desktop took the keyboard, or the hook was away).
    pub fn clear(&mut self) {
        self.down = [false; 256];
    }
}

#[cfg(test)]
mod physical_tests {
    use super::*;

    #[test]
    fn only_keys_of_the_keyboard_are_recorded() {
        let mut keys = Physical::new();
        keys.event(0x4E, true, false);
        assert!(keys.is_down(0x4E));
        keys.event(0x4E, false, true);
        assert!(keys.is_down(0x4E), "an injected release does not release the key the person holds");
        keys.event(VK_LSHIFT, true, true);
        assert!(!keys.is_down(VK_SHIFT), "an injected Shift is not held");
        keys.event(0x4E, false, false);
        assert!(!keys.is_down(0x4E));
        keys.event(0x1_0000, true, false);
        assert!(!keys.is_down(0x1_0000), "a code out of range is ignored");
    }

    #[test]
    fn shift_ctrl_and_alt_answer_for_either_side() {
        let mut keys = Physical::new();
        keys.event(VK_RSHIFT, true, false);
        keys.event(0xA2, true, false);
        keys.event(0xA5, true, false);
        assert!(keys.is_down(VK_SHIFT) && keys.is_down(VK_CONTROL) && keys.is_down(VK_MENU));
        keys.event(VK_RSHIFT, false, false);
        assert!(!keys.is_down(VK_SHIFT));
    }

    #[test]
    fn a_key_released_while_the_hook_was_away_does_not_stay_held() {
        let mut keys = Physical::new();
        keys.event(0xA2, true, false);
        // The hook is removed (an excluded program comes to the front) and Ctrl is released there.
        keys.clear();
        assert!(!keys.is_down(VK_CONTROL));
    }
}
