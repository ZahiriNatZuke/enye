# Brief: Enye: public repository, CI and signed releases

## Problem

Enye only exists on the user's disk: no public repository, no checks, no way to get a verified build.

## Desired outcome

A public repository with bilingual documentation, CI and signed releases; the PC running the published build; a
double review afterwards with a patch if anything turns up.

## In scope

- Repository, workflows, wiki, first release, local switch, Quick Accent off, double review and patch.

## Out of scope

- Authenticode, installer, auto-update, uninstalling PowerToys (the user will do it).

## Constraints and risks

- Public repository: no secrets, no personal data. No private signing key (keyless attestations).

## Open questions

- None open.

## Log

<!-- L1 is the original request, verbatim. Redact secrets and personal data (for example an e-mail
address becomes <email redacted>) before recording. Add one short entry per session: where the work
stopped and what remains. -->

- L1 2027-01-01 Original request, verbatim:

  > Publicar el proyecto en GitHub como público, con su README español-inglés, su wiki español-inglés, su descripción y toda la configuración de GitHub Actions para que se lance el release con firma, como hicimos con Spacewise. Luego instalarlo en local y desactivar Quick Accent de PowerToys. Después, una doble revisada funcional, visual, de rendimiento y de seguridad; si aparece algo, corregirlo y sacar un parche nuevo.
- L2 2027-01-01 Published `v0.1.0`, switched the PC to it, ran the double review and released the patch `v0.1.1`
  (pull request 1). Stopped at `verifying`: T4 is open because the wiki repository does not exist until the owner
  saves a first page in the web interface. Remaining: push `docs/wiki/*.md` (not `README.md`) to `enye.wiki.git`,
  clone it to confirm, mark T4 and REQ-002, approve `quality`, set the review verdict to conforms-with-notes, approve
  `conformance` and `memory`, close.
- L3 2027-01-01 The owner created the first wiki page; the guide was pushed and cloned back (REQ-002, T4). Extra
  verification: exclusive full screen with a real Direct3D program, start with Windows from a network drive, 40
  self-tests looking for the isolated delay, and a run on Windows Server 2022, which found F-29 (fixed in 0.1.2).
  Nothing remains.
