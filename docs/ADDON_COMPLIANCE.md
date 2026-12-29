# Add-on compliance audit — rustypad 0.1.1 released and listed; 0.1.2 local release candidate

## 0.1.2 development delta (local release candidate, 2026-12-29; not pushed, tagged, published or cataloged)

- **Status:** repository version **0.1.2** (bump `4795261`; final code HEAD
  `73584a0`; all commits local). Latest public release/tag and catalog listing
  remain **0.1.1** (`v0.1.1` = `2f5f727`, release id `500278352`, ZIP
  6,575,782 B; catalog `addons.json` at upstream `bf12bb79` still lists 0.1.1
  at index 23 with `locales.zh-Hans`, no `uninstall`). Local package
  `dist\rustypad-0.1.2-x64.zip` (7,120,196 B, SHA-256 `bd59802a...65f10ce`,
  `origin: local-build`) is local-only and never catalog provenance. Nothing
  was pushed/tagged/published/PR'd for 0.1.2.
- **Rule 2 (public CI from tag) / Rule 3 (pinned entry) / Rule 7 (tried PR):**
  `NOT YET APPLICABLE / PENDING` for 0.1.2 — no public CI run, tag, release or
  catalog PR exists yet; the 0.1.1 rows below remain the latest satisfied
  public release evidence. Local `package.bat` and `addon-check.bat` (Stage A
  PASS, B/C `[----]`) are local evidence only.
- **Rule 5 (`uninstall`) — pending maintainer coordination:** 0.1.2
  development builds add opt-in per-user `.txt` registration (Settings → .txt
  files in Windows → Set up / Remove listing; writes under `HKCU\Software`
  `Classes\rustypad.Text`, `Classes\.txt\OpenWithProgids`,
  `RegisteredApplications`; no elevation; Windows `UserChoice` untouched) and
  exact single-argument `--uninstall` headless ownership-checked cleanup. Per
  rule 5 a package that changes anything outside its own folder/settings needs
  `"uninstall": "--uninstall"` in the catalog entry. However, unpatched
  RustyFiles runs the live catalog's `uninstall` argument against whatever
  version is installed and there is **no upstream version gate** at
  `bf12bb79`; adding the field now would launch installed 0.1.0/0.1.1 with
  `--uninstall`. **Do not add `uninstall` to the live catalog entry until the
  rollout is agreed with the maintainer.** `prepare-addon-entry.ps1` requires
  `-LegacyRemovalReviewed` to introduce the field for a release newer than
  0.1.1 (offline fixtures pass PS 5.1/7, preserving `locales.zh-Hans` and
  other fields). Real registry registration/removal is **NOT TESTED**
  live (owner safety): unit tests use rolled-back transactions under a
  synthetic root; isolated `--uninstall` runs (`RUSTYPAD_CONFIG_DIR` set)
  exited 0 with no window/process, config unchanged and real HKCU untouched.
  The `.txt` listing must be disclosed when the catalog entry is updated.
- **Rule 6 (`look.json` live following), rule 4 (no surprises) and
  accessibility:**
  - **All 49 RustyFiles languages** (`en`, `tr` + 47 locale catalogs) are
    embedded (no external files/crates) and followed live from `look.json`
    `language` with English fallback; live switch updates menus/tabs/title/
    status/find/font dialog/recovery manager/session notice/open dialogs while
    preserving text/cursor/undo; native file dialogs keep open-time language.
    RTL text shaped; layout stays LTR (GPUI 0.3.0 crates.io limitation); 47
    translations AI-authored, **not native-speaker reviewed**; no upstream
    locale data copied. Verified by tests (`tests/language.rs` 10 + i18n unit
    tests) and real GUI QA (22/22 scenarios, 49/49 startup smoke, 19-language
    layouts, live switches).
  - **Keyboard/a11y work (M8):** F10 menu bar keyboard, virtual Tab focus
    cycles + Space/Enter + focus rings in recovery manager and Editor Font
    dialog, Escape dismiss for session notice, accessible names/roles for
    tabs, dialogs, find panel, editor, buttons, loading progress. GPUI limits
    documented (no ARIA live/hidden/disabled, no global Tab traversal, modal
    background not hidden, no Alt mnemonics, no High Contrast adaptation; UIA
    tree verified, screen-reader speech not automated). QA keyboard/a11y PASS
    after fixing a HIGH Space `WM_CHAR` leak (`96d5b86`).
  - **Contrast tests (5):** built-in Solid palettes pass essentials with
    documented exceptions (Light tertiary ~3.32, Dark tertiary card ~4.21 /
    window ~4.48); custom colours/accents can lower contrast.
  - **No new network/telemetry/autostart/admin:** settings extended
    (`line_numbers`, `editor_font`, `editor_font_size`, `restore_session`),
    `recent.json` and metadata-only per-process session files beside settings;
    recovery per tab and manager with identity-checked Delete only; `.txt`
    registration uses `winreg 0.56` transactions and Windows Default Apps only
    on explicit user action; `--uninstall` exact single argument.
- **Tests / E2E (2026-12-29, local):** `check.bat` exit 0 (fmt/check/clippy/
  tests/debug+release builds/`cargo audit` 0.23.0 exit 0 with 0 violations and
  two allowed warnings `paste 1.0.15`, `ttf-parser 0.25.1`); `cargo test
  --locked` reports **480 passed** = 355 lib + 17 encodings + 41 file_io + 10
  language + 10 recent + 16 recovery + 7 session + 8 settings + 11 startup + 5
  theme_contrast; **11 file-symlink test bodies skipped locally** (Windows
  error 1314; 469 executed locally; helper fails closed under
  `CI`/`GITHUB_ACTIONS`; public CI not yet run for 0.1.2). **Final QA on the
  0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2,
  SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects.** Final E2E on this build: `test-tabs-e2e.ps1` 11/11
  (`E2E_TABS_OK`), `test-recovery-e2e.ps1` 11/11 (`E2E_RECOVERY_OK`),
  `test-ui-e2e.ps1` 25/25 (`E2E_UI_OK`, no flakes/retries, all processes
  stopped; earlier 25/25 on `bd37eb3`, PS 5.1 ×2, `.bat`, PS 7.7.1; requires
  interactive desktop, not in CI). de-DE discard recheck 9/9 (`Nicht jetzt |
  Löschen | Wiederherstellen`, `Löschen` == ButtonDelete; Not Now keeps
  snapshot/original; Löschen removes snapshot, leaves original; fits at 125%;
  fr-FR `Supprimer` spot-check PASS; no missing glyphs). Startup/Open error
  real GUI checks 28/28 (single missing path Enter/Escape/OK/WM_CLOSE/X EN;
  multi-path both orders, valid tab clean, one localized error, modal
  WM_CLOSE ignored, dismiss keeps doc editable, Don't Save exits 0 original
  unchanged; RU quick pass localized `Не удалось открыть файл`/`ОК`, exit 0).
  Honest limit: native File→Open dialog failure not automated (in-session
  message path covered by multi-path batch error + structured-notice tests;
  body verified visually, not as a UIA text node). Real GUI QA passed
  keyboard/a11y, 49 languages/layouts/live switches, find narrow-scaled wrap
  28/28, discard wording. Curated owner screenshots: 18 PNGs in QA evidence,
  staged for owner review in local `dist\screenshots-0.1.2\`; tracked
  `docs/screenshots/` remain 0.1.1 until approved.
- **Host patch / editor integration:** optional separate
  `integration/rustyfiles-editor.patch` rebased to `bf12bb79` (`64d4a40`;
  apply check + rustfmt OK; full host crate compile/tests **NOT run** due to
  network); unmerged, not required for 0.1.2. No upstream generic settings/
  editor API exists. PR assessment: no host code PR required for 0.1.2; catalog
  PR remains an owner-only step after a public release (after `uninstall`
  coordination).
- **Not verified for 0.1.2:** public CI/CI-symlink tests, tag/release/official
  ZIP, VirusTotal link, catalog entry/PR/catalog tests, public HTTPS
  install/Open/live look/Remove, real public 0.1.1 → 0.1.2 update, real
  Windows `.txt` registration/Default Apps/cleanup, host patch compile/tests,
  native File→Open dialog failure automation, native-speaker review of the 47
  translations, physical DPI 125/150%, physical Cyrillic/IME, screen-reader
  speech, ARM64, code signing. Curated 0.1.2 screenshots await owner review;
  tracked screenshots remain 0.1.1.

## 0.1.1 release audit (2026-12-28; listed in the catalog)

Audited against RustyFiles `docs/addons.md` and actual upstream source. The
released version is **0.1.1 — Fixes and integration** (tag `v0.1.1` =
`2f5f72737cc555e216760d1d3a391a53a1496925` on `main`; local `main` is 3 docs
commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed;
public release published by GitHub Actions on 2026-12-28,
ZIP `rustypad-0.1.1-x64.zip` 6,575,782 bytes, SHA-256
`dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`, release id
`500278352`, 4 assets uploaded by `github-actions[bot]`; public CI run
`52206337057` success; release workflow run `52209788540` both jobs success).
The **catalog now lists 0.1.1** (experimental) in Settings → Add-ons: catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (created
2026-12-28T03:48:11Z; head `thebefast6239:update-rustypad-0.1.1` at
`5627d0a4081a8ceda9063e9bba89e826ce5f38a3`, base `main` `fc23e843`; only
`addons.json` changed, +9/-9) was **merged** by maintainer `gelenmedya` on
2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352` = base parent `713e7158` + head
`5627d0a`; merge changed only `addons.json`, +9/-9; 0 review comments, 0
review submissions, 1 issue comment). Maintainer comment 2026-12-28T15:09:04Z:
"Merged, thank you. I read the changes since 0.1.0 and the zip matches the
hash. It's in Settings > Add-ons now." The updated 0.1.1 entry/patch were
generated from the real release by the fixed `scripts/prepare-addon-entry.ps1`
(live run exit 0) into gitignored `dist\`, upstream catalog tests with the
updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon`), and the
owner supplied a new VirusTotal link (hash matches the published ZIP; agents
cannot inspect the JS results page). The pre-merge PR CI run `52219521222`
overall failure was only the pre-existing upstream `deny` job (build/test jobs
passed; unrelated PR #7112 same pattern). Fresh upstream check 2026-12-29:
`main` = `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237);
`addons.json` 107,547 bytes, SHA-256
`F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
entries, `rustypad` still index 23, last `rustytree`, entry equal to
`dist/addons-entry.json`; `docs/addons.md` gained a Start-menu shortcut rule
(171 lines, 10,612 bytes, SHA-256
`BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; no impact
on rustypad); releases API was rate-limited (403) on the 2026-12-29 check, so
latest stable/prerelease were not re-queried (previously `v1.3.4` /
`v1.3.5-beta.3`). Public HTTPS install/Open/live look/Remove and a real public
0.1.0 → 0.1.1 update with the published 0.1.1 package remain unverified. Independent review history:
round 1 on base `50229b4` **APPROVE WITH FIXES** (no BLOCKER/HIGH; MEDIUM
retarget-to-missing-target bug, MEDIUM stale 0.1.0/0.2.0 version/docs, LOW/NIT
items); round 2 on the full v0.1.1 candidate **APPROVE WITH FIXES** (no
BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
hardening); all findings addressed and final delta re-review confirmed before
the local commit; no broader approval verdict is claimed. The latest fresh
audit for 0.1.1
was on 2026-12-28 by `upstream-guardian`: upstream `main`
`fc23e84318373ce685a0fcde589f24454ef63ece` (2026-12-27T22:10:11Z, "rustyfiles
1.3.5-beta.3"), 15 commits since `b7be8850` with zero net `.rs` changes;
`docs/addons.md` unchanged since `52ab3c6c` (169 lines, SHA-256
`6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`);
`addons.json` byte-identical to baseline (91,383 bytes, SHA-256
`8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
entries, `rustypad` 24th index 23, last `dockplay`); latest stable `v1.3.4`,
latest prerelease `v1.3.5-beta.3`; workspace version `1.3.5-beta.3`;
`rf-gpui` pin unchanged; `rf-glass` source unchanged. A follow-up fresh check
at **2026-12-28T03:09:52Z** (after the `v0.1.1` release; report
`.agent/reports/upstream-audit-0.1.1-public.md`) found `main` **unchanged**
(0 commits since; `docs/addons.md`/`addons.json` byte-identical; snapshots
`.agent/upstream/addons.json`, `.agent/upstream/addons.md`). **No add-on
contract or `look.json` change; no mandatory adaptation for 0.1.1.** Earlier:
full audit at
`fc08c41` (2026-12-27 ~15:40 UTC); checks at 2026-12-27 21:25–21:33 UTC and
21:48–21:51 UTC (`b7be8850`, 25 entries, last `dockplay`). The 2026-12-28
audit also confirmed: no generic add-on settings/actions/editor contract
(`has_settings("rustypad") == false`); `text_editor_path` / `edit_in_text_editor`
behavior; picker hook env behavior. rustypad's local pinned `rf-glass`
dependency remains `d8a815dac73a374ae00fd76a747cae0e1d870ca8`. See
`docs/UPSTREAM_TRACKING.md` and `docs/INTEGRATION.md`.

Statuses: `PASS`, `PARTIAL`, `FAIL`, `NOT TESTED`, `NOT APPLICABLE`, `BLOCKED`.

Evidence dates: 2026-12-27 (0.1.0 public release, catalog generation/HTTPS
verification/tests, PR #7018 merged 2026-12-27T21:05:44Z) and 2026-12-28 (0.1.1
release publication, CI run `52206337057`, release run `52209788540`, local
checks, audit `fc23e843` incl. 03:09:52Z follow-up, live dialog matrix,
isolated stand with local update simulation, catalog script fixed during the
real run and live run exit 0, upstream catalog tests with the updated entry
13/13 + 1/1, documentation sync). Environment: Windows 11 Pro x64 (NT
10.0.26300), Rust
1.100.0; isolated RustyFiles test copy reported
`1.3.5-nightly.20261225.g71619f2`; installed main RustyFiles was later observed
as `1.3.5-nightly.20261227.ga6a400d`; main RustyFiles settings were never
modified.

## A. Official list rules (`docs/addons.md` § "The rules for the list")

| # | Requirement and source | Status | Required changes / gap | How verified | Actual result |
| --- | --- | --- | --- | --- | --- |
| 1 | **Public source under an open licence** in its own repository; list `license` names it (`addons.md` rule 1) | `PASS` | None | Public repo <https://github.com/thebefast6239/rustypad> (id 1513876191, public, created 2026-12-27T14:47:57Z); clean `main` history = 3 commits (`7b4bd9b` initial snapshot → `3d5cb91` publish draft-URL fix → `31ceda6` docs/actions record; `main` = `origin/main` = tag `v0.1.0` = `31ceda69c7421c6b0afc4ea72879722973427ca8` at release time); fresh temp clone + GitHub API audit: only refs `main` + `v0.1.0`, 132 paths, no `OWNER_GUIDE.md`/`FIRST_RELEASE.md`/`MANUAL_TESTING.md` anywhere in history, no `.agent/`, `dist/`, `target/`, env/keys/secrets; `LICENSE` MIT | Public source and clean history verified |
| 2 | **Built by public CI from a tag**: zip made by repo workflow from `vX.Y.Z` tag and attached to that tag's release by `github-actions[bot]`, never uploaded by hand (`addons.md` rule 2) | `PASS` for 0.1.0 and 0.1.1 | None; 0.1.1 catalog PR #7111 merged 2026-12-28T15:08:44Z | 0.1.0: CI run `52125419364` (push `main`, `31ceda6`): success; Release run `52125424062` (tag `v0.1.0`, `31ceda6`): `build` job `161179747478` success and `publish` job `161186198280` success; release id `499676540`, published 2026-12-27T15:06:22Z, 4 assets all uploaded by `github-actions[bot]`. **0.1.1:** CI run `52206337057` (push `main`, `2f5f727`, attempt 1) success; Release run `52209788540` (tag `v0.1.1`, `2f5f727`, attempt 1) `build` job `161450786533` success 02:29:03–02:54:56Z (artifact `rustypad-release-bundle` 6,587,390 bytes) and `publish` job `161460841190` success 02:55:02–02:55:26Z; release id `500278352`, name "rustypad 0.1.1", published 2026-12-28T02:55:24Z, `draft: false`, `prerelease: false`, author `github-actions[bot]`, 4 assets all uploaded by `github-actions[bot]`; not a full rerun after publish; `Cargo.lock` diff only root version line; workflows unchanged. Old pre-clean runs `52118822362`/`52118855807` are historical only, not provenance | Real CI builds and workflow-attached releases verified for 0.1.0 and 0.1.1 |
| 3 | **Pinned** list entry with URL, SHA-256, size; RustyFiles refuses differing download (`addons.md` rule 3; `addons.rs`) | `PASS` for 0.1.0 and 0.1.1 (catalog lists 0.1.1; PR #7111 merged 2026-12-28T15:08:44Z) | Real public 0.1.1 HTTPS install/Open/live look/Remove remains to verify post-merge | 0.1.0: `scripts/prepare-addon-entry.ps1` plain invocation exit 0 against the public release; entry pins `files.x64` URL, sha256 `d1d6b8dc...880bd`, size `6528740`; real HTTPS install had RustyFiles check SHA-256 against the entry. 0.1.1: live run exit 0 of the rewritten/fixed script generated `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`) pinning `files.x64` URL `.../download/v0.1.1/rustypad-0.1.1-x64.zip`, sha256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`, size `6575782`; PR #7111 merged (+9/-9 only `addons.json`); catalog lists 0.1.1 | Entry verified against each release; 0.1.1 is now listed in the catalog (real public HTTPS install with the published 0.1.1 package not yet verified) |
| 4 | **No surprises**: no self-update past pinned version, no Windows startup unless user enables, admin only on demand, network use only as described (`addons.md` rule 4) | `PASS` | None | Source audit/grep: no updater, startup, network client, telemetry, shell/registry write APIs; `Cargo.toml` dependency list; docs state unsigned and no network | rustypad has no network code, no self-updater, no autostart, no admin requests, no telemetry; all consistent with catalog description |
| 5 | **Undoes itself**: `uninstall` argument only if it changes anything outside its own folder and settings (`addons.md` rule 5; `addons_page.rs` remove flow) | `NOT APPLICABLE` | None; if future changes outside own folder/settings, add safe `--uninstall` | Full filesystem/registry audit: writes only settings `%APPDATA%\rustypad`, recovery `%LOCALAPPDATA%\rustypad\recovery`, document temp/target; no startup/registry/task/service/association writes | No `uninstall` field required; final entry and patch omit it; explained in docs |
| 6 | **Follows look.json**: reads at start and follows live theme/colours, accent, font, text size, language (English fallback), material incl. HyperGlass (`addons.md` rule 6, § "The look") | `PASS` | Recommended manual: click through every RustyFiles appearance sub-page (font dropdown, custom colours, each HyperGlass slider) on the owner's machine | § B below; § C; real isolated RustyFiles live changes + look.json replacement + public HTTPS live look run (`dark/mica` → `light/solid` → `dark/mica` within ~1 s preserving unsaved text) + automated tests | All fields parsed/applied live; some fields verified through look.json replacement rather than each RustyFiles UI control |
| 7 | **Tried**: PR says what was tried, Windows version, what was not tried; picture helps (`addons.md` rule 7) | `PASS` for 0.1.0 and 0.1.1: PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) **merged** 2026-12-28T15:08:44Z by `gelenmedya` (merge commit `9af80104`; only `addons.json`, +9/-9), title `rustypad in the add-on list is 0.1.1`, honest tried/not-tried list and new VirusTotal link included | None; post-merge public HTTPS/real update verification still pending | PR [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by `gelenmedya` 2026-12-27T21:05:44Z (merge commit `c4f5c954`; only `addons.json`, +27/-0) with the English body from `docs/ADDON_SUBMISSION.md` (now historical), honest tried/not-tried lists, Windows 11 Pro x64 (NT 10.0.26300) / NVIDIA RTX 3060, screenshots; VirusTotal scan link supplied on request; maintainer merge comment confirmed source at `v0.1.0` clean, no detections, SHA-256 matches. 0.1.1: PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) opened 2026-12-28T03:48:11Z (head `thebefast6239:update-rustypad-0.1.1` at `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`, base `main` `fc23e843`; only `addons.json`, +9/-9; mergeable true, `mergeable_state: unstable`; 0 comments/reviews); `docs/ADDON_SUBMISSION.md` updated with real release facts/links, VirusTotal link and updated tried/not-tried list; `dist\PR_TITLE.txt` = `rustypad in the add-on list is 0.1.1`, `dist\PR_BODY.md` written with real links, ZIP hash/size and upstream test results. Upstream PR CI run `52219521222` overall `failure`: `check-linux`, `build-arm64`, `check-linux-app`, `test` (Windows workspace tests) and `build` succeeded; only `deny` (`EmbarkStudios/cargo-deny-action@v2`) failed — pre-existing upstream issue unrelated to rustypad (unrelated PR #7112 same pattern; PR #7090 description notes it; exact log requires GitHub sign-in) | Accepted and listed as `experimental` (24th of 25 at `b7be8850`/`fc23e843`, last `dockplay`); maintainer commit `471d0a4c` reformatted entry only; PR #7111 merged 2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9; 0 review comments, 0 review submissions, 1 issue comment) and the catalog now lists 0.1.1 (experimental); maintainer comment 2026-12-28T15:09:04Z confirmed reading the changes since 0.1.0 and that the ZIP matches its hash |

## B. `look.json` contract and live synchronization

Source: `docs/addons.md` § "The look: `look.json`", `addons.rs` / `addon_look.rs`,
`crates/rf-glass/src/lib.rs`, HyperTask/RustyWallpaper/RustyGroups/RustyNotes
sources; upstream re-verified at `fc08c41` (optional `locales` added to
`docs/addons.md`, not relevant to `look.json`).

| Requirement | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| Fields `version`, `theme`, `theme_setting`, `language`, `accent`, `font`, `text_percent`, `material`, `glass`, `colors` | `PASS` | None | `look::tests::full_look_file_is_parsed_with_every_color_and_alpha`, unknown/missing value tests | All fields parsed; version 1 accepted, other versions refused without crash |
| Full palette `window`, `sidebar`, `content`, `card`, `text`, `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`, `accent_text`, `hover`, `pressed`, `selection`, `danger` | `PASS` | None | `look.rs` parse test asserts 15 colors in `colors` plus `accent`; `theme.rs` override/priority tests; visual screenshots | Every semantic entry flows to palette; missing entries use theme defaults; `accent` wins over `colors.accent` |
| `#RRGGBB` and `#RRGGBBAA` parsed; alpha kept/composed over material | `PASS` | None | `look::tests::hex_colors_accept_six_or_eight_digits_only`, `alpha_composition_matches_source_over_opaque_ground`; `theme::palette_composes_alpha_over_solid_ground_and_keeps_raw_over_materials` | Six/eight digit accepted, invalid rejected; Solid/Black composite opaque; DWM/glass keep alpha; glass washes replace window/content alpha |
| Lookup via `RUSTYFILES_LOOK`, then exe-relative two folders above program folder, standalone without file | `PASS` | None | `look::tests::look_path_prefers_the_environment_and_otherwise_uses_two_folders_above`; real RustyFiles launch set env; standalone launch without env | Real rustypad from RustyFiles inherited `#4CC2FF`/Mica; standalone launched dark Solid; path unit test passes |
| Robustness: missing, empty, corrupt JSON, unknown fields, unknown values, missing optional, future version, delete/recreate, temporary unavailability; no crash; last valid kept | `PASS` | None | `look.rs` parse tests + `watcher_applies_replacements_and_keeps_last_good_through_failures` (atomic replace, corrupt, empty, delete/recreate, version 9, missing); no panics | All cases keep last valid look or default without panic; only valid changed look emits event |
| Live follow while running; RustyFiles replaces file atomically; directory/polling reliable | `PASS` | None | 500 ms byte-comparing poll loop; real isolated RustyFiles changed look.json and rustypad updated within ~1 s; public HTTPS run switched dark/mica → light/solid → dark/mica within ~1 s; automated watcher tests with rename replacement | Live updates worked for Light, Dark, Black, accent, text size, Mica/Solid/HyperGlass; bytes comparison catches replacements even with same metadata |
| Updates preserve document, unsaved text, Undo/Redo, selection, cursor; no editor recreation; no UI freeze | `PASS` | Manual physical undo/selection check optional | Live test typed text, changed look multiple times (transparent/dark/glass/Black/ru/scale), text and modified marker remained; public HTTPS run preserved `Public HTTPS release check: unsaved text ✓` through dark/mica → light/solid → dark/mica; code path never recreates `TextareaState` or calls `set_value` on look updates; only palette/fonts/title/material updated | Text preserved across all live changes; editor entity untouched. Undo/redo/selection not explicitly scripted live, relies on unchanged editor entity (manual checklist) |
| No repaint for unchanged settings | `PASS` | None | `LookWatcher::poll` returns `None` when bytes and parsed look unchanged; `recompute_appearance` returns before theme/material calls when `ResolvedAppearance` equal | No redraw/theme update for unchanged bytes/look; tested unchanged poll returns None |

## C. Themes, colours, materials, HyperGlass

| Requirement | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| Themes System, Light, Dark, Black; Black independent opaque mode with no incompatible materials | `PASS` | None | `theme.rs` tests (`builtin_palettes...`, `black_theme_never_requests_glass_or_materials`); real rustypad captures light/dark/black; real isolated RustyFiles theme switch | Black uses `#000000` window/content, opaque Solid even with `material: glass`; verified visually and in unit tests |
| Whole UI uses shared semantic palette (title bar, menus, dropdowns, buttons, hover/pressed, editor, caret, selection, status bar, dialogs, warnings, scrollbars, borders, dividers, icons); no stray hard-coded chrome colours | `PASS` | None identified; scrollbar styling visual not separately captured | `theme.rs` palette mapping; `app.rs` uses `Palette` for all chrome; `theme::apply_component_theme` sets editor colors/fonts; screenshots light/dark/black/ru/menu/dialog | UI elements render from palette; visual captures show consistent accent/surfaces; editor selection/caret from palette |
| gpui-component editor does not keep incompatible theme | `PASS` | None | `apply_component_theme` sets ThemeMode, background/foreground/borders/caret/selection/scrollbars, highlight editor colours and mono/UI sizes; called at startup, look change, glass shown/failure | Editor surface/caret/selection match palette in screenshots; component theme synced |
| User theme folders' resolved colours via passed palette | `PASS` | None | Look `colors` override all semantic entries; unit test `look_file_wins_over_command_line...`; live replacement test with custom accent/palette in temp look-src | Custom palette values applied verbatim; no approximation |
| Follow RustyFiles default; explicit local override possible; returning to Follow; old settings don't block | `PASS` | None | `settings.rs` legacy test; `theme.rs` priority tests; real Settings menu click Local Black→black UI, settings saved `local/black`, then Follow→look light restored | Default appearance `follow_rusty_files`; local override explicit; legacy `theme` stays Follow |
| Priority: local overrides > look.json > CLI args > system > safe defaults | `PASS` | None | `theme.rs` tests (look wins over `--theme`; local override; standalone system/CLI); documented in README/ARCHITECTURE/INTEGRATION | Exact order implemented and tested |
| Real window materials Solid, Mica, Mica Alt, Acrylic via DWM | `PASS` | None | `materials.rs` applies DWM backdrop values 1/2/4/3 and immersive dark mode; real captures of Solid, Mica, Mica Alt, Acrylic (light Mica fix); DWM attribute query returned 2 for Mica | Real DWM backdrops active; light Mica corrected via immersive dark-mode sync; Acrylic visibly sampled/blurred background window |
| HyperGlass via official `rf-glass` dependency pinned to specific commit; not copied; not floating main | `PASS` | None | `Cargo.toml`: `rf-glass = { git = ".../rustyfiles", rev = "d8a815d..." }`; `Cargo.lock` pins rev; `rf_glass::attach/set_look/detach/state` used; real capture over colourful GLASSBG showed blur/refraction. Upstream `crates/rf-glass/src/engine.rs` changed +63/-7 since `11c2033` (`b9a34a3d`, `4f77a19a`, `ff20b630`: Windows 10/Dock glass internals, no public API change); pin intentionally kept at `d8a815d` | compiles and runs with pinned crate; real HyperGlass visual confirmed (colorful blurred/refracted background, not imitation) |
| HyperGlass compatibility with GPUI 0.3.0 composition | `PASS` | None | Initial failure `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED` diagnosed; vendored official `gpui_renderer_d3d11` 0.3.0 one-line `CreateTargetForHwnd(hwnd, true)` (same as rf-gpui, documented, Apache-2.0 license kept); re-test HyperGlass Running | After patch engine reached `Running`; window transparent; glass visible; `vendor/gpui_renderer_d3d11/README.md` documents patch |
| HyperGlass parameters `frost`, `tint`, `refraction`, `saturation` passed to `rf_glass::set_look`; `surface` applies wash strength | `PARTIAL` | Manual visual check of each slider separately recommended; implementation complete | `materials.rs` calls `set_look` with four values; `Palette` applies `glass_washes` with surface; tests `glass_values_clamp...`, `glass_washes...`; live replacement tests changed frost 20→90/surface 10→90 and real look changes; real RustyFiles default glass params wrote `{52,50,67,62,50}` | frost blur and surface wash visibly changed; refraction/tint/saturation parsed/clamped/forwarded to rf-glass but each was not individually captured on real UI |
| Switching between HyperGlass and other materials and back without restart; fallback on GLASS failure to Acrylic then Solid; Black->Solid; old Windows->Solid | `PARTIAL` | Live forced-failure and Windows 10/11 21H2 hardware check not possible here; pure fallback logic tested | Real live switches Glass→Mica→MicaAlt→Acrylic→Solid→Glass and back succeeded; unit tests `materials_need_windows_11_22h2...`, `mica_and_acrylic_fall_back...`, `glass_failure_falls_back_to_acrylic_then_solid`; DWM errors fall back Solid in code | Switching works live; fallback decisions unit-tested; actual GPU-failure/old-Windows runtime fallback is `NOT TESTED` on this Windows 11 26300 RTX 3060 machine (code path reviewed) |
| Resources released on material change/window close; no leftover processes | `PASS` | None | `Materials::detach_glass`, `shutdown`, `Drop`; live material switches detached glass; real Remove killed process leaving no rustypad processes | No residual HyperGlass after switching to Solid or closing; process ends cleanly |
| No black rectangles/artifacts/text loss during material/theme change | `PASS` | Continue manual review on other GPU/DPI | Visual captures light/dark/Black/Mica/MicaAlt/Acrylic/Glass; live switches; fixed light-Mica gray/transparent transition bugs found during testing | After fixes (accent policy clear + dark-mode attribute) no black/gray artifacts in captured states; note Mica Alt vs Mica subtle on dark desktop |

## D. Fonts, scaling, localization

| Requirement | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| Inherit interface font from `look.json`; separate monospace editor font | `PASS` | Manual font dropdown check in RustyFiles UI recommended | `theme::resolve_fonts` checks installed family; real primary RustyFiles look (`Bahnschrift`) loaded in early run; default Segoe UI Var Text screenshots; editor uses Cascadia Mono/Consolas | UI font requested family with installed fallback; editor mono separate; no silent fallback reported as requested font |
| `text_percent` actual values 87, 93, 100, 112, 125; scales UI text, menus, buttons, status bar, related sizes | `PASS` | None | Automated scaling test; captures at 87/93/100/112/125 Russian (scale-87..125); real live 100→125 via RustyFiles UI; menu widths measured dynamically | All five values render without overlap/clipping; title bar/status bar/buttons/menus/editor scale; real live change works |
| Windows DPI 100/125/150%; no double scaling; no clipping | `PARTIAL` | Owner/agent must test on 125% and 150% Windows display scaling; current environment 100% | Logical-pixel layout by GPUI; only text_percent multiplied; window min 760×500 logical; scaling captures at 100% DPI | No double scaling in code; 100% DPI verified; 125%/150% Windows DPI NOT TESTED in this environment |
| Localization architecture; all strings centralized; en + ru; English fallback for other languages (e.g. tr/de); live switch without restart/loss; documents not translated | `PASS` | Native file dialog visual pass in Russian optional | `i18n.rs` Key enum with both languages; test every key non-empty; fallback tests; real Russian menus/About/status/dialog captures; live look language changes; public HTTPS English UI run; document content untouched | All UI strings in `i18n.rs`; menus/settings/buttons/status/dialogs/errors translated; unknown language → English; live ru↔en updates; document text unchanged |
| Native file dialog titles and filters localized | `PASS` (0.1.0 and 0.1.1) | Optional manual visual pass for the standard Windows dialog Unicode/spaces path remains | 0.1.0: `file_dialog` accepted localized title/filter strings via legacy `comdlg32`, not intercepted by the hook. 0.1.1 (released 2026-12-28): COM `IFileOpenDialog`/`IFileSaveDialog` with localized title/filters, `FileDialogError` → localized modal error (Cancel is `Ok(None)`), no environment mutation; live checks in isolated configs (evidence `.agent/reports/live-dialog-*`) confirmed Russian Open title `Открыть` and filter `Текстовые файлы (...)`, EN/RU labels with hook ON/OFF, owner modality/Escape, Save As new/overwrite, selecting an existing file by row, Cancel/focus, Unicode+spaces folder/files, recovery during an open dialog, isolated env picker-only process; `file_dialog` helper unit tests cover UTF-16/filter buffers and verbatim-prefix stripping | Localized labels passed through `i18n` keys and shown live; RustyFiles picker appears only when the user's per-user integration hook is enabled (still not a documented add-on API), standard Windows dialog otherwise; not live-simulated: hook available with failing helper (source-verified DLL fallback), injected COM failure modal (unit-tested path), standard Windows dialog Unicode/spaces separately |

## E. CLI, settings, data safety, lifecycle

| Requirement | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| CLI `--theme system,light,dark,black` (separate arguments in real CLI as `--theme <value>`), `--lang <code>`, `--lang system`, no args, file path, unknown args ignored, spaces/Cyrillic/Unicode/relative/absolute, invalid values, ambiguous strategy, `--open`, `--` | `PASS` | Physical Cyrillic keyboard/IME check manual | `cli.rs` 10 unit tests; `tests/startup.rs`; real RustyFiles launch command line `rustypad.exe --theme system --lang system` with `RUSTYFILES_LOOK` (also observed in the public HTTPS run); `--theme` override verified in earlier MVP run; file open via test? see manual | Parser covers all forms; unknown long flag value consumed safely; missing value doesn't eat next flag; real RustyFiles args accepted; file path with spaces/Cyrillic parsed (unit) |
| Do not invent context-menu integration; document upstream limitation | `PASS` | None | `docs/INTEGRATION.md` §3 documents upstream `openrules`/File types and versioned path limitation; no fake registry/context-menu code. 2026-12-28 audit: no generic add-on settings/actions/editor contract (`has_settings("rustypad") == false`); "Use rustypad as the default text editor" is not implemented in 0.1.1 — manual `text_editor_path` workaround + upstream requirement documented in §3.2 | Limitation documented honestly; no imitation; no Settings page claimed |
| Settings/data outside versioned add-on folder; AppData app dir; survives update/remove; safe test override; legacy settings preserved; migration documented | `PASS` | None | Real isolated install/update/remove and public HTTPS install/remove: isolated config/recovery survived when add-on folder was removed; settings path unit tests; legacy fallback test; `RUSTYPAD_CONFIG_DIR` used in all isolated runs | Settings/recovery live in `%APPDATA%\rustypad` / `%LOCALAPPDATA%\rustypad` or config dir override; legacy `%APPDATA%\rustypad` read only as fallback, never blocks Follow; no writes inside add-on folder |
| Security/lifecycle: ordinary user process; no self-update, telemetry, analytics, hidden network, autostart, services, scheduled tasks, registry writes, automatic file associations, admin requests | `PASS` | None | Source audit + `cargo tree` dependency inspection (no HTTP client in rustypad; `rf-glass` graphics only), grep for registry APIs (only read-only `RegGetValueW`), no `Command`/process spawn, no network feature; no registry/startup code | No external system changes by rustypad; only read-only DWM accent/build/language lookups; unsigned noted |
| `uninstall` decision per official rules | `PASS` | None | Audit shows nothing outside own folder/settings changed; `docs/addons.md` rule 5 only requires uninstall if so | No `uninstall` field/argument; documented rationale; fake uninstall intentionally not added |
| Unsaved document on Update/Remove: RustyFiles may force-end process; minimal local recovery or prevention | `PASS` | Manual update-with-unsaved-text on a second public release still untested; update does not kill a running old process per upstream source | Real isolated Remove and public HTTPS Remove while rustypad had typed unsaved text: process ended by RustyFiles (window gone ~5 s on public HTTPS), recovery snapshot survived outside add-on folder; standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR` offered "Unsaved text recovered"; Enter/Restore restored exact text as a new modified untitled document and handoff wrote the new-PID snapshot then removed the old source (single record). Pre-release hardening: record-identity cleanup, synced `handoff_restore`, 2 s max interval, surfaced failures; `tests/recovery.rs` 16 integration tests; `test-recovery-e2e.bat` 8/8 (`E2E_RECOVERY_OK`, real window messages) | Unsaved text recovered after forced termination; restore never overwrites original path; kill right after Restore keeps the new snapshot; old version process during update continues (upstream keeps locked old folder) |
| User documents never deleted by app/remove | `PASS` | None | Removal deleted add-on folder only (upstream nuance: two runtime-locked files `rustypad.exe`, `THIRD_PARTY_NOTICES.md` remained in the add-on folder on disk right after Remove because the process was exiting; not a data-safety issue and no user documents involved); app writes a document only on explicit save — existing Windows targets via `ReplaceFileW`, new/absent targets via sibling temp file + rename; recovery uses a separate folder | No user document touched by uninstall/remove/settings cleanup |
| Save preserves symlinks and hand-set permissions (maintainer follow-up) | `PASS` (released in 0.1.1; 11 file-symlink test bodies skipped on the non-admin local machine, ran in CI per the fail-closed helper; not verified locally) | Optional local symlink-capable (Developer Mode/elevated) run of the 11 tests; 0.1.1 catalog PR; verify real public 0.1.0 → 0.1.1 update | 0.1.0 used temp+rename (replaced links; lost permissions/ACL/hidden/ADS/creation time). 0.1.1 (released 2026-12-28; base commit `50229b4` + review/release commits): `src/file_io.rs` resolves symbolic links/junctions and updates the target in place; existing Windows targets use `ReplaceFileW` (flags 0, temp in target folder, handle closed); the single local Windows preservation test `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden and system attributes plus DACL (SDDL via `icacls`/`GetNamedSecurityInfoW`), ADS and creation time (no separate attribute test); junction and hard-link tests passed (hard links are broken by `ReplaceFileW`, aliases keep old content); `resolve_target` captures `logical_path` in the same pass, so `DiskFingerprint.resolved_target` and `logical_target` come from one resolution (load: one `resolve_target` call; after save: the final `second` `ResolvedTarget`), with no independent second parent resolution; retarget detection (`ConflictKind::Retargeted`, including retarget to missing target/directory and junction retarget via `logical_target`/`is_retargeted`), deleted symlink distinction, dangling-link policy, read-only target behind a link, symlink loop (read localized `ReadFileError::SymlinkLoop` + save `SaveError::SymlinkLoop`), cross-folder symlink save (no temp debris in the link folder) tested. Save As retarget race error (`save_as_retargeted_message`): EN/RU strings and pure `is_retargeted`/retarget logic are unit/integration tested; the app branch (`is_open_document_path`/`handle_save_error`) is code-inspected only, the actual race was not injected live, and the Save As retarget race itself is not automated. `Replace*` messages show the temp path without the `\\?\`/`\\?\UNC\` prefix (`display_path`) and say "temporary file"/"во временном файле". `same_file_path`: existing paths compared by exact canonical final path (on-disk case/long name; distinct files in case-sensitive folders stay distinct), differing existence means different, ASCII-case-insensitive fallback only when both paths are missing/uncanonicalizable. Local suite 2026-12-28: full `check.bat` passed; `cargo test` reports **138 passed**; **127 tests actually executed** = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; **11 file-symlink test bodies skipped on this non-admin machine** (Windows error 1314; explicit `SKIP`; helper panics/fails if `CI`/`GITHUB_ACTIONS` is set) and are not counted as verified. Independent review: round 1 **APPROVE WITH FIXES** on base `50229b4`; round 2 **APPROVE WITH FIXES** on the full candidate (no BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint hardening); all findings addressed, final delta re-review confirmed before the local commit. Known limits: link swap between final check and `ReplaceFileW`/rename best-effort; external change between second hash check and replace best-effort; absent-target rename can overwrite concurrently appeared file; temp inherits folder ACL (kept 1175–1177 temp can be broader than target DACL); EFS/encryption/compression/owner/SACL preservation not claimed/verified; EFS detection not implemented | Released in 0.1.1; local suite 2026-12-28 executed 127 tests (incl. junction/hard-link/single preservation test); 11 symlink bodies skipped locally but ran in CI per the fail-closed helper (inferred from green CI `52206337057` and release build job `161450786533`; raw CI logs require GitHub sign-in); catalog PR #7111 merged 2026-12-28T15:08:44Z and now lists 0.1.1 (post-merge public HTTPS/real update verification pending) |

## F. Package format, CI release, metadata, catalog entry

| Requirement | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| Add-on id `rustypad`, executable `rustypad.exe` at ZIP root (no nested folder), runtime files beside it, no source/debug/target/logs/tests/settings | `PASS` | None | Public release ZIP verified exactly 4 root files `LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `rustypad.exe` (MZ header), no nested/extra/personal files; real public HTTPS install unpacked exactly those 4; installed exe SHA-256 `912e37ac682731dfb3fef9ee3885a2fb34a33a8789aef142c2a50821e70f6b59`; `package.ps1`/`prepare-addon-entry.ps1` ZIP checks; local `dist\rustypad-0.1.0-x64.zip` (6,528,611 bytes, SHA-256 `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`, `origin: local-build`) remains local only | CI-built package shape and installed files match contract exactly |
| Archive name `rustypad-<version>-x64.zip` | `PASS` for 0.1.0 and 0.1.1 | None | 0.1.0 public release asset `rustypad-0.1.0-x64.zip` verified; **0.1.1 public release asset `rustypad-0.1.1-x64.zip` verified (6,575,782 bytes, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`)**; local build `dist\rustypad-0.1.1-x64.zip` (re-run 2026-12-28 after README/screenshot refresh: 6,579,126 bytes, SHA-256 `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`, `origin: local-build`, `built_at` 2026-12-28T03:17:25Z; earlier 6,579,007-byte `07595d81...f7f9967` build is historical) is **not** catalog provenance | Correct pattern; public 0.1.1 asset verified |
| SHA-256 and exact size computed automatically for each archive | `PASS` | None | 0.1.0 CI-built release ZIP: **6,528,740 bytes**, SHA-256 `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`. **0.1.1 CI-built release ZIP: 6,575,782 bytes, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`**; matches release asset digest/size, release `release-metadata.json`, downloaded ZIP recomputation in the fixed `prepare-addon-entry.ps1` live run, `.sha256` line and the generated catalog entry (`files.x64.sha256`/`size` 6575782). Local build values stay local-only and are never catalog provenance | CI values verified against release, `.sha256`, metadata and downloaded ZIP for both releases |
| ARM64: only package if really supported and verified | `NOT TESTED` | Do not claim/package ARM64 until cross-build and real hardware test | Not built | No ARM64 package claimed or published |
| Official catalog package provenance from public CI (not local upload) | `PASS` for 0.1.0 and 0.1.1 | None | 0.1.0: CI run `52125419364` success; Release run `52125424062` `build` + `publish` both success; release `v0.1.0` published 2026-12-27T15:06:22Z by `github-actions[bot]`; 4 assets uploaded by `github-actions[bot]`. **0.1.1:** CI run `52206337057` success; Release run `52209788540` `build` + `publish` both success; release `v0.1.1` (id `500278352`, name "rustypad 0.1.1") published 2026-12-28T02:55:24Z by `github-actions[bot]`; 4 assets uploaded by `github-actions[bot]`; ZIP 6,575,782 bytes SHA-256 `dafd1863...0a1c6e` | Public CI-built package provenance verified for both releases |
| Release workflow: tag push trigger, tag/version/commit/main checks, Cargo.lock check, tests, pinned audit, release build, compatible ZIP, SHA-256/size, metadata, attach via Actions as `github-actions[bot]`, minimal permissions, pinned actions, 5-file bundle, idempotent publish | `PASS` for 0.1.0 and 0.1.1 | None | Locally validated (YAML/AST, temp-dir metadata/bundle, mocked `gh` scenarios) and exercised for real on the clean-history public repo: 0.1.0 Release run `52125424062` at `31ceda6` (`build` job `161179747478` success; `publish` job `161186198280` success); **0.1.1 Release run `52209788540` at tag `v0.1.1` = `2f5f727` (attempt 1): `build` job `161450786533` 02:29:03–02:54:56Z success (Run tests 02:39:45–02:44:25Z; artifact `rustypad-release-bundle` 6,587,390 bytes, digest `sha256:10a02cf2...1279e4ec9`), `publish` job `161460841190` 02:55:02–02:55:26Z success; not a full rerun after publish.** Workflows unchanged since 0.1.0; only the four vetted pinned actions used (non-blocking Node.js 20 deprecation annotation for pinned checkout/cache; they succeeded, not re-pinned). Old pre-clean runs `52118822362`/`52118855807` are historical only | Both jobs successful on clean history for both releases; v0.1.0 and v0.1.1 published and verified |
| Release workflow actual public run and assets attached by `github-actions[bot]` | `PASS` for 0.1.0 and 0.1.1 | None | 0.1.0 Release <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> (id 499676540): 4 assets by `github-actions[bot]`, ZIP 6,528,740 B SHA-256 `d1d6b8dc...880bd`. **0.1.1 Release <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1> (id `500278352`, name "rustypad 0.1.1", published 2026-12-28T02:55:24Z): draft false, prerelease false, author `github-actions[bot]`, exactly 4 assets all uploaded by `github-actions[bot]`:** `rustypad-0.1.1-x64.zip` (6,575,782 B, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`), `rustypad-0.1.1-x64.zip.sha256` (89 B, digest `sha256:f9dd4f5db99016559b65fbedf22129acbf5d9323615dbfa3207880742b0b2b51`), `rustypad-256.png` (23,841 B, digest `sha256:aa5542c408b17d4fd4d98f8b4f34b258ca31915812d3e132783550a4755ca9e4`), `release-metadata.json` (626 B, digest `sha256:773fc9d2f38c90ac333e0c562eee7c39f6b6ecf4e1dc2fb96be71a4390b3168f`, `origin: github-actions`) | Four assets published and verified for both releases |
| Push to `main` does not publish | `PASS` | None | `release.yml` only `on: push: tags: ["v*.*.*"]`; CI runs `52125419364` (push `main`, `31ceda6`) and `52206337057` (push `main`, `2f5f727`) created no release | Static verification and real clean-history runs confirm: main push only runs CI |
| Release rerun safety | `PASS` | None (do not full-rerun after publishing) | `publish` verifies existing published release against the bundle and no-ops when it matches; full rerun rebuilds ZIP with new timestamps/hash → fails closed without mutation; tags/releases never deleted. Mocked-`gh` scenarios covered idempotent no-op and mismatches; live publish run succeeded. A real post-publish full rerun was not exercised (it is expected to fail closed without mutation) | Fail-closed/idempotent design verified locally and live publish succeeded |
| Catalog entry exact upstream schema; no invented username/URL/hash/size; summary/description/usage English; license/by/author/source/icon/files/screenshots; no `uninstall` | `PASS` for 0.1.0 and 0.1.1 (listed in the catalog since PR #7111 merged 2026-12-28T15:08:44Z) | Optional `locales` still not used; post-merge public HTTPS/real update verification pending | 0.1.0: `dist\addons-entry.json` 2,699 B (sha256 `f13bbdb...`; listed in upstream `addons.json` at `b7be8850`, version 0.1.0). **0.1.1:** script-generated `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`, local/gitignored): `id/name: rustypad`, `version: 0.1.1`, `license: MIT`, `by: community`, `author: thebefast6239`, `experimental: true` preserved, `source: https://github.com/thebefast6239/rustypad`, `files.x64` URL `.../download/v0.1.1/rustypad-0.1.1-x64.zip` / sha256 `dafd...0a1c6e` / size `6575782`, icon `.../download/v0.1.1/rustypad-256.png`, English `summary`/`description`/`usage` preserved, 4 `screenshots` = raw `v0.1.1` docs/screenshots URLs, no `uninstall`, no `locales`; upstream catalog tests with this entry at `fc23e843` passed (`addons_page` 13/13, `who_made_an_addon` 1/1, filtered out 2907/2919); listed in upstream `addons.json` at 2026-12-29 `main` `fecd741` (107,547 bytes, 29 entries, `rustypad` index 23, last `rustytree`, entry exactly equals `dist/addons-entry.json`) | 0.1.0 entry accepted and listed (maintainer commit `471d0a4c` reformatted spacing/apostrophes only); 0.1.1 entry generated from the real release, catalog-test-verified and now listed in the catalog |
| Minimal patch updates only the rustypad entry in upstream `addons.json`; other entries unchanged | `PASS` for 0.1.0 and 0.1.1: PR #7111 **merged** 2026-12-28T15:08:44Z by `gelenmedya` (merge commit `9af801044d017ae152193ebc77310580fc39a352`; merge changed only `addons.json`, +9/-9; 0 review comments, 0 review submissions, 1 issue comment) | None; post-merge public HTTPS/real update verification pending | 0.1.0 historical: `dist\addons.patch` (3,165 B, 38 lines) appended rustypad after `rusty-rdc`; applied cleanly at `f93bce69` and `c34d2e7c`; PR #7018 merged 2026-12-27T21:05:44Z; upstream `fc23e843` has 25 entries, rustypad 24th index 23, last `dockplay`. **0.1.1 real run (2026-12-28):** first real run failed on a verification-dir bug (`git apply` in project worktree silently skipped patch); fixed (`+26/-4`: `git init` verify temp dir, non-zero fails, rejects `Skipped patch`); live run exit 0 generated UTF-8 no BOM / LF artifacts: `dist\addons.patch` **3,457 B, SHA-256 `6EDC110DFA40E7BE6B7A3C2FEADE390D8CA04104007D7564D50FFC800894F47D`, 42 lines, two hunks `@@ -793,7 +793,7 @@` and `@@ -801,20 +801,20 @@`**; `dist\addons.json.new` and identical `dist\addons.json` **91,383 B, SHA-256 `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`, 25 entries, only entry 23 differs, byte-identical outside it**; patch applies cleanly outside a Git repo with `-c core.autocrlf=false` and reproduces `addons.json.new` byte-identically. In `.agent/upstream-rustyfiles` at `fc23e843` with the patch applied (`M addons.json`, 91,383 B, SHA-256 `A8D7EE08...3A054`), catalog tests passed (13/13 `addons_page`, 1/1 `who_made_an_addon`) | 0.1.0 merged; 0.1.1 patch generated from the real release and upstream-catalog-test-verified; PR #7111 merged 2026-12-28T15:08:44Z (merge commit `9af80104`); fresh upstream 2026-12-29 `main` `fecd741` has the 0.1.1 entry at index 23 of 29 (last `rustytree`), exactly `dist/addons-entry.json` |
| VirusTotal scan requirement (`docs/addons.md` lines 36–38: source review + CI ZIP SHA-256 + VirusTotal scan before new entry/update) | `PASS` for 0.1.0 and 0.1.1: owner-supplied link (hash matches; verdict not inspected by agents) was included in PR #7111, **merged** 2026-12-28T15:08:44Z | None; maintainer comment 2026-12-28T15:09:04Z confirmed the ZIP matches its hash | 0.1.0: owner supplied <https://www.virustotal.com/gui/file/d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd>; maintainer merge comment: scan showed no detections, source at `v0.1.0` clean, SHA-256 in entry matches release. **0.1.1:** owner supplied <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>; its hash path matches the published ZIP SHA-256 `dafd...0a1c6e` exactly. Agents cannot independently inspect the JS scan-results page; no verdict beyond the owner-supplied link is claimed | Requirement satisfied for 0.1.0 and 0.1.1: owner-entered VirusTotal link included in merged PR #7111 (hash path matches the published ZIP; maintainer confirmed the ZIP hash) |
| Next catalog update rules (maintainer feedback + `docs/addons.md`) | `PASS` for 0.1.1: PR #7111 merged 2026-12-28T15:08:44Z; catalog lists 0.1.1 (experimental) | Post-merge public HTTPS 0.1.1 install/live look/Remove and real public 0.1.0 → 0.1.1 update still pending | Done: new ZIP built by tag-triggered workflow (`v0.1.1`, run `52209788540`); `prepare-addon-entry.ps1` fixed and live run exit 0 replaced the existing entry in place (version `0.1.1`, URL, SHA-256 `dafd...0a1c6e`, size `6575782`; `author`, `by`, `experimental`, `source`, `summary`, `description`, `usage` preserved); `dist\addons.patch` / `dist\addons.json.new` / `dist\addons.json` verified; new VirusTotal link supplied (hash matches); upstream catalog tests passed (13/13 `addons_page`, 1/1 `who_made_an_addon`, filtered 2907/2919) with the patch applied at `fc23e843`; `dist\PR_TITLE.txt`, `dist\PR_BODY.md` prepared; `docs/addons.md` changed after the merge (2026-12-29: 171 lines, 10,612 bytes, SHA-256 `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; added Start-menu shortcut rule: `name` must be a valid file name and no own Start/HyperSearch shortcut — no impact on rustypad); PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) **merged** by `gelenmedya` 2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9; 0 review comments, 0 review submissions, 1 issue comment); catalog now lists 0.1.1 (29 entries at 2026-12-29 `main` `fecd741`, index 23, last `rustytree`; entry exactly `dist/addons-entry.json`); maintainer comment 2026-12-28T15:09:04Z confirmed the changes and the ZIP hash; pre-merge PR CI run `52219521222` overall failure was only the pre-existing upstream `deny` job (other 5 jobs success; unrelated PR #7112 same pattern; exact cargo-deny log requires GitHub sign-in); releases API was rate-limited (403) on 2026-12-29, latest stable/prerelease not re-queried | Prerequisites complete; PR merged and catalog lists 0.1.1; post-merge public verification pending |
| Icon 256×256 PNG (new rustypad.svg design) | `PARTIAL` | Owner visual check of the new icon (dark document with ember bolt) and `file.svg` title-bar mark in light/dark/Black themes in the built app; the 0.1.1 entry uses the `v0.1.1` release icon and screenshot tag URLs and is now listed in the catalog (PR #7111 merged 2026-12-28T15:08:44Z) | `assets/icon.svg` rendered by `scripts/generate-icon.ps1` (Inkscape or `INKSCAPE_EXE`) to `assets/icon-64/128/256.png`, `assets/rustypad.ico`, `assets/windows/rustypad.ico`; `assets/icon-256.png` and `dist/rustypad-256.png` confirmed 256×256 by System.Drawing in `package.ps1`/`addon-check.ps1`; old `assets/icons/brand-mark.svg` replaced by official RustyFiles `file.svg` (`assets/icons/file.svg`, MIT attribution in `THIRD_PARTY_NOTICES.md`). Local check: 32×32 icon extracted from release exe matches new design and dark-theme title-bar screenshot shows `file.svg`; `scripts/generate-icon.ps1` reproduced all five assets byte-identically; all nine `docs/screenshots/` images refreshed for 0.1.1 showing the new `file.svg` title-bar mark and sample text | Assets/code verified; owner visual check pending |
| Real screenshots | `PASS` | Owner review of refreshed pictures; the 0.1.1 entry references the 4 raw `v0.1.1` tag screenshot URLs and the catalog now lists 0.1.1 (PR #7111 merged 2026-12-28T15:08:44Z); owner visual review still pending | Real captures in `docs/screenshots/`: light Mica look, dark Mica look, Black, HyperGlass over an abstract colourful background, HyperGlass over blurred RustyFiles, RustyFiles preview + rustypad side by side with the same dark HyperGlass look, Russian Settings menu, Russian About dialog, English unsaved prompt. For 0.1.1 all nine were recaptured with the new icon/`file.svg` mark and made-up sample text (multilingual "Hello, World!" greetings, emoji-prefixed code snippets and original ASCII cats); 4 screenshots load on the public HTTPS add-on card (v0.1.0); the 0.1.1 entry (in `dist\`) uses raw `v0.1.1` URLs | Real captures; no fake mockups; no private text |
| `addons.json` catalog test `cargo test -p rf-app --lib addons_page` in separate local RustyFiles copy with final entry | `PASS` for 0.1.0 and 0.1.1 | None for the tests; 0.1.1 catalog PR #7111 merged 2026-12-28T15:08:44Z | 0.1.0 (2026-12-27): separate shallow clones at `f93bce69` and `c34d2e7c` with the final 0.1.0 `dist\addons.patch` — `addons_page --locked` 13 passed, 0 failed, 0 ignored at both; `who_made_an_addon --locked` 1 passed at both; PR #7018 merged. **0.1.1 (2026-12-28):** clone `.agent/upstream-rustyfiles` at upstream `fc23e84318373ce685a0fcde589f24454ef63ece` with `dist/addons.patch` applied via `git -c core.autocrlf=false apply` (working tree only `M addons.json`; 91,383 bytes, SHA-256 `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`, byte-identical to `dist/addons.json.new`): `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0 failed, 0 ignored** (2907 filtered out); `cargo test -p rf-app --lib who_made_an_addon --locked` exit 0 — **1 passed, 0 failed, 0 ignored** (2919 filtered out); warnings pre-existing upstream only; evidence `.agent/reports/upstream-catalog-tests-0.1.1.md` + logs `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log` | Tests are generic catalog/list/search/logo/locale checks and do not assert rustypad-specific URL/SHA-256/size (those are covered by release verification and the prepare script); passed for both entries |

## G. Isolated stand and integration scenarios

| Scenario | Status | Required changes | How verified | Actual result |
| --- | --- | --- | --- | --- |
| `test-addon.bat` prepares isolated config/addons dir, test RustyFiles copy, local manifest, launches with `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_MULTI_INSTANCE=1`, `RUSTYPAD_CONFIG_DIR`; main RustyFiles untouched | `PASS` | None | Script `scripts/test-addon.ps1` run; copied `%LOCALAPPDATA%\rustyfiles\current` to `dist\test-addon\rustyfiles-copy`; isolated config created; main processes untouched; `-PublicEntry dist\addons-entry.json` used for the public HTTPS run | Stand works; real test copy ran with isolated settings and look.json inside `dist\test-addon\rustyfiles-config\addons` |
| Install (public HTTPS): card appears, install downloads ZIP from the public release, SHA-256/size checks pass, extracts to `addons\rustypad\0.1.0\rustypad.exe`, `installed.json` written | `PASS` for 0.1.0; public HTTPS install with the published 0.1.1 package not yet verified | After the catalog PR merges (or with `-PublicEntry` and the 0.1.1 entry), verify public HTTPS install/live look/Remove for `0.1.1` | Real RustyFiles test copy (isolated copy of installed `1.3.5-nightly.20261225.g71619f2`) with `scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`: Settings → Add-ons card (Community · thebefast6239, Experimental, Windows) → Install; downloaded from public HTTPS release; RustyFiles checked SHA-256 against entry; logo fetched; installed exactly `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; `installed.json` `{"version":"0.1.0","exe":"rustypad.exe"}`; card "Installed 0.1.0", 4 screenshots loaded, "v0.1.0 MIT 6.5 MB" (0.1.0 run, 2026-12-27) | Public HTTPS install verified through real RustyFiles for 0.1.0 only |
| Open from card: launches installed exe with args/env, inherits look, runs separate process | `PASS` | None | Real Open click on the public HTTPS install; launched with `--theme system --lang system` and `RUSTYFILES_LOOK`; dark look.json (theme dark, material mica, accent #4CC2FF), English UI; typed `Public HTTPS release check: unsaved text ✓` via WM_CHAR → title `*Untitled - rustypad`, status Modified, recovery snapshot written (UTF-8 ✓ preserved) | Launch contract verified with real RustyFiles and public release |
| Live look (real RustyFiles UI): Light/Dark/Black, accent, text size, material Solid/Mica/HyperGlass | `PASS` | Remaining UI controls (font dropdown, custom colors, Mica Alt choice, each HyperGlass slider) manual check recommended | Real RustyFiles test copy Appearance pages clicked; look.json updates observed; rustypad updated live (light Mica fixed render, Black opaque, orange accent, 125% scaling, glass blur over RustyFiles). Public HTTPS run: modified isolated `addons\look.json` dark/mica → light/solid → original dark/mica; running rustypad switched live within ~1 s each time preserving unsaved text | Works live without restart or losing unsaved text |
| Live look (remaining fields via look.json atomic replacement): language ru, custom font, custom palette, Mica Alt, Acrylic, each HyperGlass value | `PASS` (look file replacement + unit tests) | Optional real RustyFiles UI click-through for each control | `rp-test` look-src atomic replacements and captures: Russian 112% orange light, dark glass with parameters, Mica/MicaAlt/Acrylic/Solid; automated parse/clamp tests | Values applied live and visually distinct where expected; watcher handles atomic replace |
| Update: new version installed, settings preserved, old version folder removed, new exe launches | `PARTIAL` | Real public second-release update (0.1.0 → published public 0.1.1) remains untested (0.1.1 is now published) | Historical local same-bytes manifest simulation 0.1.0→0.1.1; pre-release `test-addon-lifecycle.bat` local simulation (version derived from `Cargo.toml`; at 0.1.1 this was 0.1.1 → 0.1.2, in the 0.1.2 candidate it is 0.1.2 → 0.1.3). **2026-12-28 0.1.1 local-fixture isolated stand** (custom automation, local `dist\rustypad-0.1.1-x64.zip` build, not the published 0.1.1 package): public 0.1.0 install via HTTPS entry; local manifest update 0.1.0 → **local** 0.1.1 ZIP (`installed.json` 0.1.1, old 0.1.0 folder removed, settings.json bytes + recovery snapshot preserved, new exe present); Open 0.1.1 with recovery dialog restore; Remove while 0.1.1 ran with unsaved text; standalone extracted 0.1.1 restore + Unicode/space save; look.json live follow after update (dark 27,27,27 → light 255,255,255 within ~1.3 s without `RUSTYFILES_LOOK`). Full owner-click `test-addon-lifecycle.bat` not run end to end | Local simulation only — **not** a verified public 0.1.0 → 0.1.1 update; pending with the published 0.1.1 release |
| Lifecycle verifier script (`test-addon-lifecycle.bat`) | `PARTIAL` (local validation) | Owner runs full interactive flow and reviews `dist\test-addon\lifecycle-report.json` | Isolated under `dist\test-addon` only; stops only processes under it; checks install/open/snapshot/Remove (process ended, folder removed, look.json/config/recovery survive)/optional standalone Restore/Update simulation (same bytes under next patch version; byte-identical exe, config/recovery preserved); AST parse, helper checks 27/27, timeout smoke exit 1 with report/cleanup verified earlier | Script logic validated; full owner-click flow NOT executed by agents or owner yet; 2026-12-28 automated stand covered equivalent steps with custom tooling |
| Real-process recovery E2E (`test-recovery-e2e.bat`) | `PASS` (local real process) | Not in `check.bat`/CI; manual GUI review stays | Win32 `PostMessageW` typing/Enter against `target\release\rustypad.exe` in isolated `%TEMP%` config; continuous typing (~3.2 s) snapshot, forced kill keeps snapshot, Restore writes new-pid snapshot/removes source before typing, kill right after Restore keeps snapshot, second restore works; 8/8 twice on 2026-12-27 and 8/8 again on 2026-12-28 for 0.1.1 (`E2E_RECOVERY_OK`), negative `-Exe` path fails cleanly | Real window-message verification passed; requires interactive desktop; not a substitute for manual visual review |
| Multi-instance/corruption recovery isolation | `PASS` (automated integration) | Owner manual multi-instance/unwritable-folder smoke listed in the local owner manual checklist | `tests/recovery.rs` 16 tests: real child PIDs, live/dead offer, discard/handoff byte-identical isolation, corrupt/future/mismatch/non-canonical preservation, stale-temp matrix, sharing-violation failures, isolated add-on Remove/Update filesystem simulation | All pass; UI warnings from write/cleanup failures not visually verified yet |
| Remove: add-on removed via RustyFiles, no leftover processes/system changes, user documents/settings preserved | `PASS` for 0.1.0; repeat with the published 0.1.1 release still pending | PR #7111 is merged and the catalog lists 0.1.1; repeat Remove from the public HTTPS 0.1.1 install | Real Remove click while rustypad running with unsaved text (local manifest and public HTTPS, 0.1.0): RustyFiles waited/terminated rustypad (window gone ~5 s in the public HTTPS run), UI returned to Install; `addons\rustypad` removed; `addons\look.json` stayed; isolated rustypad config+recovery preserved; recovery dialog restored text on standalone relaunch. Upstream nuance observed on the public HTTPS run: two runtime-locked files (`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in the add-on folder on disk after remove because the process was exiting; not a data-safety issue | Works; unsaved text protected via recovery; no registry/startup changes exist to leave behind |
| Standalone: launches without RustyFiles/look.json, uses system theme, opens/saves files, no network needed | `PASS` (launch + file I/O tests + 0.1.1 stand) | Manual Open/Save As click-through in new UI listed in MANUAL_TESTING | Standalone debug launch without look used system dark Solid; public HTTPS standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR`: "Unsaved text recovered" dialog; Enter/Restore restored exact text as a new modified untitled document; handoff wrote new-PID snapshot then removed old source snapshot (single record); 2026-12-28 0.1.1 stand: extracted standalone 0.1.1 offered/restored recovery, opened Unicode+space file `заметка с пробелами.txt`, typed `!`, Ctrl+S saved `!start`, title clean; standalone look follow without `RUSTYFILES_LOOK` (dark 27,27,27 → light 255,255,255 ~1.3 s); no network dependencies | Standalone launch verified; file open/save safety covered by automated tests; UI dialogs visually verified earlier MVP + 0.1.1 live dialog matrix |
| Regression: all original 51 tests still pass or updated with reason; new tests added for look/alpha/unknown/fallback/priority/CLI/live watch/localization/settings/release metadata/ZIP/manifest/recovery hardening/save safety | `PASS` for 0.1.0 and 0.1.1 | Optional local symlink-capable (Developer Mode/elevated) run of the 11 bodies | 0.1.0: 75 unit + 18 file_io + 16 recovery + 6 startup = **115 passed**. 0.1.1 (2026-12-28): `cargo test --locked` reports **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`; `--nocapture` prints **11 `SKIP ... Windows error 1314`** lines, so **127 tests actually executed** locally = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; the **11 file-symlink bodies** are not verified locally; the helper fails closed under `CI`/`GITHUB_ACTIONS`, and the green public CI (`52206337057`) and release build (`161450786533`) test runs mean they ran there (inferred; raw CI logs require GitHub sign-in); junction retarget, hard-link and the single `ReplaceFileW` preservation test (`windows_replace_preserves_hidden_ads_acl_and_creation_time`, hidden + system plus DACL/ADS/creation time) passed | 127 tests executed locally; 11 symlink bodies ran in CI per the fail-closed helper and are not verified locally |
| Automated checks: fmt, check, clippy, tests, release build, cargo audit | `PASS` for 0.1.0 and 0.1.1 (local + public CI) | None | 0.1.0: commands exit 0 at `31ceda6` + fixed script, public CI run `52125419364` passed. 0.1.1 (2026-12-28): full local `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed — fmt `--check`, check, clippy `-D warnings`, `cargo test --locked` reports 138 passed (127 executed locally + 11 file-symlink local skips), debug + release builds, `cargo audit` 0.23.0 exit 0 (0 vulnerabilities; two allowed unmaintained transitive warnings `paste 1.0.15` RUSTSEC-2024-0436, `ttf-parser 0.25.1` RUSTSEC-2026-0192); `Cargo.lock` diff from 0.1.0 only the root `rustypad` version line, third-party pins unchanged, root `rustypad` 0.1.1. Public CI run `52206337057` success (job `161439591345`, Run tests 02:04:06–02:06:34Z); release run `52209788540` build job `161450786533` success (Run tests 02:39:45–02:44:25Z; audit; package) and publish job `161460841190` success | All local checks pass and public CI/tag/release ran for 0.1.1; warnings reported honestly |
| Package/readiness scripts: `package.bat`, `addon-check.bat`, ZIP structure/hash/size, `prepare-addon-entry.ps1` | `PASS` for 0.1.0 and 0.1.1 | Optional: copy public `release-metadata.json` + CI ZIP/`.sha256` into gitignored `dist\` for a local `addon-check.bat` Stage B/C report | 0.1.0: fixes `0635357`/`073a5c4`; plain invocation exit 0 producing the 0.1.0 entry/patch. **0.1.1 (2026-12-28):** `package.bat` local build re-ran PASS after the README/screenshot refresh — `dist\rustypad-0.1.1-x64.zip`, **6,579,126 bytes, SHA-256 `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`**, `origin: local-build`, `built_at` 2026-12-28T03:17:25Z (local-only, never catalog; earlier 6,579,007-byte `07595d81...f7f9967` build is historical); `addon-check.bat` exit 0: Stage A PASS, Stages B/C `[----]` locally because `dist\release-metadata.json` is not copied into `dist\` (0.1.1 entry/patch present); `test-recovery-e2e.bat` 8/8; rewritten `prepare-addon-entry.ps1` earlier offline mock test 93 PASS/0 FAIL (7 scenarios, PS 5.1 + 7.7.1); first real run failed on a verification-dir bug (`git apply` in project worktree silently skipped patch) → fixed (`+26/-4`: `git init` verify temp dir, non-zero fails, rejects `Skipped patch`; no offline harness in repo) → **live run exit 0 against the real `v0.1.1` release** generating `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`), `dist\addons.json.new` / identical `dist\addons.json` (91,383 B, SHA-256 `A8D7EE08...3A054`), `dist\addons.patch` (3,457 B, SHA-256 `6EDC110D...894F47D`), `dist\PR_TITLE.txt`, `dist\PR_BODY.md` | Scripts execute; 0.1.1 entry/patch generated from the real release and verified |

## H. Documentation and scripts

| Requirement | Status | Evidence |
| --- | --- | --- |
| Updated AGENTS, README, CHANGELOG, PROJECT_STATUS, ROADMAP, ARCHITECTURE, INTEGRATION, UPSTREAM_TRACKING, AGENT_SYSTEM and skills; local owner guides (OWNER_GUIDE, MANUAL_TESTING, FIRST_RELEASE) kept locally and ignored by Git | `PASS` | Public files updated for the 0.1.1 release on 2026-12-28/29 with honest stage status (public release facts, real script run, catalog tests passed, Stage C: catalog PR #7111 merged 2026-12-28T15:08:44Z, catalog now lists 0.1.1; post-merge public HTTPS/real update verification still pending; fresh 2026-12-29 upstream check recorded); owner-only Russian guides are listed in `.gitignore` and never committed or published (verified absent from all 132 public 0.1.0 history paths; 0.1.1 docs are committed locally) |
| Added ADDON_COMPLIANCE, ADDON_SUBMISSION, RELEASE; templates kept as illustrative placeholders only | `PASS` | `docs/ADDON_COMPLIANCE.md`, `docs/ADDON_SUBMISSION.md` (historical 0.1.0 PR record merged as PR #7018 + 0.1.1 catalog update section with real release values, VirusTotal link, PR draft/checklist and merged PR #7111), `docs/RELEASE.md`; `docs/addons-entry.template.json` and `docs/upstream-addons.patch.template` remain only because `addon-check.ps1` requires the files; they are historical/illustrative placeholders, not submittable (the patch template no longer applies to current upstream `main`); real deliverables are generated into gitignored `dist\` by `scripts/prepare-addon-entry.ps1` and are not committed |
| Scripts `setup.bat`, `run.bat`, `check.bat`, `build.bat`, `package.bat` adapted; added `test-addon.bat`, `addon-check.bat`, `test-addon-lifecycle.bat`, `test-recovery-e2e.bat`; `prepare-addon-entry.ps1` rewritten for in-place replace | `PASS` | Scripts exist with UTF-8 BOM for Windows PowerShell, Russian owner messages, safe reruns; `check.bat` includes release build and pinned cargo-audit 0.23.0; `package.bat` catalog naming (current local `rustypad-0.1.1-x64.zip`); lifecycle/E2E scripts validated locally (E2E 8/8 on 2026-12-28); `prepare-addon-entry.ps1` rewritten (replace existing entry, offline mock test 93/0) and **fixed during the real run** (`git init` verify dir, rejects `Skipped patch`); live run exit 0 against the real `v0.1.1` release |
| Owner first-release/0.1.1 guides | `PASS` (local owner guides) | `docs/FIRST_RELEASE.md` (historical 0.1.0 guide with top warning), `OWNER_GUIDE.md` (0.1.1 "Что нового" + release steps + current status), `docs/MANUAL_TESTING.md` (0.1.1 checklist §10/§11) on the owner's machine; listed in `.gitignore` and not published |

## I-bis. Post-acceptance notes (2026-12-27/28)

- `docs/ADDON_SUBMISSION.md` keeps the **historical** record of the merged
  PR #7018 (its PR body is not a pending submission) and has the 0.1.1 update
  section with real release facts/links, the owner-supplied VirusTotal link
  (hash matches the published ZIP; agents cannot inspect the JS results page)
  and the merged-PR checklist; `dist\PR_TITLE.txt` and `dist\PR_BODY.md` are
  prepared in gitignored `dist\`, and catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged**
  by maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9); the
  catalog now lists 0.1.1 (experimental) in Settings → Add-ons. Maintainer
  comment 2026-12-28T15:09:04Z confirmed reading the changes since 0.1.0 and
  that the ZIP matches its hash. The maintainer's earlier merge
  comment asks for the next version to change `version`, link, SHA-256 and
  size in the existing entry and put a new VirusTotal link in the pull request,
  and notes the owner's commitment to symbolic-link and permission handling
  with tests.
- **0.1.0 dialog gap (historical; not a documented add-on rule):** RustyFiles'
  own Open/Save picker is delivered by a per-user COM hook for
  `IFileOpenDialog`/`IFileSaveDialog` (not an add-on API). rustypad 0.1.0 used
  legacy `comdlg32` dialogs, which the hook did not intercept, so the standard
  Windows dialog appeared. **Addressed and released in 0.1.1
  (2026-12-28):** COM dialogs + optional picker + `FileDialogError` localized
  modal error; rustypad does **not** modify its environment (the earlier
  `use_default_picker_session` clearing was removed because it broke
  environment-isolated instances), so the picker stays in the launching
  instance/config group. Live matrix: hook ON (Open EN/RU, Save As EN), hook
  OFF (`RUSTYFILES_WINDOWS_DIALOG=1`, `RUSTYFILES_DIALOG_OFF=1`) showing the
  standard Windows `#32770` dialog, Save As new/overwrite, opening an existing
  file by row, Cancel/focus, Unicode + spaces, recovery snapshot during an open
  dialog, isolated-env picker-only process with files only in the isolated
  config. Not live-simulated: hook available with failing helper
  (source-verified DLL fallback), injected COM failure modal (unit-tested
  path), standard Windows dialog Unicode/spaces separately. Details in
  `docs/PROJECT_STATUS.md` "0.1.1 release" and
  `docs/INTEGRATION.md` §3.1.
- **0.1.1 changes (released 2026-12-28 as tag `v0.1.1` = `2f5f727`; base
  commit `50229b4` plus 0.1.1 review/release commits; public CI run
  `52206337057` success, release workflow run `52209788540` both jobs success,
  release id `500278352`; catalog PR #7111 merged 2026-12-28T15:08:44Z, catalog
  lists 0.1.1):** COM file dialogs and
  symlink-aware/`ReplaceFileW` save safety including round 1 review fixes
  (retarget to missing/directory/junction parent is `Retargeted` via
  `logical_target`/`is_retargeted`, deleted-symlink distinction, localized
  `ReadFileError::SymlinkLoop`, `save_as_retargeted_message` for a Save As
  retarget race on a different path, `same_file_path` doc) and round 2 fixes
  (documentation/wording; single-resolution fingerprint: `resolve_target`
  captures `logical_path` in the same pass so `resolved_target` and
  `logical_target` come from one resolution — load one `resolve_target` call,
  after save the final `second` `ResolvedTarget`). `save_as_retargeted_message`
  EN/RU strings and pure `is_retargeted`/retarget logic are unit/integration
  tested; the app branch (`is_open_document_path`/`handle_save_error`) is
  code-inspected only, the actual race was not injected live, and the Save As
  retarget race itself is not automated. The single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden
  and system attributes plus DACL/ADS/creation time. Full `check.bat`
  (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28
  (fmt/check/clippy/tests/debug+release builds/`cargo audit` 0.23.0 exit 0 with
  0 vulnerabilities and two allowed warnings): `cargo test --locked` reports
  **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`;
  `--nocapture` prints **11 `SKIP ... Windows error 1314`** lines, so **127
  tests actually executed** locally = 81 unit + 24 `file_io` + 16 `recovery` +
  6 `startup`; the **11 file-symlink test bodies** are not verified locally;
  the helper fails closed under `CI`/`GITHUB_ACTIONS`, and the green public CI
  (`52206337057`) and release build (`161450786533`) test jobs mean they ran
  there (inferred; raw CI logs require GitHub sign-in). `test-recovery-e2e.bat`
  8/8. Isolated local-fixture stand: public 0.1.0 install, local update
  simulation 0.1.0 → local 0.1.1 ZIP, Remove with unsaved text, standalone
  restore/save, look follow after update. Independent review: round 1
  **APPROVE WITH FIXES** on base `50229b4` (MEDIUM retarget-to-missing-target
  bug, MEDIUM stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2
  **APPROVE WITH FIXES** on the full candidate (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed, final delta re-review confirmed before the local commit;
  residual risk: the 11 symlink bodies could not execute locally. Done: `main`
  pushed, CI run `52206337057`, tag `v0.1.1`, release workflow run `52209788540`
  (both jobs), release `v0.1.1` id `500278352` with 4 assets,
  `prepare-addon-entry.ps1` fixed and live run exit 0 generating the 0.1.1
  entry/patch in `dist\`, owner-supplied VirusTotal link (hash matches),
  upstream catalog tests with the updated entry passed (13/13 `addons_page`,
  1/1 `who_made_an_addon`; `.agent/reports/upstream-catalog-tests-0.1.1.md`).
  Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) is
  merged 2026-12-28T15:08:44Z by `gelenmedya` (merge commit `9af80104`; title `rustypad in the add-on list is 0.1.1`; head
  `thebefast6239:update-rustypad-0.1.1` at `5627d0a`; base `main` `fc23e843`;
  only `addons.json`, +9/-9; mergeable true, `mergeable_state: unstable`; 0
  comments/reviews); its upstream PR CI run `52219521222` overall failed only
  because the pre-existing upstream `deny` job fails on other upstream PRs too
  (`check-linux`, `build-arm64`, `check-linux-app`, `test` and `build`
  succeeded; unrelated PR #7112 same pattern; PR #7090 description notes it;
  exact cargo-deny log requires GitHub sign-in). Catalog PR #7111 merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9;
  catalog now lists 0.1.1; maintainer comment 2026-12-28T15:09:04Z confirmed
  the changes and ZIP hash). Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237); `addons.json` 107,547
  bytes, SHA-256 `F4E9AA72...25528548`, 29 entries, `rustypad` still index 23,
  last `rustytree`, entry equal to `dist/addons-entry.json`; `docs/addons.md`
  gained the Start-menu shortcut rule (no impact on rustypad); releases API
  rate-limited (403), latest stable/prerelease not re-queried on 2026-12-29.
  Still pending: public HTTPS 0.1.1 install/Open/live look/Remove and real
  public 0.1.0 → 0.1.1 update; owner manual checklist (full interactive
  `test-addon-lifecycle.bat`, DPI 125/150, physical Cyrillic/IME, forced GPU/
  old-Windows fallback, owner visual review, ARM64). The planned 0.2.0 "Everyday comfort" features and optional
  `locales` remain unimplemented.
- **RustyFiles settings/default-editor capability:** none in the 2026-12-28
  audit; `has_settings("rustypad") == false`; 0.1.1 does not implement a
  Settings page/toggle, only documents the manual `text_editor_path` workaround
  and the required upstream enhancement. Owner's Zed setting untouched.
- **Review/state corrections (2026-12-28 follow-up):** this document was
  corrected after the final independent review to record accurate review
  history (round 1 and round 2 **APPROVE WITH FIXES**, no BLOCKER/HIGH; not a
  blanket approval), single-preservation-test wording, actual executed test
  count (127 locally; 138 reported incl. 11 skipped symlink bodies), Save As
  retarget-race test scope, and the single-resolution fingerprint hardening.
- `scripts/prepare-addon-entry.ps1` in 0.1.1 replaces the single existing
  `rustypad` entry in place, preserves everything else, validates byte
  identity/patch apply, and requires a real public release for provenance; it
  was fixed during the first real run (verify temp dir `git init`-ed, rejects
  `Skipped patch`) and the live run against `v0.1.1` exited 0.

## I. Summary of stages

| Stage | Status | Remaining blockers |
| --- | --- | --- |
| **A. Local Add-on Ready** | `PASS` for 0.1.0; `PASS` for 0.1.1 with the 11 local symlink skips noted | 0.1.1: 11 file-symlink test bodies skipped locally (they ran in CI per the fail-closed helper; a local symlink-capable run remains optional); optional owner-manual items: full interactive `test-addon-lifecycle.bat`, dialog visual pass, symbolic-link/permission save checks with Developer Mode/admin, DPI 125/150%, physical Cyrillic/IME, click-through for each appearance control, recovery failure warnings/inline dialog errors. |
| **B. Release Ready** | `PASS` for 0.1.0 and **PASS for 0.1.1** | 0.1.0: clean public repo (`thebefast6239/rustypad`, 3-commit history at release, no owner guides), CI run `52125419364` success, Release run `52125424062` both jobs success, release `v0.1.0` published 2026-12-27T15:06:22Z by `github-actions[bot]` with 4 assets (ZIP 6,528,740 bytes, SHA-256 `d1d6b8dc...880bd`), final entry/patch generated from it (local `dist\` artifacts, not committed). 0.1.1: tag `v0.1.1` = `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (local `main` is 3 docs commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed); public CI run `52206337057` success; Release run `52209788540` both jobs success; release `v0.1.1` (id `500278352`, "rustypad 0.1.1", published 2026-12-28T02:55:24Z) with 4 assets by `github-actions[bot]` (ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`; `Cargo.lock` diff only root version line; workflows unchanged). |
| **C. Submission Ready** | `PASS` (accepted 2026-12-27) for 0.1.0; **catalog accepted for 0.1.1** (PR #7111 merged 2026-12-28T15:08:44Z; catalog lists 0.1.1); post-merge public verification pending | 0.1.0: PR [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c9542496a844658bcefc757f35142ab2d3de`; head `f7e915ac`; only `addons.json` +27/-0). `rustypad` 0.1.0 is listed in upstream `addons.json` as a community add-on marked **experimental** (24th of 25 entries at verified `main` `fc23e843`/`b7be8850`, last `dockplay`); maintainer commit `471d0a4c` reformatted spacing/apostrophes only (semantic JSON identical). Maintainer confirmed source at `v0.1.0` clean, no network/registry writes, ZIP SHA-256 matches release, VirusTotal scan (link supplied on request) showed no detections. Before merge: public HTTPS install/Open/live look/Remove + recovery restore verified; upstream catalog tests 13/13 at `f93bce69` and `c34d2e7c` (+ `who_made_an_addon` 1/1 each); fresh audit at `fc08c41` (no mandatory adaptation); fresh checks 2026-12-27 21:25–21:33/21:48–21:51 UTC and 2026-12-28 (`fc23e843`). Remaining: update is still `PARTIAL` (no second public release version-to-version update; local simulations only); unverified/manual: full interactive `test-addon-lifecycle.bat`, DPI 125/150, physical Cyrillic/IME, forced GPU failure/old Windows fallback, full native dialog visual pass (0.1.1 matrix covered main paths), full appearance-control click-through, ARM64; no code signing. 0.1.1 status (2026-12-28): **released** (tag `v0.1.1` = `2f5f727`, release id `500278352`; COM dialogs/optional picker, symlink resolution + `ReplaceFileW` save safety, review fixes); full local `check.bat` passed (`cargo test --locked` reports 138 passed = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`; 127 tests actually executed locally; 11 file-symlink test bodies skip locally, error 1314, not verified locally, but ran in CI/release build test jobs per the fail-closed helper — inferred since raw CI logs require GitHub sign-in); live dialog matrix passed; isolated local-fixture stand update simulation passed; independent review round 1 **APPROVE WITH FIXES** on base `50229b4`, round 2 **APPROVE WITH FIXES** on the full candidate (no BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint hardening; all findings addressed, final delta re-review confirmed before local commit); `prepare-addon-entry.ps1` fixed and live run exit 0 generated the 0.1.1 entry/patch in `dist\`; owner-supplied VirusTotal link (hash matches; verdict not inspected by agents); upstream catalog tests with the updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon` at `fc23e843`). Catalog status: PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged** by `gelenmedya` 2026-12-28T15:08:44Z (merge commit `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9; maintainer comment 2026-12-28T15:09:04Z confirmed the changes since 0.1.0 and the ZIP hash) and the catalog now lists 0.1.1 (experimental); fresh upstream 2026-12-29 `main` `fecd741a94603deda796feb9a04ae74f13cfcd16` has `addons.json` 107,547 bytes, SHA-256 `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29 entries, `rustypad` index 23 (last `rustytree`), entry equal to `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut rule (no impact); releases API rate-limited (403), latest stable/prerelease not re-queried on 2026-12-29. Remaining: public HTTPS 0.1.1 install/Open/live look/Remove and a real public 0.1.0 → 0.1.1 update; full interactive `test-addon-lifecycle.bat`; DPI/IME/forced GPU fallback/ARM64; owner visual review. Editor/Settings integration is not implemented (upstream limitation, manual workaround only). |
