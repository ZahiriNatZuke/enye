# Verification: Enye can run as administrator without lending its rights

## Environment

- Revision: `c78fa1b` on `feat/administrator-mode` (pull request 9)
- Relevant runtime and tool versions: Rust stable on Windows 11 (local) and on the `windows-2022` and `windows-latest` GitHub images (CI run 53279323545)

## Evidence

<!-- One row per requirement. Result is pass, fail or skip; skip needs evidence explaining why. -->

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | Unit tests of `rights::boundary`, one per row of the rule; the self-test prints the facts Windows gives | pass | 13 `rights` tests; local: `boundary false, elevated Some(false), integrity 2000`; both CI images: `boundary false, elevated Some(true), split token Some(false), integrity 3000, desktop program elevated` |
| REQ-002 | `enye.exe --check-folder` from the build folder and from Program Files; unit tests of the path and permission decisions | pass | build folder: exit 1 (local and CI); installed by `install.ps1 -AllUsers` in CI: exit 0 on both images. The refusal message with a real boundary: TBD (manual check) |
| REQ-003 | Unit test `as_administrator_nothing_is_written_renamed_or_created`; `--selftest restricted` | pass | "nothing is written, renamed or removed in the settings folder: usage.json false, config.json.bad false, folder [config.json]" locally and on both images |
| REQ-004 | Unit tests of `token::read_as` (UNC, device and oversize refused); `--selftest restricted` reads and reloads through it | pass | "the settings arrive through the restricted read", "saved settings are read again, restricted as before". A file only administrators can read, with a real boundary: TBD (manual check) |
| REQ-005 | Unit tests of `keys::Physical`; `--selftest restricted` | pass | "a gesture injected by a program opens no bar and changes nothing: bar false, text \"n \", triggers 0"; "an injected release of the held letter does not close the bar"; "with a Ctrl that a program sent and left down, no gesture starts and nothing is sent". A person typing with a real boundary: TBD (manual check) |
| REQ-006 | Unit tests of `Config::for_restricted` | pass | single non-ASCII letters kept; texts, ASCII, forms whose upper case is longer and full-width forms dropped |
| REQ-007 | Self-test cases in `space` and `arrows`; the gesture in real programs | pass | "another window comes to the front while a key waits to be sent again / while the bar is open: nothing is sent to it: other window \"\", test box \"n\", groups held back 1"; Notepad, a web page, Start search, Run box, Explorer address and search, Windows Terminal: the character arrives |
| REQ-008 | `--selftest restricted` with "bar at the text cursor" on | pass | "caret thread false, accessibility library loaded false" |
| REQ-009 | Unit tests of the structure layouts | pass | Started with a real desktop token: TBD (manual check) |
| REQ-010 | Manual check | TBD | TBD |
| REQ-011 | Manual check | TBD | TBD |
| REQ-012 | CI runs `--selftest restricted` on both images | pass | `RESULT ok` on `windows-2022` and `windows-latest`. Refusal with a real boundary: TBD (manual check) |
| REQ-013 | Round trip test of the state; `enye.exe --state` | pass | local: `as administrator no`. With a real boundary: TBD (manual check) |
| REQ-014 | `scripts/install-check.ps1` in CI, 12 all-users cases | pass | both images: refused outside Program Files, wrong SHA-256 installs nothing and leaves an installed copy untouched and running, two programs only, owner `S-1-5-32-544`, `--check-folder` exit 0, common Start menu entry, not started, update keeps nothing, failure halfway leaves the previous program, uninstall |
| REQ-015 | Review of the guide pages, READMEs, `SECURITY.md`, changelog; `check-repo` | pass | `repository rules ok (136 files, version 0.3.0)` |
| REQ-016 | Adversarial review of the finished code, clean context | pass | `review.md`: six findings and nine hardening points, all fixed. The manual check after the fixes: TBD |
| REQ-017 | Release 0.3.0 | TBD | TBD |
| REQ-018 | `ui-check`; CI; unit tests | pass | `ui-check` 68 PASS; the release gate and cargo-deny pin run in CI |
| REQ-019 | Manual check | TBD | TBD |

## Commands

<!-- One row per command declared in .sdd/project.json (test, lint, typecheck, build, format, ...).
Without a declaration, list what was run. Never invent a command. -->

| Command | Run | Result | Evidence |
| --- | --- | --- | --- |
| `cargo fmt --all` | yes | pass | no changes left |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | yes | pass | no warnings |
| `cargo test --workspace --locked` | yes | pass | 97 + 5 passed |
| `cargo build --release --locked` | yes | pass | `enye 0.3.0` |
| `enye.exe --selftest space`, `arrows`, `restricted` | yes | pass | `RESULT ok` three times, locally and on both CI images |
| `node scripts/ui-check.mjs` | yes | pass | 68 PASS |
| `pwsh scripts/window-check.ps1` | yes | pass | 6 PASS (CI) |
| `pwsh scripts/install-check.ps1` | yes (CI) | pass | per-user and all-users cases, both images |
| `gitleaks protect --staged` and `check-repo --private` | yes | pass | before every commit |

## Quality checks

- [x] Project-native tests pass.
- [x] Lint, formatting, type checking, and build checks pass where applicable.
- [x] Secret scanning passes.
- [x] No unrelated changes are present.

## Deviations and residual risk

- The agent at rest is unchanged from 0.2.0: 1 thread, 1.63 MB private, 0 ms of processor in 30 s.
- Nothing of the mode has run yet in a process that really has more rights than the desktop: that is the manual
  check, which needs a person at the elevation prompts and at the keyboard. Its rows above say TBD until it is run.
- Read only, not executed: the object-link trick behind finding F1, the module precedence behind F3 and whether an
  injected Ctrl survives a change of window (F6). The fixes hold either way.
- The manual check does not exercise a junction plus object link on the settings folder: that path is covered by the
  design (the file is read with the rights of the desktop, from a fixed disk) and by review, not by execution.
