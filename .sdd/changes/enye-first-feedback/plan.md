# Implementation plan: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Approach

- **Two new fields in `config.json`**, both optional with defaults, version unchanged: `atCaret` (false) and
  `trayIcon` (true). The bar at the caret is a switch and not a tenth position, so the fixed position stays as the
  stated fallback for programs that report no caret. A 0.1.x that saves the file drops both fields; 0.2.0 then reads
  the defaults again.
- **Where the bar goes is a pure function in the core** (`place::at_caret`), tested with a simulated screen; `bar.rs`
  only feeds it the caret, the size of the bar and the work area of the caret's monitor.
- **Finding the caret, all of it when the bar is about to show** (`Action::Show` only comes from `tick`, that is from
  the timer message, never from inside the hook):
  1. `GetGUIThreadInfo`: it reads from the system, costs nothing and never leaves the process.
  2. If it reports none, the bar is shown at the fixed position and a request goes to a second thread, which asks the
     accessibility caret of the focused window (`hwndFocus`, else the active window). Its answer is posted to the
     agent's window with the number of the gesture and the window it was asked for; the bar moves once, and only if
     that gesture is still the one on screen.
  - Rules of the second thread: it is created the first time it is needed and only with the option on; one thread and
    one pending request at most (a newer request replaces the waiting one; while a call is in flight nothing else is
    sent); COM in `COINIT_MULTITHREADED`; `oleacc.dll` and `ole32.dll` are loaded by that thread from System32
    (`LOAD_LIBRARY_SEARCH_SYSTEM32`), so the agent carries neither with the option off; the object is released before
    the thread ends; the agent never joins it at exit; no `unwrap` in it (the release build aborts on panic).
- **The agent publishes its state in the title of its hidden window and takes three commands by window message.**
  Reading the title of another program's window sends it no message, so the asker can never be held up by the agent
  nor hold it up; there is no query message at all. The title carries a format number (a 0.1.x agent has the plain
  title and reads as "running, older version"; no window reads as "stopped"), then: paused, turned on, tray icon
  shown, listening right now, and the last program in which Enye did not listen with the reason (excluded, game,
  exclusive full screen) and its file name. That last part answers REQ-015. The commands (pause, resume, open the
  settings) are posted messages whose numbers live in `enye_core::lib.rs` from `WM_APP + 16`.
- **Pause stays a state of the running agent**, not a setting: it ends when Enye restarts, as today.
- **The window looks at that title once a second while it is visible.** An answer older than the last pause or
  resume the user asked for is dropped; the page is redrawn only when the state changes, because a redraw closes an
  open drop-down and cuts a slider drag.
- **Second launch.** A second `enye.exe` gives the resident the right to take the foreground
  (`AllowSetForegroundWindow`) and posts "open settings"; it never opens the window itself, because a portable copy
  would then edit another configuration. With the icon hidden the General page says how to open the settings (start
  Enye again) and how to exit (`enye.exe --quit`, or show the icon again). The icon is added or removed on reload and
  the option is respected when the Explorer restarts (`TaskbarCreated`).
- **The drop-down is one function**, `select()`, with the same signature as today: a button with the value (with
  `data-fid` and the description of its card) and a list in a layer of the page whose options are not buttons.
- **Minimise to tray** is the window closing itself on minimise when the agent runs and shows its icon, after saving
  what is pending; it does not close in the cases listed in the specification.
- **Replacing the letter** (already done, REQ-014): the letter once more, two backspaces, the character.
- **Checks that need a resident agent** start their own on a throwaway configuration. If an agent already runs they
  are skipped (and reported as skipped, which is not evidence); the script never closes an agent it did not start and
  always closes its own, also on error or timeout. Locally: quit the installed agent, run, start it again.

## Ordered tasks

- [x] T0 — Replace the letter also where a suggestion is selected; self-test with a box that completes; `scripts/gesture-test.ps1` (REQ-014)
  - Files or modules: `crates/core/src/machine.rs`, `crates/agent/src/app.rs`, `selftest.rs`, `win.rs`, `scripts/gesture-test.*`
  - Verification: unit tests; `enye.exe --selftest space|arrows`; `gesture-test.ps1` in the address bar with completion
  - Depends on: none
- [x] T1 — Core: new configuration fields, placement function with tests, message numbers, state and command helpers (REQ-004, REQ-006, REQ-010, REQ-015)
  - Files or modules: `crates/core/src/config.rs`, `place.rs` (new), `lib.rs`, `sys.rs`
  - Verification: `cargo test -p enye-core`
  - Depends on: none
- [x] T2 — Agent: caret lookup in two steps with its second thread, bar anchored to it, late answers dropped (REQ-004, REQ-005)
  - Files or modules: `crates/agent/src/caret.rs` (new), `bar.rs`, `app.rs`, `win.rs`, `selftest.rs`
  - Verification: self-test cases: caret of the own box (Win32), the same forced through accessibility, a window on another thread that does not answer; manual in Notepad and Edge
  - Depends on: T1
- [x] T3 — Agent: optional tray icon (reload, Explorer restart), menu label, state and commands, second launch, `--pause`, `--resume`, `--state` (REQ-006, REQ-007, REQ-009, REQ-010, REQ-015)
  - Files or modules: `crates/agent/src/app.rs`, `main.rs`, `win.rs`
  - Verification: unit test of the label and of the state bits; `--state`, `--pause`, `--resume` and a second launch against a test agent
  - Depends on: T1
- [x] T4 — Settings backend: agent state, pause and resume, foreground program, minimise to tray (REQ-008, REQ-010, REQ-015)
  - Files or modules: `crates/settings/src/main.rs`
  - Verification: through T5 and T6
  - Depends on: T1
- [x] T5 — Window: own drop-down, with `ui-check.mjs` and `shots.mjs` moved to it (REQ-001)
  - Files or modules: `crates/settings/ui/app.js`, `app.css`, `i18n.js`, `scripts/ui-check.mjs`, `scripts/shots.mjs`
  - Verification: `node scripts/ui-check.mjs`
  - Depends on: none
- [x] T6 — Window: switches for the caret and the tray icon, state under the name and notices (paused, not listening here and why), entries for the two existing options, texts in both languages, with their checks; the checks find controls by name, not by position (REQ-002, REQ-003, REQ-004, REQ-006, REQ-010, REQ-011, REQ-015)
  - Files or modules: `crates/settings/ui/app.js`, `app.css`, `i18n.js`, `scripts/ui-check.mjs`
  - Verification: `node scripts/ui-check.mjs`, with its own agent for the state checks
  - Depends on: T3, T4, T5
- [x] T7 — Checks of the whole: minimise (the script minimises with `ShowWindow` through PowerShell, on a window of its own), Impeccable review of the window, measurement at rest of the built agent with the caret option off and on (REQ-005, REQ-008, REQ-012)
  - Files or modules: `scripts/ui-check.mjs`, `.github/workflows/ci.yml`
  - Verification: the checks themselves, locally and on both CI images
  - Depends on: T2, T3, T6
- [x] T8 — Blind functional review: three clean-context reviewers, every finding fixed or answered (REQ-016)
  - Files or modules: whatever the findings touch
  - Verification: table of findings in `review.md` with the outcome of each; the checks again
  - Depends on: T0
- [x] T9 — Guide in both languages, READMEs, changelog, screenshots (REQ-011)
  - Files or modules: `docs/wiki/*`, `README*.md`, `CHANGELOG.md`, `docs/images/*`, `docs/portable-readme.txt`
  - Verification: `node scripts/check-repo.mjs`
  - Depends on: T6, T8
- [x] T10 — Version 0.2.0: pull request, tag, release, verification, install on the owner's PC with the measurement at rest repeated, wiki (REQ-012, REQ-013)
  - Files or modules: `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `enye.rc`, `enye.manifest`
  - Verification: as for 0.1.2
  - Depends on: T7, T9
- [x] T11 — Fix what the result and security reviews found after the release (REQ-001, REQ-002, REQ-003, REQ-004, REQ-008, REQ-012, REQ-015)
  - Files or modules: `crates/agent/src/app.rs`, `crates/core/src/sys.rs`, `crates/settings/ui/`, `scripts/window-check.ps1`, `.github/workflows/ci.yml`
  - Verification: unit tests, self-test, `ui-check`, `window-check`, CI on both images
  - Depends on: T10
- [x] T13 — Bar size: small, medium, large (REQ-017)
  - Files or modules: `crates/core/src/config.rs` (`BarSize`), `crates/agent/src/bar.rs`, `crates/agent/src/app.rs`, `crates/settings/ui/`, `crates/agent/src/selftest.rs`, `scripts/ui-check.mjs`, `docs/wiki/`
  - Verification: unit test, self-test in the three modes, `ui-check`, design review of the new card
  - Depends on: none
- [x] T12 — Publish the fixes of T11 (REQ-013): they went out in 0.3.0, as the owner decided, with the administrator mode and the bar size
  - Files or modules: version files, `CHANGELOG.md`
  - Verification: as for 0.2.0
  - Depends on: T11 and the owner's decision: he asked for a single new version, and 0.2.0 is already out

## Test strategy

- Unit: placement (above, below, clamped left and right, caret on another monitor, empty caret), configuration defaults
  and round trip of the new fields, tray label, state bits.
- Integration: `enye.exe --selftest space|arrows` with the caret option on and off; `--state`, `--pause`, `--resume`.
- End-to-end or manual: `scripts/ui-check.mjs` driving the real window, with a real agent on a throwaway configuration
  for the pause checks (only when no resident agent runs: locally the resident one is quit first and started again
  after); by hand, Notepad and Edge for the caret, and the tray menu.
- Security and secret scanning: `check-repo.mjs --private`, gitleaks, `cargo deny` in CI; a focused security review of
  the accessibility call and the new messages.

## Migration and compatibility

- No migration. Both directions of reading an older or newer `config.json` work through serde defaults.
- The new command-line options are additions; the existing ones do not change.
- Rollback is installing 0.1.2 again: it ignores the new fields.

## Plan review

- [x] Every requirement maps to at least one task and verification step.
- [x] Risky or destructive operations have safeguards and rollback.
- [x] Dependencies and configuration changes are explicit.
- [x] The plan does not include unrelated work.

Reviewed in `plan-review-1.md` (verdict: revise). Its fifteen findings are answered in this version of the plan; the
table there says where.
