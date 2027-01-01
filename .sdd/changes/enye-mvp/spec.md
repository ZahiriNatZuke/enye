# Specification: Enye: selector de acentos ligero para Windows

## Summary

Holding a letter and pressing Space shows a small bar with its accented variants; releasing the letter inserts the
selected one. It runs in the background with very little memory and CPU, steps aside in games, and has a settings window.

## Requirements

- **REQ-001** — With letter + trigger held past the delay, the bar appears and releasing the letter replaces it with the selected character.
  - Request: "dejando apretada una letra más espacio sale un menú arriba en el centro con las opciones"
  - Verify: test state machine tests, plus an end-to-end run that types into a real window
- **REQ-002** — Fast typing never loses, delays or reorders a character: a false start yields exactly the typed keys in order.
  - Request: "rápida, estable"
  - Verify: test state machine tests for false starts and rollover
- **REQ-003** — The bar never stays stuck: focus change, missed key release, Escape or suppression closes it.
  - Request: "estable"
  - Verify: test state machine tests for cancel and lost key-up
- **REQ-004** — The agent at rest uses under 15 MB of private memory and under 0.1 % of one core.
  - Request: "De poco consumo de procesador y RAM, proceso de segundo plano"
  - Verify: cmd measurement script over a 30 s idle window
- **REQ-005** — The settings cover trigger (Space, arrows, both, hold), delays, nine positions, character sets, order by usage, start from the left, description, game mode and excluded apps.
  - Request: "con más o menos las mismas settings que tiene esa opción de PowerToys"
  - Verify: test config round-trip, clamping and defaults
- **REQ-006** — A settings window in Spanish and English edits everything and the agent applies it without a restart.
  - Request: "configurable con una interfaz agradable"
  - Verify: manual screenshots of every section and a live reload check
- **REQ-007** — With a game in front the gesture never starts: for the Windows game list, a game library folder or the manual list the keyboard hook is removed and it returns afterwards; in exclusive full screen the hook stays and the gesture is refused at the moment of activation.
  - Request: "que detecte un modo juego"
  - Verify: test classification tests, plus a check against this PC's registry
- **REQ-008** — No network access in the agent, no logging or storage of typed keys, no elevation, and no process access beyond limited query.
  - Request: "segura"
  - Verify: review security review of hook, injection and process access
- **REQ-009** — The user can add their own characters per key and import the current PowerToys settings.
  - Request: derived: keeps the current setup and covers characters the built-in sets lack
  - Verify: test import test with the real settings shape

## Acceptance scenarios

### Scenario: expected path

- **Given** the agent running with Spanish on and a text field focused
- **When** the user holds `n`, presses the trigger, waits for the bar and releases `n`
- **Then** the field contains `ñ`

### Scenario: fast typing

- **Given** the same state and a 300 ms delay
- **When** the user types `n`, Space, `e` overlapping the keys within 100 ms
- **Then** the field contains `n e`

## Edge cases and failure behavior

- Missing or invalid config: safe defaults, and the broken file is kept as `config.json.bad`.
- Second instance: exits at once.
- Ctrl, Alt or Win held: never activates. Shift and Caps Lock give uppercase.
- Another key while the bar is visible: inserts the selection first, then the key.
- PowerToys Quick Accent running: the settings window warns about the conflict.
- A letter held until it repeats and then the trigger: only the last repeated letter is replaced.
- Full screen: only exclusive full screen counts; borderless games are caught by the other signals.
- A mouse click during the gesture is not detected (the gesture lasts while the letter is held).

## Non-functional requirements

- Windows 10 1809+ and 11 x64, per-monitor DPI, light and dark themes, no focus stealing.
- Config writes are atomic. Settings window is a separate process that frees its memory on close.

## Non-goals

- Changing or uninstalling PowerToys, auto-update, publishing, signing, text expansion, and elevated windows.

## Traceability

Every requirement maps to a task in `plan.md` and to one row in `verification.md`;
`personal-harness sdd check <slug>` proves it.
