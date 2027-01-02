# Verification: Enye: public repository, CI and signed releases

## Environment

- Revision: `v0.1.0` = `784db9d`, `v0.1.1` = `5ef124c` (both on `main`)
- Relevant runtime and tool versions: Windows 11 (build 26200), rustc 1.100.1 from `rust-toolchain.toml`, Tauri 2.13.0,
  GitHub CLI for the attestation checks, Node.js for the repository rules and the window checks

## Evidence

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | `gh repo view --json visibility,licenseInfo,description,repositoryTopics`; files in the tree | pass | PUBLIC, `mit`, description set, 8 topics; `README.md`, `README.es.md`, `SECURITY.md`, `SECURITY.es.md`, `CHANGELOG.md` present |
| REQ-002 | Push of `docs/wiki/*.md` to the wiki repository, a fresh clone of it and two pages opened without an account | pass | The clone lists 18 pages and `_Sidebar.md`, in both languages; the home page and a page with an accented name answer HTTP 200. The wiki repository existed only after its owner saved a first page in the web interface |
| REQ-003 | CI runs on `main` and on pull request 1 | pass | Runs 53208229924, 53211149354, 53214846132 and 53215870634: `checks` and `secrets` green |
| REQ-004 | Release workflow for both tags; `node scripts/check-repo.mjs --tag v9.9.9` | pass | Runs 53212088988 (`v0.1.0`) and 53216854019 (`v0.1.1`): build, attest, manifest and release green. The wrong tag is refused locally with "1 problem" |
| REQ-005 | Anonymous download of each zip and `SHA256SUMS`; `sha256sum --check`; `gh attestation verify` with `--signer-workflow` and `--source-ref`; an altered copy; for 0.1.1 also the tag of another version | pass | Both zips: hash OK and attestation accepted, builder `release.yml@refs/tags/<tag>`. Altered copy: rejected (no attestation for its hash). 0.1.1 against `refs/tags/v0.1.0`: rejected |
| REQ-006 | Gitleaks on the tree, on every staged change and on the history; private-terms list on tree and history; GitGuardian on the pull request; step 6 of the security review | pass | "no leaks found" each time; `check-repo.mjs --private` ok; no finding from the reviewer |
| REQ-007 | Hashes of the installed programs against the published zip; Run key; PowerToys setting; gesture against the resident agent | pass | `install.ps1 -Source` of the unzipped `v0.1.1`: same hashes; Run value `"…\Programs\Enye\enye.exe"`; `enabled.QuickAccent` false with a copy of the file kept beside it; `--probe` answers `text="ñ" bar=true`; 1.8 MB private |
| REQ-008 | Two judges and a security reviewer with clean context on `v0.1.0`; findings table; patch through the same pipeline | pass | `review.md`: 28 findings, 27 fixed in `v0.1.1`, 1 kept with its reason; pull request 1 with green checks; `v0.1.1` verified as in REQ-005 |
| REQ-009 | Unit test `config_folder_follows_override_then_portable_marker_then_profile`; the published zips unpacked and run with no overrides | pass | Both zips report `portable: true` and write `data\config.json` next to the programs; the settings of the profile keep their date. With the 0.1.1 build the browser cache is `data\webview` and the profile folder is not created |

## Commands

| Command | Run | Result | Evidence |
| --- | --- | --- | --- |
| `cargo test --workspace --locked` | yes | pass | 51 tests (48 core, 3 agent) on `5ef124c` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | yes | pass | no warnings |
| `cargo fmt --all -- --check` | yes | pass | no differences |
| `cargo build --release --locked` | yes | pass | both programs built |
| `cargo deny check advisories licenses sources bans` | yes, in CI | pass | job `checks` |
| `node scripts/check-repo.mjs --tag v0.1.1 --private <list>` | yes | pass | "repository rules ok" |
| `enye.exe --selftest space` and `arrows` | yes | pass | `RESULT ok` both; slowest key 16 ms |
| `node scripts/ui-check.mjs target/release/enye-settings.exe <folder>` | yes | pass | 35 checks on 0.1.1, 36 on 0.1.2; also on Windows Server 2022 |

## Quality checks

- [x] Project-native tests pass.
- [x] Lint, formatting, type checking, and build checks pass where applicable.
- [x] Secret scanning passes.
- [x] No unrelated changes are present.

## Deviations and residual risk

- Exclusive full screen was tried with `scripts/fullscreen-test.ps1`, a Direct3D 9 program that really takes the screen
  (Windows reports notification state 3 for it), against the published 0.1.1. With Space: the bar does not appear and
  both key-downs reach the program. With "just hold the letter": the bar does not appear and all 31 key-downs reach
  it. Controls: in a plain window the bar appears after 420 ms (Space) and 514 ms (hold), and with the full-screen
  detection turned off it also appears inside the exclusive program. No commercial game was tried.
- Start with Windows was tried from a mapped network drive with the published 0.1.1: the switch is disabled with its
  explanation, the command answers `false` and the Run value does not change. A removable drive takes the same branch
  (any drive type other than fixed) but no USB drive was at hand.
- The Windows 10 generation was tried on a GitHub runner with Windows Server 2022 (build 20348, no Mica, WebView2 131):
  both self-tests through the real keyboard hook pass and the settings window passes its checks painting its own
  background. Its screenshots showed finding F-29, fixed in 0.1.2. Since then the job `desktop` of `ci.yml` repeats this
  on every change. On the latest image (Windows Server 2025, WebView2 158) the self-tests pass and the window opens, but
  its pages cannot be checked: that WebView2 starts without the debugging flag given in
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, so the job only confirmed that the window opens. The cause was found afterwards: everything runs elevated on those
  runners, and from an elevated process a recent WebView2 ignores that variable and the HKCU policy (documented by
  Microsoft in "Develop secure WebView2 apps"; an experiment with six ways of giving the flag confirmed it). The job
  now gives the port through the HKLM policy and checks every page on both images. A Windows 10 desktop itself was not tried.
- An isolated delay of about 1.5 s on one key was seen twice in early testing. It did not come back in 40 consecutive
  self-tests with the new measurement (every run: 0 ms to reach Enye, 0 ms in other listeners; 16 ms per key, once 32).
  Its cause is not established.
- The executables carry no Authenticode signature; SmartScreen may warn. The documents say so.
- A required reviewer on the `release` environment would stop a stolen token from releasing; it is left to the owner.
