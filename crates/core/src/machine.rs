//! The gesture state machine. It receives key events and timer ticks and answers what to do with
//! the key and which effects to run. It knows nothing about Windows, so every race is testable.

use crate::config::Trigger;
use crate::keys::{is_shift, VK_CAPITAL, VK_ESCAPE, VK_LEFT, VK_RIGHT, VK_SPACE};

/// While the bar is visible the timer checks at this pace that the letter is still held.
pub const WATCH_MS: u32 = 200;
/// A key whose key-up never arrived stops being tracked after this long without events.
const STALE_MS: u64 = 1100;
/// More repeats than this are not counted: nobody holds a letter that long to ask for an accent.
const MAX_REPEATS: u16 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub vk: u32,
    pub scan: u32,
    pub extended: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub caps: bool,
    /// Ctrl, Alt or Win is down: the letter is part of a shortcut.
    pub blocking: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub key: Key,
    pub down: bool,
    /// Milliseconds from any monotonic clock.
    pub time: u64,
    pub mods: Mods,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    Backspace,
    Text(String),
    /// Key-down only: the physical key-up will follow on its own.
    KeyDown(Key),
    /// Key-down and key-up.
    Tap(Key),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Inject(Vec<Out>),
    Show {
        chars: Vec<String>,
        selected: Option<usize>,
    },
    Select(usize),
    Hide,
    /// Starts (or restarts) a repeating timer, or stops it.
    Timer(Option<u32>),
    /// This character was inserted (for the usage counters).
    Used(String),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub swallow: bool,
    pub actions: Vec<Action>,
}

impl Step {
    fn pass() -> Self {
        Self::default()
    }
    fn swallow() -> Self {
        Self {
            swallow: true,
            actions: Vec::new(),
        }
    }
}

/// Where the characters of a key come from.
pub trait Source {
    fn has(&self, vk: u32) -> bool;
    fn chars(&self, vk: u32, upper: bool) -> Vec<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub trigger: Trigger,
    pub input_delay_ms: u32,
    pub hold_delay_ms: u32,
    pub start_from_left: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum State {
    Idle,
    /// An eligible letter is held and already typed. `upper` is how it was typed: the case is
    /// decided by Shift and Caps Lock at that moment, not when the trigger arrives.
    Armed {
        letter: u32,
        upper: bool,
        /// Shift was down when the letter was typed: that Shift is for the capital, not for "backwards".
        shift: bool,
        /// Copies of the letter on screen: the first one and the repeats of the held key.
        typed: u16,
    },
    /// The trigger was swallowed; the bar appears when the timer fires.
    Pending {
        letter: u32,
        trigger: Key,
        upper: bool,
        shift_at_start: bool,
        typed: u16,
        /// Navigation keys pressed before the bar appeared, applied when it opens.
        moves: Vec<(u32, bool)>,
    },
    Open {
        letter: u32,
        chars: Vec<String>,
        selected: Option<usize>,
        shift_at_start: bool,
        typed: u16,
    },
}

/// What turns the letter just typed into the picked character.
///
/// A lone backspace is not enough everywhere. A field that completes what is being typed (the
/// address bar of a browser, the Run box, a spreadsheet cell, a search box) leaves its suggestion
/// selected after the letter, and there a backspace removes the suggestion and keeps the letter:
/// the result was "nñ". Enye cannot see that selection, so it does what is right in both cases:
/// it types a filler, which replaces the suggestion if there is one, erases the filler and the
/// letter, and types the character.
///
/// The filler is the letter itself: a field that took the letter once takes it again. Using the
/// picked character instead was tried, because the doubled letter can bring a suggestion of its
/// own ("le" + "e" with "leer" in the history): it broke PowerShell in the classic console, which
/// loses track when an accented character arrives glued to a backspace. So three limits remain,
/// and in each of them one character too many or too few is left: the doubled letter that
/// completes again, a field already at its length limit, and the sign keys, whose character
/// depends on the keyboard layout and get the plain backspace.
///
/// `typed` is how many copies of the letter are on screen: holding the key before the trigger
/// repeats it, and all of them go.
fn replacement(letter: u32, typed: u16, picked: &str) -> Vec<Out> {
    let mut outs = Vec::with_capacity(usize::from(typed) + 3);
    let filler = match letter {
        0x41..=0x5A => Some(char::from(letter as u8 + 32)),
        0x30..=0x39 => Some(char::from(letter as u8)),
        _ => None,
    };
    if let Some(c) = filler {
        outs.push(Out::Text(c.to_string()));
        outs.push(Out::Backspace);
    }
    outs.extend(std::iter::repeat_n(Out::Backspace, usize::from(typed.max(1))));
    outs.push(Out::Text(picked.to_string()));
    outs
}

pub struct Machine {
    settings: Settings,
    state: State,
    /// Keys whose key-down was swallowed: their repeats and key-up are swallowed too.
    swallowed: Vec<(u32, u64)>,
    /// Letter still held after its gesture ended: its repeats are dropped, its key-up passes.
    quiet: Option<(u32, u64)>,
}

impl Machine {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            state: State::Idle,
            swallowed: Vec::new(),
            quiet: None,
        }
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
    }

    /// A gesture is in progress (the trigger was swallowed or the bar is visible).
    pub fn active(&self) -> bool {
        matches!(self.state, State::Pending { .. } | State::Open { .. })
    }

    pub fn idle(&self) -> bool {
        self.state == State::Idle
    }

    /// This key-down would start a gesture. Lets the caller ask the system first.
    pub fn would_trigger(&self, ev: &KeyEvent) -> bool {
        ev.down && !ev.mods.blocking && matches!(self.state, State::Armed { .. }) && self.is_trigger(ev.key.vk)
    }

    /// This key-down would start the wait of "just hold the letter". Lets the caller ask the system
    /// first, before any repeat of the letter is swallowed.
    pub fn would_arm_hold(&self, ev: &KeyEvent, src: &dyn Source) -> bool {
        let held_already = matches!(self.state, State::Armed { letter, .. } if letter == ev.key.vk);
        self.hold_mode() && ev.down && !self.active() && !held_already && !ev.mods.blocking && src.has(ev.key.vk)
    }

    /// Goes back to idle if the armed letter is no longer held: its key-up never arrived (the hook
    /// was removed by Windows, or the focus went to a window that hides its keys).
    pub fn forget_released(&mut self, is_down: &dyn Fn(u32) -> bool) -> Vec<Action> {
        match self.state {
            State::Armed { letter, .. } if !is_down(letter) => {
                self.state = State::Idle;
                vec![Action::Timer(None)]
            }
            _ => Vec::new(),
        }
    }

    /// Forgets everything without effects (the hook is being removed).
    pub fn reset(&mut self) {
        self.state = State::Idle;
        self.swallowed.clear();
        self.quiet = None;
    }

    /// Ends a gesture without inserting anything (focus moved, paused, locked).
    pub fn cancel(&mut self, now: u64) -> Vec<Action> {
        let actions = match self.state {
            State::Pending { letter, .. } | State::Open { letter, .. } => {
                self.quiet = Some((letter, now));
                vec![Action::Hide, Action::Timer(None)]
            }
            State::Armed { .. } => vec![Action::Timer(None)],
            State::Idle => Vec::new(),
        };
        self.state = State::Idle;
        actions
    }

    fn is_trigger(&self, vk: u32) -> bool {
        match self.settings.trigger {
            Trigger::Space => vk == VK_SPACE,
            Trigger::Arrows => vk == VK_LEFT || vk == VK_RIGHT,
            Trigger::Both => vk == VK_SPACE || vk == VK_LEFT || vk == VK_RIGHT,
            Trigger::Hold => false,
        }
    }

    fn is_nav(&self, vk: u32) -> bool {
        vk == VK_LEFT || vk == VK_RIGHT || (vk == VK_SPACE && self.settings.trigger != Trigger::Arrows)
    }

    fn hold_mode(&self) -> bool {
        self.settings.trigger == Trigger::Hold
    }

    /// Moves to `Armed` if this key-down can own a gesture, to `Idle` otherwise.
    fn arm(&mut self, ev: &KeyEvent, src: &dyn Source, actions: &mut Vec<Action>) {
        let eligible = !ev.mods.blocking && src.has(ev.key.vk);
        self.state = if eligible {
            State::Armed {
                letter: ev.key.vk,
                upper: ev.mods.shift != ev.mods.caps,
                shift: ev.mods.shift,
                typed: 1,
            }
        } else {
            State::Idle
        };
        if self.hold_mode() {
            actions.push(Action::Timer(eligible.then_some(self.settings.hold_delay_ms)));
        }
    }

    fn unswallow(&mut self, vk: u32) {
        self.swallowed.retain(|(k, _)| *k != vk);
    }

    fn initial_selection(&self, trigger: u32, backward: bool, len: usize) -> usize {
        let last = len.saturating_sub(1);
        match trigger {
            VK_SPACE if backward => last,
            VK_SPACE => 0,
            _ if self.settings.start_from_left => 0,
            VK_LEFT => (len / 2).saturating_sub(1),
            _ => (len / 2).min(last),
        }
    }

    fn moved(selected: Option<usize>, vk: u32, backward: bool, len: usize) -> usize {
        let last = len.saturating_sub(1);
        let back = vk == VK_LEFT || (vk == VK_SPACE && backward);
        match (selected, back) {
            (None, true) => last,
            (None, false) => 0,
            (Some(0), true) => last,
            (Some(i), true) => i - 1,
            (Some(i), false) if i >= last => 0,
            (Some(i), false) => i + 1,
        }
    }

    pub fn on_key(&mut self, ev: KeyEvent, src: &dyn Source) -> Step {
        let vk = ev.key.vk;
        if is_shift(vk) || vk == VK_CAPITAL {
            // Shift let go: from now on it means "backwards", even if the gesture began in upper case.
            if is_shift(vk) && !ev.down {
                if let State::Pending { shift_at_start, .. } | State::Open { shift_at_start, .. } = &mut self.state {
                    *shift_at_start = false;
                }
            }
            return Step::pass();
        }

        if let Some(i) = self.swallowed.iter().position(|(k, _)| *k == vk) {
            let fresh_press = ev.down && ev.time.saturating_sub(self.swallowed[i].1) > STALE_MS;
            if !fresh_press {
                if ev.down {
                    self.swallowed[i].1 = ev.time;
                } else {
                    self.swallowed.remove(i);
                }
                return Step::swallow();
            }
            self.swallowed.remove(i);
        }

        if let Some((letter, seen)) = self.quiet {
            if letter == vk {
                if ev.down && ev.time.saturating_sub(seen) <= STALE_MS {
                    self.quiet = Some((letter, ev.time));
                    return Step::swallow();
                }
                self.quiet = None;
                if !ev.down {
                    return Step::pass();
                }
            }
        }

        let mut actions = Vec::new();
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Idle => {
                if ev.down {
                    self.arm(&ev, src, &mut actions);
                }
                Step { swallow: false, actions }
            }

            State::Armed {
                letter,
                upper,
                shift,
                typed,
            } => {
                if vk == letter {
                    if ev.down {
                        // A repeat of the held key. Outside "just hold the letter" it reaches the
                        // program, so there is one more copy of the letter to replace.
                        let typed = if self.hold_mode() {
                            typed
                        } else {
                            typed.saturating_add(1).min(MAX_REPEATS)
                        };
                        self.state = State::Armed {
                            letter,
                            upper,
                            shift,
                            typed,
                        };
                        return Step {
                            swallow: self.hold_mode(),
                            actions,
                        };
                    }
                    if self.hold_mode() {
                        actions.push(Action::Timer(None));
                    }
                    return Step { swallow: false, actions };
                }
                if !ev.down {
                    self.state = State::Armed {
                        letter,
                        upper,
                        shift,
                        typed,
                    };
                    return Step::pass();
                }
                if self.is_trigger(vk) && !ev.mods.blocking {
                    self.state = State::Pending {
                        letter,
                        trigger: ev.key,
                        upper,
                        // Only the Shift that typed the capital is "for the capital"; one pressed
                        // after the letter means backwards from the first step.
                        shift_at_start: shift && ev.mods.shift,
                        typed,
                        moves: Vec::new(),
                    };
                    self.swallowed.push((vk, ev.time));
                    actions.push(Action::Timer(Some(self.settings.input_delay_ms)));
                    return Step { swallow: true, actions };
                }
                self.arm(&ev, src, &mut actions);
                Step { swallow: false, actions }
            }

            State::Pending {
                letter,
                trigger,
                upper,
                shift_at_start,
                typed,
                mut moves,
            } => {
                if vk == letter {
                    if ev.down {
                        self.state = State::Pending {
                            letter,
                            trigger,
                            upper,
                            shift_at_start,
                            typed,
                            moves,
                        };
                        return Step::swallow();
                    }
                    // Released too soon: the user was just typing. Give the trigger back.
                    self.unswallow(trigger.vk);
                    actions.push(Action::Timer(None));
                    let mut outs = vec![Out::Tap(trigger)];
                    outs.extend(moves.iter().map(|(vk, _)| {
                        Out::Tap(Key {
                            vk: *vk,
                            scan: 0,
                            extended: *vk != VK_SPACE,
                        })
                    }));
                    actions.push(Action::Inject(outs));
                    return Step { swallow: false, actions };
                }
                if !ev.down {
                    self.state = State::Pending {
                        letter,
                        trigger,
                        upper,
                        shift_at_start,
                        typed,
                        moves,
                    };
                    return Step::pass();
                }
                if vk == VK_ESCAPE {
                    // Changed their mind before the bar appeared: nothing is typed, as with the bar open.
                    self.swallowed.push((vk, ev.time));
                    self.quiet = Some((letter, ev.time));
                    actions.push(Action::Timer(None));
                    return Step { swallow: true, actions };
                }
                if self.is_nav(vk) && !ev.mods.blocking {
                    // A second tap of the trigger, or an arrow, before the bar is up: the user is
                    // already choosing. Keep the step and open the bar now.
                    moves.push((vk, ev.mods.shift && !shift_at_start));
                    self.swallowed.push((vk, ev.time));
                    actions.push(Action::Timer(Some(1)));
                    self.state = State::Pending {
                        letter,
                        trigger,
                        upper,
                        shift_at_start,
                        typed,
                        moves,
                    };
                    return Step { swallow: true, actions };
                }
                // Another key before the bar appeared: fast typing. Keep the order.
                self.unswallow(trigger.vk);
                actions.push(Action::Timer(None));
                actions.push(Action::Inject(vec![Out::Tap(trigger), Out::KeyDown(ev.key)]));
                self.arm(&ev, src, &mut actions);
                Step { swallow: true, actions }
            }

            State::Open {
                letter,
                chars,
                selected,
                shift_at_start,
                typed,
            } => {
                let picked = selected.and_then(|i| chars.get(i).cloned());
                if vk == letter {
                    if ev.down {
                        self.state = State::Open {
                            letter,
                            chars,
                            selected,
                            shift_at_start,
                            typed,
                        };
                        return Step::swallow();
                    }
                    actions.push(Action::Hide);
                    actions.push(Action::Timer(None));
                    if let Some(c) = picked {
                        actions.push(Action::Inject(replacement(letter, typed, &c)));
                        actions.push(Action::Used(c));
                    }
                    return Step { swallow: false, actions };
                }
                if !ev.down {
                    self.state = State::Open {
                        letter,
                        chars,
                        selected,
                        shift_at_start,
                        typed,
                    };
                    return Step::pass();
                }
                if vk == VK_ESCAPE {
                    self.swallowed.push((vk, ev.time));
                    self.quiet = Some((letter, ev.time));
                    actions.push(Action::Hide);
                    actions.push(Action::Timer(None));
                    return Step { swallow: true, actions };
                }
                if self.is_nav(vk) && !chars.is_empty() {
                    let backward = ev.mods.shift && !shift_at_start;
                    let next = Self::moved(selected, vk, backward, chars.len());
                    self.swallowed.push((vk, ev.time));
                    actions.push(Action::Select(next));
                    self.state = State::Open {
                        letter,
                        chars,
                        selected: Some(next),
                        shift_at_start,
                        typed,
                    };
                    return Step { swallow: true, actions };
                }
                // Any other key: insert the selection first, then the key.
                self.quiet = Some((letter, ev.time));
                actions.push(Action::Hide);
                actions.push(Action::Timer(None));
                let swallow = picked.is_some();
                if let Some(c) = picked {
                    let mut outs = replacement(letter, typed, &c);
                    outs.push(Out::KeyDown(ev.key));
                    actions.push(Action::Inject(outs));
                    actions.push(Action::Used(c));
                }
                self.arm(&ev, src, &mut actions);
                Step { swallow, actions }
            }
        }
    }

    /// The timer fired. `is_down` tells whether a key is physically held right now.
    pub fn tick(&mut self, mods: Mods, is_down: &dyn Fn(u32) -> bool, src: &dyn Source) -> Vec<Action> {
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Idle => vec![Action::Timer(None)],

            State::Armed {
                letter,
                upper,
                shift,
                typed,
            } => {
                if !self.hold_mode() {
                    self.state = State::Armed {
                        letter,
                        upper,
                        shift,
                        typed,
                    };
                    return vec![Action::Timer(None)];
                }
                let chars = src.chars(letter, upper);
                if !is_down(letter) || mods.blocking || chars.is_empty() {
                    return vec![Action::Timer(None)];
                }
                // As with a trigger key, the bar opens with a choice made: releasing the letter types it.
                let selected = Some(0);
                let show = Action::Show {
                    chars: chars.clone(),
                    selected,
                };
                self.state = State::Open {
                    letter,
                    chars,
                    selected,
                    shift_at_start: shift && mods.shift,
                    typed,
                };
                vec![show, Action::Timer(Some(WATCH_MS))]
            }

            State::Pending {
                letter,
                trigger,
                upper,
                shift_at_start,
                typed,
                moves,
            } => {
                let chars = src.chars(letter, upper);
                if !is_down(letter) || chars.is_empty() {
                    self.unswallow(trigger.vk);
                    return vec![Action::Timer(None), Action::Inject(vec![Out::Tap(trigger)])];
                }
                let backward = mods.shift && !shift_at_start;
                let mut selected = self.initial_selection(trigger.vk, backward, chars.len());
                for (vk, back) in moves {
                    selected = Self::moved(Some(selected), vk, back, chars.len());
                }
                let selected = Some(selected);
                let show = Action::Show {
                    chars: chars.clone(),
                    selected,
                };
                self.state = State::Open {
                    letter,
                    chars,
                    selected,
                    shift_at_start,
                    typed,
                };
                vec![show, Action::Timer(Some(WATCH_MS))]
            }

            State::Open {
                letter,
                chars,
                selected,
                shift_at_start,
                typed,
            } => {
                if is_down(letter) {
                    self.state = State::Open {
                        letter,
                        chars,
                        selected,
                        shift_at_start,
                        typed,
                    };
                    return Vec::new();
                }
                // The key-up was lost (focus went to a window that hides its keys). The letter is no
                // longer held, so there are no repeats to silence: the next press is a new one.
                vec![Action::Hide, Action::Timer(None)]
            }
        }
    }

    /// The key that owns the gesture, from the moment it is typed until the gesture ends.
    pub fn held_letter(&self) -> Option<u32> {
        match self.state {
            State::Idle => None,
            State::Armed { letter, .. } | State::Pending { letter, .. } | State::Open { letter, .. } => Some(letter),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{VK_CONTROL, VK_LSHIFT};
    use std::collections::HashSet;

    const A: u32 = 0x41;
    const E: u32 = 0x45;
    const N: u32 = 0x4E;
    const X: u32 = 0x58;

    struct Table;
    impl Source for Table {
        fn has(&self, vk: u32) -> bool {
            !self.chars(vk, false).is_empty()
        }
        fn chars(&self, vk: u32, upper: bool) -> Vec<String> {
            let list: &[&str] = match vk {
                A => &["á", "à", "â", "ã"],
                E => &["é"],
                N => &["ñ"],
                _ => &[],
            };
            list.iter().map(|c| if upper { c.to_uppercase() } else { c.to_string() }).collect()
        }
    }

    /// A pretend keyboard and text field.
    struct Sim {
        m: Machine,
        text: String,
        /// The field completes what is typed, as an address bar does: after a typed character its
        /// suggestion stays selected, and a backspace removes the suggestion, not the character.
        completes: bool,
        suggestion: bool,
        bar: Option<(Vec<String>, Option<usize>)>,
        timer: Option<u32>,
        now: u64,
        down: HashSet<u32>,
        caps: bool,
        used: Vec<String>,
    }

    impl Sim {
        fn new(trigger: Trigger) -> Self {
            let settings = Settings {
                trigger,
                input_delay_ms: 300,
                hold_delay_ms: 500,
                start_from_left: true,
            };
            Self {
                m: Machine::new(settings),
                text: String::new(),
                completes: false,
                suggestion: false,
                bar: None,
                timer: None,
                now: 1000,
                down: HashSet::new(),
                caps: false,
                used: Vec::new(),
            }
        }

        fn mods(&self) -> Mods {
            Mods {
                shift: self.down.contains(&VK_LSHIFT),
                caps: self.caps,
                blocking: self.down.contains(&VK_CONTROL),
            }
        }

        fn type_key(&mut self, vk: u32) {
            let mods = self.mods();
            // Typing replaces the selected suggestion; a key pressed by the user brings a new one.
            self.suggestion = self.completes && matches!(vk, 0x41..=0x5A);
            match vk {
                0x41..=0x5A => {
                    let c = (vk as u8 + 32) as char;
                    self.text.push(if mods.shift != mods.caps { c.to_ascii_uppercase() } else { c });
                }
                VK_SPACE => self.text.push(' '),
                VK_LEFT => self.text.push('<'),
                VK_RIGHT => self.text.push('>'),
                _ => {}
            }
        }

        fn apply(&mut self, actions: Vec<Action>) {
            for action in actions {
                match action {
                    Action::Inject(outs) => {
                        for out in outs {
                            match out {
                                Out::Backspace => {
                                    if !std::mem::take(&mut self.suggestion) {
                                        self.text.pop();
                                    }
                                }
                                // What Enye types matches no suggestion: it only replaces the one there.
                                Out::Text(t) => {
                                    self.suggestion = false;
                                    self.text.push_str(&t);
                                }
                                Out::KeyDown(k) | Out::Tap(k) => self.type_key(k.vk),
                            }
                        }
                    }
                    Action::Show { chars, selected } => self.bar = Some((chars, selected)),
                    Action::Select(i) => self.bar.as_mut().expect("select without bar").1 = Some(i),
                    Action::Hide => self.bar = None,
                    Action::Timer(t) => self.timer = t,
                    Action::Used(c) => self.used.push(c),
                }
            }
        }

        fn event(&mut self, vk: u32, down: bool) -> bool {
            self.now += 10;
            let key = Key {
                vk,
                scan: 0,
                extended: false,
            };
            let step = self.m.on_key(
                KeyEvent {
                    key,
                    down,
                    time: self.now,
                    mods: self.mods(),
                },
                &Table,
            );
            if down && !step.swallow {
                self.type_key(vk);
            }
            self.apply(step.actions);
            step.swallow
        }

        fn press(&mut self, vk: u32) -> bool {
            self.down.insert(vk);
            self.event(vk, true)
        }

        fn release(&mut self, vk: u32) -> bool {
            self.down.remove(&vk);
            self.event(vk, false)
        }

        fn wait(&mut self, ms: u64) {
            self.now += ms;
        }

        /// The timer fires.
        fn fire(&mut self) {
            assert!(self.timer.is_some(), "no timer is running");
            self.now += u64::from(self.timer.unwrap());
            let down = self.down.clone();
            let actions = self.m.tick(self.mods(), &|vk| down.contains(&vk), &Table);
            self.apply(actions);
        }

        fn selected(&self) -> Option<&str> {
            let (chars, sel) = self.bar.as_ref()?;
            sel.map(|i| chars[i].as_str())
        }
    }

    /// An address bar, a Run box or a spreadsheet cell suggest the rest of the word and leave it
    /// selected. A lone backspace would only remove that suggestion and the result would be "nñ".
    #[test]
    fn a_field_that_completes_what_is_typed_still_gets_one_character() {
        let mut sim = Sim::new(Trigger::Space);
        sim.completes = true;
        sim.press(N);
        assert!(sim.suggestion, "the field offers its suggestion after the letter");
        sim.press(VK_SPACE);
        sim.fire();
        sim.release(VK_SPACE);
        sim.release(N);
        assert_eq!(sim.text, "ñ");
        assert!(!sim.suggestion);

        let mut sim = Sim::new(Trigger::Hold);
        sim.completes = true;
        sim.press(N);
        sim.fire();
        sim.press(VK_RIGHT);
        sim.release(VK_RIGHT);
        assert_eq!(sim.selected(), Some("ñ"));
        sim.release(N);
        assert_eq!(sim.text, "ñ");
    }

    #[test]
    fn another_key_in_a_field_that_completes_keeps_the_order() {
        let mut sim = Sim::new(Trigger::Space);
        sim.completes = true;
        sim.press(N);
        sim.press(VK_SPACE);
        sim.fire();
        sim.press(X);
        assert_eq!(sim.text, "ñx");
    }

    #[test]
    fn letter_space_hold_release_inserts_the_accent() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        assert!(s.press(VK_SPACE));
        assert_eq!(s.timer, Some(300));
        assert!(s.bar.is_none(), "the bar waits for the delay");
        s.fire();
        assert_eq!(s.selected(), Some("ñ"));
        assert!(s.release(VK_SPACE), "the key-up of a swallowed key is swallowed too");
        assert!(!s.release(N));
        assert_eq!(s.text, "ñ");
        assert!(s.bar.is_none() && s.timer.is_none() && s.m.idle());
        assert_eq!(s.used, ["ñ"]);
    }

    #[test]
    fn plain_typing_is_untouched() {
        let mut s = Sim::new(Trigger::Space);
        for vk in [N, VK_SPACE, E, X] {
            assert!(!s.press(vk));
            assert!(!s.release(vk));
        }
        assert_eq!(s.text, "n ex");
        assert!(s.timer.is_none());
    }

    #[test]
    fn false_start_gives_the_space_back() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.release(N);
        assert_eq!(s.text, "n ");
        assert!(s.timer.is_none() && s.bar.is_none());
        assert!(!s.release(VK_SPACE), "the space was sent whole, so its key-up passes");
        s.press(E);
        assert_eq!(s.text, "n e");
    }

    #[test]
    fn fast_rollover_keeps_the_order() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        assert!(s.press(E), "the key is swallowed and sent again after the space");
        assert_eq!(s.text, "n e");
        s.press(X);
        s.release(N);
        s.release(VK_SPACE);
        s.release(E);
        s.release(X);
        assert_eq!(s.text, "n ex");
        assert!(s.bar.is_none() && s.timer.is_none());
    }

    #[test]
    fn rollover_into_a_new_gesture_still_works() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.press(E);
        s.release(N);
        s.release(VK_SPACE);
        s.press(VK_SPACE);
        s.fire();
        s.release(E);
        assert_eq!(s.text, "n é");
    }

    #[test]
    fn delay_elapsed_with_letter_already_released_is_a_false_start() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.down.remove(&N);
        s.fire();
        assert_eq!(s.text, "n ");
        assert!(s.bar.is_none() && s.timer.is_none());
    }

    #[test]
    fn repeats_are_swallowed_during_the_gesture_and_do_not_navigate() {
        let mut s = Sim::new(Trigger::Space);
        s.press(A);
        s.press(VK_SPACE);
        assert!(s.press(A) && s.press(VK_SPACE), "repeats while waiting");
        s.fire();
        assert_eq!(s.selected(), Some("á"));
        assert!(s.press(A) && s.press(VK_SPACE), "repeats with the bar open");
        assert_eq!(s.selected(), Some("á"));
        s.release(VK_SPACE);
        s.press(VK_SPACE);
        assert_eq!(s.selected(), Some("à"));
        s.release(A);
        assert_eq!(s.text, "à");
    }

    #[test]
    fn letters_repeated_before_the_trigger_are_all_replaced() {
        // Holding the letter a little too long before the trigger repeats it; the user asked for one "ñ".
        let mut s = Sim::new(Trigger::Space);
        s.press(X);
        s.release(X);
        s.press(N);
        s.press(N);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        s.release(N);
        assert_eq!(s.text, "xñ");
    }

    #[test]
    fn a_second_tap_of_the_trigger_before_the_bar_goes_to_the_second_choice() {
        let mut s = Sim::new(Trigger::Space);
        s.press(A);
        assert!(s.press(VK_SPACE));
        assert!(s.release(VK_SPACE));
        assert!(s.press(VK_SPACE), "the second tap is part of the gesture, not typing");
        assert_eq!(s.timer, Some(1), "the bar opens at once");
        s.fire();
        let second = s.selected().map(str::to_string);
        s.release(VK_SPACE);
        s.release(A);
        assert_eq!(s.text, "à");
        assert_eq!(second.as_deref(), Some("à"));

        // The same with arrows: nothing moves in the text.
        let mut s = Sim::new(Trigger::Arrows);
        s.press(A);
        s.press(VK_RIGHT);
        s.release(VK_RIGHT);
        s.press(VK_RIGHT);
        s.fire();
        s.release(VK_RIGHT);
        s.release(A);
        assert_eq!(s.text, "à");
    }

    #[test]
    fn escape_during_the_wait_cancels_and_types_nothing_else() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        assert!(s.press(VK_ESCAPE), "Esc does not reach the program");
        assert!(s.release(VK_ESCAPE));
        assert!(s.timer.is_none() && s.bar.is_none());
        s.release(VK_SPACE);
        s.release(N);
        assert_eq!(s.text, "n");
    }

    #[test]
    fn shift_pressed_after_the_letter_means_backwards_from_the_first_step() {
        let mut s = Sim::new(Trigger::Space);
        s.press(A);
        s.press(VK_LSHIFT);
        s.press(VK_SPACE);
        s.fire();
        let (chars, selected) = s.bar.clone().expect("bar");
        assert_eq!(selected, Some(chars.len() - 1), "the last one");
        assert!(chars[0].chars().all(char::is_lowercase), "and it does not change the case");
    }

    #[test]
    fn letters_and_digits_get_a_filler_and_sign_keys_the_plain_backspace() {
        let text = |t: &str| Out::Text(t.to_string());
        assert_eq!(replacement(N, 1, "ñ"), [text("n"), Out::Backspace, Out::Backspace, text("ñ")]);
        assert_eq!(
            replacement(N, 2, "ñ"),
            [text("n"), Out::Backspace, Out::Backspace, Out::Backspace, text("ñ")],
            "one more backspace for each repeat of the held letter"
        );
        assert_eq!(replacement(0x32, 1, "²"), [text("2"), Out::Backspace, Out::Backspace, text("²")]);
        assert_eq!(
            replacement(0xBF, 1, "¿"),
            [Out::Backspace, text("¿")],
            "the sign of that key depends on the layout"
        );
    }

    #[test]
    fn trigger_still_held_after_the_commit_types_nothing() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        s.release(N);
        assert!(s.press(VK_SPACE) && s.press(VK_SPACE));
        assert!(s.release(VK_SPACE));
        assert!(!s.press(VK_SPACE), "a new press works again");
        assert_eq!(s.text, "ñ ");
    }

    #[test]
    fn space_and_arrows_move_the_selection_and_wrap() {
        let mut s = Sim::new(Trigger::Both);
        s.press(A);
        s.press(VK_SPACE);
        s.fire();
        s.release(VK_SPACE);
        s.press(VK_RIGHT);
        s.release(VK_RIGHT);
        assert_eq!(s.selected(), Some("à"));
        s.press(VK_LEFT);
        s.release(VK_LEFT);
        s.press(VK_LEFT);
        s.release(VK_LEFT);
        assert_eq!(s.selected(), Some("ã"), "wraps to the end");
        s.press(VK_SPACE);
        assert_eq!(s.selected(), Some("á"), "wraps to the start");
        s.press(VK_LSHIFT);
        s.release(VK_SPACE);
        s.press(VK_SPACE);
        assert_eq!(s.selected(), Some("ã"), "shift goes backwards");
        s.release(A);
        assert_eq!(s.text, "ã");
    }

    #[test]
    fn uppercase_with_shift_or_caps_lock() {
        let mut s = Sim::new(Trigger::Space);
        s.press(VK_LSHIFT);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        assert_eq!(s.selected(), Some("Ñ"));
        s.press(VK_SPACE);
        assert_eq!(s.selected(), Some("Ñ"), "shift held from the start does not reverse");
        s.release(N);
        assert_eq!(s.text, "Ñ");

        let mut s = Sim::new(Trigger::Space);
        s.caps = true;
        s.press(E);
        s.press(VK_SPACE);
        s.fire();
        s.release(E);
        assert_eq!(s.text, "É");
    }

    #[test]
    fn arrows_start_from_the_middle_when_configured() {
        let mut s = Sim::new(Trigger::Arrows);
        s.m.set_settings(Settings {
            trigger: Trigger::Arrows,
            input_delay_ms: 300,
            hold_delay_ms: 500,
            start_from_left: false,
        });
        s.press(A);
        assert!(s.press(VK_RIGHT));
        s.fire();
        assert_eq!(s.selected(), Some("â"));
        s.release(A);
        assert_eq!(s.text, "â");

        let mut s = Sim::new(Trigger::Arrows);
        s.press(A);
        assert!(!s.press(VK_SPACE), "space is not a trigger in arrows mode");
        s.release(VK_SPACE);
        s.release(A);
        s.press(A);
        s.press(VK_LEFT);
        s.release(A);
        assert_eq!(s.text, "a a<", "a false start gives the arrow back");
    }

    #[test]
    fn another_key_inserts_the_selection_first() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        assert!(s.press(X));
        assert_eq!(s.text, "ñx");
        assert!(s.bar.is_none());
        assert!(s.press(N), "the old letter is still held: its repeats are dropped");
        assert!(!s.release(N));
        s.release(X);
        s.press(N);
        assert_eq!(s.text, "ñxn");
    }

    #[test]
    fn escape_cancels_and_keeps_the_plain_letter() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        assert!(s.press(VK_ESCAPE));
        assert!(s.bar.is_none() && s.timer.is_none());
        assert!(s.press(N), "repeats of the held letter are dropped");
        assert!(s.release(VK_ESCAPE));
        assert!(!s.release(N));
        assert_eq!(s.text, "n");
        assert!(s.used.is_empty());
        assert!(!s.press(VK_ESCAPE), "escape works normally afterwards");
    }

    #[test]
    fn lost_key_up_closes_the_bar() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        assert_eq!(s.timer, Some(WATCH_MS));
        s.fire();
        assert!(s.bar.is_some(), "still held: stays open");
        s.down.clear();
        s.fire();
        assert!(s.bar.is_none() && s.timer.is_none() && s.m.idle());
        assert_eq!(s.text, "n");
        s.wait(2000);
        assert!(!s.press(VK_SPACE), "a stale swallowed key does not eat the next press");
        assert!(!s.press(N));
        assert_eq!(s.text, "n n");
    }

    #[test]
    fn letter_pressed_again_right_after_a_lost_key_up_is_typed() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        s.down.clear();
        s.fire();
        assert!(s.bar.is_none());
        assert!(!s.press(N), "the letter is not held any more: this is a new press, not a repeat");
        assert_eq!(s.text, "nn");
    }

    #[test]
    fn case_is_decided_when_the_letter_is_typed() {
        let mut s = Sim::new(Trigger::Space);
        s.press(VK_LSHIFT);
        s.press(N);
        s.release(VK_LSHIFT);
        s.press(VK_SPACE);
        s.fire();
        assert_eq!(s.selected(), Some("Ñ"), "the letter on screen is upper case, so are its variants");
        s.release(N);
        assert_eq!(s.text, "Ñ");

        let mut s = Sim::new(Trigger::Hold);
        s.press(VK_LSHIFT);
        s.press(A);
        s.release(VK_LSHIFT);
        s.fire();
        assert_eq!(s.bar.as_ref().map(|(chars, _)| chars[0].as_str()), Some("Á"));
    }

    #[test]
    fn shift_released_and_pressed_again_moves_backwards() {
        let mut s = Sim::new(Trigger::Space);
        s.press(VK_LSHIFT);
        s.press(A);
        s.press(VK_SPACE);
        s.fire();
        s.release(VK_SPACE);
        let first = s.selected().map(str::to_string);
        s.press(VK_SPACE);
        s.release(VK_SPACE);
        assert_ne!(
            s.selected().map(str::to_string),
            first,
            "Shift held since the start still moves forwards"
        );
        s.release(VK_LSHIFT);
        s.press(VK_LSHIFT);
        s.press(VK_SPACE);
        assert_eq!(s.selected().map(str::to_string), first, "a fresh Shift means backwards");
    }

    #[test]
    fn hold_mode_tells_when_a_press_would_start_the_wait() {
        let mut s = Sim::new(Trigger::Hold);
        let event = |vk, mods| KeyEvent {
            key: Key {
                vk,
                scan: 0,
                extended: false,
            },
            down: true,
            time: 0,
            mods,
        };
        assert!(s.m.would_arm_hold(&event(A, Mods::default()), &Table));
        assert!(
            !s.m.would_arm_hold(&event(X, Mods::default()), &Table),
            "no characters for this key"
        );
        s.press(A);
        assert!(
            !s.m.would_arm_hold(&event(A, Mods::default()), &Table),
            "a repeat of the held letter"
        );
        assert!(!Sim::new(Trigger::Space).m.would_arm_hold(&event(A, Mods::default()), &Table));
    }

    #[test]
    fn armed_letter_that_is_no_longer_held_is_forgotten() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        assert!(!s.m.idle());
        assert!(s.m.forget_released(&|_| true).is_empty(), "still held: nothing changes");
        assert!(!s.m.idle());
        s.m.forget_released(&|_| false);
        assert!(s.m.idle());
    }

    #[test]
    fn cancel_closes_without_inserting() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        let now = s.now;
        let actions = s.m.cancel(now);
        s.apply(actions);
        assert!(s.timer.is_none() && !s.m.active());
        s.release(N);
        s.release(VK_SPACE);
        assert_eq!(s.text, "n", "the pending space is dropped with the gesture");

        s.press(N);
        s.press(VK_SPACE);
        s.fire();
        let now = s.now;
        let actions = s.m.cancel(now);
        s.apply(actions);
        assert!(s.bar.is_none());
        s.release(N);
        assert_eq!(s.text, "nn");
    }

    #[test]
    fn shortcuts_never_start_a_gesture() {
        let mut s = Sim::new(Trigger::Space);
        s.press(VK_CONTROL);
        s.press(N);
        assert!(!s.press(VK_SPACE));
        assert!(s.timer.is_none());
        s.release(VK_SPACE);
        s.release(N);
        s.release(VK_CONTROL);

        s.press(N);
        s.press(VK_CONTROL);
        assert!(!s.press(VK_SPACE), "a modifier pressed after the letter disarms it");
    }

    #[test]
    fn modifier_during_the_wait_is_sent_after_the_space() {
        let mut s = Sim::new(Trigger::Space);
        s.press(N);
        s.press(VK_SPACE);
        s.down.insert(VK_CONTROL);
        s.now += 10;
        let key = Key {
            vk: VK_CONTROL,
            scan: 0x1D,
            extended: false,
        };
        let mods = Mods {
            blocking: true,
            ..Mods::default()
        };
        let step = s.m.on_key(
            KeyEvent {
                key,
                down: true,
                time: s.now,
                mods,
            },
            &Table,
        );
        assert!(step.swallow);
        let trigger = Key {
            vk: VK_SPACE,
            scan: 0,
            extended: false,
        };
        assert!(step.actions.contains(&Action::Inject(vec![Out::Tap(trigger), Out::KeyDown(key)])));
        assert!(s.m.idle());
    }

    #[test]
    fn keys_without_characters_never_arm() {
        let mut s = Sim::new(Trigger::Space);
        s.press(X);
        assert!(!s.press(VK_SPACE));
        assert!(s.timer.is_none());
        assert_eq!(s.text, "x ");
    }

    #[test]
    fn would_trigger_only_when_armed() {
        let mut s = Sim::new(Trigger::Space);
        let space = |s: &Sim| KeyEvent {
            key: Key {
                vk: VK_SPACE,
                scan: 0,
                extended: false,
            },
            down: true,
            time: s.now,
            mods: s.mods(),
        };
        assert!(!s.m.would_trigger(&space(&s)));
        s.press(N);
        assert!(s.m.would_trigger(&space(&s)));
        s.m.reset();
        assert!(!s.m.would_trigger(&space(&s)));
    }

    #[test]
    fn hold_mode_opens_after_the_hold_with_the_first_one_selected() {
        let mut s = Sim::new(Trigger::Hold);
        assert!(!s.press(A));
        assert_eq!(s.timer, Some(500));
        assert!(s.press(A), "repeats are swallowed in hold mode");
        s.fire();
        assert_eq!(s.selected(), Some("á"));
        s.press(VK_RIGHT);
        assert_eq!(s.selected(), Some("à"));
        s.release(A);
        assert_eq!(s.text, "à");

        let mut s = Sim::new(Trigger::Hold);
        s.press(A);
        s.fire();
        s.release(A);
        assert_eq!(s.text, "á", "released without moving: the first one");
        assert!(s.bar.is_none() && s.timer.is_none());

        let mut s = Sim::new(Trigger::Hold);
        s.press(A);
        s.fire();
        s.press(VK_ESCAPE);
        s.release(A);
        assert_eq!(s.text, "a", "Esc is the way to keep the plain letter");

        let mut s = Sim::new(Trigger::Hold);
        s.press(A);
        s.release(A);
        assert!(s.timer.is_none(), "a tap stops the timer");
        s.press(A);
        s.press(X);
        assert!(s.timer.is_none());
        assert_eq!(s.text, "aax");

        let mut s = Sim::new(Trigger::Hold);
        s.press(A);
        s.fire();
        assert!(s.press(X), "another key goes after the selected character");
        assert!(s.bar.is_none());
        assert_eq!(s.text, "áx");
    }

    #[test]
    fn every_activation_opens_with_a_choice_that_the_release_types() {
        for (trigger, key) in [
            (Trigger::Space, Some(VK_SPACE)),
            (Trigger::Arrows, Some(VK_LEFT)),
            (Trigger::Arrows, Some(VK_RIGHT)),
            (Trigger::Both, Some(VK_SPACE)),
            (Trigger::Both, Some(VK_RIGHT)),
            (Trigger::Hold, None),
        ] {
            for letter in [A, E, N] {
                let mut s = Sim::new(trigger);
                s.press(letter);
                if let Some(key) = key {
                    s.press(key);
                }
                s.fire();
                let choice = s.selected().map(str::to_string);
                assert!(choice.is_some(), "{trigger:?}: nothing selected");
                s.release(letter);
                assert_eq!(Some(s.text), choice, "{trigger:?}");
            }
        }
    }
}
