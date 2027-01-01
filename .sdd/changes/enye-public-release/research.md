# Research: Enye: public repository, CI and signed releases

## Current behavior

Enye exists only on disk (`git init`, no commits, no remote). It is installed for the user from a local build.
`ZahiriNatZuke/enye` does not exist on GitHub (checked with `gh repo view`, 2027-01-01).

How Spacewise, the reference, is published (read in its repository and with `gh api`):

- Public, MIT, description set, wiki disabled; user documentation lives in `docs/guide.<lang>.md`.
- `README.md` in English with a link to `README.es.md`; `SECURITY.md` and `SECURITY.es.md`; `CHANGELOG.md`.
- `ci.yml` on push and pull request: checks, Gitleaks, `cargo deny`. Every action pinned by full commit.
- `release.yml` on `v*` tags, four jobs: `build` (Windows, locked dependencies, no key), `sign` (clean Linux runner that
  neither clones nor builds, in the `release` environment that only accepts `v*` tags), `manifest` (verifies the
  signatures, writes `SHA256SUMS` and notes) and `release` (the only one with `contents: write`).
- The signature is minisign with a private key kept as an environment secret, because its updater consumes it. There is
  no Authenticode signature; the notes say so.
- Rulesets: `protect-main` (no deletion, no force push) and `protect-tags` (`v*`: no deletion, no update).

## Impact map

| Area | Current responsibility | Expected impact | Evidence |
| --- | --- | --- | --- |
| `D:\Projects\enye` | Source, no history | First commits, workflows, documents in two languages | `git status` |
| GitHub `ZahiriNatZuke/enye` | Does not exist | New public repository, rulesets, `release` environment, wiki, release | `gh repo view` |
| User profile | Enye installed from a local build | Replaced by the published build; starts with Windows | `%LOCALAPPDATA%\Programs\Enye` |
| PowerToys settings | Quick Accent enabled, PowerToys closed | `enabled.QuickAccent` set to false; nothing else touched | `settings.json` |

## Existing conventions

- Commits in English, no co-author or session lines, one commit per piece.
- Actions pinned by commit; dependencies locked; exact versions.
- Same pinned action commits as Spacewise where the action is the same.

## Dependencies and integrations

- `actions/attest-build-provenance` v4.2.2 (commit `4d101475d8b20a2381f78447822ac1eab6504dd8`, read with `gh api`):
  input `subject-path`; needs `id-token: write` and `attestations: write`. Verified with `gh attestation verify`.
- No new crate. `cargo-deny` 0.22.2 and Gitleaks are installed locally.

## Risks and unknowns

- Keyless signing instead of a minisign key: Enye has no updater, so no consumer for a key; an attestation binds the
  file to this repository, workflow and tag with no private key to store or leak. Different from Spacewise on purpose.
- A GitHub wiki repository cannot be created with the API; pushing to `enye.wiki.git` may fail until a first page is
  made in the web interface. The pages are kept in `docs/wiki/` so nothing is lost.
- The first release can only be tested by running it: the workflow may need fixes after the first tag.
- The executables are not Authenticode signed: SmartScreen may warn.
