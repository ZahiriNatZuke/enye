# How Enye releases are signed

> Versión en español: [signing.es.md](signing.es.md). Both versions say the same thing.

## Current status

- **Build provenance attestation: yes.** Every release zip is signed by the release workflow of this repository with
  [Sigstore](https://www.sigstore.dev/), through GitHub artifact attestations. The signature states which repository,
  which workflow file and which tag produced the file. **No private key exists**: the signing identity is issued to the
  workflow run for a few minutes, so there is nothing to store, rotate or leak.
- **`SHA256SUMS`: yes.** It lets anyone check the download without an account.
- **Authenticode signature (the certificate Windows checks): no.** The executables are not signed with a paid
  certificate, so Windows SmartScreen may show a warning the first time you run them. That is expected.

## Verifying a download

Without an account, compare the hash with the `SHA256SUMS` file of the release:

```powershell
$v = '0.1.1'   # the version you downloaded
(Get-FileHash "Enye-$v-portable-x64.zip" -Algorithm SHA256).Hash.ToLower()
```

With the [GitHub CLI](https://cli.github.com/) signed in, verify the signature. The two extra options matter: they
require that the zip was built by the release workflow of this repository, from the tag of that version, and not by
any other workflow.

```powershell
$v = '0.1.1'   # the version you downloaded
gh attestation verify "Enye-$v-portable-x64.zip" --repo ZahiriNatZuke/enye `
  --signer-workflow ZahiriNatZuke/enye/.github/workflows/release.yml --source-ref "refs/tags/v$v"
```

A file that was changed after the build fails this check.

## How a release is made

`.github/workflows/release.yml` runs only for `v*` tags and has four jobs:

| Job | Access | What it does |
| --- | --- | --- |
| `build` | read-only | Refuses a commit that is not on `main` or a tag that differs from the version; runs the tests; builds with locked dependencies; packs the zip and publishes its SHA-256 to the next jobs |
| `attest` | signing identity only | In a clean runner that neither clones the repository nor runs anything from it: checks the SHA-256 and signs the attestation. It runs in the `release` environment, which only accepts `v*` tags |
| `manifest` | read-only | Verifies the attestation as a user would (repository, workflow, tag) and writes `SHA256SUMS` and the notes |
| `release` | may write releases | Checks `SHA256SUMS` again and publishes |

The job that compiles third-party code never has the signing identity, and the job that signs never runs third-party
code. Tags matching `v*` cannot be moved or deleted.
