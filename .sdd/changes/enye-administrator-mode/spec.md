# Specification: Enye can run as administrator without lending its rights

## Summary

A user can run Enye as administrator to have accents inside elevated windows. Run so, no other program of the
desktop gets through Enye anything it could not get by itself: no code run with more rights, no file written,
renamed, removed or read with more rights than that program has, no key typed into an elevated window on its
behalf. Pausing or closing Enye, or making it pick another of the characters it may type, does not count: any
program can do that to a normal Enye.

"Boundary" below means: this process has more rights than the programs of the desktop it serves. "Restricted" means
the behaviour required with a boundary.

Two limits are stated, not hidden: a file that was replaced before the user elevated it is not Enye and runs none of
this; and between looking at the window in front and sending a key there is an instant no program can close.

## Requirements

<!-- One block per requirement. Request quotes the literal fragment of the request, or says
"derived: <reason>". Verify starts with one method: test, cmd, manual or review. -->

- **REQ-001** — There is NO boundary only when all of this holds, and a value that cannot be read counts against it:
  the elevation type of the own token is not `Full`; the token has no UI access; the account of the token is the
  account of the session; and either the token is not elevated and its integrity is medium or lower, or User
  Account Control is off for the whole computer (`EnableLUA` is 0 in `HKLM`; the slider at "never notify" is not
  this), or the program that draws the desktop runs as the same
  account, elevated, with an integrity not lower than the own one (its process looked at again after it was opened).
  A normal process on a desktop without an Explorer has no boundary. The answer is taken once, at start-up.
  - Request: "daria igual si tiene o no permisos de administrados"
  - Verify: test unit tests of the decision, one row for each case: normal; normal without a desktop program; elevated by the prompt; built-in Administrator at their desktop; prompt turned off; SYSTEM; another account elevated; another account not elevated; UI access; elevated Explorer with a `Full` token; high integrity without elevation; unreadable values
- **REQ-002** — With a boundary, the resident Enye runs only when the real path of its program file (links resolved,
  compared component by component) is below a Program Files folder, and neither the file nor any folder from it up
  to that root gives a right to write, delete, or change permissions or owner to anybody but administrators, SYSTEM
  and TrustedInstaller, owner included. Otherwise, or if that cannot be read, it says why and how to fix it and ends
  with exit code 1. It is the first thing the resident does, also with `--open`.
  - Request: "evitar al 100% que otra app ejecute codigo a travez de enye"
  - Verify: test unit tests of the path decision (a sibling such as `Program Files Evil`, case, a deeper folder) and of the permission decision (default entries, a writable entry, an inherit-only entry, a foreign owner, no list at all); manual `elevated-check.ps1` (elevated from the build folder: refused)
- **REQ-003** — Restricted, `enye.exe` writes, renames, removes and creates nothing on disk, whatever it was started
  for, and does not load the usage counts from disk: they start empty and live in memory. The one exception is the
  folder the restricted self-test prepares for itself and removes, which never exists with a boundary (REQ-012).
  - Request: "evitar al 100% que otra app ejecute codigo a travez de enye"
  - Verify: test unit test of the read-only switch; cmd `enye.exe --selftest restricted` (no file appears or changes in its folder)
- **REQ-004** — Restricted, the settings are read with the rights of the desktop, not with Enye's own: the file is
  opened and read while impersonating the token of the program that draws the desktop (same account, not elevated,
  same session), only if it is a file on disk, with the read bounded, never on the thread of the keyboard hook, and
  the impersonation is always ended (if it cannot be ended, Enye ends). The path is worked out before impersonating,
  by the same rule as a normal Enye (the environment, the `portable` marker): everything that follows happens with
  the desktop's rights, so a path chosen by a program of the desktop gives it nothing. While impersonating, only
  open, file-type check and read happen: no library is loaded. A path that is not on a fixed local disk is refused
  before opening. The read has a time limit, also at start-up; past it, Enye goes on without it and later reloads
  still work. When there is no such token (another account, no desktop program): at start-up the defaults are used
  and nothing is read; on a reload, what is in memory stays.
  - Request: derived: closes the read through a planted link or a redirected folder (review finding H6, plan review 2.1)
  - Verify: test unit test of the "fixed disk, file on disk, bounded, in time" reader; cmd `--selftest restricted` (settings reach the agent through a read made while impersonating a copy of the self-test's own token, and the self-test says which token it used); manual `elevated-check.ps1` with the real token of the desktop (the settings folder turned into a junction to a folder whose `config.json` only administrators can read: those settings are not applied); review of every read site
- **REQ-005** — Restricted, only keys of the keyboard drive the gesture: a key event injected by a program
  (`LLKHF_INJECTED` or `LLKHF_LOWER_IL_INJECTED`) passes untouched and changes nothing in Enye, and what Enye knows
  about which keys are held (letter, activation key, Shift, Ctrl, Alt, Win) comes only from keyboard events it saw
  itself, never from the state Windows reports. Caps Lock is read from Windows: forging it only changes the case.
  That knowledge is cleared when the desktop is switched and whenever the hook is removed or put back after being
  absent, and a bar open for more than 15 seconds closes without sending anything.
  - Request: "evitar al 100% que otra app ejecute codigo a travez de enye"
  - Verify: test unit tests of the key table (injected events ignored, clear, a Ctrl released while the hook was absent does not stay held); cmd `--selftest restricted` (the injected gesture opens no bar and types nothing, `triggers` stays 0; the same gesture delivered inside the process as keyboard keys opens the bar and picks); manual `elevated-check.ps1` (a person types the gesture in an elevated console and the accent appears)
- **REQ-006** — Restricted, an entry of "My characters" is kept only if it, its upper-case form as Enye produces it
  (`tables::upper`) and its lower-case form are each one alphabetic character outside ASCII; the rest are dropped when the settings are loaded and
  reloaded. The built-in sets do not change.
  - Request: "evitar al 100% que otra app ejecute codigo a travez de enye"
  - Verify: test unit test (kept: `ñ`, `ß`… ; dropped: ASCII, two characters, `ﬃ`, `ﬁ`, `ı`, `ſ`, digits, symbols)
- **REQ-007** — Always: before every group of keys Enye sends (the filler and the backspaces, the picked text, the
  activation key sent again, the key that followed) the window in front is looked at; if it is not the window of the
  gesture (the hand-over from the Start menu to its search panel counts as the same), that group and everything
  after it are not sent. The filler, the backspaces and the text travel as separate groups.
  - Request: derived: review finding H1 (the race) and plan review 2.3 (a space sent to an elevated dialog)
  - Verify: cmd `enye.exe --selftest space` with a new case that brings another window to the front during the wait and during the replacement, and the existing cases; cmd `scripts/gesture-test.ps1` on real programs
- **REQ-008** — Restricted, Enye never asks another program through accessibility: the caret thread is never
  started and no COM object is received. The bar follows only the system caret.
  - Request: derived: review finding H4
  - Verify: cmd `--selftest restricted` (with the option on and a bar opened, the `caret` thread does not exist and `oleacc.dll` is not loaded); review of the three call sites
- **REQ-009** — Restricted, the settings window is started with the token of the program that draws the desktop,
  and only if that token is of the session's account, not elevated, of medium integrity or lower, without UI access
  and of the same session; with an environment built for that token, the program folder as working folder and the
  default desktop. If any of it cannot be done, nothing is started and a message says to open the settings by hand.
  At most one such start is in progress. Elevated with another account, that message is the expected result.
  - Request: "evitar al 100% que otra app ejecute codigo a travez de enye"
  - Verify: test layout of the FFI structures; manual `elevated-check.ps1` (the settings process is not elevated; its environment does not carry a variable planted in the elevated parent)
- **REQ-010** — Restricted, the messages a program with fewer rights can get through are exactly: read the settings
  again, the command message (pause, resume, open the settings window, publish the state; other values do nothing),
  close, and the taskbar-created broadcast; plus the icon's own message if Windows delivers it, besides the system
  messages Windows always lets through. None carries data
  that Enye dereferences, and none makes Enye write, or start anything except by REQ-009.
  - Request: derived: the settings window (not elevated) must still reach an elevated Enye
  - Verify: manual `elevated-check.ps1` (pause, resume, reload and close from a normal process work; a message outside the list does not arrive; the icon opens its menu when a person clicks it); review of the window procedure
- **REQ-011** — The settings window, started with a boundary, starts itself again by REQ-009 and ends; if it
  cannot, it says so and ends. It never shows its page with a boundary.
  - Request: "daria igual si tiene o no permisos de administrados"
  - Verify: manual `elevated-check.ps1` (started elevated, the process left running is not elevated)
- **REQ-012** — With a boundary, `enye.exe --selftest` in any mode, `restricted` included, refuses with a message
  and exit code 2. Without a boundary, `--selftest restricted` runs the agent with every restriction on: it injects
  the gesture and checks that it is ignored, then delivers the same gesture inside the process as keyboard keys to
  open the bar and pick. That entry exists only in the self-test. An option can only turn restrictions on, never off.
  - Request: derived: review finding H3; plan review 2.10
  - Verify: review; manual `elevated-check.ps1`; cmd CI runs `--selftest restricted` on both images
- **REQ-013** — `enye.exe --state` prints `as administrator yes|no` and, for a copy that runs as administrator, the
  settings it really reads; the diagnostics of the settings window say that Enye runs as administrator and what that
  changes.
  - Request: derived: a mode that behaves differently must say so
  - Verify: test status round trip; manual `elevated-check.ps1`
- **REQ-014** — `scripts/install.ps1 -AllUsers -Zip <release zip> -Sha256 <value>`, from an elevated PowerShell,
  takes only a zip that is already inside Program Files, with the file and every folder up to Program Files free of
  links, owned by administrators and changeable by them alone; anything else is refused before the file is opened.
  It reads the zip once, checks its SHA-256 in memory against the value given, and only then writes and unpacks it in
  a new folder inside Program Files and moves the two programs to `<Program Files>\Enye`. No command runs before the
  module path is limited to PowerShell's own and the system's. It runs nothing from the download, takes its folders
  from Windows and not from environment variables, writes the Start menu entry for all users, touches no user
  profile, keeps no previous version, and does not start Enye. From a normal PowerShell, or with a wrong value, it
  refuses and changes nothing: an installed copy stays as it was and keeps running. With an Enye running it asks it to
  close through the copy already in Program Files only, and only if that copy is protected, or refuses with a
  message. If it fails halfway, the previous installation is put back and what was staged is removed; what cannot be
  removed is named in a warning. It sets the owner of the folder to administrators. `-LogonTask` adds a scheduled task that opens the installed copy with the
  highest rights when the account running the script signs in. `-AllUsers -Uninstall` removes the folder, the entry
  and the task, and refuses a folder somebody else could change. The script is published with the release, compared
  byte for byte with the repository at the tag, and attested like the zip. `enye.exe --check-folder`, which only reads, says whether its folder passes REQ-002.
  - Request: derived: REQ-002 needs a supported way to get there (plan review 2.2)
  - Verify: cmd `scripts/install-check.ps1` in CI (the runner is an administrator): installs from a zip with the right value, refuses a wrong one leaving nothing behind, the installed `enye.exe --check-folder` passes and the one in the build folder does not, uninstall removes it
- **REQ-015** — The guide (both languages), `SECURITY.md`, the READMEs and the changelog say how to use Enye as
  administrator, what changes in that mode (typed keys only, so no on-screen keyboard, dictation or remapping tools;
  one-letter own characters; no caret following through accessibility; nothing saved), why the folder matters, how to
  get the installer script and the zip straight into a protected folder from the elevated PowerShell and check them
  before running anything, how to start Enye so at logon with a scheduled task that names the program in Program
  Files, and how to remove the per-user start; no written promise contradicts the code.
  - Request: "no podemos caer en las soluciones mediocres esas para temas importantes"
  - Verify: review
- **REQ-016** — An adversarial security review with clean context of the finished code finds no open attack path
  against the summary above; every finding is fixed or answered in `review.md`, and the manual check is run again
  after the last fix.
  - Request: "si tienes que volver a hacer una revision completa de seguridad hazlo"
  - Verify: review
- **REQ-017** — Version 0.3.0 is published from `main` with a green CI, verified (checksum, attestation, wrong tag
  and altered copy rejected) and installed on the owner's PC.
  - Request: "Que salga como 0.3.0"
  - Verify: cmd as for 0.2.0
- **REQ-018** — The findings of the full sweep are fixed or answered: counters removed when the option is off also
  after the file could not be read; a forged end-of-session message ends Enye; no look at folders on other
  computers; page policy of the settings window; installer paths taken literally; CI tool version pinned; release
  gated on the desktop checks and held to the protected environment; libraries asked for by name come from the
  system folder only.
  - Request: "si tienes que volver a hacer una revision completa de seguridad hazlo"
  - Verify: review; cmd `node scripts/ui-check.mjs` and CI
- **REQ-019** — Started with a boundary while a copy without one is running (judged by the token of its process,
  not by its title), Enye says that the running copy has no administrator rights and offers to close it and take its
  place; it never ends in silence leaving the user to believe the administrator mode is on. If that copy does not
  close, or the name is only taken by a window that imitates Enye's, it says so and ends with an exit code other
  than 0.
  - Request: derived: plan review 2.11
  - Verify: manual `elevated-check.ps1`

## Acceptance scenarios

### Scenario: accents in an elevated console

- **Given** Enye installed with `install.ps1 -AllUsers` and started with "Run as administrator"
- **When** a person holds `n` and presses the activation key in an elevated console
- **Then** the bar opens and the accent is typed there, and `--state` says `as administrator yes`

### Scenario: a program without rights tries to type through Enye

- **Given** an elevated Enye and a program without administrator rights that rewrote `config.json` with a multi-character entry
- **When** it injects the gesture with `SendInput`, or injects the release of a key the person holds, or brings an elevated window to the front while a key is waiting to be sent again
- **Then** no bar opens from injected keys, the entry is not among the characters, and nothing is sent to the new window

### Scenario: Enye elevated from the user folder

- **Given** the per-user install in `%LOCALAPPDATA%`
- **When** the user starts it with "Run as administrator"
- **Then** a message explains that an Enye run as administrator must live in Program Files and how to install it there, and nothing stays running

## Edge cases and failure behavior

- User Account Control off for the whole computer (`EnableLUA` 0), or the built-in Administrator at their own desktop: no boundary, everything as a normal Enye. The slider at "never notify" keeps the tokens split: boundary.
- Elevated with another account (another administrator's credentials, SYSTEM, a managed account): boundary; the settings are the defaults (REQ-004) and the settings window is opened by hand (REQ-009). Said in the guide and in the message.
- No desktop program (the Explorer is not running) with an elevated token: boundary; defaults; the settings window is opened by hand.
- A second start without a boundary while an elevated Enye runs: the command to open the settings reaches it (REQ-010).
- `--check-game`, `--state`, `--pause`, `--resume`, `--reload`, `--quit`, `--version`, `--probe` with a boundary: allowed anywhere; they write nothing, and `--check-game` reads by REQ-004.
- A key-up missed while restricted (the secure desktop took the keyboard): cleared on the switch of desktop; a key still believed held is corrected the next time it is pressed; an open bar closes by itself after 15 seconds.
- Portable copy unpacked in Program Files: both programs use the `data` folder next to them, by the normal rule, and a settings window without administrator rights cannot write there. The guide says the all-users install, which has no `portable` marker, is the supported one.
- The race that remains in REQ-007: the window can change between the look and the send. What can arrive there is one group: backspaces, one letter, one allowed character, or one key the person pressed.

## Non-functional requirements

- Inside the hook, restricted adds reading one flag and updating a small table; no system call is added per key. Looking at the window in front before sending is one call per group, in both modes.
- No new dependency. Hand-written FFI with sizes and offsets asserted in tests.
- Both languages for every new text.

## Non-goals

- Starting Enye elevated at logon from the settings window (documented as a scheduled task instead).
- A settings window that runs elevated, or settings kept in a protected folder.
- Code signing, and the `uiAccess` route that would need it.
- Accessibility lookups for an elevated Enye.
- Following the settings of the desktop's user when elevated with another account.

## Traceability

Every requirement maps to a task in `plan.md` and to one row in `verification.md`;
`personal-harness sdd check <slug>` proves it.
