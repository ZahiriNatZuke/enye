# Handoff: Enye can run as administrator without lending its rights

## Current state

- SDD status: closing, to be closed with this record
- Last completed gate: conformance
- Current revision: `64d7d74` on `main`, tag `v0.3.0`

## What changed

- A restricted mode for an Enye with more rights than the programs of the desktop: keyboard keys only, settings
  read with the rights of the desktop, nothing written, no accessibility, settings window started with the rights of
  the desktop, only from a protected folder of Program Files, honest state.
- In every mode, each group of keys Enye sends goes to the window of the gesture or nowhere.
- `install.ps1 -AllUsers` (published and attested with the release), `--check-folder`, `--selftest restricted`.

## Decisions

- Refusing to run elevated was rejected by the owner as a mediocre answer. The rule of the design: remove every
  input a program without rights controls, instead of validating it.
- The zip must already be in a protected folder before the elevated installer opens it; the guide opens a command
  prompt by its full path, never an interactive PowerShell, and says what no recipe can protect against.
- "As administrator" is asked of Windows (token, or a message refused by UIPI), never read from a window title.
- The restricted self-test delivers keys inside the process, because every key a test can send through Windows is an
  injected one; the entry exists only there and the self-test refuses with a boundary.

## Next action

- None owed. If the tester reports again that Enye does nothing in a program, ask for `enye.exe --state` right
  after the failure.

## Memory

- Canonical note: `projects/enye/overview.md` in the Obsidian vault
- Indexes updated: the Enye pointer of the project memory (`MEMORY.md`), extended to elevated programs and installers
