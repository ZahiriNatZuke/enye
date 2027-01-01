# Brief: Enye: selector de acentos ligero para Windows

## Problem

PowerToys is installed only for Quick Accent. It keeps three processes and about 200 MB of private memory resident, and
its game mode misses borderless games, so 16 executables had to be excluded by hand.

## Desired outcome

A small own application with the same gesture, a fraction of the memory, working game detection and a Windows 11
style settings window.

## In scope

- Resident agent, settings window, import of the current PowerToys settings, measurement and packaging script.

## Out of scope

- Changing or removing PowerToys, publishing, signing, auto-update.

## Constraints and risks

- Written from scratch: ideas from other projects, no code. Windows 11 look (user, mid-session, 2027-01-01).
- Keyboard hooks are sensitive: no key logging, no network in the agent, no elevation.

## Open questions

- None open. Turning Quick Accent off in PowerToys and starting Enye with Windows are the user's call.

## Log

<!-- L1 is the original request, verbatim. Redact secrets and personal data (for example an e-mail
address becomes <email redacted>) before recording. Add one short entry per session: where the work
stopped and what remains. -->

- L1 2027-01-01 Original request, verbatim:

  > Hacer una implementación por parte de nosotros, desde cero y sin forkear, en el lenguaje que prefieras, de lo que hace Quick Accent de PowerToys: dejando apretada una letra más espacio sale un menú arriba en el centro con las opciones. De poco consumo de procesador y RAM, proceso de segundo plano, rápida, estable y segura, configurable con una interfaz agradable, con más o menos las mismas settings que tiene esa opción de PowerToys, y que detecte un modo juego.

- L2 2027-01-01 Research, spec, plan (two reviews), implementation, security review and verification done in one
  session. Installed and running with the imported settings. Stopped at: conformance gate, waiting for the user's
  hands-on trial, a real game in front, and the decisions on start with Windows and PowerToys.
