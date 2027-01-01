# Troubleshooting

> En español: [Solución de problemas](Solución-de-problemas)

## The bar does not appear

- **Is Enye running?** Look for the **ñ** icon in the notification area (it may be under the `^` arrow). The settings
  window says "Running" or "Stopped" under the name.
- **Is it paused or turned off?** Check **Paused** in the tray menu and **Settings → General → Turn on Enye**.
- **Does that key have characters?** Only keys with characters in your enabled sets, or in **My characters**, react.
- **Is the window running as administrator?** Enye is not elevated, so Windows does not let it see keys typed into
  elevated windows. This is by design.
- **Is the program excluded or treated as a game?** In PowerShell, from the Enye folder, run
  `.\enye.exe --check-game "<path to the program>" | Out-Host`.
- **Is PowerToys Quick Accent on?** Both react to the same keys and get in each other's way. Keep only one.

## The bar appears when I am just typing

Raise **Settings → Activation → Bar delay**. With 300 ms it takes a deliberate pause; fast typists who rest on the
letter may prefer 400 ms or more, or the arrows as activation key.

## A game still gets the bar

See [Game mode](Game-mode#when-a-game-is-not-detected): add the game from **Pick from open apps** or add its folder.

## The character is typed in the wrong place, or the letter is not replaced

Enye types the letter, and on release sends Backspace followed by the chosen character. A few programs handle that
oddly (some remote desktops and games with their own text input). If one does, add it to the excluded applications and
report it in the [issues](https://github.com/ZahiriNatZuke/enye/issues) with the name of the program.

## Punctuation keys do the wrong thing on my keyboard

The comma, period, slash and similar keys are identified by their position on a US keyboard. On other layouts the
character printed on the key can differ. Letters and digits are not affected.

## The settings window does not open

It needs the Microsoft Edge WebView2 runtime. Windows 11 has it; on Windows 10 install it from Microsoft's site. Enye
itself keeps working without it, and `config.json` can be edited by hand.

## Known limits

- Tested on Windows 11 only.
- Eight built-in character sets; add anything else in **My characters**.
- The description under the bar shows the Unicode code, not the character name.
- No installer and no automatic update yet.
- Clicking elsewhere with the mouse while the bar is open is not detected; the gesture ends when you release the letter.
