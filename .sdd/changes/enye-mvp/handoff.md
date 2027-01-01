# Handoff: Enye: selector de acentos ligero para Windows

## Current state

- SDD status: verifying. `spec`, `plan` and `quality` approved; `conformance` and `memory` pending.
- Last completed gate: quality.
- Current revision: working tree without commits (the user has not asked for one).

## What changed

- New project: core, agent and settings window, scripts to package and install, README.
- Installed for the user in `%LOCALAPPDATA%\Programs\Enye`, with the PowerToys settings imported into `%APPDATA%\Enye`.

## Decisions

- Single-threaded agent with hand-written Win32; keys are injected inside the hook call.
- Games: excluded list, Windows game list and library folders remove the hook; exclusive full screen refuses the gesture.
- Usage counters keep a relative order, never a time.

## Next action

- The user tries it in daily use and with a real game, and decides: start with Windows, and what to do with PowerToys.
  Then the result review for the `conformance` gate.

## Memory

- Canonical note: `projects/enye/overview.md` in the Obsidian vault.
- Indexes updated: `projects/mapa-de-proyectos.md`, Claude Code `MEMORY.md`.
