# Project status

## 0.1.2 — Everyday comfort and full localization (local release candidate, 2026-12-29)

**Status: local release candidate. NOT pushed, tagged, released, published or
listed in the catalog.** `Cargo.toml`, `Cargo.lock` root and
`assets/windows/rustypad.rc` (`VERSIONINFO 0,1,2,0`) are **0.1.2** (bump commit
`4795261`); final code HEAD is `73584a0`. Local `main` contains all 0.1.2
commits on top of the 0.1.1/docs history and **has not been pushed**. The
latest public release/tag is `v0.1.1` (`2f5f727`), and the RustyFiles catalog
still lists **0.1.1** (upstream `addons.json` unchanged; see the fresh
2026-12-29 check below). The local package
`dist\rustypad-0.1.2-x64.zip` (7,127,139 bytes, SHA-256
`500c5ad626073f6b6a0e3b330ecbf04ffb16b1978791ffa46bdb12493ecb71c6`,
`origin: local-build`) is **local-only and never a catalog value**. No tag,
release, push or PR was created by agents.

The earlier "Local development — 2026-12-29" notes below are kept as history;
their startup-error and integration work is now part of 0.1.2.

### Implemented (M1–M8 plus new owner requirement: all 49 languages)

- **M1 Tabs** (`dd05528`, app split `dc38c29`): multi-document tabs in one
  window, per-tab document/editor/undo/modified/encoding/fingerprint/recovery/
  find/cursor/scroll; Ctrl+Tab / Ctrl+Shift+Tab, Ctrl+N/W; sequential close
  prompts; per-tab recovery; multiple command-line paths; `src/workspace.rs`;
  E2E 11 checks (`scripts/test-tabs-e2e.ps1`, `test-tabs-e2e.bat`).
- **M2 Encodings** (`54565ac`): UTF-8 (+BOM), UTF-16 LE/BE (BOM and BOM-less),
  Windows-1251/1252, CP866, KOI8-R (`src/encodings.rs`); strict detection;
  legacy/ambiguous/BOM-less UTF-16 chooser with previews (never silent);
  explicit Save/Reopen with encoding, Save as UTF-8, conversion confirmation,
  unrepresentable-character error before disk touch; Windows API only, no new
  crate.
- **M3 Large files** (`0855d46`): 32 MiB raw / 64 MiB decoded cap; background
  load >8 MiB with progress/Cancel; background recovery writes >2 MiB;
  large-document modified mode >16 MiB; long-line wrap guard >40 KB; explicit
  refusal messages (`.agent/reports/0.1.2-large-files.md`).
- **M4 Find/replace** (`9d26887`): Ctrl+F/Ctrl+H, F3/Shift+F3, case-sensitive
  and Unicode-aware whole-word options, counter/no-matches, replace one, Replace
  All with confirmation and a single Undo, per-tab panel, find highlight
  visible while panel focused (`src/find.rs`).
- **M5 Editor font/size, line numbers, recents, drag-and-drop** (`68dcf66`,
  `e672d10`, wrap fix `044bd75`): editor font follows `look.json` font family
  at 15×`text_percent` px with overrides `editor_font`/`editor_font_size`
  (9..=32) in Settings → Editor Font (search/filter, recommended/all, preview,
  Follow/Custom, keyboard) (`src/fonts.rs`); custom gutter default ON
  (`line_numbers: true`, View toggle, not in clipboard/file, scales with
  font/`text_percent`) (`src/gutter.rs`); recent files (`recent.json` beside
  settings, 10 stored / 5 in menu, atomic merge, Clear, missing rows disabled
  `(not found)`, config isolation) (`src/recent.rs`); drag-and-drop opens files
  in tabs via the normal safe open pipeline, max 20, folders skipped with
  localized notice, duplicate/error notices, no hover overlay; live look
  updates preserve text/cursor/undo.
- **M6 Session restore and recovery manager** (`2c18e83`): `restore_session:
  true` default; per-process session JSON metadata only (paths/cursor/anchor/
  scroll; never text) (`src/session.rs`); dead-owner sessions only; clean path
  tabs only; 32 MiB synchronous restore budget with dismissible skipped-files
  notice strip (EN/RU); stale dead temp cleanup; CLI paths skip restore;
  unsaved text remains exclusively via recovery snapshots. Recovery manager:
  File → Recovery Snapshots… modal list (fixed 5-row paging), dead/live rows
  (live badge; own snapshots excluded), Restore in new tab via handoff, Delete
  only single record identity-checked with localized confirm (Cancel primary;
  Enter/Escape cancel; danger Delete button), Refresh, paging/Up/Down skip
  live, Tab cycles rows→Restore→Delete→Refresh→Close→rows, Space/Enter
  activation, focus rings, a11y roles; no bulk/auto delete; synchronous
  listing limitation.
- **M7 decision: DEFERRED** (`.agent/reports/0.1.2-m7-decision.md`): syntax
  highlighting and Markdown preview are not implemented in 0.1.2. No syntax
  colour contract in `look.json` (15 semantic colours; muted roles share RGB
  with text and are invisible as colour-only decorations; scope/risks);
  Markdown would need its own renderer (~1000–1400 lines) and a UI/i18n spec;
  `gpui-base` `TextView` rejected (markdown 1.0.0 panics cannot be caught under
  `panic = "abort"` plus unsafe default link/HTML/image behavior). Revisit in
  0.1.3 with an owner-approved colour rule / designer spec.
- **M8 Keyboard/accessibility/tests** (`d261fa9`, `d85a923`, `96d5b86`,
  `9e934f5`, `2032621`, `73584a0`): F10 menu bar keyboard (arrows wrap, skip
  disabled/separators/sections, Left/Right switch menus, Enter/Space activate,
  Escape dismiss, scroll to highlight, focus restore after actions); recovery
  manager and Editor Font dialog Tab/Shift+Tab virtual focus + Space/Enter +
  focus rings; session notice Escape dismiss; find panel keyboard + a11y
  names/roles; tabs strip roles/names/selected; dialog roles/labels; editor
  accessible name; loading progress; shared buttons `Role::Button`; Space
  activation on key-up fixes the M8A-D1 HIGH Space `WM_CHAR` leak found by QA
  (fixed `96d5b86`, QA re-verified all cases). GPUI limits documented in
  `docs/MANUAL_TESTING.md` and `docs/ARCHITECTURE.md` (no ARIA
  live/hidden/disabled, no global Tab traversal, modal background not hidden,
  no Alt mnemonics, no High Contrast adaptation, UIA tree verified but
  screen-reader speech not automated). Contrast tests
  (`tests/theme_contrast.rs`, 5): built-in Solid palettes essentials pass
  (text/secondary/accent_text/danger; accent ≥ 3); documented exceptions Light
  tertiary ~3.32, Dark tertiary card ~4.21 & window ~4.48 (<4.5, RustyFiles
  palette fidelity); look/system accent can lower contrast; Dark/Black
  `accent_text` actual 10.37 (not 10.36). Settings migration tests
  (`tests/settings.rs`, 8).
- **All 49 RustyFiles languages** (`5617ea8` core, `4b32b81` app + locales,
  `2032621` safety wording, `73584a0` German delete term): all 49 codes (`en`,
  `tr` + 47 locales) in `src/locales/<code>.json` (230 keys = 159 fixed + 71
  templates), embedded with `include_str!`, lazily parsed, English fallback, no
  new crate; default follows `look.json` `language` (look > `--lang` > Windows
  system; RustyFiles writes resolved code never `system`; `match_tag` parity
  incl. system RTL `ar`/`he`/`iw`/`fa`→English, explicit `ar`/`he-IL`/`fa-IR`
  opt-in; unknown look code→English; empty look language ignored; aliases
  `en-US`/`tr-TR`/`ru`). Live look switch updates menus/tabs/title/status/find/
  font placeholders/recovery manager/session notice/open dialogs (structured
  `NoticeContent`) preserving document/cursor/undo. Native file dialogs capture
  strings at open (cannot change mid-dialog). RTL text shaped; layout LTR
  (crates.io GPUI 0.3.0 lacks RTL layout mirroring); no per-script font stacks
  (DirectWrite fallback worked in QA for CJK/Indic/Khmer/Thai/Arabic/Hebrew/
  Persian/Armenian/Georgian/Greek). 47 translations AI-authored with safety
  glossary/validation/sampling, **not native-speaker reviewed**; no upstream
  RustyFiles locale data copied. See `docs/LOCALIZATION.md`.
- **Unreleased integration work now in 0.1.2:** startup file error closes the
  launch window on OK/Enter/Escape/window close (in-session Open errors keep
  the document; earlier binary failed Enter regression, fixed and verified);
  opt-in Windows `.txt` registration (`src/associations.rs`) + `--uninstall`
  headless cleanup; standalone look following of installed RustyFiles
  (`%LOCALAPPDATA%\rustyfiles-addons\look.json`, unless isolated);
  `integration/rustyfiles-editor.patch` rebased to `bf12bb79` (`64d4a40`).

### Tests and verification (2026-12-29, local)

- **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`):
  ALL PASS, no defects.** de-DE discard recheck **9/9**: Recovered dialog
  `Nicht jetzt | Löschen | Wiederherstellen`, `Löschen` == `ButtonDelete`;
  Not Now keeps the snapshot and original unchanged; Löschen removes the
  snapshot and leaves the original unchanged; fits at 125%; fr-FR
  `Supprimer` spot-check PASS; no missing glyphs. Startup/Open error real GUI
  checks **28/28** (details in the dedicated bullet below). Final E2E on this
  build: tabs 11/11 `E2E_TABS_OK`, recovery 11/11 `E2E_RECOVERY_OK`, UI E2E
  25/25 `E2E_UI_OK` (no flakes/retries, all processes stopped). Curated owner
  screenshots: **18 PNGs** captured in QA evidence
  (`C:\Users\hotsb\AppData\Local\Temp\opencode\ui-verify-0.1.2-final-7c1e3b9a\owner-screens\`);
  staged for owner review in local gitignored `dist\screenshots-0.1.2\`.
  Tracked `docs/screenshots/` remain 0.1.1 until the owner approves the
  refresh.
- `check.bat` (`RUSTYPAD_NO_PAUSE=1`) exit 0: fmt, check, clippy `-D warnings`,
  tests, debug + release builds, `cargo audit` 0.23.0 exit 0 (0 violations, 2
  allowed warnings `paste 1.0.15`, `ttf-parser 0.25.1`). Log
  `.agent/reports/0.1.2-final-check.log`.
- `cargo test --locked -- --nocapture`: **480 passed** reported = 355 lib + 17
  `encodings` + 41 `file_io` + 10 `language` + 10 `recent` + 16 `recovery` + 7
  `session` + 8 `settings` + 11 `startup` + 5 `theme_contrast`; **11
  file-symlink test bodies print `SKIP ... Windows error 1314`** locally
  (non-admin/Developer Mode off) => **469 actually executed locally**. The
  helper fails closed under `CI`/`GITHUB_ACTIONS`; **public CI has not run for
  0.1.2**, so those 11 are not verified for 0.1.2 anywhere yet.
- `package.bat` (release build) exit 0: `dist\rustypad-0.1.2-x64.zip`
  **7,127,139 bytes**, SHA-256
  `500c5ad626073f6b6a0e3b330ecbf04ffb16b1978791ffa46bdb12493ecb71c6`,
  `.sha256` 89 B, `package-manifest.json`, `rustypad-256.png`; exe
  `VERSIONINFO` 0.1.2. Local-only. `addon-check.bat` exit 0: Stage A PASS;
  Stages B/C `[----]` locally (no `dist\release-metadata.json`; catalog entry
  still 0.1.1).
- Real-process E2E: final 0.1.2 build — `test-tabs-e2e.ps1` **11/11**
  (`E2E_TABS_OK`), `test-recovery-e2e.ps1` **11/11** (`E2E_RECOVERY_OK`), new
  `scripts/test-ui-e2e.ps1` (25 checks, 6 phases: F10 menus/settings, Select
  All refocus, find/replace confirm/save, look language de→fr live + font
  dialog keyboard, recovery manager restore/delete/Alt+D/close, session notice
  UIA Escape; modifier-clear wait) **25/25** (`E2E_UI_OK`, no flakes/retries,
  all processes stopped). Earlier 25/25 on the `bd37eb3` code build in PS 5.1
  (2 runs), `.bat` and PS 7.7.1. Requires an interactive desktop; not in
  `check.bat`/CI.
- Real GUI QA (isolated configs/temp fixtures, evidence temp folders):
  M8a keyboard/a11y PASS after fixes (initial HIGH Space `WM_CHAR` leak found
  and fixed in `96d5b86`, UI E2E covers); i18n GUI ALL PASS on `4b32b81`
  (22/22 look language scenarios incl. precedence/fallback; live
  de→fr→zh-Hans→ar→ru in 150–400 ms preserving text/modified/undo/redo;
  find/font/manager/session notice/open startup error dialog live translate;
  19-language layout sheets no tofu; 49/49 `--lang` startup smoke; E2E 11/11 +
  11/11); find narrow-scaled wrap fix PASS 28/28 (de/es/ru/en at 760×500,
  `text_percent` 125 + normal 1100×740); discard labels verified
  fr/he/ar/uk/pl/ru, de fixed to `Löschen` (`73584a0`) and de-DE discard
  recheck **9/9 PASS** on the final 0.1.2 build (fr-FR `Supprimer` spot-check
  PASS; no missing glyphs; fits at 125%).
- **M9 integration checks (2026-12-29):**
  - Host patch `integration/rustyfiles-editor.patch` rebased to upstream
    `main` `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (commit `64d4a40`):
    `git apply --check` clean in a temp clone, rustfmt parse OK, standalone
    logic compile/run confirms the gate (0.1.0/0.1.1 skip `uninstall`; 0.1.2
    only exact `--uninstall`; none/other argument error). **Full host crate
    compile/tests NOT run** — network unavailable / full blobless clone
    incomplete. The patch is optional/unmerged and not required for 0.1.2.
  - `scripts/test-addon.ps1`, `test-addon-lifecycle.ps1`,
    `prepare-addon-entry.ps1` parse 0 errors PS 5.1 + 7.7.1;
    `prepare-addon-entry.ps1` offline fixtures PASS PS 5.1/7 (new 0.1.2 + old
    0.1.1 without `uninstall` requires `-LegacyRemovalReviewed`, inserts
    `"uninstall": "--uninstall"` once after `locales`, preserves
    `locales.zh-Hans`/other fields; existing 0.1.2/newer with `uninstall`
    updates without gate; negatives with unexpected `uninstall`/legacy with
    `uninstall` rejected; outputs byte-identical PS 5.1/7).
  - `--uninstall` isolated (`RUSTYPAD_CONFIG_DIR` set) twice: exit 0, no
    window/process, config unchanged, real HKCU untouched; real registry
    uninstall not run (owner safety); association unit tests cover KTX
    rollback. Real uninstall/registration not live-verified.
  - Startup/Open error dismissal on the final 0.1.2 build: **real GUI checks
    PASS 28/28.** Single missing path dialog closes cleanly with exit 0 via
    Enter, Escape, OK click and WM_CLOSE/X (EN). Multi-path both orders
    (`missing valid`, `valid missing`, EN): the valid tab opens clean, one
    localized single-error dialog appears, WM_CLOSE is ignored while modal,
    Enter/OK click dismiss keeps the document editable (typed marker, exact
    recovery snapshot, title `*valid.txt`), Don't Save exits 0 with the
    original file unchanged. RU quick pass PASS (localized dialog
    `Не удалось открыть файл`/`ОК`, WM_CLOSE ignored, Escape dismisses, typing
    works, localized unsaved dialog, exit 0). Honest limit: the native
    File→Open dialog failure is not automated; the in-session dialog message
    path is covered by the multi-path batch error over an open document +
    structured-notice tests, and the message body was verified visually (not
    as a UIA text node).
- **Fresh upstream check (2026-12-29T17:54–17:58Z, source/docs/tags verified;
  Releases API unavailable):** `main`
  `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`; workspace `1.3.6-beta.1`; tag
  `v1.3.6-beta.1` exists (`97aa18ae...`), `v1.3.5` stable tag (`f64254b4...`);
  `docs/addons.md` (10,891 B), `docs/addons/look.md` (6,290 B),
  `docs/addons/catalogue.md` (6,473 B) byte-identical to `34496a8`;
  `addons.json` 145,025 B, SHA-256 `3d2464fd...69361e3d`, 34 entries;
  `rustypad` index 23 unchanged v0.1.1 with `locales.zh-Hans`, no `uninstall`;
  still no generic settings/editor API and no upstream old-host uninstall gate;
  look `language` text unchanged; host patch base `e3a96bd` is 554 commits
  behind. Summary in `docs/UPSTREAM_TRACKING.md`; PR assessment in
  `.agent/reports/0.1.2-pr-assessment.md`.
- **PR assessment:** a RustyFiles code PR is **not required** for 0.1.2; the
  host patch stays optional/unmerged/not gated. A catalog PR is required to
  list 0.1.2 after a public release. **Old-host uninstall hazard:** unpatched
  RustyFiles runs the live catalog's `uninstall` argument against whatever
  version is installed, so do not add `uninstall` to the live catalog entry
  without maintainer coordination (upstream version gate or agreed ordering).
  `prepare-addon-entry.ps1` requires `-LegacyRemovalReviewed` before adding
  the field for 0.1.2.

### Known limitations (0.1.2)

- 47 translations are AI-authored, not native-speaker reviewed; RTL text
  renders right-to-left but layout stays left-to-right; native dialogs keep
  their open-time language; no per-script font stacks.
- Editor Font dialog below-fold focus does not auto-scroll at 125%; Arabic tab
  label early ellipsis (cosmetic); find row wraps with left blank.
- Recovery manager lists snapshots synchronously; no bulk/auto delete.
- Tertiary contrast exceptions Light ~3.32, Dark card ~4.21 / window ~4.48;
  custom colours/accents can lower contrast.
- Large-doc modified mode undo-back stays modified; synchronous
  Reopen/conflict reload/Replace All on large docs.
- 11 symlink test bodies skip locally and have not yet run in public CI for
  0.1.2; no code signing; ARM64 unsupported; physical DPI 125/150%, IME and
  screen-reader speech not verified; GPUI limits (no ARIA live/hidden/disabled,
  no global Tab traversal, modal background not hidden, no Alt mnemonics, no
  High Contrast adaptation).
- Drag-and-drop verified via real OLE drop in QA on M5c; Explorer manual
  alternative Open remains listed; no hover overlay.
- Host patch full host compile/tests pending (network); real Windows registry
  registration/uninstall not live-verified; public 0.1.2 release, tag, CI,
  HTTPS install/live look/Remove, catalog listing and real public 0.1.1 →
  0.1.2 update untested; nothing pushed/tagged/published.
- Native File→Open dialog failure is not automated (in-session message path
  covered by multi-path batch error + structured-notice tests; message body
  verified visually, not as a UIA text node). Curated 0.1.2 screenshots are
  staged locally for owner review; tracked `docs/screenshots/` remain 0.1.1
  until approved.

### Pending owner steps (0.1.2)

1. Review the local candidate and decide on release (owner-only external
   actions; agents never push/tag/publish/PR).
2. If released: push local `main` (includes all 0.1.2 commits; `origin/main`
   and public release remain `v0.1.1`), create/push tag `v0.1.2` so GitHub
   Actions `release.yml` builds/tests/audits and publishes the official ZIP
   with `github-actions[bot]`. Never reuse local `dist\` hash/size as catalog
   provenance. Keep `v0.1.0`/`v0.1.1` immutable.
3. Before any catalog entry adds `"uninstall": "--uninstall"`: coordinate the
   legacy-host hazard with the RustyFiles maintainer (no upstream gate exists
   at `bf12bb79`). Then run the fixed `prepare-addon-entry.ps1` against the real
   public release (with `-LegacyRemovalReviewed` only after that coordination),
   supply the new VirusTotal link for the 0.1.2 ZIP, run upstream catalog tests
   on a fresh checkout with the updated `addons.json`, verify public HTTPS
   install/Open/live look/Remove and a real public 0.1.1 → 0.1.2 update in an
   isolated stand, and open the catalog PR titled
   `rustypad in the add-on list is 0.1.2`.
4. Complete the owner manual checklist in local `docs/MANUAL_TESTING.md` (0.1.2
   section: languages/RTL, tabs, encodings, large files, find, recents, font
   dialog, session restore, recovery manager, startup/Open errors, real Windows
   `.txt` registration on a disposable profile, host patch on a separate
   RustyFiles checkout).
5. Optional: run the 11 symlink tests locally with Developer Mode/elevated;
   review the curated 0.1.2 screenshots staged in local
   `dist\screenshots-0.1.2\` and decide whether to refresh the tracked
   `docs/screenshots/` (currently 0.1.1). Final QA on the 0.1.2 build already
   passed all checks with no defects.

## Earlier local development notes — 2026-12-29 (now part of 0.1.2)

Startup file errors now close the launch window on OK, Enter, Escape or
window close. In-session Open errors still return to the editor. The Windows
recovery script also checks failed launches while a snapshot awaits restore.
The earlier binary failed the Enter regression. Patched debug and release builds
passed all 11 process checks, including Escape on a binary file and Enter
and native close on a missing file. A separate OK click also exited normally.
In-session Open was checked by code review only.

The release remains 0.1.1. Development builds support opt-in Windows `.txt`
registration, `--uninstall` and standalone following of the installed look.
The [separate RustyFiles patch](../integration/) adds an Add-ons page and
F4 choice. In an isolated Windows copy, the page opened a blank editor,
Tools switched between Notepad and rustypad, and F4 opened two scratch
files in separate windows (including Cyrillic and spaces). The editor's
Russian settings menu showed Follow checked, the `.txt` dialog opened,
and isolation blocked registration. Registry tests use rolled-back transactions
under a synthetic root. Windows default confirmation, real-profile registration
and removal, and deployment of the host patch remain unverified. The RustyFiles
`launch_probe` example found and launched a user shortcut through `current`.
Windows `Get-StartApps` did not list it with Explorer absent.
In an isolated local update simulation (0.1.1 → development ZIP labeled
0.1.2), the F4 preference persisted and both windows ran from the new folder.
Removing the preview reset F4 to Automatic and hid the page. Reinstalling
preserved Automatic; choosing rustypad again survived a restart. A stale
manifest without `uninstall` blocked removal of the simulated newer version,
showed a refresh message and preserved the executable and editor choice.
The host debug build succeeded with warnings; 46 targeted host tests passed.
The patch passed forward and reverse application checks. In a separate
redirected Windows profile, an unflagged standalone launch picked up the
installed look file's language and changed its title from Russian to English
live. A full before/after palette comparison was inconclusive.
Before the startup fix, the development checkout passed `check.bat`, 8/8 recovery checks, and
131 executed Rust tests (142 reported; 11 symlink cases skipped with Windows
error 1314). The offline catalog transformation was exercised in Windows
PowerShell 5.1 and PowerShell 7. See
[rollout constraints](INTEGRATION.md#editor-integration-unreleased).
The following status history concerns released builds.

Last updated: 2026-12-29

**Current repository/released version: 0.1.1 — Fixes and integration
(released 2026-12-28).** `Cargo.toml`, `Cargo.lock` root and
`assets/windows/rustypad.rc` (`VERSIONINFO 0,1,1,0`) are 0.1.1. Tag `v0.1.1` =
commit `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (local `main` is
3 docs commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not
pushed; no agent push). Public CI run `52206337057` (push `main`, `2f5f727`)
succeeded and release workflow run `52209788540` (tag `v0.1.1`, `2f5f727`)
succeeded (both jobs). GitHub Release
<https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1> (id
`500278352`, name "rustypad 0.1.1", published 2026-12-28T02:55:24Z, author
`github-actions[bot]`) has exactly 4 assets all uploaded by
`github-actions[bot]`: `rustypad-0.1.1-x64.zip` (6,575,782 bytes, SHA-256
`dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`),
`rustypad-0.1.1-x64.zip.sha256` (89 bytes), `rustypad-256.png` (23,841 bytes)
and `release-metadata.json` (626 bytes, `origin: github-actions`). The
`Cargo.lock` diff from `v0.1.0` is only the root `rustypad` version line;
third-party pins and workflows are unchanged; only the four vetted pinned
actions are used (a non-blocking Node.js 20 deprecation annotation appeared for
`actions/checkout`/`actions/cache`; they succeeded and were not re-pinned).
The RustyFiles catalog now lists **0.1.1** (experimental) in Settings → Add-ons:
catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111)
("rustypad in the add-on list is 0.1.1") was **merged** by maintainer
`gelenmedya` on 2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352` = base parent `713e7158` + head
`5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; merge changed only `addons.json`,
+9/-9; 0 review comments, 0 review submissions, 1 issue comment). Maintainer
comment 2026-12-28T15:09:04Z: "Merged, thank you. I read the changes since
0.1.0 and the zip matches the hash. It's in Settings > Add-ons now." The
0.1.1 entry/patch were generated from the real release (`prepare-addon-entry.ps1`
fixed during the real run and live run exit 0), a new VirusTotal link was
supplied by the owner (hash matches the published ZIP; verdict not inspected
by agents), and upstream catalog tests with the updated entry passed (13/13
`addons_page`, 1/1 `who_made_an_addon`). The PR's earlier CI run `52219521222`
had failed overall only because of the pre-existing upstream `deny` job
falling on other PRs too (build/test jobs passed; unrelated PR #7112 same
pattern; exact cargo-deny log requires GitHub sign-in). Fresh upstream check
2026-12-29: `main` =
`fecd741a94603deda796feb9a04ae74f13cfcd16` (2026-12-29T01:14:20+03:00, "Merge
pull request #7237 from gad-ass: RustyTree joins the add-on list");
`addons.json` 107,547 bytes, SHA-256
`F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
entries, `rustypad` still index 23, last `rustytree`; the rustypad entry is
exactly equal to `dist/addons-entry.json` (0.1.1, experimental true).

**Independent review history (not a blanket approval of the final tree):**
- Round 1 reviewed base commit `50229b4`: **APPROVE WITH FIXES** (no
  BLOCKER/HIGH) — MEDIUM retarget-to-missing-target bug, MEDIUM stale
  0.1.0/0.2.0 version/docs, LOW items 4–9 / NIT 10. Those fixes were implemented
  in the 0.1.1 release.
- Round 2 reviewed the full v0.1.1 candidate: **APPROVE WITH FIXES** (no
  BLOCKER/HIGH) — documentation/wording findings (prior-approval wording,
  public local path, phantom attribute test wording, coverage math, manual
  retarget steps, not-committed wording, typos) plus one optional LOW
  fingerprint-consistency hardening. All findings were addressed: docs
  corrected and the single-resolution fingerprint hardening applied in
  `src/file_io.rs` (`resolve_target` captures `logical_path` in the same pass;
  both fingerprint fields come from one resolution). The final delta re-review
  was confirmed before the local commit; no further approval verdict is
  claimed here.

**Previous released version: 0.1.0.** Public release `v0.1.0` was published by
GitHub Actions from the clean-history public repository on 2026-12-27, and
0.1.0 was listed in RustyFiles' add-on catalog as a community add-on marked
**experimental** (PR
[#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged
2026-12-27T21:05:44Z; 24th of 25 entries at verified upstream `main`
`b7be8850` and unchanged `addons.json` at the 2026-12-28 audits `fc23e843`,
last `dockplay`). The catalog now lists 0.1.1 instead (PR #7111 merged
2026-12-28T15:08:44Z).

Stages: **A, B and C are complete for 0.1.0**. For 0.1.1, **Stage A (local)
passed with the 11 local symlink skips noted**, **Stage B (public
CI/tag/release) is complete** (see release facts above), and the **catalog
submission was accepted** (PR #7111 merged 2026-12-28T15:08:44Z; catalog lists
0.1.1 as experimental; entry/patch generated from the real release; VirusTotal
link supplied; upstream catalog tests passed 13/13 `addons_page`, 1/1
`who_made_an_addon`). **Stage C post-merge verification remains open:** public
HTTPS install/Open/live look/Remove with the published 0.1.1 package and a
real public 0.1.0 → 0.1.1 update in an isolated stand are still unverified;
so are the full interactive lifecycle script, DPI/IME/forced GPU fallback/
ARM64 and owner visual review.

## 0.1.1 release (2026-12-28; published as `v0.1.1` from `2f5f727`)

### Implemented changes

- **Icons and branding (0.1.1).** The application icon is now the dark document
  with an ember lightning bolt from the supplied `rustypad.svg`
  (`assets/icon.svg`; regenerated `assets/icon-64/128/256.png`,
  `assets/rustypad.ico` and `assets/windows/rustypad.ico`). The title-bar brand
  mark uses the official RustyFiles default file icon `file.svg`
  (`assets/icons/file.svg`) instead of the removed `brand-mark.svg`.
  `scripts/generate-icon.ps1` renders the icon assets with Inkscape
  (`INKSCAPE_EXE` override).
- **Refreshed 0.1.1 screenshots.** All nine tracked images in
  `docs/screenshots/` were recaptured from the 0.1.1 build with isolated
  configs and made-up sample text (multilingual "Hello, World!" greetings,
  emoji code snippets and original ASCII cats): the hero pairs an isolated
  RustyFiles Add-ons preview with rustypad in the shared dark HyperGlass look;
  the light/dark/Black trio shows the same sample document; HyperGlass appears
  over an abstract colourful background and over a blurred RustyFiles window;
  the Russian Settings menu, Russian About dialog and English unsaved prompt
  were refreshed as well. README captions name 0.1.1 and the note
  identifies the sample text and local preview add-on card; the README keeps
  the lowercase "rustyfiles" wording while `RUSTYFILES_*` environment identifiers
  remain uppercase.
- **COM file dialogs and optional RustyFiles picker** (base in `50229b4`,
  refined by local 0.1.1 review/release commits). Open/Save As use COM
  `IFileOpenDialog`/`IFileSaveDialog` on a dedicated STA thread with owner
  HWND, localized title/filters, initial folder via
  `SHCreateItemFromParsingName` (`\\?\` stripped), Save As initial name,
  standard overwrite prompt, single result via
  `GetResult`/`GetDisplayName(SIGDN_FILESYSPATH)` + `CoTaskMemFree`. `Cargo.toml`
  enables `Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`, `Win32_Security`
  and `Win32_Security_Authorization` and removes `Win32_UI_Controls_Dialogs`;
  `windows` stays 0.62.2, third-party `Cargo.lock` pins are unchanged and no
  new crates were added. RustyFiles' optional per-user COM hook intercepts the
  dialogs: its picker appears when the user enabled its integration (still
  **not a documented add-on API**); the modern standard Windows dialog appears
  otherwise. Hook bypasses: `RUSTYFILES_WINDOWS_DIALOG=1` (truthy) and
  `RUSTYFILES_DIALOG_OFF=1` (any value); the source-verified hook DLL falls
  back to the real Windows dialog if its `--pick` helper fails or times out
  (not live-injected).
- **Environment variables are not modified.** The earlier
  `file_dialog::use_default_picker_session` (called at startup) cleared
  inherited `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE`, modeled on a RustyNotes test workaround. Source
  review showed a normal RustyFiles launch does not set those variables for
  add-on children and clearing them broke legitimate environment-isolated
  instances (the picker escaped to the default profile). The clearing was
  **removed**; rustypad leaves its environment untouched, including
  `RUSTYFILES_LOOK`, so the picker stays in the launching instance/config
  group. In an isolated config group with no running RustyFiles instance,
  `--pick` starts a picker-only RustyFiles process using that isolated config
  (documented and verified live).
- **Dialog failure handling.** `pick_open_file`/`pick_save_file` return
  `Result<Option<PathBuf>, FileDialogError>`; user Cancel is `Ok(None)`. COM
  initialization, thread start, `CoCreateInstance`, configuration, non-cancel
  `Show`, `GetResult` or `GetDisplayName` failures return `FileDialogError`, and
  `app.rs` shows a localized modal error (`FileDialogErrorTitle`/
  `FileDialogErrorMessage`, EN/RU) instead of silently doing nothing. A
  `ComGuard` balances `CoUninitialize`; new `unsafe` call sites have
  `// SAFETY:` comments; non-Windows returns `Ok(None)`.
- **Save through symbolic links and preserve file metadata** (base in
  `50229b4`, refined by local 0.1.1 review/release commits). `resolve_target`
  resolves symbolic links and junctions (canonicalizes parent folders, follows
  leaf links up to 64 hops, absolute/relative targets) and updates the resolved
  target in place; the link is never replaced or deleted. Existing Windows
  targets use `ReplaceFileW(resolved, temp, null, 0, null, null)` (temp in
  target folder, handle closed; flags 0); new/absent targets and non-Windows use
  sibling temp + rename. The single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden
  and system attributes in addition to DACL (SDDL via `icacls`/
  `GetNamedSecurityInfoW`), ADS and creation time. Hard links are broken by
  `ReplaceFileW` (other aliases keep old content; tested/documented).
  EFS/owner/SACL preservation is not claimed; EFS detection is not implemented.
  Dangling links are kept and saving through one creates the target when its
  folder exists; read-only target behind a link → `ReadOnly` (logical path);
  loops → `SymlinkLoop`; `ReplaceFileW` errors 2/5/32/33/1175/1176/1177 are
  mapped (2 → `Conflict(DeletedExternally)`, not `ParentMissing`; 5/32/33 →
  `PermissionDenied`; 1175/1176/1177 keep the temp with explicit EN/RU messages
  whose temp path is shown without `\\?\`/`\\?\UNC\` via `display_path` and
  worded "temporary file"/"во временном файле").
  `resolve_target` captures `logical_path` in the same resolution pass, so
  `DiskFingerprint.resolved_target` and `logical_target` both come from one
  resolution (at load one `resolve_target` call; after save from the final
  `second` `ResolvedTarget`), with no independent second parent resolution.
- **0.1.1 review fixes (round 1):**
  - A link retargeted to a **missing** target (or to a directory, or a changed
    junction parent) is now `ConflictKind::Retargeted` instead of
    `DeletedExternally`/`IsDirectory`, so "Save Again" cannot create a file at
    an unexpected new target. `DiskFingerprint` gained `logical_target`;
    `is_retargeted` distinguishes a deleted file/link (`DeletedExternally`)
    from a retargeted link; regression tests cover retarget to
    missing/directory, deleted symlink and junction retarget.
  - `ReadFileError::SymlinkLoop` has localized English/Russian messages for
    reading through symlink loops.
  - A Save As retarget race for a **different chosen path** now shows the
    localized `save_as_retargeted_message` error instead of offering Reload
    (which would load a foreign link target into the current document); a
    retarget of the document's own path keeps `Cancel` + `Reload from Disk`.
    The EN/RU strings and pure `is_retargeted`/retarget logic are
    unit/integration tested; the app branch
    (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
    actual race was not injected live, and the Save As retarget race itself is
    not automated.
  - `same_file_path` documentation matches the implementation: exact canonical
    existing identity (on-disk case/long name; distinct files in case-sensitive
    folders stay distinct), differing existence means different, and an
    ASCII-case-insensitive lexical fallback only when both paths are missing or
    cannot be canonicalized.
  - The single `ReplaceFileW` preservation test
    (`windows_replace_preserves_hidden_ads_acl_and_creation_time`) now also
    asserts hidden + system attributes in addition to DACL, ADS and creation
    time; there is no separate attribute test.
  - Known limits (honest, not overclaimed): link swap between final resolution
    re-check and `ReplaceFileW`/rename (no handle-relative NT APIs); external
    content change between second hash check and `ReplaceFileW` is best-effort;
    the absent-target rename can overwrite a concurrently appeared file; the
    temp inherits the folder ACL, so a kept 1175–1177 temp can be broader than a
    restrictive target DACL.
- **0.1.1 review fixes (round 2):** documentation/wording corrections (review
  history, public-path hygiene, single preservation test wording, coverage
  math, manual retarget steps, committed-state wording, typos) and optional LOW
  fingerprint hardening: `resolve_target` captures `logical_path` in the same
  pass so `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution (no independent second parent resolution). Final delta re-review
  confirmed before the local commit.
- **New EN/RU strings:** `ReadFileError::SymlinkLoop` read message,
  `save_as_retargeted_message`, `FileDialogErrorTitle`,
  `FileDialogErrorMessage` (plus earlier retargeted conflict and `Replace*`
  messages).

### Tests and checks actually run (2026-12-28)

- Local full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) **PASS** (re-verified):
  fmt `--check`, check, clippy `-D warnings`, tests, debug build, release
  build, `cargo audit` 0.23.0 exit 0 (0 vulnerabilities; two allowed
  unmaintained transitive-crate warnings `paste 1.0.15` RUSTSEC-2024-0436 and
  `ttf-parser 0.25.1` RUSTSEC-2026-0192).
- `cargo test --locked` reports **138 passed** = 81 unit + 35 `file_io` + 16
  `recovery` + 6 `startup`. `cargo test -- --nocapture` still prints **11
  `SKIP ... Windows error 1314`** lines, so **127 tests actually executed**
  locally = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`. **11
  file-symlink test bodies skipped locally** with explicit `SKIP` because this
  machine is non-admin and Developer Mode is off: dangling symlink, deleted
  symlink, symlink loop, retarget to directory, read-only target, retarget to
  missing, retarget existing, cross-folder symlink, relative symlink, Save As
  over symlink, symlink save. The helper panics/fails instead of skipping when
  `CI`/`GITHUB_ACTIONS` is set. **The 11 symlink bodies are still NOT verified
  locally.** The junction retarget test, hard-link test, the single
  `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`, asserting
  hidden and system attributes plus DACL, ADS and creation time), mapping/unit
  tests, i18n tests and recovery tests ran and passed locally.
- **Public CI and release tests:** CI run `52206337057` (push `main`, `2f5f727`)
  and release workflow run `52209788540` (tag `v0.1.1`) both ran
  `cargo test --locked` successfully. Because `file_symlink_or_skip` fails
  closed when `CI`/`GITHUB_ACTIONS` is set (GitHub Actions sets them), the 11
  symlink tests did not skip and ran there. Direct CI log text is not publicly
  accessible without GitHub sign-in (unauthenticated logs API 403; not
  bypassed), so this is inferred from the passing jobs, not read from the log.
- `test-recovery-e2e.bat` **PASS 8/8** (`E2E_RECOVERY_OK`).
- `package.bat` local build **PASS** (re-ran after the README/screenshot
  refresh): `dist\rustypad-0.1.1-x64.zip` **6,579,126 bytes**, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z. **Local build only —
  not official/public release values; must not be put in the catalog.** The
  earlier 6,579,007-byte / `07595d81...f7f9967` local candidate build is
  historical.
- `addon-check.bat`: exits 0; local readiness **Stage A PASS**; Stages B/C
  `[----]` because `dist\release-metadata.json` (the public release metadata)
  is not copied into `dist\` (the 0.1.1 catalog entry/patch do exist there).
- **Public release facts (verified via GitHub API):** release `v0.1.1` id
  `500278352`, published 2026-12-28T02:55:24Z, draft/prerelease false, author
  `github-actions[bot]`, 4 assets uploaded by `github-actions[bot]`: ZIP
  6,575,782 bytes / SHA-256 `dafd1863...0a1c6e`; `.sha256` 89 bytes digest
  `sha256:f9dd4f...b2b51`; `rustypad-256.png` 23,841 bytes digest
  `sha256:aa5542...a9e4`; `release-metadata.json` 626 bytes digest
  `sha256:773fc9...b3168f`. CI job `161439591345` success
  02:01:15–02:13:06Z; release `build` job `161450786533` success
  02:29:03–02:54:56Z (artifact `rustypad-release-bundle` 6,587,390 bytes);
  `publish` job `161460841190` success 02:55:02–02:55:26Z.
- **Catalog real run:** `prepare-addon-entry.ps1` first real run failed due to
  a verification-dir bug (`git apply` inside the project worktree silently
  skipped the patch); fixed (`+26/-4`: `git init` verify temp dir, non-zero
  fails, rejects `Skipped patch`; no offline harness in repo). Live run exit 0
  generated `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`),
  `dist\addons.json.new` / identical `dist\addons.json` (91,383 B, SHA-256
  `A8D7EE08...3A054`, 25 entries, `rustypad` index 23, only entry 23 differs),
  `dist\addons.patch` (3,457 B, SHA-256 `6EDC110D...894F47D`, 42 lines, two
  hunks, applies with `-c core.autocrlf=false`), `dist\PR_TITLE.txt`
  (`rustypad in the add-on list is 0.1.1`); updated entry version 0.1.1,
  URL/sha256 `dafd...0a1c6e`/size 6575782, icon `.../v0.1.1/rustypad-256.png`,
  4 raw `v0.1.1` screenshots, other fields preserved. Owner-supplied VirusTotal
  link:
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (hash matches the published ZIP; agents cannot inspect the JS results page).
  `dist\PR_BODY.md` was written by the orchestrator with the real VirusTotal
  link, CI/release run links, ZIP SHA-256/size and the upstream test results.
- **Upstream catalog tests with the updated entry (2026-12-28, PASSED):** in a
  separate clone `.agent/upstream-rustyfiles` at upstream `fc23e843` with
  `dist/addons.patch` applied via `git -c core.autocrlf=false apply` (working
  tree only `M addons.json`; 91,383 bytes, SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`,
  byte-identical to `dist/addons.json.new`):
  `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0
  failed, 0 ignored** (2907 filtered out); `cargo test -p rf-app --lib
  who_made_an_addon --locked` exit 0 — **1 passed, 0 failed, 0 ignored** (2919
  filtered out). Warnings were pre-existing upstream only; these are generic
  catalog checks, not rustypad-specific URL/SHA-256/size assertions. Evidence:
  `.agent/reports/upstream-catalog-tests-0.1.1.md`, logs
  `upstream-catalog-addons-page.log` and `upstream-catalog-who-made.log`.
- Independent review history: round 1 on base `50229b4` — **APPROVE WITH
  FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale
  0.1.0/0.2.0 version/docs, LOW 4–9/NIT 10; fixes included above). Round 2 on
  the full v0.1.1 candidate — **APPROVE WITH FIXES** (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed, final delta re-review confirmed before the local commit.
  No broader approval verdict is claimed; residual risk: the 11 symlink tests
  could not execute locally. `save_as_retargeted_message` EN/RU strings and the
  pure `is_retargeted`/retarget logic are unit/integration tested; the app
  branch (`is_open_document_path`/`handle_save_error`) is code-inspected only,
  the actual Save As retarget race was not injected live, and that race test
  itself is not automated.

### Live dialog checks (2026-12-28; isolated `RUSTYPAD_CONFIG_DIR`)

Evidence in ignored `.agent/reports/live-dialog-*` and `.agent/*.ps1`:
- Hook ON, normal running RustyFiles: Open EN/RU, Save As EN opened the
  RustyFiles picker in the running session; owner disabled while modal,
  foreground picker; Escape closes; owner re-enabled and alive. **PASS.**
- Hook OFF: `RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN and
  `RUSTYFILES_DIALOG_OFF=1` Open showed the standard modern Windows `#32770`
  dialog in rustypad; modal/Escape/re-enable. **PASS.**
- Save As via the RustyFiles picker: new `copy.txt` created with typed content,
  original unchanged; overwriting existing `note.txt` required the confirm
  prompt (second Enter) then saved. **PASS.**
- Open existing file via picker: clicked the second file row + Select → title
  changed to `second.txt - rustypad`, dialog closed, app enabled. **PASS.**
- Cancel + focus restoration: clean Untitled, Save As picker, Cancel → title
  stays Untitled, owner enabled/foreground; typing `a` without reactivation gave
  `*Untitled` and recovery snapshot text `a`. **PASS.**
- Unicode + spaces: folder `папка с пробелами и ёлкой`, files `первый файл.txt` /
  `второй файл.txt`; Open picker in the Unicode folder, clicked row/second file
  → title `второй файл.txt`, typed `x`; Save As `новый файл с пробелами.txt`
  created with content `xtwo`, original unchanged `two`. **PASS.**
- Recovery during dialog: typed `recovery during dialog`, opened Save As picker,
  snapshot created while dialog open (matching text, version 1); Escape closed,
  foreground owner; snapshot persisted; kill + relaunch offered snapshot; Enter
  restore preserved text in a new-pid snapshot. **PASS.**
- Isolated env (`RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` set): picker opened as a NEW picker-only
  RustyFiles process (not the owner's running session); config files created
  only in the isolated temp config; normal sessions untouched; selected
  `second.txt` → title `second.txt - rustypad`. **PASS** (proves no env
  clearing and also exercises the picker-only/no-running-instance-in-group
  path).
- Not live-simulated: RustyFiles hook available but its helper unavailable —
  source-verified DLL fallback to the standard Windows dialog; changing the
  global hook/sidecar is out of scope. The dialog-error modal path is verified
  by unit tests/code inspection, not by an injected COM failure. The standard
  Windows dialog's Unicode/spaces path was not separately automated (picker
  Unicode/spaces and CLI/save cover Unicode).

### Isolated RustyFiles stand (2026-12-28; local fixture, not the published 0.1.1 release)

Custom automation in ignored `.agent/` on the isolated `dist\test-addon` copy
and separate configs (`RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_ADDONS_MANIFEST`,
`RUSTYFILES_MULTI_INSTANCE=1`, `RUSTYPAD_CONFIG_DIR`):
- Public v0.1.0 install via the public HTTPS entry `dist\addons-entry.json`
  (0.1.0, SHA `d1d6b8…`, size 6528740): installed.json 0.1.0, exe in isolated
  config `addons\rustypad\0.1.0`. **PASS.**
- Open public 0.1.0 through RustyFiles, typed unsaved `update recovery test`;
  recovery snapshot created in isolated rustypad config; appearance settings
  file planted `{"appearance":"local","theme":"dark","word_wrap":false}` before
  update. **PASS.**
- **Local update simulation** 0.1.0 → 0.1.1 via a local manifest pointing at
  `dist\rustypad-0.1.1-x64.zip` (local build): Update → installed.json 0.1.1;
  old 0.1.0 folder removed; `settings.json` bytes preserved; recovery snapshot
  preserved; new 0.1.1 exe present. **PASS (local simulated update only, not a
  verified public update).**
- Open 0.1.1 via RustyFiles: new exe launched; recovery dialog offered old
  snapshot; Enter restore → new-pid snapshot with same text `update recovery
  test`, title `*Untitled`; `look.json` present/valid in isolated addons folder.
  **PASS.**
- Remove via RustyFiles while 0.1.1 ran with unsaved text: process force-ended,
  add-on folder removed, settings.json preserved, recovery snapshot preserved.
  **PASS.**
- Standalone extracted 0.1.1 after Remove with isolated config: recovery
  offered, Enter restored text; opened Unicode+space file
  `заметка с пробелами.txt`, typed `!`, Ctrl+S saved `!start`, title clean;
  standalone save/open works. **PASS.**
- Appearance sync: extracted 0.1.1 in standard add-on layout
  (`addons\rustypad\0.1.1\rustypad.exe` + `addons\look.json`), fresh config
  (follow default), launched without `RUSTYFILES_LOOK`; dark look center pixel
  sampled `27,27,27`; edited `look.json` to light → `255,255,255` after ~1.3 s.
  **PASS.**
- Default-editor integration is not implemented (upstream limitation), so no
  integration test exists; the `text_editor_path` manual workaround is
  documented (upstream spawn failure only logs a warning); the owner's Zed
  setting was untouched.
- The full owner-guided `scripts\test-addon-lifecycle.bat` was **not** run end
  to end; the automated stand covered the equivalent 0.1.0
  install/open/update/remove/recovery/standalone steps. **A real public
  0.1.0 → public 0.1.1 update is NOT verified** (the stand used a local 0.1.1
  ZIP) and now needs to be repeated with the published 0.1.1 release in an
  isolated stand; public HTTPS install/Open/live look/Remove with the published
  0.1.1 package is also still unverified. The local fixture/simulation must
  not be called a verified public update.

### Upstream audit (2026-12-28, upstream-guardian)

Full details in ignored `.agent/reports/upstream-audit-0.1.1.md` and the
follow-up public-release check `.agent/reports/upstream-audit-0.1.1-public.md`
(2026-12-28T03:09:52Z, snapshots `.agent/upstream/addons.json`,
`.agent/upstream/addons.md`; summary in `docs/UPSTREAM_TRACKING.md`). The
follow-up found `main` **unchanged** at `fc23e843...` (0 commits since the
earlier audit), `docs/addons.md` and `addons.json` byte-identical (25 entries,
`rustypad` 24th index 23, still 0.1.0, last `dockplay`), latest stable
`v1.3.4`, latest prerelease `v1.3.5-beta.3`; no mandatory adaptation for
0.1.1.
- Upstream `main` = `fc23e84318373ce685a0fcde589f24454ef63ece`
  (2026-12-27T22:10:11Z, "rustyfiles 1.3.5-beta.3"); previous baseline
  `b7be8850`; 15 commits since with **zero net `.rs` changes** (translations,
  macOS Cyberduck drop fix, version bump, merge). Stable `v1.3.4`
  (2026-12-24T18:21:28Z); latest prerelease `v1.3.5-beta.3` (id 500077607,
  published 2026-12-27T22:32:57Z); workspace version `1.3.5-beta.3`;
  `rf-gpui` pin `99997d0a…` unchanged; `rf-glass` source unchanged.
- `docs/addons.md` unchanged since `52ab3c6c` (169 lines, sha256
  `6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`);
  `addons.json` byte-identical to baseline (91,383 bytes, sha256
  `8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
  entries, rustypad 24th index 23, last `dockplay`). No add-on contract or
  `look.json` change; no mandatory adaptation for 0.1.1.
- PR #7018 complete discussion: merged 2026-12-27T21:05:44Z (merge commit
  `c4f5c954`), formatting commit `471d0a4c`, 3 issue comments, 0 reviews, no
  follow-up after merge. Maintainer feedback: source at `v0.1.0` clean;
  VirusTotal link required for a new ZIP; next version should resolve symbolic
  links first and use `ReplaceFileW` for existing files so links and hand-set
  permissions survive; next catalog update must change version, URL, SHA-256
  and size in the existing entry and include the new VirusTotal link in the
  PR; new community add-ons are marked experimental.

### RustyFiles Settings / default-editor integration (not implemented)

There is **no generic add-on settings/actions/editor registration** in the
public add-on contract (`AddonInfo` has only id, name, version, license, source,
files, extension, experimental, by, author, icon, summary, description, usage,
locales, screenshots, uninstall). Settings pages are hardcoded for five
first-party add-ons (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`,
`hyperdrive`); `has_settings("rustypad") == false`; community add-ons get
generic row actions only. Quick Share's settings/context patches require
upstream changes and are not upstream. **Do not claim RustyFiles → Add-ons →
rustypad → Settings exists or is implemented.**

Existing editor configuration: `Settings.text_editor_path` in
`%APPDATA%\rustyfiles\settings.toml`; UI Settings → System → Tools → Text
editor (F4) with options + Browse + Automatic; empty means `notepad.exe`.
`EditFiles` (F4/toolbar/command palette) calls
`workspace::edit_in_text_editor(paths, text_editor_path)`: `notepad` gets one
process per file (max 20); any other program gets **all selected paths in one
process**, cwd = first file's folder, **no** `--theme`/`--lang`/
`RUSTYFILES_LOOK`; spawn failure only `log::warn!` (no UI/fallback). It is also
used by "Edit settings file". File types rules (`OpenRule`, raw paths) are
separate; RustyFiles never changes Windows associations. The owner currently
has Zed configured and it must not be silently replaced.

Desired UX evaluation: Approach A (official add-on integration) is false;
Approach B (existing editor configuration) is a **partial manual workaround
only** — the user can explicitly pick Settings → System → Tools → Text editor
(F4) → Browse → `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe`
for installed RustyFiles copies (the `current` junction is created only for
installed copies, not portable/`RUSTYFILES_CONFIG_DIR` copies; a versioned path
breaks after updates); optional File types rule for `.txt` also stores a raw
path; multi-select F4 opens only the first file because rustypad accepts only
one path (extra positional arguments ignored); no theme/lang args, but
rustypad's standalone look lookup works in the standard add-on layout.
Approach C (upstream enhancement) is required for an "Add-ons → rustypad →
Settings → Use rustypad as the default text editor" page/toggle: hardcoded
rustypad settings page like inalterm PR #2969 or a generic editor role,
add-on-aware `edit_in_text_editor`, cleanup on Remove, optional add-on tokens
in `open_rules`. Technical proposal recorded in `docs/INTEGRATION.md` §3.2;
not implemented, no maintainer contact or PR; v0.1.1 does not implement
default-editor integration.

### Catalog update (real run 2026-12-28; PR #7111 merged 2026-12-28T15:08:44Z; catalog lists 0.1.1)

`scripts/prepare-addon-entry.ps1` rewritten (and fixed during the real run):
fetches latest upstream `addons.json`, finds exactly one `rustypad` entry,
replaces it in place preserving unrelated entries/formatting/key order/`author`/
`by`/`experimental`/`source`/`summary`/`description`/`usage`/`locales`/extra
fields; updates only `version`, `files.x64.url`/`sha256`/`size`, and
icon/screenshots tag URLs when they use the same repository release layout;
validates semantics and byte identity outside the entry; writes
`dist\addons-entry.json` (exact updated entry), `dist\addons.json.new`,
`dist\addons.patch`; validates patch apply byte equality; fails on
missing/duplicate entry or unchanged catalog; keeps every public release
provenance check. Optional `-UpstreamAddonsPath` is offline verification only
(release provenance still requires the public GitHub release). Earlier
offline mock test against the audit `addons.json`: **93 PASS / 0 FAIL across 7
scenarios** under PS 5.1 and 7.7.1. **First real run failed** due to a
verification-dir bug: `git apply` inside the project worktree silently skipped
the patch. Fixed (`+26/-4`: temporary verify dir runs `git init --quiet`,
non-zero exit fails, `Skipped patch` rejected; no offline harness exists in the
repo). **Live run (`powershell -NoProfile -ExecutionPolicy Bypass -File
scripts\prepare-addon-entry.ps1`) exit 0** against the real `v0.1.1` release;
verified release author/uploaders/assets, metadata, downloaded ZIP size
6,575,782 / SHA-256 `dafd1863...0a1c6e` / root files / MZ / icon; replaced the
existing entry in place. Generated gitignored `dist\` files (UTF-8 no BOM, LF):
`dist\addons-entry.json` 2,498 bytes (SHA-256 `A41A8FBE...50F3AB`);
`dist\addons.json.new` and identical `dist\addons.json` 91,383 bytes (SHA-256
`A8D7EE08...3A054`; 25 entries, `rustypad` index 23, only entry 23 differs);
`dist\addons.patch` 3,457 bytes (SHA-256 `6EDC110D...894F47D`; 42 lines, two
hunks `@@ -793,7 +793,7 @@` and `@@ -801,20 +801,20 @@`; applies cleanly outside
a Git repo with `-c core.autocrlf=false`, reproduces `addons.json.new`
byte-identically; local Git has `core.autocrlf=true`); `dist\PR_TITLE.txt`
(`rustypad in the add-on list is 0.1.1`); `dist\PR_BODY.md` prepared by the
orchestrator. Updated entry: version `0.1.1`, x64 URL
`https://github.com/thebefast6239/rustypad/releases/download/v0.1.1/rustypad-0.1.1-x64.zip`,
SHA-256 `dafd1863...0a1c6e`, size `6575782`, icon `.../v0.1.1/rustypad-256.png`,
4 raw `v0.1.1` screenshots; other fields preserved. Owner-supplied VirusTotal
link for the published ZIP:
<https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
(hash matches; verdict not inspected by agents). PR title:
`rustypad in the add-on list is 0.1.1`.

**Catalog PR #7111 (opened 2026-12-28, MERGED 2026-12-28T15:08:44Z):**
<https://github.com/gelenmedya/rustyfiles/pull/7111> — state closed, merged
true, merged by maintainer `gelenmedya` at 2026-12-28T15:08:44Z; created
2026-12-28T03:48:11Z; head branch `thebefast6239:update-rustypad-0.1.1`, head
commit `5627d0a4081a8ceda9063e9bba89e826ce5f38a3` ("Add files via upload"); base
`main` `fc23e843`; changed files: only `addons.json` (+9/-9). Merge commit
`9af801044d017ae152193ebc77310580fc39a352` (parent `713e7158` + head `5627d0a`)
changed only `addons.json`, +9/-9; 0 review comments, 0 review submissions, 1
issue comment. Maintainer comment 2026-12-28T15:09:04Z: "Merged, thank you. I
read the changes since 0.1.0 and the zip matches the hash. It's in Settings >
Add-ons now." The catalog now lists rustypad **0.1.1** as experimental
(upstream `addons.json` entry equals `dist/addons-entry.json`: version 0.1.1,
experimental true, by community, author thebefast6239, x64 URL/SHA-256
`dafd1863...0a1c6e`/size 6575782, icon + 4 `v0.1.1` screenshots).

Historical pre-merge PR state (2026-12-28): the PR's CI run `52219521222`
(event `pull_request`, head `5627d0a`) had failed overall only because the
pre-existing upstream `deny` job failed on other PRs too — `check-linux`,
`build-arm64`, `check-linux-app`, `test` (Windows workspace tests) and `build`
succeeded; `deny` (`EmbarkStudios/cargo-deny-action@v2`) failed, unrelated to
rustypad (unrelated PR #7112 showed the same pattern; PR #7090's description
noted it; exact log text requires GitHub sign-in).

Fresh upstream check 2026-12-29: `main` =
`fecd741a94603deda796feb9a04ae74f13cfcd16` (2026-12-29T01:14:20+03:00, "Merge
pull request #7237 from gad-ass: RustyTree joins the add-on list");
`addons.json` 107,547 bytes, SHA-256
`F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
entries, `rustypad` still index 23 (last `rustytree`), and the rustypad entry
is exactly equal to `dist/addons-entry.json`. `docs/addons.md` changed: now
171 lines, 10,612 bytes, SHA-256
`BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; one
added rule: RustyFiles puts a Start-menu shortcut named after the entry's
`name` (user can turn it off), so `name` must be a valid file name and add-ons
must not create their own Start/HyperSearch shortcut. No impact on rustypad
(`name` is `rustypad`; the app creates no shortcut). Releases API was
rate-limited (403) on this quick check; latest stable/prerelease were not
re-queried on 2026-12-29.

### Pending for 0.1.1 post-merge verification

1. **Done:** owner pushed `main` (`origin/main` = tag `v0.1.1` = `2f5f727`;
   local `main` is now 3 docs commits ahead: `0168aa1`, `be6283e`, `b679e91`,
   not pushed; no agent push); public CI run `52206337057` success (the 11
   file-symlink tests ran there per the fail-closed helper; direct log text
   requires GitHub sign-in). Owner pushed tag `v0.1.1`; release workflow run
   `52209788540` both jobs success; release `v0.1.1` (id `500278352`, "rustypad
   0.1.1", published 2026-12-28T02:55:24Z) has 4 assets uploaded by
   `github-actions[bot]`, ZIP 6,575,782 bytes SHA-256 `dafd1863...0a1c6e`;
   `release-metadata.json` `origin: github-actions`; not a full rerun after
   publish.
2. **Done:** owner uploaded the published ZIP to VirusTotal and supplied the
   link (hash matches); `scripts\prepare-addon-entry.ps1` fixed during the real
   run and live run exit 0 generated the updated entry/patch in gitignored
   `dist\` (see above).
3. **Done:** upstream catalog tests with the updated entry passed in a separate
   clone with `dist/addons.patch` applied — `cargo test -p rf-app --lib
   addons_page --locked` 13 passed / 0 failed / 0 ignored (2907 filtered out);
   `cargo test -p rf-app --lib who_made_an_addon --locked` 1 passed / 0 failed /
   0 ignored (2919 filtered out); evidence in
   `.agent/reports/upstream-catalog-tests-0.1.1.md`.
4. **Done (owner):** catalog PR
   [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged by
   maintainer `gelenmedya` 2026-12-28T15:08:44Z (merge commit `9af80104`; only
   `addons.json`, +9/-9); the catalog now lists 0.1.1 (experimental) in
   Settings → Add-ons; maintainer comment 2026-12-28T15:09:04Z confirmed the
   changes since 0.1.0 and that the ZIP matches its hash.
5. **Pending post-merge verification:** verify public HTTPS install/Open/live look/Remove
   with the published 0.1.1 package and a real public 0.1.0 → 0.1.1 update in
   an isolated stand; complete owner manual items in `docs/MANUAL_TESTING.md`
   (full interactive `test-addon-lifecycle.bat`, DPI 125/150%, physical
   Cyrillic/IME, forced GPU/old-Windows fallback, owner visual review of
   icons/screenshots, ARM64).
6. Keep `v0.1.0` and `v0.1.1` tags/releases immutable; do not full-rerun
   `release.yml` after publishing; agents never push/tag/publish/contact the
   maintainer; local `main` ahead of `origin/main` by 3 docs commits
   (`0168aa1`, `be6283e`, `b679e91`) not pushed.

## 0.1.0 released status and acceptance history (2026-12-27)

The 0.1.0 release facts below are historical and unchanged by the 0.1.1 work.

- **Clean-history public release.** Public repository
  `thebefast6239/rustypad` (`main` = 3 commits, `31ceda6` at release, tag
  `v0.1.0`; no owner guides in history) passed CI (run `52125419364`) and the
  two-job release workflow (run `52125424062`, both jobs success). Release
  `v0.1.0` (id `499676540`) was published 2026-12-27T15:06:22Z by
  `github-actions[bot]` with four assets: `rustypad-0.1.0-x64.zip`
  (6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`),
  `.sha256`, `rustypad-256.png`, `release-metadata.json`. 0.1.0 tests: 115
  passed (75 unit + 18 `file_io` + 16 `recovery` + 6 `startup`).
- **Catalog listing accepted.** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog", author `thebefast6239`, head `f7e915ac`, only
  `addons.json`, +27/-0) was merged by maintainer `gelenmedya` on
  2026-12-27T21:05:44Z; merge commit `c4f5c954`. Maintainer commit `471d0a4c`
  reformatted only whitespace (6→2 spaces) and apostrophe escaping; parsed JSON
  identical. rustypad 0.1.0 is listed as `experimental` (like every new
  community add-on) with version 0.1.0, MIT, community, author thebefast6239,
  release URL, SHA-256 `d1d6b8dc…880bd`, size 6528740, icon + 4 screenshots, no
  `uninstall`, no `locales`; 24th of 25 entries (index 23), last `dockplay`
  (PR #6876).
- **Maintainer review and requests (PR #7018).** Source at `v0.1.0` clean
  (disk, registry read-only, no network, vendored renderer one-line diff); ZIP
  hash matches GitHub's; VirusTotal link required (owner supplied
  `https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`;
  scan showed no detections); for the next version resolve symbolic links first
  and use `ReplaceFileW` for existing files with regression tests; next catalog
  update changes version/link/SHA-256/size in the existing entry and includes
  the new VirusTotal link; PR title style per `docs/addons.md`; Discord invite
  (owner-only optional; agents do not contact).
- **0.1.0 dialog gap (historical).** RustyFiles' Open/Save picker is delivered
  through a per-user COM hook for `IFileOpenDialog`/`IFileSaveDialog` (not a
  documented add-on API). 0.1.0 used legacy `comdlg32` dialogs, which the hook
  did not intercept, so the standard Windows dialog appeared. Addressed in
  0.1.1 (released; see above).
- **0.1.0 save behavior (historical).** 0.1.0 `write_text_file` wrote a sibling
  temp file and renamed it over the target; on Windows that replaced symbolic
  links themselves and lost hand-set permissions/ACLs/hidden attributes/ADS/
  creation time. Addressed in 0.1.1 (released; see above).
- **0.1.0 first local package and catalog artifacts (historical).** Local
  package `dist\rustypad-0.1.0-x64.zip` (6,528,611 bytes, SHA-256
  `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`,
  `origin: local-build`, never catalog provenance). Final 0.1.0 catalog
  entry/patch generated from the public release with script fixes `0635357`
  (CRLF/ZIP hardening) and `073a5c4` (single backslash paths): `dist\addons-entry.json`
  (2,699 B, SHA-256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`),
  `dist\addons.patch` (3,165 B, SHA-256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`;
  38 lines, hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `dist\addons.json.new` (90,073 B, SHA-256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries: 23 upstream unchanged + rustypad appended), applied cleanly at
  upstream `f93bce69` and `c34d2e7c` (`addons.json` 23 entries, 87,291 B,
  SHA-256 `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`,
  last `rusty-rdc`). Those are now stale 0.1.0 artifacts.
- **0.1.0 verification history.** Public HTTPS install/Open/live look/Remove +
  recovery restore verified in an isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2`; upstream catalog tests with the final 0.1.0
  entry 13/13 at `f93bce69` and `c34d2e7c` (`who_made_an_addon` 1/1 each;
  earlier 13/13 at `fc08c41`); upstream audit at `fc08c41` (optional `locales`,
  no mandatory adaptation); fresh checks 2026-12-27 21:25–21:33 and 21:48–21:51
  UTC (`b7be8850` unchanged; `addons.json` 25 entries, last `dockplay`;
  `docs/addons.md` unchanged since `52ab3c6c`); installed main RustyFiles later
  observed as `1.3.5-nightly.20261227.ga6a400d`. Historical pre-clean release
  runs `52118822362`/`52118855807` are not provenance.
- **Local Git history.** Tag `v0.1.0` = `31ceda6`. Post-tag local commits
  `0635357`, `073a5c4`, `2f50c1d`, `d674dd6`, `50229b4` plus the 0.1.1
  review/release commits are not in the published 0.1.0 archive; they were
  later published as part of the `v0.1.1` release (tag `v0.1.1` = `2f5f727`).
  At the 0.1.0 release check local `main` was ahead of `origin`; on 2026-12-29
  local `main` is 3 docs commits ahead of `origin/main`: `0168aa1`, `be6283e`,
  `b679e91` (not pushed).

## Implemented

### RustyFiles integration

- `look.json` v1 reader/watcher (`src/look.rs`): all fields (`version`, `theme`,
  `theme_setting`, `language`, `accent`, `font`, `text_percent`, `material`,
  `glass` five values, all 16 semantic `colors`), `#RRGGBB`/`#RRGGBBAA`,
  path via `RUSTYFILES_LOOK` or two folders above the exe, byte-comparing 500 ms
  watcher robust to atomic replacement, missing/empty/corrupt/future files,
  unknown fields/values.
- Appearance resolver (`src/theme.rs`): Follow RustyFiles default; explicit
  local theme override (System/Light/Dark/Black) reversible from Settings;
  priority local > look.json > CLI > system > defaults; old 0.1.0 settings never
  block following; real Light/Dark/Black/System palettes with alpha composition
  and RustyFiles `glass_washes` surface scaling.
- Window materials (`src/materials.rs`): Solid, Mica, Mica Alt, Acrylic (real
  DWM backdrops, dark-mode attribute synced with theme), HyperGlass via pinned
  `rf-glass` git rev `d8a815dac73a374ae00fd76a747cae0e1d870ca8`; starting state
  keeps Mica/Solid, Running makes GPUI transparent, failure falls back to
  Acrylic/Solid; detaches on material change/window close.
- Vendored `vendor/gpui_renderer_d3d11` (official 0.3.0, Apache-2.0) with the
  single-line topmost composition target fix (documented, matches rf-gpui) so
  HyperGlass runs on official GPUI 0.3.0 + gpui-component 1.1.0.
- Fonts/scaling: UI font from `look.json` with installed fallback, separate
  mono editor font, `text_percent` 87/93/100/112/125 scaling with measured
  localized menus and scaled dialogs/status/buttons.
- Localization (`src/i18n.rs`): all fixed UI strings in English and Russian,
  English fallback for other languages, localized file errors and native dialog
  labels, live switching without restart/document loss; recovery failure
  strings EN+RU (`RecoveryStatusFailed`, `RecoveryCleanupFailed`,
  `RecoveryRestoreFailed`, `RecoveryDiscardFailed`, `RecoveryCloseWarning`).
- CLI (`src/cli.rs`): `--theme system|light|dark|black`, `--lang <code|system>`,
  `--open <path>`, `--`, file path, spaces/Unicode/Cyrillic/relative paths,
  unknown flags ignored, safe ambiguous-value strategy.
- Settings (`src/settings.rs`): `%APPDATA%\rustypad\settings.json`, legacy
  `%APPDATA%\RustyPad\settings.json` fallback, `RUSTYPAD_CONFIG_DIR` override;
  no document text stored.
- Local recovery (`src/recovery.rs`, `src/app.rs`) — pre-release hardening:
  - `recovery::remove_all` removed; no folder-wide deletion anywhere. Restore
    and Discard touch only the offered snapshot via `remove_record_checked`
    (canonical `recovery-<pid>-<stamp>.json`, filename pid/stamp must match the
    JSON, version 1, exact record equality; missing/mismatch/corrupt/future
    files preserved). Other live/dead instances, corrupt/future/mismatched/
    non-canonical files and unrelated files are untouched.
  - `read_record` validates the canonical filename (digits only, no leading
    zeros) + pid/stamp match + version 1. Snapshot v1 schema unchanged
    (`version`, `pid`, `stamp`, `saved_at_ms`, `original_path`, `encoding`,
    `line_ending`, `text`). Empty text is readable but never offered.
  - `write_record` (atomic temp+rename; timer snapshots) and
    `write_record_synced` (+ `sync_all`; restore handoff and pre-prompt flush).
  - Safe restore handoff (`handoff_restore`): writes and `sync_all`-flushes the
    restored document's new snapshot (current pid/stamp; text/encoding/line
    ending copied; `original_path: None`) **before** checked-removing the
    offered source. Returns `RestoreHandoff { new_path, source_removed,
    source_cleanup_error }`; missing/changed source is benign; removal I/O
    error is surfaced and retried while the restore still succeeds. Rejects
    empty text or colliding path before disk. Handoff write failure keeps the
    dialog open with an inline localized danger error; source/document/editor/
    session untouched.
  - Timing: 900 ms trailing debounce after typing stops + a single 2 s
    max-interval watchdog during continuous typing (no leading write on the
    first keystroke). Writes are synchronous on the UI thread in 0.1.0.
  - `flush_recovery_sync` before every unsaved prompt (window close and menu
    New/Open/Exit): rewrites synced when dirty/failed or the recorded snapshot
    file is missing; `session_path` updated only after a successful write;
    failures keep the previous snapshot, `dirty` and `write_failed`.
  - Surfaced failures: status bar danger label `Recovery copy not saved` /
    `Копия не сохранена` when modified and a write failed; `Old recovery copy
    not removed` / `Старая копия не удалена` for cleanup failures (own/pending
    source or startup stale-temp cleanup); unsaved prompt appends
    `RecoveryCloseWarning`; recovery dialog shows inline danger errors for
    Restore/Discard I/O failures. No document text/paths in any message.
  - Discard removes only the offered record (I/O error keeps the dialog open);
    Not Now/Escape keeps it. One dead snapshot is offered per start; siblings
    are preserved for later starts; multiple processes are allowed.
  - `pending_source` retries checked removal of a source not removed during
    handoff on the next successful snapshot write/clear.
  - Startup `cleanup_stale_temps` / `cleanup_stale_temps_in`: only canonical
    `recovery-<pid>-<stamp>.json.tmp` of dead PIDs; complete valid non-empty
    dead-owner temp promoted when no final or final is older; redundant older
    temp removed when final valid and `saved_at_ms >=`; partial/corrupt/empty/
    future/mismatch temp and corrupt/future/mismatched final preserved;
    failures counted (`TempCleanupReport { promoted, removed, failed }`) and
    shown as a status warning until the next start.
  - Lifecycle: save success/load/New/discard/clean close clear only own session
    snapshot + pending source, never offered/sibling snapshots.
- Base editor (MVP preserved): New/Open/Save/Save As/Exit, editing, clipboard,
  Undo/Redo, Unicode/Cyrillic/emoji, UTF-8/BOM, CRLF/LF preservation, atomic
  saves, external-change conflict dialog, read-only/binary/encoding errors,
  16 MB read limit, Word Wrap, status bar, native dialogs (0.1.0 used legacy
  `comdlg32`; 0.1.1 uses COM `IFileOpenDialog`/`IFileSaveDialog`,
  resolves symbolic links/junctions and uses `ReplaceFileW` for existing files
  — see "0.1.1 release" above).

### 0.1.1 changes (released 2026-12-28; base commit `50229b4` plus 0.1.1 review/release commits; tag `v0.1.1` = `2f5f727`)

- `src/file_dialog.rs`: COM `IFileOpenDialog`/`IFileSaveDialog` dialogs;
  `pick_open_file`/`pick_save_file` return `Result<Option<PathBuf>,
  FileDialogError>`; `ComGuard`; no environment mutation (the earlier
  `use_default_picker_session` clearing was removed); `// SAFETY:` comments.
- `src/file_io.rs`: `resolve_target`, symlink/junction-aware saving,
  `ReplaceFileW` for existing Windows targets, `DiskFingerprint.resolved_target`
  + `logical_target`, `is_retargeted`, `ConflictKind::Retargeted` (including
  retarget to missing/directory and junction retarget), `same_file_path`,
  `SaveError::SymlinkLoop`, localized `ReadFileError::SymlinkLoop`,
  `ReplaceRemoveFailed`/`ReplaceMoveFailed`/`ReplaceIncomplete`.
- `src/app.rs`: retargeted-link conflict dialog (Cancel + Reload from Disk
  only), `same_file_path` for the same-document check, localized modal
  file-dialog error, `save_as_retargeted_message` for a different chosen path.
- `src/i18n.rs`: EN/RU retargeted title/message, `ReadFileError::SymlinkLoop`,
  `save_as_retargeted_message`, `FileDialogErrorTitle`/`FileDialogErrorMessage`,
  messages for the new save errors.
- `Cargo.toml` / `assets/windows/rustypad.rc`: version 0.1.1 (`0,1,1,0`);
  explicit `Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`,
  `Win32_Security`, `Win32_Security_Authorization`; removed
  `Win32_UI_Controls_Dialogs`. `Cargo.lock` root rustypad 0.1.1; third-party
  pins unchanged.
- `tests/file_io.rs`: 35 test functions (24 executed locally; 11 file-symlink
  bodies skipped locally); `tests/startup.rs` fixture updated for the
  fingerprint fields. Fingerprint hardening: `resolve_target` captures
  `logical_path` in the same pass; `DiskFingerprint.resolved_target` and
  `logical_target` both come from one resolution (load: one `resolve_target`
  call; after save: the final `second` `ResolvedTarget`).
- `scripts/prepare-addon-entry.ps1`: rewritten to replace the existing entry
  in place; fixed during the real run (`git init` verify dir, rejects `Skipped
  patch`); live run exit 0 against the real `v0.1.1` release generated the
  updated entry/patch in `dist\` (see above).
- Verification and remaining work: "0.1.1 release" above.

### Packaging, CI, scripts, docs

- `package.bat` builds catalog-shaped `dist\rustypad-<version>-x64.zip` (root
  `rustypad.exe`, README, LICENSE, THIRD_PARTY_NOTICES), `.sha256`,
  `rustypad-256.png`, local `package-manifest.json`; verifies ZIP entries, MZ
  header, icon 256×256, hash/size. Current 0.1.1 local build (re-run
  2026-12-28 after the README/screenshot refresh):
  `dist\rustypad-0.1.1-x64.zip`, **6,579,126 bytes**, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z (**local only — never
  for catalog**; the earlier local candidate build 6,579,007 bytes
  `07595d81...f7f9967` is historical). Historical 0.1.0
  local build (2026-12-27): `dist\rustypad-0.1.0-x64.zip`, 6,528,611 bytes,
  SHA-256 `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`
  (local only).
- `.github/workflows/release.yml` (rewritten; the previous file was invalid
  YAML — a here-string terminator at column 0 inside a `run: |` block, PyYAML
  failed at line 161):
  - Trigger `push` tags `v*.*.*` only; top-level `contents: read`; concurrency
    `release-<tag>` with `cancel-in-progress: false`; main pushes never
    publish.
  - Job `build` (`contents: read`, `windows-latest`): checkout v4.2.2 with
    `persist-credentials: false`; Rust 1.100.0; cache v4.2.3 key suffix
    `audit-0.23.0`; install/verify pinned `cargo-audit` 0.23.0 into
    `~/.cargo-audit` (direct binary must print exactly `cargo-audit 0.23.0`;
    stale copy removed/reinstalled); Validate step (only step with `GH_TOKEN`
    env) checks tag regex, `GITHUB_REF_TYPE`/`GITHUB_REF`, `Cargo.toml`
    name/version, tag == `v<version>`, `HEAD == GITHUB_SHA`, `Cargo.lock`
    tracked + SHA-256 recorded, remote tag resolves to `GITHUB_SHA`, compare API
    `GITHUB_SHA...main` status `ahead`/`identical` (fail on behind/diverged/
    error); fmt/check/clippy/test/audit; `scripts\package.ps1` with
    `RUSTYPAD_NO_PAUSE=1`; robust `Cargo.lock` check (tracked, diff against
    HEAD empty, untracked status empty, SHA-256 unchanged); create
    `dist/release-bundle` with exactly 5 files (`zip`, `.sha256`,
    `rustypad-256.png`, `release-metadata.json` with `origin: github-actions`
    + run_url/commit/tag/version/size/sha256, `release-notes.md`) after
    hash/size/icon/ZIP checks; upload-artifact v7.0.2 as
    `rustypad-release-bundle` (`if-no-files-found: error`).
  - Job `publish` (`needs: build`, permissions `contents: write` only,
    `windows-latest`, no checkout, 3 steps): download-artifact v8.0.2;
    local bundle verification with no token (tag/version, exact 5 files,
    metadata fields incl. exact run URL, ZIP size/SHA-256/`.sha256` line, ZIP
    root entries exactly LICENSE/README.md/THIRD_PARTY_NOTICES.md/rustypad.exe,
    no nested paths, MZ header, icon 256×256, non-empty notes; never executes
    downloaded files); final step (`GH_TOKEN` only here): recompute 4 asset
    hashes/sizes, verify remote tag == `GITHUB_SHA`, discover existing release
    via GraphQL `release(tagName)` + REST by id, verify published matching
    release (bot author/uploader, tag, not prerelease, uploaded state, sizes,
    digest `sha256:` or authenticated download+hash fallback, browser URLs) and
    exit 0 without mutation; mismatch/foreign author/prerelease fails closed;
    existing bot draft deleted by release id only (never tag/`--cleanup-tag`),
    foreign draft refused; `gh release create <tag> --repo <repo>
    --verify-tag --draft` with 4 assets, re-verify draft, `gh release edit
    --draft=false`, re-verify published and print `html_url`. `--repo` on
    every `gh release` command; no `${{ github.ref_name }}` interpolation into
    run scripts.
  - Four vetted official actions (all `actions/*`, SHA-pinned, verified
    2026-12-27 against the GitHub API and `action.yml`): checkout v4.2.2
    `11bd71901bbe5b1630ceea73d27597364c9af683`; cache v4.2.3
    `5a3ec84eff668545956fd18022155c47e93e2684`; upload-artifact v7.0.2
    `cf430e030ddbb5b0abf93d22962f4752f3646cd9`; download-artifact v8.0.2
    `9000827ccba6bdab643e8b6fd33ac0654aef8333` (node24 lines for
    upload/download). No third-party actions/secrets; only scoped ephemeral
    `github.token`.
  - Reruns: full "Re-run all jobs" after a release is published rebuilds the
    ZIP with new timestamps/hash and fails closed without mutating; a
    publish-only rerun with the original artifact is a no-op; tags and
    published releases are never deleted. Real clean-history GitHub Actions
    runs on 2026-12-27: CI run `52125419364` success; Release run `52125424062`
    on tag `v0.1.0` (`31ceda6`) — `build` job success and `publish` job
    success (post-publish asset/URL verification passed live); release
    `v0.1.0` published with 4 assets by `github-actions[bot]`. The earlier
    pre-clean run (CI `52118822362`, Release `52118855807`) is historical only,
    not provenance; see "Public release, catalog and upstream verification"
    below.
- `.github/workflows/ci.yml`: checkout with `persist-credentials: false`;
  pinned `cargo-audit` 0.23.0 install/verify + cache suffix `audit-0.23.0`;
  still `contents: read`, main/PR only, never publishes.
- Local scripts: `scripts/common.ps1` `$RequiredCargoAuditVersion = '0.23.0'`,
  `Find-CargoAudit` + `Get-CargoAuditVersion` (direct binary);
  `scripts/setup.ps1` installs/verifies `cargo-audit --locked --version 0.23.0`
  (`--force` if wrong); `scripts/check.ps1` requires 0.23.0, otherwise marks the
  check failed and tells the owner to run `setup.bat`.
- `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat`: automated
  real-process recovery check (Win32 `PostMessageW` `WM_CHAR`/Enter against
  `target\release\rustypad.exe`; builds release if the default exe is missing;
  `-Exe`, `-TypingMilliseconds`; isolated `%TEMP%\rustypad-recovery-e2e-<guid>`
  as `RUSTYPAD_CONFIG_DIR`, removes `RUSTYFILES_LOOK`, restores env, removes
  temp, stops only own PIDs, synthetic marker only, never prints document
  text). Checks continuous typing ~3.2 s without pause creates a snapshot for
  the running pid; forced termination keeps it; relaunch + Enter Restore writes
  a new-pid snapshot with identical text and removes the source before typing
  with no `.json.tmp`; kill immediately after Restore keeps the snapshot;
  second restore works; started processes stopped; temp dir removed. Requires
  an interactive Windows desktop; not part of `check.bat`/CI; not a substitute
  for manual GUI review.
- `scripts/test-addon-lifecycle.ps1` / `test-addon-lifecycle.bat`:
  owner-guided semi-automated isolated RustyFiles Remove/Update verifier
  strictly under `dist\test-addon` (never main RustyFiles/rustypad config).
  Options `-SkipPackage`, `-SkipRecoveryCheck`, `-TimeoutSeconds`,
  `-PollMilliseconds`, `-RustyFilesExe`; `RUSTYPAD_NO_PAUSE` skips only the
  final pause. The version is derived from `Cargo.toml`; the local update
  simulation uses the same bytes under the next patch version label (at 0.1.1
  this is 0.1.1 → 0.1.2; previously 0.1.0 → 0.1.1). Phases: Install the Cargo
  version from local manifest → Open → type unsaved text & wait → verify
  snapshot in isolated `rustypad-config\recovery` → Remove while running with
  unsaved text (process ends, `addons\rustypad` removed, `look.json` remains,
  settings/recovery snapshot survive) → optional standalone recovery check →
  local Update simulation (byte-identical next-version ZIP + rewritten single
  isolated manifest `dist\test-addon\addons.json`; owner Refresh/Update →
  `installed.json` next version, exe hash identical, old version folder removed
  unless an old process still runs, look/config/recovery preserved) → optional
  Open → cleanup stops only processes under `dist\test-addon`; prints
  PASS/FAIL/NOTE and writes `dist\test-addon\lifecycle-report.json` (`origin:
  local-simulation`). Caveat: after the standalone check its snapshot is kept
  on purpose; in the update phase, if the recovery dialog appears for that
  kept snapshot, press **Not Now / Escape** (Restore/Discard consume it and
  the preservation check fails with an explanatory message; rerun). Local
  simulation only, not public HTTPS; full interactive flow not run end to end
  (the 2026-12-28 automated stand covered equivalent 0.1.0 → local 0.1.1
  steps).
- `scripts/prepare-addon-entry.ps1` (fixes `0635357` + `073a5c4`, not in the
  published 0.1.0 ZIP; **rewritten in 0.1.1** and fixed during the real run):
  verifies
  public CI release provenance and assets, downloads/checks ZIP
  size/SHA-256/structure/icon (exactly the four expected root names `LICENSE`,
  `README.md`, `THIRD_PARTY_NOTICES.md`, `rustypad.exe` and MZ signature).
  The 0.1.1 rewrite fetches the latest upstream `addons.json`, finds exactly
  one `rustypad` entry and **replaces it in place** (version, `files.x64`
  url/sha256/size, release-layout icon/screenshot tag URLs), preserving other
  entries, formatting, key order, `author`/`by`/`experimental`/`source`/
  `summary`/`description`/`usage`/`locales`/extra fields; validates semantics
  and byte identity outside the entry; writes `dist\addons-entry.json`,
  `dist\addons.json.new`, `dist\addons.patch`; checks patch lines stay inside
  the entry and `git apply --check`/`git apply` byte equality; fails on
  missing/duplicate entry or unchanged catalog. Optional `-UpstreamAddonsPath`
  is offline verification only (provenance still requires the public GitHub
  release). Offline mock test: 93 PASS/0 FAIL across 7 scenarios under PS 5.1
  and 7.7.1. The earlier 0.1.0 plain invocation exit 0 against the public
  `v0.1.0` release produced deterministic local artifacts (gitignored, not
  committed; now stale for 0.1.1). The first real 0.1.1 run failed on a
  verification-dir bug (`git apply` inside the project worktree silently
  skipped the patch); the fix (`+26/-4`: `git init` the temp verify dir,
  non-zero exit fails, `Skipped patch` rejected) was followed by a live run
  exit 0 against the public `v0.1.1` release, generating the updated entry
  and patch in `dist\` (see "Catalog update preparation"). `0635357` made it
  CRLF-safe for Windows PowerShell 5.1 + Git `core.autocrlf=true`; `073a5c4`
  fixed single backslashes in `description`/`usage` paths.
- Templates: `docs/addons-entry.template.json`,
  `docs/upstream-addons.patch.template` — historical/illustrative placeholders
  only, kept because `addon-check.ps1` requires the files; **not submittable**
  (the patch template no longer applies to current upstream `main`). Real
  deliverables are `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new` generated by the script into gitignored `dist\`.
- Owner scripts: `setup.bat`, `run.bat`, `check.bat` (adds release build),
  `build.bat`, `package.bat`, `test-addon.bat` (isolated copied RustyFiles,
  local or `-PublicEntry` manifest), `test-addon-lifecycle.bat`,
  `test-recovery-e2e.bat`, `addon-check.bat`.
- Docs: public README, AGENTS, CHANGELOG, ROADMAP, ARCHITECTURE, INTEGRATION,
  ADDON_COMPLIANCE, ADDON_SUBMISSION, RELEASE, THIRD_PARTY_NOTICES updated.
  Owner-only Russian guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
  `docs/MANUAL_TESTING.md`) are local-only: listed in `.gitignore` and never
  committed or published in the public repository.
- Real screenshots in `docs/screenshots/`: light, dark, black, HyperGlass over
  colorful window, HyperGlass over real RustyFiles, side-by-side RustyFiles +
  rustypad with the same look, Russian Settings/About, English unsaved dialog.

### Autonomous engineering system (OpenCode Desktop)

- Project OpenCode V2 config (`opencode.jsonc`): default primary agent
  `orchestrator`, `experimental.subagent_depth: 1`, maximum-autonomy shared
  permissions (read/shell/external-directory/webfetch/websearch allowed without
  `ask` prompts) and **35 hard-deny `policies`** for direct `git push`/`gh`/
  `cargo publish`, remote mutations, destructive history/filesystem/system
  commands, and shell HTTP commands. (The initial baseline configuration used
  24 policies and a conservative shell allowlist; it was changed on 2026-12-27
  to maximum autonomy with 35 hard denies.)
- Ten roles in `.opencode/agents/`: orchestrator (primary, Engineering Lead)
  plus nine subagents (`upstream-guardian`, `researcher`, `architect`,
  `designer`, `engineer`, `qa`, `reviewer`, `release`, `docs`). One-level
  delegation: every subagent denies `subagent`; orchestrator allows only the
  nine specialist IDs. Read-only roles deny `edit`; write roles have bounded
  path scopes; all custom agents deny `execute` (Code Mode) and `question`.
  Role restrictions and write scopes are unchanged by the permission update.
- Eight on-demand skills in `.opencode/skills/`: `rustyfiles-upstream`, `gpui`,
  `hyperglass`, `windows`, `data-safety`, `testing`, `release`, `ui-design`.
- Eleven orchestrator commands in `.opencode/commands/`: `/develop`, `/fix`,
  `/polish`, `/sync-upstream`, `/addon`, `/audit`, `/verify`, `/release`,
  `/status`, `/resume`, `/team-check`.
- Local ignored state in `.agent/` (`state.json`, `current-task.md`,
  `reports/`) and documented session recovery/Upstream-First/API
  verification/Quality Gates/repair loop in `AGENTS.md`,
  `docs/AGENT_SYSTEM.md`, `docs/UPSTREAM_TRACKING.md` and the Russian section
  "Работа с rustypad через OpenCode Desktop" in the local, Git-ignored
  `OWNER_GUIDE.md`.
- Runtime autonomy check (2026-12-27, same day after the change): effective
  last-match resolution for all 10 agents is `allow` for ordinary reads
  (including a `.env` probe file, overriding OpenCode's base ask rules),
  shell/PowerShell, Cargo/tests, local Git (`git add`/`commit`), external
  directories, `webfetch`/`websearch`, while edit boundaries, read-only roles,
  one-level delegation and the 35 hard-deny policies remain in force. A real
  `researcher` child (`opencode` runtime) read `.agent/reports/autonomy-probe.md`
  (`AUTONOMY_EDIT_OK`) and `.agent/reports/.env.probe` (`BASE_ENV_READ_OK`)
  with no permission prompt or rejection. Evidence: ignored
  `.agent/reports/autonomy-config-check.md` and probe logs. Not a complete
  sandbox (see `docs/AGENT_SYSTEM.md` §5 and Known limitations).
- Models: no agent pins a model; subagents inherit the orchestrator/session
  model (works with one provider/model, no model IDs invented). No hard
  concurrency/token/expense limit is claimed (soft cap: three active children).

## Verification performed (2026-12-27)

This section is the 0.1.0 verification record (2026-12-27). The 0.1.1 checks
(2026-12-28: full `check.bat`, `cargo test --locked` reports 138 passed with
127 tests actually executed locally and 11 file-symlink bodies skipped locally,
public CI/release runs, live dialog matrix, isolated local-fixture stand,
round 1 and round 2 **APPROVE WITH FIXES** reviews with findings addressed and
final delta re-review confirmed, upstream catalog tests with the updated entry
13/13 + 1/1) are in "0.1.1 release" at the top of this file.

### Public release, catalog and upstream verification (final, after public release)

All facts below were verified from the public GitHub API/HTML, fresh clones,
real GUI checks in an isolated RustyFiles copy, automated tests, the
independent reviewer and upstream-guardian. Ignored evidence:
`.agent/reports/addon-public-https-verification.md` (GUI run).

**Public repository, clean history, CI and release (Stage B done)**
- Public repo <https://github.com/thebefast6239/rustypad> recreated clean (id
  1513876191, public, created 2026-12-27T14:47:57Z). Clean `main` history = 3
  commits: `7b4bd9b` initial snapshot → `3d5cb91` fix publish draft-URL check →
  `31ceda6` docs/actions record. `main` = `origin/main` = tag `v0.1.0` =
  `31ceda69c7421c6b0afc4ea72879722973427ca8` at release time. Later commits on
  `main` (`0635357`, `073a5c4`, `2f50c1d`, `d674dd6`, `50229b4` and the 0.1.1
  review/release commits) are post-release and **not** in the published 0.1.0
  archive (they were later published as part of `v0.1.1` = `2f5f727`; at the
  0.1.0 release check local `main` (`2f50c1d`) was 3 commits ahead of `origin`
  at that time).
- Fresh temp clone + API audit: only refs `main` + `v0.1.0`; 132 paths; no
  `OWNER_GUIDE.md`/`docs/FIRST_RELEASE.md`/`docs/MANUAL_TESTING.md` anywhere in
  history; no `.agent/`, `dist/`, `target/`, env/keys/secrets.
- GitHub Actions (only 2 runs on the clean repo, both success):
  - CI run `52125419364` (push `main`, `31ceda6`): success 14:49:36–15:15:27Z,
    job `161179734071` "Format, lint, test, build, audit (Windows x64)":
    <https://github.com/thebefast6239/rustypad/actions/runs/52125419364>
  - Release run `52125424062` (tag `v0.1.0`, `31ceda6`): success. Job
    `161179747478` "Test, package and create release bundle (read-only)"
    14:49:40–15:06:09Z success; job `161186198280` "Publish verified release
    bundle (contents: write only)" 15:06:11–15:06:23Z success:
    <https://github.com/thebefast6239/rustypad/actions/runs/52125424062>
  - Old pre-clean runs (`52118822362`/`52118855807`) are historical only, not
    provenance.
- Public release `v0.1.0` (release id 499676540):
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> — published
  2026-12-27T15:06:22Z, draft false, prerelease false, author
  `github-actions[bot]`, target `main`; exactly 4 assets, all uploaded by
  `github-actions[bot]`:
  - `rustypad-0.1.0-x64.zip` — **6,528,740 bytes**, SHA-256
    `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`;
    <https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip>
  - `rustypad-0.1.0-x64.zip.sha256` — 89 bytes, asset digest
    `sha256:ea2c36442ff9f72de3b78fff52623143299021a3ac83ea0b35a8a71e15ed7dc5`
  - `rustypad-256.png` — 6,969 bytes, asset digest
    `sha256:592ba3a772047816f588a735c3393d3710d2aa083f33456eac89ea5693a0b7a2`
  - `release-metadata.json` — 626 bytes, asset digest
    `sha256:21c04b0ab8b97820a9a8575441b080d7d55ea464e1a73d2b3cbbb4e07d0340f5`
- Public ZIP contents verified: exactly 4 root files `LICENSE`, `README.md`,
  `THIRD_PARTY_NOTICES.md`, `rustypad.exe` (MZ header); no nested/extra/personal
  files. Real install from public HTTPS unpacked exactly those 4 files; installed
  exe SHA-256 `912e37ac682731dfb3fef9ee3885a2fb34a33a8789aef142c2a50821e70f6b59`.
- Local build (`dist\package-manifest.json`, `origin: local-build`, 6,528,611
  bytes, SHA-256
  `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`) remains
  local only and is **never** catalog provenance.

**Script fixes and final catalog artifacts (commits `0635357` + `073a5c4`, post-tag, local artifacts)**
- `0635357`: `scripts/prepare-addon-entry.ps1` fixed for Windows PowerShell 5.1
  with Git `core.autocrlf=true` (previously EAP=Stop turned Git's stderr CRLF
  warning into a terminating NativeCommandError): passes
  `-c core.autocrlf=false`, temporarily relaxes EAP around native git calls and
  checks `$LASTEXITCODE` explicitly (remote `git remote get-url` hardened too);
  ZIP check requires exactly the 4 expected root names and `rustypad.exe` MZ
  signature.
- `073a5c4`: fixed cosmetic escaping in generated `description`/`usage` paths
  (single backslashes instead of doubled ones).
- Final plain invocation `powershell -NoProfile -ExecutionPolicy Bypass -File
  scripts\prepare-addon-entry.ps1` exit 0 (no env overrides) verified against
  the public release; deterministic local/gitignored artifacts:
  - `dist\addons-entry.json` 2,699 B sha256
    `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`
    (parsed `description`/`usage` use single backslashes: `%APPDATA%\rustypad`,
    `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON has
    normal `\\` escapes)
  - `dist\addons.patch` 3,165 B sha256
    `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235` —
    38 lines, hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed
  - `dist\addons.json.new` 90,073 B sha256
    `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06` —
    24 entries (23 upstream unchanged + `rustypad` appended last)
- Upstream `main` advance during catalog verification (same day): the fresh
  upstream audit was at `fc08c41` (`addons.json` 21 entries, last `obriva`);
  when the script re-ran, upstream `main` was
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and `addons.json` had 23 entries
  (87,291 B, sha256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`), new
  entries since `fc08c41` including `mrpicker` and `rusty-rdc` (last existing
  entry before `rustypad`). During QA, upstream advanced again to
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (10 changed non-catalog files:
  rf-app archive_view/folder_view/image_cache/preview, rf-linux devices/platform,
  rf-ui input/layout & size, rf-win winkey fakes/service); `addons.json` was
  unchanged between `f93bce69` and `c34d2e7c` (same 87,291 B/sha256/23
  entries/last `rusty-rdc`). The patch applied cleanly and matched
  `dist\addons.json.new` byte-identically at both commits; old 23 entries
  unchanged. No full upstream audit was repeated after `fc08c41` (only
  `addons.json` unchanged + patch/tests). PR #7018 was opened with this patch
  and merged 2026-12-27T21:05:44Z; upstream `main` was later verified at
  `b7be8850` (25 entries; rustypad 24th, last `dockplay`). (The prior wording
  revision passed 13/13 at `fc08c41` with 21 entries; historical.)
- Entry content: `id/name: rustypad`, `version: 0.1.0`, `license: MIT`,
  `by: community`, `author: thebefast6239`, `experimental: true`, `source:
  https://github.com/thebefast6239/rustypad`, `files.x64` with the release URL,
  SHA-256 `d1d6...0bd` and size `6528740`, icon release URL, English
  `summary`/`description`/`usage`, 4 `screenshots` =
  `https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-{light,dark,black,glass}.png`;
  no `uninstall`; no `locales`.
- `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` are now historical/illustrative
  placeholders only (kept because `addon-check.ps1` requires the files; the
  patch template no longer applies to current `main`); real deliverables are
  the generated files in gitignored `dist\` (not committed).

**Real public HTTPS GUI verification (isolated RustyFiles copy; owner's main RustyFiles untouched)**
Performed by the orchestrator on 2026-12-27 with
`scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`:
copied installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
`dist\test-addon`, isolated configs; evidence in ignored
`.agent/reports/addon-public-https-verification.md`.
- **Install** via real Settings → Add-ons card (Community · thebefast6239,
  Experimental, Windows): downloaded ZIP from the public HTTPS release,
  RustyFiles checked SHA-256 against the entry, logo fetched; installed exactly
  `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`;
  `installed.json` `{"version":"0.1.0","exe":"rustypad.exe"}`; card showed
  "Installed 0.1.0", 4 screenshots loaded, "v0.1.0 MIT 6.5 MB".
- **Open:** launched installed exe with `--theme system --lang system` and
  `RUSTYFILES_LOOK`; dark look.json (theme dark, material mica, accent
  `#4CC2FF`), English UI; typed `Public HTTPS release check: unsaved text ✓`
  via WM_CHAR → title `*Untitled - rustypad`, status Modified, recovery
  snapshot written (UTF-8 ✓ preserved).
- **Live look:** modified isolated `addons\look.json` dark/mica → light/solid;
  running rustypad switched live within ~1 s preserving unsaved text; restoring
  original look.json switched back live.
- **Remove while rustypad had unsaved text:** RustyFiles waited/terminated
  rustypad (window gone ~5 s), UI returned to `Install`; recovery snapshot
  preserved outside the add-on folder. Upstream nuance observed: two
  runtime-locked files (`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in
  the add-on folder on disk after remove because the process was exiting; not a
  data-safety issue.
- **Standalone relaunch** with isolated `RUSTYPAD_CONFIG_DIR`: "Unsaved text
  recovered" dialog; Enter/Restore restored exact text as a new modified
  untitled document; handoff wrote new-PID snapshot then removed old source
  snapshot (single record).
- Real version-to-version update through a second public release was **not**
  tested in 0.1.0 (only the earlier local same-bytes 0.1.0→0.1.1 manifest
  simulation); the full interactive `test-addon-lifecycle.bat` is still
  owner-manual. The 2026-12-28 0.1.1 stand update was also local (simulated
  with the local 0.1.1 ZIP even though `v0.1.1` was later published); see
  "0.1.1 release" above.

**Upstream catalog test with the final entry**
- QA verified with the FINAL regenerated artifacts (`dist\addons.patch`,
  `3,165 B`, byte-identical to `dist\addons.json.new`) in temp shallow clones:
  - at `f93bce69c831abe3babf22aa9fc613f9701aeb69`: `cargo test -p rf-app --lib
    addons_page --locked` exit 0 — **13 passed, 0 failed, 0 ignored** (2889
    filtered out; compile 10m45s); supplementary `cargo test -p rf-app --lib
    who_made_an_addon --locked` 1 passed;
  - at `c34d2e7cd7660bb8c5479c327942f16b53989e3c`: same command exit 0 — **13
    passed, 0 failed, 0 ignored** (2892 filtered out); `who_made_an_addon` 1
    passed.
  In both runs only `addons.json` changed (23 existing entries unchanged, 24
  total), warnings were pre-existing upstream only, temp clones were deleted and
  upstream was untouched. Earlier at `fc08c41` with the previous wording
  revision: 13/13 (historical). The tests are generic catalog/list/search/logo/
  locale checks; they do not assert rustypad-specific URL/SHA-256/size (those
  come from release verification and the prepare script).

**Fresh upstream check (upstream-guardian, 2026-12-27 ~15:40 UTC; later checks
2026-12-27 21:25–21:33 UTC — see "0.1.0 released status and acceptance history"
above — and the 2026-12-28 audits `fc23e843` in "0.1.1 release")**
- `gelenmedya/rustyfiles` `main` = `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z, "Merge pull request #6854 …"); 577 commits ahead of
  previously verified `11c2033` (compare payload capped at 250 commits / 240
  files), 627 ahead of pinned `d8a815d` (derived). Upstream advanced later the
  same day to `f93bce69` then `c34d2e7c`; `addons.json` was unchanged between
  them (see catalog verification above); no full audit of post-`fc08c41`
  upstream changes was repeated.
- Releases unchanged: latest stable `v1.3.4` (2026-12-24T18:21:28Z), latest
  prerelease `v1.3.5-beta.2` (2026-12-26T19:15:55Z); workspace version
  `1.3.5-beta.2`.
- `docs/addons.md` changed once since last audited `c870ec2b`: commit
  `52ab3c6cf3e7badd11a17d3c54483bbd83ff5f72` (2026-12-27T05:35:46Z) adds
  optional `locales` map (localized `summary`/`description`/`usage` keyed by
  language code, missing fields fall back to English). Rules 1–7 and entry
  requirements unchanged; rustypad entry needs no `locales` (optional later).
- `addons.json` at `fc08c41`: 21 entries, last `obriva`; new entries since
  `11c2033`: `rustysweep`, `rfglide`, `obriva`; several updates/translations.
  Later at `f93bce69`/`c34d2e7c`: 23 entries, last `rusty-rdc` (new since
  `fc08c41`: `mrpicker`, `rusty-rdc`); final patch appends `rustypad` after
  `rusty-rdc`.
- `addons.rs`/`addons_page.rs` changes since `11c2033`: optional `locales`,
  `remove_start_entries()` cleanup when RustyFiles itself is uninstalled,
  off-UI-thread install/extension/browser-check caching, card state, locale
  display. Contract unchanged: launch `<exe> --theme <...> --lang <...>` + env
  `RUSTYFILES_LOOK=<addons folder>\look.json`, Open passes no file path; Remove
  runs catalog `uninstall` only if it starts with `--`, polls `running_in`
  ~3 s then `end_in`→`TerminateProcess`; generic add-on Update still does
  **not** stop a running process (`install_blocking` only special-cases
  hyperdrive/hyperdownload/hypersnip); `look.json` v1 schema/behaviour
  unchanged.
- `rf-gpui` pin unchanged
  (`99997d0a547bdcf5295c26cd5b29f4f0e21166e0`); `crates/rf-glass/src/engine.rs`
  changed +63/-7 since `11c2033` (`b9a34a3d`, `4f77a19a`, `ff20b630`: Windows
  10/Dock glass internals, no public API change). Keep rustypad pinned
  `rf-glass` rev `d8a815d`; do not bump without a separate dependency task.
- Catalog test constraints confirmed at `fc08c41`:
  `every_listed_add_on_names_a_logo…` requires `https://` icon;
  `who_made_an_addon` requires `by` community + `author`; search test asserts
  "hyper" returns exactly hyperdownload/hyperdrive/hypertask/hypersnip
  (rustypad safe); `every_listed_add_on_locale…` applies only when `locales` is
  present (absent for rustypad). **No mandatory adaptation for rustypad 0.1.0**;
  no dependency update.

**QA control checks and independent reviewer (at `31ceda6` + fixed scripts)**
- At `31ceda6` + script fix `0635357`: `cargo fmt --all -- --check`, `cargo
  check --all-targets --locked`, `cargo clippy --all-targets --locked -- -D
  warnings`, `cargo test --locked` (75 unit + 18 file_io + 16 recovery + 6
  startup = **115 passed**) all exit 0; PS 5.1 and pwsh 7.7.1 AST parse OK;
  `git diff --check` OK.
- At `073a5c4`: `cargo fmt --all -- --check`, `cargo clippy --all-targets
  --locked -- -D warnings`, `cargo test --locked` (115 passed) exit 0; script
  PS 5.1 + pwsh 7.7.1 AST parse OK (18,472 B, UTF-8 BOM, 311 CRLF);
  `git diff --check` clean.
- Independent reviewer verdict for the historical 0.1.0 script fix `0635357`
  (not the 0.1.1 candidate): APPROVE (no BLOCKER/HIGH/MEDIUM);
  LOW was docs sync (ZIP check description in `docs/RELEASE.md`, CHANGELOG
  script-fix bullet) — fixed in this docs update; NIT optional
  (case-insensitive ZIP names consistent with `package.ps1`/`release.yml`;
  single Read loop) — no code change.
- Independent reviewer delta review for `073a5c4`: APPROVE; flagged only stale
  docs facts (artifact hashes/sizes/upstream SHA, post-tag commit lists,
  appendix backslashes) — fixed in this docs update.

### Automated checks — pre-release hardening gate (historical; all passed at that time)

Run by the orchestrator after all code, CI, script and documentation changes on
2026-12-27 through `check.bat` / the direct commands below (final gate):

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo check --all-targets --locked` | pass |
| `cargo clippy --all-targets --locked -- -D warnings` | pass |
| `cargo test --locked` | pass — **115 tests**: 75 unit + 18 `file_io` + 16 `recovery` + 6 `startup` |
| `cargo build --locked` | pass |
| `cargo build --release --locked` | pass |
| `cargo audit` (cargo-audit 0.23.0) | exit 0 — 0 vulnerabilities; 2 allowed warnings for unmaintained transitive crates `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1` (RUSTSEC-2026-0192), no fixed versions |
| `check.bat` (`RUSTYPAD_NO_PAUSE=1`) | exit 0 — all seven checks above passed, including the pinned cargo-audit 0.23.0 version gate |
| `package.bat` (final rebuild after docs, `RUSTYPAD_NO_PAUSE=1`) | exit 0 — `dist\rustypad-0.1.0-x64.zip`, **6,528,611 bytes**, SHA-256 `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e` (local only; never for catalog) |
| `addon-check.bat` | exit 0 — Stage A PASS (at that time Stages B/C were expected pending; the release checks now look for `dist\release-metadata.json` + generated entry/patch — see final verification above) |
| `test-addon.bat -SkipPackage` | exit 0 — isolated stand prepared from the final ZIP; copied RustyFiles launched under `dist\test-addon` and was stopped by the orchestrator (only that guarded process); real UI clicks remain owner-manual (public HTTPS run now recorded above) |
| `test-recovery-e2e.bat` (`cmd /c`, Windows PowerShell 5.1) | exit 0 — 8/8 checks, `E2E_RECOVERY_OK` (verified twice by release after the `Get-FileHash` → `Get-Sha256Hex` fix, and once by the orchestrator; also passes via direct `powershell.exe -File`) |
| `prepare-addon-entry.ps1` | not run against a real release at that time (none existed); script parsed by PowerShell AST. Real run against the public release is recorded above |

### Pre-release hardening verification (categories kept separate)

- **Real-process recovery E2E (automated window messages, 2026-12-27):**
  `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat` passed against
  `target\release\rustypad.exe` (8/8 checks, exit 0, final `E2E_RECOVERY_OK`;
  temp folder and started processes cleaned up). Continuous typing produced a
  snapshot; forced kill kept it; Enter/Restore wrote the new-pid snapshot with
  identical text and removed the source with no `.json.tmp`; forced kill
  immediately after Restore kept the new snapshot; a second restore worked.
  The negative path (`-Exe` pointing to a missing file) fails cleanly. A
  Windows PowerShell 5.1 module-autoload issue (`Get-FileHash` unavailable
  when launched via `cmd`/`.bat` from PowerShell 7 `PSModulePath`, previously
  swallowed into a false "snapshot=none" failure) was found by the orchestrator
  and fixed by using the .NET `Get-Sha256Hex` helper; hashing failures are now
  surfaced as `hashError=...`. Re-verified via `cmd /c test-recovery-e2e.bat`
  (twice) and direct invocation. This is a real-process Win32 window-message
  check on an interactive Windows desktop, not a manual GUI visual review and
  not part of `check.bat`/CI.
- **Lifecycle script validation (local; full interactive flow NOT executed by
  agents):** `scripts/test-addon-lifecycle.ps1` parses with Windows PowerShell
  5.1 and pwsh 7.7.1 AST; helper checks passed 27/27; timeout smoke path exited
  1 as expected with a report and guarded cleanup; instruction/warnings checks
  passed. The full interactive Remove/Update flow needs the owner's clicks in
  the isolated RustyFiles window and remains owner-manual.
- **Release workflow validation (local):**
  PyYAML: old `release.yml` failed at line 161; new `release.yml` and `ci.yml`
  parse cleanly. Structural script checks passed; all embedded PowerShell `run`
  blocks parse with PS 5.1 (`5.1.26100.10248`) and pwsh 7.7.1. A temp-dir run
  of the metadata/bundle step with the real local package passed, and negative
  cases were rejected (tampered run_url/origin/commit/sha, extra file, ZIP byte
  change). The local bundle-verification step passed. The publish decision
  logic was exercised with a mocked `gh` across 9 scenarios (fresh publish,
  idempotent no-op, digest mismatch fail, bot draft replaced by id, foreign
  author refused, prerelease refused, wrong uploader fails, tag SHA mismatch
  fails, wrong URL fails) — all as expected.
- **First public GitHub Actions run (2026-12-27, pre-clean history):** the
  public repository `thebefast6239/rustypad` was created and `main` at
  `c3fd16b` plus tag `v0.1.0` were pushed at 13:55 UTC.
  - `CI` run `52118822362`: **success** — checkout, Rust 1.100.0, pinned
    `cargo-audit` 0.23.0 install, fmt, check, clippy, tests, release build and
    audit all passed.
  - `Release from version tag` run `52118855807`: `build` job **success**
    (tag/version/commit/main-ancestry and Cargo.lock checks, fmt/check/clippy/
    tests/audit, `package.ps1`, Cargo.lock re-check, metadata + 5-file bundle,
    upload of artifact `rustypad-release-bundle`, digest
    `sha256:9ba172bed0e3a035caa87c1744a72afdfbe1edaf52d7a9bb181942a35c41052a`).
    `publish` job downloaded and locally verified the bundle, then failed in
    "Create, verify and publish release idempotently" (job failed, no published
    release; raw logs require GitHub sign-in).
  - Root cause identified and fixed locally: draft-asset verification required
    the final public tag download URLs (`/releases/download/v0.1.0/...`) on a
    draft release, but draft assets use draft/untagged URLs. The draft check now
    verifies names/uploader/size/digest (or download-and-hash) and public
    download URLs are checked only after publishing; the publish step also emits
    a visible `::error title=Release publish failed::...` annotation with the
    exact failure message. The fix was later confirmed live on the clean-history
    release run `52125424062` (see final verification above).
  - **Historical only:** this run used pre-clean history containing owner-only
    guides and is not provenance. The public repo was later recreated clean and
    both clean-history runs succeeded (see final verification above); the old
    run/release must not be used for the catalog.
- **Independent review:** no BLOCKER/HIGH findings. 1 MEDIUM fixed (lifecycle
  script false-FAIL caveat) and 4 LOW addressed (3 code/script/test fixes; the
  2 s UI-thread serialisation cost documented; app-level coverage improved via
  the real-process E2E script); 2 SUGGESTION residuals remain (rare PID-reuse
  test flake; real Actions live API unverified). Fixes completed and the final
  state was re-checked by the orchestrator.
- **Manual/visual items NOT verified for the new UI:** the new status-bar
  warning labels (`Recovery copy not saved` / `Old recovery copy not removed`)
  and inline recovery-dialog error visuals are covered by unit tests only (EN
  and RU strings) and are **not visually verified**; manual checklist items
  include EN/RU text, text scales 87–125%, Windows DPI 125%/150%, unwritable
  recovery folder warnings.

### Agent system configuration (2026-12-27; historical baseline check)

- Installed environment verified: OpenCode Desktop `1.1.1`, bundled runtime
  `opencode v2.6.7`; project uses the OpenCode V2 project config schema.
- `opencode debug config` in this repository resolved
  `default_agent = orchestrator`, `experimental.subagent_depth = 1`, and
  `policies = 24` at the time of the baseline check (later changed to 35; see
  the autonomous engineering section above).
- `opencode debug agents` discovered `orchestrator` (primary) plus all nine
  custom subagents (`upstream-guardian`, `researcher`, `architect`, `designer`,
  `engineer`, `qa`, `reviewer`, `release`, `docs`) with the expected `mode` and
  merged permissions (read-only roles deny `edit`, every custom subagent denies
  `subagent`/`execute`/`question`, orchestrator allows only the nine specialist
  IDs after denying `subagent=*`).
- Server log confirmed all 8 skills discovered/rescanned and command watcher
  updates received for `.opencode/commands`; repository check counts: 10 agent
  files, 11 command files, 8 skill directories; `.agent/` is ignored by Git.
- Automated baseline re-run on 2026-12-27 during that task:
  `cargo fmt --all -- --check` pass, `cargo check --all-targets --locked` pass,
  `cargo clippy --all-targets --locked -- -D warnings` pass,
  `cargo test --locked` pass — 87 tests at that time (63 unit + 18 `file_io` +
  6 `startup`), `cargo build --locked` pass, `cargo build --release --locked`
  pass, `cargo audit` exit 0 — 0 vulnerabilities, same two allowed unmaintained
  warnings.
- Upstream fresh check at that time (2026-12-27): RustyFiles `main` at
  `9a1166957b35c23dea776cad9b525fff773bba34`. A later fresh check the same day
  (see `docs/UPSTREAM_TRACKING.md`) verified `main` at
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (50 commits after the pinned
  baseline; no add-on contract changes).
- **Runtime delegation smoke test (real, 2026-12-27):** an actual orchestrator
  session (title "Baseline audit and team smoke", started via installed
  `opencode-cli.exe` 2.6.7 attached to the Desktop service) read the project
  rules and invoked four real read-only specialists through the real `subagent`
  tool (max three active, one level):
  - `upstream-guardian` — fresh upstream check matched the tracking record
    above;
  - `researcher` — pins/used `rf-glass` API presence/renderer patch necessity/
    audit warnings verified against local sources;
  - `qa` — actually re-ran all seven automated commands, all exit 0 (87 tests,
    0 vulnerabilities, 2 warnings);
  - `reviewer` — independent read-only safety/recovery/release-workflow review
    (findings below).
  The orchestrator verified their claims against files/commands, saved the
  ignored report `.agent/reports/baseline-audit.md` and finalized the audit
  state; no production code/docs/configs were modified by that session.
  Temporary session IDs/raw logs are kept only in ignored `.agent/`.
- **Permission probe (real runtime, 2026-12-27):** a separate `reviewer`
  session had no write/edit tool available; its harmless `gh --version` shell
  call was rejected with `permission.rejected: Blocked by configuration
  policy`. No probe file was created; no publication operation was attempted.
  Evidence: ignored `.agent/reports/permission-probe.md`.
- **Status labels:** `CONFIGURATION READY` (static config/roles/permissions/
  skills/commands/state/docs), `RUNTIME VERIFIED` (real orchestrator
  delegation and permission probe above) and `BASELINE VERIFIED` (fresh
  upstream/dependency research, QA checks, independent review) were achieved
  and are listed separately. Manual/owner-only scenarios remain unverified.

### Maximum-autonomy permissions verification (2026-12-27)

- Static: `opencode debug config` resolved `project_ask_rules = 0`,
  `policies = 35`; each of the 10 agents' ordered rules was evaluated with
  last-match semantics over read (`*.env`, `.env.probe`, source), edit, shell
  (`cargo test`, `git status/commit`, PowerShell/pwsh), `external_directory`,
  `webfetch` and `websearch`: no effective `ask` or unset outcome. OpenCode's
  immutable base `ask` entries for `*.env`/`*.env.*` are overridden by the
  later project `read * allow`. Read-only roles still resolve `edit src` and
  `edit tests` to `deny`; QA allows `tests/**` only; engineer allows
  `src/**`/`tests/**`; docs/release/upstream-guardian/designer stay bounded;
  orchestrator allows only the nine specialist subagent IDs.
- Policies: `git push origin main`, `gh release create`, `git reset --hard`,
  `git clean -fdx`, `rm -rf target`, `Remove-Item -Recurse -Force target`
  resolve to `deny`; `git status`, `git commit`, `git fetch`, `cargo test`,
  `powershell -Command Get-ChildItem` are not denied.
- Real runtime WITHOUT `--auto`: an orchestrator session ran
  `git status --short`, PowerShell `Get-ChildItem .agent\reports -Name`,
  `cargo --version`, read `.agent/reports/.env.probe` (`BASE_ENV_READ_OK`),
  wrote `.agent/reports/autonomy-probe.md` (`AUTONOMY_EDIT_OK`) and delegated
  to a real `researcher` subagent that read both probe files. All steps
  succeeded; the JSONL contains no `permission.asked`/`permission.rejected` or
  error events and the session exited 0 — no Allow confirmation appeared.
  Temporary logs/IDs remain only in ignored `.agent/reports/`.

### Baseline audit findings — status after pre-release hardening

Baseline findings recorded on 2026-12-27 (details in
`.agent/reports/baseline-audit.md`). All blocking/correctness findings are now
**fixed locally**; the remaining LOW items are **deferred with rationale**.
Workflow changes were locally validated and then exercised on GitHub; the
publish draft-URL check bug found on the first pre-clean run was fixed and the
clean-history CI and release runs then succeeded with a published `v0.1.0`
release (see final verification above; Stage B done).

**Fixed (verified by automated tests/review above):**

- **BLOCKER** — cross-instance `recovery::remove_all` on Restore/Discard could
  delete other live/dead instances' snapshots. Fixed: single-record
  identity-checked removal (`remove_record_checked`), no folder-wide deletion;
  covered by `tests/recovery.rs` multi-instance/discard/handoff isolation tests.
- **HIGH** — post-restore 900 ms snapshot gap and ignored write errors could
  lose restored text. Fixed: `handoff_restore` writes+flushes the new snapshot
  before removing the source; 2 s max-interval watchdog; `flush_recovery_sync`
  before every unsaved prompt; failures surfaced and retried; E2E real-process
  check forces a kill right after Restore.
- **HIGH** — silent recovery write failures. Fixed: `write_failed` /
  `cleanup_failed` tracked; status bar, unsaved prompt warning, and recovery
  dialog inline errors added (EN/RU).
- **MEDIUM** — release workflow job-level `contents: write` and persisted
  checkout credentials. Fixed: two-job split (`build` read-only with
  `persist-credentials: false`; `publish` write-only, no checkout, step-scoped
  token).
- **SUGGESTION** — unpinned `cargo-audit`. Fixed: pinned 0.23.0 in CI and local
  scripts (direct-binary version check).
- **SUGGESTION** — release tag not tied to `main`. Fixed: compare API
  `ahead`/`identical` + remote tag SHA check.
- **SUGGESTION** — weak `Cargo.lock` check and upload idempotency not verified.
  Fixed: tracked/diff/status/SHA-256 checks; draft verify → publish →
  post-publish verification; idempotent no-op for matching published release;
  fail-closed otherwise.
- **New finding fixed:** the previous `release.yml` was invalid YAML
  (here-string terminator at column 0 inside `run: |`).

**Deferred with rationale (documented in `docs/ARCHITECTURE.md` Known limits):**

- **LOW** — orphaned save temp files beside the target (after a crash before
  rename, a temp may hold the newest bytes). Auto-deleting sibling temps could
  delete legitimate newer data; recovery snapshots are the primary protection.
  Documented as a known limitation.
- **LOW** — saves are unbounded while reads are capped at 16 MiB. Refusing Save
  could block saving an open document and risk data loss; streaming/raised
  limit is a separate feature.
- **LOW** — atomic replace drops NTFS ACLs/ADS/hidden attributes/hard links and
  may drop file-level EFS encryption. Explicitly documented; EFS
  refusal/detection is a separate Windows behaviour change with its own tests.

### Real UI checks performed by the agent (historical)

Recorded earlier for the 0.1.0 implementation; not re-run during the baseline
audit or hardening task (manual checklist remains in the owner's local
`docs/MANUAL_TESTING.md`).
The new status-bar warnings and inline dialog error visuals are not part of
these captures.

- App launched standalone and with `RUSTYFILES_LOOK`; isolated configs used
  (`RUSTYPAD_CONFIG_DIR`) so user settings were not touched.
- Live `look.json` replacement tests: dark glass, light 112% Russian orange,
  Black, dark solid, Mica, Mica Alt, Acrylic, Solid, scaling 87/93/100/112/125,
  glass surface 10/90 and frost 20/90, Russian/English live switch.
- Fixed during testing: HyperGlass `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`
  (GPUI renderer patch), transparent-material transition after glass
  (clear legacy accent policy first), light Mica rendered gray (sync DWM
  immersive dark-mode attribute with theme), look poll standalone skip.
- Text typed via window messages remained through live look/material changes;
  title modified marker and recovery snapshot updated.
- Menus (Russian Settings with Follow RustyFiles/local themes, About), unsaved
  dialog, recovery dialog captured and verified.
- Real materials over a colourful topmost test window: HyperGlass blurred and
  refracted the background; Mica/MicaAlt/Acrylic via DWM; Solid opaque; Black
  opaque pure black.

### Real isolated RustyFiles verification (historical; separate copy, isolated configs)

Using a copy of installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
`dist\test-addon\rustyfiles-copy` with `RUSTYFILES_CONFIG_DIR`,
`RUSTYFILES_ADDONS_MANIFEST` (local single-entry manifest), and
`RUSTYFILES_MULTI_INSTANCE=1`; main RustyFiles processes/settings were not
modified.

- Test copy wrote its own `look.json` under isolated `addons\`.
- **Install** through real Add-ons page using local manifest zip (`file` URL);
  package, SHA-256 and size verified by RustyFiles; extracted
  `addons\rustypad\0.1.0\rustypad.exe` + docs and `installed.json`.
- **Open** from card: launched installed exe with command line
  `--theme system --lang system` and `RUSTYFILES_LOOK`; rustypad inherited
  dark Mica palette (accent `#4CC2FF`) and live-updated.
- **Live follow through real RustyFiles UI** while rustypad ran: Light → fixed
  correct light Mica; Dark → dark Mica; Black → opaque pure black Solid; accent
  orange live; text size 100→125% live; window material Solid → HyperGlass live
  (glass blurred the RustyFiles window behind); also Mica/Acrylic selected
  earlier via look replacement.
- **Remove** while rustypad had unsaved typed text: RustyFiles ended rustypad
  process, deleted `addons\rustypad`, left isolated `rustypad-config` and
  recovery snapshot intact. Standalone relaunch offered "Unsaved text
  recovered"; Enter restored text into a new modified untitled document and
  recreated a snapshot.
- **Update (simulated local)**: manifest version changed 0.1.0→0.1.1 pointing
  to a copy of the same zip; after Refresh RustyFiles showed "New version
  0.1.1"; Update installed `0.1.1`, removed `0.1.0`, updated `installed.json`,
  kept rustypad config/recovery. This is a local update-mechanism simulation,
  not a real public version update.
- These earlier results predate the recovery hardening; the new
  `test-addon-lifecycle.bat` packages the Remove + local Update simulation
  flow with automated checks and a JSON report, but its full interactive flow
  has **not** yet been run end to end by an agent or owner.

### Not yet verified / remaining owner and manual items

Completed and verified (0.1.0, 2026-12-27; see "Public release, catalog and
upstream verification" below): clean-history public CI and release (both jobs,
4 assets), real 0.1.0 `prepare-addon-entry.ps1` run and final entry/patch,
catalog tests with the final 0.1.0 entry (13/13 at `f93bce69` and `c34d2e7c`;
earlier 13/13 at `fc08c41`), public HTTPS install/Open/live look/Remove/recovery
restore, fresh upstream audit at `fc08c41`, PR #7018 merged 2026-12-27T21:05:44Z,
rustypad listed as experimental (24th of 25 at `b7be8850`).

Completed for 0.1.1 (2026-12-28; see "0.1.1 release" above): local full
`check.bat` passed; `cargo test --locked` reports **138 passed** = 81 unit + 35
`file_io` + 16 `recovery` + 6 `startup`, with **127 tests actually executed**
locally (81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`) and **11
file-symlink test bodies skipped locally** (error 1314; not verified locally;
the helper fails closed under `CI`/`GITHUB_ACTIONS`, and both public CI
`52206337057` and release `52209788540` passed `cargo test --locked`, so they
ran there — inferred because raw CI logs require GitHub sign-in);
junction/hard-link/`ReplaceFileW` (single preservation test asserting hidden +
system plus DACL, ADS and creation time) metadata tests passed;
`test-recovery-e2e.bat` 8/8; live dialog matrix (hook ON/OFF, Open EN/RU,
Save As new/overwrite, selecting an existing file, Cancel/focus, Unicode +
spaces, recovery during dialog, isolated env picker-only process); isolated
local-fixture stand (public 0.1.0 install, local update simulation to the local
0.1.1 ZIP, Remove with unsaved text, standalone restore/save, look follow after
update); upstream audits at `fc23e843` (incl. 03:09:52Z follow-up, 0 commits
since); rewritten `prepare-addon-entry.ps1` fixed during the real run and live
run exit 0 with the updated entry/patch generated in `dist\`; upstream catalog
tests with the updated entry passed (13/13 `addons_page`, 1/1
`who_made_an_addon` in a separate `fc23e843` clone); public CI run `52206337057`
and release workflow run `52209788540` both succeeded; release `v0.1.1` (id
`500278352`, "rustypad 0.1.1", 2026-12-28T02:55:24Z) has 4 assets by
`github-actions[bot]` (ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`); owner
supplied the new VirusTotal link (hash matches); local package rebuilt
(6,579,126 bytes, `76497f26...b502c301`). Independent review: round 1 on base
`50229b4` — **APPROVE WITH FIXES** (no BLOCKER/HIGH); round 2 on the full
v0.1.1 candidate — **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/
wording findings plus optional LOW fingerprint hardening); all findings
addressed, final delta re-review confirmed before the local commit. No broader
approval verdict is claimed.

Still remaining:

- **0.1.1 catalog PR #7111 merged (catalog now lists 0.1.1):**
  <https://github.com/gelenmedya/rustyfiles/pull/7111> was merged by maintainer
  `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; base parent `713e7158` + head
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; merge changed only `addons.json`,
  +9/-9; 0 review comments, 0 review submissions, 1 issue comment). Maintainer
  comment 2026-12-28T15:09:04Z confirmed reading the changes since 0.1.0 and
  that the ZIP matches its hash; rustypad 0.1.1 (experimental) is in Settings →
  Add-ons. The earlier PR CI run `52219521222` overall failure was only the
  pre-existing upstream `deny` job (check-linux, build-arm64, check-linux-app,
  test and build succeeded; exact cargo-deny log requires GitHub sign-in). Fresh
  upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16`; `addons.json` 107,547 bytes,
  SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`; `docs/addons.md` gained
  the Start-menu shortcut rule (no impact on rustypad). Still remaining: public
  HTTPS 0.1.1 install/Open/live look/Remove and real public 0.1.0 → 0.1.1
  update.
- **Real version-to-version update through a public release:** NOT verified.
  The 2026-12-28 isolated stand update was a **local simulation** using the
  local 0.1.1 ZIP; a real public 0.1.0 → public 0.1.1 update (and public HTTPS
  install/Open/live look/Remove with the published 0.1.1 package) must be
  checked in an isolated stand now that 0.1.1 is published.
- **Local symlink test run:** the 11 file-symlink test bodies have still never
  been executed locally (they ran in CI per the fail-closed helper); a local
  symlink-capable (Developer Mode/elevated) run remains optional.
- **Full interactive `test-addon-lifecycle.bat`** (owner clicks): AST/helper
  checks and timeout-smoke were verified earlier, but the full UI flow has not
  been run end to end; the version now derives from `Cargo.toml` (currently a
  0.1.1 → 0.1.2 local simulation).
- **Manual owner review** (local `docs/MANUAL_TESTING.md`): EN/RU recovery
  warnings and inline dialog error visuals (unit-tested only, not visually
  verified), Windows DPI 125%/150%, physical Cyrillic/IME, clipboard,
  drag/resize/snap, each RustyFiles appearance control click-through; for 0.1.1
  optionally the live dialog visual pass (picker vs standard Windows dialog,
  Unicode/spaces in the Windows dialog) and the symbolic-link/permission save
  scenarios with Developer Mode/admin. The 2026-12-28 live dialog matrix
  already covered the main paths; see gaps listed above.
- **Not live-simulated for 0.1.1:** RustyFiles hook available but `--pick`
  helper failing (DLL fallback to the real Windows dialog is source-verified);
  an injected COM failure showing the modal dialog (unit-tested path); standard
  Windows dialog Unicode/spaces separately.
- **Not implemented (upstream limitation):** RustyFiles Settings page / "Use
  rustypad as the default text editor" toggle. Only the manual
  `text_editor_path` workaround exists (installed copies via `current` junction;
  multi-select opens only the first file; owner's Zed setting untouched). No
  unofficial hack, no maintainer contact.
- **Forced GPU failure and old-Windows material fallback at runtime** (fallback
  logic unit-tested only; not tested on this Windows 11 26300 / RTX 3060
  machine).
- **Optional local report:** copy the public 0.1.1 release's
  `release-metadata.json` plus CI-built ZIP/`.sha256` into gitignored `dist\`
  (and run `prepare-addon-entry.ps1`) if the owner wants `addon-check.bat`'s
  Stage B/C section to report PASS locally; the local-build ZIP differs. Do not
  commit `dist\`.
- **ARM64 build/package** (not claimed); no code signing.
- **0.2.0 "Everyday comfort"** features (tabs, find/replace, line numbers,
  recent files, font selection, drag and drop, larger files) and optional
  catalog `locales` are planned only, not implemented.

## Known limitations

- Single window/document; no tabs/find-replace/line numbers/recent files yet.
  0.1.0 and 0.1.1 are released; the catalog now lists 0.1.1 (experimental) and adds COM
  dialogs and link-safe/`ReplaceFileW` saving; 0.2.0 features are planned only.
- UTF-8 only; 16 MB read cap; whole document in memory; saves are not capped
  at the 16 MiB read limit.
- Saving (0.1.1): symbolic links and junctions are resolved and the
  target is updated in place; existing Windows targets use `ReplaceFileW`,
  whose single preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`) verifies
  creation time, DACL, ADS, hidden and system attributes. Hard links are broken
  by `ReplaceFileW` (other hard-link names keep the old content).
  `resolve_target` captures `logical_path` in the same pass, so
  `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution (load: one `resolve_target` call; after save: the final `second`
  `ResolvedTarget`), with no independent second parent resolution.
  EFS/encryption/compression/owner/SACL preservation is not claimed or tested;
  EFS detection is not implemented. Read-only targets (including targets behind
  a link) are refused. Retargeting (including retarget to
  missing/directory/changed junction parent) is `ConflictKind::Retargeted`;
  `ReadFileError::SymlinkLoop` is localized; a Save As retarget race for a
  different chosen path shows `save_as_retargeted_message` instead of Reload
  (the EN/RU strings and pure `is_retargeted`/retarget logic are
  unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the race itself is not automated).
  Resolution between the final re-check and `ReplaceFileW`/rename remains a
  best-effort race; an external content change between the second hash check
  and `ReplaceFileW` is best-effort; the absent-target rename can overwrite a
  concurrently appeared file; the temp inherits the folder ACL (kept 1175–1177
  temps can be broader than a restrictive target DACL). `same_file_path` compares existing paths by
  exact canonical final path (on-disk case and long name instead of 8.3
  aliases; distinct files in case-sensitive folders stay distinct), treats
  differing existence as different, and falls back to ASCII-case-insensitive
  comparison only when both paths are missing or cannot be canonicalized
  (best-effort for those cases). **11 file-symlink test bodies** skipped on
  this non-admin machine (error 1314) and still need CI or a symlink-capable
  run. The 0.1.0 release itself still used temp+rename (replaced links, lost
  these attributes/streams).
- File dialogs (0.1.1) use COM `IFileOpenDialog`/`IFileSaveDialog`;
  RustyFiles' own picker appears only when the user's per-user RustyFiles
  integration hook is enabled (not a documented add-on API), otherwise the
  modern Windows dialog is shown. Dialog failures other than Cancel show a
  localized modal error. rustypad does **not** modify its environment:
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` stay untouched so the
  picker stays in the launching instance/config group (an isolated group with
  no running instance starts a picker-only RustyFiles process using the
  isolated config). Live checks covered hook ON/OFF, Open EN/RU, Save As
  new/overwrite, selecting an existing file, Cancel/focus, Unicode + spaces,
  recovery during a dialog and isolated-env routing; not live-simulated: hook
  available but its helper failing (source-verified DLL fallback), injected COM
  failure (unit-tested path), standard Windows dialog Unicode/spaces
  separately. The 0.1.0 release used legacy `comdlg32` dialogs, which the hook
  did not intercept.
- No RustyFiles add-on settings page or default-editor integration: the
  contract has no generic add-on settings/actions/editor registration; settings
  are hardcoded for five first-party add-ons (`has_settings("rustypad")` is
  false); the existing Settings → System → Tools → Text editor (F4) path is a
  manual workaround only (installed copies via `current` junction; multi-select
  opens only the first file; no theme/lang args). See
  `docs/INTEGRATION.md` §3.2.
- Orphaned sibling save temp files can remain after a forced termination before
  rename (left deliberately; may hold newest bytes) and are kept deliberately
  on `ReplaceFileW` errors 1175/1176/1177 because the message points to them;
  recovery snapshots are the primary protection.
- External document changes detected on save, not live-watched.
- Save As relies on Windows overwrite prompt for existing chosen paths.
- No single-instance lock; multiple processes are allowed. Recovery is
  multi-instance safe: each action touches only exact-identity record(s) of the
  current session / offered snapshot, never sibling, offered, corrupt, future
  or non-canonical files. Honest recovery limits:
  - up to ~900 ms of typing after a pause, or up to ~2 s during continuous
    typing, can be lost on forced termination (the 2 s watchdog is armed once
    per typing streak; no leading write on the first keystroke);
  - timer snapshots are written atomically without `sync_all` (weaker
    power-loss durability than document save); restore handoff and pre-prompt
    flushes use `sync_all`;
  - writes serialise the whole document to JSON synchronously on the UI thread
    (large 16 MiB documents may cause jank every ≤2 s; not benchmarked);
  - PID reuse, exit code 259, or access denied are treated as alive (snapshot
    not offered; never overwrites live data);
  - partial/corrupt/empty/future/mismatched dead-owner temp files are preserved
    indefinitely; corrupt/future/mismatched final snapshots are preserved;
  - startup stale-temp cleanup failure shows a warning until the next start;
  - a persistent delete failure can leave an extra/stale snapshot (warning
    shown; source data preserved);
  - a restore handoff write failure blocks restore until disk space/permissions
    are fixed (source snapshot kept);
  - a persistent source-removal failure after handoff can leave a duplicate
    snapshot (retried on the next successful snapshot write/clear).
- HyperGlass respects `rf-glass` behaviour: stays `Starting` while window is
  hidden/minimised/completely covered; starts when visible; falls back on error.
- No code signing; unsigned binaries.
- `gpui-component` pinned 1.1.0; vendored `gpui_renderer_d3d11` 0.3.0 one-line
  patch must be revisited on future GPUI updates.
- No generic RustyFiles API to hand a selected file to an add-on or to register
  an editor; documented File types path limitation (versioned path).
- No headless UI automation suite; real-process window-message script exists
  (`test-recovery-e2e.bat`) but does not replace manual GUI review.
- `release.yml` runs only on the clean-history public repo: 0.1.0 — CI run
  `52125419364`, Release run `52125424062` (both jobs), release `v0.1.0` with
  4 assets; 0.1.1 — CI run `52206337057` success, Release run `52209788540`
  (both jobs) success, release `v0.1.1` (id `500278352`, "rustypad 0.1.1")
  with 4 assets by `github-actions[bot]`. Do not
  full-rerun the release workflow after publishing and never delete any
  tag/release. Post-release 0.1.0 commits on `main` (script fixes `0635357`,
  `073a5c4`, docs `2f50c1d`, `d674dd6`, `50229b4` and the 0.1.1 review/release
  commits) are **not** in the tagged `v0.1.0` archive; they were published as
  part of `v0.1.1` (`2f5f727`). Local `main` is 3 docs commits ahead of
  `origin/main` (`0168aa1`, `be6283e`, `b679e91`, not pushed).
- A real version-to-version update through a second public release is not
  tested; only local same-bytes simulations and the 2026-12-28 isolated stand
  update with the local 0.1.1 ZIP exist. A real public 0.1.0 → 0.1.1 update
  with the published release remains untested, as does public HTTPS
  install/Open/live look/Remove with the published 0.1.1 package.
- Upstream `main` moves fast. The 2026-12-28 audits (incl. 03:09:52Z follow-up)
  verified `main` `fc23e843` with `addons.json` byte-identical to `b7be8850`
  (91,383 bytes, SHA-256 `8B121961…E944C660`, 25 entries, rustypad 24th at
  index 23, last `dockplay`) and `docs/addons.md` unchanged since `52ab3c6c`.
  Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was
  merged 2026-12-28T15:08:44Z (merge commit `9af80104`, only `addons.json`
  +9/-9) and the catalog now lists rustypad 0.1.1 as experimental. Fresh
  upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23 (last `rustytree`), entry equal to
  `dist/addons-entry.json`; `docs/addons.md` (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) added
  the Start-menu shortcut rule (`name` must be a valid file name; no own
  Start/HyperSearch shortcut) — no impact on rustypad (`name` `rustypad`, no
  shortcut). Releases API was rate-limited (403) on the 2026-12-29 check;
  latest stable/prerelease were not re-queried (previously `v1.3.4` /
  `v1.3.5-beta.3`).
- Maintainer follow-ups (not in 0.1.0): symbolic-link handling/`ReplaceFileW`
  permission preservation with regression tests, and RustyFiles picker parity
  via COM `IFileOpenDialog`/`IFileSaveDialog`, were implemented and **released
  in 0.1.1** and are now listed in the catalog. The 11
  file-symlink tests still skip on this non-admin local machine; they ran in
  CI (fail-closed helper; inferred from the passing test jobs since raw logs
  need GitHub sign-in). EFS/owner/SACL preservation is not claimed.
- `docs/addons-entry.template.json` and `docs/upstream-addons.patch.template`
  are kept only because `addon-check.ps1` requires the files; they are
  historical placeholders and must not be submitted (the generated artifacts
  live in gitignored `dist\`). `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new`, `dist\addons.json` are the 0.1.1 generation from the
  real release; the old 0.1.0 artifacts were overwritten.
- Agent system (OpenCode V2): permissions/policies are real runtime controls
  (now maximum autonomy: shell runs non-denied local commands without prompts)
  but **not a complete sandbox** — scripts/APIs/unanticipated syntax can
  potentially bypass shell-pattern denies; write scopes are static per agent;
  Upstream Guardian/Designer stay read-only only by orchestrator assignment +
  prompt; three-child concurrency is a soft policy (no hard runtime
  concurrency/token/cost limit); subagents stop when Desktop closes and are not
  resumed automatically; existing sessions keep their stored agent/model unless
  switched or recreated.
- Residual doc note: two agent role prompts (`.opencode/agents/orchestrator.md`
  and `.opencode/agents/release.md`) still contain older wording about the
  recovery `remove_all` concern / two-action list. Agent prompts are outside
  the docs write scope; a separate owner-approved system task should refresh
  them.

## Next tasks

1. **Verify the published release after the merged catalog update (owner):**
   release `v0.1.1` is published (tag `v0.1.1` = `2f5f727`, 4 assets, ZIP
   6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`); CI, release workflow, the
   fixed `prepare-addon-entry.ps1` live run (entry/patch in `dist\`), the new
   VirusTotal link (hash matches), upstream catalog tests with the updated
   entry (13/13 `addons_page`, 1/1 `who_made_an_addon`) and catalog PR
   [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (merged by
   `gelenmedya` 2026-12-28T15:08:44Z, merge commit `9af80104`; catalog now
   lists 0.1.1 as experimental in Settings → Add-ons) are done. Remaining:
   verify public HTTPS install/Open/live look/Remove with the published 0.1.1
   package and a real public 0.1.0 → 0.1.1 update in an isolated stand, plus
   owner manual checks. Local `main` is 3 docs commits ahead of `origin/main`
   (`0168aa1`, `be6283e`, `b679e91`); the owner usually pushes manually.
2. **Owner manual checks (local):** complete the local `docs/MANUAL_TESTING.md`
   checklist — 0.1.1 dialog/save checks, optional Unicode/spaces in the
   standard Windows dialog, symbolic-link/permission save scenarios with
   Developer Mode/admin (or rely on CI), EN/RU recovery warnings and inline
   dialog errors, Windows DPI 125%/150%, physical Cyrillic/IME, clipboard,
   drag/resize/snap, each RustyFiles appearance control; optionally run the full
   `test-addon-lifecycle.bat` flow (remember **Not Now / Escape** when the kept
   snapshot dialog appears; version-derived local simulation, currently
   0.1.1 → 0.1.2) and `test-recovery-e2e.bat`.
3. **Release hygiene:** keep `v0.1.0` and `v0.1.1` tags/releases immutable;
   never delete them or full-rerun `release.yml` after publishing. For any
   future version, bump version in `Cargo.toml` + `assets/windows/rustypad.rc`
   (+ lock root), commit on `main`, tag `vX.Y.Z`, let CI build/publish, then
   replace the existing catalog entry (never append) with a new VirusTotal link
   and PR title per `docs/addons.md`. Agents never push, open/interact with
   upstream PRs, or contact the maintainer; the owner alone performs external
   publication.
4. **Now that 0.1.1 is catalogued (PR #7111 merged):** start the planned 0.2.0
   "Everyday comfort" work (tabs, find/replace, line numbers, recent files,
   font selection, drag and drop, larger files — see `docs/ROADMAP.md`);
   optional catalog `locales`; any upstream proposal for default-editor
   integration remains separate from rustypad releases unless the owner decides
   otherwise.
5. **Optional local report:** copy the public 0.1.1 release's
   `release-metadata.json` and CI-built ZIP/`.sha256` into gitignored `dist\`
   and run `addon-check.bat` for a local Stage B/C report; do not commit
   `dist\`.
