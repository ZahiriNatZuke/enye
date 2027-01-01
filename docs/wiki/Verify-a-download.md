# Verify a download

> En español: [Verificar una descarga](Verificar-una-descarga)

Every release has two ways to check that the zip you downloaded is the one the project built.

## Checksum (no account needed)

Each release includes a file named `SHA256SUMS`. Compute the hash of your download and compare:

```powershell
$v = '0.1.1'   # the version you downloaded
(Get-FileHash "Enye-$v-portable-x64.zip" -Algorithm SHA256).Hash.ToLower()
```

The result must be the same text as the first column of `SHA256SUMS`.

## Signature

The zip carries a build provenance attestation: a signature that says which repository, which workflow and which tag
built it. It is made with [Sigstore](https://www.sigstore.dev/) and there is no private key behind it.

With the [GitHub CLI](https://cli.github.com/) installed and signed in (`gh auth login`):

```powershell
$v = '0.1.1'   # the version you downloaded
gh attestation verify "Enye-$v-portable-x64.zip" --repo ZahiriNatZuke/enye `
  --signer-workflow ZahiriNatZuke/enye/.github/workflows/release.yml --source-ref "refs/tags/v$v"
```

It ends with a line saying the verification succeeded. A file changed after the build fails, and so does a file that
was signed by anything other than the release workflow of this repository for that version.

## About the SmartScreen warning

The programs are not signed with a paid Authenticode certificate, which is what Windows SmartScreen looks at. The
warning does not mean the file is damaged; it means Windows does not know the publisher. Verify the download as above
and then choose **More info → Run anyway**.

More detail: [docs/signing.en.md](https://github.com/ZahiriNatZuke/enye/blob/main/docs/signing.en.md).
