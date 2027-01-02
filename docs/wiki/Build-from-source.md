# Build from source

> En español: [Compilar desde el código](Compilar-desde-el-código)

## What you need

- Windows 10 or 11, 64-bit.
- [Rust](https://rustup.rs/). The exact version is in `rust-toolchain.toml` and `rustup` installs it on its own.
- Visual Studio Build Tools with "Desktop development with C++" (the MSVC linker, the resource compiler and a Windows
  SDK).
- To run the settings window: the WebView2 runtime. Node.js is only needed for `scripts/check-repo.mjs`.
- [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/installing-powershell-on-windows) (`pwsh`)
  for the scripts in `scripts\`. Windows comes with the older Windows PowerShell, which is a different program.

There are no npm packages: the settings window is plain HTML, CSS and JavaScript embedded at build time.

## Commands

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
node scripts\check-repo.mjs
cargo build --release --locked
pwsh scripts\package.ps1     # dist\Enye with both programs
pwsh scripts\install.ps1     # copies them to %LOCALAPPDATA%\Programs\Enye, adds Enye to the Start menu and starts it
pwsh scripts\install.ps1 -Uninstall
```

## Layout

| Path | What it is |
| --- | --- |
| `crates/core` | Logic without Windows calls: the gesture state machine, character tables, settings, game detection. All unit tests are here |
| `crates/agent` | `enye.exe`: keyboard hook, bar, tray icon. One thread, Win32 declared by hand |
| `crates/settings` | `enye-settings.exe`: the Tauri window; `ui/` holds the interface and `ui/i18n.js` its texts |
| `scripts` | Packaging, local install and repository rules |
| `.github/workflows` | `ci.yml` (every change) and `release.yml` (tags) |

## Testing the real thing

The state machine is tested with a simulated keyboard (`cargo test`). Five more tools exercise the real programs:

- `enye.exe --selftest space` (or `arrows`) opens a small text box, types into it through the real keyboard hook and
  checks the result. It takes the keyboard focus for a few seconds and refuses to run while another Enye is active.
- `enye.exe --probe` does the gesture from a second process against the Enye that is already running.
- `node scripts/ui-check.mjs target\release\enye-settings.exe <folder>` opens the settings window on a throwaway
  settings folder, drives every page through the debugging port of WebView2 and leaves screenshots in `<folder>`
  (light, dark, contrast theme and narrow window). `scripts/shots.mjs` retakes the screenshots of the README.
- `scripts\gesture-test.ps1` does the gesture against the running Enye in real programs it opens itself (a browser
  page and its address bar, consoles, the Run box, the Explorer, the Start search, Notepad) and reads what ended up
  written, and says where the bar opened. Its header lists the cases.
- `scripts\install-check.ps1` runs the installer from start to finish in throwaway folders: a first install, an
  update, a failure halfway and the uninstall. It closes any Enye that is running, so it is meant for the machine of
  the automatic checks; anywhere else it asks for `-Here`.

## Releasing

1. Set the version in `Cargo.toml`, `crates/settings/tauri.conf.json`, `crates/agent/enye.rc` and
   `crates/agent/enye.manifest`, and add the entry to `CHANGELOG.md`. `node scripts\check-repo.mjs` checks that they
   agree.
2. Merge to `main` through a pull request with green checks.
3. Push a tag `vX.Y.Z` on that commit. The release workflow does the rest; see
   [docs/signing.en.md](https://github.com/ZahiriNatZuke/enye/blob/main/docs/signing.en.md).
