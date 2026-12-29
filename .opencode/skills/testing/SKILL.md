---
name: testing
description: Verification commands, quality gates, isolated RustyFiles stand, regression rules and honest evidence categories for rustypad.
---

# Testing and quality gates

Use for QA, verification, baseline audits, regression tests and reporting.
Never claim a check passed unless it was actually run and observed.

## Current repository state (2026-12-29)

- **Version 0.1.2 — Everyday comfort and full localization — is a LOCAL RELEASE
  CANDIDATE only** (`Cargo.toml`, `Cargo.lock` root, `assets/windows/rustypad.rc`
  `0,1,2,0`; bump commit `4795261`; final code HEAD `73584a0`). All 0.1.2
  commits are local on `main`; nothing pushed, tagged, released, published or
  cataloged. Latest public release/tag and catalog listing remain **0.1.1**
  (`v0.1.1` = `2f5f727`; catalog PR #7111 merged 2026-12-28T15:08:44Z; catalog
  lists 0.1.1 experimental).
- Local package `dist\rustypad-0.1.2-x64.zip` = **7,120,196 bytes**, SHA-256
  `bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`,
  `origin: local-build`, exe VERSIONINFO 0.1.2 — **local-only, never catalog
  provenance** (local values will be updated after the ZIP is rebuilt for the
  final README; README no longer cites them).
- **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`):
  COMPLETED — ALL PASS, no defects** (details below).

## Automated commands (repository root)

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
cargo audit
```

Owner double-click scripts (safe to rerun):

- `setup.bat` — verifies/installs pinned Rust + dependencies and pins
  `cargo-audit` **0.23.0** (`cargo install cargo-audit --locked --version
  0.23.0 --force` when the detected version differs/missing).
- `check.bat` — runs the full suite + debug/release builds + `cargo audit`
  0.23.0; fails with a "run setup.bat" hint if the pinned audit binary is
  absent/wrong.
- `package.bat` — builds `dist\rustypad-<version>-x64.zip` (current version
  **0.1.2**: `rustypad-0.1.2-x64.zip`), `.sha256`, `rustypad-256.png`,
  `package-manifest.json` marked `local-build`; local-only.
- `addon-check.bat` — local readiness report (Stage A PASS; the Stage B/C
  section looks for `dist\release-metadata.json`, `dist\addons-entry.json`,
  `dist\addons.patch` and compares metadata hash/size with the local
  `dist\rustypad-<version>-x64.zip`; the local-build ZIP differs). On
  2026-12-29 (0.1.2 local candidate) exit 0: Stage A PASS, Stages B/C `[----]`
  locally because the public `release-metadata.json` is not in `dist\` (and the
  catalog entry is still 0.1.1). For a local B/C PASS copy the public release's
  metadata + CI ZIP/`.sha256` into gitignored `dist\` — optional, not catalog
  provenance.
- `test-addon.bat` — isolated RustyFiles stand (local manifest or
  `-PublicEntry`); `-SkipPackage -PrepareOnly` prepares without launching.
- `test-addon-lifecycle.bat` — owner-guided semi-automated Remove/Update
  lifecycle verifier strictly under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). It
  derives the current version from `Cargo.toml` and simulates the next patch
  version with the same bytes (**currently 0.1.2 → 0.1.3**; earlier 0.1.1 →
  0.1.2, 0.1.0 → 0.1.1). When the update phase offers the kept standalone
  snapshot, press **Not Now / Escape** (Restore/Discard consume it and the
  preservation check fails). Full flow needs owner clicks; not run end to end.
- `test-recovery-e2e.bat` — automated real-process recovery check against
  `target\release\rustypad.exe` using Win32 `PostMessageW` window messages in
  an isolated `%TEMP%\rustypad-recovery-e2e-<guid>` config; **11 checks in
  0.1.2** (8 in 0.1.1); requires an interactive Windows desktop; **not** part
  of `check.bat` or CI; exit 0 with final `E2E_RECOVERY_OK` only if all pass.
- `test-tabs-e2e.bat` — automated real-process tabs check (isolated temp
  config; **11 checks**; `E2E_TABS_OK`; interactive desktop; not in
  `check.bat`/CI).
- `test-ui-e2e.bat` — automated real-process UI check (**25 checks**, 6 phases:
  F10 menus/settings, Select All refocus, find/replace confirm/save, look
  language de→fr live + font dialog keyboard, recovery manager
  restore/delete/Alt+D/close, session notice UIA Escape; modifier-clear wait
  included). Requires an interactive desktop; not in `check.bat`/CI; **25/25
  on the final 0.1.2 build (`E2E_UI_OK`, no flakes/retries, all processes
  stopped)**; earlier 25/25 on the `bd37eb3` code build in PS 5.1 (2 runs),
  `.bat`, PS 7.7.1.

Set `RUSTYPAD_NO_PAUSE=1` for non-interactive runs where supported (it only
skips final "Enter" pauses, not owner clicks in RustyFiles).

## Test layout and current baseline (0.1.2, 2026-12-29)

- `src/*.rs` unit tests cover cli, file_io helpers (ReplaceFileW mapping
  2/5/32/33/1175/1176/1177, `keeps_temporary_file`, `display_path`,
  `logical_target`/`is_retargeted`, large-file paths/guards), document,
  workspace/tabs policy, find (case/Unicode whole-word/replace), encodings
  (detection/decode/encode/representability), gutter, fonts, recent, session,
  look parse/colors/watcher, theme priority/palettes/alpha/glass washes,
  materials fallback table, settings parsing/paths/legacy, i18n
  (49 languages, completeness/placeholders/plural/bidi/discard wording/
  `match_tag`/precedence), `file_dialog` helpers, recovery
  roundtrip/corruption/identity checks/handoff/stale-temp cleanup/liveness/
  listing, associations ownership logic (KTX rollback under synthetic root).
- Integration tests: `tests/encodings.rs` (17), `tests/file_io.rs` (41,
  including 11 symlink bodies that skip locally), `tests/language.rs` (10),
  `tests/recent.rs` (10), `tests/recovery.rs` (16, real child processes,
  byte-identical isolation checks, handoff, stale temps, isolated add-on
  Remove/Update filesystem simulation), `tests/session.rs` (7),
  `tests/settings.rs` (8), `tests/startup.rs` (11), `tests/theme_contrast.rs`
  (5).
- **Current total (2026-12-29, 0.1.2 local candidate):** `cargo test --locked
  -- --nocapture` reports **480 passed** = 355 lib + 17 `encodings` + 41
  `file_io` + 10 `language` + 10 `recent` + 16 `recovery` + 7 `session` + 8
  `settings` + 11 `startup` + 5 `theme_contrast`; prints **11 `SKIP ... Windows
  error 1314`** lines, so **469 tests actually executed** locally. **The 11
  file-symlink test bodies are not verified locally** (non-admin, Developer
  Mode off; explicit `SKIP`; helper panics/fails when `CI`/`GITHUB_ACTIONS` is
  set). **Public CI has not run for 0.1.2 yet**, so those 11 are not verified
  for 0.1.2 in any environment; a local symlink-capable run or the future
  public CI is required. For 0.1.1 they ran in public CI/release build
  (inferred from passing jobs; raw CI logs require GitHub sign-in). The
  executed `file_io` tests include junction retarget, hard-link alias, the
  single `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`, hidden +
  system plus DACL/ADS/creation time), cross-folder symlink save, Save As over
  symlink, retarget conflicts, deleted symlink, read-only target, loops, etc.
- **0.1.2 local verification:** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) exit 0
  (fmt `--check`, check, clippy `-D warnings`, tests, debug + release builds,
  `cargo audit` 0.23.0 exit 0 with 0 vulnerabilities and two allowed
  unmaintained-crate warnings `paste 1.0.15`, `ttf-parser 0.25.1`; log
  `.agent/reports/0.1.2-final-check.log`). **Final QA on the 0.1.2 build (HEAD
  `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects.** Final E2E on this build: tabs 11/11 (`E2E_TABS_OK`),
  recovery 11/11 (`E2E_RECOVERY_OK`), UI E2E 25/25 (`E2E_UI_OK`, no
  flakes/retries, all processes stopped; earlier 25/25 on `bd37eb3`). de-DE
  discard recheck 9/9 (`Nicht jetzt | Löschen | Wiederherstellen`, `Löschen`
  == ButtonDelete; Not Now keeps snapshot/original; Löschen removes snapshot,
  leaves original; fits at 125%; fr-FR `Supprimer` spot-check PASS; no missing
  glyphs). Startup/Open error real GUI checks 28/28: single missing path exits
  cleanly via Enter/Escape/OK click/WM_CLOSE/X (EN); multi-path both orders
  (`missing valid`, `valid missing`, EN) open valid tab clean, one localized
  single-error dialog, WM_CLOSE ignored while modal, dismiss keeps doc editable
  (marker typed, exact snapshot, title `*valid.txt`), Don't Save exits 0
  original unchanged; RU quick pass (localized `Не удалось открыть файл`/`ОК`,
  WM_CLOSE ignored, Escape dismisses, typing works, localized unsaved dialog,
  exit 0). Honest limit: native File→Open dialog failure not automated;
  in-session message path covered by multi-path batch error + structured-notice
  tests, body verified visually (not a UIA text node). Curated owner
  screenshots: 18 PNGs in QA evidence (`ui-verify-0.1.2-final-7c1e3b9a\
  owner-screens\`), staged for owner review in local gitignored
  `dist\screenshots-0.1.2\`; tracked `docs/screenshots/` remain 0.1.1 until
  approved. Earlier real GUI QA (isolated configs/fixtures, evidence temp
  folders): keyboard/a11y PASS after fixes (initial HIGH Space `WM_CHAR` leak
  found and fixed in `96d5b86`, covered by UI E2E); localization GUI ALL PASS
  on `4b32b81` (22/22 look language scenarios incl. precedence/fallback; live
  de→fr→zh-Hans→ar→ru in 150–400 ms preserving text/modified/undo/redo;
  find/font/manager/session notice/open startup error dialog live translate;
  19-language layout sheets no tofu; 49/49 `--lang` startup smoke; E2E
  11/11+11/11); find narrow-scaled wrap fix PASS 28/28 (de/es/ru/en at 760×500,
  text_percent 125 + normal 1100×740); discard labels verified
  fr/he/ar/uk/pl/ru and German corrected to `Löschen` (`73584a0`).
- M9 integration checks (2026-12-29): `test-addon.ps1`,
  `test-addon-lifecycle.ps1`, `prepare-addon-entry.ps1` parse 0 errors PS 5.1 +
  7.7.1; `prepare-addon-entry.ps1` offline fixtures PASS PS 5.1/7 (new 0.1.2 +
  old 0.1.1 without `uninstall` requires `-LegacyRemovalReviewed`, inserts
  `"uninstall": "--uninstall"` once after `locales`, preserves
  `locales.zh-Hans`/other fields; existing 0.1.2/newer with `uninstall`
  updates without gate; unexpected-uninstall/legacy-with-uninstall negatives
  rejected; outputs byte-identical PS 5.1/7); `--uninstall` isolated
  (`RUSTYPAD_CONFIG_DIR`) twice exit 0, no window/process, config unchanged,
  real HKCU untouched (**real registry cleanup/registration NOT live-verified**;
  association unit tests use KTX rollback under a synthetic root); startup
  file errors close the launch window (OK/Enter/Escape/window close),
  in-session Open errors keep the document — final-build real GUI checks
  **28/28 PASS** (single missing path Enter/Escape/OK/WM_CLOSE/X; multi-path
  both orders with valid tab clean, one localized error, modal WM_CLOSE
  ignored, dismiss keeps doc editable, Don't Save exits 0 original unchanged;
  RU quick pass; native File→Open dialog failure not automated; in-session
  message path covered by multi-path batch error + structured-notice tests).
- **0.1.1 released history (2026-12-28):** `cargo test --locked` reported 138
  passed = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`, 127 executed
  locally (11 symlink skips); `test-recovery-e2e.bat` 8/8; local package
  6,579,126 bytes SHA-256 `76497f26...02b502c301` (local-only); public CI run
  `52206337057` success; release workflow run `52209788540` both jobs success;
  release `v0.1.1` id `500278352` published 2026-12-28T02:55:24Z with 4 assets
  by `github-actions[bot]` (ZIP 6,575,782 bytes SHA-256 `dafd1863...0a1c6e`);
  catalog PR #7111 merged 2026-12-28T15:08:44Z (catalog lists 0.1.1); upstream
  catalog tests with the updated entry passed (13/13 `addons_page`, 1/1
  `who_made_an_addon` at `fc23e843`). Public HTTPS 0.1.1 install/Open/live
  look/Remove and real public 0.1.0 → 0.1.1 update remain unverified.
- **M7 deferred:** syntax highlighting and Markdown preview are NOT in 0.1.2
  (`.agent/reports/0.1.2-m7-decision.md`); no tests/code exist for them.
- `cargo audit` (pinned `cargo-audit` 0.23.0): exit 0, no known
  vulnerabilities, two allowed warnings for unmaintained transitive crates
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192); no fixed versions currently (re-confirmed 2026-12-29).
  All scripts check the direct binary `cargo-audit.exe --version`
  (`cargo-audit 0.23.0`); `cargo audit --version` prints `cargo-audit-audit
  0.23.0`.
- No headless GPUI test harness. UI behaviors are verified by real
  captures/manual checks (owner-local Git-ignored `docs/MANUAL_TESTING.md`) or
  the real-process window-message scripts (`test-recovery-e2e.bat`,
  `test-tabs-e2e.bat`, `test-ui-e2e.bat`); do not invent GUI results.

## Public release verification and catalog acceptance (history)

- **0.1.1 (2026-12-28):** tag `v0.1.1` =
  `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (at release; local
  `main` later also contains the unpushed 0.1.2 commits). Public CI run
  `52206337057` success; release workflow run `52209788540` both jobs success;
  release `v0.1.1` (id `500278352`, 2026-12-28T02:55:24Z, 4 assets by
  `github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256
  `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`).
  `Cargo.lock` diff from `v0.1.0` was only the root version line; workflows
  unchanged; four vetted pinned actions. Owner-supplied VirusTotal link
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (hash matches the published ZIP; agents cannot inspect the JS results page).
  Catalog entry/patch generated from the real release by
  `prepare-addon-entry.ps1` (fixed during the first real run: verify temp dir
  `git init`-ed, rejects `Skipped patch`; live run exit 0) in gitignored
  `dist\`; PR #7111 merged 2026-12-28T15:08:44Z (merge commit `9af80104`;
  only `addons.json`, +9/-9); catalog now lists 0.1.1 (experimental).
- **Upstream check 2026-12-29T17:54–17:58Z (fresh; Releases API unavailable):**
  `main` `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (workspace `1.3.6-beta.1`,
  tags `v1.3.6-beta.1` `97aa18ae...`, `v1.3.5` `f64254b4...`);
  `docs/addons.md` 10,891 B, `docs/addons/look.md` 6,290 B (83 lines),
  `docs/addons/catalogue.md` 6,473 B (81 lines) all byte-identical to `34496a8`;
  `addons.json` 145,025 B, SHA-256 `3d2464fd...69361e3d`, 34 entries, `rustypad`
  index 23 unchanged 0.1.1 with `locales.zh-Hans`, no `uninstall`; no generic
  settings/editor API; no upstream old-host uninstall gate; host patch base
  `e3a96bd` 554 commits behind (`integration/rustyfiles-editor.patch` rebased
  to `bf12bb79`, commit `64d4a40`; apply check + rustfmt OK, full host
  compile/tests NOT run). Summary `docs/UPSTREAM_TRACKING.md`; PR assessment
  `.agent/reports/0.1.2-pr-assessment.md`: no host code PR required for 0.1.2;
  catalog PR owner-only after public release; **do not add `uninstall` to the
  live catalog entry before maintainer coordination** (unpatched hosts run the
  live catalog `uninstall` against installed 0.1.0/0.1.1).
- **0.1.0 historical (2026-12-27):** clean-history public repo
  `thebefast6239/rustypad`: `main` = 3 commits, tag `v0.1.0` = `31ceda6`;
  CI run `52125419364` success; Release run `52125424062` both jobs success;
  release `v0.1.0` published 2026-12-27T15:06:22Z with 4 assets (ZIP 6,528,740
  bytes, SHA-256 `d1d6b8dc...880bd`); catalog PR #7018 merged
  2026-12-27T21:05:44Z (merge commit `c4f5c954`); upstream catalog tests with
  the final 0.1.0 entry 13/13 at `f93bce69`/`c34d2e7c`; public HTTPS
  install/Open/live look/Remove + recovery verified in an isolated copy.

## Isolated RustyFiles stand

- `test-addon.bat` / `scripts/test-addon.ps1` copies installed RustyFiles to
  `dist\test-addon\rustyfiles-copy`, creates isolated `rustyfiles-config` and
  `rustypad-config`, writes local manifest pointing to local ZIP with computed
  SHA-256/size, and launches with `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_MULTI_INSTANCE=1`,
  `RUSTYPAD_CONFIG_DIR`.
- `test-addon-lifecycle.bat` builds on the same stand for Install → Open →
  Remove with unsaved text → optional standalone Restore → local Update
  simulation; stops only processes under `dist\test-addon`, never touches main
  RustyFiles/rustypad configs.
- Never modify the main RustyFiles installation/settings or use real user
  documents for destructive/forced-termination tests. Use temp dirs; tests use
  `RUSTYPAD_CONFIG_DIR` for isolation. Real `.txt` registry testing must use a
  disposable Windows profile — never the owner's working profile.
- Local manifest/lifecycle simulations do not replace public HTTPS release
  verification. 0.1.1 isolated stand used a local ZIP (not the published 0.1.1
  package); 0.1.2 has no stand/public HTTPS run yet. The full interactive
  `test-addon-lifecycle.bat` flow and real public version-to-version updates
  remain owner-manual/untested.
- `addon-check.bat`: Stage A PASS; Stage B/C PASS locally only if the
  gitignored `dist\` holds the public release's `release-metadata.json`, the
  CI-built ZIP/`.sha256` (matching metadata), and generated
  `addons-entry.json`/`addons.patch`.

## Quality gates (proportional)

- Gate 0 Baseline: Git status/HEAD, protect existing changes, scope and
  acceptance criteria.
- Gate 1 Upstream: fresh relevant RustyFiles check for integration/UI/
  materials/CLI/dependencies/packaging/release; `/addon`, `/sync-upstream`,
  `/release` always fresh.
- Gate 2 API: exact version/signature/features/platform/source verified before
  using new APIs; no invented methods.
- Gate 3 Implementation: real behavior, no fake buttons/stubs, errors handled,
  scope respected, working functionality preserved.
- Gate 4 Automated Verification: commands above proportionate to risk; full
  set for substantial or release-stage changes.
- Gate 5 Independent Review: actual diff reviewed by `reviewer` for substantive,
  integration, UI or data-safety changes; BLOCKER/HIGH fixed.
  - 0.1.1 history: round 1 on base `50229b4` **APPROVE WITH FIXES**, round 2 on
    full candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH); all findings
    addressed, final delta re-review confirmed before local commit.
  - 0.1.2 history: M8a reviewer REQUEST CHANGES → fixed `d85a923`; QA HIGH
    Space `WM_CHAR` leak (M8A-D1) → fixed `96d5b86`, QA re-verified; M8 final
    reviewer **APPROVE WITH FIXES** (ButtonDiscard wording + LOWs) → fixed
    `2032621`/`73584a0`; no final delta re-review of the final tree is claimed;
    **final QA on the 0.1.2 build (`73584a0`) COMPLETED — ALL PASS, no defects**
    (de-DE discard 9/9, startup/Open errors 28/28, final E2E 11/11+11/11+25/25,
    18 curated owner screenshots captured).
- Gate 6 Documentation: affected docs/status/upstream tracking updated, manual
  checklist accurate.
- Gate 7 Owner Handoff: build ready, Git clean/committed locally, simple owner
  run path, honest limitations; manual checks remain the owner's.

## Repair discipline

- On failure/review finding: classify → root-cause → assign → fix → rerun
  relevant checks → re-review if needed. Max three failed attempts on one root
  cause; then stop, involve `researcher`/`architect`, change approach or record
  blocker. Never disable checks, weaken tests or hide warnings to pass.

## Evidence categories for reports

Always separate: automated test result, real-process window-message check,
real GUI capture/check, simulation (e.g. local Update 0.1.1 → 0.1.2, or 0.1.2
→ 0.1.3), owner manual check, and unverified scenario.

Known unverified areas (as of 2026-12-29 evening for the 0.1.2 local candidate;
0.1.0/0.1.1 history remains as recorded above):

- Public push/CI/tag/release/catalog for 0.1.2; the 11 file-symlink tests for
  0.1.2 (skip locally, public CI not yet run); real public 0.1.1 → 0.1.2 update
  and public HTTPS 0.1.2 install/Open/live look/Remove (no 0.1.2 release);
  public HTTPS 0.1.1 install/Open/live look/Remove and real public 0.1.0 →
  0.1.1 update still unverified.
- Real Windows `.txt` registration / Default Apps flow / cleanup on a
  disposable profile (unit tests use rolled-back synthetic transactions;
  isolated `--uninstall` left real HKCU untouched); full host patch
  compile/tests (network unavailable); fresh commits on upstream `main` after
  `bf12bb79` (upstream moves fast; Releases API unavailable at last check).
- 47 AI translations not native-speaker reviewed; RTL layout stays LTR; native
  file dialogs keep open-time language; screen-reader speech not automated;
  physical DPI 125/150%, physical Cyrillic/IME, real drag/snap, forced GPU
  failure/old-Windows runtime fallback, ARM64; no code signing.
- Native File→Open dialog failure is not automated (in-session dialog message
  path covered by multi-path batch error + structured-notice tests; message
  body verified visually, not as a UIA text node). Curated 0.1.2 screenshots
  are staged locally for owner review; tracked `docs/screenshots/` remain 0.1.1
  until approved.
- 0.1.1 known limits remain (EFS/owner/SACL not claimed; link-swap/external-
  change/absent-target races best-effort; kept temp inherits folder ACL;
  Save As retarget race app branch code-inspected only; full interactive
  `test-addon-lifecycle.bat` not run end to end).
