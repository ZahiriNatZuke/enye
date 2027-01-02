# Implementation plan: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Approach

- **Two new fields in `config.json`**, both optional with defaults, version unchanged: `atCaret` (false) and
  `trayIcon` (true). The bar at the caret is a switch and not a tenth position, so the fixed position stays as the
  stated fallback for programs that report no caret.
- **Where the bar goes is a pure function in the core** (`place::at_caret`), tested with a simulated screen; `bar.rs`
  only feeds it the caret, the size of the bar and the work area of the caret's monitor.
- **Finding the caret in two steps.** `GetGUIThreadInfo` first: it reads from the system and costs nothing, so it runs
  on the keyboard thread when the bar is about to show. If it reports none, the accessibility caret is asked on a
  second thread, started the first time it is needed and only while the option is on. The request is sent when the
  gesture starts (the hold timer is armed), so the answer is usually there when the bar shows; if it arrives later, the
  bar moves once. The keyboard thread never waits.
- **The agent answers a state query and takes three commands** by window message, next to the existing reload:
  state (running, paused, disabled, held back by game mode, icon shown), pause, resume, open settings. The command
  line (`--pause`, `--resume`, `--state`) and the settings window use the same two helpers in `sys.rs`.
- **Pause stays a state of the running agent**, not a setting: it ends when Enye restarts, as today. The window shows
  it and can end it; the persistent switch is still "Activar Enye".
- **The drop-down is one function**, `select()`, with the same signature as today: a button with the value and a
  list in a layer of the page. The four places that use it do not change.
- **Minimise to tray** is the window closing itself on minimise when the agent runs and shows its icon.

## Ordered tasks

- [ ] T1 — Core: new configuration fields, placement function with tests, state and command messages with their helpers (REQ-004, REQ-006, REQ-010)
  - Files or modules: `crates/core/src/config.rs`, `place.rs` (new), `lib.rs`, `sys.rs`
  - Verification: `cargo test -p enye-core`
  - Depends on: none
- [ ] T2 — Agent: caret lookup on two steps and bar anchored to it (REQ-004, REQ-005)
  - Files or modules: `crates/agent/src/caret.rs` (new), `bar.rs`, `app.rs`, `win.rs`
  - Verification: `enye.exe --selftest space` with a new check; manual in Notepad and Edge
  - Depends on: T1
- [ ] T3 — Agent: optional tray icon, menu label, state and commands, second launch opens the settings, command-line options (REQ-006, REQ-007, REQ-009, REQ-010)
  - Files or modules: `crates/agent/src/app.rs`, `main.rs`, `win.rs`
  - Verification: unit test of the label; `--state`, `--pause`, `--resume` against a running agent
  - Depends on: T1
- [ ] T4 — Settings backend: agent state, pause and resume commands, minimise to tray (REQ-008, REQ-010)
  - Files or modules: `crates/settings/src/main.rs`
  - Verification: through T6 and T7
  - Depends on: T1
- [ ] T5 — Window: own drop-down (REQ-001)
  - Files or modules: `crates/settings/ui/app.js`, `app.css`, `i18n.js`
  - Verification: `node scripts/ui-check.mjs`
  - Depends on: none
- [ ] T6 — Window: switches for the caret and the tray icon, pause state and notice, entries for the two existing options, texts in both languages (REQ-002, REQ-003, REQ-004, REQ-006, REQ-010, REQ-011)
  - Files or modules: `crates/settings/ui/app.js`, `app.css`, `i18n.js`
  - Verification: `node scripts/ui-check.mjs`
  - Depends on: T4, T5
- [ ] T7 — Checks: new window checks (drop-down, entries, pause with an agent on a throwaway configuration, minimise), self-test check for the caret, Impeccable review of the window, measurement at rest (REQ-001, REQ-002, REQ-003, REQ-005, REQ-008, REQ-010, REQ-012)
  - Files or modules: `scripts/ui-check.mjs`, `crates/agent/src/selftest.rs`, `.github/workflows/ci.yml`
  - Verification: the checks themselves, locally and on both CI images
  - Depends on: T2, T3, T6
- [ ] T8 — Guide in both languages, READMEs, changelog, screenshots (REQ-011)
  - Files or modules: `docs/wiki/*`, `README*.md`, `CHANGELOG.md`, `docs/images/*`, `docs/portable-readme.txt`
  - Verification: `node scripts/check-repo.mjs`
  - Depends on: T6
- [ ] T9 — Version 0.2.0: pull request, tag, release, verification, install on the owner's PC, wiki (REQ-013)
  - Files or modules: `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `enye.rc`, `enye.manifest`
  - Verification: as for 0.1.2
  - Depends on: T7, T8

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

- [ ] Every requirement maps to at least one task and verification step.
- [ ] Risky or destructive operations have safeguards and rollback.
- [ ] Dependencies and configuration changes are explicit.
- [ ] The plan does not include unrelated work.
