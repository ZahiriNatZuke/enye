# Plan review 1 (2027-01-01, clean-context reviewer)

Verdict: revise. Findings and resolution in `plan.md`:

| Finding | Kind | Resolution |
| --- | --- | --- |
| Private names in `.sdd/` and in test data would be published | blocking | To be removed in T1, before the first commit, from code, tests and `.sdd/`; private-terms list outside the repository, checked on tree and history before every push |
| Screenshots show the user path and excluded applications; commit author | blocking | Throwaway configuration, no About page, each image inspected; author stays as configured by the user's recorded decision |
| Nothing checks the zip between jobs; release could publish without a signature | blocking | SHA-256 as job output, compared in `attest` and `manifest`; `gh attestation verify` bound to repository, workflow and tag; explicit `needs`; `sha256sum -c`; `--verify-tag` |
| A tag on any commit gets signed | blocking | `build` requires an ancestor of `origin/main`; environment limited to `v*` tags, created before the first tag |
| `protect-main` copied from Spacewise does not require pull requests | minor | Ruleset adds pull request and required checks |
| Start with Windows only exists in the interface | minor | Done with the switch of the installed window |
| Local switch did not wait for the agent or back up | minor | `install.ps1 -Source`, waits, keeps `Enye.previous` |
| PowerToys edit too broad | minor | One key, with a copy of the file, only if PowerToys is not running |
| Wiki first page | minor | Enabled; web step documented as fallback |
| T2 cannot be green before T3 and T5 | minor | Reworded |
| Tag mismatch untested | minor | `check-repo.mjs --tag`, tested locally |
| `gh attestation verify` needs a signed-in `gh` | minor | Documented; `SHA256SUMS` works without an account |
| Portable zip may need the Visual C++ runtime | minor | Static C runtime |

## Plan review 2 (same reviewer, second pass)

Verdict: approve. Three non-blocking adjustments applied: rollback reverts one key and `Enye.previous`; `install.ps1 -Source` is part of T1; the private-terms list also runs on the wiki.
