# Upstream tracking — RustyFiles and dependency contracts

This is the compact record of the last **actually verified** upstream state
relevant to rustypad. It is not a full commit history. Update it only after a
real check, keep the date truthful, and record sources. Detailed integration
research lives in `docs/INTEGRATION.md`; compliance status in
`docs/ADDON_COMPLIANCE.md`.

## Editor integration check — 2026-12-29

Host patch base: `e3a96bd7d25b89a61e3a8f1fc2baf2e6011969d4` (31 catalog
entries, rustypad 0.1.1). Cross-check at `ea2ab814`: same shortcut policy
and no generic add-on editor/settings API. Installed nightly `a6a400d`
and stable 1.3.5 (`f64254b4`) predate `d8afc6f8` (PR #7238), which extends
Start shortcuts to all openable add-ons. `rf-win/src/apps.rs` also reads
Start links missing from AppsFolder when Explorer is absent. See
[editor integration](INTEGRATION.md#editor-integration-unreleased) and the
[host patch](../integration/). No change to the pinned `rf-glass` revision.

## Earlier post-merge check

- **Checked on:** **2026-12-29** (fresh post-merge check; snapshots in
  ignored `.agent/upstream/addons-after-merge.json` and
  `.agent/upstream/addons-md-after-merge.md`). Verified `main` =
  **`fecd741a94603deda796feb9a04ae74f13cfcd16`** (2026-12-29T01:14:20+03:00,
  "Merge pull request #7237 from gad-ass: RustyTree joins the add-on list").
  `addons.json`: **107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries**, `rustypad` still 24th (0-based index 23), last entry `rustytree`;
  the `rustypad` entry is exactly equal to `dist/addons-entry.json` (version
  0.1.1, `experimental: true`, `by: community`, `author: thebefast6239`, x64
  URL/SHA-256 `dafd1863...0a1c6e`/size 6575782, icon and 4 `v0.1.1`
  screenshots). `docs/addons.md` changed since the 2026-12-28 audit: now **171
  lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`**; one
  added rule: RustyFiles puts a shortcut named after the entry's `name` in the
  Start menu (the user can turn it off), so `name` must be a valid file name
  and add-ons must not create their own Start/HyperSearch shortcut. **No
  impact on rustypad** (`name` is `rustypad`; the app creates no shortcut).
  Releases API returned **403 (rate limit)** on this check, so latest stable/
  prerelease were **not re-queried on 2026-12-29** (previous verified values
  below).
- **Earlier checks (2026-12-28):** fresh audit by `upstream-guardian` for
  rustypad v0.1.1 (`.agent/reports/upstream-audit-0.1.1.md`); follow-up at
  2026-12-28T03:09:52Z (`.agent/reports/upstream-audit-0.1.1-public.md`,
  snapshots `.agent/upstream/addons.json`, `.agent/upstream/addons.md`) found
  `main` unchanged at `fc23e843...`, `docs/addons.md`/`addons.json`
  byte-identical (25 entries, last `dockplay`), no add-on contract/`look.json`
  change and no mandatory adaptation for 0.1.1.
- **Repository:** <https://github.com/gelenmedya/rustyfiles> (`main`).
- **Previous verified `main` (2026-12-28):**
  `fc23e84318373ce685a0fcde589f24454ef63ece`
  (2026-12-27T22:10:11Z, "rustyfiles 1.3.5-beta.3"). Previous baseline
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z).
  **15 commits** since the baseline with **zero net `.rs` changes**:
  translations (47 languages, `ru`/`zh`/`ko` updates), a macOS Cyberduck drop
  fix, the version bump `1.3.5-beta.2` → `1.3.5-beta.3`, and the merge of
  `main` into the release branch.
- **Releases (not re-queried on 2026-12-29 due to Releases API 403):** previous
  verified values: latest stable **`v1.3.4`** (published 2026-12-24T18:21:28Z);
  latest prerelease **`v1.3.5-beta.3`** (id `500077607`, published
  2026-12-27T22:32:57Z, tag `fc23e843`). Workspace `Cargo.toml` version
  `1.3.5-beta.3`; GPUI pin `rf-gpui` `99997d0a547bdcf5295c26cd5b29f4f0e21166e0`
  unchanged; `crates/rf-glass` source unchanged.
- **Pinned dependency / audited baseline:** rustypad keeps `rf-glass` at
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (unchanged).
- **Official requirements:** `docs/addons.md` is **no longer unchanged since
  `52ab3c6c`**: at the 2026-12-29 check it is 171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`. One
  rule added (Start-menu shortcut named after `name`: `name` must be a valid
  file name; add-ons must not create their own Start/HyperSearch shortcut).
  Rules 1–7 otherwise unchanged; lines 36–38 require source review + CI ZIP
  SHA-256 + a VirusTotal scan before a new entry/update; an update is a newer
  `version` with new files (~line 155); PR title style example (~line 166):
  "MyAddon in the add-on list is 0.2.0". Launches pass
  `--theme <...> --lang <...>` + `RUSTYFILES_LOOK` only.
- **Catalog:** `addons.json` at `fecd741a` (2026-12-29): **107,547 bytes,
  SHA-256 `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`,
  29 entries**, `rustypad` 24th (0-based index 23, **version 0.1.1**, MIT,
  community, `experimental: true`, SHA-256 `dafd1863...0a1c6e`, size 6575782,
  no `uninstall`, no `locales`), last `rustytree`; the `rustypad` entry is
  exactly `dist/addons-entry.json`. Earlier at `fc23e843` (2026-12-28,
  pre-merge): 91,383 bytes, SHA-256
  `8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
  entries, `rustypad` 24th with version 0.1.0, last `dockplay`.
- **Catalog PR #7111:** <https://github.com/gelenmedya/rustyfiles/pull/7111>
  ("rustypad in the add-on list is 0.1.1") opened 2026-12-28T03:48:11Z, head
  branch `thebefast6239:update-rustypad-0.1.1` at
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`, base `main` `fc23e843`, only
  `addons.json` (+9/-9); **merged** by maintainer `gelenmedya` on
  **2026-12-28T15:08:44Z**, merge commit
  `9af801044d017ae152193ebc77310580fc39a352` (base parent `713e7158` + head
  `5627d0a`; merge changed only `addons.json`, +9/-9; 0 review comments, 0
  review submissions, 1 issue comment). Maintainer comment 2026-12-28T15:09:04Z:
  "Merged, thank you. I read the changes since 0.1.0 and the zip matches the
  hash. It's in Settings > Add-ons now." The pre-merge PR CI run `52219521222`
  had failed overall only from the pre-existing upstream `deny` job
  (`check-linux`, `build-arm64`, `check-linux-app`, `test`, `build` succeeded;
  unrelated PR #7112 same pattern; exact cargo-deny log requires GitHub
  sign-in). Rustypad 0.1.1 (experimental) is now live in Settings → Add-ons.
- **Contract result:** no `look.json` change; new `docs/addons.md` Start-menu
  shortcut rule has **no impact** on rustypad; **no mandatory adaptation**
  for rustypad 0.1.1.
- **Earlier verified `main` checkpoints (history):**
  `9a116695`, `11c2033d`, `fc08c41c` (2026-12-27 full audit),
  `f93bce69c`/`c34d2e7c` (catalog tests), `f7e915ac` (PR #7018 head),
  `c4f5c954` (merge), `471d0a4c` (formatting), `64eaca6e`, `b7be8850`,
  `fc23e843` (2026-12-28), `713e7158`/`5627d0a`/`9af80104` (PR #7111).
- **Installed RustyFiles observed:** isolated test copy used for verification
  `1.3.5-nightly.20261225.g71619f2`; installed main copy later observed as
  `1.3.5-nightly.20261227.ga6a400d` (main RustyFiles settings were never
  modified by rustypad work).
- **Look contract version:** `look.json` layout `version: 1` unchanged.

## PR #7018 complete discussion (historical 0.1.0 listing)

- PR <https://github.com/gelenmedya/rustyfiles/pull/7018> ("Add rustypad to the
  add-on catalog", author `thebefast6239`, head `f7e915ac`, base `4955ea3e`,
  only `addons.json`, +27/-0) merged by maintainer `gelenmedya` on
  **2026-12-27T21:05:44Z**, merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`. Formatting commit
  `471d0a4c523c4435491bff1a769a6c700aa6c0f5` (whitespace 6→2 spaces, `\u0027`
  → `'`; parsed JSON/key order unchanged). Timeline: 3 issue comments, 0
  reviews, 0 review comments, no follow-up after the merge; no other rustypad
  PR/issue.
- Maintainer feedback (verified in the full discussion):
  - Source at `v0.1.0` clean (disk writes/deletes, recovery, CLI, release
    workflow, vendored renderer one-line difference); ZIP SHA-256 matches
    GitHub's. VirusTotal link required for a new ZIP.
  - For the next version: **resolve symbolic links first** and use
    **`ReplaceFileW` for existing files** so links and hand-set permissions
    survive; add regression tests. The owner committed to this.
  - Next catalog update: change **version, URL, SHA-256 and size in the
    existing entry** and put the **new VirusTotal link** in the pull request.
    New community add-ons are marked experimental.
- 0.1.1 status of these requests: COM dialogs + picker and save safety
  (`resolve_target`/`ReplaceFileW` with tests) were implemented and **released
  in 0.1.1** (tag `v0.1.1` = `2f5f727`, public release 2026-12-28; ZIP
  6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`). The updated `rustypad` entry
  and minimal patch were generated from the real release by the fixed
  `scripts/prepare-addon-entry.ps1` (live run exit 0), the owner supplied a new
  VirusTotal link for the 0.1.1 ZIP (hash path matches the published ZIP), and
  upstream catalog tests with the updated entry **passed** on 2026-12-28
  (`.agent/upstream-rustyfiles` at `fc23e843` with `dist/addons.patch` applied:
  `addons_page` 13 passed / 0 failed / 0 ignored, 2907 filtered out;
  `who_made_an_addon` 1 passed / 0 failed / 0 ignored, 2919 filtered out;
  evidence `.agent/reports/upstream-catalog-tests-0.1.1.md`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (title `rustypad
  in the add-on list is 0.1.1`; opened 2026-12-28T03:48:11Z; head
  `thebefast6239:update-rustypad-0.1.1` at
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; base `main` `fc23e843`; only
  `addons.json`, +9/-9) was **merged** by maintainer `gelenmedya` on
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; 0 review comments, 0 review
  submissions, 1 issue comment). Maintainer comment 2026-12-28T15:09:04Z
  confirmed reading the changes since 0.1.0 and that the ZIP matches its hash;
  the catalog now lists rustypad **0.1.1** (experimental). Pre-merge PR CI run
  `52219521222` had failed overall only from the pre-existing upstream `deny`
  job (build/test jobs passed; unrelated PR #7112 same pattern). Public HTTPS
  0.1.1 install/live look/Remove and a real public 0.1.0 → 0.1.1 update are not
  verified yet. Local package values are never catalog values.

## Add-on settings and text-editor integration (audit 2026-12-28, source `fc23e843`)

- **No generic add-on settings/actions/editor registration exists in the
  public add-on contract.** `AddonInfo`
  (`crates/rf-app/src/addons.rs:28-78`) has only `id`, `name`, `version`,
  `license`, `source`, `files`, `extension`, `experimental`, `by`, `author`,
  `icon`, `summary`, `description`, `usage`, `locales`, `screenshots`,
  `uninstall`. There are no settings/actions/editor/hooks fields.
- Settings UI is hardcoded by add-on id for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`) in
  `addons_page.rs` (`PAGES`, `has_settings`, `addon_settings`),
  `settings_nav.rs` (`Sub`/`SUBS`), `settings_spec.rs` (`Page`/`addresses`) and
  `settings_view.rs` (`SOURCES`). `has_settings("rustypad") == false`: there is
  **no** Settings button/page for rustypad. Community add-ons get generic row
  actions only (Install/Update/Open/Check/Remove etc.). Quick Share's separate
  `integration/*.patch` (settings page/context) needs upstream RustyFiles
  changes and is not upstream; inalterm's selector (PR #2969, merged
  2026-12-15) is a first-party hardcoded precedent. Do **not** claim
  "RustyFiles → Add-ons → rustypad → Settings" exists or is implemented.
- **Existing editor configuration:** `Settings.text_editor_path` in
  `%APPDATA%\rustyfiles\settings.toml` (default empty); UI
  **Settings → System → Tools → Text editor (F4)** with choices + Browse
  (`*.exe;*.cmd;*.bat`) + Automatic. Empty means `notepad.exe`. `EditFiles`
  (F4/toolbar/command palette) calls
  `workspace::edit_in_text_editor(paths, text_editor_path)`: `notepad.exe` gets
  one process per file (max 20); any other program gets **all selected paths in
  one process**, cwd = first file's folder, **no** `--theme`/`--lang`/
  `RUSTYFILES_LOOK`; spawn failure only `log::warn!` (no UI, no fallback). Also
  used by "Edit settings file". File-types rules (`OpenRule`, raw program paths)
  are separate; RustyFiles never changes Windows associations. The owner
  currently has Zed configured — rustypad/agents must not silently replace it.
- **Desired UX evaluation:**
  - A (official add-on integration contract) — **false**; none exists.
  - B (existing editor configuration) — **partial manual workaround only**: the
    user can explicitly choose Settings → System → Tools → Text editor (F4) →
    Browse to `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe`
    for installed RustyFiles copies. The `current` junction is created only for
    installed copies (not portable/`RUSTYFILES_CONFIG_DIR` copies); a versioned
    path breaks after updates. Multi-select F4 opens only the first file
    (rustypad accepts one path; extra positional args ignored). No theme/lang
    args, but rustypad's standalone look lookup works in the standard add-on
    layout (`..\..\look.json`). Optional File types rule for `.txt` also stores
    a raw path.
  - C (upstream enhancement required) — **true** for an "Add-ons → rustypad →
    Settings → Use rustypad as the default text editor" page/toggle. Missing
    host capabilities: (1) hardcoded or generic add-on settings page/toggle;
    (2) add-on-aware editor selection/launch (`edit_in_text_editor`) with stable
    add-on resolution via `addons::program("rustypad")` (not a versioned path),
    per-file launch for single-document rustypad, theme/lang/look values;
    (3) cleanup on Remove (`addons_page::remove` clears inalterm/hyperdrive
    settings; it must clear the editor selection); (4) optionally add-on-token
    resolution in `open_rules`. Recorded as a separate upstream proposal only;
    **not implemented in 0.1.1, no maintainer contact or PR**.

## Picker / COM dialog source facts (2026-12-27/28; not an add-on API)

- RustyFiles' picker is a per-user (HKCU) COM `InprocServer32` hook for
  `FileOpenDialog` `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` → stable copy
  `%LOCALAPPDATA%\rustyfiles-dialog\rustyfiles_dialog.dll` + sidecar
  `rustyfiles-exe.txt`; per-user only, not admin/32-bit. On `Show`, the DLL
  bypasses to the real Windows dialog when `RUSTYFILES_WINDOWS_DIALOG` is truthy
  (`1/true/yes/on`) or `RUSTYFILES_DIALOG_OFF` is set (any value), for built-in/
  user-listed apps, or when the app uses its own dialog controls; otherwise it
  spawns `rustyfiles.exe --pick <pipe>` with the caller's environment, falling
  back to the real Windows dialog on failure/timeout. `proto::windows_apps_path()`
  uses `<RUSTYFILES_CONFIG_DIR>\dialog-windows-apps.txt` when set, else
  `%LOCALAPPDATA%\rustyfiles\dialog-windows-apps.txt`.
- `--pick` process: single-instance names include `RUSTYFILES_INSTANCE` and a
  hash of lowercased `RUSTYFILES_CONFIG_DIR` (or portable data dir);
  `RUSTYFILES_MULTI_INSTANCE` disables forwarding; otherwise `--pick` forwards
  to a running primary in the same instance group or becomes a picker-only
  window. The picker reads/writes `settings.toml` in that config dir.
- **Environment decision:** a normal RustyFiles launch from the add-on card
  passes only `--theme`, `--lang`, `RUSTYFILES_LOOK`; it does **not** set the
  three isolation variables for child add-ons. The earlier
  `use_default_picker_session` clearing of `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_INSTANCE` and `RUSTYFILES_MULTI_INSTANCE` (copied from RustyNotes
  test workarounds) was removed: it was a no-op in normal use and broke
  legitimate env-isolated instances (picker escaped to the default profile).
  rustypad now **does not modify its environment**; the picker stays in the
  launching instance/config group (in an isolated config with `--pick` and no
  running instance in that group, a picker-only RustyFiles process starts using
  that isolated config). `RUSTYFILES_LOOK` is read normally and untouched.
  Verified live 2026-12-28 in an isolated env group.
- rustypad 0.1.0 used legacy `comdlg32` dialogs (not intercepted). 0.1.1
  uses COM `IFileOpenDialog`/`IFileSaveDialog` and reports failures through
  `FileDialogError` → localized modal error; live matrix recorded in
  `docs/INTEGRATION.md` §3.1 and `docs/PROJECT_STATUS.md`.
- Open upstream PRs #7013/#6991/#7010 (steering the standard Windows dialog's
  folder) are not merged and are not add-on APIs.

## Relevant upstream changes since the pinned baseline

| Area | Verified change | Impact on rustypad | Action |
| --- | --- | --- | --- |
| `docs/addons.md` | `52ab3c6c` (2026-12-27) added optional `locales`; at 2026-12-29 (171 lines, 10,612 bytes, sha256 `BBEF4454…47C9CB02`) added a rule: RustyFiles puts a Start-menu shortcut named after the entry's `name` (user can turn off), so `name` must be a valid file name and add-ons must not create their own Start/HyperSearch shortcut. Rules 1–7 otherwise unchanged; VirusTotal lines 36–38; update = newer `version` + new files (~line 155); PR title example (~line 166) | No impact on rustypad (`name` is `rustypad`; the app creates no shortcut); no change required | None; keep the rule in mind for any future add-on metadata |
| `addons.json` | At 2026-12-29 `main` `fecd741a`: 107,547 bytes, sha256 `F4E9AA72…5528548`, 29 entries, `rustypad` index 23 (version 0.1.1, experimental true, entry equal to `dist/addons-entry.json`), last `rustytree`. At `fc23e843` (2026-12-28): 91,383 bytes, sha256 `8B121961…E944C660`, 25 entries, still listed 0.1.0, last `dockplay` | Catalog now lists 0.1.1; future updates must replace the existing entry, not append | PR #7111 was merged 2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9) after the fixed `prepare-addon-entry.ps1` live run exit 0; catalog lists 0.1.1 |
| `addons.rs` / `addons_page.rs` / settings | No generic add-on settings/actions/editor contract; settings hardcoded for 5 first-party add-ons; `has_settings("rustypad") == false`; `text_editor_path` / `edit_in_text_editor` behavior unchanged | No Settings page or default-editor integration can be added from the add-on alone; manual workaround documented | Upstream enhancement needed; no unofficial hack |
| `crates/rf-dialog`, `dialog_reg.rs`, `picker.rs` | Per-user COM hook for `IFileOpenDialog`/`IFileSaveDialog` → `rustyfiles.exe --pick`; bypass env vars; env inherited by picker | Not an add-on API; intercepts rustypad 0.1.1 COM dialogs; rustypad must not clear env vars | Keep documented as unofficial; no new dependencies |
| `crates/rf-glass` | Source unchanged at `fc23e843`; earlier `engine.rs` +63/-7 since `11c2033` (Windows 10/Dock internals, no public API change) | None; pin stays `d8a815d` | Do not bump blindly |
| Workspace `Cargo.toml` | `1.3.5-beta.3`; `rf-gpui` pin `99997d0a…` unchanged | None; rustypad stays on crates.io GPUI 0.3.0 + gpui-component 1.1.0 + vendor patch | Revisit only on a GPUI update |
| Releases | Not re-queried on 2026-12-29 (Releases API returned 403 rate limit); previous verified: stable `v1.3.4` (2026-12-24); prerelease `v1.3.5-beta.3` (2026-12-27T22:32:57Z) | None | Re-check in the next audit |

## Pins used by rustypad (verified in Cargo.toml / Cargo.lock, 2026-12-28)

- Rust toolchain `1.100.0` (`rust-toolchain.toml`), edition 2024, target
  `x86_64-pc-windows-msvc`.
- `gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "=1.1.0"`
  from crates.io.
- `rf-glass`: git dependency on `https://github.com/gelenmedya/rustyfiles` rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (Cargo.lock version reports
  `1.3.5-beta.2`). Never float to `main`.
- `windows = "0.62"` (`windows 0.62.2` in lock); features now include
  `Win32_Storage_FileSystem`, `Win32_UI_Shell` + `Win32_UI_Shell_Common`,
  `Win32_Security` + `Win32_Security_Authorization`; `Win32_UI_Controls_Dialogs`
  removed in 0.1.1. Third-party `Cargo.lock` pins unchanged by 0.1.1 (root
  `rustypad` is 0.1.1).
- Vendored `vendor/gpui_renderer_d3d11` 0.3.0 (Apache-2.0) with one-line
  `CreateTargetForHwnd(hwnd, true)` change; see its `README.md` and
  `THIRD_PARTY_NOTICES.md`.
- `cargo-audit` pinned **0.23.0** (CI workflows, scripts).
- `cargo audit` (2026-12-28, 0.1.1 release): exit 0, 0 vulnerabilities; two
  allowed unmaintained transitive warnings with no fixed upgrades:
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192). The 0.1.0 → 0.1.1 `Cargo.lock` diff is only the root
  `rustypad` version line.

## Known compatibility notes and limitations

- Upstream `main` is not assumed compatible with the installed/tested
  RustyFiles or rustypad's pin; distinguish latest `main` (`fecd741a` on
  2026-12-29; previously `fc23e843`), latest stable/prerelease (not re-queried
  on 2026-12-29 due to Releases API 403; previously `v1.3.4` /
  `v1.3.5-beta.3`), installed copy, tested copy and pinned dependency.
- rustypad `v0.1.0` is published from the clean-history public repository and
  was listed in upstream `addons.json` as experimental (PR #7018 merged
  2026-12-27T21:05:44Z; 24th of 25 entries at `fc23e843`, last `dockplay`).
  `v0.1.1` is published (tag `v0.1.1` = `2f5f727` on `main`; local `main` is 3
  docs commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not
  pushed; public CI run `52206337057` success; release workflow run `52209788540`
  both jobs success; release id `500278352`, "rustypad 0.1.1", published
  2026-12-28T02:55:24Z, 4 assets by `github-actions[bot]`; ZIP 6,575,782 bytes,
  SHA-256 `dafd1863...0a1c6e`) and is now listed in the catalog (PR #7111
  merged 2026-12-28T15:08:44Z, merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; catalog now lists 0.1.1 as
  experimental; fresh 2026-12-29 `addons.json` 107,547 bytes, 29 entries,
  `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`).
  Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
  BLOCKER/HIGH), round 2 on the full candidate **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit.
- For the 0.1.1 catalog update: replace the existing entry in place (done:
  `dist\addons-entry.json`, `dist\addons.json.new`, `dist\addons.patch`,
  `dist\addons.json` generated from the real release by the fixed script,
  25 entries, `rustypad` index 23, only that entry differs), include the new
  VirusTotal link in the PR
  (<https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>;
  owner-supplied, hash matches the published ZIP; agents cannot inspect the JS
  results page), title it `rustypad in the add-on list is 0.1.1`, rerun `cargo
  test -p rf-app --lib addons_page --locked` (+ `who_made_an_addon`) — **done
  and passed** in `.agent/upstream-rustyfiles` at `fc23e843` with
  `dist/addons.patch` applied via `git -c core.autocrlf=false apply` (working
  tree only `M addons.json`, 91,383 bytes, SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`,
  byte-identical to `dist/addons.json.new`): `addons_page` **13 passed, 0
  failed, 0 ignored** (2907 filtered out); `who_made_an_addon` **1 passed, 0
  failed, 0 ignored** (2919 filtered out); warnings pre-existing upstream
  only; evidence `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log` — and
  verify a real public 0.1.0 → 0.1.1 update in an isolated stand (not done;
  local simulations only). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9; 0
  review comments, 0 review submissions, 1 issue comment) and the catalog now
  lists 0.1.1 (experimental); maintainer comment 2026-12-28T15:09:04Z
  confirmed reading the changes since 0.1.0 and that the ZIP matches its hash.
  Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut
  rule (no impact on rustypad); Releases API returned 403 rate limit, so latest
  stable/prerelease were not re-queried on 2026-12-29. Repository has no code
  signing and no ARM64 package claim.
- 0.1.1 verification status: local `check.bat` passed; `cargo test --locked`
  reports **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6
  `startup`; `--nocapture` prints **11 `SKIP ... Windows error 1314`** lines,
  so **127 tests actually executed** locally (81 unit + 24 `file_io` + 16
  `recovery` + 6 `startup`); the **11 file-symlink test bodies** are not
  verified locally. The helper fails closed under `CI`/`GITHUB_ACTIONS`, and
  the public CI and release `build` jobs passed `cargo test --locked`, so they
  did not skip there (inferred from the passing jobs; raw CI logs require
  GitHub sign-in). Junction retarget, hard-link and the single `ReplaceFileW`
  preservation test (`windows_replace_preserves_hidden_ads_acl_and_creation_time`,
  hidden + system plus DACL/ADS/creation time) passed. `resolve_target`
  captures `logical_path` in the same pass, so
  `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution; `save_as_retargeted_message` strings/pure retarget logic are
  tested, while the Save As retarget race app branch is code-inspected only and
  the race itself is not automated. Local package `dist\rustypad-0.1.1-x64.zip`
  (6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`) is local-only, never catalog values. Editor Settings
  integration is not implemented (see above).
- Windows DPI 125/150%, physical Cyrillic/IME, full appearance-control
  click-through, forced GPU failure/old Windows fallback, full interactive
  `test-addon-lifecycle.bat` and ARM64 remain manual/unverified.

## Sources checked

2026-12-29 fresh post-merge check (snapshots in ignored
`.agent/upstream/addons-after-merge.json` and
`.agent/upstream/addons-md-after-merge.md`) and the 2026-12-28 fresh audit plus
its 2026-12-28T03:09:52Z public-release follow-up (`upstream-guardian`; a
temporary clone of `gelenmedya/rustyfiles` in the system temp folder, reports
in ignored `.agent/reports/upstream-audit-0.1.1.md` and
`.agent/reports/upstream-audit-0.1.1-public.md`; snapshots
`.agent/upstream/addons.json`, `.agent/upstream/addons.md`):

- 2026-12-29 raw files at `fecd741a`: `addons.json` (107,547 bytes, sha256
  `F4E9AA72...25528548`, 29 entries, `rustypad` index 23, last `rustytree`),
  `docs/addons.md` (171 lines, 10,612 bytes, sha256
  `BBEF4454...47C9CB02`, new Start-menu shortcut rule); PR #7111 merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; maintainer comment
  2026-12-28T15:09:04Z); Releases API returned 403 rate limit.

- GitHub API commits/releases/compare for `gelenmedya/rustyfiles` (`main`
  `fc23e843`, 15 commits since `b7be8850`, zero net `.rs`; releases `v1.3.4`,
  `v1.3.5-beta.3`).
- Raw files at `fc23e843`: `docs/addons.md` (169 lines, sha256
  `6A2FBFCA…F5616517`), `addons.json` (91,383 bytes, sha256
  `8B121961…E944C660`), `Cargo.toml`, `crates/rf-app/src/addons.rs`,
  `crates/rf-app/src/addons_page.rs`, `crates/rf-app/src/addon_look.rs`,
  `crates/rf-app/src/picker.rs`, `crates/rf-app/src/settings_view.rs`,
  `crates/rf-app/src/settings_nav.rs`, `crates/rf-app/src/settings_spec.rs`,
  `crates/rf-app/src/workspace.rs` (`edit_in_text_editor`),
  `crates/rf-app/src/actions.rs`, `crates/rf-settings/src/lib.rs`,
  `crates/rf-core/src/openrules.rs`, `crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/{lib,ipc,proto}.rs`, `crates/rf-glass/src/`.
- PR #7018 complete issue-comment/review/merge timeline and maintainer
  comments (`gelenmedya/rustyfiles#7018`).
- Earlier 2026-12-27 checks (history): full audit `fc08c41`; catalog tests at
  `f93bce69`/`c34d2e7c`; checks at 21:25–21:33 UTC (`b7be8850`) and
  21:48–21:51 UTC (identical); picker source re-check and RustyNotes
  `nilcasane/rustynotes` `73d54b10…` environment-clearing behavior.
- Local repository: `Cargo.toml`/`Cargo.lock`, `src/`, `tests/`,
  `scripts/prepare-addon-entry.ps1` (rewritten; fixed during the real run),
  local package manifest, `vendor/gpui_renderer_d3d11/`, local cargo git
  checkout of `rf-glass` at `d8a815d`.
- Catalog tests with the 0.1.1 entry (2026-12-28): `.agent/upstream-rustyfiles`
  clone at `fc23e843` + `dist/addons.patch`; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md`, logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`.

## Update procedure

When performing a real fresh check: fetch the actual `main` commit and latest
release, compare to the commit/date above, inspect changed add-on/look/CLI/
`rf-glass`/GPUI-direction files, record verified changes/impact/risks here and
in `docs/INTEGRATION.md`/`docs/ADDON_COMPLIANCE.md` as needed, and update the
checked date only when the check actually ran. If the network is unavailable,
say so and keep the previous verified date/state.
