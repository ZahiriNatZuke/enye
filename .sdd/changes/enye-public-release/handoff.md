# Handoff: Enye: public repository, CI and signed releases

## Current state

- SDD status: closed
- Last completed gate: memory
- Current revision: `v0.1.2`, cut from the commit that carries this record

## What changed

- Public repository with READMEs, security policy and guide in English and Spanish; CI on every change; releases built,
  attested without a private key and published from tags.
- `v0.1.0` and `v0.1.1` published and verified. The PC runs the published `v0.1.1`; Quick Accent is off.
- Double review (two judges and a security reviewer) recorded in `review.md`: 29 findings, 27 fixed in `v0.1.1`, one
  in `v0.1.2`, one kept with its reason.
- The guide is published in the wiki. CI also runs the real programs on both generations of Windows (job `desktop`).
- Rulesets: `protect-main` (pull request and green checks), `protect-tags` (tags are never moved or deleted),
  `release-tags-by-admins` (only administrators create `v*` tags).

## Decisions

- Keyless signing (GitHub artifact attestation through Sigstore) instead of a signing key: Enye has no updater that
  must verify on the client, so there is no key to keep.
- The published verification command is the strict one (`--signer-workflow` and `--source-ref`).
- `Sleep(1)` after the Backspace stays: it exists for terminals that drop a character glued to it.
- The guide lives in `docs/wiki/` and is copied to the wiki; the wiki is never edited by hand.

## Next action

- None for this change. To publish a new version: bump the version in `Cargo.toml`, `tauri.conf.json`, `enye.rc`,
  `enye.manifest` and `Cargo.lock`, add the changelog entry, merge through a pull request, wait for the checks of `main`
  and push an annotated `vX.Y.Z` tag on that commit. After changing `docs/wiki/`, copy the pages (without `README.md`)
  to `enye.wiki.git`.

## Memory

- Canonical note: `projects/enye/overview.md` in the Obsidian vault
- Indexes updated: project pointer in the Claude Code memory of the projects folder
