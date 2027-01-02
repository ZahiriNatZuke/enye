# Result review: First user feedback (0.2.0)

Working table of the blind functional review (REQ-016). Three clean-context reviewers read a fixed copy of the code
(commit `550bffd`) without running it. Their reports: gesture (G-), when Enye is active (A-), settings window (V-).
Status: every finding is fixed, answered with its reason, or marked as not verified. The review of the finished
change (level, judges, verdict) is recorded below when the change is verified.

## Findings of the blind review

| Id | Severity | Finding | Outcome | Status |
| --- | --- | --- | --- | --- |
| A-01/V-01 | critical | A passing read error of config.json is treated as a damaged file: the good file is set aside or overwritten with defaults | tell 'cannot read' from 'invalid'; retry; never rename or save over; agent keeps its settings in memory | fixed |
| A-02 | critical | The verdict for the program in front is only computed on a foreground event; a dropped event leaves Enye off (or on) until the next window change | the 60 s watchdog re-evaluates; a dropped event is retried after 200 ms | fixed |
| V-02 | critical | The last change is lost when the window is closed within 150 ms | save at once; queue while a save is in flight | fixed |
| A-03/V-07 | major | Nothing shows that Enye is off, paused or held back, nor why | status published by the agent, shown in the window, `--state` (REQ-015, REQ-010) | fixed |
| A-04/V-03 | major | 'Start with Windows' shows on while Windows has it disabled (StartupApproved) | read it; turning the switch on clears it | fixed |
| A-05/V-06 | major | Another copy of Enye running (portable and installed): settings go to one and the running one ignores them; a reload that did not arrive is reported as saved | compare the running agent's path with the neighbour; report whether the reload arrived | fixed |
| A-06 | major | A resident running as administrator cannot be told to reload or quit by a normal window | allow those messages through (ChangeWindowMessageFilterEx) | fixed |
| A-07 | major | Single instance only looks at ERROR_ALREADY_EXISTS | a null handle or access denied also means 'already running' | fixed |
| A-08/V-13 | major | Store apps all look like ApplicationFrameHost.exe: excluding one excludes all, their games are not detected | resolve the process of the CoreWindow child, in detection and in the picker; skip cloaked windows | fixed |
| A-09 | major | Programs that are not games but live in a game library are held back, with no way to allow one | 'never a game' list and a button next to the reason | fixed |
| A-10 | major | A new game is not recognised in its first session | with A-02 (the watchdog rereads the list) | fixed |
| A-11/V-12 | major | Over-broad exclusions are accepted silently ('word' also matches 1password.exe; folder C:\) | an entry ending in .exe is an exact name; the page says which open programs an entry matches; drive roots refused | fixed |
| A-12 | major | One unknown value in config.json resets everything (for example after going back a version) | field by field; UTF-16 with BOM accepted | fixed |
| V-04 | major | The focus jumps to another control when a notice appears, and the next key changes another setting | a stable id on every control | fixed |
| V-05 | major | Two settings windows overwrite each other | single instance that brings the open one to the front | fixed |
| V-08 | major | The undo of an import is lost when changing page to look at the result | kept until the next change | fixed |
| V-09 | major | Importing twice leaves undo without effect; a held Enter can confirm and repeat | focus on Cancel, key repeats ignored, undo kept when nothing changed | fixed |
| V-10 | major | Punctuation keys are named after the US keyboard | show the character the key types on the current layout | fixed |
| V-11 | major | The PowerToys notice, start with Windows and the presence of enye.exe are only read when the window opens | refreshed on focus and every second (agent), redraw only on change | fixed |
| A-13 | minor | Saving does not force the write to disk | sync_all before rename | fixed |
| A-14 | minor | A failed tray icon is never retried | the watchdog adds the icon again when it is missing | fixed |
| A-15 | minor | Reload reads the disk on the keyboard thread | read on another thread, result posted | fixed |
| A-16/V-17 | minor | Game folders that can never match are accepted silently | absolute path required; a note when it does not exist | fixed |
| A-17 | minor | usage.json that cannot be read for a moment is lost | retried; not written over after a failed read | fixed |
| A-18 | minor | install.ps1 can leave Enye stopped when a copy fails halfway | copy aside and swap; restore and start on failure | fixed |
| A-19 | minor | The 'downloaded from the internet' mark may be kept when installing | the installer clears the mark on its copies; checked in CI by install-check.ps1 | fixed |
| A-20 | minor | The window saves its whole, possibly stale, copy | reread on focus when the file changed and nothing is pending | fixed |
| V-14 | minor | A failed save stops being visible when changing page | 'not saved' state on every page with Retry | fixed |
| V-15 | minor | An error already solved stays on screen | cleared when the action succeeds | fixed |
| V-16 | minor | Entries that vanish without explanation (quotes, invisible marks, the 200 limit) | cleaned on the page before comparing; a note when what was saved differs | fixed |
| V-18 | minor | Half-typed text is erased when another control is touched | drafts kept across redraws | fixed |
| V-19 | minor | The slider shows a value different from the saved one | rounded to 10 in sanitize | fixed |
| V-20 | minor | Removing the portable marker does not take the settings to the profile, and the text suggests it does | the text says what to copy | fixed |
| V-21 | minor | Turning 'sort by usage' off erases what was learned without saying so | said in the description | fixed |
| V-22 | minor | Texts that are not true in some cases (order of sets with sorting on, example letter, how-to per trigger) | texts | fixed |
| G-01 | critical | A second tap of the trigger before the bar shows cancels the gesture (letter and two spaces typed, no bar) | navigation keys during the wait are kept and applied when the bar opens; test | fixed |
| G-02 | major | Repeats of the held letter typed before the trigger stay: 'nnnñ' | the repeats that were typed are erased too | fixed |
| G-03 | major | A foreground change during the wait swallows the Space and cancels (Start menu handing over to Search) | Start and Search count as one place; gesture in the Start search checked for real ("ñ", "piñ") | fixed |
| G-04 | major | The doubled letter can bring a new suggestion ('le' + e with 'leer…' in the history gives 'leé') | answer: kept as a known limit. Using the picked character as filler was built and tried; it could not be validated in the classic console with PowerShell, where the check itself stopped typing that night (it fails the same with no Enye running). The letter filler had passed there earlier the same day, so it stays | answered |
| G-05 | major | The filler is Unicode text and the erasing is keys: a program that ignores typed Unicode loses one character more | known limit, documented: it cannot be told apart blind; those programs are to be excluded | answered |
| G-06 | major | With another slow keyboard hook Enye's eight events in one call can exceed the time Windows allows and the hook is dropped | a hook call that took over 200 ms puts the hook back at once | fixed |
| G-07 | major | A hook removed by Windows takes up to 60 s to come back | checked every 5 s when there was input the hook did not see | fixed |
| G-08 | major | Same as A-02 | with A-02 | fixed |
| G-09 | minor | Shift+trigger as the first trigger moves forward instead of backwards | Shift state taken when the letter is typed | fixed |
| G-10 | minor | If the focus changes with the letter held but before the trigger, the gesture goes on in the other window | the window is remembered when the letter is typed | fixed |
| G-11 | minor | The completion fix does not apply to punctuation keys | answer: kept as a known limit with G-04: the sign of those keys depends on the keyboard layout, so they keep the plain backspace | answered |
| G-12 | minor | Esc during the wait reaches the program (and a space is typed) | Esc during the wait cancels and is swallowed, as with the bar open | fixed |
| G-13 | minor | A Unicode key from another program (dictation, emoji panel) is swallowed and sent again without its Unicode mark | such keys pass untouched | fixed |
| G-14 | minor | Ctrl, Alt or Win left 'stuck' after Win+L or a UAC prompt turn the gesture off | needs locking the session, which was not done on the test machine; recorded as unverified | not verified |
| G-15 | minor | The bar can open underneath the Start menu or the search panel | confirmed with a screenshot (bar hidden under the search panel) and fixed: the bar opens right above the panel | fixed |
