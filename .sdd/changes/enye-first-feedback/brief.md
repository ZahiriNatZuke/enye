# Brief: First user feedback: bar at the text cursor, own drop-down, tray options, pause state

## Problem

The first people to use Enye after its publication asked for seven things. Two of them already exist and were not
found; the other five are real gaps: the bar is always far from where one types, the drop-down lists do not look like
the rest of the window, the tray icon cannot be hidden, pausing is only visible in a tooltip, and minimising the
window does not send it to the tray.

## Desired outcome

Version 0.2.0, published and installed, with the five gaps closed and the two existing options easy to find, without
the resident agent using more than it does today.

## In scope

- Bar next to the text caret, as an option, with the fixed position as fallback.
- Own drop-down list in the settings window.
- Option to hide the tray icon; a second launch of Enye opens the settings.
- Tray entry "Pausar" / "Pausado"; pause shown and ended from the window; `--pause`, `--resume`, `--state`.
- Minimising the window sends it to the tray.
- Entries on the General page for "Ordenar por uso" and "Solo mantener la letra".
- Guide, READMEs and changelog in both languages; release 0.2.0.

## Out of scope

- Changing defaults (trigger, position).
- Caret lookup through UI Automation or inside terminals that report none.
- Installer, automatic updates, Authenticode.

## Constraints and risks

- The agent stays one process with hand-written Win32 and no new dependency; nothing slow inside the keyboard hook.
- The accessibility call goes into another program: it must never block the keyboard thread.
- Coordinates of programs that are not DPI aware cannot be verified on this PC (100 % scale).
- Tests that need a resident agent conflict with the one installed on the owner's PC: quit it first, start it after.
- Third-party personal data (the tester's name and voice) stays out of the repository.

## Open questions

- None that changes the specification. The owner confirmed the scope and the version on 2027-01-02.

## Log

<!-- L1 is the original request, verbatim. Redact secrets and personal data (for example an e-mail
address becomes <email redacted>) before recording. Add one short entry per session: where the work
stopped and what remains. -->

- L1 2027-01-02 Original request, verbatim:

  > First feedback on the app (2027-01-02), from its owner and from a first tester (voice notes, summarised without personal data):
  >
  > Owner, in writing: "Revisar los inputs de tipo options el menu que se despliega no esta en la linea de diseño de la app"; "deberia tener una especio de ordenamiento de las opciones segun las que mas utilice el usuario, eso a conveniencia del usuario"; "y ademas de tener la opcion de que no quede en el system tray, pero que igualmente siga funcionando en segundo plano"; "y la opcion del menu contextual del sistem tray de pausar el servicio diga pausar o pausado, y que se vea reflejado en la ui".
  >
  > Tester, by voice (summary): besides the fixed positions, an option for the bar to appear right above or below the place where one is typing, depending on the room left on the screen, so the eyes do not have to move; holding the letter for about a second should work without any modifier key; minimising the window should send it to the system tray, as closing does.
- L2 2027-01-02 The owner added: an option to hide the tray icon, the tray entry "Pausar"/"Pausado" shown in the
  window, a report that Enye "does not work" in the search box of the Explorer, in the address bar of Chrome and in
  Telegram Web (one cause found and fixed: fields that complete what is typed; the rest not reproduced), a blind
  functional review before the release, and a single version: 0.2.0, with no 0.1.3 in between.
- L3 2027-01-02 `v0.2.0` published, verified and installed. Two reviews run after the release (result, security)
  found deviations and a security weakness when Enye runs as administrator; all fixed on `main` (pull request #7),
  not published. Stopped at: the owner decides how those fixes are published (he asked for a single new version).
  Remaining after that: publish, then the `conformance` and `memory` gates and closing.
