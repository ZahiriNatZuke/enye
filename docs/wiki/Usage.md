# Usage

> En español: [Uso](Uso)

## The gesture

1. **Hold a letter**, for example `N`. The letter is typed as usual.
2. **Without releasing it, press `Space`.** After a short delay the bar appears with the variants of that letter and
   the first one selected.
3. **Move** with `Space` (next), `Shift+Space` (previous) or the left and right arrows.
4. **Release the letter.** The plain letter is replaced by the selected character.

`Esc` closes the bar and keeps the plain letter. Pressing any other key types the selected character first and then
that key.

Hold `Shift` or turn on Caps Lock before the letter to get the uppercase variants.

## Other ways to activate it

In **Settings → Activation** you can choose:

- **Space** (default).
- **Left or right arrow**: hold the letter and press an arrow.
- **Space or arrows**: either.
- **Just hold the letter**: the bar appears after holding the letter alone for a while. The letter does not repeat
  while held, and nothing is typed unless you choose a character.

## Typing fast

If you release the letter before the bar appears, Enye treats it as normal typing: the space (or the arrow) is typed as
if Enye were not there, in the right order. If the bar shows up when you did not want it, raise **Bar delay**.

## The tray icon

Right-click the **ñ** icon for **Settings**, **Paused** (turns Enye off until you click it again) and **Exit**.
Double-click opens the settings.

## Command line

| Option | What it does |
| --- | --- |
| `enye.exe --reload` | Tells the running Enye to read its settings again |
| `enye.exe --quit` | Asks the running Enye to exit |
| `enye.exe --check-game <path to an exe>` | Prints whether that program would count as a game or an excluded application |
| `enye.exe --version` | Prints the version |
| `enye.exe --selftest [space\|arrows]` | For developers: types into a small window of its own and checks the result |

Enye is a windowed program, so a terminal does not wait for it. In PowerShell, add `| Out-Host` to the options that
print something (`.\enye.exe --version | Out-Host`) so the answer arrives before the prompt comes back.
