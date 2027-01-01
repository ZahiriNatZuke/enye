//! Built-in character sets and the lookup that merges them with the user's own characters.

use crate::config::Config;
use crate::keys::{key_from_name, key_name};

pub struct CharSet {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_es: &'static str,
    pub entries: &'static [(&'static str, &'static [&'static str])],
}

pub static SETS: &[CharSet] = &[
    CharSet {
        id: "es",
        name_en: "Spanish",
        name_es: "Español",
        entries: &[
            ("a", &["á"]),
            ("e", &["é", "€"]),
            ("h", &["ḥ"]),
            ("i", &["í"]),
            ("l", &["ḷ"]),
            ("o", &["ó"]),
            ("u", &["ú", "ü"]),
            ("n", &["ñ"]),
            ("1", &["¡"]),
            ("slash", &["¿"]),
            ("comma", &["¿", "?", "¡", "!", "«", "»", "“", "”", "‘", "’"]),
        ],
    },
    CharSet {
        id: "pt",
        name_en: "Portuguese",
        name_es: "Portugués",
        entries: &[
            ("a", &["á", "à", "â", "ã", "ª"]),
            ("c", &["ç"]),
            ("e", &["é", "ê", "€"]),
            ("i", &["í"]),
            ("o", &["ó", "ô", "õ", "º"]),
            ("s", &["$"]),
            ("u", &["ú"]),
            ("comma", &["“", "”", "‘", "’", "«", "»"]),
        ],
    },
    CharSet {
        id: "fr",
        name_en: "French",
        name_es: "Francés",
        entries: &[
            ("a", &["à", "â", "æ"]),
            ("c", &["ç"]),
            ("e", &["é", "è", "ê", "ë"]),
            ("i", &["î", "ï"]),
            ("o", &["ô", "œ"]),
            ("u", &["ù", "û", "ü"]),
            ("y", &["ÿ"]),
            ("comma", &["«", "»"]),
        ],
    },
    CharSet {
        id: "de",
        name_en: "German",
        name_es: "Alemán",
        entries: &[("a", &["ä"]), ("o", &["ö"]), ("u", &["ü"]), ("s", &["ß"])],
    },
    CharSet {
        id: "it",
        name_en: "Italian",
        name_es: "Italiano",
        entries: &[("a", &["à"]), ("e", &["è", "é"]), ("i", &["ì"]), ("o", &["ò"]), ("u", &["ù"])],
    },
    CharSet {
        id: "ca",
        name_en: "Catalan",
        name_es: "Catalán",
        entries: &[
            ("a", &["à"]),
            ("c", &["ç"]),
            ("e", &["è", "é"]),
            ("i", &["í", "ï"]),
            ("l", &["ŀ"]),
            ("o", &["ò", "ó"]),
            ("u", &["ú", "ü"]),
        ],
    },
    CharSet {
        id: "currency",
        name_en: "Currency",
        name_es: "Monedas",
        entries: &[
            ("b", &["฿", "₿", "в"]),
            ("c", &["¢", "₡", "č"]),
            ("d", &["₫"]),
            ("e", &["€"]),
            ("f", &["ƒ"]),
            ("h", &["₴"]),
            ("k", &["₭"]),
            ("l", &["£", "ł"]),
            ("m", &["₼"]),
            ("n", &["л"]),
            ("p", &["£", "₱", "₽"]),
            ("r", &["₹", "៛", "﷼"]),
            ("s", &["$", "₪"]),
            ("t", &["₺", "₮", "₸"]),
            ("w", &["₩"]),
            ("y", &["¥"]),
        ],
    },
    CharSet {
        id: "symbols",
        name_en: "Symbols",
        name_es: "Símbolos",
        entries: &[
            ("0", &["°"]),
            ("1", &["¹", "½"]),
            ("2", &["²"]),
            ("3", &["³"]),
            ("c", &["©"]),
            ("m", &["µ"]),
            ("p", &["§", "¶"]),
            ("r", &["®"]),
            ("t", &["™"]),
            ("x", &["×"]),
            ("minus", &["–", "—"]),
            ("period", &["…", "·", "•"]),
            ("comma", &["“", "”", "‘", "’"]),
            ("plus", &["±", "≠", "≈"]),
            ("slash", &["÷"]),
        ],
    },
];

pub fn set_exists(id: &str) -> bool {
    SETS.iter().any(|s| s.id == id)
}

/// Characters offered for a key: the user's own first, then the enabled sets in their order.
pub fn chars_for(cfg: &Config, vk: u32) -> Vec<String> {
    let Some(name) = key_name(vk) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    let mut push = |c: &str| {
        if !out.iter().any(|o| o == c) {
            out.push(c.to_string());
        }
    };
    if let Some(own) = cfg.custom.get(&name) {
        own.iter().for_each(|c| push(c));
    }
    for id in &cfg.sets {
        let Some(set) = SETS.iter().find(|s| s.id == id) else { continue };
        for (key, chars) in set.entries {
            if *key == name {
                chars.iter().for_each(|c| push(c));
            }
        }
    }
    out
}

/// Keys that have at least one character with this configuration.
pub fn active_keys(cfg: &Config) -> Vec<u32> {
    let mut keys: Vec<u32> = Vec::new();
    let mut add = |name: &str| {
        if let Some(vk) = key_from_name(name) {
            if !keys.contains(&vk) {
                keys.push(vk);
            }
        }
    };
    cfg.custom.iter().filter(|(_, v)| !v.is_empty()).for_each(|(k, _)| add(k));
    for id in &cfg.sets {
        if let Some(set) = SETS.iter().find(|s| s.id == id) {
            set.entries.iter().for_each(|(k, _)| add(k));
        }
    }
    keys
}

/// Uppercase form of a character, keeping those that have none (`ª`, `€`) as they are.
pub fn upper(s: &str) -> String {
    match s {
        "ß" => "ẞ".to_string(),
        "µ" | "ƒ" => s.to_string(),
        _ => s.to_uppercase(),
    }
}

pub fn to_upper_all(chars: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(chars.len());
    for c in chars {
        let u = upper(&c);
        if !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

/// `U+00F1` style description of a character or short sequence.
pub fn describe(s: &str) -> String {
    s.chars().map(|c| format!("U+{:04X}", c as u32)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(sets: &[&str]) -> Config {
        Config {
            sets: sets.iter().map(|s| s.to_string()).collect(),
            ..Config::default()
        }
    }

    #[test]
    fn every_entry_uses_a_known_key_and_no_duplicates() {
        for set in SETS {
            for (key, chars) in set.entries {
                assert!(key_from_name(key).is_some(), "{} uses unknown key {key}", set.id);
                assert!(!chars.is_empty());
                for (i, c) in chars.iter().enumerate() {
                    assert!(!chars[..i].contains(c), "{} repeats {c}", set.id);
                }
            }
        }
    }

    #[test]
    fn merges_sets_in_order_without_repeats() {
        let c = cfg(&["es", "pt", "currency"]);
        assert_eq!(chars_for(&c, 0x4E), ["ñ", "л"]);
        assert_eq!(chars_for(&c, 0x41), ["á", "à", "â", "ã", "ª"]);
        assert_eq!(chars_for(&c, 0x45), ["é", "€", "ê"]);
        assert!(chars_for(&c, 0x5A).is_empty());
    }

    /// What PowerToys offered for the sets this project was first migrated from.
    #[test]
    fn covers_the_characters_of_the_migrated_sets() {
        let c = cfg(&["currency", "pt", "es"]);
        let had: &[(&str, &str)] = &[
            ("1", "¡"),
            ("a", "áàâãª"),
            ("b", "฿в"),
            ("c", "¢₡čç"),
            ("d", "₫"),
            ("e", "€éê"),
            ("f", "ƒ"),
            ("h", "₴ḥ"),
            ("i", "í"),
            ("k", "₭"),
            ("l", "łḷ"),
            ("m", "₼"),
            ("n", "лñ"),
            ("o", "ôóõº"),
            ("p", "£₽₱"),
            ("r", "₹៛﷼"),
            ("s", "$₪"),
            ("t", "₮₺₸"),
            ("u", "úü"),
            ("w", "₩"),
            ("y", "¥"),
            ("comma", "“”‘’«»¿?¡!"),
            ("slash", "¿"),
        ];
        for (key, chars) in had {
            let offered = chars_for(&c, key_from_name(key).unwrap());
            for ch in chars.chars() {
                assert!(offered.contains(&ch.to_string()), "{key} lost {ch}");
            }
        }
    }

    #[test]
    fn custom_characters_come_first() {
        let mut c = cfg(&["es"]);
        c.custom.insert("n".into(), vec!["ń".into(), "ñ".into()]);
        c.custom.insert("z".into(), vec!["ž".into()]);
        assert_eq!(chars_for(&c, 0x4E), ["ń", "ñ"]);
        assert_eq!(chars_for(&c, 0x5A), ["ž"]);
        assert!(active_keys(&c).contains(&0x5A));
    }

    #[test]
    fn uppercase_keeps_symbols_and_merges_duplicates() {
        assert_eq!(upper("ñ"), "Ñ");
        assert_eq!(upper("ß"), "ẞ");
        assert_eq!(upper("ª"), "ª");
        assert_eq!(upper("€"), "€");
        assert_eq!(to_upper_all(vec!["é".into(), "É".into(), "€".into()]), ["É", "€"]);
        assert_eq!(describe("ñ"), "U+00F1");
    }
}
