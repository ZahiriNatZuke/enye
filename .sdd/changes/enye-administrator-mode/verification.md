# Verification: Enye can run as administrator without lending its rights

## Environment

- Revision: `64d7d74` on `main` (pull request 9, tag `v0.3.0`)
- Relevant runtime and tool versions: Rust stable on Windows 11 (local) and on the `windows-2022` and `windows-latest` GitHub images (CI run 53279323545)

## Evidence

<!-- One row per requirement. Result is pass, fail or skip; skip needs evidence explaining why. -->

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | Unit tests of `rights::boundary`, one per row of the rule; the self-test prints the facts Windows gives | pass | 13 `rights` tests; local: `boundary false, elevated Some(false), integrity 2000`; both CI images: `boundary false, elevated Some(true), split token Some(false), integrity 3000, desktop program elevated` |
| REQ-002 | `enye.exe --check-folder` from the build folder and from Program Files; unit tests of the path and permission decisions; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | build folder: exit 1 (local and CI); installed by `install.ps1 -AllUsers`: exit 0 on both CI images and on the owner's PC. Opened as administrator from the build folder: "it ends with exit code 1 and nothing stays running" |
| REQ-003 | Unit test `as_administrator_nothing_is_written_renamed_or_created`; `--selftest restricted`; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "nothing is written, renamed or removed in the settings folder" locally and on both images; elevated for real: "no file of the settings folder appeared or changed after picking characters", "a damaged settings file is left as it is, not renamed" |
| REQ-004 | Unit tests of `token::read_as` (UNC, device and oversize refused); `--selftest restricted` reads and reloads through it; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "a file only administrators can read is not read: the settings in memory stay: unreadable without rights True; tray icon yes", then "readable again, a reload asked by a normal program is applied: tray icon no" |
| REQ-005 | Unit tests of `keys::Physical`; `--selftest restricted` with the whole battery in the four activations (52 checks); manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | elevated for real: "a gesture injected by a program without rights opens no bar and types only what it sent: PROBE text=\"n \" bar=false"; typed by the owner, the box received accented characters in every activation (`space`: ñ; `arrows`: ñṅñññ; `hold`: ñ; `both`: ñṅñ) and never the planted text; in the Task Manager (elevated window) the owner answered yes for `space` and for `hold`. The script of that run reported four FAIL because it demanded exactly one ṅ from a person who repeated the gesture; its rule was corrected afterwards and gives pass on the same texts |
| REQ-006 | Unit tests of `Config::for_restricted` | pass | single non-ASCII letters kept; texts, ASCII, forms whose upper case is longer and full-width forms dropped |
| REQ-007 | Self-test cases in `space` and `arrows`; the gesture in real programs | pass | "another window comes to the front while a key waits to be sent again / while the bar is open: nothing is sent to it: other window \"\", test box \"n\", groups held back 1"; Notepad, a web page, Start search, Run box, Explorer address and search, Windows Terminal: the character arrives |
| REQ-008 | `--selftest restricted` with "bar at the text cursor" on | pass | "caret thread false, accessibility library loaded false" |
| REQ-009 | Unit tests of the structure layouts; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "the settings window it opens has no administrator rights: normal" |
| REQ-010 | manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "pausing and resuming reach the copy that runs as administrator: paused, then running"; "readable again, a reload asked by a normal program is applied"; "closing reaches the copy that runs as administrator" |
| REQ-011 | manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "the window that stays has no administrator rights: normal" |
| REQ-012 | CI runs `--selftest restricted` on both images; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | `RESULT ok` on `windows-2022` and `windows-latest`; elevated for real: "the self-test does not run as administrator: exit code 2" |
| REQ-013 | Round trip test of the state; `enye.exe --state`; manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | local: `as administrator no`; elevated for real: "it runs and says it runs as administrator: running / as administrator yes / listening yes", "its process really has administrator rights: elevated" |
| REQ-014 | `scripts/install-check.ps1` in CI, 12 all-users cases | pass | both images: refused outside Program Files, wrong SHA-256 installs nothing and leaves an installed copy untouched and running, two programs only, owner `S-1-5-32-544`, `--check-folder` exit 0, common Start menu entry, not started, update keeps nothing, failure halfway leaves the previous program, uninstall |
| REQ-015 | Review of the guide pages, READMEs, `SECURITY.md`, changelog; `check-repo` | pass | `repository rules ok (136 files, version 0.3.0)` |
| REQ-016 | Adversarial review of the finished code, clean context, two passes | pass | `review.md`: six findings and nine hardening points in the first pass, three findings and nine hardening points in the second, all fixed. The manual check was run after every fix to the program (07:31) |
| REQ-017 | Release `v0.3.0` from commit `64d7d74` after a green CI on `main`; anonymous download; `sha256sum -c SHA256SUMS`; `gh attestation verify` of the zip and of `install.ps1` with the workflow and the tag; the same files claimed as `v0.2.0`; an altered copy; `cmp` of the installer with the repository; install on the owner's PC; like-for-like measurement against 0.2.0 | pass | release workflow run 53288472054: build, attest, manifest, release all success; both checksums OK; both attestations exit 0, as `v0.2.0` exit 1, altered installer exit 1; installer identical to the repository at the tag; installed files identical to the release; `--probe`: `text="ñ" bar=true`; at rest after one gesture, same throwaway settings: 0.2.0 1.98 MB and 0.3.0 1.92 MB private, 1 thread and 0 ms of processor both; wiki pushed (`38ec20a`) |
| REQ-018 | `ui-check`; CI; unit tests | pass | `ui-check` 68 PASS; the release gate and cargo-deny pin run in CI |
| REQ-019 | manual check of 2027-01-02 07:31 on the owner's PC (`scripts/elevated-check.ps1`, seven elevation prompts accepted by the owner) | pass | "a copy without administrator rights runs and says so: as administrator no", then "after answering Yes, the copy that runs is the one with administrator rights: as administrator yes" |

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
- The manual check ran twice on the owner's PC, with the owner at the prompts and at the keyboard. The first run
  (07:14) exercised one activation only and its text box got free typing; the owner pointed out that every way of
  opening the bar had to be covered. The self-test and the manual check were widened and the second run (07:31)
  went through the four activations. Every check about rights, files, messages and windows passed in both runs.
- Not exercised by a person in an elevated window: `arrows` and `both` (the Task Manager question was asked for
  `space` and `hold`). The logic is the same for the four and is covered by the restricted self-test.
- Read only, not executed: the object-link trick behind finding F1, the module precedence behind F3 and whether an
  injected Ctrl survives a change of window (F6). The fixes hold either way.
- The manual check does not exercise a junction plus object link on the settings folder: that path is covered by the
  design (the file is read with the rights of the desktop, from a fixed disk) and by review, not by execution.
