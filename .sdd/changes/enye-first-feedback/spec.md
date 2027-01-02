# Specification: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Summary

Version 0.2.0 answers the first feedback: the bar can appear where the user is typing, the drop-downs look like the
rest of the window, the tray icon can be hidden, pausing is named clearly and shown in the window, minimising the window
sends it to the tray, and the two options people asked for without knowing they existed are easy to find.

## Requirements

- **REQ-001** — Every drop-down of the settings window opens a list drawn by the window itself, in its style and in
  its light, dark and contrast themes, and works with the keyboard: Enter, Space or Alt+Down open it, the arrows, Home
  and End move, Enter picks, Esc closes without changing the value, and the focus returns to the control.
  - Request: "Revisar los inputs de tipo options el menu que se despliega no esta en la linea de diseño de la app"
  - Verify: cmd `node scripts/ui-check.mjs` (no `<select>` left; open, move, pick, cancel; accessible roles)
- **REQ-002** — The General page names "Ordenar por uso" with its current state and a control that opens its page.
  - Request: "deberia tener una especio de ordenamiento de las opciones segun las que mas utilice el usuario, eso a conveniencia del usuario"
  - Verify: cmd `node scripts/ui-check.mjs` (the entry exists, shows the state and leads to the Bar page)
- **REQ-003** — The General page names "Solo mantener la letra" with the current trigger and a control that opens its page.
  - Request: "holding the letter for about a second should work without any modifier key"
  - Verify: cmd `node scripts/ui-check.mjs` (the entry exists, shows the trigger and leads to the Activation page)
- **REQ-004** — With the new option on, the bar appears centred on the text caret and right above it, or right below
  when there is no room above, always inside the work area of the monitor of the caret. When the caret cannot be
  known, the chosen fixed position is used. The option is off by default.
  - Request: "an option for the bar to appear right above or below the place where one is typing, depending on the room left on the screen"
  - Verify: test unit tests of the placement function; cmd `enye.exe --selftest space` (bar next to the caret of its own edit box); manual in Notepad and Edge
- **REQ-005** — Looking for the caret never delays a key: nothing of it runs inside the keyboard hook, and a program
  that does not answer cannot block the keyboard thread.
  - Request: derived: the bar at the caret must not make typing worse than in 0.1.2
  - Verify: cmd `enye.exe --selftest space` (a case that goes through the accessibility path and a case with a window that does not answer: keys keep their time and the bar shows at the fixed position); review of the threading
- **REQ-006** — A switch hides the tray icon. Enye keeps working without it, the change applies without restarting,
  and the switch says how to open the settings afterwards.
  - Request: "y ademas de tener la opcion de que no quede en el system tray, pero que igualmente siga funcionando en segundo plano"
  - Verify: cmd `enye.exe --state` reports the icon hidden and the probe still types an accent; manual look at the tray
- **REQ-007** — Starting `enye.exe` while Enye is already running opens the settings window, and the window says how
  to exit Enye when the tray icon is hidden.
  - Request: derived: without the tray icon there must still be a way into the settings and out of Enye
  - Verify: cmd a second `enye.exe` with a test agent running makes a settings window appear in the foreground
- **REQ-008** — Minimising the settings window while the tray icon is shown closes the window and leaves Enye in the
  tray. With the icon hidden, or with Enye not running, minimising behaves as in any window.
  - Request: "minimising the window should send it to the system tray, as closing does"
  - Verify: cmd `node scripts/ui-check.mjs` (minimise with and without the icon)
- **REQ-009** — The entry of the tray menu reads "Pausar" while Enye works and "Pausado", with its mark, while paused
  ("Pause" and "Paused" in English).
  - Request: "y la opcion del menu contextual del sistem tray de pausar el servicio diga pausar o pausado"
  - Verify: test unit test of the label; manual look at the menu
- **REQ-010** — The settings window shows that Enye is paused within two seconds of pausing it from the tray: in the
  status under the name and in a notice with a button that resumes it. `enye.exe --pause`, `--resume` and `--state` do
  and report the same from a console.
  - Request: "y que se vea reflejado en la ui"
  - Verify: cmd `node scripts/ui-check.mjs` with an agent on a throwaway configuration (pause, status, resume)
- **REQ-011** — Every new text exists in Spanish and English; the guide, the READMEs and the changelog describe the new
  options and command-line options.
  - Request: derived: the repository rule that every text and guide page exists in both languages
  - Verify: cmd `node scripts/check-repo.mjs`; review of `docs/wiki/`
- **REQ-012** — With the default configuration the resident agent uses no more than in 0.1.2: at most 2.5 MB of
  private memory and no CPU at rest. The new window controls pass an Impeccable review.
  - Request: derived: the owner's rules that something new cannot be worse than what it replaces and that an interface is reviewed before it is presented
  - Verify: cmd measurement of the installed agent at rest; review with the Impeccable skill
- **REQ-014** — In a field that completes what is being typed (the address bar of a browser, the Run box, the address
  bar of the Explorer) the gesture leaves the chosen character alone, not the letter next to it.
  - Request: "en la barra de búsqueda de Windows, del menú inicio no funciona, tampoco en la de Chrome, seguramente la causa sea la misma. Resuelve eso y busca otros fallos similares que puedan haber"
  - Verify: test unit tests with a simulated field that completes; cmd `enye.exe --selftest` (a real text box that completes paths); cmd `scripts/gesture-test.ps1 -Target omnibox -Visit …`
- **REQ-015** — When Enye is not listening in the program in front (excluded application, game, exclusive full screen,
  paused, turned off), the settings window and `enye.exe --state` say so and say why, naming the program.
  - Request: "Cristhiam me dice que […] no funciona" and "en el telegram web tampoco": a report that could not be reproduced and that nothing in the program helps to explain
  - Verify: cmd `node scripts/ui-check.mjs` with an agent and an excluded test program in front; cmd `enye.exe --state`
- **REQ-016** — Before the release, clean-context reviewers go through the whole functional side of the program
  looking for silent failures, and every finding is fixed or answered with its reason.
  - Request: "tú investigas tanto esos casos de error como otros errores silenciosos que no se han identificado aún, con alguna revisión [adversarial con agentes ciegos] de todo el tema funcional de la aplicación, y todo lo que encuentres por el camino […] se corrige o se hace antes de la versión nueva"
  - Verify: review three blind reports and the table of findings with the outcome of each
- **REQ-017** — The bar has three sizes, chosen in **Settings → Bar**: small, medium and large. Medium is the size
  the bar always had and stays the default, so nothing changes for who does not touch the option; small is about a
  fifth smaller and large about a third larger, on top of the scale of the monitor.
  - Request: "deberíamos tener una opción para el tamaño de ese menú, como tener 3 niveles, que sea pequeño, mediano y grande […] como está ahora lo veo grande. No sé si el tamaño de ahora debería ser el intermedio o el más grande, eso te lo dejo a ti […] que esté por debajo, que sea un poquito más chiquito"
  - Verify: test unit test of the option and its default; cmd `enye.exe --selftest` (the bar measured in the three sizes); cmd `node scripts/ui-check.mjs`
- **REQ-013** — Version 0.2.0 is published with its attestation and checksums, verified like the earlier ones and
  installed on the owner's PC.
  - Request: "si arranca con todos eso cambios para sacarlos en la version 0.2.0"
  - Verify: cmd `sha256sum -c`, `gh attestation verify`, `install.ps1 -Source`, `enye.exe --probe`

## Acceptance scenarios

### Scenario: bar at the caret

- **Given** the option "next to where you type" is on and the user is typing in Notepad in the middle of the screen
- **When** they hold `n` and press Space
- **Then** the bar appears centred on the caret, just above the line

### Scenario: no room above

- **Given** the same option and a caret on the first line of a window at the top of the screen
- **When** the bar opens
- **Then** it appears just below the line, fully inside the screen

### Scenario: caret unknown

- **Given** the same option and a program that reports no caret
- **When** the bar opens
- **Then** it appears at the fixed position chosen in the settings

### Scenario: pause from the tray

- **Given** the settings window is open and Enye is working
- **When** the user picks "Pausar" in the tray menu
- **Then** the menu entry reads "Pausado", and within two seconds the window says Enye is paused and offers to resume

### Scenario: no tray icon

- **Given** the tray icon is hidden
- **When** the user starts Enye again from the Start menu or its folder
- **Then** the settings window opens and Enye keeps running as before

## Edge cases and failure behavior

- A caret rectangle that is empty, or outside every monitor, counts as unknown.
- If the accessibility answer arrives after the bar is already shown at the fixed position, the bar moves once, and
  only if the answer belongs to the gesture and the window that are still on screen.
- Minimising does not close the window while a change is being saved, a save has failed, an undo notice is open or
  text is half typed in a box; then it behaves as in any window. Win+M and "show desktop" count as minimising.
- In a field that is already at its length limit when the letter is typed, the replacement erases one character too
  many (the field refuses the extra copy of the letter). This is a known limit, stated in the guide.
- A foreground program that never answers leaves the lookup thread waiting; later lookups are skipped while it waits,
  and the bar keeps using the fixed position. The keyboard is not affected.
- A bar wider than the room beside the caret is clamped to the work area, as the fixed positions already do.
- In exclusive full screen and in game mode nothing changes: the bar is refused before any lookup.
- Pausing or resuming when no agent runs does nothing and the window says Enye is not running, as today.
- `--pause`, `--resume` and `--state` with no agent exit with code 1; `--state` prints `stopped`.
- A configuration saved by 0.2.0 read by 0.1.x: the new fields are ignored. Read by 0.2.0 without them: defaults.
- With the drop-down open, a click outside, a scroll of the page, Tab or the window losing the focus close it without
  changing the value. A list longer than the room below opens upwards or scrolls.

## Non-functional requirements

- Security: the agent reads four numbers from the foreground program's accessibility object and nothing else; it never
  reads text. The new messages let a program of the same user pause Enye or open its settings, which that program
  could already do by closing the agent. No new network access, no new dependency.
- Privacy: nothing new is stored. The privacy texts stay true.
- Accessibility: the drop-down exposes `combobox`, `listbox` and `option` roles with the selected and active option,
  keeps a visible focus ring, and works in the contrast themes.
- Performance: see REQ-005 and REQ-012. The window asks for the agent's state once a second only while visible.
- Compatibility: Windows 10 and 11; the checks run on both images in CI.

## Non-goals

- Changing the default trigger or the default position.
- A list of programs that are never games: nothing shows yet that the report behind REQ-015 comes from game mode.
- Finding the caret through UI Automation text patterns, or inside terminals that report none.
- A tray icon for the settings window, a pause with a timer, or pausing per application.
- An installer or automatic updates.

## Traceability

Every requirement maps to a task in `plan.md` and to one row in `verification.md`;
`personal-harness sdd check <slug>` proves it.
