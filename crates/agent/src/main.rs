//! Enye: hold a letter and press the trigger to pick an accented character.
#![windows_subsystem = "windows"]

mod app;
mod bar;
mod caret;
mod selftest;
mod win;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        win::attach_parent_console();
    }
    let code = match args.first().map(String::as_str) {
        None => app::run(false),
        // What the shortcut in the Start menu runs: start Enye if it is not running, and show the settings.
        Some("--open") => app::run(true),
        Some("--version") => {
            println!("enye {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("--check-game") => app::check_game(args.get(1).map(String::as_str).unwrap_or_default()),
        Some("--selftest") => selftest::run(args.get(1).map(String::as_str)),
        Some("--probe") => selftest::probe(&args[1..]),
        // Exit code 0 if a running agent received the request, 1 if there is none.
        Some("--reload") => i32::from(!enye_core::sys::notify_agent()),
        Some("--quit") => i32::from(!enye_core::sys::close_agent()),
        Some("--pause") => i32::from(!enye_core::sys::agent_command(enye_core::CMD_PAUSE)),
        Some("--resume") => i32::from(!enye_core::sys::agent_command(enye_core::CMD_RESUME)),
        Some("--state") => app::print_state(),
        Some(other) => {
            eprintln!("unknown option {other}; use --version, --open, --state, --pause, --resume, --reload, --quit, --check-game <exe path>, --selftest [space|arrows] or --probe [space|arrows] [letter] [hold ms]");
            64
        }
    };
    std::process::exit(code);
}
