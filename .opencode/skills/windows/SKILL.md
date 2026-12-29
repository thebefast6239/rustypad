---
name: windows
description: Windows API, DWM, DPI, IME, native dialogs, Unicode paths and platform limits for rustypad on Windows 11 x64.
---

# Windows platform notes

Use for Win32, DWM, dialogs, DPI, IME, paths, process liveness or packaging
platform questions. Target: Windows 11 x64; non-UI logic kept portable.

## Verified API usage in the repository

- `windows` crate **0.62.2** direct dependency with features:
  `Win32_Foundation`, `Win32_Globalization`, `Win32_Graphics_Dwm`,
  `Win32_Security` and `Win32_Security_Authorization` (Windows DACL test:
  `GetNamedSecurityInfoW`/`ConvertSecurityDescriptorToStringSecurityDescriptorW`),
  `Win32_System_Com`, `Win32_System_Registry`, `Win32_Storage_FileSystem`
  (`ReplaceFileW`, `SetFileAttributesW`), `Win32_System_Threading`,
  `Win32_System_Time`, `Win32_UI_Shell` + `Win32_UI_Shell_Common`
  (`COMDLG_FILTERSPEC`), `Win32_UI_WindowsAndMessaging`.
  `Win32_UI_Controls_Dialogs` was removed when dialogs moved to COM.
- `winreg 0.56` (`transactions` feature) direct Windows dependency added in the
  0.1.2 line for opt-in per-user `.txt` registration and cleanup
  (`src/associations.rs`). Encodings use Windows code pages
  (`MultiByteToWideChar`/`WideCharToMultiByte`), no new crate. Repository
  version is **0.1.2 local release candidate** (2026-12-29; latest public
  release/catalog is 0.1.1); 0.1.2 adds no network/runtime crate.
- Every `unsafe` block must have a `// SAFETY:` comment and justification.
  Current unsafe sites: `src/file_dialog.rs` (COM dialogs + STA COM thread),
  `src/file_io.rs` (`ReplaceFileW` + Windows test helpers), `src/i18n.rs`
  (`GetUserDefaultUILanguage`), `src/materials.rs` (DWM build read / dark mode /
  backdrop), `src/recovery.rs` (`OpenProcess` + `GetExitCodeProcess` +
  `CloseHandle`), `src/theme.rs` (registry accent read), `src/encodings.rs`
  (Windows code-page conversion), `src/associations.rs` (shell change notify),
  vendor renderer patch.
- `raw-window-handle` 0.6 obtains native HWND from GPUI `Window`
  (`materials::hwnd_of`, `file_dialog` owner handle).
- Open / Save As dialogs (`src/file_dialog.rs`, 0.1.1):
  COM `IFileOpenDialog`/`IFileSaveDialog` via `CoCreateInstance` on a dedicated
  STA thread (`COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE`), owner HWND,
  localized titles/filters from the app, initial folder via
  `SHCreateItemFromParsingName` (strip the `\\?\` verbatim prefix:
  `\\?\UNC\server\share` → `\\server\share`; the shell parser rejects verbatim
  paths with `E_INVALIDARG`), Save As initial name via `SetFileName`, options:
  Open `FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST |
  FOS_NOCHANGEDIR`; Save `FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT |
  FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR | FOS_NOREADONLYRETURN`; result via
  `GetResult`/`GetDisplayName(SIGDN_FILESYSPATH)` copied to `PathBuf` then
  `CoTaskMemFree`. `pick_open_file`/`pick_save_file` return
  `Result<Option<PathBuf>, FileDialogError>`: user Cancel (including
  `ERROR_CANCELLED`) is `Ok(None)`; COM initialization/thread/
  `CoCreateInstance`/configuration/non-cancel `Show`/`GetResult`/
  `GetDisplayName` failures return `FileDialogError` and the app shows a
  localized modal error (`FileDialogErrorTitle`/`FileDialogErrorMessage`
  EN/RU). A `ComGuard` balances `CoUninitialize`; non-Windows returns
  `Ok(None)`. `SIGDN_FILESYSPATH` is in `Win32_UI_Shell`, `COMDLG_FILTERSPEC`
  in `Win32_UI_Shell_Common`. No shell/Explorer context-menu hacks.
- RustyFiles picker hook: RustyFiles' per-user (HKCU) COM hook for those CLSIDs
  forwards to `rustyfiles.exe --pick <pipe>`; it is **not a documented add-on
  API**, but intercepts rustypad's dialogs when the user has enabled it
  (modern Windows dialog otherwise). Bypasses: `RUSTYFILES_WINDOWS_DIALOG=1`
  (truthy) and `RUSTYFILES_DIALOG_OFF=1` (any value); the source-verified hook
  DLL falls back to the real Windows dialog if `--pick` fails/times out.
  rustypad **does not modify its environment**: an early draft cleared
  inherited `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` (RustyNotes approach), but a normal RustyFiles
  launch does not set those for child add-ons and clearing broke legitimate
  env-isolated instances. All variables including `RUSTYFILES_LOOK` are now
  inherited unchanged, so the picker stays in the launching instance/config
  group; in an isolated group with no running instance `--pick` starts a
  picker-only RustyFiles process with the isolated config. Live checks
  2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`): hook ON Open EN/RU + Save As EN
  (picker in running session, owner modal, Escape/re-enable); hook OFF
  (`RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN,
  `RUSTYFILES_DIALOG_OFF=1` Open → standard `#32770`); Save As new/overwrite;
  opening an existing file by row; Cancel/focus; Unicode + spaces; recovery
  snapshot during an open dialog; isolated env vars → picker-only process with
  files only in isolated config, normal sessions untouched. Not live-simulated:
  hook available with failing helper (DLL fallback source-verified), injected
  COM failure modal (unit-tested), standard Windows dialog Unicode/spaces
  separately.
- DWM/window materials (`src/materials.rs`): `DWMWA_SYSTEMBACKDROP_TYPE`
  values 1 none / 2 Mica / 3 Acrylic / 4 Mica Alt; `DWMWA_USE_IMMERSIVE_DARK_MODE`;
  Windows build read-only from `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion`
  (`CurrentBuild`/`CurrentBuildNumber`; fallback 0 means capable and DWM decides).
- System accent: read-only `RegGetValueW` on
  `HKCU\Software\Microsoft\Windows\DWM\AccentColor`. No registry writes.
- UI language: `GetUserDefaultUILanguage` read-only. Since 0.1.2 all 49
  RustyFiles languages are supported (`en`, `tr` + 47 locale codes; embedded
  `src/locales/*.json`), with English fallback; system RTL tags
  `ar`/`he`/`iw`/`fa` map to English (host parity), explicit codes are opt-in.
- Encodings (`src/encodings.rs`, 0.1.2): UTF-8 (+BOM), UTF-16 LE/BE (BOM and
  BOM-less), Windows-1251, Windows-1252, CP866, KOI8-R via Windows code-page
  APIs; strict detection, explicit chooser with previews for legacy/ambiguous/
  BOM-less UTF-16, explicit Save/Reopen with encoding, Save as UTF-8,
  conversion confirmation, unrepresentable-character error before disk touch.
  Read cap raised to 32 MiB raw / 64 MiB decoded; background load >8 MiB with
  progress/Cancel; background recovery writes >2 MiB; large-doc modified mode
  >16 MiB; long-line wrap guard >40 KB.
- `.txt` registration (`src/associations.rs`, 0.1.2 development builds):
  transactional per-user writes under `HKCU\Software` for
  `Classes\rustypad.Text` (owner/command/icon/capabilities),
  `Classes\.txt\OpenWithProgids` named value `rustypad.Text` and
  `RegisteredApplications` named value `rustypad`; `SHChangeNotify`; opens
  Windows Default Apps with `ms-settings:defaultapps?registeredAppUser=rustypad`
  from the UI thread after the background registry transaction succeeds. No
  elevation; `UserChoice` untouched. Installed add-on needs a `current`
  junction; standalone uses the real path; `RUSTYPAD_CONFIG_DIR` or
  `RUSTYFILES_CONFIG_DIR` isolates from system registration; setup rejects
  conflicting values and `%` in paths. Cleanup checks ownership, removes only
  matching values, prunes empty private keys, tolerates a missing junction;
  shared keys remain. **Only the exact single argument `--uninstall`** runs
  headless cleanup before settings/recovery/UI startup (other arguments do
  not). Real registry registration/removal is NOT live-verified; unit tests
  use rolled-back synthetic transactions. Isolated `--uninstall` left real
  HKCU untouched. **Do not add catalog `uninstall` before maintainer
  coordination** (unpatched hosts run the live catalog argument against
  installed 0.1.0/0.1.1).
- Process liveness for recovery (`src/recovery.rs`): `OpenProcess(
  PROCESS_QUERY_LIMITED_INFORMATION, false, pid)`, `GetExitCodeProcess`
  (`STILL_ACTIVE == 259`), `CloseHandle`; `ERROR_ACCESS_DENIED` treated as
  process alive (another user/owner). PID 0 is not alive. Conservative by
  design: PID reuse, exit code 259 or access denied can keep a dead snapshot
  from being offered (text is never overwritten or deleted on that basis).

## DPI, scaling and IME

- GPUI coordinates are logical pixels; Windows DPI scaling is applied by GPUI.
  Only `text_percent / 100` (87, 93, 100, 112, 125) multiplies UI
  fonts/dimensions (`BASE_UI_SIZE`, `BASE_EDITOR_SIZE`, title bar 40 px,
  caption width 46 px, status 28 px, menus measured from localized labels).
  Never multiply DPI again.
- Verified at 100% DPI. Windows 125%/150% DPI is **manual/unverified** on the
  owner's display unless actually run.
- Physical Cyrillic keyboard/IME composition, emoji, selection, clipboard,
  drag/resize/snap, Alt+F4 are manual checklist items (the owner's local,
  Git-ignored `docs/MANUAL_TESTING.md`); do not claim hardware/IME verification
  without real testing.

## Paths and Unicode

- Use `PathBuf`/`OsString`/`OsStr` for filesystem paths; no lossy conversion in
  file operations. CLI parser uses `OsString` and supports spaces, Cyrillic,
  Unicode, relative/absolute paths, `--open <path>` and literal `--`.
- File dialog path conversion must stay UTF-16 safe; avoid panics on unusual
  paths. Never use `.unwrap()`/`.expect()` on user paths/filesystem data.
- Settings `%APPDATA%\rustypad\settings.json` (legacy
  `%APPDATA%\RustyPad\settings.json` read fallback only; 0.1.2 keys
  `line_numbers`, `editor_font`, `editor_font_size`, `restore_session`);
  `recent.json` and metadata-only `session-<pid>-<stamp>.json` beside settings;
  recovery `%LOCALAPPDATA%\rustypad\recovery`; override for tests/isolated
  stand is `RUSTYPAD_CONFIG_DIR` (settings + recents + session + recovery
  beside it). Never write settings, recents, session or recovery inside the
  versioned add-on folder; never put document text in them (recovery snapshots
  in the recovery folder are the only place).
- `RUSTYFILES_LOOK` env var overrides look path; else two folders above exe
  folder (`<add-ons>\<id>\<version>\rustypad.exe` → `<add-ons>\look.json`).

## Limits and cautions

- No code signing, no admin requirement, no autostart/tasks/services; published
  0.1.1 is read-only on the registry; 0.1.2 development builds write
  per-user `.txt` registration keys only on explicit user action; no network
  client in rustypad.
- Saving (0.1.1+, released 2026-12-28): symbolic links and
  junctions are resolved (`resolve_target`: canonicalize parent folder, then
  follow the leaf link chain via `read_link`/`symlink_metadata` up to 64 hops,
  absolute and relative targets) and the resolved target is updated in place;
  the link itself is never replaced/deleted. Existing Windows targets are
  replaced with `ReplaceFileW(resolved, temp, null, 0, null, null)` after the
  temp handle is closed; temp is created in the target folder (same-volume
  requirement). Flags stay 0 (no `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*`
  flags). Preserved attributes: creation time, DACL, ADS, hidden and
  system — asserted by the single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`, which covers
  hidden + system plus DACL/ADS/creation time (no separate attribute test).
  New/absent targets and non-Windows
  still use sibling temp (`create_new`, `write_all`, `sync_all`) + rename.
  Read-only targets refused (including targets behind a link;
  `SaveError::ReadOnly` carries the logical path). Hard links are broken by
  `ReplaceFileW` (other aliases keep old content). EFS/encryption/compression/
  owner/SACL preservation is **not** claimed or verified; EFS detection is
  still not implemented. `ReplaceFileW` error mapping: Win32 2 →
  `Conflict(DeletedExternally)` (not `ParentMissing`), 5/32/33 →
  `PermissionDenied`, 1175 → `ReplaceRemoveFailed`, 1176 →
  `ReplaceMoveFailed`, 1177 → `ReplaceIncomplete`, other → `Io`; 1175–1177 keep
  the temp (`keeps_temporary_file`) with honest EN/RU messages (temp path
  stored/displayed without the `\\?\`/`\\?\UNC\` prefix via `display_path`;
  wording "temporary file"/"во временном файле"), other errors remove it.
  Retargeting is detected via `DiskFingerprint.resolved_target` +
  `logical_target` / `is_retargeted` → `ConflictKind::Retargeted`, including a
  link retargeted to a **missing** target, a directory or a changed junction
  parent (0.1.1 review fix; so "Save Again" cannot create a file at an
  unexpected new target); a deleted file/link (not retargeted) stays
  `DeletedExternally`. `resolve_target` captures `logical_path` in the same
  pass, so `resolved_target` and `logical_target` come from one resolution
  (load: one `resolve_target` call; after save: the final `second`
  `ResolvedTarget`), with no independent second parent resolution. Reading
  through a link loop returns localized `ReadFileError::SymlinkLoop` EN/RU. A
  Save As retarget race for a different chosen path shows
  `save_as_retargeted_message` instead of Reload; its EN/RU strings and pure
  `is_retargeted`/retarget logic are unit/integration tested, while the app
  branch (`is_open_document_path`/`handle_save_error`) is code-inspected only,
  the actual race was not injected live and the race itself is not automated.
  Dangling
  leaf links are kept and saving through them creates the target when its
  folder exists; cycles → `SymlinkLoop`. Link resolution is repeated just
  before replacing but a swap between the final re-check and
  `ReplaceFileW`/rename remains best-effort (no handle-relative NT API); an
  external content change between the second hash check and `ReplaceFileW` is
  best-effort; the absent-target rename can overwrite a concurrently appeared
  file; the temp inherits the folder ACL (kept 1175–1177 temps can be broader
  than a restrictive target DACL). `same_file_path` resolves links and compares
  existing paths by exact `fs::canonicalize` result (on-disk case/long name;
  8.3 aliases expanded; distinct files in case-sensitive folders stay
  distinct); one existing/one missing is different; ASCII-case-insensitive
  lexical comparison is only the fallback when both paths are missing or
  cannot be canonicalized. Tests: 11 file-symlink test bodies skip explicitly
  on a non-admin machine with Developer Mode off (Windows error 1314; they
  fail instead of skipping under `CI`/`GITHUB_ACTIONS`); junction retarget,
  hard-link and `ReplaceFileW` metadata tests run without that privilege and
  passed. Full `check.bat` passed on 2026-12-28: `cargo test` reports **138
  passed**; **127 tests actually executed** = 81 unit + 24 `file_io` + 16
  `recovery` + 6 `startup`; **11 file-symlink bodies skipped locally** (not
  counted as verified locally). The helper fails closed under
  `CI`/`GITHUB_ACTIONS`, and public CI run `52206337057` (push `main`,
  `2f5f727`) and release run `52209788540` build job `161450786533` passed
  `cargo test --locked`, so they ran in CI (inferred; raw CI logs require
  GitHub sign-in). `test-recovery-e2e.bat` 8/8. Independent review: round
  1 on base `50229b4` **APPROVE WITH FIXES** (no BLOCKER/HIGH), round 2 on the
  full candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording
  findings plus optional LOW fingerprint hardening); all findings addressed and
  final delta re-review confirmed before the local commit; residual risk: the
  11 symlink bodies were not executed locally. A local symlink-capable
  (Developer Mode/elevated) run remains optional. 0.1.1 is released (tag
  `v0.1.1` = `2f5f727`; release id `500278352`, ZIP 6,575,782 bytes, SHA-256
  `dafd1863...0a1c6e`); catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged by
  maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9;
  maintainer comment 2026-12-28T15:09:04Z), so the catalog now lists 0.1.1
  (experimental); the pre-merge PR CI run `52219521222` was red only from the
  pre-existing upstream `deny` job (build/test jobs passed).
  The 0.1.0 release itself still used rename (replaced links, lost the
  attributes).
- No single-instance lock; multiple rustypad processes are allowed. Recovery
  snapshots are multi-instance safe (canonical `recovery-<pid>-<stamp>.json`
  identity, checked single-record removal, no folder-wide deletion; live PIDs
  never offered). Settings are a single shared `settings.json` (last writer
  wins) — keep multi-instance effects in mind.
- ARM64 not built or verified; never claim/support it without real build and
  hardware testing.
- Dialogs: the 0.1.0 release used `GetOpenFileNameW`/`GetSaveFileNameW`
  (`comdlg32`, `Win32_UI_Controls_Dialogs`), which RustyFiles' per-user COM
  hook did not intercept; 0.1.1 uses COM
  `IFileOpenDialog`/`IFileSaveDialog` with `FileDialogError` localized modal
  errors and no environment changes, so the picker appears when the hook is
  enabled (modern Windows dialog otherwise). Still not a documented add-on
  API. Live matrix on 2026-12-28 covered hook ON/OFF, `RUSTYFILES_WINDOWS_DIALOG=1`,
  `RUSTYFILES_DIALOG_OFF=1`, EN/RU labels, Save As new/overwrite, selecting an
  existing file by row, Cancel/focus, Unicode + spaces, recovery during an open
  dialog and isolated-env picker-only process; not live-simulated: hook
  available with failing helper (DLL fallback source-verified), injected COM
  failure modal, standard Windows dialog Unicode/spaces separately.
