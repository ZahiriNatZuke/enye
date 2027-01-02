# Research: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Current behavior

- **Drop-downs.** `select()` in `crates/settings/ui/app.js:153` builds a native `<select>`; four places use it (language,
  theme, trigger, key of a custom character). The closed control is styled in `app.css:136-144`, but the list that opens
  is drawn by the browser and cannot be styled: it is the one part of the window that does not follow its design.
- **Sorting by usage exists.** `sortByUsage` (`config.rs:75`, default on) is the switch "Ordenar por uso" on the Bar
  page (`app.js:374`). The PowerToys import keeps whatever PowerToys had, so an imported configuration can have it off.
- **Holding the letter without another key exists.** Trigger `hold` (`config.rs:26`), "Solo mantener la letra" on the
  Activation page, with its own hold time of 200 to 2000 ms (`app.js:272`). The default trigger is Space.
  Both suggestions were made by people who had the option two clicks away and did not see it.
- **Where the bar appears.** `bar::show` (`bar.rs:434`) picks one of nine fixed places inside the work area of the
  monitor of the active window. Nothing looks at the text caret.
- **Tray.** The resident agent always adds its icon (`app.rs:init`, `tray_update`). Its menu has "Configuración…",
  "En pausa" (checked while paused) and "Salir" (`app.rs:553`). Pausing lives only in the agent's memory
  (`App::paused`); the tooltip says so, nothing else does.
- **The settings window is another process** (`enye-settings.exe`) that lives only while open. It knows whether the
  agent runs (`sys::agent_running`, asked when the window gets the focus) but not whether it is paused. Minimising it
  sends it to the taskbar like any window; closing it ends the process and the agent stays in the tray.
- **A second `enye.exe`** finds the mutex and exits without doing anything (`app.rs:init`, "already running").
- **Talking to the agent** is a posted window message: `MSG_RELOAD` (`lib.rs:18`), found by window class.

## Impact map

| Area | Current responsibility | Expected impact | Evidence |
| --- | --- | --- | --- |
| `crates/core/src/config.rs` | Shape, defaults and validation of `config.json` | Two new optional fields (`atCaret`, `trayIcon`); version stays 1 | `Config` has `#[serde(default)]` and no `deny_unknown_fields`: 0.1.x reads a 0.2.0 file and ignores them |
| `crates/core/src/lib.rs`, `sys.rs` | Message to the agent, agent lookup | State query and commands (pause, resume, open settings) | `notify_agent`, `close_agent` |
| `crates/core` (new pure function) | — | Where the bar goes for a given caret, bar size and work area, with tests | placement today is inline in `bar.rs:449-472` |
| `crates/agent/src/bar.rs` | Layout, drawing and placing of the bar | Optional anchor rectangle; monitor and DPI taken from it | `active_monitor`, `show` |
| `crates/agent/src/app.rs`, `win.rs` | Hook, tray, messages | Caret lookup, optional icon, menu label, new messages, second launch | `tray_menu`, `wndproc`, `init` |
| `crates/agent/src/main.rs` | Command line | `--pause`, `--resume`, `--state` | existing `--reload`, `--quit` |
| `crates/settings/src/main.rs` | Commands of the window | Agent state, pause and resume, minimise to tray | `agent_running` command |
| `crates/settings/ui/*` | The window | Own drop-down, new switches, pause state, shortcuts to existing options, texts in both languages | `select`, `pages.general`, `pages.bar` |
| `scripts/ui-check.mjs`, `selftest.rs` | Real-program checks | New checks for each of the above | 36 window checks, 23 self-test checks |
| `docs/wiki/*`, READMEs, changelog, screenshots | Guide | New options, new command-line options | `docs/wiki/Settings.md`, `Usage.md` |

## Existing conventions

- The agent depends only on `enye-core` and declares Win32 by hand in `win.rs`; no new crate is needed for this change.
- Nothing slow runs inside the keyboard hook; settings are applied on `MSG_RELOAD` without restarting.
- The window has no framework and no packages; every control keeps the keyboard focus across a redraw (`data-fid`),
  has a real disabled state, an accessible name and works in light, dark and contrast themes.
- Every text exists in Spanish and English (`i18n.js`); `scripts/check-repo.mjs` fails otherwise.
- An interface is reviewed with the Impeccable skill before it is presented (owner's rule).

## Dependencies and integrations

- No dependency is added, removed or upgraded.
- New system calls, all in libraries Windows already ships: `oleacc.dll` (`AccessibleObjectFromWindow`), `ole32.dll`
  (`CoInitializeEx`, `CoUninitialize`), `user32.dll` (`SendMessageTimeoutW`, `MonitorFromPoint`, `ClientToScreen`).

## Risks and unknowns

- **Confirmed by a probe (2027-01-02, this PC):** Notepad reports a Win32 caret (`GetGUIThreadInfo`, screen 449,473,
  1x18). Edge 159 reports none, but its accessibility caret (`OBJID_CARET`, `accLocation`) answers with the right place
  in 9 ms the first time and under 1 ms after, without turning on a screen reader. So: Win32 first, accessibility second.
- **Assumption:** other Chromium and Electron programs behave like Edge. Terminals and programs that draw their own
  text may report no caret at all; there the fixed position is used, and the guide says so.
- **Risk: a call into another program from the agent's only thread.** The accessibility call is answered by the
  foreground program; if that program hangs, the caller waits. It therefore runs on a second thread that exists only
  while the option is on, and the keyboard thread never waits for it.
- **Risk: coordinates of programs that are not DPI aware** on a scaled display may be off. Not testable on this PC at
  100 % scale; recorded as not verified.
- **Unknown:** how much memory COM and `oleacc` add to the agent. It only applies with the option on; to be measured.
- Hiding the tray icon removes the only visible way into the settings, so a second launch of `enye.exe` must open them.
