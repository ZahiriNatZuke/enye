# Result review: Enye: public repository, CI and signed releases

## Review level

- Level: deep
- Judges: result-reviewer-1 (function and looks), result-reviewer-2 (performance and release pipeline)
- Security reviewer: yes
- Verdict: does-not-conform

The only requirement not met is REQ-002: the guide is written and versioned in `docs/wiki/`, but the GitHub wiki
repository does not exist until its owner creates the first page in the web interface, so it could not be published.
Everything else conforms with the notes below. Once the wiki is pushed and listed, the verdict becomes
conforms-with-notes.

The three reviewers read the tree of `v0.1.0` with a clean context and did not see each other's output. Before them,
the settings window went through a design critique (a design judge and an automatic detector); its fixes are in
`v0.1.0` (commit `784db9d`) and what was left (undo) is in `v0.1.1`.

## Specification comparison

| Requirement | Implemented | Verified | Notes |
| --- | --- | --- | --- |
| REQ-001 | yes | yes | Public, MIT, description, topics, READMEs, security policy and changelog in place |
| REQ-002 | partly | no | Pages exist in `docs/wiki/`; publication waits for the owner to create the first wiki page |
| REQ-003 | yes | yes | Green on every push and on pull request 1 |
| REQ-004 | yes | yes | `v0.1.0` and `v0.1.1` built, attested and published by the workflow |
| REQ-005 | yes | yes | Both releases downloaded without an account and verified; an altered copy is rejected |
| REQ-006 | yes | yes | Gitleaks on tree and history, private-terms list, GitGuardian on the pull request, security reviewer step 6 |
| REQ-007 | yes | yes | Published build installed, starts with Windows, Quick Accent off with a backup of the file |
| REQ-008 | yes | yes | This review; 28 findings, 27 fixed and 1 kept with its reason; patch `v0.1.1` |
| REQ-009 | yes | yes | Unit test and a run of the published zip; since 0.1.1 the browser cache stays in `data` too |

## Findings

"Judge A" is the function judge and "Judge B" the performance and release judge; findings of the security reviewer say
so. Each was checked against the code, and where possible by running it, before being fixed.

| ID | Finding | Judge A | Judge B | Status | Resolution |
| --- | --- | --- | --- | --- | --- |
| F-01 | "Just hold the letter" ignored exclusive full screen: holding a letter in a full-screen game opened the bar | found | — | confirmed by reading `machine.rs` and `app.rs` | 0.1.1: asked before the first repeat is swallowed, answer cached for 1 s; unit test `hold_mode_tells_when_a_press_would_start_the_wait` |
| F-02 | Case decided when the trigger arrived, not when the letter was typed | found | — | confirmed | 0.1.1: `Armed` keeps the case; test `case_is_decided_when_the_letter_is_typed` |
| F-03 | `Shift+Space` did not move backwards after Shift was released in an upper-case gesture | found | — | confirmed | 0.1.1: releasing Shift clears the mark; test `shift_released_and_pressed_again_moves_backwards` |
| F-04 | A letter pressed within 1.1 s of a lost key-up was swallowed | found | — | confirmed | 0.1.1: no silence period in that branch; test `letter_pressed_again_right_after_a_lost_key_up_is_typed` |
| F-05 | Importing a selection Enye cannot map left the bar with no characters | found | — | confirmed | 0.1.1: the sets in use stay, `ALL` maps to every set; test `a_selection_enye_cannot_map_never_leaves_the_bar_empty` |
| F-06 | Battle.net games are installed outside any library folder, so the promise of detecting them was false | found | — | confirmed (default install path is outside knowledge of the repo) | 0.1.1: promise removed from the window, READMEs and guide; the guide says how to add them |
| F-07 | Command-line options printed nothing in an interactive terminal | found | — | confirmed by running it in a console of its own | 0.1.1: the agent attaches to the parent console; guide shows `\| Out-Host`; checked on a console screen buffer |
| F-08 | Portable mode wrote the WebView2 cache to the profile | found | found (security) | confirmed: folder `dev.enye.settings` appeared after a portable run | 0.1.1: cache kept in `data\webview`; checked that the profile folder is not created |
| F-09 | Usage counters survived when sorting was turned off with Enye closed | found | found (security) | confirmed | 0.1.1: removed at start; checked with a throwaway settings folder |
| F-10 | "Start with Windows" showed on for an entry pointing elsewhere, and could be set from a removable drive | found | found (security) | confirmed | 0.1.1: state compares the path; refused on removable and network drives |
| F-11 | The window did not say the settings were reset when the agent found them damaged first | found | — | confirmed | 0.1.1: `reset_pending` looks at `config.json.bad` |
| F-12 | Pasted paths with quotes or invisible direction marks were stored unusable or dropped in silence | found | — | confirmed | 0.1.1: quotes and marks are removed, the entry stays; test extended |
| F-13 | The import confirmation listed less than what is replaced | found | — | confirmed | 0.1.1: full list in the window and the guide; import can be undone |
| F-14 | "Start from the left" did nothing with Space or hold and did not say so | found | — | confirmed | 0.1.1: disabled with an explanation unless the arrows can open the bar |
| F-15 | A bar with many long entries could be wider than the screen | found | — | confirmed by reading `bar.rs` | 0.1.1: width limited to the work area, the bar follows the selection; tests for the scroll |
| F-16 | READMEs and security policy said the hook is removed also in exclusive full screen | found | found (security) | confirmed | 0.1.1: texts corrected |
| F-17 | Links between guide pages do not work when read under `docs/wiki/` | found | — | confirmed | 0.1.1: `docs/wiki/README.md` sends readers to the wiki |
| F-18 | PowerShell 7 missing from the build requirements | found | — | confirmed | 0.1.1: added to both pages |
| F-19 | The Epic Games launcher and the Unreal editor counted as games | found | — | confirmed | 0.1.1: left out; test added; guide explains the general case |
| F-20 | Verification instructions carried a fixed version | — | found | confirmed | 0.1.1: a `$v` variable, explained once |
| F-21 | Usage counters written on the keyboard thread after every pick; settings window started from it | — | found | confirmed | 0.1.1: written 3 s after the last pick on another thread; the window is started from another thread |
| F-22 | A machine left armed after a missed key-up blocked the recovery of a hook removed by Windows | — | found | confirmed | 0.1.1: the armed letter is forgotten when no longer held; the hook is also put back every minute while idle |
| F-23 | `Sleep(1)` inside the hook lasts about 16 ms | — | found (optional) | confirmed, not changed | Kept: the pause exists for terminals that drop a character glued to the Backspace, and a shorter one cannot be tested against all of them. It happens once per inserted character, never on normal typing |
| F-24 | The release did not require green checks on the tagged commit | — | found | confirmed | 0.1.1: the build job reads the check runs of the commit |
| F-25 | `install.ps1` could report success with another copy left running | — | found | confirmed | 0.1.1: any copy is asked to exit; the path of what runs is checked |
| F-26 | A tag on a commit outside `main` could run its own copy of the workflow | security | — | confirmed as a single-owner residual risk | Ruleset `release-tags-by-admins`: only repository administrators create `v*` tags. A required reviewer on the `release` environment is left to the owner |
| F-27 | The plain verification command accepted an attestation from any workflow of the repository | security | — | confirmed | 0.1.1: the strict command (`--signer-workflow`, `--source-ref`) is the one published, also in the release notes |
| F-28 | "Never connects to the internet" could not be promised for the WebView2 runtime | security | — | confirmed | 0.1.1: WebView2 is started with background networking off and the texts say what Enye can and cannot promise |

## Required follow-up

- Publish the guide: create the first page of the wiki in the web interface, push `docs/wiki/*.md` (without
  `README.md`) to `enye.wiki.git`, clone it to confirm the pages, then record REQ-002 as verified.
- Not verified by anyone: a real game in exclusive full screen, Windows 10, a removable drive, and the cause of an
  isolated delay of about 1.5 s seen twice on one key during early testing (the self-test now reports how long a key
  took to reach Enye, to tell Enye's time from time spent before it).
