# Enye

**An accent picker for Windows that stays out of the way.** Hold a letter, press Space, pick the character.

> Versión en español: [README.es.md](README.es.md)

Enye does one thing: it types accented letters and symbols with a gesture, like the press-and-hold of a phone keyboard.
It is a small program written from scratch in Rust. It sits in the notification area using about 2 MB of memory and no
CPU while idle, and it steps aside on its own when a game is in front.

![The accent bar, light theme](docs/images/bar-light.png) &nbsp; ![The accent bar, dark theme](docs/images/bar-dark.png)

## What it does

- **Hold a letter and press Space** (or the arrows, or just keep holding): a bar shows the variants. Move with Space or
  the arrows and release the letter to type the selected one. `Esc` cancels.
- **Typing fast is safe.** If you were only typing "n" and a space, you get exactly that, in that order.
- **The bar where you want it.** In one of nine places on the screen or, if you prefer, right above the line you are
  typing.
- **Game mode that works.** While a game is in front, Enye removes its keyboard listener completely. It recognises the
  games Windows knows, anything installed in the usual game libraries (Steam, Epic, GOG, Xbox, Riot, Ubisoft, EA) and
  the applications and folders you add. In any other program that takes the screen in exclusive full screen, the bar
  simply does not open.
- **Your own characters.** Eight built-in sets (Spanish, Portuguese, French, German, Italian, Catalan, currency and
  symbols) and any character you want to add to any key.
- **A settings window that looks like Windows 11**, in English and Spanish, light and dark. It says what Enye is
  doing and, when it does not work in a program, why.
- **With an icon or without it.** The icon next to the clock pauses, configures and exits; if you hide it, Enye keeps
  working and opening it again shows the settings.
- **Private by design.** The resident program has no network access, needs no administrator rights and does not record what you type.
- **Inside administrator windows too, safely.** Windows hides the keys of elevated windows from normal programs. Enye
  can run as administrator for those, and then it lends its rights to nobody: keyboard keys only, nothing written,
  and only from Program Files. See [Enye as administrator](https://github.com/ZahiriNatZuke/enye/wiki/As-administrator).

## How it looks

| | |
| --- | --- |
| ![General settings](docs/images/settings-general.en.png) | ![Character sets](docs/images/settings-characters.en.png) |
| ![Game mode](docs/images/settings-games.en.png) | ![Dark theme](docs/images/settings-dark.en.png) |

## Documentation

The guide is in the [wiki](https://github.com/ZahiriNatZuke/enye/wiki), in English and Spanish:
[installation](https://github.com/ZahiriNatZuke/enye/wiki/Installation),
[usage](https://github.com/ZahiriNatZuke/enye/wiki/Usage),
[settings](https://github.com/ZahiriNatZuke/enye/wiki/Settings),
[game mode](https://github.com/ZahiriNatZuke/enye/wiki/Game-mode),
[privacy and security](https://github.com/ZahiriNatZuke/enye/wiki/Privacy-and-security) and
[troubleshooting](https://github.com/ZahiriNatZuke/enye/wiki/Troubleshooting). The same pages are in
[`docs/wiki`](docs/wiki).

## Download

Get `Enye-<version>-portable-x64.zip` from the [latest release](https://github.com/ZahiriNatZuke/enye/releases/latest),
unzip it anywhere and run `enye.exe`. Nothing is installed and no administrator rights are needed. The zip is
**portable**: its settings stay in a `data` folder next to the program, so it can live on a USB drive; delete the file
named `portable` to keep them in your Windows profile instead. To start it with
Windows, turn on the switch in **Settings → General**.

Requirements: Windows 10 (1809 or later) or Windows 11, 64-bit. The settings window uses the WebView2 runtime that
Windows 11 includes.

Every release is signed without a private key: the zip carries a build provenance attestation from this repository's
release workflow. To check a download:

```powershell
$v = '0.1.1'   # the version you downloaded
(Get-FileHash "Enye-$v-portable-x64.zip" -Algorithm SHA256).Hash.ToLower()   # compare with SHA256SUMS
# With the GitHub CLI signed in: built by this repository's release workflow, from that tag
gh attestation verify "Enye-$v-portable-x64.zip" --repo ZahiriNatZuke/enye `
  --signer-workflow ZahiriNatZuke/enye/.github/workflows/release.yml --source-ref "refs/tags/v$v"
```

The executables have no Authenticode signature, so SmartScreen may warn the first time. See
[docs/signing.en.md](docs/signing.en.md).

## Build from source

```powershell
cargo test --workspace --locked
cargo build --release --locked      # target\release\enye.exe and enye-settings.exe
pwsh scripts\package.ps1            # gathers both in dist\Enye
pwsh scripts\install.ps1            # copies them to %LOCALAPPDATA%\Programs\Enye, adds Enye to the Start menu and starts it
```

You need the Rust toolchain named in `rust-toolchain.toml` and the Visual Studio C++ build tools with a Windows SDK.
Details in [Build from source](https://github.com/ZahiriNatZuke/enye/wiki/Build-from-source).

The code has three parts: `crates/core` (the gesture state machine, tables, settings and game detection, with the
tests), `crates/agent` (`enye.exe`, the resident program, with hand-written Win32 declarations and no runtime
dependencies beyond the core) and `crates/settings` (`enye-settings.exe`, a Tauri window with plain HTML, CSS and
JavaScript that only lives while it is open).

## Status

Enye is at its first public versions. It is tested on Windows 11. Every change is also run automatically on Windows
Server 2022, which is the Windows 10 generation; a Windows 10 desktop itself has not been tried.
Updates are offered in the settings window and installed only when you say so. Known limits are listed in
[Troubleshooting](https://github.com/ZahiriNatZuke/enye/wiki/Troubleshooting).

## Contributing and security

Bug reports and ideas are welcome in the [issues](https://github.com/ZahiriNatZuke/enye/issues). For a security
problem, follow [SECURITY.md](SECURITY.md) and do not open a public issue.

## License

[MIT](LICENSE).
