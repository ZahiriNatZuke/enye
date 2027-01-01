# Result review: Enye: selector de acentos ligero para Windows

## Review level

- Level: deep
- Judges: result-reviewer-1 (function and looks), result-reviewer-2 (performance and release pipeline)
- Security reviewer: yes
- Verdict: conforms-with-notes

The result review was done together with the one of the publication change, on the tree of `v0.1.0`; the full findings
table is in `.sdd/changes/enye-public-release/review.md`. Every finding that touches these requirements is fixed in
`v0.1.1`.

## Specification comparison

| Requirement | Implemented | Verified | Notes |
| --- | --- | --- | --- |
| REQ-001 | yes | yes | Case and backwards navigation corrected in 0.1.1 (F-02, F-03) |
| REQ-002 | yes | yes | Edge case after a lost key-up corrected in 0.1.1 (F-04) |
| REQ-003 | yes | yes | Hook recovery made unconditional in 0.1.1 (F-22) |
| REQ-004 | yes | yes | 2 MB private, 0 ms of CPU in 30 s at rest, measured again on 0.1.1 |
| REQ-005 | yes | yes | Every setting has its control |
| REQ-006 | yes | yes | Both languages, applied without restart |
| REQ-007 | yes | partly | Hold mode corrected in 0.1.1 (F-01). Never tried with a real game in exclusive full screen |
| REQ-008 | yes | yes | Security reviewer: no high or medium findings; counters removed at start (F-09) |
| REQ-009 | yes | yes | Import can no longer empty the sets (F-05) |

## Findings

| ID | Finding | Judge A | Judge B | Status | Resolution |
| --- | --- | --- | --- | --- | --- |
| F-01 to F-05, F-09, F-12, F-14, F-15, F-19, F-21, F-22 | See the publication change | found | found | confirmed | Fixed in 0.1.1 |

## Required follow-up

- None for this change. What nobody could verify is listed in the publication change.

## Earlier reviews

### Plan review 1 (2027-01-01, clean-context reviewer)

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

### Plan review 2 (2027-01-01, same reviewer, second pass)

Verdict: revise, with two changes, both applied:

| Finding | Resolution |
| --- | --- |
| Space self-test has no condition for a running PowerToys | Plan: the Space run requires Quick Accent closed, otherwise unverified; the user authorised closing it |
| REQ-007 said the hook is removed in full screen; the plan only refuses the gesture | REQ-007 reworded to match the design |
| (minor) self-test keys must not carry the tag | Stated in the test strategy; it is how the self-test was written |

### Security review (2027-01-01, clean-context security reviewer)

No high findings; nothing blocks daily use. Three findings, all fixed:

| Finding | Severity | Resolution |
| --- | --- | --- |
| Bar could write past the bitmap if `CreateDIBSection` failed after a smaller bar | medium | Size stored only when the bitmap is created; nothing is drawn or shown otherwise; width capped |
| A cancelled Windows shutdown left the agent alive without hook or tray icon | low | `WM_ENDSESSION` acts only when `wparam != 0` |
| `usage.json` kept the time of the last pick | low | Replaced by a relative order; privacy text updated |

REQ-008 verdict: no network in the agent, typed keys not stored, `asInvoker`, a single `OpenProcess` with limited query.
