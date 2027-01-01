//! Platform-independent logic of Enye: configuration, character tables, the gesture state machine
//! and game classification. Only `sys` touches the Windows API.

pub mod config;
pub mod game;
pub mod import;
pub mod keys;
pub mod machine;
pub mod tables;
pub mod usage;

#[cfg(windows)]
pub mod sys;

/// Window class of the resident agent; the settings window uses it to find the agent.
pub const AGENT_WINDOW_CLASS: &str = "EnyeAgentWindow";
/// `WM_APP + 1`: the configuration file changed, reload it.
pub const MSG_RELOAD: u32 = 0x8000 + 1;
