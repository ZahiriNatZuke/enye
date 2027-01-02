# Settings

> En español: [Configuración](Configuración)

Open the settings from the tray icon, or by opening Enye again from the Start menu. Every change is saved at once and
applied without restarting Enye.

There is only one settings window: if it is already open, opening it again brings it to the front. **Minimising** it
closes it and leaves the tray icon, as long as Enye is running with its icon visible and nothing is half done (an
unsaved change, half-typed text, a pending "Undo"). Otherwise it stays minimised.

## General

At the very top the page says **what Enye is doing**: running, paused (with **Resume**), stopped (with **Start**), or
that the Enye that is running is from an older version or is another copy than the one in this folder. If Enye held
back in some program, it says where that last happened and why, with the way out next to it.

| Option | What it does |
| --- | --- |
| Turn on Enye | Master switch. Off removes the keyboard listener |
| Start with Windows | Starts Enye when you sign in, for your user only. If Windows has it turned off in its list of startup apps, the page says so and turning it on here puts it back |
| Icon next to the clock | Shows or hides the tray icon. Without the icon Enye keeps working: to come back to this window open Enye again, and to close it use **Exit Enye**, which appears right below |
| Language | Spanish, English or the one Windows uses |
| Theme | Light, dark or the one Windows uses. It applies to the bar too |

**Common settings** repeats here two options that live on other pages, because they are the ones people look for:
**Just hold the letter** (one of the activation keys) and **Sort by usage**.

## Activation

| Option | What it does |
| --- | --- |
| Activation key | Space, arrows, both, or just holding the letter |
| Bar delay | How long the letter and the key must be held before the bar shows (100 to 1000 ms, 300 by default) |
| Hold time | Only for "just hold the letter": how long it must be held (200 to 2000 ms, 500 by default) |

## Characters

- **Character sets**: turn on the languages and groups of symbols you use. The active ones come first and the bar
  follows their order: move a set with its up and down arrows. With **Sort by usage** on, the characters you pick most
  move to the front.
- **My characters**: pick a key, type one or more characters separated by spaces and press **Add**. They come before
  those of the sets, until "Sort by usage" puts the ones you pick most in front. Each entry takes up to 8 characters,
  so short sequences work too, and each key takes up to 24 entries.

The sign keys are shown by what they type on your keyboard. In the configuration file they are named by their position
on a US keyboard (`comma`, `period`, `semicolon`…).

## Bar

| Option | What it does |
| --- | --- |
| Bar next to the text cursor | The bar shows right above the line you are typing, or below when there is no room above. Off by default. In the search of Windows it shows beside the panel, as close to the line as it can be. In programs that do not say where the cursor is it shows at the fixed position |
| Bar position | One of nine places on the monitor of the window you are typing in. With the option above on, it is the fallback position |
| Bar size | Small, medium or large. Medium is the size it always had; small gets less in the way and large is easier to read |
| Sort by usage | Offers first the characters you pick most. Turning it off erases what was learned |
| Start from the left | When the bar is opened with an arrow, the selection starts at the first character instead of the middle. It only counts when the activation key includes the arrows |
| Show the Unicode code | Shows the code of the selected character below the bar |

To know where the cursor is, Enye first asks Windows, which answers at once in classic programs. Browsers, File
Explorer, the search of Windows, Telegram or WhatsApp draw their own cursor: those are asked through accessibility from a second thread, while the
bar is already on screen at its fixed position, and the bar moves if the answer comes in time. No key waits for that
answer.

## Games and apps

Game detection, your own game folders, the programs that are never games and the applications Enye never activates
in. See [Game mode](Game-mode).

## About

The version, the folder where the settings are kept and **Import from PowerToys**, which appears when the computer has
Quick Accent settings. Importing replaces the key, the delays, the position, the sets, the excluded applications and
the bar and game options you have, so it asks first. **Undo** brings them back, also after a look at another page,
until you make another change.

Removing an entry from a list (an excluded application, a game folder, one of your characters) can be undone too.

**Diagnostics** says the state of Enye, where and why it last held back, and how many times each thing happened since
it started: triggers, bars shown, characters inserted, gestures dropped by a change of window and refusals in full
screen. They are only counters, never keys or text. They are there to tell what happens when something does not work:
see [Troubleshooting](Troubleshooting).

## The configuration file

The settings are in `config.json`, in `%APPDATA%\Enye` or in the `data` folder next to the program in
[portable mode](Installation#portable-mode). You can edit it by hand and run `enye.exe --reload`.

- A value Enye does not understand takes its default; the rest of the file is kept.
- A file that is not a configuration is set aside as `config.json.bad` and the defaults are used.
- A file that is there but cannot be read at that moment (another program has it open) is left alone: Enye goes on
  with what it had and the window asks to try again instead of showing values that are not yours.
- If the file changes while the window is open, the window reads it again; it never writes over it.
