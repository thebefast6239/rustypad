---
name: release
description: Release readiness stages, CI/tag workflow, packaging, SHA-256/size metadata, catalog entry rules and absolute prohibition of external publication by agents.
---

# Release and add-on catalog readiness

Use for release, packaging, CI, dependency/toolchain, catalog entry or
publication questions. Read `docs/RELEASE.md`, `docs/PROJECT_STATUS.md`,
`docs/ADDON_COMPLIANCE.md`, and the owner's local, Git-ignored
`docs/FIRST_RELEASE.md` (never commit or publish the owner guides
`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`, `docs/MANUAL_TESTING.md`).

## Readiness stages (never merge them)

**Current status (2026-12-29): version 0.1.2 is a LOCAL RELEASE CANDIDATE —
not pushed, tagged, released, published or cataloged.** `Cargo.toml`,
`Cargo.lock` root and `assets/windows/rustypad.rc` are 0.1.2 (`4795261`; final
code HEAD `73584a0`); local `main` not pushed. Local package
`dist\rustypad-0.1.2-x64.zip` = 7,120,196 bytes, SHA-256
`bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`
(`origin: local-build`; never catalog values). The latest public release/tag
and catalog listing remain **0.1.1** (tag `v0.1.1` = `2f5f727`, release id
`500278352`, published 2026-12-28, 4 assets by `github-actions[bot]`, ZIP
6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`; catalog PR #7111 merged
2026-12-28T15:08:44Z, merge commit `9af80104`, catalog lists 0.1.1). `v0.1.0`
(tag `31ceda6`, catalog PR #7018 merged 2026-12-27) is earlier history.

- **Stage A — Local Add-on Ready**: local implementation, tests, isolated stand
  checks, local package (`origin: local-build`), documentation.
  - 0.1.0 passed. 0.1.1 passed (2026-12-28: full `check.bat`; `cargo test
    --locked` 138 passed = 81 unit + 35 `file_io` + 16 `recovery` + 6
    `startup`, 127 executed locally, 11 file-symlink bodies skipped locally and
    run in CI per the fail-closed helper; `test-recovery-e2e.bat` 8/8; local
    package 6,579,126 B); independent review rounds both **APPROVE WITH
    FIXES**, all findings addressed, final delta re-review confirmed before
    local commit.
  - **0.1.2 local candidate evidence (2026-12-29):** `check.bat` exit 0 (fmt,
    check, clippy `-D warnings`, tests, debug + release builds, `cargo audit`
    0.23.0 exit 0 with 0 vulnerabilities and two allowed warnings
    `paste 1.0.15`, `ttf-parser 0.25.1`; log `.agent/reports/0.1.2-final-check.log`).
    `cargo test --locked -- --nocapture`: **480 passed** = 355 lib + 17
    `encodings` + 41 `file_io` + 10 `language` + 10 `recent` + 16 `recovery` +
    7 `session` + 8 `settings` + 11 `startup` + 5 `theme_contrast`; **11
    file-symlink bodies skipped locally** (Windows error 1314) => **469
    executed**; public CI has **not** run for 0.1.2 (so the 11 are not verified
    for 0.1.2 anywhere yet). **Final QA on the 0.1.2 build (HEAD `73584a0`;
    release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
    `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
    PASS, no defects.** Final E2E on this build (interactive desktop, not in
    `check.bat`/CI): `test-tabs-e2e.bat` 11/11 (`E2E_TABS_OK`),
    `test-recovery-e2e.bat` 11/11 (`E2E_RECOVERY_OK`), `test-ui-e2e.bat` 25/25
    (`E2E_UI_OK`, no flakes/retries, all processes stopped; earlier 25/25 on
    `bd37eb3`, PS 5.1 ×2, `.bat`, PS 7.7.1). de-DE discard recheck 9/9
    (`Nicht jetzt | Löschen | Wiederherstellen`, `Löschen` == ButtonDelete; Not
    Now keeps snapshot/original; Löschen removes snapshot, leaves original;
    fits at 125%; fr-FR `Supprimer` spot-check PASS; no missing glyphs).
    Startup/Open error real GUI checks 28/28 (single missing path
    Enter/Escape/OK/WM_CLOSE/X EN; multi-path both orders `missing valid` /
    `valid missing`, valid tab clean, one localized single-error dialog, modal
    WM_CLOSE ignored, dismiss keeps doc editable with exact snapshot/title
    `*valid.txt`, Don't Save exits 0 original unchanged; RU quick pass
    localized `Не удалось открыть файл`/`ОК`, exit 0). Honest limit: native
    File→Open dialog failure not automated; in-session message path covered by
    multi-path batch error + structured-notice tests; body verified visually
    (not a UIA text node). Earlier GUI QA passed keyboard/a11y after fixes
    (Space `WM_CHAR` leak fixed `96d5b86`), localization (22/22 scenarios, live
    `de→fr→zh-Hans→ar→ru`, 19 layouts no tofu, 49/49 startup smoke),
    narrow-scaled find wrap 28/28. Curated owner screenshots: 18 PNGs in QA
    evidence (`ui-verify-0.1.2-final-7c1e3b9a\owner-screens\`), staged for
    owner review in local `dist\screenshots-0.1.2\`; tracked
    `docs/screenshots/` remain 0.1.1 until approved. `package.bat` local build
    PASS (ZIP above; exe VERSIONINFO 0.1.2; local size/hash updated after ZIP
    rebuild). `addon-check.bat` exit 0: Stage A PASS; Stages B/C `[----]`
    locally (no public `release-metadata.json`; catalog entry still 0.1.1). M9
    integration checks: scripts parse PS 5.1/7.7.1; `prepare-addon-entry.ps1`
    offline fixtures pass PS 5.1/7 incl. `-LegacyRemovalReviewed` gate; isolated
    `--uninstall` twice exit 0, config unchanged, real HKCU untouched; host
    patch rebased to `bf12bb79` (`64d4a40`; apply check + rustfmt OK, full host
    compile/tests NOT run due network). Reviews: M8a REQUEST CHANGES fixed
    `d85a923`; QA HIGH Space leak fixed `96d5b86` (QA re-verified); M8 final
    APPROVE WITH FIXES fixed `2032621`/`73584a0`; no final delta re-review
    claimed.
- **Stage B — Release Ready**: public GitHub repo, real public CI passed, the
  two-job `release.yml` ran on a `vX.Y.Z` tag and attached the CI-built ZIP/
  metadata as `github-actions[bot]`, real SHA-256/size. **Done for 0.1.0**
  (2026-12-27) and **0.1.1** (2026-12-28: CI run `52206337057` success; Release
  run `52209788540` both jobs success; non-blocking Node.js 20 deprecation
  annotation for pinned checkout/cache — succeeded, not re-pinned; `Cargo.lock`
  diff only root version line; workflows unchanged). **Not started for 0.1.2**
  (owner must push `main` and tag `v0.1.2`; `release.yml` would run the 11
  symlink tests fail-closed under `GITHUB_ACTIONS`).
- **Stage C — Submission Ready**: public HTTPS install/Open/live look/Remove
  verified, final catalog entry/patch from real CI metadata, upstream catalog
  tests passed with final entry. **Accepted for 0.1.0 and 0.1.1** (PR #7018
  merged 2026-12-27, PR #7111 merged 2026-12-28; catalog lists 0.1.1
  experimental). Post-merge public HTTPS 0.1.1 install/live look/Remove and a
  real public 0.1.0 → 0.1.1 update remain **unverified** (local simulations
  only). **0.1.2 not started:** catalog PR is owner-only after a public
  release; see the uninstall coordination prerequisite below.

## Updating the listed add-on for 0.1.2 (pending owner; not started)

No tag `v0.1.2`, public release, VirusTotal link, catalog entry or PR exists.
Owner-only ordered steps (`.agent/reports/0.1.2-pr-assessment.md`):

1. Review the local candidate; push `main`; tag `v0.1.2` → CI `release.yml`
   builds/tests/audits/publishes official ZIP (never use local `dist\` values).
2. **Decide the `uninstall` question with the maintainer first.** 0.1.2 adds
   opt-in per-user `.txt` registration + exact `--uninstall`, so rule 5 needs
   `"uninstall": "--uninstall"` in the catalog entry; but unpatched RustyFiles
   runs the live catalog's `uninstall` argument against whatever version is
   installed (0.1.0/0.1.1 would open a window and be terminated after up to
   ~2 min) and **no upstream version gate exists at `bf12bb79`** (verified:
   `git log -S'uninstall' e3a96bd..main` empty). Do not add the field to the
   live entry without agreement (upstream gate or agreed ordering); a 0.1.2
   entry without `uninstall` is blocked on maintainer guidance, not silently
   decided by agents. Never attach it to old releases.
3. Run `scripts\prepare-addon-entry.ps1` against the real `v0.1.2` release
   (use `-LegacyRemovalReviewed` only after step 2).
4. Owner supplies a new VirusTotal link for the 0.1.2 ZIP; run upstream catalog
   tests with the updated `addons.json` on a fresh checkout; verify public
   HTTPS install/Open/live look/Remove and a real public 0.1.1 → 0.1.2 update
   in an isolated stand.
5. Open the catalog PR titled `rustypad in the add-on list is 0.1.2` with the
   tried/not-tried list and VirusTotal link.

`scripts/prepare-addon-entry.ps1` (replace-in-place behavior from 0.1.1):
fetches the latest upstream `addons.json`, finds exactly one `rustypad` entry,
replaces it in place (version, `files.x64.url`/`sha256`/`size`, release-layout
`icon`/version-tag `screenshots` URLs), preserves unrelated entries/formatting/
key order and other fields (`author`, `by`, `experimental`, `source`,
`summary`, `description`, `usage`, `locales`, extra fields), validates
semantics and byte identity outside the entry, writes `dist\addons-entry.json`
(exact updated entry slice), `dist\addons.json.new`, `dist\addons.patch`,
validates patch apply/byte equality, fails on missing/duplicate entry or an
unchanged catalog. All public release provenance checks remain (release author
and asset uploaders `github-actions[bot]`, asset names/URLs,
`release-metadata.json` `origin: github-actions` and matching values,
downloaded ZIP size/SHA-256 vs asset/metadata/`.sha256`, ZIP shape = exactly
`LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `rustypad.exe` at root, MZ
header, 256×256 icon). First real 0.1.1 run exposed a verification-dir bug
(`git apply` inside the project worktree silently skipped the patch); fixed
(`+26/-4`: verify temp dir `git init --quiet`, non-zero exit fails, `Skipped
patch` rejected); live run against `v0.1.1` exited 0. **0.1.2 addition:**
requires `-LegacyRemovalReviewed` before inserting `"uninstall": "--uninstall"`
for a release newer than 0.1.1; offline fixtures pass in PS 5.1/7.7.1 (new
0.1.2 + old 0.1.1 without uninstall requires flag and inserts once after
`locales`, preserves `locales.zh-Hans`/other fields; existing 0.1.2/newer with
uninstall updates without gate; unexpected-uninstall/legacy-with-uninstall
negatives rejected; outputs byte-identical PS 5.1/7). No live 0.1.2 run
exists (no public release). Optional `-UpstreamAddonsPath` is offline
verification only. `-SkipPackage` with a reused local ZIP omits the
`uninstall` field; rebuild from source for lifecycle testing. Local Git has
`core.autocrlf=true`: use the full `dist\addons.json` or
`git -c core.autocrlf=false apply`.

## 0.1.1 catalog update history (2026-12-28; merged; catalog lists 0.1.1)

Entry/patch generated from the real `v0.1.1` release in gitignored `dist\`:
`addons-entry.json` 2,498 B (SHA-256 `A41A8FBE...50F3AB`); `addons.json.new` /
identical `addons.json` 91,383 B (SHA-256 `A8D7EE08...3A054`; 25 entries,
`rustypad` index 23, only entry 23 differs); `addons.patch` 3,457 B (SHA-256
`6EDC110D...894F47D`, 42 lines, two hunks); `PR_TITLE.txt` (`rustypad in the
add-on list is 0.1.1`); `PR_BODY.md` with real links/results. Owner-supplied
VirusTotal link for the 0.1.1 ZIP:
<https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
(hash matches the published ZIP; agents cannot inspect the JS results page).
Upstream catalog tests with the updated entry passed in
`.agent/upstream-rustyfiles` at `fc23e843` with `dist/addons.patch` applied
via `git -c core.autocrlf=false apply` (working tree only `M addons.json`;
91,383 B, SHA-256 `A8D7EE08...3A054`): `cargo test -p rf-app --lib addons_page
--locked` **13 passed, 0 failed, 0 ignored** (2907 filtered out);
`who_made_an_addon --locked` **1 passed, 0 failed, 0 ignored** (2919 filtered
out); warnings pre-existing upstream only; evidence
`.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
`upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`. Generic
catalog/list/search/logo/locale tests only (not rustypad-specific URL/SHA/size
assertions). Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111)
opened 2026-12-28T03:48:11Z (head `thebefast6239:update-rustypad-0.1.1` at
`5627d0a4081a8ceda9063e9bba89e826ce5f38a3`, base `main` `fc23e843`; only
`addons.json`, +9/-9) was **merged** by maintainer `gelenmedya` on
2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; 0 review comments, 0 review
submissions, 1 issue comment; maintainer comment 2026-12-28T15:09:04Z
confirmed the changes since 0.1.0 and the ZIP hash). Pre-merge PR CI run
`52219521222` overall failure was only the pre-existing upstream `deny` job
(other 5 jobs succeeded; unrelated PR #7112 same pattern; exact log requires
GitHub sign-in). Entry fields: `id/name: rustypad`, version 0.1.1, MIT,
community, author thebefast6239, experimental true, source URL, `files.x64`
URL/sha256 `dafd...0a1c6e`/size 6575782, icon + 4 raw `v0.1.1` screenshots,
English summary/description/usage, no `uninstall`, no `locales` field in the
upstream entry (upstream later added `locales.zh-Hans` store text; catalog at
`bf12bb79` has it).

## Upstream state at the last fresh check (2026-12-29T17:54–17:58Z)

- `main` = **`bf12bb7934bb2a8b9bd3da8c176888793aa9997a`** (2026-12-29T17:16:14Z;
  workspace `1.3.6-beta.1`; tags `v1.3.6-beta.1` `97aa18ae...`, stable `v1.3.5`
  `f64254b4...`). Releases API unavailable that session — latest published
  release metadata not re-queried; verify before publication.
- `docs/addons.md` (10,891 B), `docs/addons/look.md` (6,290 B, 83 lines),
  `docs/addons/catalogue.md` (6,473 B, 81 lines) byte-identical to `34496a8`;
  rules 1–7 unchanged (VirusTotal requirement; update = newer version + new
  files; replace entry in place; PR title style `rustypad in the add-on list
  is 0.1.2`; Start-menu shortcut rule: `name` valid file name, no own
  Start/HyperSearch shortcut). `addons.json` 145,025 B, SHA-256
  `3d2464fd...69361e3d`, **34 entries**, `rustypad` index 23 unchanged at
  0.1.1 with `locales.zh-Hans`, no `uninstall`.
- No generic add-on settings/actions/editor API (`has_settings("rustypad") ==
  false`); no upstream old-host uninstall gate; `rf-i18n` 49-language set
  unchanged (relative-time wording only); `addon_look.rs` unchanged (language =
  resolved code, never `system`); `addons_page.rs` `start_program_with` takes
  `extra: Vec<impl Into<OsString>>`, still passes `--theme`, `--lang`,
  `RUSTYFILES_LOOK`.
- Host patch `integration/rustyfiles-editor.patch` rebased to `bf12bb79`
  (`64d4a40`); `git apply --check` clean in a temp clone and rustfmt parse OK;
  standalone gate logic confirms 0.1.0/0.1.1 skip `--uninstall`, 0.1.2 only
  exact `--uninstall`; **full host crate compile/tests NOT run** (network
  unavailable). Optional/unmerged, not required for 0.1.2; no host code PR
  required for 0.1.2 (`.agent/reports/0.1.2-pr-assessment.md`).

Never use a local build hash/size or simulation as official CI provenance.

## Workflow facts (verified/reviewed 2026-12-27; unchanged through 0.1.1/0.1.2)

- `.github/workflows/ci.yml`: on `push` main + `pull_request`, top-level
  `contents: read`, checkout with `persist-credentials: false`, pinned Rust
  1.100.0, cache suffix `audit-0.23.0`, installs/verifies pinned `cargo-audit`
  0.23.0 (direct binary `cargo-audit.exe --version` == `cargo-audit 0.23.0`;
  `cargo audit --version` prints `cargo-audit-audit 0.23.0`), runs
  fmt/check/clippy/tests/release build/audit; never publishes.
- `.github/workflows/release.yml`: trigger `push` tags `v*.*.*` only;
  top-level `contents: read`; concurrency `release-<tag>`,
  `cancel-in-progress: false`; **two jobs**:
  - `build` (`contents: read`, `windows-latest`, no persisted checkout
    credentials): Rust 1.100.0; pinned `cargo-audit`; Validate step (only step
    with `GH_TOKEN`) checks tag regex `^v\d+\.\d+\.\d+$`, `GITHUB_REF_TYPE ==
    tag`, `GITHUB_REF == refs/tags/<tag>`, `Cargo.toml` name/version, tag ==
    `v<version>`, `HEAD == GITHUB_SHA`, `Cargo.lock` tracked + SHA-256
    recorded, remote tag == `GITHUB_SHA`, compare API `GITHUB_SHA...main`
    status `ahead` or `identical`; fmt/check/clippy/test/audit;
    `scripts\package.ps1`; robust `Cargo.lock` unchanged check
    (tracked/diff/status/SHA-256); creates `dist/release-bundle` with exactly 5
    files (ZIP, `.sha256`, `rustypad-256.png`, `release-metadata.json` with
    `origin: github-actions`/repository/tag/version/commit/run_url/built_at/
    package/size/sha256/icon, `release-notes.md`); uploads
    `rustypad-release-bundle` artifact.
  - `publish` (`needs: build`, `permissions: contents: write` only,
    `windows-latest`, **no checkout**, 3 steps): downloads artifact; local
    verification with **no token** (tag/version, exact 5 files, metadata,
    ZIP size/SHA-256/`.sha256`, exact 4 ZIP root entries, no nested paths, MZ,
    icon 256×256, non-empty notes; never executes downloaded files); final
    step (`GH_TOKEN` only here): recompute hashes/sizes, verify remote tag,
    existing release via GraphQL/REST:
    - matching published release authored by `github-actions[bot]`,
      non-prerelease, exact 4 assets with `state == uploaded`, uploader
      `github-actions[bot]`, sizes, digests and expected URLs → print URL, exit
      0 without mutation; mismatch/foreign author/prerelease fails closed;
    - existing bot draft is deleted by release id and recreated; foreign draft
      refused;
    - `gh release create ... --draft`, re-verify draft, `gh release edit
      --draft=false`, re-verify published, print `html_url`.
    `--repo` on every `gh release` command; no `${{ github.ref_name }}`
    interpolation into run scripts.
  - Rerun caveat: **never full "Re-run all jobs" after a release is
    published** — ZIP is rebuilt with new timestamps/hash and publish fails
    closed without mutating; publish-only rerun with original artifact is a
    no-op; tags/published releases are never deleted by the workflow.
- Vetted official GitHub actions only (checked 2026-12-27; SHA-pinned; no
  third-party actions or repository secrets; do not re-pin without reviewed
  change): `actions/checkout` v4.2.2
  (`11bd71901bbe5b1630ceea73d27597364c9af683`), `actions/cache` v4.2.3
  (`5a3ec84eff668545956fd18022155c47e93e2684`), `actions/upload-artifact`
  v7.0.2 (`cf430e030ddbb5b0abf93d22962f4752f3646cd9`),
  `actions/download-artifact` v8.0.2
  (`9000827ccba6bdab643e8b6fd33ac0654aef8333`).
- `scripts/package.ps1` / `package.bat`: builds release exe, ZIP root contains
  `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`; verifies MZ
  header, no forbidden entries, SHA-256, exact size, 256×256 icon; writes local
  `package-manifest.json` (`origin: local-build`). `dist/` ignored by Git.
- Local owner tooling: `scripts/common.ps1` `$RequiredCargoAuditVersion =
  '0.23.0'`, `Find-CargoAudit` prefers `%USERPROFILE%\.cargo\bin\cargo-audit.exe`
  then PATH, `Get-CargoAuditVersion` checks the direct binary; `setup.ps1`
  installs/replaces with `--version 0.23.0 --force`; `check.ps1` runs audit only
  with 0.23.0 and reports failure with "run setup.bat" otherwise.
- Catalog templates in `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` are historical/illustrative
  placeholders only (kept because `addon-check.ps1` requires them; not
  submittable; patch template no longer applies to current upstream `main`).
  Real deliverables are generated into gitignored `dist\` by
  `scripts/prepare-addon-entry.ps1` and not committed.

## Packaging and lifecycle checks (local, not public provenance)

- `package.bat` output is local-only; never catalog provenance.
- `test-addon.bat`: isolated stand under `dist\test-addon` (copied RustyFiles,
  local manifest or `-PublicEntry`, isolated configs).
- `test-addon-lifecycle.bat` (`scripts/test-addon-lifecycle.ps1`):
  owner-guided semi-automated isolated verifier under `dist\test-addon` only.
  Derives current version from `Cargo.toml` and simulates the next patch
  version with the same bytes (**currently 0.1.2 → 0.1.3**; earlier 0.1.1 →
  0.1.2, 0.1.0 → 0.1.1): Install current → Open → typed unsaved text →
  snapshot → Remove while running (process ends, addon folder removed,
  look.json/settings/recovery survive) → optional standalone Restore (new
  snapshot kept on purpose) → Update simulation using a byte-identical
  next-version ZIP and rewritten manifest → `installed.json` next version,
  config/recovery preserved → optional Open. Options `-SkipPackage`,
  `-SkipRecoveryCheck`, `-TimeoutSeconds`, `-PollMilliseconds`,
  `-RustyFilesExe`. Writes `dist\test-addon\lifecycle-report.json`
  (`origin: local-simulation`). **Caveat:** when the kept standalone snapshot
  dialog appears during update/optional Open, press **Not Now / Escape** (not
  Restore/Enter or Discard). Full interactive flow NOT yet run by owner/agents.
- `test-recovery-e2e.bat`: automated real-process recovery check using Win32
  window messages in an isolated temp config; requires interactive desktop;
  not in `check.bat`/CI; 11/11 in 0.1.2 (8/8 in 0.1.1).
- `test-tabs-e2e.bat`: automated real-process tabs check (11/11, `E2E_TABS_OK`).
- `test-ui-e2e.bat`: 25 checks, 6 phases (F10 menus/settings, Select All
  refocus, find/replace, look language de→fr live + font dialog keyboard,
  recovery manager, session notice UIA Escape); 25/25 on the final 0.1.2
  build (`E2E_UI_OK`, no flakes/retries); earlier 25/25 on `bd37eb3`
  (PS 5.1 ×2, `.bat`, PS 7.7.1).
- Public HTTPS verification (2026-12-27 0.1.0): real add-on card install with
  SHA-256 check and logo fetch, Open, live look dark/mica → light/solid →
  dark/mica within ~1 s preserving unsaved text, Remove with unsaved text
  (window gone ~5 s, recovery snapshot preserved), standalone Restore.
  **0.1.1/0.1.2 public HTTPS not verified.** Real public version-to-version
  updates remain untested (only local simulations).

## Prohibitions (owner-only external actions)

Agents must **never** run `git push`, force-push, send tags, `gh repo create`,
`gh pr create`, `gh release create/upload`, `cargo publish`, create public
repositories, contact maintainer, or equivalent API/script/network actions.
The owner alone pushes commits/tags, creates repos and releases, runs
`prepare-addon-entry.ps1` (uses GitHub API), and submits PRs. Policies hard-deny
direct commands (35 hard denies), but shell is not a full sandbox: instructions
and owner control are also required. Never claim binaries are code-signed.

## Current dependency/audit facts (2026-12-29)

- Rust 1.100.0 pinned; GPUI 0.3.0 / gpui_platform 0.3.0 / gpui-component 1.1.0
  / windows 0.62.2; `rf-glass` pinned to RustyFiles rev `d8a815d...`;
  `winreg 0.56` (transactions) added in the 0.1.2 development line for opt-in
  `.txt` registration/cleanup; `raw-window-handle 0.6`.
- Repository version 0.1.2 (local candidate): `Cargo.toml`, `Cargo.lock` root
  and `assets/windows/rustypad.rc` are 0.1.2 (`0,1,2,0`). `windows` features:
  `Win32_Foundation`, `Win32_Globalization`, `Win32_Graphics_Dwm`,
  `Win32_Security`, `Win32_Security_Authorization` (DACL test),
  `Win32_System_Com`, `Win32_System_Registry`, `Win32_Storage_FileSystem`,
  `Win32_System_Threading`, `Win32_System_Time`,
  `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_UI_WindowsAndMessaging`;
  `Win32_UI_Controls_Dialogs` removed in 0.1.1. No new crates for encodings
  (Windows code pages) or the 49 languages (embedded JSON).
- `cargo audit` (pinned cargo-audit 0.23.0): 2026-12-29 local run exit 0, 0
  vulnerabilities, two allowed unmaintained transitive warnings `paste 1.0.15`
  (RUSTSEC-2024-0436), `ttf-parser 0.25.1` (RUSTSEC-2026-0192); no fixed
  versions; do not auto-upgrade the whole tree.
- 0.1.1 public release facts: tag `v0.1.1` = `2f5f727` (28.12.2026), release
  id `500278352`, 4 assets by `github-actions[bot]`, ZIP 6,575,782 B SHA-256
  `dafd1863...0a1c6e`; CI run `52206337057` success; release run `52209788540`
  both jobs success; catalog PR #7111 merged 2026-12-28T15:08:44Z.
- Upstream check 2026-12-29T17:54–17:58Z summary above; earlier checks
  `fecd741a` (2026-12-29 early), `fc23e843` (2026-12-28), `b7be8850` /
  `fc08c41` (2026-12-27). Always re-verify fresh before publication; upstream
  `main` moves fast.
