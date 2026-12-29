# Upstream tracking — RustyFiles and dependency contracts

This is the compact record of the last **actually verified** upstream state
relevant to rustypad. It is not a full commit history. Update it only after a
real check, keep the date truthful, and record sources. Detailed integration
research lives in `docs/INTEGRATION.md`; compliance status in
`docs/ADDON_COMPLIANCE.md`.

## Fresh check — 2026-12-29 evening (17:54–17:58Z; source/docs/tags; Releases API unavailable)

- **Verified `main`:** `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`
  (2026-12-29T17:16:14Z), 186 commits after the earlier verified `34496a8e...`
  and **554 commits after the local host-patch base**
  `e3a96bd7d25b89a61e3a8f1fc2baf2e6011969d4`. Workspace version
  **`1.3.6-beta.1`**; tags `v1.3.6-beta.1` (`97aa18ae...`, 2026-12-29T16:01:14Z)
  and latest stable tag `v1.3.5` (`f64254b4...`) exist. The GitHub Release
  metadata (published stable/prerelease) was **not** re-queried: the Releases
  API was unavailable/rate-limited this session; whether a `v1.3.6-beta.1`
  release is published is unverified.
- **Docs unchanged vs the earlier `34496a8` check** (byte-identical):
  `docs/addons.md` 10,891 B (sha256 `df6380d9...a837a747`),
  `docs/addons/look.md` 6,290 B, 83 lines (sha256 `a0a55472...e1992b1`),
  `docs/addons/catalogue.md` 6,473 B, 81 lines (sha256 `0fa86d59...fec89e`).
  The earlier 2026-12-29 Start-menu shortcut rule (`name` must be a valid
  file name; no own Start/HyperSearch shortcut) and rules 1–7 remain; the
  `look.json` `language` contract text is unchanged. `rf-i18n` changed only
  relative-time wording; the language set is unchanged (49 = `Tr` + `En` + 47
  locale files; system RTL tags `ar`/`he`/`iw`/`fa` resolve to English,
  explicit codes are opt-in). `addon_look.rs` unchanged (`language` is the
  resolved code written by RustyFiles, never `system`); `addons.rs` `AddonInfo`
  fields unchanged.
- **Catalog `addons.json`:** 145,025 B, sha256
  `3d2464fd...69361e3d`, **34 entries** (three add-ons added, `notchi`
  updated). `rustypad` is still index 23 and **unchanged from 0.1.1**:
  version 0.1.1, experimental, community, author thebefast6239, x64 URL/sha256
  `dafd1863...0a1c6e`/size 6575782, icon + 4 `v0.1.1` screenshots,
  `locales.zh-Hans` present, **no `uninstall` field**. The catalog has **not**
  been updated for 0.1.2.
- **No generic settings/editor API:** `AddonInfo` still has no such fields;
  `has_settings("rustypad") == false`; `docs/addons.md`: "The built-in Settings
  buttons are selected by `has_settings` in the app. There is no catalogue key
  that creates a page." Language remains a global setting + `look.json` +
  `--lang`. `addons_page.rs` `start_program_with` now takes
  `extra: Vec<impl Into<OsString>>`; it still passes `--theme`, `--lang`, extra
  args and `RUSTYFILES_LOOK`.
- **Old-host `uninstall` hazard — no upstream mitigation:** `addons_page.rs`
  `remove()` still runs the `uninstall` argument from the *current catalog
  manifest* for whatever version is installed, with no installed-version
  comparison or allowlist (`git log -S'uninstall' e3a96bd..main` is empty).
  Unpatched hosts with 0.1.0/0.1.1 installed would launch them with
  `--uninstall` if the live catalog entry later adds that field. Only the local
  host patch gates it. **Do not add `uninstall` to the live catalog entry
  without maintainer coordination** (upstream gate or agreed ordering).
- **Host patch:** local `integration/rustyfiles-editor.patch` was rebased to
  `bf12bb79` (commit `64d4a40`); `git apply --check` clean in a temp clone and
  rustfmt parse OK; full host crate compile/tests **not run** (network
  unavailable). Optional/unmerged, not required for 0.1.2. PR assessment:
  `.agent/reports/0.1.2-pr-assessment.md` — no host code PR required for 0.1.2;
  catalog PR is the owner's separate step after a public release.
- **rustypad status:** version 0.1.2 is a **local release candidate** (all
  commits local, not pushed/tagged/published/cataloged). Latest public release
  and catalog listing remain **0.1.1** (tag `v0.1.1` = `2f5f727`, release id
  `500278352`, ZIP 6,575,782 B, SHA-256 `dafd1863...0a1c6e`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9);
  public HTTPS 0.1.1 install/Open/live look/Remove and a real public
  0.1.0 → 0.1.1 update remain unverified. Keep `v0.1.0`/`v0.1.1` immutable.
- **No mandatory adaptation for 0.1.2** from this check: `look.json` v1
  contract unchanged; the language list/contract is already implemented in
  0.1.2; no new add-on metadata requirement affects rustypad.

## Earlier verified state (history)

- **2026-12-29 earlier check:** `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 B, sha256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` 171 lines, 10,612 B, sha256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`
  (Start-menu shortcut rule); earlier `34496a8` was the base of the 49-language
  check; Releases API returned 403.
- **2026-12-28 audit for 0.1.1:** `main` = `fc23e84318373ce685a0fcde589f24454ef63ece`
  ("rustyfiles 1.3.5-beta.3"), 15 commits since `b7be8850` with zero net `.rs`
  changes; `docs/addons.md` unchanged since `52ab3c6c` (169 lines); `addons.json`
  byte-identical to baseline (91,383 B, 25 entries, last `dockplay`, then still
  0.1.0); follow-up at 03:09:52Z found `main` unchanged; workspace
  `1.3.5-beta.3`, `rf-gpui` pin `99997d0a...` unchanged, `rf-glass` source
  unchanged. Reports: ignored `.agent/reports/upstream-audit-0.1.1.md`,
  `upstream-audit-0.1.1-public.md`.
- **2026-12-27 history:** full audit `fc08c41` (optional `locales` added to
  `docs/addons.md`); checks at 21:25–21:33/21:48–21:51 UTC (`b7be8850`, 25
  entries, last `dockplay`); catalog test clones `f93bce69`/`c34d2e7c`;
  earlier checkpoints `9a116695`, `11c2033d`, `f7e915ac` (PR #7018 head),
  `c4f5c954` (merge), `471d0a4c` (formatting), `64eaca6e`, `b7be8850`.
  PR [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad
  to the add-on catalog") merged 2026-12-27T21:05:44Z (merge `c4f5c954`; head
  `f7e915ac`; only `addons.json` +27/-0; 3 issue comments, 0 reviews, no
  follow-up; maintainer commit `471d0a4c` reformatted whitespace/apostrophes
  only). Maintainer requests for the next version: resolve symlinks and use
  `ReplaceFileW` (addressed in 0.1.1), update the existing entry in place with
  new VirusTotal link (PR #7111). Earlier audits: `fc08c41` and 2026-12-28.
- **Catalog tests (0.1.1, 2026-12-28, passed):** in `.agent/upstream-rustyfiles`
  at `fc23e843` with `dist/addons.patch` applied via
  `git -c core.autocrlf=false apply` (only `M addons.json`, 91,383 B, sha256
  `A8D7EE08...3A054`): `cargo test -p rf-app --lib addons_page --locked`
  13 passed / 0 failed / 0 ignored (2907 filtered); `who_made_an_addon
  --locked` 1 passed / 0 failed / 0 ignored (2919 filtered); evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md`. Generic catalog checks
  only, not rustypad-specific URL/SHA assertions.

## Picker / COM dialog source facts (2026-12-27/28; not an add-on API)

- RustyFiles' picker is a per-user (HKCU) COM `InprocServer32` hook for
  `FileOpenDialog` and `FileSaveDialog`; on `Show` the DLL bypasses to the real
  Windows dialog when `RUSTYFILES_WINDOWS_DIALOG` is truthy or
  `RUSTYFILES_DIALOG_OFF` is set, for built-in/user-listed apps, or when the
  app uses its own dialog controls; otherwise it spawns `rustyfiles.exe --pick
  <pipe>` with the caller's environment, falling back to the real Windows
  dialog on failure/timeout. `--pick` uses `<RUSTYFILES_CONFIG_DIR>\dialog-windows-apps.txt`
  when set and otherwise the per-user list; single-instance names include
  `RUSTYFILES_INSTANCE` and a hash of lowercased `RUSTYFILES_CONFIG_DIR`
  (portable data dir otherwise); `RUSTYFILES_MULTI_INSTANCE` disables
  forwarding.
- Environment: a normal RustyFiles launch from the add-on card passes only
  `--theme`, `--lang`, `RUSTYFILES_LOOK`; it does not set the three isolation
  variables for child add-ons. rustypad **does not modify its environment**
  (the earlier `use_default_picker_session` clearing was removed); the picker
  stays in the launching instance/config group. Verified live 2026-12-28 in an
  isolated env group.
- rustypad 0.1.0 used legacy `comdlg32` dialogs (not intercepted). 0.1.1+ uses
  COM `IFileOpenDialog`/`IFileSaveDialog` and reports failures through
  `FileDialogError` → localized modal error; live matrix in
  `docs/PROJECT_STATUS.md` and `docs/INTEGRATION.md` §3.1. Not a documented
  add-on API.

## Add-on settings and text-editor integration (audit 2026-12-28, re-checked 2026-12-29)

- **No generic add-on settings/actions/editor registration exists in the
  public add-on contract.** `AddonInfo` fields: `id`, `name`, `version`,
  `license`, `source`, `files`, `extension`, `experimental`, `by`, `author`,
  `icon`, `summary`, `description`, `usage`, `locales`, `screenshots`,
  `uninstall`. Settings UI is hardcoded for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`);
  `has_settings("rustypad") == false`. Community add-ons get generic row
  actions only. Do **not** claim "RustyFiles → Add-ons → rustypad → Settings"
  exists.
- Existing editor configuration: `Settings.text_editor_path` in
  `%APPDATA%\rustyfiles\settings.toml`; UI Settings → System → Tools → Text
  editor (F4) with Automatic/Browse; empty means `notepad.exe`. `EditFiles`
  calls `workspace::edit_in_text_editor(paths, text_editor_path)`: Notepad gets
  one process per file (max 20); other programs get all paths in one process,
  cwd = first file's folder, **no** `--theme`/`--lang`/`RUSTYFILES_LOOK`; spawn
  failure only `log::warn!`. File types rules (`OpenRule`, raw paths) separate;
  RustyFiles never changes Windows associations. The owner's current editor
  setting (Zed) must not be silently replaced.
- Desired UX: (A) official add-on integration — **false**; (B) existing editor
  configuration — **partial manual workaround only** (installed copies via the
  `current` junction; multi-select F4 opens only the first file on unpatched
  hosts; no theme/lang args); (C) upstream enhancement required for a real
  "Use rustypad as the default text editor" page/toggle (proposal recorded in
  `docs/INTEGRATION.md` §3.2). **Not implemented in 0.1.1 or 0.1.2**; the
  optional local host patch is separate, unmerged and not gated.

## Pins used by rustypad (verified in Cargo.toml / Cargo.lock, 2026-12-29)

- Rust toolchain `1.100.0` (`rust-toolchain.toml`), edition 2024, target
  `x86_64-pc-windows-msvc`.
- `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "=1.1.0"`
  from crates.io; `rf-glass` git dependency on
  `https://github.com/gelenmedya/rustyfiles` rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (never float to `main`).
- `windows = "0.62"` (`0.62.2` in lock); features now include
  `Win32_Foundation`, `Win32_Globalization`, `Win32_Graphics_Dwm`,
  `Win32_Security` + `Win32_Security_Authorization`,
  `Win32_System_Com`, `Win32_System_Registry`, `Win32_Storage_FileSystem`,
  `Win32_System_Threading`, `Win32_System_Time`,
  `Win32_UI_Shell` + `Win32_UI_Shell_Common`,
  `Win32_UI_WindowsAndMessaging`; `Win32_UI_Controls_Dialogs` removed in 0.1.1.
- `winreg = "0.56"` (`transactions` feature) added in the 0.1.2 development
  line for opt-in per-user `.txt` registration/cleanup; `raw-window-handle 0.6`.
  **No new heavy/network crates**; 0.1.2 locales are plain embedded JSON.
- Vendored `vendor/gpui_renderer_d3d11` 0.3.0 (Apache-2.0) with one-line
  `CreateTargetForHwnd(hwnd, true)` change.
- `cargo-audit` pinned **0.23.0**. `cargo audit` (2026-12-29): exit 0, 0
  vulnerabilities; two allowed unmaintained transitive warnings `paste 1.0.15`
  (RUSTSEC-2024-0436) and `ttf-parser 0.25.1` (RUSTSEC-2026-0192).
- Root `rustypad` version in `Cargo.toml`/`Cargo.lock`/Windows resource is
  **0.1.2** (local candidate); `Cargo.lock` diff from `v0.1.1` includes the
  `winreg`/new windows features in the development line and the root version
  bump. Third-party pins should be re-checked before any public release.

## Relevant upstream changes since the pinned baseline

| Area | Verified change | Impact on rustypad | Action |
| --- | --- | --- | --- |
| `docs/addons.md` / `look.md` / `catalogue.md` | Byte-identical to `34496a8` at `bf12bb79` (2026-12-29): `addons.md` 10,891 B, `look.md` 6,290 B, `catalogue.md` 6,473 B. Earlier 2026-12-29 change added the Start-menu shortcut rule (`name` valid file name; no own Start/HyperSearch shortcut) | No impact on rustypad (`name` = `rustypad`; app creates no shortcuts) | None |
| `addons.json` | At `bf12bb79` (2026-12-29): 145,025 B, sha256 `3d2464fd...69361e3d`, 34 entries, `rustypad` index 23 still 0.1.1 with `locales.zh-Hans`, no `uninstall` | Catalog lists 0.1.1; 0.1.2 not listed | Replace entry in place only after release + uninstall coordination; never append |
| `addons.rs` / `addons_page.rs` / settings | No generic settings/editor contract; `has_settings("rustypad") == false`; Remove runs the live catalog `uninstall` with no version gate | Host patch remains optional; old-host `uninstall` hazard blocks adding the field without maintainer agreement | Coordinate before catalog update with `uninstall` |
| `rf-i18n` / `addon_look.rs` | 2026-12-29: `rf-i18n` relative-time wording only; 49 languages unchanged; `addon_look.rs` unchanged (`language` = resolved code, never `system`) | 0.1.2 implements all 49 languages + look live language | None |
| `rf-glass` | Source unchanged (pin stays `d8a815d`); earlier `engine.rs` +63/-7 since `11c2033` (Windows 10/Dock internals) | None | Do not bump blindly |
| Workspace `Cargo.toml` | `1.3.6-beta.1` (2026-12-29); tags `v1.3.6-beta.1` and `v1.3.5`; `rf-gpui` pin `99997d0a...` validated earlier | None; rustypad stays on crates.io GPUI 0.3.0 + gpui-component 1.1.0 + vendor patch | Revisit only on a GPUI update |
| Releases | Not re-queried on 2026-12-29 evening (Releases API unavailable); last verified values: stable `v1.3.4` (tag), `v1.3.5` tag exists; earlier `v1.3.5-beta.3` release 2026-12-27T22:32:57Z | None | Re-check in the next audit |

## Known compatibility notes and limitations

- Distinguish latest `main` (`bf12bb79` at the last check; upstream moves
  fast — 186 commits in ~2 h earlier on 2026-12-29), latest stable/prerelease
  (unverified from the 17:54Z check), installed copy, tested copy and pinned
  dependency (`rf-glass` `d8a815d`).
- rustypad `v0.1.0` and `v0.1.1` are public releases from the clean-history
  repo (tags `v0.1.0` = `31ceda6`, `v0.1.1` = `2f5f727`); both are listed in
  the catalog as experimental (PR #7018 merged 2026-12-27; PR #7111 merged
  2026-12-28; catalog now lists 0.1.1 at index 23 of 34). `v0.1.1` release:
  id `500278352`, ZIP 6,575,782 B, SHA-256 `dafd1863...0a1c6e`; public CI run
  `52206337057` success; release workflow run `52209788540` both jobs success.
  Public HTTPS 0.1.1 install/Open/live look/Remove and a real public 0.1.0 →
  0.1.1 update remain unverified.
- rustypad **0.1.2** is a local release candidate (version 0.1.2; final code
  HEAD `73584a0`; target host patch base `bf12bb79`; local package 7,120,196 B,
  SHA-256 `bd59802a...65f10ce`, **local-only**). Not pushed/tagged/published/
  cataloged. Local checks (2026-12-29): `check.bat` exit 0; `cargo test
  --locked` reports 480 passed (355 lib + 17 encodings + 41 file_io + 10
  language + 10 recent + 16 recovery + 7 session + 8 settings + 11 startup + 5
  theme_contrast), 11 file-symlink bodies skipped locally (Windows error 1314,
  469 executed; public CI not yet run for 0.1.2). **Final QA on the 0.1.2
  build (HEAD `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects** — final E2E tabs 11/11, recovery 11/11, UI 25/25
  (`E2E_UI_OK`, no flakes/retries); de-DE discard recheck 9/9 (125% fits,
  fr-FR `Supprimer` spot-check PASS); startup/Open error real GUI checks 28/28
  (single missing path Enter/Escape/OK/WM_CLOSE/X; multi-path both orders,
  valid tab clean, one localized error, modal WM_CLOSE ignored, dismiss keeps
  doc editable, Don't Save exits 0 original unchanged; RU quick pass; native
  File→Open dialog failure not automated); keyboard/a11y and 49-language GUI
  QA passed earlier; curated 18 owner screenshots staged in local
  `dist\screenshots-0.1.2\` (tracked `docs/screenshots/` remain 0.1.1 until
  approved). Host patch rebased (`64d4a40`), apply check + rustfmt OK, full
  host compile/tests not run. `--uninstall` isolated exit 0 without touching
  real HKCU; real registry registration/removal not live-verified. Catalog
  `uninstall` field requires maintainer coordination first (no upstream gate
  at `bf12bb79`).
- Windows DPI 125/150%, physical Cyrillic/IME, screen-reader speech, forced
  GPU failure/old Windows fallback, full interactive `test-addon-lifecycle.bat`
  and ARM64 remain manual/unverified; no code signing; no generic add-on
  settings/editor page exists.

## Sources checked

- 2026-12-29 evening (17:54–17:58Z) fresh `upstream-guardian` check at
  `bf12bb79`: raw `main` source/docs/tags, `docs/addons.md`,
  `docs/addons/look.md`, `docs/addons/catalogue.md`, `addons.json`,
  `crates/rf-app/src/addons_page.rs` (`start_program_with` OsString args),
  `crates/rf-app/src/addon_look.rs`, `crates/rf-app/src/addons.rs`, `rf-i18n`
  language list; Releases API unavailable. Summarised in
  `.agent/reports/0.1.2-pr-assessment.md` and `docs/PROJECT_STATUS.md`.
- 2026-12-29 earlier check (`fecd741a`, snapshots in ignored
  `.agent/upstream/addons-after-merge.json`,
  `.agent/upstream/addons-md-after-merge.md`) and 2026-12-28 audit plus
  follow-up (`fc23e843`; `.agent/reports/upstream-audit-0.1.1.md`,
  `upstream-audit-0.1.1-public.md`; snapshots `.agent/upstream/addons.json`,
  `.agent/upstream/addons.md`).
- 2026-12-28 catalog tests: `.agent/upstream-rustyfiles` clone at `fc23e843`
  + `dist/addons.patch`; `.agent/reports/upstream-catalog-tests-0.1.1.md` and
  logs.
- Earlier source audits: `fc08c41`, `b7be8850`, `f93bce69`, `c34d2e7c`,
  `d8a815d` (pinned `rf-glass`) and PR #7018/#7111 discussions; picker
  research `crates/rf-dialog`, `picker.rs`, `dialog_reg.rs`; RustyNotes
  `nilcasane/rustynotes` `73d54b10…` (environment clearing behavior).
- Local repository: `Cargo.toml`/`Cargo.lock`, `src/`, `tests/`,
  `scripts/prepare-addon-entry.ps1`, `integration/rustyfiles-editor.patch`,
  local package manifest, `vendor/gpui_renderer_d3d11/`.

## Update procedure

When performing a real fresh check: fetch the actual `main` commit and latest
release, compare to the commit/date above, inspect changed add-on/look/CLI/
`rf-glass`/GPUI-direction files, record verified changes/impact/risks here and
in `docs/INTEGRATION.md`/`docs/ADDON_COMPLIANCE.md` as needed, and update the
checked date only when the check actually ran. If the network is unavailable,
say so and keep the previous verified date/state.
