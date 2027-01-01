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
