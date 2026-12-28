# Roadmap

**Unreleased integration work:** validate the [F4 and Settings host patch](../integration/)
with upstream, coordinate removal compatibility before changing the catalog,
and verify opt-in Windows `.txt` selection and cleanup on a disposable profile.
Published 0.1.1 remains unchanged.

rustypad grows in small, stable steps. Each milestone ships only after the
previous one is tested and stable. No dates are promised. The 0.1.0 add-on was
accepted into the RustyFiles add-on catalog on 2026-12-27 (listed as
`experimental`). **0.1.1 — Fixes and integration** was released on 2026-12-28
as tag `v0.1.1` = `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (public
CI run `52206337057` success; release workflow run `52209788540` both jobs
success; release id `500278352`, 4 assets by `github-actions[bot]`, ZIP
6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`): it fixes the maintainer's
save-safety request and the dialog gap. Catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged** by
maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9), so the
RustyFiles catalog now lists **0.1.1** (experimental); the pre-merge PR CI run
`52219521222` was red only from the pre-existing upstream `deny` job on other
PRs (build/test jobs passed). Fresh upstream check 2026-12-29: `main` =
`fecd741a94603deda796feb9a04ae74f13cfcd16`, `addons.json` 107,547 bytes, 29
entries, `rustypad` index 23 (last `rustytree`), entry equal to
`dist/addons-entry.json`; `docs/addons.md` gained a Start-menu shortcut rule
(no impact on rustypad); releases API rate-limited (403), stable/prerelease not
re-queried. The planned 0.2.0 "Everyday comfort" feature work is still future
and not implemented.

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

## 0.1.1 — Fixes and integration (released 2026-12-28 as `v0.1.1`; catalog update pending)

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

## 0.2.0 — Everyday comfort (planned only; not implemented)

- Tabs for several documents in one window (with per-tab modified state).
- Find and replace (case sensitivity and whole-word options).
- Optional line numbers.
- Recent files list.
- Font size and monospace font selection in Settings (separate from inherited
  UI font/text scale).
- Drag and drop files onto the window.
- Larger file handling (streaming/chunked view or safely raised limit with tests).

None of these are implemented in 0.1.1. The optional catalog `locales` map is
also not used yet.

## 0.3.0 — More encodings and recovery (planned)

- Explicit support for UTF-16 LE/BE and common legacy encodings with clear
  "save as UTF-8 / keep original encoding" choice; never silent conversion.
- Session restore (reopen last documents and cursor positions).
- Recovery snapshot management UI (list/expiry) on top of 0.1.0 snapshots.
- Find next/previous improvements and replace-all confirmation.

## Later

- Optional syntax highlighting and Markdown preview if lightweight and still
  simple; accessibility review; automated UI tests.
- ARM64 Windows build only if cross-compilation, rf-glass/GPUI build and real
  hardware testing are confirmed; no unverified ARM64 catalog package.
- macOS and Linux ports with their native menus, dialogs, materials/fallbacks.
- Default-editor integration only if RustyFiles adds an upstream add-on
  settings/editor capability (see `docs/INTEGRATION.md`; proposal separate from
  rustypad releases).

## Out of scope

- Plugin runtime inside rustypad, LSP, terminal, IDE features.
- Accounts, cloud sync, telemetry, ads, self-updaters, or mandatory network.
- Registry/autostart/file-association changes by the app itself.
