# Changelog

All notable changes to Enye are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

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
- Tray icon with Settings, Pause and Exit; optional start with Windows for the current user.
- Command-line options: `--reload`, `--quit`, `--check-game`, `--selftest`, `--probe`.
