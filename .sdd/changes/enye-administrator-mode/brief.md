# Brief: Enye can run as administrator without lending its rights

## Problem

A keyboard hook without administrator rights does not see keys typed into elevated windows, so the only way to have
accents there is to run Enye as administrator. Run so, Enye is a program with more rights than the rest of the
desktop whose inputs (its settings, the keys it sees, the messages it takes) and whose neighbours (its settings
window, its folders) are in the hands of programs without those rights. 0.2.0 guarded none of it; refusing to run
elevated was rejected by the owner as the wrong answer; a first set of guards was broken by an adversarial review.

## Desired outcome

Enye can be run as administrator, and no program of the desktop gets through it anything it could not get by
itself. The mode says what it is, is installed by a supported path, and is checked on a real desktop.

## In scope

- The question "does this process have more rights than the desktop?" and everything that depends on it in
  `enye.exe` and `enye-settings.exe`.
- An installer path into a folder only administrators can change.
- The findings of the full security sweep made with this one.
- Version 0.3.0, which also carries the fixes made after 0.2.0.

## Out of scope

- Code signing and the `uiAccess` route. A settings window that works elevated. Starting elevated at logon from the
  settings window (documented as a scheduled task).

## Constraints and risks

- The mode cannot run in CI: the runners have no elevation prompt and no boundary. Decisions are unit-tested, the
  restrictions are exercised end to end through an option that can only turn them on, and the real thing needs a
  person at the prompt.
- Hand-written FFI for tokens, security descriptors and process creation: sizes and layouts are asserted in tests.
- No new dependency.
- Rollback: if 0.3.0 misbehaves, the fix is a new version; 0.2.0 must not be recommended for elevated use. Without a
  boundary the risk of this change is REQ-007 (a key held back when the window changes mid-gesture) and the sweep
  fixes, all covered by the self-test and the real-program checks.

## Open questions

- None that changes the specification. Unknowns about Windows itself are listed in `research.md` and settled by the
  manual check.

## Log

<!-- L1 is the original request, verbatim. Redact secrets and personal data (for example an e-mail
address becomes <email redacted>) before recording. Add one short entry per session: where the work
stopped and what remains. -->

- L1 2027-01-02 Original request, verbatim:

  > a ver lo que no entiendo es por que la solucion de seguridad es negarse a ejecutar codigo de otra app es no permitirse correr con permisos de administrador, creo que esa no era la solucion correcta, la solucion correcta es evitar al 100% que otra app ejecute codigo a travez de enye, ahi si que habriamos solucionado el problema y daria igual si tiene o no permisos de administrados. / si tienes que volver a hacer una revision completa de seguridad hazlo, pero no podemos caer en las soluciones mediocres esas para temas importantes. / [decision] Retener la 0.2.1 hasta tenerlo. / Que salga como 0.3.0
