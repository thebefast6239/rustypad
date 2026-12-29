# Changelog

All notable changes to rustypad are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

- Close the empty window when a startup file error is dismissed. Failed
  Open commands inside an existing window keep the current document open.
- Offer rustypad for `.txt` files through Windows Default Apps on request,
  with per-user cleanup through Remove listing or `--uninstall`.
- Follow installed RustyFiles from standalone launches by default.
- Include a separate proposed RustyFiles patch for the Add-ons settings
  page, direct F4 selection and one window per selected file.

## [0.1.1] — Fixes and integration (released 2026-12-28)

Released as tag `v0.1.1` at commit
`2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (local `main` is 3 docs
commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed) and
published by GitHub Actions on 2026-12-28:
<https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1> (release id
`500278352`, name "rustypad 0.1.1", published 2026-12-28T02:55:24Z, author
`github-actions[bot]`, 4 assets all uploaded by `github-actions[bot]`):
`rustypad-0.1.1-x64.zip` (6,575,782 bytes, SHA-256
`dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`),
`rustypad-0.1.1-x64.zip.sha256` (89 bytes), `rustypad-256.png` (23,841 bytes)
and `release-metadata.json` (626 bytes, `origin: github-actions`). Public CI
run `52206337057` (push `main`, `2f5f727`) succeeded; release workflow run
`52209788540` (tag `v0.1.1`, `2f5f727`) succeeded (both `build` and `publish`
jobs). `Cargo.toml` = `Cargo.lock` root = Windows `VERSIONINFO` = **0.1.1**
(`0,1,1,0`); the `Cargo.lock` diff from `v0.1.0` is only the root `rustypad`
version line and third-party pins are unchanged; workflows are unchanged since
`v0.1.0`. Catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) ("rustypad in the
add-on list is 0.1.1") was merged by maintainer `gelenmedya` on
2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9), so the
RustyFiles add-on catalog now lists **0.1.1** as experimental (entry equal to
`dist\addons-entry.json`; maintainer comment 2026-12-28T15:09:04Z confirmed
reading the changes since 0.1.0 and that the ZIP matches its hash). Upstream
catalog tests with the updated entry passed earlier: 13/13 `addons_page`, 1/1
`who_made_an_addon` in a separate `fc23e843` clone with `dist/addons.patch`
applied. Public HTTPS install/Open/live look/Remove with the published 0.1.1
package and a real public 0.1.0 → 0.1.1 update remain unverified.

The changes below were developed on a local candidate based on commit
`50229b4` ("feat: use COM file dialogs and preserve file metadata on save") on
top of `d674dd6` plus the 0.1.1 review/release commits.

Independent review history: round 1 reviewed base commit `50229b4` and returned
**APPROVE WITH FIXES** (no BLOCKER/HIGH) — a MEDIUM retarget-to-missing-target
bug, a MEDIUM stale 0.1.0/0.2.0 version/docs item and LOW/NIT items; those
fixes are implemented in this release. Round 2 reviewed the full v0.1.1
candidate and returned **APPROVE WITH FIXES** (no BLOCKER/HIGH) — documentation/
wording findings plus an optional LOW fingerprint-consistency hardening. All
round 2 findings were addressed (documentation corrected; single-resolution
fingerprint hardening applied in `src/file_io.rs`) and the final delta
re-review was confirmed before the local commit. No broader approval verdict is
claimed.

### Changed — New application icon and RustyFiles title-bar file icon

- The application icon is now the dark document with an ember lightning bolt
  from the supplied `rustypad.svg` (`assets/icon.svg`); regenerated
  `assets/icon-64.png`, `icon-128.png`, `icon-256.png`, `assets/rustypad.ico`
  and `assets/windows/rustypad.ico`. `scripts/generate-icon.ps1` now renders
  the PNG/ICO frames from `assets/icon.svg` with Inkscape (path via
  `INKSCAPE_EXE` if not in a standard location).
- The title-bar brand mark now uses the official RustyFiles default file icon
  `file.svg` (`assets/icons/file.svg`, loaded as `icons/file.svg`) instead of
  the removed old `assets/icons/brand-mark.svg`; it follows the semantic accent
  colour in every theme.

### Changed — Refreshed 0.1.1 screenshots

- Replaced all nine tracked screenshots in `docs/screenshots/` with real
  0.1.1 captures: the hero (isolated RustyFiles Add-ons preview and
  rustypad sharing the same dark HyperGlass look), light/dark/Black themes with
  the same sample document, HyperGlass over an abstract colourful background,
  HyperGlass over a blurred RustyFiles window, the Russian Settings menu and
  About dialog, and the English unsaved prompt.
- Every screenshot shows made-up sample text inside the editor: the multilingual
  "Hello, World!" greeting list, emoji-prefixed code snippets, and original
  copyright-free ASCII cats. No real user documents or private text are shown.
- README captions now name 0.1.1; the note explains the sample text and that
  the hero add-on card is a local preview entry.

### Added — Modern COM file dialogs and the optional RustyFiles picker

- Open and Save As use the Windows COM `IFileOpenDialog`/`IFileSaveDialog`
  common item dialogs on a dedicated STA thread with owner HWND, localized
  title and filters, initial folder (via `SHCreateItemFromParsingName`, which
  rejects `\\?\` verbatim paths, so the prefix is stripped), suggested Save
  file name, standard overwrite prompt, single-file selection and
  `GetResult`/`GetDisplayName(SIGDN_FILESYSPATH)` with `CoTaskMemFree`.
  `Cargo.toml` enables `Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`,
  `Win32_Security` and `Win32_Security_Authorization` (the last two are also
  used by the DACL test) and removes `Win32_UI_Controls_Dialogs`; `windows`
  stays 0.62.2, third-party `Cargo.lock` pins are unchanged and no crates were
  added.
- RustyFiles' optional per-user COM hook intercepts these dialogs, so its own
  Open/Save picker appears when the user enabled "rustyfiles in Open / Save
  dialogs" and the modern standard Windows dialog appears otherwise. This
  integration is **not a documented add-on API**. Hook bypass checks
  `RUSTYFILES_WINDOWS_DIALOG` (truthy) and `RUSTYFILES_DIALOG_OFF` (any value)
  go straight to the standard Windows dialog; the hook DLL falls back to the
  real Windows dialog if its `--pick` helper fails or times out
  (source-verified, not live-injected).
- **Environment variables are not modified.** An earlier draft cleared
  inherited `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` at startup (copied from a RustyNotes test
  workaround). Source review showed a normal RustyFiles launch does not set
  those variables for add-on children, and clearing them made the picker escape
  from legitimate environment-isolated instances into the default profile. The
  clearing was removed; rustypad leaves its environment untouched, including
  `RUSTYFILES_LOOK`, so the picker stays in the launching instance/config
  group. In an isolated config group with no running RustyFiles instance the
  picker starts as a separate picker-only RustyFiles process using that
  isolated config (documented, verified live).
- **Dialog failures are reported.** `pick_open_file`/`pick_save_file` return
  `Result<Option<PathBuf>, FileDialogError>`; Cancel is `Ok(None)`. COM
  initialization, thread start, `CoCreateInstance`, configuration, non-cancel
  `Show`, `GetResult` or `GetDisplayName` failures return `FileDialogError` and
  the app shows a localized modal error (`FileDialogErrorTitle`/
  `FileDialogErrorMessage`, English and Russian) instead of silently doing
  nothing. A `ComGuard` balances `CoUninitialize`; new `unsafe` call sites have
  `// SAFETY:` comments; non-Windows returns `Ok(None)`.

### Fixed — Save through symbolic links and preserve file metadata

- `file_io::write_text_file` resolves symbolic links and directory junctions
  (`resolve_target`: canonicalizes the parent folder so intermediate
  links/junctions are followed, then follows the leaf symlink chain up to 64
  hops, absolute and relative targets; root-relative targets joined like
  Windows) and updates the resolved target in place; the link itself is never
  replaced or deleted. New/absent targets still use a sibling temp file and
  rename (also on non-Windows). Existing Windows targets are replaced with
  `ReplaceFileW(resolved, temp, null, 0, null, null)` after closing the temp
  handle, with the temp created in the target folder (same-volume requirement
  met). Flags stay 0 (no `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*` flags).
  Creation time, DACL, alternate data streams, hidden and system attributes are
  preserved — asserted by the single local Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`, which checks
  hidden and system attributes in addition to DACL (SDDL via `icacls`/
  `GetNamedSecurityInfoW`), ADS and creation time. Hard links are broken by
  `ReplaceFileW`, so other hard-link names keep the old content (tested and
  documented). EFS/encryption/compression/owner/SACL preservation is **not**
  claimed or verified; EFS detection is still not implemented.
- External-change, read-only and directory checks run against the resolved
  target while the logical path stays in `document.path`, the window title,
  dialogs and error messages. `DiskFingerprint` gained `resolved_target` and
  `logical_target`; `SaveExpectation::Match` reports a retargeted link as
  `ConflictKind::Retargeted` even when content, length and mtime are identical.
  `resolve_target` captures `logical_path` in the same resolution pass; both
  fingerprint fields come from a single resolution (at load one `resolve_target`
  call; after save from the final `second` `ResolvedTarget`), with no
  independent second parent resolution. The retarget dialog has its own
  title/message and only `Cancel` + `Reload from Disk` (no overwrite; rustypad
  did not write to the new target).
- **0.1.1 review fixes (round 1):**
  - A link retargeted to a **missing** target (or to a directory, or a changed
    junction parent) is now reported as `ConflictKind::Retargeted` instead of
    `DeletedExternally`/`IsDirectory`, so "Save Again" can no longer create a
    file at an unexpected new target. `DiskFingerprint.logical_target` and
    `is_retargeted` distinguish a deleted file/link (`DeletedExternally`) from
    a retargeted link; regression tests cover retarget to missing, retarget to
    directory, deleted symlink and junction retarget.
  - Reading through a symbolic-link loop now formats `ReadFileError::SymlinkLoop`
    in English and Russian (previously only the save error had localized text).
  - A Save As retarget race for a **different chosen path** now shows the
    localized `save_as_retargeted_message` error instead of offering Reload,
    which would have loaded a foreign link target into the current document.
    A retarget of the document's own path still shows the retarget conflict
    with `Cancel` + `Reload from Disk`. The EN/RU strings and the pure
    `is_retargeted`/retarget logic are unit/integration tested; the app branch
    (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
    actual race was not injected live, and the Save As retarget race itself is
    not automated.
  - `same_file_path` doc matches the implementation: existing paths are
    compared by exact canonical final path (on-disk case and long name instead
    of an 8.3 alias; distinct files in case-sensitive folders stay distinct),
    differing existence means different, and an ASCII-case-insensitive lexical
    fallback applies only when both paths are missing or cannot be
    canonicalized.
- **0.1.1 review fixes (round 2):** documentation/wording corrections (review
  history, public-path hygiene, single preservation test wording, coverage
  math, manual retarget steps, committed-state wording, typos) and the optional
  LOW fingerprint-consistency hardening: `resolve_target` records `logical_path`
  in the same pass so `DiskFingerprint.resolved_target` and `logical_target`
  always come from one resolution (load: one `resolve_target` call; save: the
  final `second` `ResolvedTarget`), eliminating an independent second parent
  resolution. Existing limits (link swap between final check and replace,
  external content change before replace, absent-target rename race, temp
  inherited ACL) are unchanged.
- Dangling leaf links are kept: saving through one (`Absent` /
  `ConfirmedOverwrite`) creates the target when its folder exists; `Match`
  with a missing target is `Conflict(DeletedExternally)` unless the link itself
  was retargeted; a missing target folder is `ParentMissing`; link cycles
  return `SaveError::SymlinkLoop`; a read-only target behind a link returns
  `SaveError::ReadOnly` with the logical link path. Resolution is repeated
  just before the replace; if the resolved target changes in between, the save
  returns `Retargeted` and removes the temp file.
- `ReplaceFileW` error mapping: Win32 2 → `Conflict(DeletedExternally)` (not
  `ParentMissing`), 5/32/33 → `PermissionDenied`, 1175 → `ReplaceRemoveFailed`,
  1176 → `ReplaceMoveFailed`, 1177 → `ReplaceIncomplete`, other errors → `Io`.
  Errors 1175/1176/1177 keep the temporary file (`keeps_temporary_file`) and
  have explicit English/Russian messages stating the possible states honestly
  (1175 both names kept; 1176 temp holds the new text and the original may be
  missing or old because no backup name was requested; 1177 the old file was
  renamed to an unknown name in the same folder and the temp holds the new
  text). The `Replace*` errors store and display the temp path without the
  Windows `\\?\` / `\\?\UNC\` verbatim prefix (`display_path`) and the wording
  says "temporary file" / "во временном файле". Other failures still remove
  the temp file.
- New English/Russian strings: `ReadFileError::SymlinkLoop` read message,
  `save_as_retargeted_message`, `FileDialogErrorTitle` and
  `FileDialogErrorMessage` (in addition to the earlier retargeted conflict and
  `Replace*` save messages).
- **Known limits (best-effort, not overclaimed):** resolution is repeated
  before the replace, but a link swap between the final re-check and
  `ReplaceFileW`/rename cannot be closed without handle-relative NT APIs; an
  external content change between the second hash check and `ReplaceFileW` is
  best-effort; the absent-target rename can overwrite a file that appeared
  concurrently; the temp file inherits the folder ACL, so a kept 1175–1177
  temp can be broader than a restrictive target DACL.

### Fixed — Post-release script fixes and catalog entry replacement

- The post-tag script fixes that were not in the 0.1.0 archive are included in
  this repository state: `0635357` made `scripts/prepare-addon-entry.ps1`
  CRLF-safe for Windows PowerShell 5.1 with Git `core.autocrlf=true` and
  strengthened ZIP verification (exactly the four root names, `rustypad.exe`
  MZ header); `073a5c4` fixed single-backslash paths in the generated
  `description`/`usage`.
- `scripts/prepare-addon-entry.ps1` was rewritten for the 0.1.1 catalog
  update: it fetches the latest upstream `addons.json`, finds exactly one
  `rustypad` entry, and replaces it **in place** (never appends a duplicate),
  updating only `version`, `files.x64.url`/`sha256`/`size`, and — when the
  release uses the same repository layout — the release `icon` URL and
  version-tag `screenshots` URLs. Unrelated entries, formatting, key order and
  other fields (`author`, `by`, `experimental`, `source`, `summary`,
  `description`, `usage`, `locales`, extra fields) are preserved. It validates
  parsed semantics and byte identity outside the entry, writes
  `dist\addons-entry.json` (exact updated entry slice), `dist\addons.json.new`
  and `dist\addons.patch`, checks that patch lines stay inside the entry and
  that `git apply --check`/`git apply` produce byte-identical output, and fails
  on a missing or duplicate entry or an unchanged catalog. All public release
  provenance checks remain. The optional `-UpstreamAddonsPath` exists only for
  offline patch-generation verification; release provenance still requires the
  public GitHub release.
- Offline verification of the rewrite used temporary mock release values
  against the audit's upstream `addons.json`: **93 PASS / 0 FAIL** across 7
  scenarios under Windows PowerShell 5.1 and PowerShell 7.7.1 (valid in-place
  update with count/index/other entries/byte identity/patch apply; missing
  entry fails; duplicate fails; extra fields/locale/arm64 preserved; already up
  to date fails; malformed JSON fails; temp artifacts cleaned; no fake data
  left in `dist`). **Real run (2026-12-28):** the first real run against the
  public `v0.1.1` release failed because the script's patch-apply verification
  ran `git apply` inside the project worktree and silently skipped the patch;
  the script was fixed (`+26/-4`: the temporary verify directory is
  `git init`-ed, a non-zero exit fails, and `Skipped patch` is rejected; no
  offline test harness exists in the repository). The live run then exited 0
  against the real `v0.1.1` release and verified release author/uploaders,
  metadata, downloaded ZIP size/SHA-256/root files/MZ/icon, replacing the
  existing `rustypad` entry in place: `dist\addons-entry.json` (2,498 bytes,
  SHA-256 `A41A8FBE459C2D5111C1758A49A593F5237AF3ECC7D96DB212D94A722C50F3AB`),
  `dist\addons.json.new` and identical `dist\addons.json` (91,383 bytes,
  SHA-256 `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`;
  25 entries, `rustypad` index 23, only entry 23 differs) and
  `dist\addons.patch` (3,457 bytes, SHA-256
  `6EDC110DFA40E7BE6B7A3C2FEADE390D8CA04104007D7564D50FFC800894F47D`, 42 lines,
  hunks `@@ -793,7 +793,7 @@` and `@@ -801,20 +801,20 @@`). Updated entry:
  version `0.1.1`, x64 URL
  `https://github.com/thebefast6239/rustypad/releases/download/v0.1.1/rustypad-0.1.1-x64.zip`,
  SHA-256 `dafd1863...0a1c6e`, size `6575782`, icon `.../v0.1.1/rustypad-256.png`,
  4 screenshots raw `v0.1.1`; `summary`/`description`/`usage` and other fields
  preserved. `dist\PR_TITLE.txt` contains `rustypad in the add-on list is 0.1.1`.
  Note: the local Git has `core.autocrlf=true`, so use the full
  `dist\addons.json` or `git -c core.autocrlf=false apply` for the patch. These
  are gitignored local artifacts, not committed.

### Verified — 0.1.1 checks and public release (2026-12-28)

- Full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed locally (re-verified): fmt
  `--check`, check, clippy `-D warnings`, tests, debug and release builds,
  `cargo audit` 0.23.0 exit 0 (0 vulnerabilities, two allowed unmaintained
  transitive-crate warnings `paste 1.0.15` RUSTSEC-2024-0436 and
  `ttf-parser 0.25.1` RUSTSEC-2026-0192). `cargo test --locked` reports **138
  passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`;
  `cargo test -- --nocapture` still prints **11 `SKIP ... Windows error 1314`**
  lines for the 11 file-symlink bodies, so only 127 test bodies actually
  execute locally: dangling symlink, deleted symlink, symlink loop, retarget to
  directory, read-only target, retarget to missing, retarget existing,
  cross-folder symlink, relative symlink, Save As over symlink, symlink save.
  The 11 symlink bodies are **not verified locally**. The helper
  (`file_symlink_or_skip`) panics/fails instead of skipping when `CI` or
  `GITHUB_ACTIONS` is set; GitHub Actions sets those variables, so the
  successful `cargo test --locked` in the public CI and release `build` jobs
  means the 11 tests did not skip and ran there (inferred from the passing
  jobs; raw CI logs require GitHub sign-in). Junction retarget, hard-link and
  the single `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`, asserting
  hidden and system attributes plus DACL, ADS and creation time) ran and passed
  locally.
- **Public CI:** run `52206337057` (push `main`, `2f5f727`, attempt 1) success;
  job `161439591345` "Format, lint, test, build, audit (Windows x64)" success
  2026-12-28T02:01:15Z–02:13:06Z; its `Run tests` step (`cargo test --locked`)
  success 02:04:06–02:06:34Z. Non-blocking annotation: Node.js 20 deprecation
  warning for the pinned `actions/checkout` and `actions/cache` (forced to Node
  24; they still succeeded; do not re-pin).
- **Release workflow:** run `52209788540` (tag `v0.1.1`, `2f5f727`, attempt 1)
  success; `build` job `161450786533` "Test, package and create release bundle
  (read-only)" success 02:29:03–02:54:56Z (tests, audit, package, Cargo.lock
  check; artifact `rustypad-release-bundle`, 6,587,390 bytes, digest
  `sha256:10a02cf20fda015467f6503b0635176f585848af2e2f04a63db452b1279e4ec9`);
  `publish` job `161460841190` "Publish verified release bundle (contents:
  write only)" success 02:55:02–02:55:26Z. Release `v0.1.1` (id `500278352`)
  published 2026-12-28T02:55:24Z, draft false, prerelease false, author
  `github-actions[bot]`, 4 assets all uploaded by `github-actions[bot]`:
  - `rustypad-0.1.1-x64.zip` — 6,575,782 bytes, SHA-256
    `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`
  - `rustypad-0.1.1-x64.zip.sha256` — 89 bytes, digest
    `sha256:f9dd4f5db99016559b65fbedf22129acbf5d9323615dbfa3207880742b0b2b51`
  - `rustypad-256.png` — 23,841 bytes, digest
    `sha256:aa5542c408b17d4fd4d98f8b4f34b258ca31915812d3e132783550a4755ca9e4`
  - `release-metadata.json` — 626 bytes, digest
    `sha256:773fc9d2f38c90ac333e0c562eee7c39f6b6ecf4e1dc2fb96be71a4390b3168f`
- VirusTotal link supplied by the owner for the published ZIP:
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (the hash path matches the published ZIP SHA-256; agents cannot inspect the
  JS scan-results page, so no verdict beyond the owner-supplied link is
  claimed).
- `test-recovery-e2e.bat` passed 8/8 (`E2E_RECOVERY_OK`).
- `package.bat` local build re-ran PASS after the README/screenshot refresh:
  `dist\rustypad-0.1.1-x64.zip` **6,579,126 bytes**, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`
  (`origin: local-build`, `built_at` 2026-12-28T03:17:25Z; **local-only**, never
  catalog values; the earlier local candidate build 6,579,007 bytes
  `07595d81...f7f9967` is historical). `addon-check.bat` exits 0: Stage A PASS;
  Stages B/C show `[----]` because the public `release-metadata.json` is not
  copied into `dist\` (the generated 0.1.1 entry/patch exist in `dist\`).
- **Upstream catalog tests with the updated 0.1.1 entry/patch passed
  (2026-12-28):** in `.agent/upstream-rustyfiles` at `fc23e843` with
  `dist/addons.patch` applied via `git -c core.autocrlf=false apply` (working
  tree only `M addons.json`; 91,383 bytes, SHA-256
  `A8D7EE08...3A054`, byte-identical to `dist/addons.json.new`):
  `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0
  failed, 0 ignored** (2907 filtered out); `cargo test -p rf-app --lib
  who_made_an_addon --locked` exit 0 — **1 passed, 0 failed, 0 ignored** (2919
  filtered out); warnings pre-existing upstream only; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`. Generic
  catalog checks, not rustypad-specific URL/SHA assertions; the earlier 13/13
  and 1/1 results were for the 0.1.0 entry. Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged**
  2026-12-28T15:08:44Z by maintainer `gelenmedya` (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; base parent `713e7158` + head
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; merge changed only `addons.json`,
  +9/-9; 0 review comments, 0 review submissions, 1 issue comment). Its upstream
  PR CI run `52219521222` had failed overall only because the pre-existing
  `deny` job fails on other upstream PRs too (build/test jobs passed). The
  catalog now lists rustypad 0.1.1 (experimental).
- Fresh upstream audit 2026-12-28T03:09:52Z: upstream `main` unchanged at
  `fc23e84318373ce685a0fcde589f24454ef63ece` (0 commits since the earlier
  audit), `docs/addons.md`/`addons.json` unchanged (25 entries, rustypad 24th at
  index 23, `addons.json` then still listed 0.1.0), no mandatory adaptation.
- Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (2026-12-29T01:14:20+03:00, "Merge
  pull request #7237 from gad-ass: RustyTree joins the add-on list");
  `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`; the rustypad entry is
  exactly equal to `dist/addons-entry.json` (0.1.1, experimental true, by
  community, author thebefast6239, x64 URL/SHA-256 `dafd1863...0a1c6e`/size
  6575782, icon and 4 screenshots `v0.1.1`). `docs/addons.md` changed: now 171
  lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; one
  added rule: RustyFiles puts a Start-menu shortcut named after the entry's
  `name` (user can turn it off), so `name` must be a valid file name and
  add-ons must not create their own Start/HyperSearch shortcut. No impact on
  rustypad (`name` is `rustypad`; it creates no shortcut). Releases API was
  rate-limited (403) on this quick check; latest stable/prerelease were not
  re-queried on 2026-12-29 (previously `v1.3.4` / `v1.3.5-beta.3`).
- Live file-dialog checks in isolated `RUSTYPAD_CONFIG_DIR` (evidence in
  ignored `.agent/reports/live-dialog-*`): hook ON Open (EN/RU) and Save As
  (EN) in the running RustyFiles session with owner modality, Escape and
  re-enable; hook OFF via `RUSTYFILES_WINDOWS_DIALOG=1` (Open EN/RU, Save As
  EN) and `RUSTYFILES_DIALOG_OFF=1` (Open) showing the standard modern Windows
  `#32770` dialog; Save As new `copy.txt` and overwrite confirm prompt on
  `note.txt`; opening an existing file by selecting its row in the picker;
  Cancel keeping Untitled and restoring focus (typing worked without
  reactivation and created a recovery snapshot); Unicode + spaces folder and
  file names for Open, edit, Save As; recovery snapshot created while the Save
  As picker was open, kept after Escape, offered after kill and restored on
  Enter; isolated `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` group spawning a picker-only RustyFiles process
  with files only in the isolated config and normal sessions untouched.
  Source-verified but not live-simulated: RustyFiles hook available but its
  helper unavailable (the DLL falls back to the real Windows dialog; live
  simulation would require altering the user's hook/sidecar, so hook-off live
  variants stand in); a real COM failure dialog is covered by unit tests/code
  inspection, not injected live; the standard Windows dialog's Unicode/spaces
  path was not separately automated.
- Isolated RustyFiles stand (separate `dist\test-addon` copy and configs):
  public v0.1.0 install via the public HTTPS entry; Open and typed unsaved
  text with recovery snapshot; local update simulation 0.1.0 → 0.1.1 using the
  local 0.1.1 ZIP (installed.json 0.1.1, old folder removed, `settings.json`
  bytes and recovery snapshot preserved, new exe present); Open 0.1.1 with
  recovery offer and restore; Remove while 0.1.1 ran with unsaved text
  (process ended, add-on folder removed, settings/recovery preserved);
  standalone extracted 0.1.1 restore and Unicode/space file save; appearance
  following after update in the standard add-on layout (dark look sampled
  `27,27,27`, then edited to light and sampled `255,255,255` within ~1.3 s
  without `RUSTYFILES_LOOK`). **This is a local fixture/simulation, not a
  verified public update**; a real 0.1.0 → public 0.1.1 update remains
  owner/manual after release. The full owner-guided
  `test-addon-lifecycle.bat` was not run end to end; the automated stand
  covered the equivalent steps.
- Upstream audit 2026-12-28 (upstream-guardian): upstream `main`
  `fc23e84318373ce685a0fcde589f24454ef63ece` ("rustyfiles 1.3.5-beta.3"),
  15 commits since `b7be8850` with zero net `.rs` changes (translations,
  macOS Cyberduck drop fix, version bump, merge); latest stable `v1.3.4`,
  latest prerelease `v1.3.5-beta.3`; `docs/addons.md` unchanged since
  `52ab3c6c` (169 lines, SHA-256 `6A2FBFCA...F5616517`); `addons.json`
  byte-identical to baseline (91,383 bytes, SHA-256 `8B121961...E944C660`, 25
  entries, rustypad 24th, last `dockplay`); no add-on contract or `look.json`
  change and no mandatory adaptation. Full PR #7018 discussion confirmed:
  merged 2026-12-27T21:05:44Z (merge `c4f5c954`, formatting `471d0a4c`), three
  comments, no reviews, no follow-up after merge; maintainer feedback recorded
  above and in `docs/UPSTREAM_TRACKING.md`.

### Not implemented — RustyFiles default-editor/Settings integration

- RustyFiles' public add-on contract has no generic add-on settings page,
  actions or editor registration. `AddonInfo` fields are only `id`, `name`,
  `version`, `license`, `source`, `files`, `extension`, `experimental`, `by`,
  `author`, `icon`, `summary`, `description`, `usage`, `locales`, `screenshots`,
  `uninstall`; settings pages exist only for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`);
  `has_settings("rustypad")` is false and community add-ons get generic row
  actions only. There is no "RustyFiles → Add-ons → rustypad → Settings → Use
  rustypad as the default text editor" page in 0.1.1. The existing manual path
  is Settings → System → Tools → Text editor (F4) → Browse to
  `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe` for
  installed copies (the `current` junction is not created for portable or
  `RUSTYFILES_CONFIG_DIR` copies and versioned paths break after updates).
  RustyFiles launches that program with all selected files in one process and
  no `--theme`/`--lang`/`RUSTYFILES_LOOK`; rustypad accepts only one path, so
  multi-select F4 opens only the first file. The owner's current editor
  setting (Zed) is untouched. A proper settings toggle requires upstream
  RustyFiles changes (recorded in `docs/INTEGRATION.md` §3.2); no unofficial
  workaround and no maintainer contact/PR is part of 0.1.1.
- The planned 0.2.0 "Everyday comfort" features (tabs, find/replace, line
  numbers, recent files, font selection, drag and drop, larger files) are not
  implemented.

## [0.1.0] - 2026-12-27

First add-on-ready release, published as `v0.1.0` by GitHub Actions from the
clean-history public repository on 2026-12-27. It was accepted into RustyFiles'
add-on catalog as experimental later the same day (PR #7018; see "Catalog
listing accepted" below). The 0.1.1 changes above are not part of the 0.1.0
release or archive.

### Added — RustyFiles add-on integration

- Full `look.json` v1 support: `version`, `theme`, `theme_setting`, `language`,
  `accent`, `font`, `text_percent`, `material`, `glass` (`frost`, `tint`,
  `refraction`, `saturation`, `surface`), and all 16 semantic `colors` with
  `#RRGGBB` / `#RRGGBBAA`, alpha handling and composition over opaque grounds.
- Live `look.json` watcher (500 ms byte comparison, atomic-replacement safe):
  keeps the last valid look through missing, empty, corrupt, temporarily locked
  or future-version files; unchanged looks cause no repaint.
- Path resolution via `RUSTYFILES_LOOK` or two folders above the executable;
  standalone fallback to Windows theme and safe defaults.
- Appearance modes: Follow RustyFiles (default), explicit local theme override
  (System, Light, Dark, Black), and precedence: local override > look.json >
  CLI > system > defaults. Legacy 0.1.0 settings never block following.
- Light, Dark and opaque Black themes built from a shared semantic palette
  matching RustyFiles defaults; interface chrome colours all derive from it.
- Real window materials: Solid, Mica, Mica Alt, Acrylic via DWM system
  backdrops; HyperGlass via pinned `rf-glass` dependency from RustyFiles commit
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`; fallbacks Black→Solid, no system
  backdrops→Solid, glass failure→Acrylic/Solid; detach on material change/drop.
- Bundled one-line GPUI renderer patch (`vendor/gpui_renderer_d3d11`, Apache-2.0)
  so GPUI content uses the topmost DirectComposition target, allowing `rf-glass`
  to compose behind it (same change as RustyFiles `rf-gpui`).
- Interface font inherited from `look.json` (with installed-font fallback),
  separate monospace editor font, and `text_percent` scaling for 87/93/100/112/
  125% including dynamic measured menus and scaled dialogs/status bar.
- English and Russian localization for menus, settings, buttons, status bar,
  dialogs, warnings, file errors and native dialog labels; live language switch
  without restart or document loss; English fallback for other languages.
- CLI compatibility: `--theme system|light|dark|black`, `--lang <code|system>`,
  `--open <path>`, `--`, spaces/Unicode/Cyrillic/relative paths, unknown flags
  ignored quietly, safe handling of ambiguous unknown argument values.
- Settings moved to `%APPDATA%\rustypad\settings.json` with legacy
  `%APPDATA%\RustyPad\settings.json` read fallback and `RUSTYPAD_CONFIG_DIR`
  test override; no data inside the versioned add-on folder.
- Local recovery snapshots for unsaved text in `%LOCALAPPDATA%\rustypad\recovery`
  (atomic writes, 900 ms debounce, close-request flush, dead-process detection,
  restore into a new untitled modified document) protecting work if RustyFiles
  ends the process during Update/Remove.
- `uninstall` argument intentionally absent: rustypad creates no startup,
  registry, service, task, association or network changes outside its own
  settings/recovery folder.

### Added — packaging, CI, scripts and docs

- Catalog-shaped package: `dist\rustypad-0.1.0-x64.zip` with `rustypad.exe`,
  README, LICENSE, THIRD_PARTY_NOTICES at the ZIP root; SHA-256, exact size,
  256×256 icon copy and local `package-manifest.json` (`origin: local-build`);
  ZIP structure verified by `package.bat`.
- Tag-driven `.github/workflows/release.yml` (push tags `v*.*.*` only): validates
  tag/version/commit, runs fmt/check/clippy/tests/audit, builds/verifies package,
  verifies Cargo.lock unchanged, writes CI metadata (`origin: github-actions`)
  and attaches ZIP, checksum, icon and metadata via GitHub Actions; `main` pushes
  never publish.
- Owner scripts: `package.bat` (catalog ZIP), `test-addon.bat` (isolated copied
  RustyFiles with local manifest/config), `addon-check.bat` (readiness report),
  plus updated `setup.bat`, `run.bat`, `check.bat`, `build.bat`.
- `scripts/prepare-addon-entry.ps1`: verifies public CI release provenance
  (`github-actions[bot]` author/uploader, expected URLs), downloads and checks
  ZIP size/SHA-256/format/icon, writes final `dist\addons-entry.json` and
  minimal `dist\addons.patch` and `dist\addons.json.new`.
- Explicit templates `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` (placeholders only; no invented username,
  URL, hash or size).
- Real screenshots in `docs/screenshots/` for light, dark, black, HyperGlass,
  RustyFiles-glass, Russian settings/About, unsaved dialog.
- Documentation: rewritten README/AGENTS/OWNER_GUIDE/ARCHITECTURE/INTEGRATION/
  PROJECT_STATUS/ROADMAP/MANUAL_TESTING; new ADDON_COMPLIANCE.md,
  ADDON_SUBMISSION.md, RELEASE.md, FIRST_RELEASE.md (Russian).

### Verified locally at the 0.1.0 cut

- Automated: fmt, check, clippy `-D warnings`, all unit/integration tests,
  debug + release build, cargo audit.
- Real Windows 11 x64 UI captures: light/dark/Black, Mica, Mica Alt, Acrylic,
  HyperGlass over a colourful test window, Russian menu/About/unsaved dialogs,
  text sizes 87–125%, live look changes with unsaved text preserved.
- Real isolated RustyFiles 1.3.5-nightly test copy: install from local isolated
  manifest, Open from add-on card, live Light/Dark/Black/accent/text-size/
  material changes, HyperGlass live switch, Remove while rustypad had unsaved
  text (process ended, add-on folder deleted, settings/recovery preserved),
  recovery restore on standalone relaunch, simulated 0.1.0→0.1.1 local manifest
  update keeping user data.
- Later verified for the public 0.1.0 release: public GitHub repo/CI/tag
  release, official CI-built package/checksum metadata, final HTTPS catalog
  install, upstream `rf-app` addons_page test with final entry (see below).
  Remaining unverified: public release update, DPI 125/150, physical
  Cyrillic/IME, forced GPU/old-Windows fallback, full interactive lifecycle
  script and ARM64.

### Accepted — RustyFiles add-on catalog listing (2026-12-27)

- `rustypad` 0.1.0 was accepted into the RustyFiles add-on catalog: PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`),
  and upstream `addons.json` lists `rustypad` as a community add-on marked
  `experimental` (24th of 25 entries at verified `main` `b7be8850`, last
  `dockplay`). Maintainer commit `471d0a4c` reformatted only whitespace and
  apostrophe escaping of the entry; parsed JSON is identical to the generated
  entry. At listing time there had been no functional code changes after
  0.1.0.
- Recorded maintainer feedback at listing time (addressed by the 0.1.1 release
  above): resolve symbolic links and update the link target
  instead of replacing the link, use `ReplaceFileW` to preserve hand-set
  permissions/ACLs, and add regression tests. The next catalog update must
  change version, release URL, SHA-256 and size in the existing entry and
  include a new VirusTotal scan link in the PR.
- Recorded dialog research finding at listing time: RustyFiles' own Open/Save
  picker works through a per-user COM `IFileOpenDialog`/`IFileSaveDialog` hook;
  rustypad 0.1.0's legacy `comdlg32` dialogs were not intercepted, so the
  standard Windows dialog was shown. 0.1.1 switches to the COM
  dialogs (see above).

### Added — Autonomous engineering system (OpenCode Desktop)

- Project OpenCode V2 configuration (`opencode.jsonc`): default primary agent
  `orchestrator`, one-level subagent delegation (`experimental.subagent_depth: 1`),
  shared safety permissions and hard-deny publication/destructive-command
  policies.
- Ten engineering roles in `.opencode/agents/` (Engineering Lead orchestrator
  plus nine specialists: upstream guardian, researcher, architect, designer,
  engineer, QA, reviewer, release, docs), eight on-demand skills in
  `.opencode/skills/`, and eleven orchestrator commands in `.opencode/commands/`.
- Ignored local task state (`.agent/`) and documented Upstream-First/API
  verification/quality-gate/repair-loop policies in `AGENTS.md`,
  `docs/AGENT_SYSTEM.md`, `docs/UPSTREAM_TRACKING.md` and the Russian
  `OWNER_GUIDE.md` section "Работа с rustypad через OpenCode Desktop".
- Maximum-autonomy permissions: shared `read`, `shell` (including PowerShell),
  `external_directory`, `webfetch` and `websearch` are allow with no project
  `ask` rules; redundant role shell allowlists were removed, base `.env` read
  asks are overridden, read-only edit denies stay intact, and 35 hard-deny
  policies keep publication, remote mutation and destructive
  history/filesystem/system commands blocked without prompting.

### Fixed — Pre-release data-safety hardening (recovery)

- Removed folder-wide recovery deletion (`recovery::remove_all`); Restore and
  Discard now touch only the offered snapshot via identity-checked
  `remove_record_checked` (canonical `recovery-<pid>-<stamp>.json` name, matching
  JSON `pid`/`stamp`, version 1, exact record equality). Other live/dead
  instances, corrupt, future-version, mismatched, non-canonical and unrelated
  files are preserved. Multiple processes share the recovery folder safely.
- Restore now uses `handoff_restore`: the restored document's new snapshot is
  written and `sync_all`-flushed **before** the offered source is checked and
  removed. A forced kill immediately after Restore keeps the new snapshot; a
  source cleanup I/O error is surfaced and retried without losing the restore;
  a failed handoff write keeps the dialog open with an inline localized error
  (source/document untouched).
- Recovery timing now combines the 900 ms trailing debounce with a single 2 s
  maximum-interval watchdog during continuous typing (bounds loss after a pause
  to ~900 ms and during continuous typing to ≤~2 s on forced termination; no
  leading write on the first keystroke).
- `flush_recovery_sync` runs before every unsaved prompt (window close and
  menu New/Open/Exit), rewriting synced when dirty/failed or the recorded
  snapshot file is missing; successful writes update the recorded path only
  after success. Write/cleanup failures are tracked (previously silent) and
  shown in the status bar, in the unsaved prompt as an extra warning, and as
  inline errors in the recovery dialog. New English/Russian strings:
  `RecoveryStatusFailed`, `RecoveryCleanupFailed`, `RecoveryRestoreFailed`,
  `RecoveryDiscardFailed`, `RecoveryCloseWarning`; `unsaved_message(lang,
  recovery_failed)`.
- Startup now salvages stale temp files from dead processes
  (`cleanup_stale_temps`): a complete valid non-empty dead-owner
  `recovery-<pid>-<stamp>.json.tmp` is promoted when no final snapshot exists or
  the existing final is older; a redundant older temp beside a valid final is
  removed; partial/corrupt/empty/future/mismatched temps and corrupt/future/
  mismatched finals stay untouched; failures are counted and shown as a status
  warning until the next start.
- Discard removes only the offered record (I/O error keeps the dialog open with
  an inline error); Not Now/Escape keeps the snapshot. One dead snapshot is
  offered per start; siblings stay for later starts.

### Added — Pre-release tests and verification scripts

- `tests/recovery.rs` (16 integration tests) with real child processes:
  process liveness, ordering, multi-instance offer/exclusion, Discard/Handoff
  isolation byte-for-byte, forced kill right after Restore, missing/blocked
  source cleanup, empty/collision rejection, retry after blocked handoff write,
  Windows sharing-violation failure counts, corrupt/truncated/future/mismatched/
  non-canonical preservation, stale-temp matrix, sequential handoffs, and an
  isolated add-on Remove/Update filesystem simulation. Total test suite at
  0.1.0: **115 tests** (75 unit + 18 `file_io` + 16 `recovery` + 6 `startup`).
- `scripts/test-recovery-e2e.ps1` / `test-recovery-e2e.bat`: automated
  real-process check using Win32 `PostMessageW` window messages in an isolated
  `%TEMP%` config (continuous typing → snapshot, forced kill keeps snapshot,
  Restore handoff before source removal, kill after Restore safe, second
  restore works). Not part of `check.bat`/CI; requires an interactive desktop;
  prints `E2E_RECOVERY_OK`.
- `scripts/test-addon-lifecycle.ps1` / `test-addon-lifecycle.bat`:
  owner-guided semi-automated isolated RustyFiles lifecycle verifier under
  `dist\test-addon` only (Install → Open → Remove with unsaved text → optional
  standalone Restore → local Update simulation 0.1.0→0.1.1), writing
  `lifecycle-report.json` (`origin: local-simulation`). Local simulation only;
  not the public HTTPS release test.

### Fixed — Pre-release CI, release workflow and tooling hardening

- Fixed the previous `.github/workflows/release.yml`, which was invalid YAML
  (a here-string terminator at column 0 inside a `run: |` block).
- Split the release workflow into two least-privilege jobs: `build` (read-only,
  `actions/checkout` with `persist-credentials: false`) validates tag/version/
  commit, requires the tagged commit to be on `main` (compare API `ahead`/
  `identical`) and the remote tag to resolve to `GITHUB_SHA`, verifies
  `Cargo.lock` tracked/unchanged, runs checks/audit/package and uploads a
  5-file `rustypad-release-bundle` artifact; `publish` (only
  `contents: write`, no checkout) verifies the downloaded bundle locally
  without a token, creates and verifies a draft, publishes and re-verifies the
  four assets as `github-actions[bot]`. Publishing is idempotent for a matching
  published release and fail-closed on mismatches/foreign authors/prereleases;
  `gh` commands use `--repo`; no `${{ github.ref_name }}` interpolation into run
  scripts.
- Vetted and pinned four official GitHub actions (checked 2026-12-27 against
  the GitHub API and `action.yml`): `actions/checkout` v4.2.2, `actions/cache`
  v4.2.3, `actions/upload-artifact` v7.0.2, `actions/download-artifact` v8.0.2.
  No third-party actions or repository secrets.
- Pinned `cargo-audit` 0.23.0 in CI (`ci.yml`, `release.yml`), `scripts/setup.ps1`
  and `scripts/check.ps1` (via `scripts/common.ps1`), checking the direct
  `cargo-audit.exe --version` (`cargo-audit 0.23.0`); cache keys end in
  `audit-0.23.0`. `ci.yml` checkout also disables persisted credentials.
- Local package rebuilt after the hardening changes; output stays
  `origin: local-build` and is never catalog provenance.
- Fixed the first real GitHub Actions run finding in the release `publish` job:
  draft-asset verification no longer requires the final public tag download URLs
  (draft assets use draft/untagged URLs); public URLs are verified only after
  publishing. The publish step now emits `::error title=Release publish
  failed::...` with the exact error message. Confirmed live on the clean-history
  runs: CI `52125419364` success and Release `52125424062` (tag `v0.1.0`) both
  `build` and `publish` jobs success, publishing release `v0.1.0` with 4 assets
  uploaded by `github-actions[bot]` (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`).
- Fixed `scripts/prepare-addon-entry.ps1` for Windows PowerShell 5.1 with Git
  `core.autocrlf=true` (post-tag commit `0635357`, not in the 0.1.0 archive):
  passes `git -c core.autocrlf=false`, relaxes EAP around native git calls and
  checks `$LASTEXITCODE` explicitly; ZIP verification requires exactly the four
  expected root names and the `rustypad.exe` MZ signature. `073a5c4` (post-tag,
  not in the 0.1.0 archive) fixed cosmetic escaping in the generated catalog
  entry's `description`/`usage` paths (single backslashes in parsed values, raw
  JSON normal `\\` escapes).
- Final 0.1.0 catalog entry/patch regenerated from the public `v0.1.0` release
  by the fixed script (plain invocation exit 0, deterministic artifacts in
  gitignored `dist\`, not committed): `dist\addons-entry.json` (2,699 B, SHA-256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`; pins ZIP
  URL, SHA-256 `d1d6...0bd`, size 6,528,740), `dist\addons.patch` (3,165 B,
  SHA-256 `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`;
  38 lines, hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed;
  appends `rustypad` after `rusty-rdc`) and `dist\addons.json.new` (90,073 B,
  SHA-256 `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`;
  24 entries: 23 upstream unchanged + `rustypad`; applies cleanly and
  byte-identical at upstream `f93bce69` and `c34d2e7c`, where upstream
  `addons.json` is 23 entries / 87,291 B / SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`).
  `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` remain only as historical placeholders
  (kept because `addon-check.ps1` requires the files; not submittable). These
  0.1.0 artifacts are stale for 0.1.1 and must not be reused.

### Verified — Public 0.1.0 release, catalog and upstream checks

- Clean-history public repository `thebefast6239/rustypad` (`main` = 3 commits,
  `31ceda6` at release, tag `v0.1.0`): fresh-clone/API audit shows only refs
  `main` + `v0.1.0`, 132 paths, no owner guides or private/tooling files in
  history. CI run `52125419364` and Release run `52125424062` both succeeded;
  release `v0.1.0` published 2026-12-27T15:06:22Z by `github-actions[bot]` with
  4 assets (ZIP, `.sha256`, `rustypad-256.png`, `release-metadata.json`); ZIP
  contains exactly the 4 expected root files (installed exe SHA-256
  `912e37ac...f6b59`).
- Public HTTPS verification in an isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2`: install from the add-on card with SHA-256
  check, Open, live look dark/mica → light/solid → dark/mica preserving unsaved
  text, Remove with unsaved text (window gone ~5 s, recovery snapshot
  preserved), standalone Restore restoring exact text via handoff. Update
  remains untested via a public release (local same-bytes 0.1.0→0.1.1
  simulation only at 0.1.0).
- Upstream catalog tests with the FINAL regenerated entry in temp shallow
  clones of `gelenmedya/rustyfiles`: at
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`, `cargo test -p rf-app --lib
  addons_page --locked` **13 passed, 0 failed, 0 ignored** at both (2889
  filtered out at `f93bce69`, compile 10m45s; 2892 at `c34d2e7c`);
  `who_made_an_addon` 1 passed at both; only pre-existing upstream warnings.
  Earlier at `fc08c41` with the previous wording revision: 13/13 (2879
  filtered out; historical).
- Fresh upstream audit at `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27 ~15:40 UTC; 21 entries, last `obriva`): `docs/addons.md` gained
  an optional `locales` map (unused by the English 0.1.0 entry), contract
  unchanged, no mandatory adaptation; `rf-glass` pin kept at `d8a815d`. Upstream
  `main` advanced later the same day to `f93bce69`, then `c34d2e7c` (10 changed
  non-catalog `rf-*` files; `addons.json` unchanged between them, 23 entries,
  last `rusty-rdc`), then `b7be8850` (25 entries, rustypad 24th, last
  `dockplay`). Controls at `073a5c4`: fmt/clippy/tests (115 passed) exit 0,
  script PS 5.1 + pwsh 7.7.1 AST parse OK (18,472 B, UTF-8 BOM, 311 CRLF),
  `git diff --check` clean; reviewer delta review APPROVE.
- Post-release commits after tag `v0.1.0` (`0635357`, `073a5c4`, `2f50c1d`,
  `d674dd6`, `50229b4` and the 0.1.1 review/release commits) are **not** in the
  published 0.1.0 archive; they are included in the published 0.1.1 release
  (`v0.1.1` = `2f5f727`).

### Changed — Public repository hygiene

- Owner-only Russian guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
  `docs/MANUAL_TESTING.md`) are listed in `.gitignore` and kept outside the
  public repository. Public docs, `scripts/addon-check.ps1` required-file
  checks and script messages no longer link to or require them.
- The public `main` history is a clean snapshot without owner guides; the old
  local history is preserved only in the private local branch `local-history`
  (never pushed).

Editor extras (tabs, find/replace, line numbers) were frozen until the 0.1.0
add-on was accepted/listed in RustyFiles' catalog; the listing was accepted on
2026-12-27. The next planned feature milestone is 0.2.0 "Everyday comfort"
(tabs, find/replace, line numbers, recent files, font selection, drag and drop,
larger files) — planned only, not implemented. The 0.1.1 release
("Fixes and integration") was published on 2026-12-28 as tag `v0.1.1`
(`2f5f727`); catalog PR #7111 was merged on 2026-12-28T15:08:44Z and the
catalog now lists 0.1.1 (see above; public post-merge release verification
still pending).
