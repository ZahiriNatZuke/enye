# Implementation plan: Enye can run as administrator without lending its rights

## Approach

One question, asked once at start-up: is there a boundary (REQ-001)? Its answer turns on a fixed set of
restrictions. Each removes an input or an output that a program with fewer rights controls, instead of validating it:

- inputs: injected keys and the keyboard state Windows reports (REQ-005), COM from other programs (REQ-008), a
  settings file read with more rights than its writer has (REQ-004), a program file or folder that others can change
  (REQ-002), free text in the settings (REQ-006);
- outputs: disk writes (REQ-003), a child with inherited rights or environment (REQ-009, REQ-011), keys sent to a
  window that is not the gesture's (REQ-007).

"Restricted" is one switch in `enye-core` (`config::set_restricted`, replacing `set_read_only`), turned on by a
boundary or by `--selftest restricted`, never turned off. Decisions are pure functions with unit tests; the Win32
calls that feed them are thin and fail closed. Because a boundary cannot exist in CI, the restrictions are exercised
end to end there through the self-test in restricted mode, and the real thing by a script with elevation prompts and
a person at the keyboard. A clean-context adversarial review of the finished code is a gate, and the manual check is
repeated after its fixes.

What is on this branch from the attempt the review broke is kept where right (the switch, the state flag, the
settings window stepping down, the message filter) and replaced where not (the boundary question, the folder of the
settings, the environment of the child, the manual check script, the texts).

## Ordered tasks

<!-- One checklist item per task: "- [ ] T<n> — title (REQ-NNN, ...)". Close it with [x]; drop it with
"- [-] T<n> ... dropped: <reason>". Every requirement needs at least one task that is not dropped. -->

- [x] T1 — Tokens and the boundary question (REQ-001)
  - Files or modules: `crates/core/src/sys.rs` (token facts: elevation, type, integrity, UI access, account; session account; machine-wide prompt setting; the desktop program's token, re-checked), new pure `boundary(...)` in `crates/core/src/rights.rs`
  - Verification: unit tests, one row per case of REQ-001
  - Depends on: none
- [x] T2 — The protected folder (REQ-002)
  - Files or modules: `crates/core/src/rights.rs` (pure path and permission decisions), `crates/core/src/sys.rs` (security descriptor reader, known folders), `crates/agent/src/app.rs` (`run`)
  - Verification: unit tests of REQ-002; installer check (the installed folder passes)
  - Depends on: T1
- [x] T3 — Reading with the desktop's rights; nothing written; no counts from disk (REQ-003, REQ-004)
  - Files or modules: `crates/core/src/sys.rs` (impersonation guard), `crates/core/src/config.rs` (reader for a file on disk, bounded; restricted load), `crates/core/src/usage.rs`, `crates/agent/src/app.rs` (no read on the hook thread)
  - Verification: unit tests; `--selftest restricted`
  - Depends on: T1
- [x] T4 — Keys of the keyboard only (REQ-005)
  - Files or modules: `crates/core/src/keys.rs` or new `held.rs` (pure key table), `crates/agent/src/app.rs` (hook, `mods`, `tick`, `forget_released`, desktop switch, 15-second cap), `crates/agent/src/win.rs`
  - Verification: unit tests of the table; `--selftest restricted`; manual typed gesture
  - Depends on: T1
- [x] T5 — One-letter own characters (REQ-006)
  - Files or modules: `crates/core/src/config.rs` (`restrict`), applied in `init` and `reloaded`
  - Verification: unit test with the upper-case traps
  - Depends on: none
- [x] T6 — Every group of keys goes to the window of the gesture (REQ-007)
  - Files or modules: `crates/agent/src/app.rs` (`send`, `run_actions`, the waiting phase), `crates/agent/src/selftest.rs` (new case)
  - Verification: self-test `space` and `arrows` with the new case; `gesture-test.ps1` on Notepad, a browser page and address bar, Start search, Explorer
  - Depends on: none
- [x] T7 — No accessibility; self-test refused with a boundary; restricted self-test (REQ-008, REQ-012)
  - Files or modules: `crates/agent/src/app.rs` (an entry that delivers a key as if from the keyboard, used by the self-test only), `crates/agent/src/caret.rs`, `crates/agent/src/main.rs`, `crates/agent/src/selftest.rs` (injected gesture ignored; in-process gesture opens the bar; no `caret` thread, no `oleacc.dll`; read while impersonating a copy of its own token), `.github/workflows/ci.yml`
  - Verification: `--selftest restricted` locally and in CI on both images
  - Depends on: T3, T4, T5
- [x] T8 — The settings window with the desktop's rights; messages; coexistence; state (REQ-009, REQ-010, REQ-011, REQ-013, REQ-019)
  - Files or modules: `crates/core/src/sys.rs` (`spawn_as_desktop_user`: token checks, `CreateEnvironmentBlock`, working folder, desktop), `crates/agent/src/app.rs` (`open_settings` one at a time, `run` with a copy already running), `crates/settings/src/main.rs`, `crates/settings/ui/`
  - Verification: layout tests; manual check
  - Depends on: T1
- [x] T9 — Findings of the full sweep (REQ-018)
  - Files or modules: `crates/agent/src/app.rs` (usage removal, end of session), `crates/settings/`, `scripts/install.ps1`, `.github/workflows/`
  - Verification: `ui-check`, CI
  - Depends on: none
- [x] T10 — Installer for all users and its check (REQ-014)
  - Files or modules: `scripts/install.ps1` (module path limited to the system's), `scripts/install-check.ps1`, `crates/agent/src/main.rs` (`--check-folder`)
  - Verification: installer check in CI
  - Depends on: T2
- [ ] T11 — Manual check with elevation prompts and a person at the keyboard, rewritten (REQ-002, REQ-003, REQ-004, REQ-005, REQ-009, REQ-010, REQ-011, REQ-012, REQ-013, REQ-019)
  - Files or modules: `scripts/elevated-check.ps1`
  - Verification: run on the owner's PC with the owner accepting the prompts and typing the gesture
  - Depends on: T1 to T8, T10
- [x] T12 — Documentation in both languages and the promises, rewritten (REQ-015)
  - Files or modules: `docs/wiki/`, `SECURITY.md`, `README.md`, `README.es.md`, `CHANGELOG.md`, `docs/portable-readme.txt`
  - Verification: review; `check-repo`
  - Depends on: T1 to T10
- [ ] T13 — Adversarial security review of the finished code, findings fixed, manual check repeated (REQ-016)
  - Files or modules: `.sdd/changes/enye-administrator-mode/review.md`
  - Verification: the review's report; re-check of each fix; T11 again
  - Depends on: T1 to T12
- [ ] T14 — Version 0.3.0: pull request, CI, tag, release, verification, install, wiki (REQ-017)
  - Files or modules: version files
  - Verification: as for 0.2.0
  - Depends on: T13

## Test strategy

- Unit: the boundary decision (every row of REQ-001), the path and permission decisions, the own-characters restriction, the switch, the key table, the bounded reader, the state round trip, sizes and offsets of the FFI structures.
- Integration: self-test through the real hook in `space`, `arrows` and `restricted`, `ui-check`, `window-check`, installer check with the all-users path (CI, both images).
- End-to-end or manual: `scripts/elevated-check.ps1` on a real desktop with elevation prompts and a person typing; `gesture-test.ps1` on real programs for REQ-007.
- Security and secret scanning: three clean-context reviews done (two security, one of this plan), one more on the finished code; gitleaks and `check-repo` before every commit.

## Migration and compatibility

- Without a boundary nothing changes for the user except REQ-007 (keys are held back if the window changed mid-gesture) and the sweep fixes.
- 0.2.0 allowed running elevated from anywhere. From 0.3.0 that start is refused outside a protected folder, with the way to fix it. Stated in the changelog.
- The published state gains one flag letter; older readers ignore unknown letters.
- Rollback: a new version. 0.2.0 is not recommended for elevated use in any text.

## Plan review

- [x] Every requirement maps to at least one task and verification step.
- [x] Risky or destructive operations have safeguards and rollback.
- [x] Dependencies and configuration changes are explicit.
- [x] The plan does not include unrelated work.

Reviewed twice by a clean-context plan reviewer (2027-01-02). First pass: not approved, eleven blocking points
(the settings folder still chosen by the attacker, the elevated installer, every key Enye sends and not only the
text, upper-case forms, false negatives of the boundary, the keyboard state, folder permissions, the message list,
another account, the main scenario unverified, two copies at once). Second pass, after the rewrite: approved with
eight text changes, all applied: the name of the setting in REQ-001; path before impersonation, no library loaded,
fixed disk only and a time limit in REQ-004; Caps Lock from Windows and the table cleared with the hook in REQ-005;
what the restricted self-test really does in REQ-003, 004, 008, 012; the installer with an Enye running and on
failure, owner, `--check-folder` and how to get the script in REQ-014 and REQ-015; the junction case in the manual
check; the upper-case rule, the system messages and the token of the running copy in REQ-006, 010, 019.
One point of the reviewer is answered, not followed: the manual check does not change `User Shell Folders`,
because REQ-004 works the path out by the normal rule and never asks Windows for that folder.
