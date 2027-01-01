# Handoff: Enye: public repository, CI and signed releases

## Current state

- SDD status: verifying (task T4 open)
- Last completed gate: plan
- Current revision: `main` at `5ef124c`, tagged `v0.1.1`

## What changed

- Public repository with READMEs, security policy and guide in English and Spanish; CI on every change; releases built,
  attested without a private key and published from tags.
- `v0.1.0` and `v0.1.1` published and verified. The PC runs the published `v0.1.1`; Quick Accent is off.
- Double review (two judges and a security reviewer) recorded in `review.md`: 28 findings, 27 fixed in `v0.1.1`.
- Rulesets: `protect-main` (pull request and green checks), `protect-tags` (tags are never moved or deleted),
  `release-tags-by-admins` (only administrators create `v*` tags).

## Decisions

- Keyless signing (GitHub artifact attestation through Sigstore) instead of a signing key: Enye has no updater that
  must verify on the client, so there is no key to keep.
- The published verification command is the strict one (`--signer-workflow` and `--source-ref`).
- `Sleep(1)` after the Backspace stays: it exists for terminals that drop a character glued to it.
- The guide lives in `docs/wiki/` and is copied to the wiki; the wiki is never edited by hand.

## Next action

- The owner opens https://github.com/ZahiriNatZuke/enye/wiki and saves a first page. Then: push `docs/wiki/*.md`
  (without `README.md`) to `https://github.com/ZahiriNatZuke/enye.wiki.git`, clone to confirm, and close this change as
  the last entry of the log in `brief.md` says.

## Memory

- Canonical note: `projects/enye/overview.md` in the Obsidian vault
- Indexes updated: project pointer in the Claude Code memory of the projects folder
