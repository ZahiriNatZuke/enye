# Installation

> En español: [Instalación](Instalación)

## Requirements

- Windows 10 (version 1809 or later) or Windows 11, 64-bit. Enye is tested on Windows 11.
- The settings window needs the Microsoft Edge WebView2 runtime. Windows 11 includes it; on Windows 10 it usually
  arrives with Microsoft Edge.
- No administrator rights. Only if you want accents inside windows that run as administrator: see
  [Enye as administrator](As-administrator).

## Download and run

1. Download `Enye-<version>-portable-x64.zip` from the
   [latest release](https://github.com/ZahiriNatZuke/enye/releases/latest).
2. Optionally [verify the download](Verify-a-download).
3. Unzip it to a folder you will keep, for example `Documents\Enye`.
4. Run `enye.exe`. An icon with an **ñ** appears in the notification area. If Enye is already running, running it
   again opens its settings.

Windows SmartScreen may warn the first time because the programs have no paid code-signing certificate. Choose
**More info → Run anyway** if the download verified.

## Portable mode

The zip is portable. It contains an empty file named `portable`; while that file is next to `enye.exe`, Enye keeps its
settings in a `data` folder in the same place, together with the cache of the settings window (`data\webview`, safe
to delete). You can carry the whole folder on a USB drive and nothing is written to the computer's profile.

Keep the folder somewhere only you can write to, such as your own profile or your own drive: whoever can replace
`enye.exe` there decides what runs.

Delete the `portable` file if you prefer the settings in your Windows profile (`%APPDATA%\Enye`). Settings do not move
on their own: copy `config.json` from one folder to the other if you switch.

## Start with Windows

Open **Settings** from the tray icon and turn on **General → Start with Windows**. It adds one entry for your user
(`HKCU\...\Run`, value `Enye`) that points at the folder where `enye.exe` is now. If you move the folder, the switch
shows off again: turn it on from the new place. From a removable or network drive the switch is not available, because
that path could later hold a different program.

## Update

From 0.4.0, **About → Check for updates** downloads the new version, checks its signature, puts it in place of the one you
have and opens it. Your settings are kept and the previous version is removed. A copy installed for all users is
updated by an administrator, with the installer.

By hand: exit Enye from the tray icon (or with **Exit Enye** in the settings, if you hid the icon), replace `enye.exe` and
`enye-settings.exe` with the new ones and start it again. Your settings are kept.

If the settings window warns that the Enye that is running is from an older version, press **Restart Enye**.

## Remove

1. Turn off **Start with Windows**.
2. Exit from the tray icon, or with **Exit Enye** in the settings.
3. Delete the program folder. If you were not in portable mode, also delete `%APPDATA%\Enye`.

## Coming from PowerToys Quick Accent

Both tools react to the same gesture, so keep only one turned on. **Settings → About → Import from PowerToys** copies
your activation key, delays, bar position, character sets and excluded applications.
