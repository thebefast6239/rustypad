# Roadmap

**Current local state (2026-12-29):** **0.1.2 — Everyday comfort and full
localization** is implemented and verified **locally only** as a release
candidate (`Cargo.toml`, `Cargo.lock` root and `assets/windows/rustypad.rc`
are 0.1.2; final code HEAD `73584a0`; local `main` not pushed; no tag, release,
catalog PR or public publication). The latest public release and catalog
listing remain **0.1.1**. The local package
`dist\rustypad-0.1.2-x64.zip` (7,120,196 bytes, SHA-256 `bd59802a...65f10ce`)
is local-only. Before any catalog entry adds `"uninstall"`, coordinate the
legacy-host hazard with the RustyFiles maintainer; the separate
[F4/Settings host patch](../integration/) is optional/unmerged, rebased to
`bf12bb79`, full host compile/tests pending. Published 0.1.1 remains unchanged.

rustypad grows in small, stable steps. Each milestone ships only after the
previous one is tested and stable. No dates are promised. The 0.1.0 add-on was
accepted into the RustyFiles add-on catalog on 2026-12-27 (listed as
`experimental`). **0.1.1 — Fixes and integration** was released on 2026-12-28
as tag `v0.1.1` = `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (public
CI run `52206337057` success; release workflow run `52209788540` both jobs
success; release id `500278352`, 4 assets by `github-actions[bot]`, ZIP
6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`): it fixed the maintainer's
save-safety request and the dialog gap. Catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged** by
maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9), so the
RustyFiles catalog lists **0.1.1** (experimental). Fresh upstream check
2026-12-29T17:54–17:58Z: `main` =
`bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (workspace `1.3.6-beta.1`),
`addons.json` 145,025 bytes, 34 entries, `rustypad` index 23 unchanged at
0.1.1 with `locales.zh-Hans`, no `uninstall`; `docs/addons.md`,
`docs/addons/look.md`, `docs/addons/catalogue.md` unchanged vs `34496a8`; no
generic settings/editor API and no upstream old-host uninstall gate; Releases
API unavailable. The 0.2.0-era "Everyday comfort" features were delivered in
the **0.1.2** local candidate instead.

## 0.1.2 — Everyday comfort and full localization (implemented locally; release candidate, not published)

- **M1 Tabs — done** (`dd05528`, app split `dc38c29`): multi-document single
  window, per-tab document/editor/undo/modified/encoding/fingerprint/recovery/
  find/cursor/scroll, Ctrl+Tab / Ctrl+Shift+Tab, Ctrl+N/W, sequential close
  prompts, per-tab recovery, multi-path CLI, E2E 11 checks.
- **M2 Encodings — done** (`54565ac`): UTF-8 (+BOM), UTF-16 LE/BE (BOM and
  BOM-less), Windows-1251/1252, CP866, KOI8-R; strict detection; explicit
  chooser with previews; Save/Reopen with encoding, Save as UTF-8, conversion
  confirmation, unrepresentable-character error before disk touch; no new
  crate.
- **M3 Large files — done** (`0855d46`): 32 MiB raw / 64 MiB decoded cap;
  background load >8 MiB with progress/Cancel; background recovery writes
  >2 MiB; large-doc modified mode >16 MiB; long-line wrap guard >40 KB;
  explicit refusals.
- **M4 Find and replace — done** (`9d26887`): Ctrl+F/Ctrl+H, F3/Shift+F3,
  case-sensitive and Unicode-aware whole-word, counter/no matches, replace
  one, Replace All with confirmation and single Undo, per-tab panel, visible
  find highlight while panel focused; narrow-scaled wrap fix (`044bd75`).
- **M5 Editor font/size, line numbers, recent files, drag-and-drop — done**
  (`68dcf66`, `e672d10`): editor font follows `look.json` font family at
  15×`text_percent` px; overrides `editor_font`/`editor_font_size` (9..=32) in
  Settings → Editor Font; line-number gutter default ON (`line_numbers: true`,
  View toggle, not in clipboard/file); `recent.json` beside settings (10
  stored / 5 in menu, atomic merge, Clear, missing rows disabled, isolation);
  drag-and-drop opens files in tabs via normal safe pipeline, max 20, folders
  skipped, duplicate/error notices, no hover overlay.
- **M6 Session restore and recovery manager — done** (`2c18e83`):
  `restore_session: true`; metadata-only per-process session JSON (no text);
  dead-owner only; clean path tabs only; 32 MiB budget + dismissible
  skipped-files notice strip (EN/RU); stale dead temp cleanup; CLI paths skip
  restore. Recovery Snapshots manager: 5-row paging, live/dead rows (own
  snapshots excluded), Restore in new tab via handoff, identity-checked Delete
  with localized confirm (Cancel primary; Enter/Escape cancel; danger Delete),
  Refresh, keyboard/a11y, no bulk/auto delete, synchronous listing.
- **M7 Syntax highlighting and Markdown preview — DEFERRED to 0.1.3** (no
  code): no syntax colour contract in `look.json` (15 semantic colours; muted
  roles share RGB with text), scope/risks; Markdown needs own renderer + UI/
  i18n spec; `gpui-base` `TextView` rejected (markdown 1.0.0 panics under
  `panic = "abort"`, unsafe default link/HTML/image behavior). See
  `.agent/reports/0.1.2-m7-decision.md`.
- **M8 Keyboard/accessibility, tests, contrast, localization — done**
  (`d261fa9`, `d85a923`, `5617ea8`, `96d5b86`, `4b32b81`, `9e934f5`,
  `2032621`, `73584a0`): F10 menu bar keyboard with wrapping/skip/switch/
  activate/dismiss/focus restore; virtual Tab cycles + Space/Enter + focus
  rings in recovery manager and Editor Font dialog; Space activation on
  key-up (fixes M8A-D1 HIGH leak); session notice Escape; find panel and tabs
  a11y; dialog/button/editor roles; contrast tests (5) with documented
  tertiary exceptions; settings migration tests (8); **all 49 RustyFiles
  languages** (`src/locales/*.json`, 230 keys, lazy embedded, English
  fallback), default language follows `look.json` live with `match_tag`/alias
  rules; 47 AI translations not native-speaker reviewed; RTL text shaped,
  layout LTR; native dialogs keep open-time language.
- **M9 Integration and local RC — done locally**: startup file error closes
  launch window (OK/Enter/Escape/window close); in-session Open errors keep
  the document; standalone look following; opt-in Windows `.txt` registration
  and exact `--uninstall` cleanup (development builds; `winreg 0.56`); host
  patch rebased to `bf12bb79` (optional/unmerged, full host compile/tests
  pending); scripts and offline catalog fixtures checked; fresh upstream +
  PR assessment; version/documents/package/tests.
- **Verification (local, 2026-12-29):** **final QA on the 0.1.2 build (HEAD
  `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects.** `check.bat` exit 0; `cargo test --locked` reports 480
  passed (355 lib + 17 encodings + 41 file_io + 10 language + 10 recent + 16
  recovery + 7 session + 8 settings + 11 startup + 5 theme_contrast), 11
  file-symlink bodies skipped locally (`Windows error 1314`, 469 executed);
  final E2E on this build: tabs 11/11, recovery 11/11, UI E2E 25/25
  (`E2E_UI_OK`, no flakes/retries); de-DE discard recheck 9/9 (125% fits,
  fr-FR `Supprimer` spot-check PASS); startup/Open error real GUI checks 28/28
  (single missing path Enter/Escape/OK/WM_CLOSE/X; multi-path both orders,
  valid tab clean, one localized error, modal WM_CLOSE ignored, dismiss keeps
  doc editable, Don't Save exits 0 original unchanged; RU quick pass; native
  File→Open dialog failure not automated, in-session message path covered by
  multi-path batch error + structured-notice tests); real GUI QA for
  keyboard/a11y, 49 languages/22 scenarios/layouts/live switches, find wrap
  28/28 passed; curated 18 owner screenshots staged for review in local
  `dist\screenshots-0.1.2\` (tracked `docs/screenshots/` remain 0.1.1 until
  approved); `package.bat` local ZIP 7,120,196 bytes SHA-256
  `bd59802a...65f10ce` (local values updated after ZIP rebuild);
  `addon-check.bat` Stage A PASS, B/C `[----]` locally.
- **Pending for 0.1.2 (owner-only):** review (including the curated 0.1.2
  screenshots); push `main`; tag `v0.1.2` → GitHub Actions official release;
  VirusTotal link for the released ZIP; maintainer coordination on the
  `uninstall` field before adding it to the catalog;
  `prepare-addon-entry.ps1` against the real release; upstream catalog tests
  with the updated entry; public HTTPS install/Open/live look/Remove and real
  public 0.1.1 → 0.1.2 update in an isolated stand; owner manual checks
  (languages/RTL, encodings, large files, recovery
  manager, session restore, real `.txt` registration on a disposable profile,
  full lifecycle script, DPI/IME, screen-reader speech).

## 0.1.0 — Foundation + Add-on Ready (released; listed as experimental)

Foundation:

- Native GPUI window with custom title bar, menus, status bar, dialogs.
- New, Open, Save, Save As; editing, selection, clipboard, Undo/Redo.
- UTF-8 (with/without BOM), Unicode/Cyrillic/emoji, CRLF/LF preservation.
- Unsaved prompts, modified indicator, atomic saves, external-change detection,
  read-only protection, error handling, 16 MB cap.

Add-on Ready (this stage):

- Full `look.json` v1 parsing, `#RRGGBB`/`#RRGGBBAA` palette, live watcher and
  fallback safety; Follow RustyFiles default with explicit local theme override.
- System/Light/Dark/Black themes built from one semantic palette.
- Real window materials: Solid, Mica, Mica Alt, Acrylic (DWM), HyperGlass via
  pinned `rf-glass` with Acrylic/Solid fallbacks; compatible vendored
  `gpui_renderer_d3d11` one-line patch.
- Interface font follow, text scaling 87–125%, English/Russian live localization.
- RustyFiles-compatible CLI (`--theme`, `--lang`, `--open`, `--`, paths).
- Settings outside add-on folder (`%APPDATA%\rustypad`), legacy settings read
  fallback, local unsaved-text recovery snapshots hardened for multi-instance
  use (identity-checked single-record cleanup, synced restore handoff, 2 s max
  interval, surfaced failures, stale-temp salvage).
- Catalog-shaped x64 ZIP, two-job least-privilege tag-driven GitHub Actions
  release workflow (pinned `cargo-audit` 0.23.0, vetted SHA-pinned actions,
  idempotent fail-closed publish), readiness checker, isolated RustyFiles test
  stand, owner-guided lifecycle simulation script, automated real-process
  recovery E2E script, catalog entry/patch generation script (old template files
  kept only as historical placeholders), full docs.
- Public release `v0.1.0` built and published by GitHub Actions from the
  clean-history public repository (2026-12-27); catalog entry/patch generated
  from it (script fixes `0635357` + `073a5c4`); public HTTPS
  install/Open/live look/Remove + recovery verified in an isolated RustyFiles
  copy; upstream catalog tests passed with the final entry (13/13 at
  `f93bce69` and `c34d2e7c`; earlier 13/13 at `fc08c41`).
- **Listed in RustyFiles:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`);
  rustypad 0.1.0 is in upstream `addons.json` as a community add-on marked
  `experimental` (24th of 25 entries at verified `main` `b7be8850`, last
  `dockplay`; unchanged 2026-12-28 audit at `fc23e843`). Maintainer commit
  `471d0a4c` reformatted only whitespace and apostrophes. Remaining
  manual/unverified checks: DPI 125/150%, Cyrillic/IME, full interactive
  lifecycle script, full appearance-control click-through and a real
  version-to-version update through a second public release.

## 0.1.1 - Fixes and integration (released 2026-12-28 as `v0.1.1`; catalog PR #7111 merged 2026-12-28)

- **RustyFiles-style COM file dialogs — implemented.** `src/file_dialog.rs`
  uses COM `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND,
  localized title/filter, initial folder/name, overwrite prompt), so
  RustyFiles' own Open/Save picker appears when its per-user integration hook
  is enabled (not a documented add-on API) and the modern Windows dialog
  otherwise. Dialog failures show a localized error; Cancel remains normal.
  rustypad does not modify its environment (`RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE`, `RUSTYFILES_LOOK` stay
  untouched), so the picker stays in the launching instance/config group.
  Live checks on 2026-12-28 covered hook ON/OFF, Open EN/RU, Save As
  new/overwrite, selecting an existing file by row, Cancel/focus, Unicode +
  spaces, recovery while a dialog is open, and isolated-env picker-only
  process. Not live-simulated: RustyFiles hook available but its helper
  unavailable (source-verified DLL fallback to the standard Windows dialog).
- **Save safety requested by the maintainer — implemented.** Saving resolves
  symbolic links and junctions and updates the target in place instead of
  replacing the link; existing Windows files are replaced with `ReplaceFileW`
  (creation time, DACL, alternate data streams, hidden and system attributes
  asserted by the single local Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`) while
  new/absent targets still use a sibling temp file and rename. A retargeted
  link (including retarget to a missing target, a directory or a changed
  junction parent) is reported as a conflict (`Cancel` / `Reload from Disk`
  only); a Save As retarget race for a different chosen path shows an error
  (`save_as_retargeted_message` strings and pure retarget logic are tested; the
  app branch is code-inspected only, the race was not injected live and is not
  automated); reading a link loop is localized. `resolve_target` captures
  `logical_path` in the same pass, so `DiskFingerprint.resolved_target` and
  `logical_target` come from one resolution (no independent second parent
  resolution). Hard links are broken by `ReplaceFileW`;
  EFS/encryption/compression/owner/SACL preservation is not claimed;
  link-swap/external-change/absent-target races and the kept temp's inherited
  ACL are documented limits. Local suite on 2026-12-28: full `check.bat`
  passed; `cargo test --locked` reports **138 passed** = 81 unit + 35 `file_io`
  + 16 `recovery` + 6 `startup`; `--nocapture` prints 11 `SKIP ... Windows
  error 1314` lines, so **127 tests actually executed** locally = 81 unit + 24
  `file_io` + 16 `recovery` + 6 `startup`; the **11 file-symlink test bodies**
  are not verified locally. The helper fails closed under
  `CI`/`GITHUB_ACTIONS`, and the public CI (`52206337057`) and release build
  (`161450786533`) test jobs passed `cargo test --locked`, so they ran in CI
  (inferred; raw CI logs require GitHub sign-in). Junction retarget, hard-link
  and the single `ReplaceFileW` metadata test ran and passed locally.
  Independent review: round 1 **APPROVE WITH FIXES** on base `50229b4`, round 2
  **APPROVE WITH FIXES** on the full candidate (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed and final delta re-review confirmed before the local
  commit.
- **Catalog update — real run done; PR #7111 merged 2026-12-28T15:08:44Z; catalog lists 0.1.1.**
  `scripts/prepare-addon-entry.ps1` was rewritten to replace the single
  existing `rustypad` entry in `addons.json` in place (version, URL, SHA-256,
  size; preserve everything else) and produce the minimal patch; offline mock
  tests passed 93/0 across 7 scenarios on PS 5.1 and 7.7.1. The first real run
  against the public `v0.1.1` release failed on a verification-dir bug (`git
  apply` inside the project worktree silently skipped the patch); fixed
  (`+26/-4`: `git init` verify temp dir, rejects `Skipped patch`; no offline
  harness in repo) and the live run exited 0, generating
  `dist\addons-entry.json` (2,498 B), `dist\addons.json` / `addons.json.new`
  (91,383 B, SHA-256 `A8D7EE08...3A054`; 25 entries, `rustypad` index 23, only
  that entry differs), `dist\addons.patch` (3,457 B, SHA-256 `6EDC110D...`),
  `dist\PR_TITLE.txt` and `dist\PR_BODY.md`. The owner supplied the new
  VirusTotal link (hash matches the published ZIP), and upstream catalog tests
  with the updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon`
  at `fc23e843`, 2907/2919 filtered out). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (opened
  2026-12-28T03:48:11Z; title `rustypad in the add-on list is 0.1.1`; head
  `5627d0a`; base `main` `fc23e843`; only `addons.json` +9/-9) was **merged**
  by maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; base parent `713e7158` + head
  `5627d0a`; 0 review comments, 0 review submissions, 1 issue comment);
  maintainer comment 2026-12-28T15:09:04Z confirmed the changes since 0.1.0 and
  that the ZIP matches its hash. The catalog now lists 0.1.1 (experimental).
  The earlier PR CI run `52219521222` had failed overall only from the
  pre-existing upstream `deny` job (build/test jobs passed; unrelated PR #7112
  same pattern; exact cargo-deny log requires GitHub sign-in). Fresh upstream
  check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) gained
  the Start-menu shortcut rule (no impact on rustypad); releases API
  rate-limited (403), latest stable/prerelease not re-queried on 2026-12-29.
  Remaining: verify public HTTPS 0.1.1 install/live look/Remove and a real
  public 0.1.0 → 0.1.1 update.
- **Not implemented — RustyFiles default-editor integration.** The catalog
  contract has no generic add-on settings page or editor registration
  (`has_settings("rustypad")` is false); the existing
  Settings → System → Tools → Text editor (F4) path is a manual workaround with
  limitations (installed copies only via the `current` junction; requires the
  user's action; multi-select opens only the first file). A desired
  "Use rustypad as the default text editor" toggle needs upstream RustyFiles
  changes and is not part of 0.1.1. See `docs/INTEGRATION.md`.
- **Done for 0.1.1:** `main` pushed; public CI run `52206337057` success (the
  11 symlink tests ran there per the fail-closed helper; inferred because raw
  CI logs require GitHub sign-in); tag `v0.1.1` pushed; release workflow run
  `52209788540` both jobs success; release `v0.1.1` (id `500278352`, "rustypad
  0.1.1", 2026-12-28) with 4 assets by `github-actions[bot]` (ZIP 6,575,782
  bytes, SHA-256 `dafd1863...0a1c6e`); fixed catalog script live run exit 0;
  upstream catalog tests passed; owner-supplied VirusTotal link (hash matches).
- **Pending for 0.1.1:** catalog PR #7111 merged 2026-12-28T15:08:44Z and the
  catalog now lists 0.1.1 (experimental); local `main` is 3 docs commits ahead
  of `origin/main` (`0168aa1`, `be6283e`, `b679e91`, not pushed); public HTTPS
  0.1.1 install/live look/Remove; real public 0.1.0 → 0.1.1 update
  verification; owner manual checks (full interactive `test-addon-lifecycle.bat`,
  DPI 125/150%, physical Cyrillic/IME, forced GPU/old-Windows fallback, owner
  visual review, ARM64). The local package
  `dist\rustypad-0.1.1-x64.zip` (6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`) is a local build, not catalog provenance; the earlier
  6,579,007-byte `07595d81...f7f9967` build is historical.

## 0.1.3 — Candidates (not implemented; no date promised)

- **Deferred from 0.1.2:** syntax highlighting and Markdown preview, only with
  an owner-approved colour rule (preferably RustyFiles adding syntax tokens to
  `look.json`, or explicit approval of derived roles with contrast tests across
  Light/Dark/Black/custom/glass), fixed 1–2 formats, default off, size/memory
  cap, reset on whole-document replace; for Markdown a designer spec (pane vs
  replace, palette, EN/RU strings, keyboard/focus, selectable-preview decision)
  and an own linear parser with robustness tests. See
  `.agent/reports/0.1.2-m7-decision.md`.
- Optional polish: auto-scroll below-fold focus in the Editor Font dialog at
  125%; possible RTL layout mirroring only if GPUI exposes it in the pinned
  channel; optional catalog `locales` metadata (still unused); performance work
  for synchronous Reopen/conflict reload/Replace All and recovery listing on
  large files; native-speaker review of the 47 AI translations; screen-reader
  speech verification.

## Later

- ARM64 Windows build only if cross-compilation, rf-glass/GPUI build and real
  hardware testing are confirmed; no unverified ARM64 catalog package.
- macOS and Linux ports with their native menus, dialogs, materials/fallbacks.
- Default-editor integration only if RustyFiles adds an upstream add-on
  settings/editor capability (see `docs/INTEGRATION.md`; the proposed local
  host patch is optional and unmerged).

## Out of scope

- Plugin runtime inside rustypad, LSP, terminal, IDE features.
- Accounts, cloud sync, telemetry, ads, self-updaters, or mandatory network.
- Registry/autostart/file-association changes by the app itself.
