// Writes the release notes for a version: its section of CHANGELOG.md plus how to verify the download.
//   node scripts/release-notes.mjs <version> <owner/repo> <zip name> > RELEASE_NOTES.md
import fs from 'node:fs';

const [version, repo, zip] = process.argv.slice(2);
if (!version || !repo || !zip) {
  console.error('usage: release-notes.mjs <version> <owner/repo> <zip name>');
  process.exit(2);
}
const lines = fs.readFileSync(new URL('../CHANGELOG.md', import.meta.url), 'utf8').split(/\r?\n/);
const start = lines.findIndex(line => line.startsWith(`## [${version}]`));
if (start < 0) {
  console.error(`CHANGELOG.md has no entry for ${version}`);
  process.exit(1);
}
const rest = lines.slice(start + 1);
const end = rest.findIndex(line => line.startsWith('## ['));
const body = rest.slice(0, end < 0 ? rest.length : end).join('\n').trim();

console.log(`${body}

## Download and verify

Unzip \`${zip}\` into a folder of your own and run \`enye.exe\`. Nothing is installed and no administrator rights are needed.

- **Checksum** (no account needed): compare the SHA-256 of the zip with \`SHA256SUMS\`.
  \`\`\`powershell
  (Get-FileHash ${zip} -Algorithm SHA256).Hash.ToLower()
  \`\`\`
- **Signature**: the zip carries a build provenance attestation signed by this repository's release workflow
  (Sigstore, no private key involved). With the GitHub CLI signed in:
  \`\`\`powershell
  gh attestation verify ${zip} --repo ${repo} \`
    --signer-workflow ${repo}/.github/workflows/release.yml --source-ref refs/tags/v${version}
  \`\`\`

\`install.ps1\` is only for running Enye as administrator, which needs it installed in Program Files: it carries
the same attestation as the zip, and the guide page "Enye as administrator" says how to use it.

The executables have no Authenticode signature, so Windows SmartScreen may show a warning the first time.
Details: [docs/signing.en.md](https://github.com/${repo}/blob/v${version}/docs/signing.en.md).`);
