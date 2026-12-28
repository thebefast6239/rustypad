---
name: testing
description: Verification commands, quality gates, isolated RustyFiles stand, regression rules and honest evidence categories for rustypad.
---

# Testing and quality gates

Use for QA, verification, baseline audits, regression tests and reporting.
Never claim a check passed unless it was actually run and observed.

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
- `package.bat` — builds `dist\rustypad-<version>-x64.zip` (current repository
  version 0.1.1: `rustypad-0.1.1-x64.zip`), `.sha256`, `rustypad-256.png`,
  `package-manifest.json` marked `local-build`; local-only.
- `addon-check.bat` — local readiness report (Stage A PASS; the Stage B/C
  section looks for `dist\release-metadata.json`, `dist\addons-entry.json`,
  `dist\addons.patch` and compares metadata hash/size with the local
  `dist\rustypad-<version>-x64.zip`; the local-build ZIP differs). On
  2026-12-28 (0.1.1 released) Stage A passes and Stages B/C are `[----]`
  locally because the public `release-metadata.json` is not copied into
  `dist\`; the 0.1.1 entry/patch generated from the real release are in
  `dist\`. For a local B/C PASS copy the public release's metadata + CI
  ZIP/`.sha256` into gitignored `dist\` — optional, not catalog provenance.
- `test-addon.bat` — isolated RustyFiles stand (local manifest or
  `-PublicEntry`); `-SkipPackage -PrepareOnly` prepares without launching.
- `test-addon-lifecycle.bat` — owner-guided semi-automated Remove/Update
  lifecycle verifier strictly under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). It
  derives the current version from `Cargo.toml` and simulates the next patch
  version with the same bytes (currently 0.1.1 → 0.1.2; previously 0.1.0 →
  0.1.1). When the update phase offers the kept standalone snapshot, press
  **Not Now / Escape** (Restore/Discard consume it and the preservation check
  fails with an explanation). Full flow needs owner clicks; not run end to
  end. The 2026-12-28 automated stand covered equivalent 0.1.0 →
  local-0.1.1 steps with custom tooling.
- `test-recovery-e2e.bat` — automated real-process recovery check against
  `target\release\rustypad.exe` using Win32 `PostMessageW` window messages in
  an isolated `%TEMP%\rustypad-recovery-e2e-<guid>` config (builds release if
  the default exe is missing; `-Exe`, `-TypingMilliseconds`). Requires an
  interactive Windows desktop; **not** part of `check.bat` or CI; not a
  substitute for manual GUI review; exit 0 with final `E2E_RECOVERY_OK` only if
  all checks pass.

Set `RUSTYPAD_NO_PAUSE=1` for non-interactive runs where supported (it only
skips final "press Enter" pauses, not owner clicks in RustyFiles).

## Test layout and current baseline (2026-12-28)

- `src/*.rs` unit tests cover cli, file_io helpers (including `ReplaceFileW`
  error-code mapping 2/5/32/33/1175/1176/1177, `keeps_temporary_file`,
  `display_path` verbatim-prefix stripping, `logical_target`/`is_retargeted`),
  document cursor, look parse/colors/watcher, theme priority/palettes/alpha/
  glass washes, materials fallback table, settings parsing/paths/legacy, i18n
  completeness/fallback/errors + `unsaved_message` recovery warning +
  retargeted/`Replace*`/`save_as_retargeted_message`/`FileDialogError*`/
  `ReadFileError::SymlinkLoop` strings, `file_dialog` helpers (UTF-16/filter
  buffers, owner handle, `\\?\` verbatim-prefix stripping),
  recovery roundtrip/corruption/identity checks/handoff/stale-temp cleanup/
  liveness.
- Integration tests: `tests/file_io.rs` (35 test functions, 24 executed
  locally), `tests/recovery.rs` (16: real
  child PIDs/process liveness, multi-instance offers, byte-identical isolation
  for discard/handoff, forced kill right after Restore, blocked/missing source
  cleanup, rejected empty/collision, handoff-write failure retry, Windows
  sharing-violation failure counts, corrupt/truncated/future/mismatched/
  non-canonical preservation, stale-temp matrix, isolated add-on Remove/Update
  filesystem simulation, sequential handoffs), `tests/startup.rs` (6).
- Current total (2026-12-28, 0.1.1 released as tag `v0.1.1` = `2f5f727`;
  version 0.1.1, base commit `50229b4` plus 0.1.1 review/release commits):
  `cargo test --locked` reports **138 passed** = 81 unit + 35 `file_io` + 16
  `recovery` + 6 `startup`; `cargo test -- --nocapture` prints 11 `SKIP ...
  Windows error 1314` lines, so **127 tests actually executed** locally = 81
  unit + 24 `file_io` + 16 `recovery` + 6 `startup`. `file_io` tests cover junction
  folder following **and junction retarget**, hard-link alias old content, the
  single Windows `ReplaceFileW` preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` (asserts hidden
  and system attributes plus DACL/ADS/creation time; uses `icacls` +
  `GetNamedSecurityInfoW`/
  `ConvertSecurityDescriptorToStringSecurityDescriptorW`; no separate attribute
  test), symlink absolute/relative/chain save, cross-folder symlink
  save (link in one folder, target in another: target updated, no temp debris
  beside the link, plus Save As over it), Save As over a symlink, retargeted
  links (existing, missing, directory, identical metadata), deleted symlink,
  read-only target via symlink, dangling-link policy, symlink loop (read and
  save). **Honesty caveat:** **11 file-symlink test bodies skipped locally**
  because the non-admin machine has Developer Mode off (Windows error 1314;
  explicit `SKIP`; helper panics/fails instead of skipping when
  `CI`/`GITHUB_ACTIONS` is set): dangling symlink, deleted symlink, symlink
  loop, retarget to directory, read-only target, retarget to missing, retarget
  existing, cross-folder symlink, relative symlink, Save As over symlink,
  symlink save. The 11 are not counted as verified. Junction retarget,
  hard-link and the single `ReplaceFileW` metadata test ran and passed locally.
  Re-run and report the skip honestly. The helper fails closed under
  `CI`/`GITHUB_ACTIONS`; public CI run `52206337057` and release workflow run
  `52209788540` (build job `161450786533`) both passed `cargo test --locked`,
  so the 11 tests did not skip in CI and ran there (inferred from the passing
  jobs; raw CI log text requires GitHub sign-in). A local symlink-capable
  (Developer Mode/elevated) run remains optional.
- 0.1.1 verification (2026-12-28): full `check.bat` (`RUSTYPAD_NO_PAUSE=1`)
  passed — fmt `--check`, check, clippy `-D warnings`, `cargo test --locked`
  reports 138 passed (127 executed locally + 11 file-symlink local skips),
  debug + release builds, `cargo audit` 0.23.0 exit 0 (0 vulnerabilities; two
  allowed unmaintained-crate warnings `paste 1.0.15`, `ttf-parser 0.25.1`).
  `test-recovery-e2e.bat` 8/8 (`E2E_RECOVERY_OK`). `package.bat` local build
  re-ran PASS after the README/screenshot refresh:
  `dist\rustypad-0.1.1-x64.zip`, 6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`
  (`origin: local-build`, `built_at` 2026-12-28T03:17:25Z; never catalog
  values; earlier 6,579,007-byte `07595d81...f7f9967` build is historical).
  `addon-check.bat` exit 0: Stage A PASS, Stages B/C `[----]` locally (public
  release metadata not copied into `dist\`; 0.1.1 entry/patch are there).
  **Public 0.1.1 release:** CI run `52206337057` success; release workflow run
  `52209788540` both jobs success; release `v0.1.1` id `500278352`, name
  "rustypad 0.1.1", published 2026-12-28T02:55:24Z by `github-actions[bot]`
  with 4 assets all uploaded by `github-actions[bot]`: ZIP 6,575,782 bytes
  SHA-256 `dafd1863...0a1c6e`, `.sha256` 89 bytes, `rustypad-256.png` 23,841
  bytes, `release-metadata.json` 626 bytes (`origin: github-actions`).
  **Catalog prep:** `prepare-addon-entry.ps1` fixed during the real run
  (`git init` verify dir, rejects `Skipped patch`; no offline harness in repo)
  and live run exit 0 generated `dist\addons-entry.json` (2,498 B), updated
  `dist\addons.json` / `addons.json.new` (91,383 B, SHA-256 `A8D7EE08...3A054`,
  25 entries, index 23 only entry changed), `dist\addons.patch` (3,457 B,
  SHA-256 `6EDC110D...894F47D`, 42 lines), `dist\PR_TITLE.txt` (`rustypad in
  the add-on list is 0.1.1`), `dist\PR_BODY.md`. **Upstream catalog tests with
  the updated entry passed** in `.agent/upstream-rustyfiles` at `fc23e843` with
  `dist/addons.patch` applied (`git -c core.autocrlf=false apply`; working
  tree only `M addons.json`; 91,383 bytes SHA-256 `A8D7EE08...3A054`):
  `addons_page --locked` 13 passed, 0 failed, 0 ignored (2907 filtered out);
  `who_made_an_addon --locked` 1 passed, 0 failed, 0 ignored (2919 filtered
  out); warnings pre-existing upstream only; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`.
  Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (title
  `rustypad in the add-on list is 0.1.1`, head `5627d0a`, base `fc23e843`, only
  `addons.json` +9/-9) was merged by maintainer `gelenmedya` on
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; 0 review comments, 0 review
  submissions, 1 issue comment) and the catalog now lists 0.1.1 (experimental);
  its pre-merge PR CI run `52219521222` overall failure was only the
  pre-existing upstream `deny` job (build/test jobs passed). Independent
  review: round 1 on base `50229b4`
  **APPROVE WITH FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target
  bug, MEDIUM stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the
  full candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording
  findings plus optional LOW fingerprint hardening); all findings addressed and
  final delta re-review confirmed before the local commit; residual risk: the
  11 symlink bodies could not execute locally.
  `save_as_retargeted_message` EN/RU strings and pure `is_retargeted`/retarget
  logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the Save As retarget race itself is
  not automated. Pre-release hardening gate (2026-12-27, historical) passed at
  115 tests (0.1.0).
- `cargo audit` (pinned `cargo-audit` 0.23.0): exit 0, no known
  vulnerabilities, two allowed warnings for unmaintained transitive crates
  `paste 1.0.15` (RUSTSEC-2024-0436) and `ttf-parser 0.25.1`
  (RUSTSEC-2026-0192); no fixed versions currently (re-confirmed in the
  2026-12-28 `check.bat` run). All scripts check the
  direct binary `cargo-audit.exe --version` (`cargo-audit 0.23.0`); `cargo audit
  --version` prints `cargo-audit-audit 0.23.0`.
- No headless GPUI UI test harness. UI behaviors are verified by real captures/
  manual checks (the owner's local, Git-ignored `docs/MANUAL_TESTING.md`) or the
  real-process window-message script (`test-recovery-e2e.bat`); do not invent
  GUI results.
- Real-process E2E local result: `test-recovery-e2e.bat` passed 8/8 twice on
  2026-12-27 (`E2E_RECOVERY_OK`, temp/process cleanup verified; negative `-Exe`
  path fails cleanly).

## Public release verification and catalog acceptance (2026-12-27; synced 2026-12-28)

- **0.1.1 release (2026-12-28):** tag `v0.1.1` =
  `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (local `main` is 3 docs
  commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed).
  Public CI run `52206337057` (push `main`, `2f5f727`,
  attempt 1) success (job `161439591345` 02:01:15–02:13:06Z; Run tests
  02:04:06–02:06:34Z; non-blocking Node.js 20 deprecation annotation for pinned
  checkout/cache — they succeeded; not re-pinned). Release workflow run
  `52209788540` (tag `v0.1.1`, `2f5f727`, attempt 1) success: build job
  `161450786533` 02:29:03–02:54:56Z (Run tests 02:39:45–02:44:25Z; artifact
  `rustypad-release-bundle` 6,587,390 bytes); publish job `161460841190`
  02:55:02–02:55:26Z. Release `v0.1.1` (id `500278352`, "rustypad 0.1.1")
  published 2026-12-28T02:55:24Z by `github-actions[bot]`, 4 assets all
  uploaded by `github-actions[bot]`: `rustypad-0.1.1-x64.zip` 6,575,782 bytes
  SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`;
  `.sha256` 89 bytes digest
  `sha256:f9dd4f5db99016559b65fbedf22129acbf5d9323615dbfa3207880742b0b2b51`;
  `rustypad-256.png` 23,841 bytes digest
  `sha256:aa5542c408b17d4fd4d98f8b4f34b258ca31915812d3e132783550a4755ca9e4`;
  `release-metadata.json` 626 bytes digest
  `sha256:773fc9d2f38c90ac333e0c562eee7c39f6b6ecf4e1dc2fb96be71a4390b3168f`
  (`origin: github-actions`). `Cargo.lock` diff from `v0.1.0` is only the root
  `rustypad` version line; workflows unchanged; only the four vetted pinned
  actions used. Owner-supplied VirusTotal link for the 0.1.1 ZIP:
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (hash path matches the published ZIP; agents cannot inspect the JS
  scan-results page). **Catalog now lists 0.1.1** after PR #7111 merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; 29 entries at 2026-12-29 `main`
  `fecd741a`, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`); entry/patch generated from the real release in
  gitignored `dist\`
  (`addons-entry.json` 2,498 B SHA-256 `A41A8FBE...50F3AB`; `addons.json.new` /
  identical `addons.json` 91,383 B SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`, 25
  entries, `rustypad` index 23, only entry 23 differs; `addons.patch` 3,457 B
  SHA-256 `6EDC110D...894F47D`, 42 lines, two hunks; `PR_TITLE.txt`; `PR_BODY.md`
  written with real links/results); `prepare-addon-entry.ps1` was fixed during
  the first real run (verify temp dir `git init`-ed, rejects `Skipped patch`;
  no offline harness in repo) and the live run exited 0. **Upstream catalog
  tests with the updated entry passed** in `.agent/upstream-rustyfiles` at
  `fc23e843` with `dist/addons.patch` applied via `git -c core.autocrlf=false
  apply` (working tree only `M addons.json`): `addons_page --locked` 13
  passed, 0 failed, 0 ignored (2907 filtered out); `who_made_an_addon
  --locked` 1 passed, 0 failed, 0 ignored (2919 filtered out); warnings
  pre-existing upstream only; evidence `.agent/reports/upstream-catalog-tests-0.1.1.md`,
  logs `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`.
  Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was
  merged 2026-12-28T15:08:44Z (merge commit `9af80104`; maintainer comment
  2026-12-28T15:09:04Z confirmed the changes and ZIP hash); fresh 2026-12-29
  upstream `main` `fecd741a` has `addons.json` 107,547 bytes, 29 entries,
  `rustypad` index 23, last `rustytree`, entry equal to `dist/addons-entry.json`;
  `docs/addons.md` gained the Start-menu shortcut rule (no impact on rustypad);
  releases API rate-limited (403), stable/prerelease not re-queried on
  2026-12-29. Public HTTPS 0.1.1 install/Open/live look/Remove and real public
  0.1.0 → 0.1.1 update still unverified.
- **0.1.0 historical (2026-12-27):** clean-history public repo
  `thebefast6239/rustypad`: `main` = 3 commits, tag
  `v0.1.0` = `31ceda6`; fresh clone/API audit: only refs `main` + `v0.1.0`, 132
  paths, no owner guides/private/tooling files in history. CI run `52125419364`
  success; Release run `52125424062` (tag `v0.1.0`) `build` + `publish` jobs
  both success; release `v0.1.0` published 2026-12-27T15:06:22Z by
  `github-actions[bot]` with 4 assets (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`,
  `.sha256`, `rustypad-256.png`, `release-metadata.json`). Old pre-clean runs
  are historical only, not provenance; post-tag commits (`0635357`, `073a5c4`,
  `2f50c1d`, `d674dd6`, `50229b4` and the 0.1.1 review/release commits) were
  not in the 0.1.0 archive and were later published as part of `v0.1.1` =
  `2f5f727` (local `main` is 3 docs commits ahead of `origin/main`: `0168aa1`,
  `be6283e`, `b679e91`, not pushed).
- **Catalog accepted:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  `gelenmedya` 2026-12-27T21:05:44Z (merge commit `c4f5c954`; head `f7e915ac`;
  only `addons.json`, +27/-0). Maintainer commit `471d0a4c` reformatted only
  whitespace/apostrophes (parsed JSON identical). Verified fresh upstream:
  `main` `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z),
  `addons.json` 25 entries, `rustypad` 24th (0-based 23, version 0.1.0,
  community, experimental, sha256 `d1d6…880bd`, size 6528740, no `uninstall`,
  no `locales`), last `dockplay`. `docs/addons.md` unchanged since `52ab3c6c`;
  VirusTotal requirement confirmed (link supplied; maintainer confirmed scan
  no detections, source at `v0.1.0` clean, SHA-256 matches release). Installed
  main RustyFiles later observed as `1.3.5-nightly.20261227.ga6a400d`.
- `scripts\prepare-addon-entry.ps1` (fixes `0635357` CRLF/ZIP+MZ and `073a5c4`
  single backslashes in `description`/`usage`) plain invocation exit 0; final
  artifacts in gitignored `dist\`: `addons-entry.json` 2,699 B (sha256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`; parsed
  paths single-backslash `%APPDATA%\rustypad`,
  `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON normal
  `\\` escapes), `addons.patch` 3,165 B (sha256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `addons.json.new` 90,073 B (sha256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries). Upstream `addons.json` at `f93bce69` and unchanged at `c34d2e7c`
  (23 entries, 87,291 B, sha256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, last
  `rusty-rdc`; new since `fc08c41`: `mrpicker`, `rusty-rdc`); patch appends
  after `rusty-rdc`; `git apply --check`/`git apply` exit 0 at both and result
  byte-identical to `addons.json.new`, old 23 entries unchanged. Templates are
  historical placeholders only.
- Public HTTPS GUI check in isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2` (owner's main RustyFiles untouched;
  `test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`): install
  from add-on card with SHA-256 check + logo, exactly 4 installed files,
  `installed.json` 0.1.0; Open (`--theme system --lang system`,
  `RUSTYFILES_LOOK`); live look dark/mica → light/solid → dark/mica (~1 s,
  unsaved text preserved); Remove with unsaved text (window gone ~5 s, recovery
  snapshot preserved; two runtime-locked files remained on disk after remove
  because the process was exiting — upstream nuance, not data-safety); standalone
  Restore restored exact text via handoff. **Update stayed PARTIAL:** no second
  public release update tested (only earlier local same-bytes 0.1.0→0.1.1
  simulation).
- Upstream catalog tests with FINAL regenerated entry in temp shallow clones at
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`: `cargo test -p rf-app --lib
  addons_page --locked` → **13 passed, 0 failed, 0 ignored** at both (2889
  filtered at `f93bce69`, compile 10m45s; 2892 at `c34d2e7c`); `who_made_an_addon
  --locked` → 1 passed at both; only pre-existing upstream warnings. Earlier at
  `fc08c41` with previous wording: 13 passed (2879 filtered; historical).
  Generic catalog/list/search/logo/locale checks only (they do not assert
  rustypad-specific URL/SHA-256/size).
- Fresh upstream audit 2026-12-27 ~15:40 UTC: `main` = `fc08c41` (577 ahead of
  `11c2033`, 627 ahead of pin `d8a815d`); optional `locales` in
  `docs/addons.md`; `addons.json` at `fc08c41` 21 entries, last `obriva`; no
  mandatory adaptation. Catalog follow-up same day: `f93bce69`/`c34d2e7c`
  (10 changed non-catalog `rf-*` files; `addons.json` unchanged between them:
  23 entries, last `rusty-rdc`). Fresh check 21:25–21:33 UTC: `main`
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d`, 25 entries (`rustypad` 24th, last
  `dockplay`), `docs/addons.md` unchanged since `52ab3c6c`, contract paths
  unchanged (`addons_page.rs` only a 3-line hypersnip search fix), no dialog
  env var/API; printed catalog tests with the 0.1.0 entry were verified before
  the merge (13/13 at `f93bce69`/`c34d2e7c`). Rerun tests with the updated
  entry for the next version.
- QA controls at `31ceda6` + `0635357`: fmt/check/clippy/test (115 passed)/
  `git diff --check` exit 0; PS 5.1 + pwsh 7.7.1 AST parse OK. At `073a5c4`:
  fmt/clippy/test (115 passed) exit 0; script AST parse OK (18,472 B, UTF-8 BOM,
  311 CRLF); `git diff --check` clean. Reviewer verdict for `0635357`: APPROVE
  (no BLOCKER/HIGH/MEDIUM; LOW docs sync fixed in this docs change; NIT
  optional, no code change). Reviewer delta review for `073a5c4`: APPROVE
  (flagged only stale docs facts, fixed in this docs update).

## Isolated RustyFiles stand

- `test-addon.bat` / `scripts/test-addon.ps1` copies installed RustyFiles to
  `dist\test-addon\rustyfiles-copy`, creates isolated `rustyfiles-config` and
  `rustypad-config`, writes local manifest pointing to local ZIP with computed
  SHA-256/size, and launches with `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_MULTI_INSTANCE=1`,
  `RUSTYPAD_CONFIG_DIR`.
- `test-addon-lifecycle.bat` builds on the same stand for Install → Open →
  Remove with unsaved text → optional standalone Restore → local Update
  simulation; it stops only processes under `dist\test-addon` and never touches
  the main RustyFiles/rustypad configs.
- Never modify the main RustyFiles installation/settings or use real user
  documents for destructive/forced-termination tests. Use temp dirs; tests use
  `RUSTYPAD_CONFIG_DIR` for isolation.
- Local manifest/lifecycle simulations do not replace public HTTPS release
  verification. The public HTTPS run against `v0.1.0` is recorded above; the
  full interactive `test-addon-lifecycle.bat` flow and a real version-to-version
  update through a second public release remain owner-manual/untested.
- `addon-check.bat` report: Stage A PASS; Stage B/C PASS locally only if the
  gitignored `dist\` holds the public release's `release-metadata.json`, the
  CI-built ZIP/`.sha256` (matching metadata), and generated
  `addons-entry.json`/`addons.patch` (otherwise those lines show yellow
  "missing"). Catalog listing itself is accepted; script report checks are
  local only.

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
  integration, UI or data-safety changes; BLOCKER/HIGH fixed. Pre-release
  hardening review finished with no BLOCKER/HIGH (1 MEDIUM + 4 LOW fixed/
  addressed, 2 SUGGESTION residuals: rare PID-reuse test flake, real Actions
  live API unverified). Post-release script-fix review (`0635357`): APPROVE,
  no BLOCKER/HIGH/MEDIUM; LOW was docs sync (fixed in this docs change); one
  optional NIT (case-insensitive ZIP names / single Read loop), no code change.
  Reviewer delta review (`073a5c4`, single-backslash fix): APPROVE; only stale
  docs facts flagged (fixed in this docs update).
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
real GUI capture/check, simulation (e.g. local Update 0.1.0 → local 0.1.1, or
1.1 → 1.2), owner manual check, and unverified scenario.

Known unverified areas (as of 2026-12-28 for the 0.1.1 release; 0.1.0
release/catalog facts remain historical): real version-to-version update
through public releases (only local simulations; public 0.1.0 → 0.1.1 update
untested), public HTTPS install/Open/live look/Remove with the published 0.1.1
package, full interactive `test-addon-lifecycle.bat` flow (owner clicks),
visual review of the new recovery failure warnings/inline dialog errors
(EN/RU, scales 87–125%), Windows DPI 125/150%, physical Cyrillic/IME, every
RustyFiles UI appearance control individually, forced GPU failure/old Windows
fallback at runtime, ARM64, live-simulation of the RustyFiles hook unavailable
case (source-verified DLL fallback to standard Windows dialog), injected COM
failure modal, standard Windows dialog Unicode/spaces separately.
**11 file-symlink tests skip locally** (Windows error 1314; not verified
locally). The helper fails closed under `CI`/`GITHUB_ACTIONS`, and public CI
run `52206337057` plus release build job `161450786533` passed `cargo test
--locked`, so they ran in CI (inferred; raw CI logs require GitHub sign-in). A
local symlink-capable (Developer Mode/elevated) run remains optional.
EFS/encryption/compression/owner/SACL preservation not claimed;
link-swap/external-change/absent-target races best-effort; kept temp inherits
folder ACL; path comparison for existing files is exact canonical final path,
with ASCII-case-insensitive fallback only for missing/uncanonicalizable paths.
Catalog listing for 0.1.0 was accepted via PR #7018 (merged 2026-12-27T21:05:44Z;
24th of 25 at `b7be8850`/`fc23e843`, experimental); catalog PR #7111 for 0.1.1
was merged 2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9) and the
catalog now lists 0.1.1 (experimental). Fresh upstream check 2026-12-29: `main`
`fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the add-on
list"); `addons.json` 107,547 bytes, SHA-256
`F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29 entries,
`rustypad` index 23, last `rustytree`, entry equal to `dist/addons-entry.json`;
`docs/addons.md` (171 lines, 10,612 bytes, SHA-256
`BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) gained the
Start-menu shortcut rule (no impact on rustypad); releases API rate-limited
(403), latest stable/prerelease not re-queried on 2026-12-29. Earlier upstream
audits 2026-12-28: `main` `fc23e843` ("rustyfiles 1.3.5-beta.3"), 15 commits
since `b7be8850` with zero net `.rs` changes, `docs/addons.md` unchanged since
`52ab3c6c`, `addons.json` byte-identical (25 entries, rustypad 24th at index 23,
last `dockplay`, then still 0.1.0), no contract/`look.json` change, no mandatory
adaptation. RustyFiles has no generic add-on settings/editor contract
(`has_settings("rustypad") == false`); default-editor integration is not
implemented in 0.1.1.

0.1.1 verification status (released 2026-12-28: tag `v0.1.1` = `2f5f727` on
`main`; local `main` is 3 docs commits ahead of `origin/main` (`0168aa1`,
`be6283e`, `b679e91`, not pushed); base commit `50229b4` plus 0.1.1
review/release commits; public CI run `52206337057` success; release workflow
run `52209788540` both jobs success; release `v0.1.1` id `500278352`, 4 assets
by `github-actions[bot]`, ZIP 6,575,782 bytes SHA-256 `dafd1863...0a1c6e`;
catalog PR #7111 merged 2026-12-28T15:08:44Z; catalog now lists 0.1.1):

- **Automated (local):** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on
  2026-12-28 (fmt/check/clippy/tests/debug+release builds/`cargo audit` 0.23.0
  exit 0 with 0 vulnerabilities and two allowed warnings). `cargo test
  --locked` reports **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6
  `startup`; `--nocapture` prints 11 `SKIP ... Windows error 1314` lines, so
  **127 tests actually executed** locally = 81 unit + 24 `file_io` + 16
  `recovery` + 6 `startup`; the 11 file-symlink bodies are not verified
  locally (they ran in CI per the fail-closed helper; inferred from the passing
  test jobs). Junction retarget, hard-link and the single `ReplaceFileW`
  preservation test (`windows_replace_preserves_hidden_ads_acl_and_creation_time`)
  passed. Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES**
  (no BLOCKER/HIGH), round 2 on the full candidate **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit; residual risk: the 11 symlink bodies could not execute
  locally. `resolve_target` captures `logical_path` in the same pass so
  `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution; `save_as_retargeted_message` strings/pure retarget logic are
  tested, the app branch is code-inspected only and the Save As retarget race
  itself is not automated. `test-recovery-e2e.bat` 8/8. `package.bat` local
  build re-ran PASS after the README/screenshot refresh:
  `dist\rustypad-0.1.1-x64.zip` 6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z (never catalog
  values; earlier 6,579,007-byte `07595d81...f7f9967` build is historical).
  `addon-check.bat` exit 0: Stage A PASS, B/C `[----]` locally (public release
  metadata not copied into `dist\`; 0.1.1 entry/patch are there).
- **Catalog tests (2026-12-28, passed):** in `.agent/upstream-rustyfiles` at
  `fc23e843` with `dist/addons.patch` applied via `git -c core.autocrlf=false
  apply`: `cargo test -p rf-app --lib addons_page --locked` 13 passed, 0
  failed, 0 ignored (2907 filtered out); `who_made_an_addon --locked` 1 passed,
  0 failed, 0 ignored (2919 filtered out); evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md`.
- **Live file-dialog checks (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`;
  evidence in ignored `.agent/reports/live-dialog-*`):** hook ON Open EN/RU +
  Save As EN opened the RustyFiles picker in the running session (owner
  modal, Escape closes, re-enable, app alive); hook OFF via
  `RUSTYFILES_WINDOWS_DIALOG=1` (Open EN/RU, Save As EN) and
  `RUSTYFILES_DIALOG_OFF=1` (Open) showed the standard modern Windows `#32770`
  dialog; Save As new `copy.txt` and overwrite prompt (second Enter); opening an
  existing file by row + Select; Cancel/focus (typing created a snapshot);
  Unicode + spaces folder/files; recovery snapshot during an open Save As
  dialog restored after kill; isolated `RUSTYFILES_CONFIG_DIR`/`_INSTANCE`/
  `_MULTI_INSTANCE` opened a picker-only RustyFiles process with files only in
  the isolated config and normal sessions untouched (proves no env clearing).
  Not live-simulated: hook available but failing helper (DLL fallback
  source-verified), injected COM failure modal (unit-tested), standard Windows
  dialog Unicode/spaces separately. Earlier note that `IFileDialog` was blocked
  was a test-harness artifact.
- **Isolated stand (custom automation in ignored `.agent/`, local fixture):**
  public v0.1.0 install via HTTPS entry, Open with unsaved text/snapshot;
  local update simulation 0.1.0 → 0.1.1 via the local 0.1.1 ZIP
  (`installed.json` 0.1.1, old folder removed, settings bytes/recovery
  preserved); Open 0.1.1 recovery restore; Remove while 0.1.1 ran with unsaved
  text; standalone extracted 0.1.1 restore + Unicode/space save; `look.json`
  live follow after update (dark 27,27,27 → light 255,255,255 ~1.3 s without
  `RUSTYFILES_LOOK`). Local simulation only, **not** a verified public update;
  full interactive `test-addon-lifecycle.bat` not run end to end.
- **Done for 0.1.1:** `main` pushed (CI run `52206337057` success; symlink
  tests ran per the fail-closed helper, inferred because raw CI logs require
  GitHub sign-in); tag `v0.1.1` pushed; release workflow run `52209788540` both
  jobs success; release `v0.1.1` (id `500278352`, "rustypad 0.1.1", published
  2026-12-28T02:55:24Z) with 4 assets by `github-actions[bot]`; metadata
  verified; owner supplied new VirusTotal link (hash matches); fixed
  `prepare-addon-entry.ps1` live run exit 0 generated the updated entry/patch
  in `dist\` (replacing the existing entry in place); upstream catalog tests
  with the updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon`).
- **Catalog PR merged:** PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged** by
  maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; opened 2026-12-28T03:48:11Z;
  title `rustypad in the add-on list is 0.1.1`; head
  `thebefast6239:update-rustypad-0.1.1` at `5627d0a`; base `main` `fc23e843`;
  only `addons.json`, +9/-9; 0 review comments, 0 review submissions, 1 issue
  comment). Maintainer comment 2026-12-28T15:09:04Z: "Merged, thank you. I read
  the changes since 0.1.0 and the zip matches the hash. It's in Settings >
  Add-ons now." The pre-merge PR CI run `52219521222` overall failure was only
  the pre-existing upstream `deny` job (other 5 jobs succeeded; unrelated PR
  #7112 same pattern; exact cargo-deny log requires GitHub sign-in). Catalog
  now lists 0.1.1 (experimental). Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237); `addons.json` 107,547
  bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) gained
  the Start-menu shortcut rule (no impact on rustypad); releases API
  rate-limited (403), latest stable/prerelease not re-queried on 2026-12-29.
  **Still pending post-merge:** verify public HTTPS 0.1.1
  install/Open/live look/Remove and a real public 0.1.0 → 0.1.1 update in an
  isolated stand; owner manual checklist (full interactive
  `test-addon-lifecycle.bat`, DPI 125/150%, physical Cyrillic/IME, forced
  GPU/old-Windows fallback, owner visual review, ARM64). Local `main` is 3 docs
  commits ahead of `origin/main` (`0168aa1`, `be6283e`, `b679e91`, not pushed).
  0.2.0 "Everyday comfort" features and optional `locales` are planned only.
