# Troubleshooting

> En español: [Solución de problemas](Solución-de-problemas)

## First: ask Enye

Open the settings. The first page says what Enye is doing (running, paused, off, stopped) and, if it held back in
some program, which one and why. **About → Diagnostics** adds counters of what happened since it started. The same
comes out in a console, from the Enye folder:

```powershell
.\enye.exe --state | Out-Host
```

Make the gesture a couple of times where it does not work and see which counter moves:

| What you see | What it means |
| --- | --- |
| **Triggers** does not go up | Enye is not seeing those keys. The program runs as administrator, an antivirus protects the keyboard in that window, Enye is paused or off, or that key has no characters |
| Triggers go up, **bars shown** does not | You released the letter before the delay, or the program is in exclusive full screen ("refused in full screen" goes up) |
| Bars go up, **characters inserted** does not | The window changed with the bar open ("dropped by a window change" goes up) or you cancelled with `Esc` |
| Characters inserted goes up and the text is not right | The program handles the replacement oddly: see further down |
| "Last time not listening" names that program | It is excluded or counts as a game. See [Game mode](Game-mode) |

They are only numbers: Enye keeps neither the keys nor the text.

## The bar does not appear

- **Is Enye running?** Look for the **ñ** icon in the notification area (it may be under the `^` arrow, or you may
  have hidden it in the settings). The settings window says so under the name.
- **Is it paused or turned off?** The window says so at the top, with **Resume**. In the tray menu the entry reads
  **Paused** while it is.
- **Does that key have characters?** Only keys with characters in your enabled sets, or in **My characters**, react.
- **Is the window running as administrator?** Windows does not let a normal program see keys typed into elevated
  windows. It also happens when it is the browser or the Explorer that was opened as administrator: in the Task
  Manager, Details tab, add the "Elevated" column. To have accents there, Enye has to run as administrator too, from
  Program Files: [Enye as administrator](As-administrator) says how, and what changes.
- **Does Enye run as administrator and not answer?** In that mode it answers only to keys of the keyboard: the
  on-screen keyboard, dictation, remote control and tools that remap keys open no bar. And of **My characters** it
  uses single letters only.
- **Is the program excluded or treated as a game?** The first page of the settings names it. To ask about one
  program: `.\enye.exe --check-game "<path to the program>" | Out-Host`.
- **Is PowerToys Quick Accent on?** Both react to the same keys and get in each other's way. Keep only one.
- **Are there two copies of Enye?** If you use the portable one and also have one installed, the one that is running
  reads its own settings. The window warns when the Enye that is running is not the one in its folder.

## Saving changes nothing

If the window says "The change is saved, but Enye did not get it", press **Restart Enye**. It happens when the Enye
that is running is from a version older than the window.

## The bar appears when I am just typing

Raise **Settings → Activation → Bar delay**. With 300 ms it takes a deliberate pause; fast typists who rest on the
letter may prefer 400 ms or more, or the arrows as activation key.

## A game still gets the bar

See [Game mode](Game-mode#when-a-game-is-not-detected): add the game from **Pick from open apps** or add its folder.

## The character is typed in the wrong place, or the letter is not replaced

The letter is typed when you press it. On release Enye replaces it: it types the letter once more, erases both
copies and types the chosen character. The extra copy is there for the fields that complete what you type (the address
bar of a browser, the Run box, a spreadsheet cell): they leave their suggestion selected after the letter, and a lone
Backspace would remove the suggestion and keep the letter. Before 0.2.0 that gave "nñ" in those fields.

A few programs handle the replacement oddly (some remote desktops, virtual machine consoles and games with their own
text input): if they do not accept Unicode text typed by another program, the letter and the character before it are
lost. If one does, add it to the excluded applications and report it in the
[issues](https://github.com/ZahiriNatZuke/enye/issues) with the name of the program, what ended up written and the
output of `.\enye.exe --state | Out-Host`.

## The sign keys on my keyboard

The comma, period, slash and similar keys are identified by their position on a US keyboard, but the window shows
them by the sign they type on the keyboard you have set. Letters and digits are not affected.

## The bar shows far from where I type

Turn on **Settings → Bar → Bar next to the text cursor**. Some programs do not say where the cursor is (some games
and applications that draw everything themselves): in those the bar shows at the fixed position.

In the Start menu and the search of the taskbar the bar cannot be over the line: Windows draws those panels and the
taskbar above every window and would cover it. It shows beside the panel, on the side closest to the cursor.

## The settings window does not open

It needs the Microsoft Edge WebView2 runtime. Windows 11 has it; on Windows 10 install it from Microsoft's site. Enye
itself keeps working without it, and `config.json` can be edited by hand.

## Known limits

- Tested on Windows 11; the automatic checks also run on Windows Server 2022, the Windows 10 generation.
- Eight built-in character sets; add anything else in **My characters**.
- The description under the bar shows the Unicode code, not the character name.
- No automatic update: the new version is installed over the old one.
- Clicking elsewhere with the mouse while the bar is open is not detected; the gesture ends when you release the letter.
- In a field that is already at its length limit when you type the letter, the replacement erases one character too
  many: the field refuses the extra copy of the letter. Type the missing character again.
- If a field suggests a completion for the doubled letter too (typing "le" and asking for "é" with "leer…" in the
  history of the address bar), one letter too many is left.
- The sign keys are replaced with a single Backspace, so in the fields that complete what you type the original sign
  can stay next to the new one.
- A program that does not accept Unicode text typed by another program loses the letter and the character before it.
