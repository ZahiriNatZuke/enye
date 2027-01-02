//! How often each character was inserted, to offer the most used ones first.
//! Only the characters picked from the bar are counted; nothing else that is typed is stored.
//! No times are kept: `order` only says which character was picked more recently.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::write_atomic;

pub const USAGE_FILE: &str = "usage.json";
const MAX_ENTRIES: usize = 500;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
struct Entry {
    count: u32,
    #[serde(default)]
    order: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Usage {
    #[serde(default)]
    chars: BTreeMap<String, Entry>,
}

impl Usage {
    /// Reads the counters, giving another program a moment to let go of the file.
    pub fn load(dir: &Path) -> Self {
        Self::load_checked(dir, true).unwrap_or_default()
    }

    /// Reads the counters, or `None` when the file is there and cannot be read right now: then
    /// what was learned is still in it, and nothing must be written over it. `patient` gives
    /// another program a moment to let go of the file; without it this is one quick attempt.
    pub fn load_checked(dir: &Path, patient: bool) -> Option<Self> {
        let path = dir.join(USAGE_FILE);
        let text = if patient {
            crate::config::read_text(&path, 256 * 1024)
        } else {
            match std::fs::metadata(&path) {
                Ok(meta) if meta.len() > 256 * 1024 => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "file too big")),
                _ => std::fs::read_to_string(&path),
            }
        };
        match text {
            Ok(text) => Some(
                serde_json::from_str::<Usage>(&text)
                    .ok()
                    .filter(|u| u.chars.len() <= MAX_ENTRIES)
                    .unwrap_or_default(),
            ),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidData) => Some(Self::default()),
            Err(_) => None,
        }
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        write_atomic(&dir.join(USAGE_FILE), &serde_json::to_string(self).unwrap_or_default())
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn clear(&mut self) {
        self.chars.clear();
    }

    /// Counts one insertion. Upper and lower case share the counter.
    pub fn bump(&mut self, ch: &str) {
        let key = ch.to_lowercase();
        if !self.chars.contains_key(&key) && self.chars.len() >= MAX_ENTRIES {
            return;
        }
        let order = self.chars.values().map(|e| e.order).max().unwrap_or(0).saturating_add(1);
        let entry = self.chars.entry(key).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.order = order;
    }

    /// Most used first, then most recent; characters never used keep their table order.
    pub fn sort(&self, chars: &mut [String]) {
        chars.sort_by_key(|c| {
            let e = self.chars.get(&c.to_lowercase()).copied().unwrap_or_default();
            (std::cmp::Reverse(e.count), std::cmp::Reverse(e.order))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file another program holds for a moment still has the counters: it is not "no counters".
    #[cfg(windows)]
    #[test]
    fn counters_that_cannot_be_read_right_now_are_not_taken_for_none() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("enye-usage-locked-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut usage = Usage::default();
        usage.bump("ñ");
        usage.save(&dir).unwrap();
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(dir.join(USAGE_FILE))
            .unwrap();
        assert_eq!(Usage::load_checked(&dir, false), None);
        drop(lock);
        assert_eq!(Usage::load_checked(&dir, false), Some(usage));
        std::fs::remove_file(dir.join(USAGE_FILE)).unwrap();
        assert_eq!(
            Usage::load_checked(&dir, false),
            Some(Usage::default()),
            "no file: nothing learned yet"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sorts_by_count_then_recency_and_keeps_table_order() {
        let mut u = Usage::default();
        u.bump("ã");
        u.bump("à");
        u.bump("â");
        u.bump("Â");
        let mut chars: Vec<String> = ["á", "à", "â", "ã", "ª"].iter().map(|s| s.to_string()).collect();
        u.sort(&mut chars);
        assert_eq!(chars, ["â", "à", "ã", "á", "ª"], "most used, then most recent, then table order");
    }

    #[test]
    fn survives_a_broken_file() {
        let dir = std::env::temp_dir().join(format!("enye-test-usage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(USAGE_FILE), "][").unwrap();
        assert!(Usage::load(&dir).is_empty());
        let mut u = Usage::default();
        u.bump("ñ");
        u.save(&dir).unwrap();
        assert_eq!(Usage::load(&dir), u);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
