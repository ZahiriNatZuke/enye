# Research: Enye: selector de acentos ligero para Windows

## Current behavior

PowerToys v0.103.3622 is installed only for Quick Accent (every other module is off except the File Explorer add-ons).
Measured on 2027-01-01, idle: three resident processes, 202.6 MB of private memory in total
(PowerToys 3.3, PowerAccent 91.1, QuickAccess 108.2) and 52 MB of working set.

User settings (`%LOCALAPPDATA%\Microsoft\PowerToys\QuickAccent\settings.json`): Space trigger, top center, 300 ms input
time, 500 ms hold, sets CUR+PT+SP, sort by usage on, start from the left on, description off, game mode on, and 16
excluded executables added by hand. Keyboard layout: en-US.

How Quick Accent works (read in `src/modules/poweraccent`, branch main, 2027-01-01):

- `KeyboardListener.cpp`: a `WH_KEYBOARD_LL` hook. The base letter is typed normally; letter + trigger opens the
  toolbar; on letter release, `WindowsFunctions.cs` sends Backspace, sleeps 1 ms, then sends `KEYEVENTF_UNICODE`.
- If the letter is released before the input time, the swallowed space is sent at that moment.
- UI in WinUI 3 (.NET, self-contained), which explains the memory.
- `common/utils/game_mode.h`: game mode is true only for `QUNS_RUNNING_D3D_FULL_SCREEN`, i.e. exclusive full screen.

Known problems, from PowerToys issues:

| Problem | Evidence | Lesson |
| --- | --- | --- |
| Game mode misses borderless games | #31684, #31760, #49507, #37362 | Use other signals |
| Space arrives one character late when typing fast | #35803, #21365 | Flush the space before the next key |
| Toolbar gets stuck | #31988, #43200, #22006 | Cancel on focus change/lock and check the key state |
| Keys stuck in games | #21384, #29261 | No hook at all while a game is in front |
| Fires too easily with Space | #22533 | Show only after the delay |
| On release, Backspace deletes the wrong letter if another key was typed meanwhile | reading of `OnKeyDown`, not reproduced | Commit before letting the new key through |

## Alternatives reviewed

| Project | State | Useful idea |
| --- | --- | --- |
| damienleroy/PowerAccent (C#, MIT, 147 stars) | Origin of Quick Accent, last push 2025-03 | Same gesture |
| AdrienMasanet/AccentHold (C#) | Active, 1 star | User-defined characters per key; layout aware |
| jeanphilz/little-box (Rust/Tauri) | Active, whole suite | Not single-purpose |
| vadimvpopov/Umlauter (C++/Qt) | 0 stars | Escape cancels |
| victormasson/QuickAccent (Rust) | Linux and macOS only | Holds the letter back (rejected: adds typing lag) |
| WinCompose, espanso | Mature | Different gesture (compose sequences / text expansion) |

None is a mature, single-purpose Windows app with the letter + Space gesture and working game detection. No code is copied.

## Impact map

| Area | Current responsibility | Expected impact | Evidence |
| --- | --- | --- | --- |
| `D:\Projects\enye` | New project | All the code | empty folder |
| PowerToys | Owns the gesture today | Not modified; both must not be active at once | settings.json |
| HKCU Run key | Startup programs | One value, only if the user turns it on | n/a |

## Existing conventions

- Same toolchain and pinned versions as Spacewise: Rust 1.100.1, Tauri 2.13.0, exact versions, its lockfile as base.
- FxAuto: per-user install, UI in Spanish and English, no polling when idle.
- Code in English.

## Dependencies and integrations

- Agent: `serde`, `serde_json` (through the core) and `embed-resource` at build time; Win32 declared by hand.
  Settings window: the same plus `tauri`. No npm packages. Socket scores on 2027-01-01: all between 80 and 100.
- Game signals checked on this PC: `HKCU\System\GameConfigStore\Children` has 101 entries and matches 9 of the 14
  names the user had excluded by hand; the only entry outside the game folders is also a game.

## Risks and unknowns

- `GameConfigStore` is undocumented: if it changes, the full-screen, folder and manual-list signals remain.
- Anti-cheat: no official vendor statement found. Mitigation: unhook while a game is in front, never open a game
  process beyond `PROCESS_QUERY_LIMITED_INFORMATION`. This lowers the risk; it is not a guarantee.
- A non-elevated hook gets no keys from elevated windows (same limit as PowerToys).
- Windows silently drops a slow hook (`LowLevelHooksTimeout`, 1000 ms at most): keep drawing off the hook thread and reinstall.
