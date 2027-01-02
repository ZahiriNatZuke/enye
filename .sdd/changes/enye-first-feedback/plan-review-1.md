# Plan review 1: First user feedback (0.2.0)

- Reviewer: clean-context plan reviewer (static reading only; nothing was run)
- Date: 2027-01-02
- Verdict: revise (approvable with changes)

## Findings

| Id | Severity | Finding | Evidence | Change asked for | Status |
| --- | --- | --- | --- | --- | --- |
| P-01 | blocking | The caret request is sent when the hold timer is armed, which happens inside the keyboard hook (and on every letter in "just hold the letter"); it contradicts REQ-005 and asks before knowing whether Win32 has a caret | `app.rs:248`, `:313-316`, `:338`; `machine.rs:222-224` | Do all of it when the bar is shown (`Action::Show` only comes from `tick`, that is from the timer): Win32 first, then tell the second thread. To avoid the bar jumping, its showing may be delayed about 30 ms with a timer, never with a wait | open |
| P-02 | major | A late answer can move the bar of another gesture | plan, "the bar moves once" | Each request carries a gesture number and the window; the answer is posted and applied only if both match and the bar is still visible; unit test | open |
| P-03 | major | The life cycle of the second thread is not defined: COM mode, joining at exit with a hung program, threads created without end, a panic aborting the agent (`panic = "abort"`) | `app.rs:607-609`, `Cargo.toml:22` | `COINIT_MULTITHREADED`; one thread and one pending request at most; `Release` before `CoUninitialize`; never join at exit; no `unwrap`; ask `hwndFocus`, then the active window | open |
| P-04 | major | No automatic test goes through the accessibility path: the self-test box is an `EDIT`, answered by Win32 | `selftest.rs:119-121` | Two self-test cases: force the accessibility path on the own box; a window on another thread that takes seconds to answer `WM_GETOBJECT`, checking that keys keep their time and the bar shows at the fixed position | open |
| P-05 | major | Linking `oleacc` and `ole32` normally loads them at start and may cost memory with the option off | `win.rs:277-405` | Load `oleacc.dll` from the second thread, from System32 only, or measure and justify; measure memory with the option off and on | open |
| P-06 | major | Minimise can lose the last change (the save waits 150 ms), an undo notice, half-typed text; Win+M would close the window too | `app.js:87-103`, `:28` | Save what is pending before closing and do not close if it fails; minimise normally while there is an undo notice or half-typed text; document Win+M | open |
| P-07 | major | With the icon hidden there is no visible way out of Enye; the resident may be refused the foreground when it opens the settings; a second portable copy would edit another configuration; `TaskbarCreated` always adds the icon and reload only modifies it | `app.rs:569`, `:586`, `:531`, `:634`, `:476`; `config.rs:204-222` | Keep the message to the resident and call `AllowSetForegroundWindow` first; the switch text and the guide say how to open the settings and how to exit; T3 adds or removes the icon on reload and respects the option when Explorer restarts; test for REQ-007 | open |
| P-08 | major | The checks with an agent have no safeguard for the installed one | `sys.rs:244`, `ui-check.mjs:25-28`, `:225` | The script skips those checks when an agent already runs and never closes it; it always closes its own agent, also on error or timeout; write down the local procedure; a local skip is not evidence for REQ-008 or REQ-010 | open |
| P-09 | major | T5 and T6 cannot be verified in the proposed order: `ui-check.mjs` drives `<select>` directly and finds switches by position; `shots.mjs` is in no task; the page has no window permissions, so minimising in a test needs Win32 | `ui-check.mjs:101`, `:114`, `:119`, `:127`, `:141`; `shots.mjs:27` | Move each change of the script into its task, add `shots.mjs`, describe how the test minimises (for example `ShowWindow` from PowerShell) | open |
| P-10 | minor | The state answer can be ambiguous: 0.1.2 answers 0 to an unknown message; a query can time out | `app.rs:636` | A fixed "alive" bit; tell apart stopped, no answer and older version; answer "unknown" when the state cannot be read | open |
| P-11 | minor | Message numbers can clash: `WM_APP + 2` is already the private tray message | `app.rs:31` | Gather every number in `lib.rs` or start at `WM_APP + 16` | open |
| P-12 | minor | The once-a-second query needs rules | — | `SendMessageTimeoutW` with `SMTO_ABORTIFHUNG` and a short limit, off the window's thread; no overlapping queries; redraw only on change (a redraw closes the drop-down and cuts a slider drag); check it really stops when minimised | open |
| P-13 | minor | The new drop-down loses its accessible description and the focus bookkeeping counts every button | `app.js:136`, `:19`, `:532` | Give the new button the description and a `data-fid`; options are not buttons | open |
| P-14 | minor | "Held back by game mode" in the state comes from no requirement | plan, approach | Drop it or justify it | open |
| P-15 | minor | The measurement at rest is placed before the install | plan, T7 and T9 | Measure the built program in T7 and again in T9 | open |

## Not reviewed

`i18n.js`, `release.yml`, the guide, `state.json`, `verification.md`. Configuration compatibility was checked and is
fine in both directions (0.1.x drops the new fields when it saves; the plan should say so).
