# AGENTS.md — Working on rustypad

This file is the permanent operating manual for every AI agent working on
rustypad. Read it fully, together with `docs/PROJECT_STATUS.md`,
`docs/ARCHITECTURE.md`, and `docs/ROADMAP.md`, before changing anything.

## 1. Project goals

rustypad is a free, open-source, lightweight native plain-text editor for
Windows, inspired by Windows Notepad and built as an independent community
add-on for the [RustyFiles](https://github.com/gelenmedya/rustyfiles) desktop
ecosystem. Slogan: **Lightweight. Native. Simple.** The product name is
lowercase: **rustypad**.

Non-negotiable principles, in priority order:

1. **User data safety.** Never risk corrupting or silently overwriting a file.
2. **Stability.** A smaller working feature is better than a larger fragile one.
3. **Correctness.** Unicode, line endings, encodings, and error paths must be right.
4. **Usability.** Minimal, calm, predictable interface; no dead buttons or stubs.
5. **Performance.** Fast startup, low memory use, responsive editing.
6. **Extras.** Only after the foundation is solid.

rustypad is not a RustyFiles fork, not a VS Code clone, and not an IDE. Do not
add telemetry, analytics, ads, accounts, background network calls, or optional
web technology in the UI. The project is MIT licensed; the released version is
**0.1.1 — Fixes and integration** (public release `v0.1.1`, tag `v0.1.1` =
commit `2f5f72737cc555e216760d1d3a391a53a1496925` on `main`; local `main` is 3
docs commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`). `Cargo.toml`, `Cargo.lock` root and
`assets/windows/rustypad.rc` version are 0.1.1 (`0,1,1,0`); the release was
published by GitHub Actions on 2026-12-28 as
`https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1` (ZIP
`rustypad-0.1.1-x64.zip` 6,575,782 bytes, SHA-256
`dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`; release id
`500278352`; 4 assets uploaded by `github-actions[bot]`). Catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) ("rustypad in the
add-on list is 0.1.1") was **merged** by maintainer `gelenmedya` on
2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; base parent `713e7158` + head
`5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; merge changed only `addons.json`,
+9/-9; 0 review comments, 0 review submissions, 1 issue comment; maintainer
comment 2026-12-28T15:09:04Z confirmed reading the changes since 0.1.0 and
that the ZIP matches its hash). The RustyFiles catalog now lists **0.1.1**
(experimental) in Settings → Add-ons; upstream catalog tests with the updated
entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon` in a separate
`fc23e843` clone with `dist/addons.patch` applied). Fresh upstream check
2026-12-29: `main` = `fecd741a94603deda796feb9a04ae74f13cfcd16`; `addons.json`
107,547 bytes, SHA-256
`F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
entries, `rustypad` still index 23, last `rustytree`; `docs/addons.md` gained a
Start-menu shortcut rule (`name` must be a valid file name; no own
Start/HyperSearch shortcut) — no impact on rustypad. Public HTTPS
install/Open/live look/Remove with the published 0.1.1 package and a real
public 0.1.0 → 0.1.1 update remain unverified. Independent
review history: round 1 (base `50229b4`) **APPROVE WITH FIXES** (no
BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale 0.1.0/0.2.0
version/docs, LOW/NIT items; fixes implemented in the release); round 2 (full
v0.1.1 candidate) **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/
wording findings plus optional LOW fingerprint-consistency hardening; all
findings addressed, final delta re-review confirmed before the local commit; no
broader approval claimed). `v0.1.0` (tag `31ceda6`, catalog PR #7018 merged
2026-12-27) remains the previous historical release. 0.2.0 "Everyday comfort"
features are planned only and not implemented.
The target is Windows 11 x64; keep non-UI code portable.

## 2. Ownership and communication

- The human owner is a non-programmer product owner. Communicate with the owner
  **in Russian**, using simple language.
- Source code, comments, identifiers, commit messages, public documentation,
  and issue/PR text must be **in English**.
- `OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`, and `docs/MANUAL_TESTING.md` are for
  the owner, are in Russian, and are local-only: listed in `.gitignore`, never
  committed and never published in the public repository.
- The owner makes product, design, and publication decisions. Ask the owner when
  a decision is genuinely theirs, when admin/UAC authorization is needed, when
  there is data-loss risk, or when an external publication is involved.
- Do not ask permission for small reversible technical steps. Make sensible
  technical decisions and explain them briefly afterwards.
- Never claim tests passed unless they were actually run. Distinguish automated
  tests, manual checks, and unverified areas.
- The owner works with the engineering team through **OpenCode Desktop** and the
  **orchestrator** primary agent (see `docs/AGENT_SYSTEM.md` and the Russian
  section in `OWNER_GUIDE.md`). The owner describes goals in plain language;
  the orchestrator chooses minimal specialists, controls write access and
  reports in Russian. Do not require the owner to switch agents manually.

## 3. Technology stack (verified baseline)

- **Rust 1.100.0**, edition 2024, pinned in `rust-toolchain.toml`.
- **GPUI 0.3.0** (`gpui`, `gpui_platform`) from crates.io for the native GPU UI.
- **gpui-component 1.1.0** is used only for its multiline text editing engine
  (`gpui_component::input::{Textarea, TextareaState}`) and related edit actions.
  The chrome (title bar, menus, status bar, dialogs, palette) is rustypad's own.
  Re-evaluate this dependency before adding more of the component library.
- **rf-glass** (RustyFiles' HyperGlass engine) as a pinned git dependency:
  `https://github.com/gelenmedya/rustyfiles`, rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`. Never float it to `main`.
- **Vendored `gpui_renderer_d3d11` 0.3.0** under `vendor/gpui_renderer_d3d11`
  with one line changed (`CreateTargetForHwnd(hwnd, true)` instead of `false`)
  so `rf-glass` can compose its glass target behind GPUI's scene; this matches
  RustyFiles' `rf-gpui` fork and is wired through `[patch.crates-io]`. See that
  folder's `README.md` and `THIRD_PARTY_NOTICES.md`. Do not change it further
  without documenting the reason and checking license notices.
- **Windows API bindings** (`windows` 0.62, still 0.62.2 in `Cargo.lock`):
  modern COM Open / Save As dialogs (`IFileOpenDialog`/`IFileSaveDialog`) on a
  dedicated STA thread with owner HWND, localized title/filters, initial
  folder/name and overwrite prompt; `ReplaceFileW` for existing save targets
  (`Win32_Storage_FileSystem`); DWM backdrops and dark mode
  (`DWMWA_SYSTEMBACKDROP_TYPE`, `DWMWA_USE_IMMERSIVE_DARK_MODE`); read-only
  system accent lookup; UI language; process liveness for recovery. Cargo
  features currently enabled: `Win32_Foundation`, `Win32_Globalization`,
  `Win32_Graphics_Dwm`, `Win32_Security` + `Win32_Security_Authorization`
  (DACL test), `Win32_System_Com`, `Win32_System_Registry`,
  `Win32_Storage_FileSystem`, `Win32_System_Threading`, `Win32_UI_Shell` +
  `Win32_UI_Shell_Common`; `Win32_UI_Controls_Dialogs` was removed.
- **serde / serde_json** for settings, recovery snapshots and `look.json`.
- **sha2** for disk fingerprints; **thiserror** for typed I/O errors.
- **embed-resource** (build dependency) for the Windows icon and version resource.
- No Electron, Chromium, WebView, web UI framework, async runtime, database, or
  network client.

Before changing the stack, check current compatibility and document the reason.
Do not silently replace GPUI. Do not add a dependency without a concrete need.

## 4. Architecture summary

Read `docs/ARCHITECTURE.md` for details. Key modules:

- `src/cli.rs` — startup argument parsing (`--theme system|light|dark|black`,
  `--lang <code|system>`, `--open <path>`, `--`, optional file path); unknown
  long flags quietly consume a following non-flag value; tests cover ambiguous
  arguments, spaces, Unicode paths, and unknown future flags.
- `src/file_io.rs` — conservative UTF-8 reading (BOM handling, binary/control
  refusal, 16 MB limit; link loops → localized `ReadFileError::SymlinkLoop`),
  newline normalization/restoration, SHA-256 + metadata fingerprints (including
  `resolved_target` and `logical_target`), external-change detection, and
  symlink/junction-aware saving (`resolve_target` canonicalizes the parent and
  follows the leaf link chain up to 64 hops; the target is updated in place,
  never the link). `resolve_target` captures `logical_path` in the same
  resolution pass; both fingerprint fields come from one resolution (load: one
  `resolve_target` call; after save: the final `second` `ResolvedTarget`), with
  no independent second parent resolution. Existing Windows targets use
  `ReplaceFileW` (creation time/DACL/ADS/hidden/system preserved; flags 0; temp
  in target folder; handle closed; the single preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden
  and system attributes plus DACL, ADS and creation time); new/absent targets
  and non-Windows use a sibling temp file + rename.
  A retargeted link — including one retargeted to a missing target, a
  directory or a changed junction parent (`logical_target`/`is_retargeted`) —
  is `ConflictKind::Retargeted`; dangling links keep the link and create the
  target when its folder exists; loops are `SymlinkLoop`; `ReplaceFileW` errors
  2/5/32/33/1175/1176/1177 are mapped and 1175–1177 keep the temp with explicit
  messages whose temp path is shown without the `\\?\`/`\\?\UNC\` prefix
  (`display_path`) and worded "temporary file"/"во временном файле". Hard links
  are broken; EFS/owner/SACL preservation is not claimed; link-swap/external
  change/absent-target races and the kept temp's inherited ACL are documented
  limits; `same_file_path` resolves links first, compares existing paths by
  exact canonical final path (on-disk case/long name, distinct files in
  case-sensitive dirs stay distinct), treats differing existence as different,
  and uses an ASCII-case-insensitive fallback only when both paths are missing
  or cannot be canonicalized.
- `src/file_dialog.rs` — COM `IFileOpenDialog`/`IFileSaveDialog` dialogs with
  localized titles/filters, dedicated STA thread, owner HWND, `SetFolder` via
  `SHCreateItemFromParsingName` (strips `\\?\` verbatim prefix), initial
  Save As name, standard overwrite prompt, `GetResult`/`GetDisplayName` +
  `CoTaskMemFree`; `pick_open_file`/`pick_save_file` return
  `Result<Option<PathBuf>, FileDialogError>` (Cancel is `Ok(None)`, dialog
  failures return an error that `app.rs` shows as a localized modal dialog).
  rustypad does **not** modify its environment: `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` are
  left untouched so the optional RustyFiles per-user picker hook (not a
  documented add-on API) stays in the launching instance/config group;
  `RUSTYFILES_WINDOWS_DIALOG=1`/`RUSTYFILES_DIALOG_OFF=1` bypass the hook.
- `src/document.rs` — in-memory document metadata, modified comparison, cursor
  position helpers.
- `src/look.rs` — RustyFiles `look.json` contract: strict `#RRGGBB`/`#RRGGBBAA`,
  all 16 semantic colours (`window`, `sidebar`, `content`, `card`, `text`,
  `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`,
  `accent_text`, `hover`, `pressed`, `selection`, `danger`), theme, accent,
  font, text size, language, material, glass values, path resolution
  (`RUSTYFILES_LOOK` or two folders above the exe), and a polling watcher that
  keeps the last valid look through deletion/corruption/future versions.
- `src/theme.rs` — appearance priority (local override > look.json > `--theme` >
  Windows system > safe defaults), built-in light/dark/Black palettes matching
  RustyFiles, alpha composition over opaque ground vs raw over materials,
  `glass_washes` (surface 0..100), derived roles, font resolution, and
  gpui-component theme sync.
- `src/materials.rs` — real window materials: Solid, Mica, Mica Alt, Acrylic via
  DWM; HyperGlass via `rf-glass` with transparent GPUI window after `Running`.
  Fallbacks: Black → Solid; no system backdrops → Solid; glass failure → Acrylic
  (or Solid where unavailable). Detaches glass on material change and drop.
- `src/i18n.rs` — every user-visible string, English + Russian, English fallback
  for unknown languages; localized file errors; native dialog labels.
- `src/recovery.rs` — local atomic snapshots of unsaved text in
  `%LOCALAPPDATA%\rustypad\recovery` (or `<RUSTYPAD_CONFIG_DIR>\recovery`):
  canonical `recovery-<pid>-<stamp>.json` names validated against the JSON
  (`version` 1, matching `pid`/`stamp`), dead-process detection, single-record
  identity-checked removal (`remove_record_checked`; never folder-wide
  deletion), `handoff_restore` (writes and `sync_all`-flushes the restored
  document's new snapshot before removing the offered source), and
  `cleanup_stale_temps` for canonically named `.json.tmp` files of dead owners.
- `src/settings.rs` — JSON settings in `%APPDATA%\rustypad\settings.json`
  (legacy 0.1.0 `%APPDATA%\RustyPad\settings.json` read fallback without
  enabling a local theme override); `RUSTYPAD_CONFIG_DIR` isolation override;
  `appearance` is `follow_rusty_files` by default.
- `src/app.rs` — GPUI editor view, menus (including Follow RustyFiles / local
  theme), dialogs (including the localized file-dialog failure dialog and the
  Save As retarget error `save_as_retargeted_message`), look polling, glass
  polling, recovery state machine (900 ms trailing debounce + single 2 s
  max-interval watchdog, synchronous pre-prompt flush, inline dialog errors,
  status-bar recovery warnings), dynamic UI measurement/scaling, and rendering.
- `src/main.rs` / `src/lib.rs` — GUI entry point and module exports.

The app is single-window and single-document. Multiple processes are allowed.

Agent-team files are separate from the product: `opencode.jsonc`,
`.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/` are versioned;
local `.agent/` state (`state.json`, `current-task.md`, `reports/`) is ignored
by Git. `docs/AGENT_SYSTEM.md` documents the team architecture.

## 5. Coding rules

- Follow the existing module structure and naming; prefer small, concrete
  functions over speculative abstractions. No empty placeholder modules.
- Keep file I/O, document, look, theme, settings, i18n, recovery, and material
  decision logic independent from GPUI window rendering where practical so they
  stay testable.
- Error handling: return typed errors for expected failures; never `.unwrap()` /
  `.expect()` on user input, file system, or external data in production paths.
  `expect` is acceptable only for build-time/invariant checks.
- No `unsafe` unless there is no reasonable safe alternative; any `unsafe` needs
  a `// SAFETY:` comment and justification.
- Never silently convert unknown encodings or overwrite externally modified
  files. New save paths must go through `file_io::write_text_file`.
- Never include document contents in logs, error messages, settings, crash
  reports, or filenames. Recovery snapshots are the only place document text is
  persisted, and only in the dedicated recovery folder. Do not add a logger or
  network code.
- Never write settings inside the versioned add-on folder.
- Keep user-visible strings in `src/i18n.rs`; do not hard-code UI text in
  several places. Keep document contents untranslated.
- Run `cargo fmt --all` and keep
  `cargo clippy --all-targets --locked -- -D warnings` clean.
- Add tests for new behaviour: unit tests for pure logic, integration tests
  under `tests/`. Use temporary directories; never touch real user documents.
- Keep comments and docs truthful. Update documentation in the same change.

## 6. UI requirements

- Visual language follows RustyFiles: warm neutral surfaces from the resolved
  palette, restrained accent, Segoe UI Variable Text for chrome (or the font in
  `look.json`), Cascadia Mono/Consolas for editing, hairline borders, modest
  radii, no decorative gradients or heavy animations.
- Use the semantic palette for everything: title bar, menus, dropdowns, buttons,
  hover/pressed, editor surface, caret, selection, status bar, dialogs, warnings,
  scrollbars, borders, dividers, icons. No independent decorative accent.
- Compact layout: 40 px title bar scaled by `text_percent` (menus are measured
  from their localized labels), 28 px status bar, large editing surface.
- `gpui-component`'s editor must receive rustypad's active palette (including
  alpha-composited backgrounds, accent caret, selection, mono font/size).
- Follow RustyFiles by default; local theme override (`System`, `Light`, `Dark`,
  `Black`) must be explicit and reversible via Settings → Follow RustyFiles.
- Black is opaque pure black with no materials or glass.
- Real window materials only: Solid, Mica, Mica Alt, Acrylic (DWM), HyperGlass
  (`rf-glass`). Do not claim material support for a visual imitation.
- Use GPUI native window controls (`window_control_area`) and preserve Windows
  snap, double-click maximize, resize, minimize/maximize/restore.
- Dialogs block the editor, wrap text, focus the dialog, and return focus to the
  editor. Enter confirms the safe/primary action (Restore in recovery), Escape
  cancels/defers.
- Every control must do something real. No dead buttons or stubs.
- Show significant visual changes to the owner for review before considering
  them final. Mica/Acrylic/HyperGlass cannot be fully judged through
  `PrintWindow`; use real screen captures over a known background/window.
- Any UI label change must be made in both English and Russian.

## 7. Git and release rules

- **Never run `git push`.** The owner pushes manually. This applies to every
  agent including subagents; policies hard-deny `git push` and related direct
  commands, and instructions forbid bypassing them through scripts/API.
- Never force-push, rewrite history, delete branches, publish GitHub Releases,
  create public repositories, send release tags, or open pull requests without
  explicit owner approval. Do not contact the RustyFiles author on the owner's
  behalf. Never run `git reset --hard`, destructive `git clean`, `gh repo
  create`, `gh pr create`, `gh release create/upload`, or `cargo publish`.
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`,
  `chore:`, `ci:`). Keep commits small and logically complete, after checks pass.
- Do not commit `target/`, `dist/`, logs, local IDE settings, secrets, tokens,
  private keys, user documents, or environment tooling (`.agents/`,
  `skills-lock.json` are ignored).
- Release rules from RustyFiles `docs/addons.md` (audited at revision
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`):
  - Public source under an open-source license in its own repository.
  - The catalog ZIP is built by the repository's public GitHub Actions workflow
    from the `vX.Y.Z` tag and attached to that tag's release by
    `github-actions[bot]`; never uploaded by hand.
  - Catalog entry pins URL, SHA-256 and size; RustyFiles refuses anything else.
  - No self-updating, no startup entries, no admin rights, no unexpected network.
  - No `uninstall` argument unless the add-on changes something outside its own
    folder and settings. rustypad currently changes no such thing, so it has no
    `uninstall` field. If that ever changes, add a safe, idempotent `--uninstall`.
  - `look.json` live following is mandatory.
  - Tag push triggers `release.yml`; a normal push to `main` must never publish.
  - The tagged commit must be on `main`: `release.yml` requires the compare API
    status `GITHUB_SHA...main` to be `ahead` or `identical`, and the remote tag
    to resolve to `GITHUB_SHA`. `Cargo.lock` is verified tracked and unchanged
    (diff/status/SHA-256) after packaging.
  - `release.yml` uses two jobs: `build` (`contents: read`, no persisted
    checkout credentials) validates, tests, audits, packages and uploads a
    5-file `rustypad-release-bundle` artifact; `publish` (only
    `contents: write`, no checkout) downloads and verifies the bundle locally
    without a token, then creates a draft, verifies it, publishes it and
    re-verifies the four assets as `github-actions[bot]`. Publishing is
    idempotent for an already published matching release and fail-closed on any
    mismatch, foreign author or prerelease. A full "Re-run all jobs" after
    publishing rebuilds the ZIP (new timestamps/hash) and fails closed without
    mutating the release; a `publish`-only rerun with the original artifact is
    a no-op. Tags and published releases are never deleted by the workflow.
- Only official GitHub actions pinned to commit SHAs already vetted in this
  repository may be used; `gh` CLI is preinstalled on GitHub runners. Vetted on
  2026-12-27 against the GitHub API and each action's `action.yml`:
  `actions/checkout` v4.2.2 (`11bd71901bbe5b1630ceea73d27597364c9af683`),
  `actions/cache` v4.2.3 (`5a3ec84eff668545956fd18022155c47e93e2684`),
  `actions/upload-artifact` v7.0.2
  (`cf430e030ddbb5b0abf93d22962f4752f3646cd9`) and
  `actions/download-artifact` v8.0.2
  (`9000827ccba6bdab643e8b6fd33ac0654aef8333`). Do not add third-party actions
  or repository secrets, and do not re-pin without a separate reviewed change.
- `cargo-audit` is pinned to **0.23.0** in CI and the local owner scripts. All
  scripts check the direct binary (`cargo-audit.exe --version` prints
  `cargo-audit 0.23.0`); `cargo audit --version` through Cargo prints
  `cargo-audit-audit 0.23.0`.
- Catalog updates: `rustypad` **0.1.1** is listed (experimental) after catalog
  PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged by
  maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9;
  maintainer comment 2026-12-28T15:09:04Z confirmed the changes and ZIP hash).
  0.1.0 was the earlier listing (PR #7018 merged 2026-12-27T21:05:44Z; 24th of
  25 entries at `fc23e843`/`b7be8850`, last `dockplay`). Fresh upstream check
  2026-12-29: `main` = `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237
  "RustyTree joins the add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained a Start-menu shortcut rule
  (`name` must be a valid file name; add-ons must not create their own
  Start/HyperSearch shortcut) — no impact on rustypad; releases API rate-limited
  (403), latest stable/prerelease not re-queried on 2026-12-29. A later version
  must **replace** the existing `rustypad` entry in place (`version`,
  release URL, SHA-256, size; never append a duplicate) and include a new
  VirusTotal scan link for the new ZIP in the PR; PR title style per
  `docs/addons.md` (for 0.1.1: `rustypad in the add-on list is 0.1.1`).
  `scripts/prepare-addon-entry.ps1` was rewritten for this: it replaces the
  single existing entry in place, preserves unrelated entries/other
  fields/formatting, writes `dist\addons-entry.json`, `dist\addons.json.new`,
  `dist\addons.patch` and verifies patch apply/byte equality. Its first real
  run against the public `v0.1.1` release exposed a verification-dir bug (`git
  apply` inside the project worktree silently skipped the patch); the script
  was fixed (`+26/-4`: temporary verify dir is `git init`-ed, non-zero exit
  fails, `Skipped patch` rejected) and the live run then exited 0, generating
  the 0.1.1 entry/patch in gitignored `dist\` (local Git here has
  `core.autocrlf=true`: use the full `dist\addons.json` or `git -c
  core.autocrlf=false apply`). The owner supplies the VirusTotal link (for
  0.1.1: <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>,
  hash matches the published ZIP; agents cannot inspect the JS scan-results
  page). Local package hashes are never catalog values.
- `v0.1.1` is published and tagged; `vX.Y.Z` tag pushes trigger the unchanged
  two-job `release.yml` (title "rustypad 0.1.1"), a push to `main` never
  publishes, and a full workflow rerun after publishing fails closed. Keep both
  `v0.1.0` and `v0.1.1` immutable; the owner alone pushes/tags/publishes and
  opens the catalog PR. Catalog PR #7111 was merged 2026-12-28T15:08:44Z
  (merge commit `9af80104`); the catalog lists 0.1.1. The PR's overall red CI
  was only the pre-existing upstream `deny` job failure (build/test jobs
  passed). Local `main` is 3 docs commits ahead of `origin/main` (`0168aa1`,
  `be6283e`, `b679e91`) and not pushed.
- Do not claim binaries are code-signed; they are not.

## 8. Commands and checks

Owner-facing scripts (double-click friendly, safe to rerun, pause on errors):

- `setup.bat` — verify/install prerequisites and pinned `cargo-audit` 0.23.0.
- `run.bat` — build debug and launch rustypad; forwards file arguments.
- `check.bat` — fmt, check, clippy, tests, debug + release build, `cargo audit`
  0.23.0 (fails with a hint to run `setup.bat` if the pinned version is absent).
- `build.bat` — release build.
- `package.bat` — builds `dist\rustypad-<version>-x64.zip`, `.sha256`, icon copy
  and `package-manifest.json` (local build only; verifies ZIP structure).
- `test-addon.bat` — isolated RustyFiles test stand under `dist\test-addon`
  (copied test RustyFiles, separate config, local manifest pointing at local
  ZIP, `RUSTYFILES_MULTI_INSTANCE=1`, isolated `RUSTYPAD_CONFIG_DIR`).
- `test-addon-lifecycle.bat` — owner-guided semi-automated lifecycle verifier
  strictly under `dist\test-addon`: isolated Install → Open → Remove with
  unsaved text → optional standalone Restore → local Update simulation using
  the same bytes under the next patch version label (derived from `Cargo.toml`;
  at version 0.1.1 this is 0.1.1 → 0.1.2). Writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). While
  the kept standalone snapshot is offered in the update phase, press **Not Now
  / Escape** (not Restore/Discard). Full interactive flow needs owner clicks
  and has not been run end to end; this is a local simulation, not the public
  HTTPS check.
- `test-recovery-e2e.bat` — automated real-process recovery check (Win32
  `PostMessageW` typing/Enter against `target\release\rustypad.exe` in an
  isolated `%TEMP%` config; requires an interactive Windows desktop; prints
  `E2E_RECOVERY_OK` on success; not part of `check.bat` or CI).
- `addon-check.bat` — local readiness report (docs, ZIP, icon, metadata, entry).
- `scripts/generate-icon.ps1` — regenerates `assets/icon-{64,128,256}.png`,
  `assets/rustypad.ico` and `assets/windows/rustypad.ico` from
  `assets/icon.svg`; requires Inkscape (or `INKSCAPE_EXE`).

Direct commands (run from the repository root):

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
cargo audit
```

Current verification (2026-12-28, 0.1.1 released): local `check.bat`
(`RUSTYPAD_NO_PAUSE=1`) passed; `cargo test --locked` reports **138 passed** =
81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`, but
`cargo test -- --nocapture` prints **11 `SKIP ... Windows error 1314`** lines
for the 11 file-symlink bodies, so **127 tests actually executed** locally
(81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`); `cargo audit` 0.23.0
exit 0 with 0 vulnerabilities and two allowed unmaintained-crate warnings
(`paste 1.0.15`, `ttf-parser 0.25.1`); `test-recovery-e2e.bat` 8/8
(`E2E_RECOVERY_OK`); `package.bat` local build only
(`dist\rustypad-0.1.1-x64.zip`, 6,579,126 bytes, SHA-256
`76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`, built
2026-12-28T03:17:25Z — local-only, never catalog values; the earlier 6,579,007
bytes `07595d81...f7f9967` build is historical); `addon-check.bat` Stage A
PASS, Stages B/C `[----]` locally because the public release metadata is not
copied into `dist\`. Public CI run `52206337057` (push `main`, `2f5f727`) and
release workflow run `52209788540` (tag `v0.1.1`) both succeeded; the release
`v0.1.1` (id `500278352`, published 2026-12-28T02:55:24Z) has 4 assets uploaded
by `github-actions[bot]` (ZIP 6,575,782 bytes, SHA-256
`dafd1863...0a1c6e`). Review history: round 1 **APPROVE WITH FIXES** on base
`50229b4`; round 2 **APPROVE WITH FIXES** on the full candidate (no
BLOCKER/HIGH); findings addressed, final delta re-review confirmed before local
commit. `save_as_retargeted_message` EN/RU strings and the pure
`is_retargeted`/retarget logic are unit/integration tested; the app branch
(`is_open_document_path`/`handle_save_error`) is code-inspected only, the
actual Save As retarget race was not injected live, and that race test itself
is not automated.

Tests include file-symlink regression tests in `tests/file_io.rs` that need
Developer Mode or an elevated shell on Windows. On a non-admin machine without
Developer Mode they print an explicit `SKIP` and return early (Windows error
1314); when `CI` or `GITHUB_ACTIONS` is set the helper fails the test instead
of skipping, so CI cannot silently pass. On the current non-admin development
machine **11 file-symlink test bodies skip** (dangling, deleted, loop, retarget
to directory/missing/existing, read-only, cross-folder, relative, Save As over
symlink, symlink save); never report them as passed locally. They still need a
local symlink-capable run, but the successful `cargo test --locked` in the
public CI and release `build` jobs means they did not skip there (the helper
fails closed under `CI`/`GITHUB_ACTIONS`; inferred from the passing jobs because
raw CI log text requires GitHub sign-in). Junction retarget, hard-link and the
single `ReplaceFileW` preservation test (DACL/ADS/hidden/system/creation time)
run without that privilege and passed locally.

For UI changes, launch the app and inspect the rendered result, including real
Mica/Acrylic/HyperGlass views over a known background. For integration changes,
use `test-addon.bat` and never the owner's main RustyFiles settings.

## 9. Order of work for every task

1. Read the current state (`git status`, `docs/PROJECT_STATUS.md`, relevant code).
2. Define the smallest change that satisfies the request without cutting safety.
3. Implement the change.
4. Format, compile, lint, and test it; fix all failures yourself.
5. Review your own diff for data-safety, clarity, and dead code.
6. Update relevant documentation: `docs/PROJECT_STATUS.md`,
   `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `README.md`, `CHANGELOG.md`,
   `docs/ADDON_COMPLIANCE.md`, `THIRD_PARTY_NOTICES.md` as appropriate, and the
   local Git-ignored owner guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
   `docs/MANUAL_TESTING.md`) on the owner's machine.
7. Make focused local commits (never push).
8. Report to the owner in Russian, separating verified facts from items awaiting
   manual testing/publication.

## 10. Definition of done

A task is done only when:

- The feature works end to end, including error paths relevant to it.
- `cargo fmt --check`, `cargo check`, `cargo clippy -D warnings`, `cargo test`,
  and `cargo build` pass (and release build for a completed stage).
- `cargo audit` has been run for dependency changes or a completed stage.
- Critical new behaviour has automated tests; UI behaviour has manual test steps.
- No document content can leak into logs, settings, or error text.
- Documentation is current and does not overstate what is implemented.
- Local commits exist and `git status` is clean apart from ignored tooling files.
- The owner has a simple way to verify the result.

## 11. Stage status and next steps

Stage **A (Local Add-on Ready)** passed locally in 0.1.0: look.json parsing and
live watching, themes (system/light/dark/Black), semantic palette, real
materials (Solid, Mica, Mica Alt, Acrylic, HyperGlass through pinned `rf-glass`
with fallbacks), fonts/text scaling, English/Russian localization, compatible
CLI, settings outside the add-on folder, local recovery snapshots hardened for
multi-instance use (record-identity cleanup, synced restore handoff, 2 s max
interval, surfaced write/cleanup failures, stale-temp recovery), catalog-shaped
packaging, a two-job least-privilege tag-driven release workflow with pinned
`cargo-audit` 0.23.0 and vetted actions, isolated test stand, lifecycle and
real-process recovery scripts, readiness checker, catalog entry/patch
generation script (the old template files remain only as historical
placeholders required by `addon-check.ps1`), and compliance/submission docs.

Stage **B (Release Ready)** is complete for 0.1.0: the clean-history public
repository `thebefast6239/rustypad` (`main` = 3 commits; tag `v0.1.0` =
`31ceda6`; no owner guides anywhere in history) passed CI (run `52125419364`)
and the two-job release workflow (run `52125424062`, both jobs success);
release `v0.1.0` was published by GitHub Actions on 2026-12-27 with four assets
(ZIP 6,528,740 bytes, SHA-256
`d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`; `.sha256`,
`rustypad-256.png`, `release-metadata.json`) attached by `github-actions[bot]`.
The final catalog entry/patch were generated from that release by the fixed
`scripts/prepare-addon-entry.ps1` (`0635357` CRLF/ZIP hardening + `073a5c4`
single-backslash paths; local `dist\` artifacts, not committed), public HTTPS
install/Open/live look/Remove + recovery restore were verified in an isolated
RustyFiles copy, the upstream catalog tests with the final entry passed 13/13
at `f93bce69` and `c34d2e7c` (earlier 13/13 at `fc08c41`), and a fresh upstream
audit at `fc08c41` found no mandatory adaptation; a fresh check on 2026-12-27
(21:25–21:33 UTC) verified `main` at `b7be8850` with `addons.json` at 25
entries, last `dockplay`, and `docs/addons.md` unchanged since `52ab3c6c`.
Post-tag commits on `main` (`0635357`, `073a5c4`, `2f50c1d`, `d674dd6`,
`50229b4` and the 0.1.1 review/release commits) are not in the published 0.1.0
archive; they were later published as part of the `v0.1.1` release
(`2f5f727`). At the 0.1.0 release check local `main` = `2f50c1d` was 3 commits
ahead of `origin` at that time.

Stage **C (Submission Ready)** is complete for 0.1.0: PR
[#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`,
head `f7e915ac`, only `addons.json` +27/-0), and rustypad 0.1.0 is listed in
upstream `addons.json` as a community add-on marked **experimental** (24th of
25 entries at verified `b7be8850`, last `dockplay`; maintainer commit
`471d0a4c` reformatted only whitespace and apostrophe escaping). `rustypad`
remains an independent community project, not an official or approved add-on,
and is not affiliated with or endorsed by the RustyFiles author.
`docs/ADDON_SUBMISSION.md` is kept as the historical 0.1.0 PR record. Still
untested: version-to-version update through a second public release (only a
local same-bytes simulation exists). Remaining manual/unverified items: full
interactive `test-addon-lifecycle.bat`, DPI 125/150%, physical Cyrillic/IME,
forced GPU failure/old-Windows fallback, full appearance-control click-through
and ARM64; binaries are not code-signed.

**0.1.1 — Fixes and integration** is the current release, published on
2026-12-28 (`Cargo.toml`, `Cargo.lock` root and `assets/windows/rustypad.rc`
are 0.1.1; tag `v0.1.1` = `2f5f72737cc555e216760d1d3a391a53a1496925` on `main`;
local `main` is 3 docs commits ahead of `origin/main` (`0168aa1`, `be6283e`,
`b679e91`, not pushed); public CI run `52206337057` success;
release workflow run `52209788540` both jobs success; release `v0.1.1` id
`500278352`, published 2026-12-28T02:55:24Z, 4 assets uploaded by
`github-actions[bot]`: `rustypad-0.1.1-x64.zip` 6,575,782 bytes SHA-256
`dafd1863...0a1c6e`, `.sha256` 89 bytes, `rustypad-256.png` 23,841 bytes,
`release-metadata.json` 626 bytes `origin: github-actions`). **Stage B is
complete for 0.1.1 and the catalog submission is accepted** (PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged
2026-12-28T15:08:44Z, merge commit
`9af801044d017ae152193ebc77310580fc39a352`; catalog now lists 0.1.1 as
experimental; real `prepare-addon-entry.ps1` run exit 0 and the updated
entry/patch generated; upstream catalog tests with the updated entry passed
13/13 `addons_page` and 1/1 `who_made_an_addon`). **Stage C post-merge
verification is still pending**: public HTTPS install/Open/live look/Remove
with the published 0.1.1 package and a real public 0.1.0 → 0.1.1 update):

- **Implemented — COM file dialogs and optional RustyFiles picker.** Open/Save
  As use COM `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND,
  localized title/filters, initial folder/name, overwrite prompt,
  `GetResult`/`GetDisplayName`/`CoTaskMemFree`). RustyFiles' per-user hook
  makes its own picker appear when enabled (still not a documented add-on
  API); the modern Windows dialog appears otherwise. `pick_open_file`/
  `pick_save_file` return `Result<Option<PathBuf>, FileDialogError>`; non-cancel
  failures show a localized modal error, Cancel is `Ok(None)`. Rustypad does
  **not** clear `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` (the earlier `use_default_picker_session` clearing
  was removed because it broke legitimate env-isolated instances; normal
  RustyFiles launch does not set them for add-on children); `RUSTYFILES_LOOK`
  is untouched. Live checks 2026-12-28 (isolated config, ignored
  `.agent/reports/live-dialog-*`): hook ON Open EN/RU + Save As EN → RustyFiles
  picker in the running session; hook OFF (`RUSTYFILES_WINDOWS_DIALOG=1` Open
  EN/RU + Save As EN, `RUSTYFILES_DIALOG_OFF=1` Open) → modern Windows `#32770`
  dialog; Save As new/overwrite; selecting an existing file by row; Cancel and
  focus restoration (typing created snapshot); Unicode + spaces; recovery
  snapshot during an open dialog, restore after kill; isolated env vars →
  picker-only RustyFiles process using the isolated config, normal sessions
  untouched. Source-verified not live-simulated: RustyFiles hook available but
  `--pick` helper failing (DLL falls back to the real Windows dialog); COM
  failure dialog covered by unit tests/code inspection, not injected live;
  standard Windows dialog Unicode/spaces not separately automated.
- **Implemented — save safety.** Symlinks/junctions resolved (`resolve_target`,
  up to 64 hops); target updated in place; existing Windows targets use
  `ReplaceFileW` (temp in target folder, handle closed; the single preservation
  test `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts
  hidden and system attributes plus DACL, ADS and creation time); new/absent
  targets and non-Windows use temp + rename. `resolve_target` captures
  `logical_path` in the same pass, so `DiskFingerprint.resolved_target` and
  `logical_target` both come from one resolution (load: one `resolve_target`
  call; after save: the final `second` `ResolvedTarget`), with no independent
  second parent resolution. Retargeted links (including retarget to a
  missing target/directory/changed junction parent via `logical_target`/
  `is_retargeted`) are `ConflictKind::Retargeted` (own EN/RU dialog, `Cancel` +
  `Reload from Disk` only); reading a link loop is localized
  (`ReadFileError::SymlinkLoop`); a Save As retarget race for a different
  chosen path shows `save_as_retargeted_message` instead of Reload. The EN/RU
  strings and pure `is_retargeted`/retarget logic are unit/integration tested;
  the app branch (`is_open_document_path`/`handle_save_error`) is
  code-inspected only, the actual race was not injected live, and the Save As
  retarget race itself is not automated. Dangling links keep the link and
  create the target when its folder exists; read-only target behind a link →
  `ReadOnly` (logical path); `ReplaceFileW` errors 2/5/32/33/1175/1176/1177
  mapped and 1175–1177 keep the temp with honest EN/RU messages (temp path
  without `\\?\` prefix via `display_path`, wording "temporary file"/"во
  временном файле"). Hard links are broken; EFS/owner/SACL not claimed;
  link-swap/external-change/absent-target races and kept temp's inherited ACL
  are known limits.
- **Tests/checks (2026-12-28):** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`)
  passed: fmt, check, clippy `-D warnings`, tests, debug + release builds,
  `cargo audit` 0.23.0 exit 0 (0 vulnerabilities; two allowed warnings
  `paste 1.0.15`, `ttf-parser 0.25.1`). `cargo test --locked` reports **138
  passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`;
  `cargo test -- --nocapture` still prints **11 `SKIP ... Windows error 1314`**
  lines, so **127 tests actually executed** locally (81 unit + 24 `file_io` +
  16 `recovery` + 6 `startup`); the 11 file-symlink bodies are not verified
  locally. The helper fails closed under `CI`/`GITHUB_ACTIONS`, and both public
  CI and the release `build` job passed `cargo test --locked`, so they did not
  skip there (inferred; raw CI logs require GitHub sign-in). Junction retarget,
  hard-link and the single `ReplaceFileW`
  DACL/ADS/hidden/system/creation-time test passed. `test-recovery-e2e.bat`
  8/8 (`E2E_RECOVERY_OK`). `package.bat` local build only (re-ran after the
  README/screenshot refresh): `dist\rustypad-0.1.1-x64.zip` 6,579,126 bytes,
  SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z — local-only, never
  catalog values; the earlier 6,579,007 bytes / `07595d81...f7f9967` local
  build is historical. `addon-check.bat` exit 0: Stage A PASS; Stages B/C
  `[----]` locally because the public `release-metadata.json` is not copied
  into `dist\` (the 0.1.1 entry/patch are in `dist\`). Independent review:
  round 1 **APPROVE WITH FIXES** on base `50229b4` (MEDIUM
  retarget-to-missing-target bug, MEDIUM stale version/docs, LOW/NIT items);
  round 2 **APPROVE WITH FIXES** on the full candidate (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed and final delta re-review confirmed before the local
  commit; residual risk: the 11 symlink tests could not execute locally.
- **Catalog tooling:** `scripts/prepare-addon-entry.ps1` rewritten (and fixed
  during the real run) to replace the single existing `rustypad` entry in
  place (version, x64 url/sha256/size, release icon/screenshot tag URLs when
  applicable; preserves unrelated entries/fields/formatting; validates patch
  apply byte equality; fails on missing/duplicate/unchanged). Earlier offline
  mock test: 93 PASS/0 FAIL, 7 scenarios, PS 5.1 + 7.7.1 (before the fix; no
  offline harness exists in the repo). Live run against the public `v0.1.1`
  release exited 0 after the fix (`git init` verify dir; rejects `Skipped
  patch`), generating `dist\addons-entry.json` (2,498 B), `dist\addons.json.new`
  / `dist\addons.json` (91,383 B, SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`; 25
  entries, `rustypad` index 23, only that entry differs), `dist\addons.patch`
  (3,457 B, SHA-256
  `6EDC110DFA40E7BE6B7A3C2FEADE390D8CA04104007D7564D50FFC800894F47D`, 42 lines),
  `dist\PR_TITLE.txt` (`rustypad in the add-on list is 0.1.1`); entry version
  `0.1.1`, x64 URL/sha256
  `dafd1863...0a1c6e`/size `6575782`, icon `.../v0.1.1/rustypad-256.png`, 4 raw
  `v0.1.1` screenshots, `summary`/`description`/`usage` preserved. Owner
  supplied VirusTotal link
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
  (hash matches the published ZIP; verdict not inspected by agents).
- **Upstream audit 2026-12-28:** `main` = `fc23e843...` ("rustyfiles
  1.3.5-beta.3"), 15 commits since `b7be8850`, zero net `.rs` changes;
  fresh check 2026-12-28T03:09:52Z found the same `main` (0 commits since);
  `docs/addons.md` unchanged since `52ab3c6c`; `addons.json` byte-identical
  (25 entries, rustypad 24th, last `dockplay`); latest stable `v1.3.4`,
  latest prerelease `v1.3.5-beta.3`; no add-on contract or `look.json` change,
  no mandatory adaptation (report `.agent/reports/upstream-audit-0.1.1-public.md`).
  RustyFiles has **no** generic add-on settings/editor
  contract (`has_settings("rustypad") == false`); a "Use rustypad as the
  default text editor" page/toggle needs upstream changes and is **not**
  implemented in 0.1.1 (manual `text_editor_path` workaround and limitations
  documented in `docs/INTEGRATION.md`).
- **Isolated stand (local fixture, not public 0.1.1 release):** public 0.1.0
  install via HTTPS entry, Open + unsaved text/snapshot; local update
  simulation 0.1.0 → 0.1.1 using the local ZIP (installed.json 0.1.1, old
  folder removed, settings.json bytes and recovery snapshot preserved); Open
  0.1.1, recovery offer/restore; Remove while 0.1.1 ran with unsaved text
  (process ended, add-on folder removed, settings/recovery preserved);
  standalone extracted 0.1.1 restore + Unicode/space file save; look.json live
  following after update in standard add-on layout (dark sampled 27,27,27,
  light sampled 255,255,255 after ~1.3 s without `RUSTYFILES_LOOK`). Local
  simulation only; a real public 0.1.0 → public 0.1.1 update with the published
  release is still untested, as is public HTTPS install/Open/live look/Remove
  with the published 0.1.1 package.
- **Catalog PR #7111 MERGED (2026-12-28T15:08:44Z):** maintainer `gelenmedya`
  merged [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) ("rustypad
  in the add-on list is 0.1.1"; merge commit
  `9af801044d017ae152193ebc77310580fc39a352` = base `713e7158` + head
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; merge changed only `addons.json`,
  +9/-9; 0 review comments, 0 review submissions, 1 issue comment). Maintainer
  comment 2026-12-28T15:09:04Z: "Merged, thank you. I read the changes since
  0.1.0 and the zip matches the hash. It's in Settings > Add-ons now." The
  earlier PR CI run `52219521222` overall `failure` was only the pre-existing
  `deny` job (check-linux, build-arm64, check-linux-app, test and build
  passed; unrelated PR #7112 same pattern). Fresh upstream check 2026-12-29:
  `main` = `fecd741a94603deda796feb9a04ae74f13cfcd16` (2026-12-29T01:14:20+03:00,
  "Merge pull request #7237 from gad-ass: RustyTree joins the add-on list");
  `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`; the rustypad entry is
  exactly equal to `dist/addons-entry.json` (0.1.1, experimental true, by
  community, author thebefast6239, x64 URL/SHA-256
  `dafd1863...0a1c6e`/size 6575782, icon + 4 `v0.1.1` screenshots);
  `docs/addons.md` changed (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`): added
  rule that RustyFiles puts a Start-menu shortcut named after the entry's
  `name` (user can turn off), so `name` must be a valid file name and add-ons
  must not create their own Start/HyperSearch shortcut — no impact on rustypad.
  Releases API was rate-limited (403) on this quick check; latest stable/
  prerelease were not re-queried on 2026-12-29. **Still pending:** public HTTPS
  install/Open/live look/Remove with the published 0.1.1 package and a real
  public 0.1.0 → public 0.1.1 update in an isolated stand; owner manual checks
  (`docs/MANUAL_TESTING.md`); full interactive `test-addon-lifecycle.bat`;
  DPI 125/150%, physical Cyrillic/IME, forced GPU/old-Windows fallback, owner
  visual review of icons/screenshots, ARM64. Local `main` is 3 docs commits
  ahead of `origin/main` (`0168aa1`, `be6283e`, `b679e91`), not pushed.
  0.2.0 "Everyday comfort" features (tabs, find/replace, line numbers, recent
  files, font selection, drag and drop, larger files) and optional `locales`
  remain planned only.

The autonomous engineering system (**rustypad Agent Team V2**) is configured in
the project and documented in `docs/AGENT_SYSTEM.md`; see also
`docs/UPSTREAM_TRACKING.md` for the last verified upstream state. Readiness
stages remain separate: **Local Add-on Ready** (Stage A, verified automatically)
is not **Release Ready** (Stage B, public repo/CI/tag) or **Submission Ready**
(Stage C, public HTTPS verification/catalog PR). For 0.1.1 the catalog
submission was accepted (PR #7111 merged 2026-12-28; catalog lists 0.1.1), but
public HTTPS 0.1.1 install/Open/live look/Remove and a real public 0.1.0 → 0.1.1
update remain unverified.

## 12. Autonomous engineering system (V2, Hub-and-Spoke)

- **Orchestrator** is the default primary agent and Engineering Lead. All
  owner requests and slash commands go through it; it chooses the minimal
  sufficient specialists, controls write authority and reports in Russian.
- **One-level delegation only.** Subagents cannot launch further subagents
  (runtime `experimental.subagent_depth: 1` plus `subagent` permission deny).
- Specialists: `upstream-guardian`, `researcher`, `architect`, `designer`,
  `engineer`, `qa`, `reviewer`, `release`, `docs`. Do not run the whole team
  for small tasks; orchestrator may do small work directly.
- **Multiple Readers, Single Writer.** At most one writer edits the working
  tree at a time unless explicitly isolated (worktrees are not used without a
  concrete need). Reviewer and researcher/architect are read-only. Upstream
  Guardian and Designer have bounded write permissions for their domains only
  and stay read-only unless the orchestrator explicitly assigns exclusive
  scope. QA edits tests only; Engineer edits code/tests/config; Release edits
  CI/scripts/release files; Docs edits documentation and skills facts.
- **Models**: agents omit `model` and inherit the orchestrator/session model.
  Do not hard-code provider/model IDs. Concurrency soft cap is three active
  children (runtime has no hard concurrency setting; do not promise hard token/
  cost limits). Prompt policy is not identical to runtime enforcement; record
  actual mechanisms honestly.
- **Local state**: orchestrator maintains `.agent/state.json`,
  `.agent/current-task.md`, `.agent/reports/` (ignored by Git). State is a hint;
  Git and files are the truth. Recovery between sessions: read `AGENTS.md`,
  `docs/PROJECT_STATUS.md`, relevant tracking docs and `.agent/` state, check
  Git status/HEAD/diff, then continue unfinished work. Do not assume old child
  sessions are still running after Desktop closes.
- **Skills and commands** load on demand; see `.opencode/skills/` and
  `.opencode/commands/`. Do not paste all skills into every task; keep facts
  accurate.
- **System changes** to agents, permissions, orchestration or prompts require
  a separate owner-approved task; ordinary maintenance may update verified
  facts/links in skills and docs.

## 13. Upstream-First and API Verification (mandatory)

- **Upstream-First Policy.** Before significant integration, UI, theme,
  material, GPUI, HyperGlass, CLI, packaging, dependency, release or catalog
  work, trigger a relevant fresh upstream check through `upstream-guardian`.
  `/addon`, `/sync-upstream` and `/release` always require a fresh check. Do
  not re-research the whole RustyFiles repository for tiny unrelated tasks
  when saved `docs/UPSTREAM_TRACKING.md` facts are still applicable and for the
  relevant version.
- Source priority:
  - Publication rules: `docs/addons.md` → current `addons.json` schema →
    official maintainer instructions → compatible add-ons.
  - Real behavior: source of the relevant RustyFiles version → real testing →
    that version's docs → compatible examples.
  - Dependency APIs: exact used-version source/local Cargo registry/git
    checkout → that version's docs → official examples → model knowledge only
    as a hint.
- Distinguish latest upstream `main`, latest stable release, installed version,
  tested version and pinned dependency. Never assume latest `main` matches the
  installed/tested RustyFiles or rustypad's pinned dependencies.
- If upstream is unreachable: do not claim freshness, keep the last verified
  state/date, record the limitation, and continue safe local work when possible.
- **API Verification Before Coding.** Before using a new or changed API verify
  existence, exact signature/types, version in `Cargo.lock`, enabled Cargo
  features, platform limits, official examples and lock compatibility. Do not
  invent APIs; do not update dependencies just to use a newer method. Record
  verified sources for significant technical decisions.

## 14. Quality Gates and repair loop

Use proportionally: Gate 0 Baseline (Git/HEAD, protect other changes, scope +
acceptance criteria); Gate 1 Upstream (fresh relevant check); Gate 2 API
(existence/signature/version/features verified); Gate 3 Implementation (real
behavior, no fake buttons/stubs, errors handled, scope respected); Gate 4
Automated Verification (fmt/check/clippy/tests/build/release/audit; scripts
when applicable); Gate 5 Independent Review (Reviewer reads real diff; BLOCKER/
HIGH fixed; mandatory for data-safety, integration, UI or substantial changes);
Gate 6 Documentation (docs match code; tracking/status updated; manual
checklist); Gate 7 Owner Handoff (build ready, local commit, simple run path,
honest limitations; manual checks stay owner's).

On failure: classify, find root cause, assign fixer, fix, re-run relevant
checks, re-review when needed. Max three consecutive failed attempts for one
root cause; then stop, involve Researcher/Architect, change approach or record
a blocker. Never disable checks, weaken tests, hide warnings or invent evidence.

## 15. Agent permissions and external publication limits

- Real OpenCode permissions/policies in `opencode.jsonc` and agent frontmatter
  are tuned for **maximum autonomy without `ask` prompts**: `read *`
  (overrides OpenCode's base `.env` ask rules), `shell *` (including Windows
  PowerShell), `external_directory *`, `webfetch` and `websearch` are allow.
  Ordinary reads, edits in each role's scope, local commands, Cargo, tests,
  builds, network research and local Git operate without confirmation. Agents
  still never read secrets unnecessarily or expose document text/secrets.
- Role restrictions stay real: subagents deny `subagent` (one-level
  delegation; orchestrator allows only the nine specialist IDs);
  `researcher`, `architect`, `reviewer` keep `edit * deny`; `qa` only
  `tests/**`; `engineer`/`release`/`docs` keep bounded edit paths;
  `upstream-guardian`/`designer` keep bounded edit paths and default
  read-only behavior; custom agents deny `execute` (Code Mode) and
  browser/media tools; orchestrator edit denies `.env*`, `.pem`, `.key`,
  `.git/**`.
- `policies` (35 hard denies) fail closed without prompts for direct
  publication/remote mutation (`git push`, `gh`, `cargo publish`, `git remote`
  mutations, `git send-email`/`request-pull`), destructive git/history
  commands (`git reset --hard`, `git clean`, `git filter-branch`, `git reflog
  expire`), destructive filesystem/system commands (`Remove-Item -Recurse`,
  `rm -rf`/`rm -fr`, `rd`/`rmdir /s`, `diskpart`, shutdown/restart/stop,
  registry delete/add) and shell HTTP clients (`curl`, `wget`,
  `Invoke-RestMethod`/`Invoke-WebRequest`) as a publication-bypass guard.
  Network research uses allowed `webfetch`/`websearch`; Cargo/Git network
  operations use allowed shell.
- These mechanisms are **not a complete sandbox** (shell now runs arbitrary
  non-denied local commands without prompts with the user's authority; scripts,
  APIs or unanticipated syntax can bypass command patterns; policies cover
  direct commands and permission checks). Never bypass them; the owner alone
  performs external publication. If the runtime cannot technically enforce an
  operation, document the limitation rather than claiming a guarantee.
