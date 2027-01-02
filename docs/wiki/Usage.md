# Usage

> En español: [Uso](Uso)

## The gesture

1. **Hold a letter**, for example `N`. The letter is typed as usual.
2. **Without releasing it, press `Space`.** After a short delay the bar appears with the variants of that letter and
   the first one selected.
3. **Move** with `Space` (next), `Shift+Space` (previous) or the left and right arrows.
4. **Release the letter.** The plain letter is replaced by the selected character.

`Esc` closes the bar and keeps the plain letter, also if you press it before the bar shows. Pressing any other key
types the selected character first and then that key.

Hold `Shift` or turn on Caps Lock before the letter to get the uppercase variants. `Shift` pressed after the letter
means "previous" from the first step.

You do not have to wait for the bar to choose: a second tap of `Space` (or of an arrow) before it shows already moves
to the second variant, and the bar opens right then. And if you held the letter a little too long and it repeated
(`nnn`), Enye replaces all the copies with the character.

## Other ways to activate it

In **Settings → Activation** you can choose:

- **Space** (default).
- **Left or right arrow**: hold the letter and press an arrow.
- **Space or arrows**: either.
- **Just hold the letter**: the bar appears after holding the letter alone for a while. The letter does not repeat
  while held. The first variant is already selected: release the letter to type it, or press `Esc` to keep the plain
  letter.

## Typing fast

If you release the letter before the bar appears, Enye treats it as normal typing: the space (or the arrow) is typed as
if Enye were not there, in the right order. If the bar shows up when you did not want it, raise **Bar delay**.

## The tray icon

Right-click the **ñ** icon for **Settings**, **Pause** and **Exit**. Double-click opens the settings.

**Pause** turns Enye off until you click it again; while it is paused the entry reads **Paused** and is ticked, and
the settings window shows it with a **Resume** button.

The icon can be hidden in **Settings → General → Icon next to the clock**. Enye keeps working. Without the icon:

- to open the settings, open Enye again (from the Start menu or by double-clicking `enye.exe`): it does not start a
  second copy, it asks the one that is running to open its window;
- to close it, use **Exit Enye** on the General page, or `enye.exe --quit`.

## Command line

| Option | What it does |
| --- | --- |
| `enye.exe` | Starts Enye. If it is already running, opens its settings |
| `enye.exe --open` | Starts Enye if needed and opens the settings. It is what the Start menu entry runs |
| `enye.exe --state` | Says what the running Enye is doing: its state, whether it is listening to the keyboard, where and why it last held back, and its counters. Exits with code 1 if none is running |
| `enye.exe --pause`, `--resume` | Pause and resume, like the menu entry |
| `enye.exe --reload` | Tells the running Enye to read its settings again |
| `enye.exe --quit` | Asks the running Enye to exit |
| `enye.exe --check-game <path to an exe>` | Prints whether that program would count as a game or an excluded application |
| `enye.exe --version` | Prints the version |
| `enye.exe --selftest [space\|arrows]` | For developers: types into a small window of its own and checks the result |

Enye is a windowed program, so a terminal does not wait for it. In PowerShell, add `| Out-Host` to the options that
print something (`.\enye.exe --version | Out-Host`) so the answer arrives before the prompt comes back.
