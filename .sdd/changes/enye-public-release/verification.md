# Verification: Enye: public repository, CI and signed releases

## Environment

- Revision: `v0.1.0` = `784db9d`, `v0.1.1` = `5ef124c` (both on `main`)
- Relevant runtime and tool versions: Windows 11 (build 26200), rustc 1.100.1 from `rust-toolchain.toml`, Tauri 2.13.0,
  GitHub CLI for the attestation checks, Node.js for the repository rules and the window checks

## Evidence

| Requirement | Check performed | Result | Evidence |
| --- | --- | --- | --- |
| REQ-001 | `gh repo view --json visibility,licenseInfo,description,repositoryTopics`; files in the tree | pass | PUBLIC, `mit`, description set, 8 topics; `README.md`, `README.es.md`, `SECURITY.md`, `SECURITY.es.md`, `CHANGELOG.md` present |
| REQ-002 | Pages listed in `docs/wiki/`; `git ls-remote` of the wiki repository | skip | 18 pages and a sidebar are versioned in both languages, but the push answers "Repository not found": GitHub creates the wiki repository only when its owner saves a first page in the web interface. Pending that one action |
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
| `node scripts/ui-check.mjs target/release/enye-settings.exe <folder>` | yes | pass | 35 checks |

## Quality checks

- [x] Project-native tests pass.
- [x] Lint, formatting, type checking, and build checks pass where applicable.
- [x] Secret scanning passes.
- [x] No unrelated changes are present.

## Deviations and residual risk

- REQ-002 is not complete: the wiki cannot be published until its owner creates the first page by hand.
- Nothing was tried on a real game in exclusive full screen, on Windows 10 or from a removable drive. The logic for the
  first is covered by unit tests up to the system call; the other two only by reading.
- An isolated delay of about 1.5 s on one key was seen twice in early testing and never again in more than 30 runs; its
  cause is not established. The self-test now prints how long a key took to reach Enye.
- The executables carry no Authenticode signature; SmartScreen may warn. The documents say so.
- A required reviewer on the `release` environment would stop a stolen token from releasing; it is left to the owner.
