# Result review: First user feedback (0.2.0)

Working table of the blind functional review (REQ-016). Three clean-context reviewers read a fixed copy of the code
(commit `550bffd`) without running it. Their reports: gesture (G-), when Enye is active (A-), settings window (V-).
The full review record (level, judges, verdict) is written when the change is verified.

## Findings of the blind review

| Id | Severity | Finding | Outcome | Status |
| --- | --- | --- | --- | --- |
| A-01/V-01 | critical | A passing read error of config.json is treated as a damaged file: the good file is set aside or overwritten with defaults | fix: tell 'cannot read' from 'invalid'; retry; never rename or save over; agent keeps its settings in memory | open |
| A-02 | critical | The verdict for the program in front is only computed on a foreground event; a dropped event leaves Enye off (or on) until the next window change | fix: the 60 s watchdog re-evaluates; a dropped event is retried after 200 ms | open |
| V-02 | critical | The last change is lost when the window is closed within 150 ms | fix: save at once; queue while a save is in flight | open |
| A-03/V-07 | major | Nothing shows that Enye is off, paused or held back, nor why | fix: status published by the agent, shown in the window, `--state` (REQ-015, REQ-010) | open |
| A-04/V-03 | major | 'Start with Windows' shows on while Windows has it disabled (StartupApproved) | fix: read it; turning the switch on clears it | open |
| A-05/V-06 | major | Another copy of Enye running (portable and installed): settings go to one and the running one ignores them; a reload that did not arrive is reported as saved | fix: compare the running agent's path with the neighbour; report whether the reload arrived | open |
| A-06 | major | A resident running as administrator cannot be told to reload or quit by a normal window | fix: allow those messages through (ChangeWindowMessageFilterEx) | open |
| A-07 | major | Single instance only looks at ERROR_ALREADY_EXISTS | fix: a null handle or access denied also means 'already running' | open |
| A-08/V-13 | major | Store apps all look like ApplicationFrameHost.exe: excluding one excludes all, their games are not detected | fix: resolve the process of the CoreWindow child, in detection and in the picker; skip cloaked windows | open |
| A-09 | major | Programs that are not games but live in a game library are held back, with no way to allow one | fix: 'never a game' list and a button next to the reason | open |
| A-10 | major | A new game is not recognised in its first session | fix: with A-02 (the watchdog rereads the list) | open |
| A-11/V-12 | major | Over-broad exclusions are accepted silently ('word' also matches 1password.exe; folder C:\) | fix: an entry ending in .exe is an exact name; the page says which open programs an entry matches; drive roots refused | open |
| A-12 | major | One unknown value in config.json resets everything (for example after going back a version) | fix: field by field; UTF-16 with BOM accepted | open |
| V-04 | major | The focus jumps to another control when a notice appears, and the next key changes another setting | fix: a stable id on every control | open |
| V-05 | major | Two settings windows overwrite each other | fix: single instance that brings the open one to the front | open |
| V-08 | major | The undo of an import is lost when changing page to look at the result | fix: kept until the next change | open |
| V-09 | major | Importing twice leaves undo without effect; a held Enter can confirm and repeat | fix: focus on Cancel, key repeats ignored, undo kept when nothing changed | open |
| V-10 | major | Punctuation keys are named after the US keyboard | fix: show the character the key types on the current layout | open |
| V-11 | major | The PowerToys notice, start with Windows and the presence of enye.exe are only read when the window opens | fix: refreshed on focus and every second (agent), redraw only on change | open |
| A-13 | minor | Saving does not force the write to disk | fix: sync_all before rename | open |
| A-14 | minor | A failed tray icon is never retried | fix: the watchdog retries | open |
| A-15 | minor | Reload reads the disk on the keyboard thread | fix: read on another thread, result posted | open |
| A-16/V-17 | minor | Game folders that can never match are accepted silently | fix: absolute path required; a note when it does not exist | open |
| A-17 | minor | usage.json that cannot be read for a moment is lost | fix: retried; not written over after a failed read | open |
| A-18 | minor | install.ps1 can leave Enye stopped when a copy fails halfway | fix: copy aside and swap; restore and start on failure | open |
| A-19 | minor | The 'downloaded from the internet' mark may be kept when installing | check with the downloaded zip; Unblock-File after the copy | open |
| A-20 | minor | The window saves its whole, possibly stale, copy | fix: reread on focus when the file changed and nothing is pending | open |
| V-14 | minor | A failed save stops being visible when changing page | fix: 'not saved' state on every page with Retry | open |
| V-15 | minor | An error already solved stays on screen | fix: cleared when the action succeeds | open |
| V-16 | minor | Entries that vanish without explanation (quotes, invisible marks, the 200 limit) | fix: cleaned on the page before comparing; a note when what was saved differs | open |
| V-18 | minor | Half-typed text is erased when another control is touched | fix: drafts kept across redraws | open |
| V-19 | minor | The slider shows a value different from the saved one | fix: rounded to 10 in sanitize | open |
| V-20 | minor | Removing the portable marker does not take the settings to the profile, and the text suggests it does | fix: the text says what to copy | open |
| V-21 | minor | Turning 'sort by usage' off erases what was learned without saying so | fix: said in the description | open |
| V-22 | minor | Texts that are not true in some cases (order of sets with sorting on, example letter, how-to per trigger) | fix: texts | open |
| G-01 | critical | A second tap of the trigger before the bar shows cancels the gesture (letter and two spaces typed, no bar) | fix: navigation keys during the wait are kept and applied when the bar opens; test | open |
| G-02 | major | Repeats of the held letter typed before the trigger stay: 'nnnñ' | fix: the repeats that were typed are erased too | open |
| G-03 | major | A foreground change during the wait swallows the Space and cancels (Start menu handing over to Search) | fix: the hand-over between the Start and Search hosts keeps the gesture | open |
| G-04 | major | The doubled letter can bring a new suggestion ('le' + e with 'leer…' in the history gives 'leé') | answer: kept as a known limit. Using the picked character as filler was built and tried; it could not be validated in the classic console with PowerShell, where the check itself stopped typing that night (it fails the same with no Enye running). The letter filler had passed there earlier the same day, so it stays | answered |
| G-05 | major | The filler is Unicode text and the erasing is keys: a program that ignores typed Unicode loses one character more | answer: cannot be told apart blind; chosen G-04 over it; stated as a known limit (virtual machine consoles, some remote desktops) | open |
| G-06 | major | With another slow keyboard hook Enye's eight events in one call can exceed the time Windows allows and the hook is dropped | fix: a hook call that took over 200 ms puts the hook back at once | open |
| G-07 | major | A hook removed by Windows takes up to 60 s to come back | fix: checked every 5 s when there was input the hook did not see | open |
| G-08 | major | Same as A-02 | fix: with A-02 | open |
| G-09 | minor | Shift+trigger as the first trigger moves forward instead of backwards | fix: Shift state taken when the letter is typed | open |
| G-10 | minor | If the focus changes with the letter held but before the trigger, the gesture goes on in the other window | fix: the window is remembered when the letter is typed | open |
| G-11 | minor | The completion fix does not apply to punctuation keys | answer: kept as a known limit with G-04: the sign of those keys depends on the keyboard layout, so they keep the plain backspace | answered |
| G-12 | minor | Esc during the wait reaches the program (and a space is typed) | fix: Esc during the wait cancels and is swallowed, as with the bar open | open |
| G-13 | minor | A Unicode key from another program (dictation, emoji panel) is swallowed and sent again without its Unicode mark | fix: such keys pass untouched | open |
| G-14 | minor | Ctrl, Alt or Win left 'stuck' after Win+L or a UAC prompt turn the gesture off | not verified: needs locking the session; recorded as a limit to check | open |
| G-15 | minor | The bar can open underneath the Start menu or the search panel | check in the nine positions; fix if confirmed | open |
