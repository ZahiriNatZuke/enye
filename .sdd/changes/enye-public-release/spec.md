# Specification: Enye: public repository, CI and signed releases

## Summary

Enye is published as a public GitHub repository with documentation in Spanish and English, checks on every change and a
release pipeline that builds, signs and publishes a version from a tag. The user's PC runs the published build.

## Requirements

- **REQ-001** — `ZahiriNatZuke/enye` is public, MIT licensed, with description and topics, a README in English and one in Spanish, security policy in both languages and a changelog.
  - Request: "Publicar el proyecto en GitHub como público, con su README español-inglés, su descripción"
  - Verify: cmd `gh repo view` fields and an anonymous fetch of both READMEs
- **REQ-002** — The user guide exists as wiki pages in Spanish and English (home, install, use, settings, games, privacy, build, troubleshooting), kept in `docs/wiki/` and published to the GitHub wiki.
  - Request: "su wiki español-inglés"
  - Verify: cmd clone of the wiki repository lists the pages of both languages
- **REQ-003** — Every push and pull request runs format, lint, tests, build, secret scan, dependency policy and repository rules (exact versions, actions pinned by commit, no personal data, same keys in both languages).
  - Request: "toda la configuración de GitHub Actions"
  - Verify: cmd the CI run of `main` is green
- **REQ-004** — A `vX.Y.Z` tag that matches the version builds a portable zip with locked dependencies, signs it with a keyless attestation in a job that runs no project code, writes `SHA256SUMS` and publishes the release; a tag that does not match fails.
  - Request: "para que se lance el release con firma, como hicimos con Spacewise"
  - Verify: cmd the release run is green and the release has the zip and `SHA256SUMS`
- **REQ-005** — The published zip downloads without an account, matches `SHA256SUMS`, and `gh attestation verify` accepts it and rejects an altered copy.
  - Request: "release con firma"
  - Verify: cmd download, hash comparison and the two attestation checks
- **REQ-006** — The repository and its history contain no secrets and no personal data of the user beyond the commit author.
  - Request: derived: the repository is public
  - Verify: cmd Gitleaks on the history and the repository rules script
- **REQ-007** — The PC runs the published build from the per-user program folder, it starts with Windows, and Quick Accent is disabled in the PowerToys settings without uninstalling PowerToys.
  - Request: "Luego instalarlo en local y desactivar Quick Accent de PowerToys"
  - Verify: cmd installed file hash equals the published one; Run key; PowerToys setting; probe against the running agent
- **REQ-008** — After publishing, two independent reviews cover function, looks, performance and security; every confirmed finding is fixed and released as a patch through the same pipeline.
  - Request: "una doble revisada funcional, visual, de rendimiento y de seguridad; si aparece algo, corregirlo y sacar un parche nuevo"
  - Verify: review findings table with resolution, and the patch release verified as in REQ-005

- **REQ-009** — With an empty file named `portable` next to the programs, both keep the settings in a `data` folder beside them; without it they use the user profile. The release zip includes the marker.
  - Request: "Revisa si es posible hacer la app portable como opción, como hicimos con spacewise" (user, mid-session, 2027-01-01)
  - Verify: test unit test of the folder resolution, plus a run of the published zip from a scratch folder

## Acceptance scenarios

### Scenario: expected path

- **Given** `main` with version 0.1.0 and a green CI
- **When** the tag `v0.1.0` is pushed
- **Then** a release appears with `Enye-0.1.0-portable-x64.zip` and `SHA256SUMS`, and the attestation of the zip verifies

### Scenario: tampered download

- **Given** the published zip with one byte changed
- **When** `gh attestation verify` runs on it
- **Then** it fails

## Edge cases and failure behavior

- The tag and the version differ: the build job stops before compiling.
- The wiki cannot be created by Git: the pages stay in `docs/wiki/` and the user is told the one click that is missing.
- A release step fails after the tag exists: the fix goes to `main` and a new patch tag is used; tags are never moved.

## Non-functional requirements

- Least privilege in workflows: read-only by default, write only in the job that publishes, signing identity only in
  the job that signs. No pull request from a fork reaches a privileged job.
- No private signing key exists anywhere.

## Non-goals

- Authenticode signing, an installer, automatic updates, winget, uninstalling PowerToys.

## Traceability

Every requirement maps to a task in `plan.md` and to one row in `verification.md`;
`personal-harness sdd check <slug>` proves it.
