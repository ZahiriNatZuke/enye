# Research: Enye can run as administrator without lending its rights

## Current behavior

- A keyboard hook of a program without administrator rights does not see keys typed into elevated windows (UIPI).
  To have accents there, the only way is to run `enye.exe` as administrator. 0.2.0 allowed it with no guard.
- `enye.exe` and `enye-settings.exe` are installed per user in `%LOCALAPPDATA%\Programs\Enye` and read their
  settings from `%APPDATA%\Enye` (`crates/core/src/config.rs`, `config_dir`): both folders can be written by any
  program of the same user. In portable mode the settings live in `data\` next to the programs.
- First security review after 0.2.0 (clean context): an elevated Enye started `enye-settings.exe` with its own
  rights (`crates/agent/src/app.rs`, `open_settings`), wrote and renamed files in the settings folder, and 0.2.0
  let lower-integrity programs post it commands. First fix tried: refuse to run elevated. The owner rejected it as
  the wrong answer: the holes must be closed, not the feature removed.
- Second attempt (on this branch, not released): read-only switch, settings window started with the token of the
  desktop, message filter reopened. An adversarial review with clean context broke it. Its findings are the input of
  this change:
  - **H1** an unelevated program writes `custom` entries such as `C:\a\b` into `config.json`, injects the gesture
    with `SendInput` in its own window, switches the foreground to an elevated console during the pause of the
    replacement, and Enye (elevated) types the text and Enter there. Variant without a race: the user makes the
    gesture in an elevated console and gets the planted text instead of the accent.
  - **H2** `TokenElevationType == Full` is the wrong question: the built-in Administrator account and SYSTEM have an
    elevated token of type `Default`, so every guard stayed off. A failed query also answered "not elevated".
  - **H3** `--selftest` elevated writes and removes files in `%TEMP%\enye-selftest-<pid>`, a predictable folder the
    attacker can turn into a junction.
  - **H4** the accessibility lookup of the caret (`crates/agent/src/caret.rs`) unmarshals COM data sent by an
    unelevated program inside the elevated process.
  - **H5** the settings window received the whole environment of the elevated process.
  - **H6** reading the settings through a junction plus an object-manager link to a UNC path makes Windows
    authenticate as the administrator (only when elevated with another account; reachable through the `portable`
    marker or an environment variable).
  - Base risk: the program file itself is replaceable while it lives in a user-writable folder; whatever is there is
    what gets elevated. With a logon task at highest privileges this is a standing escalation.
- Full sweep of everything else (clean context): no attack path; five written promises not met to the letter and a
  list of hardening items (see REQ-018).

## Impact map

| Area | Current responsibility | Expected impact | Evidence |
| --- | --- | --- | --- |
| `crates/core/src/sys.rs` | token queries, starting programs, windows | the boundary question, protected folders, known folder, clean environment, session check | reviews H2, H5 |
| `crates/core/src/config.rs` | settings folder, load, write | settings folder with a boundary; custom entries with a boundary; read-only switch (done) | reviews H1, H6 |
| `crates/agent/src/app.rs` | hook, replacement, messages, start-up | injected keys, foreground re-check, refusal outside a protected folder, no caret thread | reviews H1, H4 |
| `crates/agent/src/main.rs`, `selftest.rs` | command line | no self-test with a boundary | review H3 |
| `crates/settings/src/main.rs`, `ui/` | settings window | steps down by itself; says the agent runs as administrator | review, first pass |
| `scripts/install.ps1`, `install-check.ps1` | per-user install | `-AllUsers` into Program Files | base risk |
| `scripts/elevated-check.ps1` | none (new) | manual check with elevation prompts | cannot run in CI |
| `docs/wiki`, `SECURITY.md`, `README*`, `CHANGELOG.md` | promises | what the administrator mode is and is not | sweep, promises |

## Existing conventions

- Hand-written Win32 FFI, no `windows` crate, every `unsafe` block with a SAFETY note; nothing slow inside the hook.
- Pure decisions live in `enye-core` with unit tests; Win32 calls stay thin around them.
- Everything user-visible in Spanish and English; code, comments and messages of the program in English.
- No new dependencies (none are added by this change).

## Dependencies and integrations

- Windows APIs not used before: `GetTokenInformation(TokenUser, TokenSessionId, TokenElevation)`, `EqualSid`,
  `SHGetKnownFolderPath`, `CreateEnvironmentBlock` / `DestroyEnvironmentBlock` (userenv.dll),
  `CreateProcessWithTokenW`, `DuplicateTokenEx`, `SetDefaultDllDirectories`, flag `LLKHF_INJECTED` /
  `LLKHF_LOWER_IL_INJECTED` of the low-level keyboard hook.
- CI runners run as administrator with the elevation prompt turned off: there is no boundary there, so the
  administrator mode itself cannot run in CI. Its decisions are unit-tested; its behaviour needs a person at the
  elevation prompt (`scripts/elevated-check.ps1`).

## Risks and unknowns

- Confirmed by reading only: every finding above. None was exploited on a real Windows.
- Assumption to validate in CI: the runners have a desktop shell window. If they do not, the boundary question
  answers "yes" there and the self-test refuses; the first CI run tells.
- Assumption: `CreateProcessWithTokenW` works from an elevated process of a normal administrator account
  (it needs the impersonate privilege, which elevated tokens hold, and the Secondary Logon service). Validated by the
  manual check.
- Not verifiable here: the new "Administrator protection" mode of Windows 11 (a separate managed account); the
  design treats it as another account, which is the safe side.
