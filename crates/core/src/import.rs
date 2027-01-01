//! Reads the Quick Accent settings of PowerToys and turns them into an Enye configuration.

use serde_json::Value;

use crate::config::{Config, Position, Trigger};

/// PowerToys code and Enye set, in the order PowerToys shows them: languages first, symbols last.
const SET_MAP: &[(&str, &str)] = &[
    ("CA", "ca"),
    ("DE", "de"),
    ("FR", "fr"),
    ("IT", "it"),
    ("PT", "pt"),
    ("SP", "es"),
    ("CUR", "currency"),
    ("SPECIAL", "symbols"),
];

#[derive(Debug, PartialEq)]
pub struct Imported {
    pub config: Config,
    /// PowerToys character sets that Enye does not have built in.
    pub skipped_sets: Vec<String>,
}

fn position(text: &str) -> Position {
    let t = text.to_lowercase();
    let (top, bottom) = (t.contains("top"), t.contains("bottom"));
    let (left, right) = (t.contains("left"), t.contains("right"));
    match (top, bottom, left, right) {
        (true, _, true, _) => Position::TopLeft,
        (true, _, _, true) => Position::TopRight,
        (true, ..) => Position::TopCenter,
        (_, true, true, _) => Position::BottomLeft,
        (_, true, _, true) => Position::BottomRight,
        (_, true, ..) => Position::BottomCenter,
        (_, _, true, _) => Position::Left,
        (_, _, _, true) => Position::Right,
        _ => Position::Center,
    }
}

/// `base` supplies everything PowerToys has no setting for.
pub fn from_powertoys(json: &str, base: &Config) -> Result<Imported, String> {
    let root: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let props = root.get("properties").and_then(Value::as_object).ok_or("missing \"properties\"")?;
    let nested = |name: &str| props.get(name).and_then(|v| v.get("value"));
    let flag = |name: &str| props.get(name).and_then(Value::as_bool);

    let mut cfg = base.clone();
    let mut skipped = Vec::new();

    if let Some(key) = props.get("activation_key").and_then(Value::as_u64) {
        cfg.trigger = match key {
            0 => Trigger::Arrows,
            1 => Trigger::Space,
            3 => Trigger::Hold,
            _ => Trigger::Both,
        };
    }
    if let Some(ms) = nested("input_time_ms").and_then(Value::as_u64) {
        cfg.input_delay_ms = ms.min(u64::from(u32::MAX)) as u32;
    }
    if let Some(ms) = nested("hold_duration_ms").and_then(Value::as_u64) {
        cfg.hold_delay_ms = ms.min(u64::from(u32::MAX)) as u32;
    }
    if let Some(text) = nested("toolbar_position").and_then(Value::as_str) {
        cfg.position = position(text);
    }
    if let Some(langs) = nested("selected_lang").and_then(Value::as_str) {
        // PowerToys ignores the order of this list and always shows languages before symbols,
        // so the bar keeps the order the user is used to.
        let codes: Vec<&str> = langs.split(',').map(str::trim).filter(|c| !c.is_empty()).collect();
        // Older PowerToys versions stored "ALL" for every language at once.
        let all = codes.contains(&"ALL");
        let sets: Vec<String> = SET_MAP
            .iter()
            .filter(|(pt, _)| all || codes.contains(pt))
            .map(|(_, id)| (*id).to_string())
            .collect();
        // A selection made only of languages Enye does not have would leave the bar with nothing
        // to show, so the sets in use stay.
        if !sets.is_empty() {
            cfg.sets = sets;
        }
        skipped.extend(
            codes
                .iter()
                .filter(|c| **c != "ALL" && !SET_MAP.iter().any(|(pt, _)| pt == *c))
                .map(|c| (*c).to_string()),
        );
    }
    if let Some(apps) = nested("excluded_apps").and_then(Value::as_str) {
        cfg.excluded_apps = apps
            .split(['\r', '\n'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    if let Some(v) = flag("do_not_activate_on_game_mode") {
        cfg.game_mode = v;
    }
    if let Some(v) = flag("show_description") {
        cfg.show_description = v;
    }
    if let Some(v) = flag("sort_by_usage_frequency") {
        cfg.sort_by_usage = v;
    }
    if let Some(v) = flag("start_selection_from_the_left") {
        cfg.start_from_left = v;
    }

    Ok(Imported {
        config: cfg.sanitize(),
        skipped_sets: skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"properties":{"activation_key":1,"do_not_activate_on_game_mode":true,
        "toolbar_position":{"value":"Top center"},"input_time_ms":{"value":300},"hold_duration_ms":{"value":500},
        "selected_lang":{"value":"CUR,PT,SP,VI"},"excluded_apps":{"value":"One.exe\rTwoGame\r\nthree.exe"},
        "show_description":false,"sort_by_usage_frequency":true,"start_selection_from_the_left":true},
        "name":"QuickAccent","version":"1.0"}"#;

    #[test]
    fn imports_the_powertoys_shape() {
        let got = from_powertoys(SAMPLE, &Config::default()).unwrap();
        let c = got.config;
        assert_eq!(c.trigger, Trigger::Space);
        assert_eq!(c.position, Position::TopCenter);
        assert_eq!((c.input_delay_ms, c.hold_delay_ms), (300, 500));
        assert_eq!(c.sets, ["pt", "es", "currency"], "languages first, as PowerToys shows them");
        assert_eq!(c.excluded_apps, ["One.exe", "TwoGame", "three.exe"]);
        assert!(c.game_mode && c.sort_by_usage && c.start_from_left && !c.show_description);
        assert_eq!(got.skipped_sets, ["VI"]);
    }

    #[test]
    fn a_selection_enye_cannot_map_never_leaves_the_bar_empty() {
        let with = |langs: &str| format!(r#"{{"properties":{{"selected_lang":{{"value":"{langs}"}}}}}}"#);
        let base = Config::default();
        let only_unknown = from_powertoys(&with("VI,PI"), &base).unwrap();
        assert_eq!(only_unknown.config.sets, base.sets, "the sets in use stay");
        assert_eq!(only_unknown.skipped_sets, ["VI", "PI"]);
        let all = from_powertoys(&with("ALL"), &base).unwrap();
        assert_eq!(all.config.sets.len(), SET_MAP.len());
        assert!(all.skipped_sets.is_empty());
    }

    #[test]
    fn maps_every_position_and_trigger() {
        assert_eq!(position("Bottom right corner"), Position::BottomRight);
        assert_eq!(position("Top left corner"), Position::TopLeft);
        assert_eq!(position("Left"), Position::Left);
        assert_eq!(position("Center"), Position::Center);
        assert_eq!(position("Bottom center"), Position::BottomCenter);
        let with = |k: u32| format!(r#"{{"properties":{{"activation_key":{k}}}}}"#);
        let trig = |k| from_powertoys(&with(k), &Config::default()).unwrap().config.trigger;
        assert_eq!((trig(0), trig(2), trig(3)), (Trigger::Arrows, Trigger::Both, Trigger::Hold));
    }

    #[test]
    fn rejects_other_json_and_clamps_values() {
        assert!(from_powertoys("[]", &Config::default()).is_err());
        assert!(from_powertoys("nope", &Config::default()).is_err());
        let odd = r#"{"properties":{"input_time_ms":{"value":99999999999}}}"#;
        assert_eq!(from_powertoys(odd, &Config::default()).unwrap().config.input_delay_ms, 1000);
    }
}
