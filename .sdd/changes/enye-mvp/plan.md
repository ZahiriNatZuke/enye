# Implementation plan: Enye: selector de acentos ligero para Windows

## Approach

Rust workspace with three crates:

- `crates/core`: state machine, character tables, config, usage counters, game classification. Time and key events are
  inputs, so every typing race is a plain unit test. Its `sys` module holds the few registry and window calls.
- `crates/agent` (`enye.exe`, resident): one thread with the keyboard hook, the bar, the tray icon and foreground
  tracking. Win32 is declared by hand (no `windows` crate): fewer dependencies and a smaller binary.
- `crates/settings` (`enye-settings.exe`, on demand): Tauri window with static HTML/CSS/JS, no npm packages, styled
  after Windows 11 Settings.

Decisions (revised after plan review 1):

- **Injection happens inside the hook call.** Windows delivers physical keys to a low-level hook one at a time and
  waits for the answer, so nothing physical can slip between what the hook swallows and what it sends. Own events
  carry a tag and return before any state is touched, because `SendInput` re-enters the hook.
- **Single thread, with rules.** State lives in a `RefCell` that is never borrowed across a call that can re-enter
  (`SendInput`, `TrackPopupMenu`, `SetWindowPos`, `MessageBoxW`); the hook uses `try_borrow_mut` and lets the key
  through if it fails. The hook path does no disk or registry work: usage is saved from a posted message. The hook is
  reinstalled on every foreground change while idle, which also recovers from a silent removal by Windows.
- **Every swallowed key-down is paired.** Its repeats and its key-up are swallowed too, unless the key was sent again.
  A key whose key-up never arrives stops being tracked after 1.1 s.
- **Auto-repeat.** Letters repeated before the trigger are typed as usual and only the last one is replaced. Repeats
  of Space or the arrows do not move the selection. In `hold` mode the repeats of the letter are swallowed.
- **Leaving mid-gesture** (game comes to front, pause, lock): the bar closes, nothing is inserted, the state resets.
- **Games.** Excluded list, Windows list of games and library folders are checked when the foreground changes;
  exclusive full screen is asked to Windows at the moment of activation, so Alt+Enter needs no event. Window size is
  not used (the desktop, F11 and videos would match). A process whose path cannot be read is allowed.
- **Bar.** Opaque no-activate popup painted with GDI on a memory bitmap (alpha unused), rounded by DWM on Windows 11.

## Ordered tasks

- [x] T1 — Core: config, tables, usage and PowerToys import (REQ-005, REQ-009)
  - Files or modules: `crates/core`
  - Verification: `cargo test -p enye-core`
  - Depends on: none
- [x] T2 — Core: gesture state machine (REQ-001, REQ-002, REQ-003)
  - Files or modules: `crates/core/src/machine.rs`
  - Verification: `cargo test -p enye-core`
  - Depends on: T1
- [x] T3 — Agent: hook, injection, bar, tray, reload and single instance (REQ-001, REQ-003, REQ-006, REQ-008)
  - Files or modules: `crates/agent`
  - Verification: end-to-end run against a real text window, arrow trigger so PowerToys does not react
  - Depends on: T2
- [x] T4 — Agent: game detection and hook removal (REQ-007)
  - Files or modules: `crates/core/src/game.rs`, `crates/agent/src/foreground.rs`
  - Verification: unit tests and `enye.exe --check-game <path>`
  - Depends on: T3
- [x] T5 — Settings window, custom characters editor and PowerToys import (REQ-005, REQ-006, REQ-009)
  - Files or modules: `crates/settings`
  - Verification: screenshots and live reload
  - Depends on: T1, T3
- [x] T6 — Measurement, security review and packaging script (REQ-004, REQ-008)
  - Files or modules: `scripts/`
  - Verification: memory and CPU figures in `verification.md`
  - Depends on: T3, T4, T5

## Test strategy

- Unit: state machine (false start, rollover, repeat, lost key-up, modifiers), tables, config, import, classification.
- Integration: `enye.exe --selftest` types into its own window through the real hook, sending its keys without Enye's
  tag so the hook treats them as physical. It runs with the arrow and the Space trigger, only if that window gets the
  focus, and checks struct sizes and the `SendInput` return value. `enye.exe --probe` does the gesture from a second
  process against the resident agent (normal, excluded application, game folder, game mode off, disabled).
- The Space run needs PowerToys Quick Accent closed: with it open both tools react and the fast-typing case is reported
  as unverified, not as passed. The user authorised closing PowerToys for the tests on 2027-01-01.
- End-to-end or manual: settings window screenshots, reload, measurement at rest and after showing the bar.
- Security and secret scanning: Socket score of direct dependencies, security reviewer on the agent.

## Migration and compatibility

- PowerToys settings are only read. Nothing is installed or set to start with Windows without the user's choice.
- Rollback: close Enye, delete its folder, `%APPDATA%\Enye` and the `Enye` value of the HKCU Run key; PowerToys stays as it was.

## Plan review

- [x] Every requirement maps to at least one task and verification step.
- [x] Risky or destructive operations have safeguards and rollback.
- [x] Dependencies and configuration changes are explicit.
- [x] The plan does not include unrelated work.
