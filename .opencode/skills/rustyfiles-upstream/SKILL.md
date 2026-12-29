---
name: rustyfiles-upstream
description: Verify RustyFiles add-on rules, look.json, CLI and catalog compatibility against verified upstream sources before integration, UI, packaging or release changes.
---

# RustyFiles upstream and add-on contract

Use before integration, look/theme/material, CLI, packaging, catalog or release
work. The detailed researched state lives in `docs/INTEGRATION.md`,
`docs/UPSTREAM_TRACKING.md` and `docs/ADDON_COMPLIANCE.md`.

## Verified baseline (fresh check 2026-12-29 evening, 17:54–17:58Z)

- Repository: <https://github.com/gelenmedya/rustyfiles> (`main`).
- **`main` = `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`**
  (2026-12-29T17:16:14Z), 186 commits after the earlier verified `34496a8e...`
  and **554 commits after the local host-patch base `e3a96bd`**. Workspace
  version **`1.3.6-beta.1`**; tags `v1.3.6-beta.1` (`97aa18ae...`,
  2026-12-29T16:01:14Z) and stable `v1.3.5` (`f64254b4...`) exist. **Releases
  API was unavailable/rate-limited** that session; whether a
  `v1.3.6-beta.1` GitHub Release is published is **unverified** (last
  verified release values earlier: stable `v1.3.4`, prerelease
  `v1.3.5-beta.3` published 2026-12-27T22:32:57Z). Re-check releases before any
  publication.
- **Official docs unchanged vs `34496a8`** (byte-identical): `docs/addons.md`
  10,891 B (sha256 `df6380d9...a837a747`), `docs/addons/look.md` 6,290 B,
  83 lines (sha256 `a0a55472...e1992b1`), `docs/addons/catalogue.md` 6,473 B,
  81 lines (sha256 `0fa86d59...fec89e`). The rules 1–7, VirusTotal requirement,
  update-in-place rule, PR title style (`X in the add-on list is X.Y.Z`) and
  the Start-menu shortcut rule (`name` must be a valid file name; add-ons
  must not create their own Start/HyperSearch shortcut) remain; **no impact on
  rustypad** (`name` = `rustypad`, app creates no shortcuts). `look.json`
  `language` contract text unchanged.
- **Catalog `addons.json`:** 145,025 B, SHA-256
  `3d2464fd...69361e3d`, **34 entries** (3 new add-ons, `notchi` updated);
  `rustypad` is still index 23 and **unchanged from 0.1.1** (version 0.1.1,
  experimental, community, author thebefast6239, x64 URL/sha256
  `dafd1863...0a1c6e`/size 6575782, icon + 4 `v0.1.1` screenshots,
  `locales.zh-Hans` store text present, **no `uninstall`**). The catalog has
  **not** been updated for 0.1.2.
- **Language set/rules unchanged:** 49 languages = `Tr` + `En` + 47 locale
  files; `rf-i18n` changed relative-time wording only; `addon_look.rs`
  unchanged (`language` = resolved code written by RustyFiles, never
  `system`; system RTL tags `ar`/`he`/`iw`/`fa` resolve to English, explicit
  codes are opt-in). `addons.rs` `AddonInfo` fields unchanged.
- **Launch contract unchanged:** `addons_page.rs` `start_program_with` now
  takes `extra: Vec<impl Into<OsString>>` and passes `Vec<OsString>` args;
  still passes `--theme`, `--lang`, extra args and `RUSTYFILES_LOOK`.
- **Pinned dependency / audited baseline:**
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (unchanged; `rf-glass` source
  unchanged). `rf-gpui` pin `99997d0a...` validated earlier; rustypad uses
  crates.io GPUI 0.3.0 + gpui-component 1.1.0 + one-line vendor renderer patch.
- Earlier verified `main` checkpoints: `fecd741a` (2026-12-29 early, 29
  entries, last `rustytree`), `fc23e843` (2026-12-28 "rustyfiles
  1.3.5-beta.3", 15 commits after `b7be8850` with zero net `.rs` changes,
  25 entries, last `dockplay`, `docs/addons.md` then unchanged since
  `52ab3c6c`), `f93bce69`/`c34d2e7c` (catalog test clones), `b7be8850`,
  `fc08c41` (full audit 2026-12-27; optional `locales` added), `9a116695`,
  `11c2033d`, `f7e915ac` (PR #7018 head), `c4f5c954` (merge), `471d0a4c`
  (formatting), `64eaca6e`.
- **rustypad status:** repository version 0.1.2 is a **local release
  candidate** (2026-12-29; final code HEAD `73584a0`; all commits local, not
  pushed/tagged/published/cataloged). Latest public release and catalog listing
  remain **0.1.1** (tag `v0.1.1` = `2f5f727`; public CI run `52206337057`
  success; release workflow run `52209788540` both jobs success; release id
  `500278352`, 4 assets by `github-actions[bot]`, ZIP 6,575,782 B, SHA-256
  `dafd1863...0a1c6e`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) ("rustypad in
  the add-on list is 0.1.1") merged 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9;
  maintainer comment 2026-12-28T15:09:04Z confirmed changes + ZIP hash). PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) (0.1.0) merged
  2026-12-27T21:05:44Z (merge `c4f5c954`; maintainer commit `471d0a4c`
  reformatted whitespace/apostrophes only). Public HTTPS 0.1.1
  install/Open/live look/Remove and a real public 0.1.0 → 0.1.1 update remain
  unverified. Keep `v0.1.0`/`v0.1.1` immutable.
- **0.1.2 verification (local, 2026-12-29):** `check.bat` exit 0; `cargo test
  --locked -- --nocapture` reports 480 passed = 355 lib + 17 encodings + 41
  file_io + 10 language + 10 recent + 16 recovery + 7 session + 8 settings +
  11 startup + 5 theme_contrast, with 11 file-symlink bodies skipped locally
  (Windows error 1314; 469 executed; public CI not yet run for 0.1.2).
  **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects** — final E2E tabs 11/11, recovery 11/11, UI 25/25
  (`E2E_UI_OK`, no flakes/retries; earlier 25/25 on `bd37eb3`); de-DE discard
  recheck 9/9 (125% fits, fr-FR `Supprimer` spot-check PASS, no missing
  glyphs); startup/Open error real GUI checks 28/28 (single missing path
  Enter/Escape/OK/WM_CLOSE/X; multi-path both orders, valid tab clean, one
  localized error, modal WM_CLOSE ignored, dismiss keeps doc editable, Don't
  Save exits 0 original unchanged; RU quick pass; native File→Open dialog
  failure not automated, in-session message path covered by multi-path batch
  error + structured-notice tests, body verified visually not as UIA text
  node). Local package `dist\rustypad-0.1.2-x64.zip` 7,120,196 B SHA-256
  `bd59802a...65f10ce` (local-only; updated after ZIP rebuild). GUI QA passed
  keyboard/a11y, 49 languages (22/22 scenarios, 49/49 smoke, 19 layouts,
  live de→fr→zh-Hans→ar→ru), find wrap 28/28, discard wording. Curated 18
  owner screenshots staged in local `dist\screenshots-0.1.2\`; tracked
  `docs/screenshots/` remain 0.1.1 until approved. `--uninstall` isolated
  twice exit 0, config unchanged, real HKCU untouched; real registry
  registration/uninstall not live-verified. `prepare-addon-entry.ps1` offline
  fixtures pass PS 5.1/7 (0.1.2 with `-LegacyRemovalReviewed`, old 0.1.1
  insert/skip, preserves `locales.zh-Hans`, byte-identical outputs). Reports:
  `.agent/reports/0.1.2-pr-assessment.md`, `0.1.2-final-check.log`.

## Host patch and PR assessment (2026-12-29)

- Local `integration/rustyfiles-editor.patch` was rebased to `bf12bb79`
  (commit `64d4a40`): `git apply --check` clean in a temp clone and rustfmt
  parse OK; standalone gate logic compiles/runs and confirms 0.1.0/0.1.1 skip
  `uninstall`, 0.1.2 only exact `--uninstall`, none/other argument error.
  **Full host crate compile/tests NOT run** (network unavailable). Patch is
  optional/unmerged and **not required for 0.1.2**; do not gate release/catalog
  on it.
- **No RustyFiles code PR required for 0.1.2** (`.agent/reports/0.1.2-pr-assessment.md`):
  0.1.2 works through the documented add-on contract (`look.json` language
  already exports the resolved code; all 49 languages are followed live).
  If a host code PR is ever proposed, keep it separate from the catalog PR,
  make it generic (no hard-coded rustypad), with tests upstream accepts, and
  only on owner decision — not sent in 0.1.2.
- **Catalog PR is owner-only after a public release**, and the `uninstall`
  field requires **maintainer coordination first** (below).

## Old-host `uninstall` hazard (verified at `bf12bb79`)

- `addons_page.rs` `remove()` still runs the `uninstall` argument from the
  **current catalog manifest** for whatever version is installed, with no
  installed-version comparison or allowlist (`git log -S'uninstall'
  e3a96bd..main` is empty). Unpatched hosts with 0.1.0/0.1.1 installed would
  launch them with `--uninstall` if the live catalog entry later adds that
  field (window opens, recovery may show, process terminated after up to ~2
  min).
- 0.1.2 development builds add opt-in per-user `.txt` registration and an
  exact `--uninstall` cleanup, so rule 5 requires `"uninstall": "--uninstall"`
  in a 0.1.2 catalog entry. **Do not add it to the live catalog entry until
  the rollout is agreed with the maintainer** (e.g. an upstream version gate
  or maintainer-approved ordering/announcement). `prepare-addon-entry.ps1`
  requires `-LegacyRemovalReviewed` to introduce the field for 0.1.2; use it
  only after that coordination. Never attach `uninstall` to old releases.

## Official add-on rules (from docs/addons.md)

1. Public source in its own repository under an open licence named in the list
   entry (`MIT` for rustypad).
2. Built by public CI from a `vX.Y.Z` tag and attached to that tag's GitHub
   Release by `github-actions[bot]`, never uploaded by hand.
3. Catalog entry pins zip URL, SHA-256 and exact size; RustyFiles refuses a
   differing download.
4. No surprises: no self-update past pinned version, no autostart unless user
   enables it, admin rights only on demand, no network beyond description
   (rustypad has no network code).
5. Undoes itself: `uninstall` argument only if the add-on changes anything
   outside its own folder/settings. Published 0.1.1 qualifies for no
   `uninstall`; 0.1.2's opt-in `.txt` registration does require one **after**
   the legacy-host rollout is agreed.
6. `look.json`: follow theme/colours, accent, interface font, text size,
   language with English fallback, material Mica/Mica Alt/Acrylic/Solid/glass
   (HyperGlass), at start and live.
7. Tried: PR states what was tried and what was not (Windows version etc.) and
   includes a VirusTotal link for the new ZIP.

## Runtime contract to preserve

- Package: one ZIP per architecture, `<id>.exe` at ZIP root, other runtime
  files beside it; rustypad ships `rustypad.exe`, `README.md`, `LICENSE`,
  `THIRD_PARTY_NOTICES.md`; never source, debug files, `target/`, logs, tests,
  settings.
- Installed location: `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\` or
  `<config dir>\addons\<id>\<version>\` with `installed.json`; settings/data
  stay outside (`%APPDATA%\rustypad`, `%LOCALAPPDATA%\rustypad\recovery`,
  `recent.json`, `session-*.json` beside settings; never document text in
  recents/session files).
- Launch: RustyFiles passes `--theme <system|light|dark|black> --lang <code>`
  and env `RUSTYFILES_LOOK` pointing at `<add-ons folder>\look.json`. Unknown
  arguments must be accepted quietly (exact `--uninstall` is rustypad's own
  cleanup argument and is ignored by old releases except for opening a
  window). Standalone lookup: `RUSTYFILES_LOOK`, two folders above the exe
  folder, or installed `%LOCALAPPDATA%\rustyfiles-addons\look.json` unless
  isolated; else system theme/Solid.
- `look.json` v1: `version`, `theme`, `theme_setting`, `language`, `accent`,
  `font`, `text_percent`, `material`, `glass` (`frost`, `tint`, `refraction`,
  `saturation`, `surface`), `colors` (15 semantic entries + top-level
  `accent`; `#RRGGBB` / `#RRGGBBAA`). Written whole and atomically replaced;
  keep last valid look on missing/empty/corrupt/future-version files.
- Catalog entry optional `locales` map (localized summary/description/usage;
  English fallback) — still unused by rustypad's own catalog entry; upstream
  added `locales.zh-Hans` store text.
- HyperGlass: `rf-glass` pinned to an audited RustyFiles commit;
  `attach(hwnd, dark)`, `set_look(LookParams)`, keep Mica while Starting,
  transparent GPUI window when Running, Acrylic/Solid fallback on failure.
- Upstream limitation: still **no generic add-on settings page / actions /
  editor registration** (`has_settings("rustypad") == false`); File types
  rules store absolute versioned exe paths; the `text_editor_path` manual
  workaround is partial (installed copies via `current` junction; multi-select
  F4 opens only the first file on unpatched hosts; no theme/lang args). Do not
  invent context-menu, settings-page or registry integration.
- Catalog test: run `cargo test -p rf-app --lib addons_page --locked` (+
  `who_made_an_addon`) in a separate RustyFiles copy with the final entry
  applied to `addons.json`. With the 0.1.1 entry at `fc23e843` this passed
  13/13 + 1/1 (evidence `.agent/reports/upstream-catalog-tests-0.1.1.md`);
  rerun for 0.1.2 after the public release.
- Catalog listing/update: `rustypad` **0.1.1** is listed (community,
  experimental; index 23 of 34 at `bf12bb79`). For a later version, **replace**
  the existing entry in place (new `version`, release URL, SHA-256, size,
  release-tag icon/screenshots; preserve other entries/fields including
  `locales.zh-Hans`) — never append a duplicate. Owner supplies the VirusTotal
  link; local package hashes are never catalog values.

## RustyFiles' own Open/Save picker (file dialog research, 2026-12-27/28)

- Not a documented add-on API (`docs/addons.md` has no dialog/IPC contract),
  but real behavior: `crates/rf-dialog` builds `rustyfiles_dialog.dll`,
  registered per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}`. The DLL wraps
  `IFileOpenDialog`/`IFileSaveDialog`; on `Show()` it sends JSON over a named
  pipe to `rustyfiles.exe --pick <pipe>`, which opens the picker in
  `crates/rf-app/src/picker.rs`.
- Setting "rustyfiles in Open / Save dialogs" is default on for fresh installs
  (`set_file_dialogs`); bypasses: `RUSTYFILES_WINDOWS_DIALOG` truthy,
  `RUSTYFILES_DIALOG_OFF` any value, built-in/user-listed apps, 32-bit/elevated
  apps. Stable copy under `%LOCALAPPDATA%\rustyfiles-dialog\` + sidecar
  `rustyfiles-exe.txt`. `--pick` uses `<RUSTYFILES_CONFIG_DIR>\dialog-windows-apps.txt`
  when set; single-instance names include `RUSTYFILES_INSTANCE` and a hash of
  lowercased `RUSTYFILES_CONFIG_DIR`; `RUSTYFILES_MULTI_INSTANCE` disables
  forwarding.
- Works for any app using modern COM common dialogs
  `IFileOpenDialog`/`IFileSaveDialog`. RustyNotes clears
  `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/`RUSTYFILES_MULTI_INSTANCE` in
  its own process so the spawned picker reaches the normal session; rustypad
  **does not modify its environment** (the early `use_default_picker_session`
  clearing was removed because a normal launch does not set those for add-ons
  and clearing broke legitimate env-isolated instances). All env vars including
  `RUSTYFILES_LOOK` are inherited unchanged; the picker stays in the launching
  instance/config group; in an isolated group with no running instance `--pick`
  starts a picker-only RustyFiles process with that isolated config.
- rustypad 0.1.0 used legacy `comdlg32` dialogs (not intercepted). 0.1.1+ uses
  COM dialogs (`src/file_dialog.rs`: STA thread, owner HWND, localized
  title/filter, initial folder/name, overwrite prompt;
  `Win32_UI_Shell_Common` added, `Win32_UI_Controls_Dialogs` removed; no new
  deps) with `Result<Option<PathBuf>, FileDialogError>` (Cancel = `Ok(None)`,
  failures → localized modal error `FileDialogErrorTitle`/`ErrorMessage`).
  Live checks 2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`, evidence
  `.agent/reports/live-dialog-*`): hook ON Open EN/RU + Save As EN → picker in
  running session with owner modality/Escape/re-enable; hook OFF
  (`RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN,
  `RUSTYFILES_DIALOG_OFF=1` Open) → modern Windows `#32770`; Save As
  new/overwrite; opening an existing file by row; Cancel/focus restoration;
  Unicode + spaces; recovery snapshot during an open dialog kept after Escape
  and restored after kill; isolated env vars → picker-only RustyFiles process
  with files only in isolated config, normal sessions untouched. Not
  live-simulated: hook available with failing helper (DLL fallback
  source-verified), injected COM failure modal (unit-tested), standard Windows
  dialog Unicode/spaces separately. Old note claiming `IFileDialog` was blocked
  was a test-harness artifact. Open upstream PRs #7013/#6991/#7010 are not
  merged and not add-on APIs.
- **0.1.2 language behaviour:** native Open/Save As dialogs capture their
  localized title/filter strings when opened; a live `look.json` language
  change cannot retitle an already-open OS dialog (close/reopen).

## Add-on settings and text-editor integration (audit 2026-12-28; re-checked 2026-12-29)

- **No generic add-on settings/actions/editor registration exists in the
  public add-on contract.** `AddonInfo` has only `id`, `name`, `version`,
  `license`, `source`, `files`, `extension`, `experimental`, `by`, `author`,
  `icon`, `summary`, `description`, `usage`, `locales`, `screenshots`,
  `uninstall`. Settings UI is hardcoded for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`) in
  `addons_page.rs`/`settings_nav.rs`/`settings_spec.rs`/`settings_view.rs`;
  `has_settings("rustypad") == false`. Community add-ons get generic row
  actions only. **Do not claim RustyFiles → Add-ons → rustypad → Settings
  exists or is implemented.**
- Existing editor config: `Settings.text_editor_path` in
  `%APPDATA%\rustyfiles\settings.toml`; UI Settings → System → Tools → Text
  editor (F4) with options + Browse (`*.exe;*.cmd;*.bat`) + Automatic; empty
  means `notepad.exe`. `EditFiles` calls
  `workspace::edit_in_text_editor(paths, text_editor_path)`: Notepad gets one
  process per file (max 20); any other program gets **all selected paths in one
  process**, cwd = first file's folder, **no** `--theme`/`--lang`/
  `RUSTYFILES_LOOK`; spawn failure only `log::warn!`. File-types rules
  (`OpenRule`, raw paths) separate; RustyFiles never changes Windows
  associations. Owner has Zed configured — do not silently replace it.
- Desired UX: (A) official add-on integration — **false**; (B) existing editor
  configuration — **partial manual workaround only** (explicit Browse to
  `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe`; `current`
  exists only for installed copies; versioned paths break on updates;
  multi-select F4 opens only first file on unpatched hosts; no theme/lang
  args); (C) upstream enhancement required for a real page/toggle (proposal in
  `docs/INTEGRATION.md` §3.2). **Not implemented in 0.1.1 or 0.1.2**; the
  separate local host patch is optional/unmerged and not gated.

## Source priority

- Publication rules: official `docs/addons.md` → current `addons.json` shape →
  official maintainer instructions → compatible add-ons.
- Actual behavior: source of the relevant RustyFiles version → real testing →
  that version's docs → compatible examples.
- Dependency APIs: exact used-version sources → version docs → official
  examples → model memory only as a hint.
- Distinguish latest `main`, latest stable release, installed version, tested
  version and pinned dependency version. Never assume `main` is compatible
  with the installed RustyFiles.

## Fresh-check workflow

1. Fetch actual `main` commit + latest release (GitHub API/raw sources).
2. Compare to last verified commit/date in `docs/UPSTREAM_TRACKING.md`; inspect
   changed files relevant to add-ons/look/CLI/rf-glass/GPUI notes.
3. Check `docs/addons.md`, `docs/addons/look.md`, `docs/addons/catalogue.md`
   and `addons.json` shape, not just code commits.
4. If network/source is unavailable, say so and keep the previous verified
   date; do not guess.
5. Report: verified commit + date, sources, confirmed changes, impact on
   rustypad, recommendations, risks, uncertainties, required tests.
6. Never modify RustyFiles, contact the maintainer, push, tag or open PRs from
   an agent session.
