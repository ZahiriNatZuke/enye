# Result review: First user feedback (0.2.0)

## Review level

- Level: deep
- Judges: blind-gesture-reviewer, blind-activity-reviewer, blind-settings-reviewer, result-reviewer, design-judge
- Security reviewer: yes
- Verdict: conforms-with-notes

The three blind reviewers read the code before 0.2.0 (`blind-review.md`). After 0.2.0 was out, a result reviewer, a
security reviewer and a design judge went through the published version; what they found was fixed on `main` and
went out in 0.3.0. The design judge also reviewed the bar size card (REQ-017) and asked for nothing.

## Specification comparison

| Requirement | Implemented | Verified | Notes |
| --- | --- | --- | --- |
| REQ-001 | yes | see `verification.md` | |
| REQ-002 | yes | see `verification.md` | |
| REQ-003 | yes | see `verification.md` | |
| REQ-004 | yes | see `verification.md` | |
| REQ-005 | yes | see `verification.md` | |
| REQ-006 | yes | see `verification.md` | |
| REQ-007 | yes | see `verification.md` | |
| REQ-008 | yes | see `verification.md` | |
| REQ-009 | yes | see `verification.md` | |
| REQ-010 | yes | see `verification.md` | |
| REQ-011 | yes | see `verification.md` | |
| REQ-012 | yes | see `verification.md` | |
| REQ-013 | yes | see `verification.md` | |
| REQ-014 | yes | see `verification.md` | |
| REQ-015 | yes | see `verification.md` | |
| REQ-016 | yes | see `verification.md` | |
| REQ-017 | yes | see `verification.md` | |

## Findings

| ID | Finding | Judge A | Judge B | Status | Resolution |
| --- | --- | --- | --- | --- | --- |
| B1 | The 50 findings of the blind review, one by one in `blind-review.md` | found | agrees | confirmed | 46 fixed, 3 answered, 1 not verified |
| P1 | After 0.2.0: Tab chose in a drop-down list, the first page had entries without links, a stale "last not listening", a full-screen refusal not counted or counted per key repeat | found | agrees | confirmed | Fixed on `main` (pull request 7) and published in 0.3.0 |
| P2 | After 0.2.0: an elevated Enye lent its rights | found | agrees | confirmed | Became the change `enye-administrator-mode`, published in 0.3.0 |

## Required follow-up

- Not verified: the modifier keys after locking the session (G-14), which needs locking the owner's session.
- Not reproduced: the tester's report about the search box of the Explorer and a web messaging application. From
  0.2.0 the first page of the settings and `enye.exe --state` say why Enye did not listen, for the next report.
