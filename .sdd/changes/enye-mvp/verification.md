# Verification: Enye: selector de acentos ligero para Windows

## Environment

- Revision: working tree, no commits yet (2027-01-01).
- Relevant runtime and tool versions: Windows 11 Enterprise LTSC 2024 (26200), rustc 1.100.1, Tauri 2.13.0, Node 24.18 for the UI check script.

## Evidence

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | Unit tests of the state machine; `enye --selftest space` and `arrows`; `enye --probe space` from a second process against the installed agent | pass | 21 machine tests; self-test "letter + trigger inserts the accent: ñ"; probe `text="ñ" bar=true` with the real configuration |
| REQ-002 | Unit tests for false start and rollover; self-test with PowerToys closed | pass | Space: "n " and "n e"; arrows: "en" proves the swallowed key is re-sent in place; slowest key through the hook 16-32 ms (the 1 ms pause after Backspace) |
| REQ-003 | Unit tests: escape, lost key-up, cancel, stale swallowed key; self-test escape and "another key" | pass | `lost_key_up_closes_the_bar`, `cancel_closes_without_inserting`; self-test "escape keeps the plain letter" |
| REQ-004 | Resident agent sampled for 30 s after 6 gestures | pass | private 1.8 MB, working set 11.8 MB, 2 threads, 0 ms CPU in 30 s (limits: 15 MB, 0.1 %) |
| REQ-005 | Unit tests of config round trip, clamping, partial and broken files | pass | 6 config tests; all PowerToys options have a field, plus three game signals and game folders |
| REQ-006 | Script driving the real window through the WebView2 debugging port; screen captures in light and dark; self-test reload case | pass | 18 checks pass (switches, slider, selects, position, lists, picker, both languages, no script errors, no overflow at 720 px); "a saved configuration is applied without restarting" |
| REQ-007 | Unit tests of classification; `--check-game`; probe with an excluded app, a game folder, game mode off and disabled | pass | probe: excluded `text="n " bar=false`, game folder `"n " bar=false`, game mode off `"ñ"`, back to normal `"ñ"`. Not done: a real game in front and exclusive full screen |
| REQ-008 | Clean-context security review; grep for network use; manifest | pass | No high findings; three findings fixed (see review.md); `asInvoker`; one `OpenProcess` with limited query |
| REQ-009 | Unit test with the PowerToys shape; real import through the window; coverage test of the three migrated sets | pass | Real import: Space, top-center, sets pt/es/currency (languages first, as PowerToys shows them), 16 excluded applications; `covers_the_characters_of_the_migrated_sets`; custom characters added and removed in the UI check |

## Commands

No `.sdd/project.json` yet (it needs the user's confirmation). Commands run:

| Command | Run | Result | Evidence |
| --- | --- | --- | --- |
| `cargo test --workspace --locked` | yes | pass | 42 tests (41 core, 1 agent layout) |
| `cargo clippy --workspace --all-targets --release -- -D warnings` | yes | pass | no findings |
| `cargo fmt --all -- --check` | yes | pass | `max_width = 140` |
| `cargo build --release --locked` | yes | pass | enye.exe 503 KB, enye-settings.exe 4.6 MB |
| `enye.exe --selftest space` and `arrows` | yes | pass | all checks, after the security fixes |

## Quality checks

- [x] Project-native tests pass.
- [x] Lint, formatting, type checking, and build checks pass where applicable.
- [x] Secret scanning passes.
- [x] No unrelated changes are present.

## Deviations and residual risk

- Process: the code was written before the `spec` and `plan` gates were recorded in the harness. The artifacts and both
  plan reviews existed; the gates were recorded afterwards with their real evidence.
- Not verified: a real game in the foreground, exclusive full screen, a multi-monitor or high-DPI bar, Windows 10, and
  hands-on daily typing by the user. The bar was seen as visible by the tests but its look was not captured in an image.
- One 1.5 s delay on a key appeared once in the first self-test run, which also pressed Alt into another application;
  it did not reappear in eight later runs. Cause not established.
- With PowerToys Quick Accent open, both tools react to Space: the user must keep only one. The self-test refuses to
  run while a resident Enye is active, for the same reason.
- Compared with PowerToys: 8 built-in sets instead of about 40 (the three the user had are fully covered), and the
  description shows the Unicode code, not the character name.
- Dependencies: Socket scores on 2027-01-01 between 80 and 100 for the six direct ones; transitive versions come from
  the Spacewise lockfile. No `cargo deny` configuration in this repository yet.
