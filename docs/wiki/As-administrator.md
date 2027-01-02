# Enye as administrator

> En español: [Como administrador](Como-administrador)

Windows does not let a normal program see the keys you type into a window that runs as administrator (an elevated
terminal, the Task Manager, an installer). To have accents there, Enye has to run as administrator too. From version
0.3.0 it can, without lending those rights to anybody.

You do not need this for normal use. If you do not type inside administrator windows, leave Enye as it is.

## The idea

A program with administrator rights is a target: any other program of your session, without those rights, can try to
use it to do what it cannot do alone. As administrator, Enye trusts nothing such a program can touch. It does not
check whether a piece of data is good: it stops using it.

## What changes when Enye runs as administrator

- **Only keys of the keyboard count.** Keys sent by a program pass through untouched and open no bar. So in this mode
  Enye does not answer to the on-screen keyboard, dictation, remote control tools or tools that remap keys (PowerToys
  Keyboard Manager, AutoHotkey): for Windows, those keys are typed by a program. Enye does not ask Windows which keys
  are held either, because that answer can be forged too: it keeps its own count from what it saw come from the
  keyboard.
- **What Enye types reaches the window you were typing in, or none.** Before sending each group of keys it looks at
  the window in front. If it is no longer the one of the gesture, it sends nothing. This holds for a normal Enye too.
- **"My characters" takes single letters only.** Of what you added by hand, the entries that are one non-English
  letter (such as `ṅ` or `ǹ`) are used. Longer texts, symbols and letters of the English keyboard are ignored in this
  mode, because a program without rights can write to that file. The sets that come with Enye do not change.
- **The settings are read with the rights of the desktop, not with administrator rights.** Enye borrows, only to open
  and read that file, the normal rights of the program that draws your desktop. A file you could not read without
  being an administrator is not read by Enye either. It reads only from a fixed disk of the computer, with a limit on
  size and on time.
- **It writes nothing to disk.** The order by usage starts empty and lives in memory until you close Enye. A damaged
  settings file is left as it is.
- **The bar follows the text cursor through Windows only.** It does not ask for the position through accessibility,
  which would be taking data from another program. Where a program does not tell Windows where its cursor is, the bar
  appears at its fixed position.
- **The settings window opens without administrator rights**, with a clean environment. If you open it as
  administrator yourself, it opens itself again without them. If that cannot be done, Enye says so and opens nothing.
- **Other programs can ask of it what they can ask of any Enye:** read the settings again, pause, resume, open the
  settings and close.
- **The bar closes by itself after 15 seconds** without typing anything, and Enye forgets the keys it believed held
  once the keyboard has been silent for 10 seconds. So it never waits for a key that was released where it could not
  see (for example, in the elevation prompt of Windows).
- **It says so.** `enye.exe --state` shows `as administrator yes` and the first page of the settings says it.

If you elevate with **another account** (a standard user typing an administrator's password), Enye runs with the
factory settings and cannot open its settings window: it does not read one account's files with another's rights.

## Why the folder matters

When you open a program as administrator, Windows elevates whatever is in that file at that moment. If `enye.exe` is
in your user folder, any program can replace it and wait for you to open it.

So, as administrator, Enye **only starts** when it is inside Program Files and nobody who is not an administrator can
change the file or any folder above it. From anywhere else it shows a message and ends. `enye.exe --check-folder`
tells you whether a copy passes.

## Installing it in Program Files

Press **Win+R**, type `powershell -NoProfile` and press **Ctrl+Shift+Enter** to open it as administrator. With
`-NoProfile` that PowerShell does not load your profile, which is a file any program of yours can change. Paste this.
It downloads the zip and the installer straight into a protected folder, where no other program can change them or
read them before you, and only then checks the zip and installs:

```powershell
$ErrorActionPreference = 'Stop'
$env:PSModulePath = $PSHOME + '\Modules'
$version = '0.3.0'
$stage = [Environment]::GetFolderPath('ProgramFiles') + '\Enye-download'
New-Item -ItemType Directory -Path $stage | Out-Null
$release = "https://github.com/ZahiriNatZuke/enye/releases/download/v$version"
Invoke-WebRequest "$release/Enye-$version-portable-x64.zip" -OutFile "$stage\Enye.zip"
Invoke-WebRequest "$release/SHA256SUMS" -OutFile "$stage\SHA256SUMS"
Invoke-WebRequest "https://raw.githubusercontent.com/ZahiriNatZuke/enye/v$version/scripts/install.ps1" -OutFile "$stage\install.ps1"
icacls $stage /setowner '*S-1-5-32-544' /T /Q | Out-Null
$sum = (Get-Content "$stage\SHA256SUMS" | Select-Object -First 1).Split(' ')[0]
powershell -NoProfile -ExecutionPolicy Bypass -File "$stage\install.ps1" -AllUsers -Zip "$stage\Enye.zip" -Sha256 $sum
Remove-Item $stage -Recurse
```

What the installer does: it only takes a zip that is already in a folder of Program Files nobody but an
administrator can change. It reads it once, checks its SHA-256 in memory against the value you give, and only then
unpacks it and leaves the two programs in `C:\Program Files\Enye`, with a Start menu entry for every user. It
runs nothing from the download, touches no user profile, keeps no previous version and does not start Enye. If
something fails halfway, what was there stays as it was.

For the strong check, verify the signature of the zip before the line that installs, as
[Verify a download](Verify-a-download) explains. The installer is a text file: you can read it before running it with
`notepad "$stage\install.ps1"`.

To update, repeat the same steps with the new version.

If you already had Enye installed just for you (in your user folder), remove it: its Start menu entry has the same
name and points at a copy any program can change. Exit Enye, turn off **Start with Windows** and delete its folder,
as [Installation](Installation) explains.

## Opening it

- **By hand:** in the Start menu, right-click Enye → **Run as administrator**.
- **At sign-in:** a scheduled task that opens it with the highest rights, without a prompt. In the same administrator
  PowerShell:

```powershell
$exe = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'Enye\enye.exe'
$me = "$env:USERDOMAIN\$env:USERNAME"
Register-ScheduledTask -TaskName 'Enye (administrator)' `
  -Action (New-ScheduledTaskAction -Execute $exe) `
  -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $me) `
  -Principal (New-ScheduledTaskPrincipal -UserId $me -LogonType Interactive -RunLevel Highest) `
  -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero))
```

  Turn off **General → Start with Windows** in the settings: that switch opens Enye without administrator rights, and
  you would have two starts.

If you open Enye as administrator while another Enye runs without those rights, it says so and asks whether to close
it and take its place. It never ends in silence leaving you to believe the administrator mode is on.

## Removing it

In an administrator PowerShell opened as before:

```powershell
$env:PSModulePath = $PSHOME + '\Modules'
Unregister-ScheduledTask -TaskName 'Enye (administrator)' -Confirm:$false
$stage = [Environment]::GetFolderPath('ProgramFiles') + '\Enye-download'
New-Item -ItemType Directory -Path $stage | Out-Null
Invoke-WebRequest 'https://raw.githubusercontent.com/ZahiriNatZuke/enye/v0.3.0/scripts/install.ps1' -OutFile "$stage\install.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "$stage\install.ps1" -AllUsers -Uninstall
Remove-Item $stage -Recurse
```

The settings of each user stay in their profile (`%APPDATA%\Enye`).
