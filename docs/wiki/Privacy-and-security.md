# Privacy and security

> En español: [Privacidad y seguridad](Privacidad-y-seguridad)

A program that listens to the keyboard deserves a clear account of what it does.

## What Enye sees and keeps

- **Keys.** The resident program (`enye.exe`) sees every key while its listener is active, as any tool of this kind
  must. It uses them only to follow the gesture. It does **not** store, log or send them.
- **Usage counters.** With **Sort by usage** on, Enye remembers how many times you picked each character from the bar
  and which you picked most recently, in `usage.json`. No dates or times. This also happens when you pick a character
  in a password field. Turn the option off and the counters are removed, also if you turn it off while Enye is closed:
it checks when it starts.
- **The foreground program.** To know whether a game is in front, Enye reads the path of the program that owns the
  active window. Nothing is stored on disk.
- **Its state.** Enye publishes what it is doing so that the settings window and `enye.exe --state` can show it:
  whether it is paused, whether it is listening to the keyboard, the name of the last program in which it held back (a
  game, an excluded application) and five counters since it started. It is kept in memory, the programs of your own
  session can read it, and it is gone when Enye exits. It never includes keys or text.
- **Where the text cursor is.** Only with **Bar next to the text cursor** on, Enye asks the program you are typing in
  for the position of the cursor, through Windows or through accessibility. It asks for the position, never the text.
- **Settings.** `config.json` and `usage.json`, in `%APPDATA%\Enye` or in the `data` folder in portable mode.

## What Enye never does

- `enye.exe` has **no network code**: it cannot connect anywhere.
- It never asks for administrator rights. Because of that, it does not work inside windows that run as administrator.
  From the version after 0.2.0, opened with "Run as administrator" it says so and ends: its programs and its settings
  live in folders any program of yours can write to, and an Enye with those rights would lend them.
- It opens other processes only with the right to read their executable path, never their memory.
- It has no telemetry, no crash reports and no automatic update.

The settings window (`enye-settings.exe`) is a separate program that only runs while it is open. It is built with
Tauri and the WebView2 runtime of Windows, loads only its own files and Enye's own code makes no requests to the
internet. WebView2 is Microsoft's browser engine and can make connections of its own (for example to update its
components); Enye starts it with its background networking turned off, but cannot promise for it.

## How it is built

- Dependencies are pinned to exact versions and checked in every change (licences, advisories, sources).
- The build turns on control-flow guard and address randomisation, links the C runtime statically and loads system
  libraries only from the Windows folder.
- Releases are built and signed by a public workflow; see [Verify a download](Verify-a-download).

## Reporting a problem

See the [security policy](https://github.com/ZahiriNatZuke/enye/blob/main/SECURITY.md). Please do not open a public
issue for a vulnerability.
