# Changelog

All notable changes to Enye are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.4.1] - 2027-01-02

### Changed

- **Just hold the letter**: the bar now opens with the first variant already selected, as with Space and the arrows.
  Hold `o`, release it when the bar shows and you get `ó`, with no other key. `Esc` keeps the plain letter.

## [0.4.0] - 2027-01-02

### Added

- **Check for updates**, in the settings window: when it opens (it can be turned off) or with a button in About. It
  downloads the new version only when asked, checks its signature, replaces the programs and opens again. If anything
  fails everything stays as it was. `enye.exe` still has no network code.
- The programs say who publishes them, and the installer adds Enye to the list of installed programs of Windows, with
  its version and its uninstall.

### Fixed

- **The bar next to the text cursor now works in many more programs**: File Explorer, the search of Windows, Telegram,
  WhatsApp and others that only tell where the cursor is through UI Automation, the newer accessibility of Windows. It
  is asked when the two older ways give no answer, for the position only and never for the text. As before, an Enye
  that runs as administrator asks nothing of other programs.
- In the Start menu and the search of the taskbar the bar shows beside the panel, on the side closest to the cursor,
  and no longer far above. It cannot be over the line: Windows draws those panels above every window.
- With the mouse over the bar the pointer is the normal arrow, not the busy one.
- The settings window no longer opens empty and flickering: it shows once its page is drawn.
- Updating with the installer no longer leaves the previous version in a folder aside: it is removed once the new one
  runs. The settings are not touched, as before.
- The drop-down lists of the settings window lose the shadow that looked like a dirty halo on the dark theme.

## [0.3.0] - 2027-01-02

Enye can run as administrator, to work inside windows that run as administrator, without lending those rights to
anybody. And what three more reviews found once 0.2.0 was out: one of the result against what was asked for, two of
security.

### Added

- **Enye as administrator.** Windows hides the keys typed into elevated windows from normal programs, so Enye has to
  be elevated to work there. An elevated program is a target for every other program of the session, so an Enye that
  has more rights than the desktop trusts nothing those programs can touch:
  - it answers only to keys of the keyboard. Keys sent by a program pass through untouched, and it keeps its own count
    of the keys held instead of asking Windows, whose answer can be forged. The on-screen keyboard, dictation, remote
    control and key remapping tools do not open the bar in this mode;
  - it reads its settings with the rights of the desktop, not its own, from a fixed disk only, with a limit on size
    and time, and uses of "My characters" only single non-English letters;
  - it writes, renames and removes nothing: the order by usage lives in memory;
  - it asks nothing of other programs through accessibility;
  - it starts its settings window with the rights of the desktop and a clean environment, or not at all; that window,
    opened as administrator, opens itself again without those rights;
  - it starts only from a folder inside Program Files that nobody but administrators can change, and says why when it
    does not;
  - opened while a copy without those rights runs, it says so and offers to take its place;
  - `--state` and the settings window say that it runs as administrator.
  The guide has a new page, "Enye as administrator", with all of it.
- `install.ps1 -AllUsers -Zip <release zip> -Sha256 <value> [-LogonTask]`, to run elevated: installs Enye in Program
  Files from a release zip that is already in a protected folder, checked in memory before anything is written;
  `-LogonTask` adds a scheduled task that opens it as administrator at sign-in, and `-AllUsers -Uninstall` removes
  everything. The script is published with the release and carries the same attestation as the zip.
- **Bar size**: small, medium or large, in **Settings → Bar**. Medium is the size the bar always had.
- `enye.exe --check-folder` says whether a copy is where it may run as administrator.
- `enye.exe --selftest restricted` runs the agent as it runs as administrator. CI runs it on both images.

### Security

- **Whatever Enye types goes to the window of the gesture, or nowhere.** Before each group of keys it sends (the
  backspaces, the text, a key sent again) it looks at the window in front; if another window took the keyboard in
  between, nothing more is sent. The Start menu handing over to its search panel still counts as one place.
- The two programs load system libraries from the Windows folder only, also those loaded later.
- The settings window cannot be navigated away from its own page, and a network path typed as a game folder is not
  looked up.
- A message that says the session is ending ends Enye, wherever it came from: it never stays alive and deaf.
- With "Sort by usage" off, counters that could not be removed when Enye started are removed as soon as they can be.
- The release waits for the checks of both Windows images, and the installer script takes every path literally.
- A forged internal message could make Enye read a made-up address and end. The message carries nothing now.
- Many requests to reload the settings in a row start one read, not one thread each.
- Starting Enye again gives the right to come to the front to the copy that runs, not to every program.
- A settings or counters file of an absurd size is refused before it is read, and a program name shown in the window
  loses the marks that change the direction of text.

### Changed

- **The two entries of the first page lead to their page.** "Just hold the letter" says the activation key in use and
  links to Activation; "Sort by usage" links to Bar.
- **Tab closes a drop-down list without choosing.** In 0.2.0 it took the highlighted choice, so looking at the list
  and moving on changed the setting.
- In a drop-down list, the choice the keyboard is on has a ring: its fill alone was the same as the chosen one's.
- A remark about what was just typed (too long, already in the list, a folder that is not there) carries a warning
  icon and marks the field, instead of reading as a hint.
- The first page says "the last time, Enye did not respond in ..." instead of "held back".

### Fixed

- The first page kept saying why Enye had not listened in a program after that reason was gone (the program taken
  off the excluded list, game mode turned off). The reason is asked again with the new settings and stays only while
  it is true.
- With "just hold the letter", a bar refused in exclusive full screen was not counted in the diagnostics. It counts
  once for each key held, not for each of its repeats.
- A program whose system text cursor cannot be believed (no height, off the screen) was never asked through
  accessibility, so the bar stayed at its fixed position there.
- Every five seconds Enye asked the notification area to refresh an icon that was already there. It looks once a
  minute now, and only with someone at the computer.
- Opening the settings from Enye waited for a settings window that did not answer.
- With an installed Enye and a portable one, each with its settings window open, opening the settings of one could
  bring the window of the other to the front.
- In a contrast theme, a switch that was on inside a group turned off looked like one that could be used.
- A frame showed along the side bar after some changes of page.

### Checks

- What the window does when it is minimised or opened twice is checked in CI on both Windows images
  (`scripts/window-check.ps1`); in 0.2.0 that was a script outside the repository.

## [0.2.0] - 2027-01-02

The first feedback from people using Enye, and a blind review of everything it does: three reviewers read the code
without running it, each on one part (the gesture, when Enye is active, the settings window), and every finding was
fixed or answered before this version.

### Added

- **The bar next to the text cursor** (Bar > "Bar next to the text cursor", off by default). It opens right above the
  line you are typing, or below when there is no room. Programs with a system caret answer at once; browsers and the
  programs built on them are asked through accessibility from a second thread, so a key never waits for the answer.
  Where a program does not say where the cursor is (the Start search, for one), the bar opens at the fixed position.
  The second thread is started when the option is turned on, so the first gesture does not pay for it.
- **Enye without an icon** (General > "Icon next to the clock"). It keeps working in the background. Starting Enye
  again, from the Start menu or from its folder, opens the settings; the settings window has "Exit Enye" for that case.
- **A Start menu entry**, added by `install.ps1`. It runs `enye.exe --open`: starts Enye if needed and shows the settings.
- **Minimising the settings window sends it to the tray**: with Enye running and its icon there, the window closes
  and the icon is what stays. Not while something is unsaved, half typed or waiting for an answer.
- **The state of Enye in the window**: running, paused, off, stopped, a copy from an older version, or another copy
  than the one next to the window. A pause made from the icon shows within a second, with "Resume" next to it;
  the window can also pause Enye.
- **Why it is not working here**: the window says in which program Enye last held back and why (excluded, a game for
  Windows, a game folder, exclusive full screen), with the way out next to it. About > Diagnostics has counters of what
  happened since Enye started: triggers, bars shown, characters inserted, gestures dropped by a window change and
  refusals in full screen. They are numbers only, never keys or text.
- `enye.exe --state` prints the same in a console, `--pause` and `--resume` do what the menu does, and `--open` starts
  Enye and shows the settings.
- **"Never games"** (Games and apps): programs that live in a game library or that Windows has recorded as games, and
  are not. "Not a game", next to the reason, adds the program in one click.
- On the first page, switches for "Just hold the letter" and "Sort by usage": both existed, and people asked for them.

### Changed

- **The drop-down lists are the window's own.** The system's list opens outside the window and cannot follow its look.
  The new one works with the mouse and the keyboard (arrows, Home, End, typing a letter, Enter, Esc, Tab), says what it
  is to a screen reader and follows the light, dark and contrast themes.
- The pause entry of the tray menu reads "Pause" while Enye works and "Paused", ticked, while it is paused.
- An excluded application written with `.exe` now stands for that program only (`word.exe` no longer matches
  `1password.exe`). Without `.exe` it still matches every program with that text in its name, and after adding one the
  window says which open programs it reaches.
- A game folder has to be the full path of a folder. A whole drive is refused: it would turn Enye off everywhere.
- The keys that carry a sign are named by what they type on the keyboard in use, not by the US layout.
- Settings are saved at once, one after another, instead of a moment later.
- The installer copies the new programs aside and swaps folders; if that fails it puts the previous ones back and
  starts them again. The copies do not carry the "downloaded from the internet" mark.

### Fixed

- **In a field that completes what is being typed** (the address bar of a browser, the Run box, the address bar of
  the Explorer, a spreadsheet cell) the letter stayed next to the accent: "nñ" instead of "ñ". Those fields leave
  their suggestion selected after the letter, and the backspace Enye sent only removed the suggestion. Enye now types
  the letter once more, which replaces the suggestion if there is one, erases both copies and types the character.
- **A second tap of the activation key before the bar opened** cancelled the gesture and typed the letter and two
  spaces. It now moves to the second choice, and the bar opens at once.
- **A letter held a little too long** before the activation key left its repeats behind ("nnnñ"). They are replaced too.
- **The settings could be reset when the file could not be read for a moment** (an antivirus or a backup holding
  it): the good file was set aside as damaged. A file that cannot be read is now left alone; Enye keeps the settings it
  had and the window asks to try again instead of showing the defaults.
- **One value Enye did not know reset everything**, for example after going back to an older version. Each setting is
  now read on its own; only the unknown one takes its default.
- **Enye could stay off, or on, after a change of window that Windows did not announce.** The program in front is
  looked at again a fifth of a second after a notice that came too early, and every 5 seconds while there is typing.
  The keyboard listener that Windows removes on its own comes back within those 5 seconds, not within a minute.
- **The last change could be lost** when the window was closed right after it.
- **Two settings windows overwrote each other.** There is one window per configuration; opening it again brings the
  first one to the front. A file changed from outside is read, never written over.
- "Start with Windows" showed on while Windows had it turned off in its list of startup apps. Turning it on in Enye
  now puts it back.
- A copy of Enye running as administrator did not get the changes saved by the window.
- Store applications all looked like the same program, so excluding one excluded all of them. Each is now recognised
  by its own program.
- A change of window while the letter was held carried the gesture to the other window. The Start menu handing the
  keyboard to its search panel no longer cancels it.
- `Shift` pressed after the letter now means "backwards" from the first step; `Esc` during the wait cancels without
  typing a space; text sent by other programs (dictation, the emoji panel) is no longer touched.
- In the window: the focus no longer jumps to another control when a notice appears; half-typed text survives a
  redraw and a change of page; the undo of an import survives a look at another page and still goes back to the
  original after importing twice; a failed save stays visible, with "Try again", until it works; quoted paths and
  repeated entries are recognised before they are added, and a refusal is always explained.
- The usage counters on disk are not written over when they could not be read at start.

### Known limits

- In a field that is already at its length limit when the letter is typed, the replacement erases one character too
  many, because the field refuses the extra copy of the letter.
- Where the field completes again after the doubled letter (typing "le" and asking for "é" with "leer…" in the history
  of the address bar), one letter too many is left. Using the accented character as the extra copy was tried and
  could not be validated in every console, so it was not shipped.
- A program that ignores typed Unicode text (some remote desktops and virtual machine consoles) loses the letter and
  the character before it. Exclude those programs.
- The sign keys keep the single backspace, so the first fix above does not reach them.

### Checks

- The self-test types into a box that really completes what is typed, holds a letter until it repeats, taps the
  activation key twice, cancels during the wait, and opens the bar next to a system caret, next to a caret found by
  accessibility and in front of a program that does not answer.
- The window checks find every control by name, drive the new lists with mouse and keyboard, and run against a real
  Enye on throwaway settings: a pause made outside shows in the window, and what the window does reaches Enye.
- The installer is run from a first install to the uninstall, with a failure halfway, on both Windows images.
- The checks go through every page of the settings window on the latest Windows image too: from an elevated process
  a recent WebView2 takes no browser arguments from the environment, so they give the port through the machine policy.
- `scripts/gesture-test.ps1` does the gesture in real programs (a browser page, its address bar, consoles, the Run
  box, the Explorer, the Start search, Notepad), reads what ended up written and says where the bar opened.

## [0.1.2] - 2027-01-01

Found while verifying 0.1.1 on the Windows 10 generation.

### Fixed

- With the default accent colour of Windows 10, the text of accent buttons and the knob of the switches were drawn
  black on blue; they are white again, as Windows draws them.

### Changed

- Every change is now also run for real on both generations of Windows (Server 2022, which is the Windows 10 one, and
  the latest image): the agent's self-test through the keyboard hook on both, and the settings window page by page on
  Server 2022. On the latest image the window is only checked to open, because its WebView2 ignores the debugging flag
  the page checks connect through.
- `scripts/fullscreen-test.ps1` checks the bar against a program in Direct3D exclusive full screen.

## [0.1.1] - 2027-01-01

Fixes from a full review of 0.1.0: function, looks, performance and security.

### Fixed

- "Just hold the letter" now respects exclusive full screen: holding a letter in a full-screen game no longer opens
  the bar.
- Upper or lower case is decided when the letter is typed, not when the activation key arrives, so the bar always
  matches the letter on screen.
- After releasing Shift, `Shift+Space` moves backwards also when the gesture began in upper case.
- A letter pressed again right after the bar closed on its own is no longer lost.
- If Windows removes the keyboard listener on its own, Enye puts it back within a minute, also when a key-up was
  missed.
- Usage counters are written a few seconds after the last pick and on another thread, so a slow disk never delays a
  key; with "Sort by usage" off they are removed at start too.
- A bar with more characters than fit on the screen follows the selection instead of running off the edge.
- Portable mode keeps the cache of the settings window in `data\webview`; nothing is written to the profile.
- Importing from PowerToys never leaves the bar without characters, and the confirmation lists everything it replaces.
- Pasted paths keep working: surrounding quotes and invisible direction marks are removed instead of the entry.
- The command-line options answer in the terminal they are typed in.
- The Epic Games launcher and the Unreal editor are no longer treated as games.
- "Start with Windows" shows off when its entry points somewhere else, and is not offered from a removable or
  network drive.
- The settings window tells you when damaged settings were reset, also if Enye found them first.
- `install.ps1` asks any running copy to exit and warns if another copy is the one left running.

### Added

- Undo for a removed entry (excluded application, game folder, your own character) and for an import.

### Changed

- Verification instructions use the strict command (this repository's release workflow and the tag of the version) and
  no longer carry a fixed version number.
- Releases are only cut from a commit whose checks passed.
- Texts no longer promise what the program cannot guarantee: Battle.net games are not detected by folder, the keyboard
  listener stays in exclusive full screen (the bar just does not open), and the settings window is drawn by Microsoft's
  WebView2, which Enye starts with its background networking turned off.

## [0.1.0] - 2027-01-01

First public version.

### Added

- Accent bar: hold a letter and press Space, the arrows, or just keep holding; release the letter to type the selected
  character. `Esc` cancels and `Shift+Space` moves backwards.
- Fast typing never loses, delays or reorders a key.
- Game mode: the keyboard hook is removed while a game is in front (games known to Windows, game library folders,
  your own folders and excluded applications); exclusive full screen refuses the gesture.
- Eight character sets (Spanish, Portuguese, French, German, Italian, Catalan, currency, symbols) and your own
  characters per key.
- Settings window in the Windows 11 style, in English and Spanish, light and dark, with nine bar positions, sort by
  usage and import of the PowerToys Quick Accent settings.
- Portable mode: with a file named `portable` next to the programs, the settings are kept in a `data` folder beside
  them instead of in the user profile. The release zip comes that way.
- Settings window usable with the keyboard alone and with a screen reader: the focus stays where you are after each
  change, every control has a name in your language, and Windows contrast themes keep every state visible.
- Active character sets can be reordered, and the bar follows that order.
- Problems are explained in the window (a save that fails, a repeated entry, an entry over the limits) and importing
  from PowerToys asks before replacing your settings.
- Tray icon with Settings, Pause and Exit; optional start with Windows for the current user.
- Command-line options: `--reload`, `--quit`, `--check-game`, `--selftest`, `--probe`.
