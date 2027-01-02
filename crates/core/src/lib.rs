//! Platform-independent logic of Enye: configuration, character tables, the gesture state machine
//! and game classification. Only `sys` touches the Windows API.

pub mod config;
pub mod game;
pub mod import;
pub mod keys;
pub mod machine;
pub mod place;
pub mod rights;
pub mod status;
pub mod tables;
pub mod usage;

#[cfg(windows)]
pub mod sys;
#[cfg(windows)]
pub mod token;

/// Window class of the resident agent; the settings window uses it to find the agent.
pub const AGENT_WINDOW_CLASS: &str = "EnyeAgentWindow";
// Messages other programs post to the agent's window. Numbers below `WM_APP + 16` are the agent's own.
/// `WM_APP + 1`: the configuration file changed, reload it.
pub const MSG_RELOAD: u32 = 0x8000 + 1;
/// `WM_APP + 16`: do what `wparam` says (`CMD_*`).
pub const MSG_COMMAND: u32 = 0x8000 + 16;
/// `WM_APP + 999`: a message no Enye handles. Windows refuses to deliver it to a window of a
/// program with more rights than the sender, which is how a program without them learns that.
pub const MSG_NOTHING: u32 = 0x8000 + 999;
pub const CMD_PAUSE: usize = 1;
pub const CMD_RESUME: usize = 2;
pub const CMD_OPEN_SETTINGS: usize = 3;
/// Publish the state again, with the counts as they are now.
pub const CMD_PUBLISH: usize = 4;
