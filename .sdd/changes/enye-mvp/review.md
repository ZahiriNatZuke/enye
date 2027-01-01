# Review: Enye: selector de acentos ligero para Windows

## Plan review 1 (2027-01-01, clean-context reviewer)

Verdict: revise. Findings and how each was resolved in `plan.md` and `spec.md`:

| Finding | Resolution |
| --- | --- |
| Order of swallowed and re-sent keys | Injection only inside the hook call; tag check before any state |
| Auto-repeat before the trigger and of the trigger | Defined in Approach and in the spec edge cases; unit tests |
| Single thread contradicted the plan | Plan rewritten with the borrowing, I/O and reinstall rules |
| Hook removed mid-gesture | Cancel without inserting, reset |
| Full-screen false positives | Only exclusive full screen, asked at activation |
| Hand-written FFI and GDI not in the plan | Added; struct sizes and `SendInput` return checked by the self-test |
| Space path untested end to end | Self-test runs both triggers; false starts next to PowerToys stay in unit tests |
| T5 missed REQ-009 | Added |
| Rollback incomplete | Run key and config folder added |

## Plan review 2 (2027-01-01, same reviewer, second pass)

Verdict: revise, with two changes, both applied:

| Finding | Resolution |
| --- | --- |
| Space self-test has no condition for a running PowerToys | Plan: the Space run requires Quick Accent closed, otherwise unverified; the user authorised closing it |
| REQ-007 said the hook is removed in full screen; the plan only refuses the gesture | REQ-007 reworded to match the design |
| (minor) self-test keys must not carry the tag | Stated in the test strategy; it is how the self-test was written |

## Security review (2027-01-01, clean-context security reviewer)

No high findings; nothing blocks daily use. Three findings, all fixed:

| Finding | Severity | Resolution |
| --- | --- | --- |
| Bar could write past the bitmap if `CreateDIBSection` failed after a smaller bar | medium | Size stored only when the bitmap is created; nothing is drawn or shown otherwise; width capped |
| A cancelled Windows shutdown left the agent alive without hook or tray icon | low | `WM_ENDSESSION` acts only when `wparam != 0` |
| `usage.json` kept the time of the last pick | low | Replaced by a relative order; privacy text updated |

REQ-008 verdict: no network in the agent, typed keys not stored, `asInvoker`, a single `OpenProcess` with limited query.
