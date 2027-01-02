# Result review: Enye can run as administrator without lending its rights

## Review level

<!-- Level: quick (1 judge), standard (2 judges) or deep (2 judges + security reviewer + compatibility).
Minimum: standard for lite, deep for standard. The diff may raise the level, never lower it.
Judges: the judge names separated by commas or semicolons; their count must reach the level's minimum,
for example "Judges: result-reviewer-1, result-reviewer-2". -->

- Level: deep
- Judges: adversarial-security-reviewer (clean context, finished code, commit 0ac3557 re-checked against faea6da), main-session
- Security reviewer: yes
- Verdict: conforms-with-notes

## Specification comparison

| Requirement | Implemented | Verified | Notes |
| --- | --- | --- | --- |
| REQ-001 | yes | unit tests of every row; CI prints the facts of the runner | `rights.rs`, `token.rs` |
| REQ-002 | yes | unit tests; `--check-folder` in CI from Program Files and from the build folder; manual check | `start_with_more_rights`, `token::protected` |
| REQ-003 | yes | unit test; `--selftest restricted` | |
| REQ-004 | yes | unit tests of `read_as`; `--selftest restricted`; manual check (file only administrators can read) | |
| REQ-005 | yes | unit tests of the table; `--selftest restricted`; manual typed gesture | a modifier that only Windows reports also blocks (review finding 6) |
| REQ-006 | yes | unit tests | full-width forms excluded too |
| REQ-007 | yes | self-test cases in the three modes; gesture in real programs | Start and its search count only from the Windows folder |
| REQ-008 | yes | `--selftest restricted` (no caret thread, no accessibility library) | |
| REQ-009 | yes | layout tests; manual check | |
| REQ-010 | yes | manual check | |
| REQ-011 | yes | manual check | |
| REQ-012 | yes | CI on both images; manual check | |
| REQ-013 | yes | round trip test; manual check | the claim is checked with Windows, not with the title (review finding 5) |
| REQ-014 | yes | installer check in CI | stricter after the review: the zip must already be in a protected folder |
| REQ-015 | yes | review | guide page in both languages |
| REQ-016 | yes | this file | |
| REQ-017 | yes | release verified as the earlier ones, plus the attestation of the installer | `v0.3.0` |
| REQ-018 | yes | `ui-check`, CI | |
| REQ-019 | yes | manual check | an earlier elevated version is offered to be replaced too |

## Findings

<!-- Status: confirmed (both judges), suspected (one judge), escalated (judges contradict; the user
decides and the decision goes in Resolution). -->

| ID | Finding | Judge A | Judge B | Status | Resolution |
| --- | --- | --- | --- | --- | --- |
| F1 | High. The elevated installer copied a file chosen by another program (junction plus object link, or a UNC path) into a folder every user can read, before checking its SHA-256 | found | agrees | confirmed | Fixed: the zip must already be inside Program Files, free of links, owned and changeable by administrators only; it is read once and checked in memory before anything is written. Check in CI |
| F2 | Medium. A wrong SHA-256 removed the copy already installed and said "Nothing was installed" | found | agrees | confirmed | Fixed: a failure undoes exactly what was done (`$placed`, `$replaced` set after the move); folders are renamed whole; leftovers are named in a warning. Two new checks in CI |
| F3 | Medium, unvalidated. `Join-Path` ran before the module path was limited | found | agrees | confirmed | Fixed: the first statement uses .NET only. The guide opens PowerShell with `-NoProfile` and limits the module path first |
| F4 | Medium with another account. An elevated `enye --state` looked for `portable` next to the program of whatever window had Enye's class (a UNC path authenticates) | found | agrees | confirmed | Fixed: with a boundary nothing is looked up at a path from another process unless it is a verified administrator copy in a protected folder |
| F5 | Low to medium. "as administrator yes" came from the window title, which any program can write | found | agrees | confirmed | Fixed: `token::agent_elevated` reads the token of the process or, when it cannot, asks whether the window refuses a message (UIPI), in `--state` and in the settings window |
| F6 | Low, unvalidated. A Ctrl sent by a program and left down turned Enye's backspaces into Ctrl+Backspace in an elevated window | found | agrees | confirmed | Fixed: restricted, a modifier Windows reports also blocks the gesture; in every mode nothing is sent with Ctrl, Alt or Win down. New case in `--selftest restricted` |
| H1 | Hardening: leftovers of a replaced version removed in silence | found | agrees | confirmed | Fixed: warning that names the folder |
| H2 | Hardening: the checked path was the real one, the one used later was as started | found | agrees | confirmed | Fixed: with a boundary the settings window is started from the real path |
| H3 | Hardening: at sign-in before the Explorer, factory settings with no retry | found | agrees | confirmed | Fixed: the read is tried again while somebody is at the computer; the state says "factory settings" |
| H4 | Hardening: a failure to create the bar was taken for "already running" | found | agrees | confirmed | Fixed: it is said, exit code 1 |
| H5 | Hardening: any program named like the search of Windows counted as the Start menu | found | agrees | confirmed | Fixed: only from the Windows folder |
| H6 | Hardening: full-width letters as own characters | found | agrees | confirmed | Fixed and tested |
| H7 | Hardening: an elevated 0.2.0 already running was taken as good | found | agrees | confirmed | Fixed: offered to be replaced |
| H8 | Hardening: `--quit` of an installed copy with weak permissions | found | agrees | confirmed | Fixed: not run unless protected; the installer refuses over such a folder |
| H9 | Hardening: the per-user Start menu entry has the same name | found | agrees | confirmed | Guide: remove the per-user installation |
| N1 | REQ-018: `folder_exists` missed mixed separators and network drives | found | agrees | confirmed | Fixed |

Second pass, on the fixes (commit `c78fa1b`): findings 1, 2, 3, 5 and 6 closed; 4 closed in its direct form.

| ID | Finding | Judge A | Judge B | Status | Resolution |
| --- | --- | --- | --- | --- | --- |
| A | High, unvalidated. The elevated interactive PowerShell the guide told to open loads `PSReadLine` from the user's Documents before the first pasted line; user environment variables and `App Paths` are two more doors | found | agrees | confirmed | Fixed: the guide opens `C:\Windows\System32\cmd.exe /d` by its full path, clears the variables that make PowerShell load code, runs PowerShell non-interactive by its full path, and says plainly what no recipe can protect against |
| B | Low, unvalidated. A race in an elevated `enye --state` between two looks for the window could still reach a UNC path | found | agrees | confirmed | Fixed: one look gives the window and its process; `token::protected` refuses from the text anything not on a fixed disk before opening it. Unit test |
| C | Medium, unvalidated. The download could be replaced through the user's proxy settings and a certificate authority of the user; the installer script was compared with nothing | found | agrees | confirmed | Fixed: `install.ps1` is published with the release, compared byte for byte with the repository at the tag and attested like the zip; checking both signatures is a normal step of the guide |
| H10 to H18 | Hardening: the task block of the guide, the uninstall, the order of the folder check, a new copy that cannot be removed, the factory-settings mark, the unresolved start path in the portable lookup, a missing self-test case, a false sentence in the guide | found | agrees | confirmed | Fixed: `-LogonTask` in the installer replaces the pasted task; the uninstall refuses a folder others can change; folders are checked from Program Files down; warning; the mark follows what is in memory; the real path is used; new case; sentence removed |

Areas where the reviewer found no attack path, with its reasoning: typing chosen text into an elevated window, the
token functions, library loading and accessibility, file and registry access, the messages that pass UIPI, the command
line, the settings window, the other steps of the all-users installer.

## Required follow-up

- Done: the manual check with elevation prompts after these fixes (see `verification.md`).
- The release workflow now publishes and attests `install.ps1`: that part runs for the first time with the tag.
- Not validated by execution, only by reading: F1's link trick, F3's module precedence and F6's persistence of an
  injected Ctrl across a change of window. The fixes do not depend on whether they hold.
