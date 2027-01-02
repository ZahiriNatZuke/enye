# Changelog

All notable changes to Enye are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- In a field that completes what is being typed (the address bar of a browser, the Run box, the address bar of the
  Explorer, a spreadsheet cell) the letter stayed next to the accent: "nñ" instead of "ñ". Those fields leave their
  suggestion selected after the letter, and the backspace Enye sent only removed the suggestion. Enye now types the
  letter once more, which replaces the suggestion if there is one, erases both copies and types the character.

### Known limits

- In a field that is already at its length limit when the letter is typed, the replacement now erases one character too
  many, because the field refuses the extra copy of the letter.

### Changed

- The self-test has a text box that really completes what is typed, so this case is checked on every change.
- `scripts/gesture-test.ps1` does the gesture in real programs (a browser page, its address bar, consoles, the Run box,
  the Explorer, the Start search, Notepad) and reads what ended up written.

- The automatic checks now go through every page of the settings window on the latest Windows image too. They could
  not before because, from an elevated process, a recent WebView2 takes no browser arguments from the environment;
  the checks now give the debugging port through the machine policy. Nothing changes in the programs.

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
