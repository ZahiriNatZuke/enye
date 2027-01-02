//! What the resident agent tells other programs about itself.
//!
//! The agent keeps it in the title of its hidden window. Reading the title of a window of another
//! program sends it no message, so the settings window can ask once a second and can never be held
//! up by the agent, or hold it up.

const PREFIX: &str = "Enye agent";
const FORMAT: &str = "2";
const MAX_PROGRAM: usize = 80;

/// Why Enye was not listening in a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// In the user's list of excluded applications.
    Excluded,
    /// Windows has it in its list of games.
    WindowsGame,
    /// It lives in a folder of games.
    GameFolder,
    /// It had the screen in exclusive full screen.
    Fullscreen,
}

impl Held {
    pub fn code(self) -> &'static str {
        match self {
            Held::Excluded => "excluded",
            Held::WindowsGame => "windows-game",
            Held::GameFolder => "game-folder",
            Held::Fullscreen => "fullscreen",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        [Held::Excluded, Held::WindowsGame, Held::GameFolder, Held::Fullscreen]
            .into_iter()
            .find(|h| h.code() == code)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Status {
    /// Paused from the tray menu or the command line; ends when Enye restarts.
    pub paused: bool,
    /// The "Enable Enye" setting.
    pub enabled: bool,
    pub tray_icon: bool,
    /// The keyboard hook is installed right now.
    pub listening: bool,
    /// It runs as administrator: it works inside elevated windows and writes nothing to disk.
    pub elevated: bool,
    /// As administrator, there was nothing to read the settings as (the desktop belongs to
    /// another account, or is not there yet): it works with the factory settings.
    pub factory: bool,
    /// The last program in which Enye did not listen, and why. File name only.
    pub held: Option<(Held, String)>,
    /// What has happened since Enye started. Counts only: nothing of what was typed.
    pub counts: Counts,
}

/// Enough to tell where a gesture that "does nothing" stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Counts {
    /// The trigger arrived while a letter was held.
    pub triggers: u32,
    /// The bar was shown.
    pub bars: u32,
    /// A character was inserted.
    pub picks: u32,
    /// A gesture was dropped because another window came to the front.
    pub focus_lost: u32,
    /// A gesture was refused because a program had the screen in exclusive full screen.
    pub fullscreen: u32,
}

/// What a look at the agent's window says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Agent {
    Stopped,
    /// A version that does not publish its state (0.1.x).
    Older,
    Running(Status),
}

/// Only what can be shown and cannot break the format.
fn clean_program(name: &str) -> String {
    // Without the marks that change the direction of text: a name must read as what it is.
    name.chars()
        .filter(|c| !c.is_control() && *c != '|' && !crate::config::is_direction_control(*c))
        .take(MAX_PROGRAM)
        .collect()
}

impl Status {
    pub fn to_title(&self) -> String {
        let flags: String = [
            (self.paused, 'p'),
            (self.enabled, 'e'),
            (self.tray_icon, 't'),
            (self.listening, 'l'),
            (self.elevated, 'a'),
            (self.factory, 'f'),
        ]
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, c)| *c)
        .collect();
        let (why, program) = match &self.held {
            Some((held, program)) => (held.code(), clean_program(program)),
            None => ("", String::new()),
        };
        let c = self.counts;
        format!(
            "{PREFIX}|{FORMAT}|{flags}|{why}|{program}|{},{},{},{},{}",
            c.triggers, c.bars, c.picks, c.focus_lost, c.fullscreen
        )
    }
}

/// `title` is the title of the agent's window, or `None` if there is no such window.
pub fn read(title: Option<&str>) -> Agent {
    let Some(title) = title else {
        return Agent::Stopped;
    };
    let mut parts = title.split('|');
    if parts.next() != Some(PREFIX) || parts.next() != Some(FORMAT) {
        return Agent::Older;
    }
    let (Some(flags), Some(why), Some(program)) = (parts.next(), parts.next(), parts.next()) else {
        return Agent::Older;
    };
    let held = Held::from_code(why).map(|held| (held, clean_program(program)));
    let mut numbers = parts.next().unwrap_or_default().split(',').map(|n| n.parse::<u32>().unwrap_or(0));
    let mut next = || numbers.next().unwrap_or(0);
    let counts = Counts {
        triggers: next(),
        bars: next(),
        picks: next(),
        focus_lost: next(),
        fullscreen: next(),
    };
    Agent::Running(Status {
        paused: flags.contains('p'),
        enabled: flags.contains('e'),
        tray_icon: flags.contains('t'),
        listening: flags.contains('l'),
        elevated: flags.contains('a'),
        factory: flags.contains('f'),
        held,
        counts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_survives_the_round_trip() {
        let status = Status {
            paused: true,
            enabled: true,
            tray_icon: false,
            listening: false,
            elevated: true,
            factory: true,
            held: Some((Held::WindowsGame, "Some Game.exe".to_string())),
            counts: Counts {
                triggers: 12,
                bars: 9,
                picks: 7,
                focus_lost: 2,
                fullscreen: 1,
            },
        };
        assert_eq!(read(Some(&status.to_title())), Agent::Running(status));
        let plain = Status {
            enabled: true,
            tray_icon: true,
            listening: true,
            ..Status::default()
        };
        assert_eq!(plain.to_title(), "Enye agent|2|etl|||0,0,0,0,0");
        assert_eq!(read(Some(&plain.to_title())), Agent::Running(plain));
    }

    #[test]
    fn no_window_is_stopped_and_an_old_title_is_an_older_version() {
        assert_eq!(read(None), Agent::Stopped);
        assert_eq!(read(Some("Enye agent")), Agent::Older);
        assert_eq!(read(Some("")), Agent::Older);
        assert_eq!(read(Some("Enye agent|9|x")), Agent::Older, "a format from the future");
    }

    #[test]
    fn a_program_name_cannot_break_the_format() {
        let status = Status {
            held: Some((Held::Excluded, "we|ird\u{7}.exe".to_string())),
            ..Status::default()
        };
        let Agent::Running(back) = read(Some(&status.to_title())) else {
            panic!("not read back");
        };
        assert_eq!(back.held, Some((Held::Excluded, "weird.exe".to_string())));
        let long = Status {
            held: Some((Held::GameFolder, "a".repeat(500))),
            ..Status::default()
        };
        assert!(long.to_title().chars().count() < 120);
    }
}
