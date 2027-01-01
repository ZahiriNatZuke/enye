# Implementation plan: Enye: public repository, CI and signed releases

## Approach

Follow the Spacewise layout, simplified to what Enye has. Revised after plan review 1.

- **Nothing private is published.** Names of the user's applications are removed from code, tests and `.sdd/` (both
  changes), replaced by invented ones. A list of private terms lives in `.git/info/private-terms.txt` (never published);
  `scripts/check-repo.mjs --private <file>` searches the tree for them and `git log -p --all` is searched before every
  push. Screenshots are taken with a throwaway configuration, never show the About page (it prints the configuration
  path) and each image is looked at before it is committed.
- **Commit author:** the identity already configured in Git, as in the user's other public repositories (his recorded
  decision of 2026-10-26: the author keeps his address). No address appears in any file.
- **Rules script** `scripts/check-repo.mjs` (no dependencies): exact crate versions; one version everywhere (workspace,
  `tauri.conf.json`, `enye.rc`, manifest); with `--tag vX.Y.Z`, the tag equals that version; actions pinned by 40-hex
  commit; no user paths or e-mail addresses; the same text keys in Spanish and English.
- **Build hardening**, as in Spacewise plus a static C runtime so the portable zip needs nothing installed:
  control-flow guard, ASLR, and dependent DLLs loaded only from the system folder.
- **CI** (`ci.yml`, push to `main`, pull requests, manual), `permissions: contents: read`: job `checks` (Windows:
  rules script, format, lint, tests, release build, `cargo deny`) and job `secrets` (Linux: Gitleaks on the history).
- **Release** (`release.yml`, `v*` tags only), four jobs, each with explicit `needs` and no `always()`:
  1. `build` (Windows, read-only). Stops unless the tagged commit is an ancestor of `origin/main` and the tag equals
     the version. Rules script, tests, locked release build, zip with both programs, licence and a short read-me.
     Exposes the SHA-256 of the zip as a job output and uploads the zip as a workflow artifact.
  2. `attest` (Linux, environment `release`, which accepts only `v*` tags and exists before the first tag;
     `id-token: write`, `attestations: write`; no checkout, no project code). Downloads the zip, compares it with the
     SHA-256 from `build`, and signs a provenance attestation for it.
  3. `manifest` (Linux, read-only, `needs: [build, attest]`). Compares the zip with the same SHA-256, runs
     `gh attestation verify` on it requiring this repository, this workflow file and this tag, then writes
     `SHA256SUMS` and the notes from `CHANGELOG.md` (no Authenticode signature; how to verify).
  4. `release` (Linux, `contents: write`, `needs: [attest, manifest]`). Runs `sha256sum -c SHA256SUMS` and publishes
     with `gh release create --verify-tag`.
- **Signing without a key** (see research): nothing secret is created, stored or uploaded.
- **Rules on GitHub**, created right after the first push: `protect-main` (no deletion, no force push, changes only by
  pull request, required checks `checks` and `secrets`) and `protect-tags` (`v*`: no deletion, no update). The patch
  goes through a pull request.
- **Wiki**: enabled in the repository; pages written in `docs/wiki/` and pushed to `enye.wiki.git`. If GitHub refuses
  the push because the wiki has no first page, the user creates an empty first page in the web interface and the push
  is repeated; until then the guide is readable in `docs/wiki/`. The private-terms list is also run on the wiki.
- **Local switch**: download the published zip without credentials, verify `SHA256SUMS` and the attestation, then
  `scripts\install.ps1 -Source <folder>`: it asks the agent to quit and waits, closes the settings window, keeps the
  previous program folder as `Enye.previous`, copies and starts. Start with Windows is turned on with the switch of
  the installed settings window (its own command, driven through the debugging port). PowerToys: confirm it is not
  running, copy `settings.json` to `settings.json.before-enye`, and change only `enabled.QuickAccent` to false;
  reverting means setting that one key back.
- **Double review** (the result review of this change, level deep): two clean-context judges with different lenses
  (function and looks; performance and the release pipeline) plus the security reviewer, reading the published code,
  and my own hands-on pass with the self-test, the probe, measurements and screenshots, including the bar itself.
  Confirmed findings become fixes, a changelog entry and `v0.1.1`.

## Ordered tasks

- [ ] T1 — Repository files: licence, READMEs, security policy, changelog, signing page, screenshots, rules script, `deny.toml`, sanitised `.sdd/` (REQ-001, REQ-006)
  - Files or modules: repository root, `docs/`, `scripts/check-repo.mjs`, `scripts/install.ps1` (`-Source`)
  - Verification: rules script, Gitleaks and `cargo deny` pass locally
  - Depends on: none
- [ ] T8 — Portable mode: marker file, `data` folder, note in the settings window, marker in the release zip (REQ-009)
  - Files or modules: `crates/core/src/config.rs`, `crates/settings`, `release.yml`, documents
  - Verification: unit test; published zip run from a scratch folder writes `data\config.json` there
  - Depends on: none
- [ ] T2 — Workflows `ci.yml` and `release.yml` (REQ-003, REQ-004)
  - Files or modules: `.github/workflows/`
  - Verification: rules script accepts them; `--tag v9.9.9` fails locally. Their first green runs are checked in T3 (CI) and T5 (release)
  - Depends on: T1
- [ ] T3 — Commits, public repository, description, topics, rulesets, `release` environment (REQ-001, REQ-003, REQ-006)
  - Files or modules: Git history, GitHub settings
  - Verification: `gh repo view`, CI of `main` green, Gitleaks on the history
  - Depends on: T2
- [ ] T4 — Wiki pages in both languages (REQ-002)
  - Files or modules: `docs/wiki/`, wiki repository
  - Verification: clone of the wiki lists the pages
  - Depends on: T3
- [ ] T5 — Release `v0.1.0` and its verification (REQ-004, REQ-005)
  - Files or modules: tag, release
  - Verification: anonymous download, `SHA256SUMS`, attestation accepted, altered copy rejected
  - Depends on: T3
- [ ] T6 — Local switch to the published build, start with Windows, Quick Accent off (REQ-007)
  - Files or modules: `%LOCALAPPDATA%\Programs\Enye`, HKCU Run key, PowerToys `settings.json`
  - Verification: hashes, Run key, setting, probe
  - Depends on: T5
- [ ] T7 — Double review, fixes and patch release (REQ-008)
  - Files or modules: as the findings require
  - Verification: findings table; patch verified as T5; installed again
  - Depends on: T6

## Test strategy

- Unit: the existing 42 tests, run in CI.
- Integration: the workflows themselves, on GitHub; the rules script locally and in CI.
- End-to-end or manual: published zip verified and installed; self-test, probe and measurements on the published build.
- Security and secret scanning: Gitleaks on tree and history, `cargo deny`, workflow permissions reviewed by the second reviewer.

## Migration and compatibility

- The local install is replaced in place; the configuration in `%APPDATA%\Enye` is kept.
- Rollback: set `enabled.QuickAccent` back to true (only that key); run `scripts\install.ps1 -Uninstall` or put
  `Enye.previous` back; deleting the release or the repository is the user's decision.

## Plan review

- [x] Every requirement maps to at least one task and verification step.
- [x] Risky or destructive operations have safeguards and rollback.
- [x] Dependencies and configuration changes are explicit.
- [x] The plan does not include unrelated work.
