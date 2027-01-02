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
| REQ-002 | `ui-check`: "sort by usage" switch on the first page saves, and its link opens the Bar page | pass after 0.2.0 | in 0.2.0 the entry had the switch and no control that opened its page (result review, H-1). Fixed on `main` after the release: check `both entries lead to the page where the setting lives` |
| REQ-003 | `ui-check`: "just hold the letter" switch on the first page sets the trigger and goes back to the previous one; the entry says the activation key in use and its link opens Activation | pass after 0.2.0 | in 0.2.0 the entry had neither the key in use nor the link (H-1). Fixed on `main` after the release: checks `the entry for "just hold the letter" says the activation key in use` and `both entries lead to the page...` |
| REQ-004 | `enye.exe --selftest space` and `arrows`: bar next to the system caret; `gesture-test.ps1` with the option on in Notepad, a Chrome page and the Run box, with screenshots of the bar over the line; Start search falls back to the fixed position | pass | self-test PASS; bar at 6 px above the caret line in Notepad and Chrome (screenshots looked at) |
| REQ-005 | Self-test: caret found through accessibility with the system caret skipped; a window that stops answering for 1.5 s; the caret found again afterwards; slowest key | pass | three PASS; slowest key 16 ms in front of the silent window |
| REQ-006 | `ui-check` against a real agent on throwaway settings: the switch takes the icon away and `--state` still says running; `--state` after a reload with `trayIcon` false and true | pass | `tray icon no` with state `running` |
| REQ-007 | Script on throwaway settings: starting `enye.exe` again opens the settings window; `--open` opens them; `ui-check`: without the icon the page says how to come back and offers "Exit Enye", which closes the agent | pass | all true |
| REQ-008 | Script: minimising closes the window with a running agent and its icon; it stays minimised without the icon and with no agent running; a second settings window ends and restores the first | pass | five behaviours as specified. Not exercised: the "unsaved, half typed, undo pending" guards, which are a condition in the page read in review |
| REQ-009 | Unit test of the menu label in both languages and states | pass | `the_pause_entry_names_the_action_while_working_and_the_state_while_paused` |
| REQ-010 | `ui-check` with a real agent: a pause made with `enye.exe --pause` shows in the window with "Resume" within two seconds; "Resume" and "Pause" in the window reach the agent; `--pause`, `--resume`, `--state` exit codes | pass | shown in under 2000 ms; `--state` prints `stopped` with exit 1 when no agent runs |
| REQ-011 | `node scripts/check-repo.mjs` (texts in both languages); key comparison of `i18n.js`; wiki pages in both languages for settings, usage, game mode, troubleshooting, installation, privacy and build | pass | 170 keys in each language, none missing |
| REQ-012 | Private memory of the resident agent after real gestures: option off and option on; visual review of the window in light, dark, contrast and narrow | pass | 1.8 to 1.9 MB with the option off, 2.3 MB with the bar at the caret in use (limit 2.5 MB). CPU at rest measured on the installed release (see REQ-013) |
| REQ-013 | Release `v0.2.0` from commit `b364be8` after a green CI on `main`; anonymous download; `sha256sum -c SHA256SUMS`; `gh attestation verify` with the signer workflow, the source ref and no self-hosted runners; the same file claimed as `v0.1.2`; an altered copy; install with `scripts/install.ps1`; installed files compared with the release; `--probe`, `--state`; CPU over 60 s at rest; `ui-check` on the published settings program; wiki pushed | pass | checksum OK; attestation exit 0; wrong tag and altered copy rejected (exit 1); installed `enye 0.2.0`, both programs identical to the release, previous version kept aside, Start menu entry present; probe `text="ñ" bar=true slowest_key_ms=15`; 1.64 MB private, 1 thread, 0 ms of processor in 60 s; 59 PASS and 1 SKIP (real agent part, one already running); wiki at `5dc2e35` |
| REQ-014 | Unit tests; self-test box that completes paths; `gesture-test.ps1` in Chrome's address bar after visiting a page twice | pass | "ñ" in the address bar with a completion |
| REQ-015 | `ui-check`: the page names the program and the reason, "Not a game" stops treating it as one; real agent with the Windows Settings app excluded and in front: `--state` says `last not listening in SystemSettings.exe excluded`; diagnostics counters after eight real gestures | pass | counters `triggers 8 bars 8 inserted 8` |
| REQ-016 | Three clean-context reviewers read the code at `550bffd` without running it; 50 findings recorded in `review.md` | pass | 46 fixed, 3 answered with their reason, 1 not verified (keys left "stuck" after locking the session) |
| REQ-017 | Unit test `the_bar_has_three_sizes_and_the_one_it_always_had_is_the_default`; the self-test opens the bar in each size and measures its window; `ui-check` changes the option and reads what was saved | pass | self-test in `space`, `arrows` and `restricted`: "width and height [(42, 42), (52, 52), (68, 68)]" at 100 % scale, 52 being the size before the change; `ui-check` 69 PASS: "the bar has three sizes; the middle one is the default and a change is saved" |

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

## After the release: two more reviews (2027-01-02)

A result review and a security review were run with clean context **after** `v0.2.0` was published. That order was a
mistake of the session: they belonged before the tag. What they found is fixed on `main` (pull request #7) and is
**not** in the published 0.2.0.

| Finding | In 0.2.0 | On `main` now | Evidence |
| --- | --- | --- | --- |
| The two entries of the first page did not lead to their page (REQ-002, REQ-003) | deviation | fixed | `ui-check`, 3 new checks |
| Tab in a drop-down took the highlighted choice; the specification says it closes without changing (REQ-001) | deviation | fixed | `ui-check`: `Tab closes the list without taking it` |
| The minimise check lived outside the repository (REQ-008) | evidence not reproducible | `scripts/window-check.ps1`, run in CI on both images | 6 PASS on each image and locally |
| CPU at rest and the Impeccable review were claimed without evidence (REQ-012) | not shown | measured and done | 0 ms in 60 s on the installed 0.2.0; Impeccable: detector clean (`[]`), design review 28/40 with 6 priority issues, all fixed |
| The reason for not listening stayed after it was gone (REQ-015) | defect | fixed | code: cleared when the settings are applied, set again by the next foreground verdict |
| Full-screen refusals not counted with the hold trigger (REQ-015) | defect | fixed | code |
| A system caret that cannot be believed kept accessibility from being asked (REQ-004) | defect | fixed | code; self-test caret cases pass |
| An elevated Enye could be used by an unelevated program to run code as administrator | security, high when Enye is run as administrator | Enye refuses to run elevated by the prompt; the message filter is gone | code; not exercised (needs an elevation prompt) |
| A forged reload message could end Enye | security, low | the message carries nothing | code |
| Settings window of another copy brought to the front | defect, minor | each window is marked with its settings folder | `window-check`: second launch and second window |

A second pass of both reviewers over the fixes found three more things, fixed too: the full-screen counter counted
every repeat of the held key (now once for each key held: exclusive full-screen test with the hold trigger, 31 key
repeats, `refused in full screen 1`, no bar); reloading the settings dropped a reason that was still true (now asked
again with the new settings); the check for administrator rights could be raced through a fake agent window (now the
first thing both programs do). A reload whose announcement is lost is taken by the watchdog.

Checks on the fixed build: 73 + 5 unit tests, self-test `space` and `arrows` (`RESULT ok`), `ui-check` 68 PASS locally
and 64 PASS + 1 SKIP on each CI image, `window-check` 6 PASS, installer check 7 PASS on each image.

Still not verified: modifier keys after locking the session (G-14); the refusal to run elevated, which needs a person
at an elevation prompt; the classic console with the PowerShell line editor.
