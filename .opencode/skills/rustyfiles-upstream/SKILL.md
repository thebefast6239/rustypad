---
name: rustyfiles-upstream
description: Verify RustyFiles add-on rules, look.json, CLI and catalog compatibility against verified upstream sources before integration, UI, packaging or release changes.
---

# RustyFiles upstream and add-on contract

Use before integration, look/theme/material, CLI, packaging, catalog or release
work. The detailed researched state lives in `docs/INTEGRATION.md`,
`docs/UPSTREAM_TRACKING.md` and `docs/ADDON_COMPLIANCE.md`.

## Verified baseline (fresh check 2026-12-29; earlier audits 2026-12-28 and 2026-12-27)

- Repository: <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Latest fresh check (2026-12-29, post-merge; snapshots in ignored
  `.agent/upstream/addons-after-merge.json` and
  `.agent/upstream/addons-md-after-merge.md`):** `main` =
  **`fecd741a94603deda796feb9a04ae74f13cfcd16`** (2026-12-29T01:14:20+03:00,
  "Merge pull request #7237 from gad-ass: RustyTree joins the add-on list").
  `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` 24th (index 23, version 0.1.1, entry exactly equals
  `dist/addons-entry.json`), last `rustytree`. `docs/addons.md` changed: 171
  lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; added a
  Start-menu shortcut rule (RustyFiles puts a shortcut named after `name`,
  user can disable; `name` must be a valid file name and add-ons must not
  create their own Start/HyperSearch shortcut) — **no impact on rustypad**.
  Releases API returned 403 (rate limit), so latest stable/prerelease were not
  re-queried on 2026-12-29 (previous verified below); workspace version,
  `rf-gpui` pin and `rf-glass` source were not re-read on 2026-12-29 (last
  verified 2026-12-28). **No `look.json` or mandatory add-on contract change
  for 0.1.1.**
- **Earlier fresh audit (2026-12-28, upstream-guardian for rustypad 0.1.1;**
  full details condensed in ignored `.agent/reports/upstream-audit-0.1.1.md`):
  `main` = `fc23e84318373ce685a0fcde589f24454ef63ece`
  (2026-12-27T22:10:11Z, "rustyfiles 1.3.5-beta.3"). 15 commits since
  `b7be8850` with **zero net `.rs` changes** (translations in 47 languages,
  macOS Cyberduck drop fix, version bump, merge). At that time `docs/addons.md`
  was unchanged since `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72` (169 lines,
  SHA-256 `6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`);
  `addons.json` byte-identical to baseline (91,383 bytes, SHA-256
  `8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
  entries, `rustypad` 24th index 23, last `dockplay`). Releases (last
  verified): stable `v1.3.4` (2026-12-24T18:21:28Z), latest prerelease
  `v1.3.5-beta.3` (id 500077607, published 2026-12-27T22:32:57Z); workspace
  version `1.3.5-beta.3`; `rf-gpui` pin
  `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` unchanged; `rf-glass` source
  unchanged.
- **Freshly verified next earlier state:** `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`
  (2026-12-27T21:26:12Z; checked identical 21:48–21:51 UTC; 187 commits ahead
  of `fc08c41`); `main` moved during the 21:25–21:33 UTC check from `471d0a4c`
  through `64eaca6e`.
- Pinned dependency / audited baseline:
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (unchanged).
- Earlier verified `main` checkpoints: `9a1166957b35c23dea776cad9b525fff773bba34`,
  `11c2033d1ac856f548b64429a601d7ed9e0a987b`,
  `fc08c41c8be38840b4b6d126bbd736be5b518769` (full audit, 577 ahead of
  `11c2033`), `f93bce69c831abe3babf22aa9fc613f9701aeb69`,
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (catalog tests),
  `f7e915ac076660c0ea38ae698cee5f5c40cafa46` (PR #7018 head), `c4f5c954`
  (PR #7018 merge), `471d0a4c` (maintainer formatting commit), `64eaca6e`,
  `fc23e843` (2026-12-28), `713e7158`/`5627d0a`/`9af80104` (PR #7111),
  `fecd741a` (2026-12-29).
- **PR #7018 merged and listed** (complete discussion checked 2026-12-28: 3
  issue comments, 0 reviews, 0 review comments, no follow-up after merge; no
  other rustypad PR/issue): PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog", author `thebefast6239`, head `f7e915ac`, base
  `4955ea3e`, only `addons.json`, +27/-0) merged by maintainer `gelenmedya` on
  2026-12-27T21:05:44Z, merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`. Maintainer commit `471d0a4c`
  ("rustypad's list entry is written like the others") reformatted only
  whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of the
  entry equals the generated entry (key order identical). `rustypad` 0.1.0 was
  listed then as a community add-on marked **experimental** (like every new
  community add-on): version 0.1.0, license MIT, `by: community`, author
  thebefast6239, `experimental: true`, release URL, SHA-256 `d1d6b8dc…880bd`,
  size 6528740, icon + 4 screenshots, no `uninstall`, no `locales`.
- **Catalog at `fecd741a` (2026-12-29):** `addons.json` has **29 entries**;
  `rustypad` is still 24th (0-based index 23, now version **0.1.1**), 29th/last
  is `rustytree` (PR #7237). Earlier: at `fc23e843`/`b7be8850` 25 entries, last
  `dockplay` (PR #6876, added after rustypad); `fc08c41` 21 entries (last
  `obriva`; new `rustysweep`, `rfglide`, `obriva`); `f93bce69`/`c34d2e7c` 23
  entries (last `rusty-rdc`; new `mrpicker`, `rusty-rdc`).
- **Official requirements:** `docs/addons.md` changed on 2026-12-29 (171 lines,
  10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`): added
  the Start-menu shortcut rule (no impact on rustypad). Previously unchanged
  since `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72` (2026-12-27T05:35:46Z; added
  the optional `locales` map — localized `summary`/`description`/`usage`,
  missing fields fall back to English). Rules 1–7 unchanged. Confirmed at
  `fc23e843`: lines 36–38 require source review + CI ZIP SHA-256 + **VirusTotal
  scan** before a new entry/update; update = newer `version` + new files (~line
  155); PR title style example (~line 166): "MyAddon in the add-on list is
  0.2.0"; update replaces the entry in place; install root
  `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\` plus `current` junction
  (installed copies only; portable/`RUSTYFILES_CONFIG_DIR` copies use
  `<config>\addons\` and no `current`). Add-on settings/pages/editor
  registration: **none** (see below).
- **Maintainer feedback (PR #7018):** reviewed source at `v0.1.0` (disk,
  registry, network, CLI, release workflow): does what description says, no
  network connection, registry read-only, vendored renderer differs in only the
  single line, ZIP hash matches GitHub's. Requested the VirusTotal link
  (supplied:
  <https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd>;
  scan showed no detections). For the next version: resolve symbolic links
  before saving (update the link target, don't replace the link) and preserve
  hand-set permissions (`ReplaceFileW` for existing files), with regression
  tests; change `version`, release link, SHA-256 and size in the existing
  entry; put the new VirusTotal link in the pull request. Both code requests
  and the COM dialog switch are **implemented and released in 0.1.1 (tag
  `v0.1.1` = `2f5f727` on `main`, released 2026-12-28; version 0.1.1; base
  commit `50229b4` plus 0.1.1 review/release commits; `cargo test --locked`
  reports 138 passed = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`,
  127 tests actually executed locally, 11 file-symlink test bodies skipped
  locally but ran in CI per the fail-closed helper — see
  `docs/PROJECT_STATUS.md`)**. Independent review round 1 **APPROVE WITH FIXES**
  on base `50229b4`, round 2 **APPROVE WITH FIXES** on the full candidate (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit. Public release `v0.1.1` (id `500278352`) has 4 assets by
  `github-actions[bot]` (ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`).
  The updated entry/patch were generated from the real release and upstream
  catalog tests with the updated entry passed (13/13 `addons_page`, 1/1
  `who_made_an_addon`); catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (title `rustypad
  in the add-on list is 0.1.1`, head `5627d0a`, base `fc23e843`, only
  `addons.json` +9/-9) was merged by maintainer `gelenmedya` on
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`), and the catalog now lists 0.1.1
  (experimental); its pre-merge CI run `52219521222` overall failure was only
  the pre-existing upstream `deny` job. Fresh 2026-12-29 check: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) gained a
  Start-menu shortcut rule (`name` valid file name; no own Start/HyperSearch
  shortcut) — no impact on rustypad; releases API rate-limited (403), latest
  stable/prerelease not re-queried on 2026-12-29. Discord invite (owner-only
  optional; agents do not contact).
- **Since `fc08c41`:** contract paths unchanged: `docs/addons.md`, `addons.rs`,
  `addon_look.rs`, `rf-glass`, `rf-dialog`, `picker.rs`, `dialog_reg.rs`;
  `addons_page.rs` changes since `fc08c41` are only a 3-line hypersnip
  settings-search fix plus the pre-existing hardcoded settings pages. Compare
  `4955ea3e…471d0a4c`: 22 commits / 24 files (catalog `f7e915ac`, `c4f5c954`,
  `471d0a4c`; 19 non-catalog commits / 23 files); then `64eaca6e` + `b7be8850`
  appended `dockplay`; then 15 commits to `fc23e843` with zero net `.rs`
  changes. Launch contract unchanged: `<exe> --theme <...> --lang <...>` + env
  `RUSTYFILES_LOOK` only; **no dialog env var or dialog API**.
- As last verified 2026-12-28 (not re-queried on 2026-12-29: Releases API
  rate-limited 403): no public release beyond `v1.3.5-beta.3` — latest stable
  `v1.3.4` (2026-12-24), latest prerelease `v1.3.5-beta.3` (2026-12-27),
  workspace version `1.3.5-beta.3`; `rf-gpui` pin unchanged (`99997d0a...`).
  Installed
  isolated test copy reported `1.3.5-nightly.20261225.g71619f2`; installed main
  copy later observed as `1.3.5-nightly.20261227.ga6a400d`. `crates/rf-glass/`
  is unchanged since the audit (`engine.rs` had earlier changed +63/-7 since
  `11c2033` — Windows 10/Dock glass internals, no public API change, not in
  rustypad's pinned rev). Keep `d8a815d` (evaluate only in an explicit
  dependency update task).
- Add-on lifecycle verified at `11c2033` and contract re-confirmed at `fc08c41`:
  Remove (`addons_page.rs:786-858` at `11c2033`) waits up to ~3 s polling
  `running_in` for processes from the add-on folder (no close request/
  `WM_CLOSE`), then `crates/rf-win/src/folder_procs.rs:43-61` `end_in` calls
  `TerminateProcess(handle, 1)`, then `addons::remove` deletes the add-on folder
  only; `uninstall` runs only if the field starts with `--`. Update
  (`addons.rs:926-998`, `addons_page.rs:572-618`) does **not** stop/kill a
  running old generic add-on (`install_blocking` only special-cases
  hyperdrive/hyperdownload/hypersnip); it installs the new version beside the
  old one and best-effort removes the old folder (a running old process keeps
  its folder until closed). Settings/recovery live outside the add-on folder.
- Catalog test constraints at `fc08c41`: `every_listed_add_on_names_a_logo…`
  requires an `https://` icon; `who_made_an_addon` requires `by: community` +
  `author`; search test asserts "hyper" returns exactly
  hyperdownload/hyperdrive/hypertask/hypersnip (rustypad safe);
  `every_listed_add_on_locale…` only applies when `locales` is present (absent
  for rustypad). Catalog tests with the FINAL regenerated 0.1.0 entry and
  patch passed 13/13 at `f93bce69` and `c34d2e7c` (2889 filtered at
  `f93bce69`, 2892 at `c34d2e7c`; `who_made_an_addon` 1 passed at both); an
  earlier wording revision also passed 13/13 at `fc08c41` (2879 filtered;
  historical). No mandatory adaptation for rustypad 0.1.0. The entry was merged
  via PR #7018. **0.1.1 catalog tests passed (2026-12-28):** in
  `.agent/upstream-rustyfiles` at `fc23e843` with `dist/addons.patch` applied
  via `git -c core.autocrlf=false apply` (working tree only `M addons.json`;
  91,383 bytes, SHA-256 `A8D7EE08...3A054`, byte-identical to
  `dist/addons.json.new`): `cargo test -p rf-app --lib addons_page --locked`
  exit 0 — 13 passed, 0 failed, 0 ignored (2907 filtered out); `who_made_an_addon
  --locked` exit 0 — 1 passed, 0 failed, 0 ignored (2919 filtered out);
  warnings pre-existing upstream only; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`. Catalog
  PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) for 0.1.1 was
  merged 2026-12-28T15:08:44Z (merge commit `9af80104`); catalog now lists 0.1.1
  (experimental; 29 entries at 2026-12-29 `main` `fecd741a`, index 23, last
  `rustytree`).
- Upstream `Cargo.toml` pins GPUI crates from `rf-gpui` rev
  `99997d0a547bdcf5295c26cd5b29f4f0e21166e0` (unchanged); rustypad uses crates.io
  GPUI 0.3.0 + gpui-component 1.1.0 + one-line vendor renderer patch.
- Always compare fresh upstream state before relying on these facts.

## RustyFiles' own Open/Save picker (file dialog research, 2026-12-27/28)

- Not a documented add-on API (`docs/addons.md` has no dialog/IPC contract), but
  real behavior: `crates/rf-dialog` builds `rustyfiles_dialog.dll`, registered
  per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` (`crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/{lib,ipc,proto}.rs`). The DLL wraps
  `IFileOpenDialog`/`IFileSaveDialog`; on `Show()` it sends JSON over a named
  pipe to `rustyfiles.exe --pick <pipe>`, which opens the picker in
  `crates/rf-app/src/picker.rs` (normal RustyFiles Workspace window with tabs,
  file list, preview, file-name box, filter, Select/Save/Cancel).
- Setting "rustyfiles in Open / Save dialogs" is default on for fresh installs
  (`set_file_dialogs`); bypasses for some built-in apps, a user list,
  `RUSTYFILES_WINDOWS_DIALOG=1`, and 32-bit/elevated apps. Stable copy under
  `%LOCALAPPDATA%\rustyfiles-dialog\` + sidecar `rustyfiles-exe.txt`.
- Works for any app using modern COM common dialogs
  `IFileOpenDialog`/`IFileSaveDialog` (e.g. `windows` crate or GPUI
  `cx.prompt_for_paths`/`prompt_for_new_path`; `gpui_platform_windows` 0.3.0
  uses those COM classes). RustyNotes (`nilcasane/rustynotes`) and Quick Share
  (`ilryz/rfquickshare`) use that route; RustyNotes clears
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE`
  in its own process so the spawned picker reaches the normal RustyFiles
  session (isolated-stand env caveat).
- rustypad 0.1.0 `src/file_dialog.rs` used legacy `comdlg32`
  `GetOpenFileNameW`/`GetSaveFileNameW` — not intercepted, so the standard
  Windows dialog appeared. **Implemented and released in 0.1.1 (2026-12-28,
  tag `v0.1.1` = `2f5f727`; base commit `50229b4` + review fixes):**
  `src/file_dialog.rs` uses COM `IFileOpenDialog`/`IFileSaveDialog` (STA
  thread, owner HWND, localized title/filter, initial folder/name, overwrite
  prompt; `Win32_UI_Shell_Common` added, `Win32_UI_Controls_Dialogs` removed;
  no new dependencies, third-party `Cargo.lock` pins unchanged) so the picker
  appears when the user's per-user RustyFiles integration hook is enabled and
  the standard modern Windows dialog otherwise. `pick_open_file`/
  `pick_save_file` return `Result<Option<PathBuf>, FileDialogError>`; Cancel
  is `Ok(None)`; other failures show a localized modal error
  (`FileDialogErrorTitle`/`FileDialogErrorMessage` EN/RU). **Environment is
  NOT modified:** an early draft copied RustyNotes main
  `73d54b1088accca41f5e49a50deecf7e6ac27d46` and cleared inherited
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE` at startup (`use_default_picker_session`). Source
  review showed a normal RustyFiles launch does not set those variables for
  child add-ons, so it was a no-op in normal use and **broke legitimate
  environment-isolated instances** (picker escaped to the default profile).
  The clearing was removed; all environment variables (including
  `RUSTYFILES_LOOK`) are inherited unchanged, so the picker stays in the
  launching instance/config group. In an isolated config group with no running
  instance, `--pick` starts a picker-only RustyFiles process using that
  isolated config. Hook bypasses: `RUSTYFILES_WINDOWS_DIALOG` truthy and
  `RUSTYFILES_DIALOG_OFF` any value; the DLL falls back to the real Windows
  dialog if `--pick` fails/times out (source-verified, not live-injected).
  Live checks 2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`, evidence in ignored
  `.agent/reports/live-dialog-*`): hook ON Open EN/RU + Save As EN showed the
  RustyFiles picker in the running session with owner modality/Escape/
  re-enable; hook OFF (`RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN,
  `RUSTYFILES_DIALOG_OFF=1` Open) showed the modern Windows `#32770` dialog;
  Save As new/overwrite; opening an existing file by row + Select; Cancel/
  focus restoration (typing created a snapshot); Unicode + spaces folder/files;
  recovery snapshot created while the Save As picker was open, kept after
  Escape and restored after kill; isolated env vars opened a picker-only
  RustyFiles process with files only in the isolated config and normal
  sessions untouched. Not live-simulated: hook available with failing helper
  (DLL fallback source-verified), injected COM failure modal (unit-tested
  path), standard Windows dialog Unicode/spaces separately. Old note claiming
  `IFileDialog` was blocked on the dev Windows 11 build was a test-harness
  artifact (picker opens in a separate RustyFiles process). Still **not a
  documented add-on API**.
- Open upstream PRs #7013 "Open and Save windows go along…" (and #6991/#7010)
  are NOT merged; they steer the standard Windows dialog's folder, not replace
  it, and are not add-on APIs.

## Add-on settings and text-editor integration (audit 2026-12-28, source `fc23e843`)

- **No generic add-on settings/actions/editor registration exists in the
  public add-on contract.** `AddonInfo` has only `id`, `name`, `version`,
  `license`, `source`, `files`, `extension`, `experimental`, `by`, `author`,
  `icon`, `summary`, `description`, `usage`, `locales`, `screenshots`,
  `uninstall`. Settings UI is hardcoded for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`) in
  `crates/rf-app/src/addons_page.rs` (`PAGES`/`has_settings`/`addon_settings`),
  `settings_nav.rs`, `settings_spec.rs`, `settings_view.rs`;
  `has_settings("rustypad") == false`. Community add-ons get generic row
  actions only. Quick Share's separate `integration/*.patch` requires upstream
  changes and is not upstream; inalterm PR #2969 (merged 2026-12-15) is a
  first-party hardcoded precedent. **Do not claim RustyFiles → Add-ons →
  rustypad → Settings exists or is implemented.**
- Existing editor config: `Settings.text_editor_path` in
  `%APPDATA%\rustyfiles\settings.toml`; UI Settings → System → Tools → Text
  editor (F4) with options + Browse (`*.exe;*.cmd;*.bat`) + Automatic; empty
  means `notepad.exe`. `EditFiles` (F4/toolbar/command palette) calls
  `workspace::edit_in_text_editor(paths, text_editor_path)`: `notepad` gets one
  process per file (max 20); any other program gets **all selected paths in one
  process**, cwd = first file's folder, **no** `--theme`/`--lang`/
  `RUSTYFILES_LOOK`; spawn failure only `log::warn!` (no UI/fallback). Also used
  by "Edit settings file". File-types rules (`OpenRule`, raw paths) are
  separate; RustyFiles never changes Windows associations. rustypad accepts only
  one path, so multi-select F4 opens only the first file. Owner currently has
  Zed configured — do not silently replace it.
- Desired UX "RustyFiles → Add-ons → rustypad → Settings → Use rustypad as the
  default text editor": official add-on contract answer = **false** (no
  capability); existing editor configuration = **partial manual workaround
  only** — user must explicitly choose Browse to
  `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe` for
  installed copies (`current` junction exists only for installed copies, not
  portable/`RUSTYFILES_CONFIG_DIR` copies; versioned paths break on update); a
  page/toggle **requires upstream RustyFiles changes** (hardcoded rustypad
  settings page like inalterm PR #2969 or generic editor role, add-on-aware
  `edit_in_text_editor` resolving the add-on program, per-file launch,
  theme/lang/look values, cleanup on Remove, optional `open_rules` add-on
  tokens). Recorded technical proposal only in `docs/INTEGRATION.md` §3.2;
  **not implemented in 0.1.1; no maintainer contact or PR; no unofficial
  hack**.

## Source priority

- Publication/publication rules: official `docs/addons.md` → current
  `addons.json` shape → official maintainer instructions → compatible add-ons
  (HyperTask, RustyWallpaper, RustyGroups, RustyNotes, etc.).
- Actual behavior: source of the relevant RustyFiles version → real testing →
  that version's docs → compatible examples.
- Dependency APIs: exact used-version sources → version docs → official
  examples → model memory only as a hint.
- Distinguish latest `main`, latest stable release, installed version, tested
  version and pinned dependency version. Never assume `main` is compatible
  with the installed RustyFiles.

## Official add-on rules (from docs/addons.md)

1. Public source in its own repository under an open licence named in the list
   entry (`MIT` for rustypad).
2. Built by public CI from a `vX.Y.Z` tag and attached to that tag's GitHub
   Release by `github-actions[bot]`, never uploaded by hand.
3. Catalog entry pins zip URL, SHA-256 and exact size; RustyFiles refuses a
   differing download.
4. No surprises: no self-update past pinned version, no autostart unless the
   user enables it, admin rights only on demand, no network beyond the
   description (rustypad has no network code).
5. Undoes itself: an `uninstall` argument is required only if the add-on
   changes anything outside its own folder/settings. rustypad changes nothing
   there, so it must not invent one.
6. `look.json`: follow theme/colours, accent, interface font, text size,
   language with English fallback, material Mica/Mica Alt/Acrylic/Solid/glass
   (HyperGlass), at start and live.
7. Tried: PR states what was tried and what was not (Windows version etc.).

## Runtime contract to preserve

- Package: one ZIP per architecture, `<id>.exe` at ZIP root, other runtime files
  beside it; rustypad ships `rustypad.exe`, `README.md`, `LICENSE`,
  `THIRD_PARTY_NOTICES.md`; never source, debug files, `target/`, logs, tests,
  settings.
- Installed location: `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\` or
  `<config dir>\addons\<id>\<version>\` with `installed.json`; settings/data
  stay outside (`%APPDATA%\rustypad`, `%LOCALAPPDATA%\rustypad\recovery`).
- Launch: RustyFiles passes `--theme <system|light|dark|black> --lang <code>`
  and env `RUSTYFILES_LOOK` pointing at `<add-ons folder>\look.json`. Unknown
  arguments must be accepted quietly. Standalone lookup: two folders above the
  exe folder for `look.json`, else system theme/Solid.
- `look.json` v1: `version`, `theme`, `theme_setting`, `language`, `accent`,
  `font`, `text_percent`, `material`, `glass` (`frost`, `tint`, `refraction`,
  `saturation`, `surface`), `colors` (16 semantic entries; `#RRGGBB` /
  `#RRGGBBAA`). Written whole and atomically replaced; read/retry and keep last
  valid look on missing/empty/corrupt/future-version files.
- Catalog entry optional `locales` map (added upstream 2026-12-27): localized
  `summary`/`description`/`usage` keyed by language code, missing fields fall
  back to English; rustypad 0.1.0 entry uses English only (optional later; the
  0.1.1 entry replacement preserves it if present upstream).
- HyperGlass: `rf-glass` as a git dependency pinned to an audited RustyFiles
  commit; `attach(hwnd, dark)`, `set_look(LookParams)`, keep Mica while
  Starting, transparent GPUI window when Running, Acrylic/Solid fallback on
  failure.
- Upstream limitation: no generic add-on API to open the selected file; File
  types rule stores absolute versioned exe paths; no generic add-on settings
  page/editor registration (`has_settings("rustypad") == false`); the
  `text_editor_path` manual workaround is partial (installed copies via
  `current` junction; multi-select opens only the first file; no theme/lang
  args). Do not invent context-menu, settings-page or registry integration.
- Catalog test: run `cargo test -p rf-app --lib addons_page --locked` (+
  `who_made_an_addon`) in a separate RustyFiles copy with the final entry
  applied to `addons.json`.
- Catalog listing/update: `rustypad` **0.1.1** is listed (community,
  experimental; PR #7111 merged 2026-12-28T15:08:44Z; 0.1.0 was the earlier
  listing via PR #7018, 24th of 25 at `b7be8850`/`fc23e843`, last `dockplay`).
  For a later version, **replace** the existing `rustypad` entry in
  `addons.json` in place (new `version`, release URL, SHA-256, size; preserve
  other entries/fields) — never append a duplicate. `scripts/prepare-addon-entry.ps1` was rewritten for this
  (offline mock 93 PASS/0 FAIL, 7 scenarios, PS 5.1/7.7.1); its first real run
  failed on a verification-dir bug (`git apply` inside the project worktree
  silently skipped the patch) and was fixed (`+26/-4`: `git init` verify temp
  dir, non-zero fails, rejects `Skipped patch`; no offline harness in repo);
  the live run against the public `v0.1.1` release exited 0 and generated
  `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`),
  `dist\addons.json.new` / identical `dist\addons.json` (91,383 B, SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`; 25
  entries, `rustypad` index 23, only that entry differs), `dist\addons.patch`
  (3,457 B, SHA-256 `6EDC110D...894F47D`, 42 lines, two hunks),
  `dist\PR_TITLE.txt` (`rustypad in the add-on list is 0.1.1`) and
  `dist\PR_BODY.md`. The owner supplied the new VirusTotal link
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (hash matches the published ZIP; verdict not inspected by agents). Upstream
  catalog tests with the updated entry passed (13/13 `addons_page`, 1/1
  `who_made_an_addon`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (opened
  2026-12-28T03:48:11Z; title `rustypad in the add-on list is 0.1.1`; head
  `thebefast6239:update-rustypad-0.1.1` at
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; base `main` `fc23e843`; only
  `addons.json`, +9/-9) was **merged** by maintainer `gelenmedya` on
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352` = base parent `713e7158` + head
  `5627d0a`; 0 review comments, 0 review submissions, 1 issue comment).
  Maintainer comment 2026-12-28T15:09:04Z confirmed the changes since 0.1.0 and
  that the ZIP matches its hash; the catalog now lists 0.1.1 (experimental) in
  Settings → Add-ons. The pre-merge PR CI run `52219521222` overall failure was
  only the pre-existing upstream `deny` job (build/test jobs passed; PR #7112
  same pattern; exact cargo-deny log requires GitHub sign-in). Fresh 2026-12-29
  check: `main` = `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237
  "RustyTree joins the add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut rule
  (no impact on rustypad); releases API rate-limited (403), latest
  stable/prerelease not re-queried on 2026-12-29. Upstream `main` moves fast;
  always re-fetch and re-verify before relying on these facts. 0.1.1 is
  publicly released (tag `v0.1.1` = `2f5f727` on `main`; local `main` is 3 docs
  commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed;
  public CI run `52206337057` success; release workflow run `52209788540` both
  jobs success; release id `500278352`, published 2026-12-28, 4 assets by
  `github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`).
  Keep `v0.1.0` and `v0.1.1` immutable.

## Fresh-check workflow

1. Fetch actual `main` commit + latest release (GitHub API/raw sources).
2. Compare to last verified commit/date in `docs/UPSTREAM_TRACKING.md`; inspect
   changed files relevant to add-ons/look/CLI/rf-glass/GPUI notes.
3. Check `docs/addons.md` and `addons.json` shape, not just code commits.
4. If network/source is unavailable, say so and keep the previous verified
   date; do not guess.
5. Report: verified commit + date, sources, confirmed changes, impact on
   rustypad, recommendations, risks, uncertainties, required tests.
6. Never modify RustyFiles, contact the maintainer, push, tag or open PRs from
   an agent session.
