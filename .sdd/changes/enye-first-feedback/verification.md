# Verification: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Environment

- Revision: branch `feat/0.2.0-first-feedback`, pull request 5; the release is the tag `v0.2.0` on `main`.
- Relevant runtime and tool versions: Windows 11 Enterprise LTSC 2024 (build 26200), WebView2 159, Rust stable
  (the toolchain pinned by the repository), Node for the window scripts. CI: `windows-2022` and `windows-latest`.

## Evidence

<!-- One row per requirement. Result is pass, fail or skip; skip needs evidence explaining why. -->

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | `scripts/ui-check.mjs` on the release build: no `<select>` left, the list opens under its button inside the window with `combobox`/`listbox`/`option` roles, arrows, Enter, Esc, Tab and type-ahead, a button that had to be scrolled into view, contrast of the highlighted choice in a contrast theme; screenshots in light, dark and contrast looked at | pass | 65 PASS, 0 FAIL; highlighted choice in contrast theme fixed after the screenshot showed it unreadable |
| REQ-002 | `ui-check`: "sort by usage" switch on the first page saves | pass | check `"sort by usage" is on the first page too` |
| REQ-003 | `ui-check`: "just hold the letter" switch on the first page sets the trigger and goes back to the previous one | pass | two checks pass |
| REQ-004 | `enye.exe --selftest space` and `arrows`: bar next to the system caret; `gesture-test.ps1` with the option on in Notepad, a Chrome page and the Run box, with screenshots of the bar over the line; Start search falls back to the fixed position | pass | self-test PASS; bar at 6 px above the caret line in Notepad and Chrome (screenshots looked at) |
| REQ-005 | Self-test: caret found through accessibility with the system caret skipped; a window that stops answering for 1.5 s; the caret found again afterwards; slowest key | pass | three PASS; slowest key 16 ms in front of the silent window |
| REQ-006 | `ui-check` against a real agent on throwaway settings: the switch takes the icon away and `--state` still says running; `--state` after a reload with `trayIcon` false and true | pass | `tray icon no` with state `running` |
| REQ-007 | Script on throwaway settings: starting `enye.exe` again opens the settings window; `--open` opens them; `ui-check`: without the icon the page says how to come back and offers "Exit Enye", which closes the agent | pass | all true |
| REQ-008 | Script: minimising closes the window with a running agent and its icon; it stays minimised without the icon and with no agent running; a second settings window ends and restores the first | pass | five behaviours as specified. Not exercised: the "unsaved, half typed, undo pending" guards, which are a condition in the page read in review |
| REQ-009 | Unit test of the menu label in both languages and states | pass | `the_pause_entry_names_the_action_while_working_and_the_state_while_paused` |
| REQ-010 | `ui-check` with a real agent: a pause made with `enye.exe --pause` shows in the window with "Resume" within two seconds; "Resume" and "Pause" in the window reach the agent; `--pause`, `--resume`, `--state` exit codes | pass | shown in under 2000 ms; `--state` prints `stopped` with exit 1 when no agent runs |
| REQ-011 | `node scripts/check-repo.mjs` (texts in both languages); key comparison of `i18n.js`; wiki pages in both languages for settings, usage, game mode, troubleshooting, installation, privacy and build | pass | 170 keys in each language, none missing |
| REQ-012 | Private memory of the resident agent after real gestures: option off and option on; visual review of the window in light, dark, contrast and narrow | pass | 1.8 to 1.9 MB with the option off, 2.3 MB with the bar at the caret in use (limit 2.5 MB). CPU at rest measured on the installed release (see REQ-013) |
| REQ-013 | TBD | TBD | TBD |
| REQ-014 | Unit tests; self-test box that completes paths; `gesture-test.ps1` in Chrome's address bar after visiting a page twice | pass | "ñ" in the address bar with a completion |
| REQ-015 | `ui-check`: the page names the program and the reason, "Not a game" stops treating it as one; real agent with the Windows Settings app excluded and in front: `--state` says `last not listening in SystemSettings.exe excluded`; diagnostics counters after eight real gestures | pass | counters `triggers 8 bars 8 inserted 8` |
| REQ-016 | Three clean-context reviewers read the code at `550bffd` without running it; 50 findings recorded in `review.md` | pass | 46 fixed, 3 answered with their reason, 1 not verified (keys left "stuck" after locking the session) |

## Commands

<!-- One row per command declared in .sdd/project.json (test, lint, typecheck, build, format, ...).
Without a declaration, list what was run. Never invent a command. -->

| Command | Run | Result | Evidence |
| --- | --- | --- | --- |
| `cargo fmt --all -- --check` | yes | pass | no output |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | yes | pass | `Finished` |
| `cargo test --workspace --locked` | yes | pass | 73 tests in the core, 5 in the agent |
| `cargo build --release --locked` | yes | pass | `enye.exe` 752 KB, `enye-settings.exe` 4.9 MB |
| `node scripts/check-repo.mjs --private .git/info/private-terms.txt` | yes | pass | `repository rules ok (122 files, version 0.2.0)` |
| `gitleaks protect --staged --redact` | yes, before every commit | pass | `no leaks found` |
| `enye.exe --selftest space` and `arrows` | yes | pass | `RESULT ok` in both |
| `node scripts/ui-check.mjs target/release/enye-settings.exe <folder>` | yes | pass | 65 PASS |

## Quality checks

- [x] Project-native tests pass.
- [x] Lint, formatting, type checking, and build checks pass where applicable.
- [x] Secret scanning passes.
- [x] No unrelated changes are present.

## Deviations and residual risk

- The installer could not be tried on the development computer: the automatic check of that session refused a run
  that stops programs and removes folders, even in throwaway folders. It runs in CI instead
  (`scripts/install-check.ps1`, on both images), and on the development computer when the release is installed.
- The classic console with PowerShell's line editor could not be checked at the end: the check itself could not type
  there that night, with or without Enye running. It had passed earlier the same day with the same replacement.
- One keyboard self-test run out of about twenty showed a key that took 1.6 s, in the first run after the previous
  agent was asked to leave. It did not repeat. The agent now lets go of the keyboard before anything else when it
  closes; whether that was the cause is not proven.
- Known limits of the replacement are in the changelog: a field at its length limit, a second completion for the
  doubled letter, programs that ignore typed Unicode, and the sign keys.
- Not verified: modifier keys left "stuck" after locking the session (finding G-14).
- The report from the field (no accent in the Explorer search box and in a web chat) was not reproduced. The fixes for
  fields that complete what is typed and for a dropped change of window may cover it; the new diagnostics are there
  to find out on that computer.
