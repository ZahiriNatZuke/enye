# Settings

> En español: [Configuración](Configuración)

Open the settings from the tray icon. Every change is saved at once and applied without restarting Enye.

## General

| Option | What it does |
| --- | --- |
| Turn on Enye | Master switch. Off removes the keyboard listener |
| Start with Windows | Starts Enye when you sign in, for your user only |
| Language | English, Spanish or the language of Windows |
| Theme | Light, dark or the one Windows uses. It also applies to the bar |

## Activation

| Option | What it does |
| --- | --- |
| Activation key | Space, arrows, both, or just holding the letter |
| Bar delay | How long the letter and the key must be held before the bar appears (100 to 1000 ms, default 300) |
| Hold time | Only for "just hold the letter": how long to hold it (200 to 2000 ms, default 500) |

## Characters

- **Character sets**: turn on the languages and symbol groups you use. The active ones are listed first, and the bar
  follows their order: move a set with its up and down arrows. With **Sort by usage** on, the characters you pick
  most move to the front.
- **My characters**: pick a key, type one or more characters separated by spaces and press **Add**. They are offered
  before those of the sets. Each entry can be up to 8 characters long, so short sequences also work, and each key
  takes up to 24 entries.

Punctuation keys are named by their position on a US keyboard.

## Bar

| Option | What it does |
| --- | --- |
| Bar position | One of nine places on the monitor of the window you are typing in |
| Sort by usage | Offers first the characters you pick most |
| Start from the left | When an arrow opens the bar, the selection starts at the first character instead of the middle. Only counts when the activation key includes the arrows |
| Show the Unicode code | Shows the code of the selected character under the bar |

## Games and apps

Game detection, your own game folders and the applications where Enye never activates. See [Game mode](Game-mode).

## About

Version, the folder where the settings are kept, and **Import from PowerToys**, which appears when Quick Accent
settings exist on the computer. Importing replaces the key, delays, position, sets, excluded applications and the bar
and game options you have, so it asks before doing it, and **Undo** puts them back while you stay on the page.

Removing an entry from a list (an excluded application, a game folder, one of your characters) can also be undone
right there.

## The settings file

Settings are in `config.json`, in `%APPDATA%\Enye` or in the `data` folder next to the program in
[portable mode](Installation#portable-mode). You can edit it by hand and run `enye.exe --reload`. A file that cannot be
read is kept aside as `config.json.bad` and the defaults are used.
