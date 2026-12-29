# Architecture

## 0.1.2 — local release candidate (2026-12-29; not pushed, tagged, published or cataloged)

Repository version is **0.1.2** (`Cargo.toml`, `Cargo.lock` root,
`assets/windows/rustypad.rc` `0,1,2,0`; bump commit `4795261`; final code HEAD
`73584a0`). The latest public release/tag and catalog listing remain **0.1.1**
(`v0.1.1` = `2f5f727`). All 0.1.2 commits are local; the local package
`dist\rustypad-0.1.2-x64.zip` (7,120,196 bytes, SHA-256 `bd59802a...65f10ce`)
is local-only. The 0.1.1 sections further below are kept as release history.

### Module map (0.1.2)

```text
src/
  main.rs          Windows GUI entry point (windows_subsystem = "windows")
  lib.rs           Module exports and run()
  cli.rs           Startup args (--theme, --lang, --open, --, multiple paths, exact --uninstall)
  document.rs      Document metadata, modified check, cursor helpers
  workspace.rs     Tab collection, active tab, per-tab state, close/tab policy
  find.rs          Literal find/replace engine, Unicode-aware case/whole-word, matches/replace
  encodings.rs     Encoding definitions, strict detection, decode/encode, representability
  gutter.rs        Line-number gutter layout and paint helpers
  fonts.rs         Editor font resolution/family/size helpers, recommended font list
  recent.rs        recent.json model, atomic merge, menu list, missing-entry state
  session.rs       Per-process metadata session files, dead-owner restore, 32 MiB budget
  file_io.rs       Reading/writing, fingerprints, symlink resolution, ReplaceFileW, large-file I/O
  file_dialog.rs   COM IFileOpenDialog/IFileSaveDialog dialogs, FileDialogError (no env changes)
  look.rs          look.json schema, hex colours, path resolution, watcher
  theme.rs         Appearance priority, semantic palettes, glass washes, component theme
  materials.rs     Real Windows materials + HyperGlass (rf-glass) + fallbacks
  settings.rs      JSON preferences outside the add-on folder (incl. 0.1.2 keys)
  recovery.rs      Recovery snapshots, stale-temp cleanup, handoff, manager listing helpers
  i18n.rs          Language enum/codes, match_tag, key catalog, template engine, locale loader
  locales/         49 JSON catalogs (<code>.json, 230 keys each, embedded include_str!)
  associations.rs  Opt-in per-user Windows .txt registration + ownership-checked cleanup
  assets.rs        Embedded interface SVG icons
  app/
    mod.rs         Editor view/state, tabs, dialogs, menus, polling, recovery, input, actions
    render.rs      Painting of chrome, tabs, gutter, find panel, dialogs, notices
vendor/
  gpui_renderer_d3d11/  Official 0.3.0 renderer with one-line topmost-target patch
integration/
  rustyfiles-editor.patch  Optional proposed host patch, rebased to bf12bb79 (unmerged)
tests/             encodings, file_io, language, recent, recovery, session, settings,
                   startup, theme_contrast, common/mod.rs
scripts/           setup/run/check/build/package/addon-check/test-addon/
                   test-addon-lifecycle/test-recovery-e2e/test-tabs-e2e/test-ui-e2e
```

`src/app.rs` was split into `src/app/mod.rs` + `src/app/render.rs` in M1 so tab
and dialog logic stays separate from rendering. `app::run` handles exact
`--uninstall` **before** settings/recovery/window startup; any other argument
does not run cleanup. Settings, `recent.json`, session files and recovery stay
outside the add-on folder.

### Startup and data flow (0.1.2)

```text
app::run ──► exact single argument "--uninstall"? ──► associations::uninstall (headless, ownership-checked)
args ──► cli::parse_startup_args ──► StartupOptions { paths, theme, lang, uninstall }
settings.json ──► Settings::load (0.1.0 legacy fallback; new keys with defaults)
RUSTYFILES_LOOK / exe-relative / installed %LOCALAPPDATA%\rustyfiles-addons\look.json
        ──► LookWatcher::load_initial
        ──► theme::resolve_appearance / language resolution (look > --lang > system)
session::cleanup stale dead temp ──► dead-owner session (only if no CLI paths) ──► restore clean path tabs
recovery::cleanup_stale_temps ──► find_recoverable (dead snapshot offer)
Editor::new(window) ──► tabs/workspace ──► Materials::sync ──► apply_component_theme
        ├─ open CLI paths as tabs (or restored clean path tabs) ──► overlay recovery offer if any
        ├─ start_look_poll (500 ms) ──► live theme/font/language/material + structured notice refresh
        ├─ start_glass_poll (50 ms Starting / 500 ms Running)
        └─ per-tab InputEvent::Change ──► tab modified state, title, recovery schedule
```

Startup file errors (missing/unreadable/oversized/unsupported/binary) show a
localized dialog; dismissing it (OK, Enter, Escape or window close) closes the
launch window. In-session Open errors keep the current document open. Native
Open/Save As dialogs capture their localized title/filter strings when opened.

### Tabs and workspace (`workspace.rs`, `app/mod.rs`)

- One window holds a `Workspace` of tabs; each tab owns its `Document`
  (logical path, encoding, line ending, fingerprint), `Entity<TextareaState>`,
  modified state, recovery snapshot state, find state, cursor/scroll and
  per-tab encodings/load state. Switching tabs swaps the active editor entity;
  document/undo history is never recreated or reset by look/language changes.
- `Ctrl+Tab` / `Ctrl+Shift+Tab` cycle; `Ctrl+N` creates a tab; `Ctrl+W` closes
  the active tab; closing modified tabs prompts sequentially. The tab strip
  shows titles, modified marker and per-tab accessible roles/names/selected
  state.
- Multiple command-line paths open as tabs through the same safe open pipeline
  (drag-and-drop also feeds this pipeline, max 20 files; folders skipped with
  a localized notice; duplicate/error notices; no hover overlay).

### Encodings (`encodings.rs`)

- `Encoding` covers UTF-8 (with/without BOM), UTF-16 LE/BE (with/without BOM),
  Windows-1251, Windows-1252, CP866 and KOI8-R. Detection is strict (valid BOM
  / byte patterns / strict UTF-8); legacy, ambiguous or BOM-less UTF-16 files
  require an explicit chooser with previews — never silent conversion. Binary
  data/invalid sequences are refused.
- Encoding conversion uses Windows APIs (`MultiByteToWideChar`/
  `WideCharToMultiByte`), no new crate. Explicit **Save with encoding**,
  **Reopen with encoding**, **Save as UTF-8**, conversion confirmation, and an
  unrepresentable-character error (with samples) before disk is touched. The
  chosen encoding is stored in the tab/document and recovery snapshot.

### Large files (`file_io.rs`, `app/mod.rs`)

- Hard caps: 32 MiB raw bytes / 64 MiB decoded; refusals are explicit localized
  messages. Files over 8 MiB load in the background with progress and Cancel;
  recovery snapshot writes over 2 MiB run in the background (the UI thread
  stays responsive).
- Large-document modified mode (>16 MiB): edits are tracked without keeping a
  full second copy; undo back to the original content still reports modified
  (documented limitation).
- Long lines (>40 KB) use a wrap guard instead of per-line wrapping.
- Known limits: Reopen, conflict reload and Replace All on large documents are
  synchronous.

### Find and replace (`find.rs`)

- Literal search with optional case-sensitive and Unicode-aware whole-word
  matching; match count / no-match status; `F3`/`Shift+F3`; replace one;
  Replace All with confirmation and a single Undo step.
- Per-tab panel (`Ctrl+F` / `Ctrl+H`); find highlights remain visible while the
  panel is focused; panel controls wrap at narrow widths with 125% scaling and
  expose keyboard focus and accessible names/roles.

### Line numbers (`gutter.rs`)

- Custom gutter separate from the editor text, default ON (`line_numbers:
  true`), toggled from View. Numbers are rendered, never inserted into the
  document or copied to the clipboard; width/typography scale with the editor
  font and `text_percent`.

### Recent files (`recent.rs`)

- `recent.json` beside `settings.json` (config-dir isolated). 10 entries
  stored, 5 shown in the File menu; atomic merge on open/save; Clear action;
  missing paths are disabled and shown as `(not found)`. Paths only — never
  document text.

### Editor typography (`fonts.rs`, `theme.rs`)

- Default editor font family follows the `look.json` UI font family (with a
  monospace fallback chain) and size is `15 × text_percent` px.
- Optional settings overrides `editor_font` and `editor_font_size` (9..=32 px)
  via **Settings → Editor Font** (search/filter, recommended/all lists,
  preview, Follow/Custom, keyboard navigation, focus rings). Live look updates
  preserve document text, cursor and undo.

### Session restore (`session.rs`)

- `restore_session: true` default. A per-process
  `session-<pid>-<stamp>.json` stores metadata only (logical paths, cursor
  byte/anchor, scroll) — never document text. Only dead-owner sessions are
  restored; only clean path tabs; a 32 MiB synchronous restore budget skips
  files beyond it and shows a dismissible notice strip (EN/RU) explaining
  skipped files. CLI paths skip restore. Stale dead temp files are cleaned.
  Unsaved text is restored exclusively from recovery snapshots.

### Recovery and recovery snapshots manager (`recovery.rs`, `app/mod.rs`)

- Existing 0.1.1 hardening is retained per tab (canonical record names,
  identity-checked single-record removal, synced handoff, stale-temp cleanup,
  surfaced failures). Snapshots >2 MiB are written on a background thread.
- **File → Recovery Snapshots…** opens a modal manager: pageable list (5 rows
  per page) of dead and live snapshots with a live badge and this process's
  own snapshots excluded; Restore opens the snapshot in a new tab via handoff;
  Delete asks for confirmation (Cancel primary; Enter/Escape cancel; danger
  Delete button) and removes only the single identity-checked record; Refresh.
  Up/Down skip live rows; Tab cycles rows → Restore → Delete → Refresh → Close
  → rows; Space/Enter activate; focus rings and accessibility roles. No bulk or
  automatic deletion; listing is synchronous.

### Settings (`settings.rs`)

- Schema now includes `line_numbers` (default `true`), `editor_font` (default
  null), `editor_font_size` (default null, 9..=32), `restore_session` (default
  `true`) alongside `appearance`, `theme`, `word_wrap`. Migration from the
  0.1.0 legacy file stays safe; tests in `tests/settings.rs` (8).

### Localization (`i18n.rs`, `src/locales/*.json`)

- 49 `Language` variants (`en`, `tr`, 47 RustyFiles locale codes) with
  `match_tag` parity; 49 embedded JSON catalogs (230 keys: 159 fixed + 71
  templates), lazy parse per language, English fallback, placeholder/plural/
  control/bidi validation. Language choice: `look.json` `language` → `--lang`
  → Windows system → English; system RTL tags map to English, explicit RTL
  codes are opt-in. Live updates preserve content/cursor/undo and refresh
  structured notices/open dialogs; native file dialogs keep open-time strings.
  RTL text is shaped; layout stays LTR (GPUI 0.3.0 crates.io lacks layout
  mirroring). Full contract in [LOCALIZATION.md](LOCALIZATION.md).

### Accessibility and input

- `F10` activates the menu bar: arrows wrap and skip disabled/separators/
  sections, Left/Right switch menus, Enter/Space activate, Escape dismisses,
  scroll to highlighted item, focus returns after actions.
- Space activation happens on key-up to avoid `WM_CHAR` leaking a space into
  the editor. Shared buttons use `Role::Button` with labels; tabs strip, find
  panel, dialogs, recovery manager, font dialog, loading progress and editor
  expose accessible names/roles/selected state; dialog/section focus rings are
  drawn; session notice Escape dismisses.
- GPUI 0.3.0 limits (documented, not worked around): no ARIA live/hidden/
  disabled, no global Tab traversal, modal background is not hidden from UIA,
  no Alt mnemonics, no High Contrast adaptation; UIA tree verified, screen
  reader speech not automated.

### Structured notices and dialogs

- Dialog/notice bodies that need live translation use structured content
  (key + parameters) evaluated at render time, so an open startup error or
  notice retranslates when `look.json` language changes. Native file dialogs
  cannot change once open.

### Windows `.txt` registration and `--uninstall` (`associations.rs`)

- **Settings → .txt files in Windows → Set up**: transactional per-user
  registry writes under `HKCU\Software` (`Classes\rustypad.Text`,
  `Classes\.txt\OpenWithProgids`, `RegisteredApplications`), `SHChangeNotify`,
  then opens Windows Default Apps on the UI thread; registry work runs on the
  background executor. Standalone registration uses the executable path;
  installed add-ons require a `current` junction; portable add-ons without one
  cannot register. `RUSTYPAD_CONFIG_DIR`/`RUSTYFILES_CONFIG_DIR` isolate from
  system registration. `Remove listing` and exact `--uninstall` remove only
  matching values owned by this copy, prune empty private keys and tolerate a
  missing junction; shared keys remain; no settings/recovery/documents are
  deleted. `winreg 0.56` (transactions) is used; unit tests use rolled-back
  transactions under a synthetic root. Real registry registration/removal is
  not live-verified. Catalog rollout prerequisite (old hosts run the live
  catalog's `uninstall` argument against installed 0.1.0/0.1.1) is described
  in [INTEGRATION.md](INTEGRATION.md#editor-integration-unreleased).

### Standalone look and host patch

- `look::startup_path` respects `RUSTYFILES_LOOK` and installed add-on layouts;
  standalone Windows launches also follow
  `%LOCALAPPDATA%\rustyfiles-addons\look.json` unless isolated. `FollowRustyFiles`
  stays default; explicit local themes persist.
- `integration/rustyfiles-editor.patch` is rebased to upstream `main`
  `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (commit `64d4a40`; `git apply
  --check` clean, rustfmt parse OK; full host crate compile/tests not run due
  network). The patch adds an Add-ons page / F4 choice and skips `--uninstall`
  for 0.1.0/0.1.1; it is optional and unmerged.

### Testing strategy (0.1.2, 2026-12-29 local)

- `check.bat` passed; `cargo test --locked -- --nocapture`: **480 reported
  passed** = 355 unit + 17 `encodings` + 41 `file_io` + 10 `language` + 10
  `recent` + 16 `recovery` + 7 `session` + 8 `settings` + 11 `startup` + 5
  `theme_contrast`; **11 file-symlink test bodies skip locally** (Windows error
  1314; fail closed under `CI`/`GITHUB_ACTIONS`) => **469 executed locally**;
  public CI has not run for 0.1.2 yet.
- Real-process E2E scripts (interactive desktop required, not in
  `check.bat`/CI): final 0.1.2 build — `test-tabs-e2e.bat` 11/11
  (`E2E_TABS_OK`), `test-recovery-e2e.bat` 11/11 (`E2E_RECOVERY_OK`),
  `test-ui-e2e.bat` 25/25 (`E2E_UI_OK`, no flakes/retries, all processes
  stopped); earlier 25/25 on the `bd37eb3` build (PS 5.1 ×2, `.bat`,
  PS 7.7.1). `test-ui-e2e.ps1` covers 25 checks in six phases: F10
  menus/settings, Select All refocus, find/replace confirm and save, live look
  language `de`→`fr` and font dialog keyboard, recovery manager
  Restore/Delete/Alt+D/close, session notice UIA Escape.
- **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects.** Verified keyboard/a11y after fixes, all 49 languages (22
  scenarios, 49/49 startup smoke, 19-language layout sheets, live switches),
  find wrap at 125% (28/28), de-DE discard recheck (9/9: `Nicht jetzt |
  Löschen | Wiederherstellen`, `Löschen` == ButtonDelete, 125% fit, fr-FR
  `Supprimer` spot-check, no missing glyphs), startup/Open error real GUI
  checks (28/28: single missing path Enter/Escape/OK/WM_CLOSE/X; multi-path
  both orders, valid tab clean, one localized error, modal WM_CLOSE ignored,
  dismiss keeps doc editable, Don't Save exits 0 original unchanged; RU
  quick pass). Details in `docs/PROJECT_STATUS.md`; curated 0.1.2 screenshots
  (18 PNGs) staged for owner review in local `dist\screenshots-0.1.2\`,
  tracked screenshots still 0.1.1.
- Not covered automatically: physical DPI 125/150%, physical Cyrillic/IME,
  screen-reader speech, real registry registration/removal, full host patch
  compile/tests, public CI/release/HTTPS/catalog for 0.1.2, native File→Open
  dialog failure automation (in-session message path covered by multi-path
  batch error + structured-notice tests; body verified visually, not as UIA
  text node).

### Known limits (0.1.2)

- 47 AI translations not native-speaker reviewed; RTL layout stays LTR; native
  file dialogs keep open-time language; no per-script font stacks.
- Default Editor Font dialog below-fold focus does not auto-scroll at 125%;
  Arabic tab label early ellipsis (cosmetic); find row wraps with left blank.
- Recovery manager lists snapshots synchronously; no bulk/auto delete.
- Tertiary contrast exceptions in Light (~3.32) and Dark (~4.21 card / ~4.48
  window); custom colours/accents can lower contrast.
- Large-document mode undo-back stays modified; synchronous Reopen/conflict
  reload/Replace All on large documents.
- 11 file-symlink test bodies skip locally (not yet run in public CI for
  0.1.2); no code signing; ARM64 unsupported; Start shortcuts remain the host's
  responsibility; no generic add-on settings/editor API upstream.

## 0.1.1 — Fixes and integration (released 2026-12-28; history)

This document describes how rustypad is put together and why, so a new
developer or AI agent can continue without reading chat history. The sections
from the 0.1.1 overview below describe the **0.1.1** release: tag `v0.1.1` =
`2f5f72737cc555e216760d1d3a391a53a1496925` on `main` at release (historical;
the public repo/tag remain 0.1.1; local `main` now has the local 0.1.2
commits); public CI run `52206337057` success; release workflow run
`52209788540` both jobs success; release id `500278352`, 4 assets by
`github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`.
Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was
**merged** by maintainer `gelenmedya` on 2026-12-28T15:08:44Z, so the
RustyFiles catalog lists **0.1.1** (experimental) in Settings → Add-ons. 0.1.1
includes the COM file dialogs/optional RustyFiles picker and
symlink-aware/`ReplaceFileW` saves described below. Agent-team configuration
(`opencode.jsonc`, `.opencode/`, ignored `.agent/`) is separate from the
product binary and described in `docs/AGENT_SYSTEM.md`.

## Overview

rustypad is a single-binary Windows desktop application. The UI is drawn with
GPUI 0.3.0 (GPU-accelerated native Windows composition). Multiline editing is
delegated to `gpui-component`'s editing engine (`TextareaState`); the title bar,
menus, status bar, dialogs and palette are implemented in this repository.

The code is split so that file safety, look parsing, appearance priority,
localization, recovery, and material decisions can be tested without creating a
window:

```text
src/
  main.rs        Windows GUI entry point (windows_subsystem = "windows")
  lib.rs         Module exports and run()
  cli.rs         Startup arguments (--theme, --lang, --open, --, path)
  file_io.rs     Safe file reading/writing, encodings, fingerprints, symlink resolution, ReplaceFileW
  file_dialog.rs COM IFileOpenDialog/IFileSaveDialog dialogs, FileDialogError, picker hook (no env changes)
  document.rs    Document metadata, modified check, cursor helpers
  look.rs        look.json schema, hex colours, path resolution, watcher
  theme.rs       Appearance priority, semantic palettes, fonts, component theme
  materials.rs   Real Windows materials + HyperGlass (rf-glass) + fallbacks
  settings.rs    JSON preferences outside the add-on folder
  i18n.rs        English/Russian strings and localized file errors
  recovery.rs    Local unsaved-text snapshots and restore selection
  assets.rs      Embedded interface SVG icons (AssetSource: file.svg brand mark, window/check icons)
  app.rs         Editor view, menus, dialogs, look/glass polling, rendering
vendor/
  gpui_renderer_d3d11/  Official 0.3.0 renderer with one-line topmost-target patch
assets/          icon.svg (new app icon source), icon-*.png, rustypad.ico, rc,
                 title-bar icons (file.svg brand mark, window controls, check)
tests/           file_io.rs, startup.rs, recovery.rs, common/mod.rs
scripts/         Owner PowerShell scripts (setup/run/check/build/package/
                 addon-check/test-addon/test-addon-lifecycle/test-recovery-e2e)
docs/            Status, architecture, integration, compliance, testing, release
```

## Startup and data flow

```text
app::run ──► (environment is not modified; RUSTYFILES_* inherited unchanged)
args ──► cli::parse_startup_args ──► StartupOptions { path, theme, lang }
settings.json ──► Settings::load ──┐
RUSTYFILES_LOOK / exe-relative path ──► LookWatcher::load_initial ──┤
                                                                    ▼
                                          theme::resolve_appearance(priority rules)
                                                                    │
                                       fonts, language, material, palette
                                                                    ▼
Editor::new(window) ──► Materials::sync (DWM / rf-glass) ──► apply_component_theme
       │
       ├─ open startup path or offer RecoveryRecord
       ├─ start_look_poll (500 ms, only when a look path exists)
       ├─ start_glass_poll (50 ms while Starting, 500 ms while Running)
       └─ InputEvent::Change ──► modified flag, title, recovery schedule
                                 (900 ms trailing + 2 s max interval)
```

Startup order for recovery: `Settings::recovery_dir()` →
`recovery::cleanup_stale_temps` (salvages/removes only dead-owner canonical
`.json.tmp` files; a non-zero failure count becomes `recovery_cleanup_failed`)
→ `recovery::find_recoverable` (offers at most one dead-process snapshot) →
editor creation.

### Appearance resolver (`theme.rs`)

`theme::resolve_appearance` takes the saved settings, startup theme/language,
the last valid `LookFile`, Windows dark/light state and system accent. Priority:

1. **Explicit local override** (`settings.appearance == Local`): built-in
   palette for the chosen local System/Light/Dark/Black theme; material Solid.
   Typography (font, text percent) and language still follow `look.json` when
   present, so the override changes only theme/colours/material.
2. **Follow RustyFiles** (default) with a valid `look.json`: `theme` (or
   `theme_setting` resolved against Windows if `theme` is missing) selects the
   base palette; `colors` entries override individual semantic colours; `accent`
   overrides the accent; `font`, `text_percent`, `material`, `glass`, and
   `language` are taken from the file. Black forces Solid material and opaque
   colours.
3. **Standalone without `look.json`**: `--theme` if valid, else Windows system
   light/dark; built-in palettes; Solid material; default UI font; 100% text;
   `--lang` or system language.
4. Built-in palettes and colour defaults mirror RustyFiles (`Palette::light`,
   `dark`, `black`); Windows accent is read from `HKCU\Software\Microsoft\
   Windows\DWM\AccentColor` (read-only) for standalone accents.

`SemanticColors` holds the 16 semantic colours. `Palette::new(appearance,
material_see_through, glass_shown)` converts them to GPUI `Hsla`. For Solid and
Black, window/content/card/sidebar backgrounds are composited over the opaque
ground (`#F3F3F3`, `#202020`, `#000000`). For DWM materials the raw alpha colours
are painted over the backdrop. For HyperGlass shown, window/content alpha is
replaced by `glass_washes(dark, surface)` copied from RustyFiles: at `surface`
50 the dark wash is 0.18/0.22 and light 0.20/0.35; 0 is clear and 100 reaches
0.40/0.45 (dark) or 0.30/0.50 (light).

The derived roles (`accent_hover`, `accent_pressed`, `accent_soft`, `backdrop`,
scrollbar thumbs, close-button colours) are derived from the semantic palette;
no independent brand colour is hard-coded in the chrome.

### Theme and fonts

- `theme::resolve_fonts(cx, requested)` checks installed families with GPUI's
  text system: requested look font first, then Segoe UI Variable Text / Segoe UI
  (or platform equivalents), falling back to `.SystemUIFont`. The editing
  surface keeps a dedicated monospace family (Cascadia Mono, Cascadia Code,
  Consolas, Courier New).
- `theme::apply_component_theme(cx, palette, fonts)` sets GPUI component colours,
  mono/UI sizes scaled by `text_percent`, radii, caret, selection, scrollbar,
  and highlight background/foreground so the editor never keeps a second theme.
- UI text and controls scale with `text_percent / 100` (87, 93, 100, 112, 125).
  GPUI coordinates are logical pixels, so Windows DPI scaling is applied by GPUI
  and must not be multiplied again. Menu button widths and popup positions are
  measured from localized labels (`window.text_system().layout_line`).

### look.json (`look.rs`)

- Path: `RUSTYFILES_LOOK` if non-empty, otherwise two folders above the program
  folder (`<add-ons>\rustypad\<version>\rustypad.exe` → `<add-ons>\look.json`).
- `parse` reads version 1 leniently: unknown fields ignored; unknown bad values
  for optional fields become `None`; `#RRGGBB` / `#RRGGBBAA` required for
  colours; text size rounded and clamped to 75..=125; glass values clamped
  0..=100 with per-field defaults; `glass` kept only with material `glass`;
  missing version treated as 1; unsupported version is an error.
- `LookWatcher` reads the watched file every 500 ms and compares bytes, so
  atomic replacement is always noticed even when size/time match. Missing,
  locked, empty, malformed, or future-version files return no event and keep
  `last_good`. A valid file that resolves to the same appearance causes no
  repaint; `recompute_appearance` compares the full `ResolvedAppearance`.
- Live application never recreates the editor entity; only palette, fonts,
  language, material and title are updated.

### Materials (`materials.rs`)

- `effective_material(requested, black_theme, build, glass_failed)` is pure:
  Black → Solid; Mica/MicaAlt/Acrylic below Windows 11 22H2 (build 22621, or
  unknown build 0) → Solid; Glass failure → Acrylic when supported, else Solid.
- `apply_base` on Windows resets/clears the legacy accent policy from GPUI's
  `Transparent` state, sets the DWM immersive dark-mode attribute to the active
  theme (so light Mica is light), and applies `DWMWA_SYSTEMBACKDROP_TYPE`:
  2 Mica, 3 Acrylic, 4 Mica Alt, 1 none (Solid). GPUI's
  `set_background_appearance` updates its own transparent-clear state.
- HyperGlass: `rf-glass` pinned to RustyFiles commit `d8a815d...`. While
  Starting, base Mica (or Solid without Mica) is kept. Once the engine reports
  `Running`, the DWM backdrop is cleared, GPUI background becomes `Transparent`,
  and `Palette` switches to glass washes. On `Failed`, `rf-glass` is detached
  and Acrylic/Solid is applied. `Drop` and material change detach the engine.
- `rf_glass::set_look` receives frost/tint/refraction/saturation; `surface` is
  applied only as the palette wash strength.
- `vendor/gpui_renderer_d3d11`: official 0.3.0 with `CreateTargetForHwnd(hwnd,
  true)` so GPUI content uses the topmost DirectComposition target, allowing
  `rf-glass` to create the lower (`topmost = false`) glass target; without this
  rf-glass fails with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. This matches
  RustyFiles' `rf-gpui` fork change. Wired via `[patch.crates-io]`.

### CLI (`cli.rs`)

- `--theme <system|light|dark|black>` and `--theme=...`.
- `--lang <code|system>` and `--lang=...`.
- `--open <path>` and `--open=...`; literal `--` ends flag parsing.
- One optional positional path; first wins; empty ignored.
- Known options only consume a following value if it is not flag-like, so
  `--theme --lang ru` does not eat `--lang`.
- Unknown flags ignored: `--name=value` consumes nothing; unknown long
  `--name value` tentatively consumes one non-flag word so a future flag's
  value cannot become a file path; unknown short flags consume nothing. Use
  `--open` or `--` to disambiguate a path after an unknown boolean long flag.

### Settings (`settings.rs`)

- Default `%APPDATA%\rustypad\settings.json`; non-Windows XDG config.
- `RUSTYPAD_CONFIG_DIR` overrides settings path (`<dir>\settings.json`) and
  recovery (`<dir>\recovery`), used by tests and the isolated stand.
- Schema: `appearance` (`follow_rusty_files` default or `local`), `theme`
  (`system|light|dark|black`, used only when local), `word_wrap`.
- Lenient parse: broken/unknown values fall back safely; `appearance` only
  becomes `local` when explicitly `"local"`.
- Legacy 0.1.0 `%APPDATA%\RustyPad\settings.json` (`theme`, `word_wrap`) is
  read as fallback when the new file does not exist; appearance stays Follow,
  so an old local theme never blocks look synchronization. Saving writes only
  the new path; legacy file is left untouched.

### Localization (`i18n.rs`)

All fixed UI strings are `Key` variants with English and Russian arms.
`resolve_language(code, system)` treats `None`/`system` as Windows UI language,
maps `en*`/`ru*` prefixes to supported languages, and returns English for any
unsupported language. File errors are formatted in `read_error_message` /
`save_error_message`; conflict/unsaved/recovery messages have helpers. Native
dialog titles and filter labels are localized by the app and passed into
`file_dialog`. `GetUserDefaultUILanguage` is used on Windows.

### Recovery (`recovery.rs`, `app.rs`)

- Directory: `<RUSTYPAD_CONFIG_DIR>\recovery` when overridden, else
  `%LOCALAPPDATA%\rustypad\recovery` on Windows.
- Snapshot v1 JSON (`RecoveryRecord`): `version` (1), `pid`, `stamp`,
  `saved_at_ms`, `original_path` (optional), `encoding`, `line_ending`, `text`
  (normalized `\n`). File name is canonical
  `recovery-<pid>-<stamp>.json` (plain decimal digits, no leading zeros).
  `read_record` accepts a file only when the name parses canonically and the
  JSON has version 1 with matching `pid`/`stamp`; corrupt, incomplete,
  future-version, mismatched and non-canonical files are ignored and preserved.
  Empty-text records are readable and listed but never offered.
- Writing: `write_record` (used by the timers) and `write_record_synced` (used
  by restore handoff and pre-prompt flush) create `<name>.json.tmp` with
  `File::create` + `write_all` (+ `sync_all` when synced), then rename
  atomically; on failure the temp is removed and the previous final snapshot is
  left untouched. Writes are synchronous on the UI thread in 0.1.0.
- While modified and non-empty, typing marks the snapshot dirty and arms a
  900 ms trailing debounce (`RECOVERY_DEBOUNCE`) plus a single 2 s
  max-interval watchdog (`RECOVERY_MAX_INTERVAL`) that fires once while typing
  continues without a pause (no leading write on the first keystroke).
- `flush_recovery_sync` is called before every unsaved-changes prompt (window
  close and menu New/Open/Exit): it cancels the timers and, if dirty, write
  failed, or the recorded snapshot file is missing, rewrites the snapshot
  synced. `session_path` is updated only after a successful write; failures
  keep any previous known-good path, leave the document dirty and set
  `write_failed`.
- Startup `cleanup_stale_temps_in`: considers only canonical
  `recovery-<pid>-<stamp>.json.tmp` whose PID is dead and not the current
  process. A complete, valid, non-empty dead-owner temp is promoted (renamed)
  when no final exists or the existing final is older; a redundant older temp
  beside a valid final with `saved_at_ms >=` is removed. Partial/corrupt/empty/
  future/mismatched temps, corrupt/future/mismatched finals, live-owner temps
  and unrelated files are preserved. Failures are counted in
  `TempCleanupReport { promoted, removed, failed }`; a non-zero `failed` keeps
  the "Old recovery copy not removed" status warning until the next start.
- Startup offer: `find_recoverable` picks the newest non-empty snapshot whose
  PID is not alive and not the current process. Only one dead snapshot is
  offered per start; siblings are preserved for later starts.
- Restore: `handoff_restore(dir, source, new_record)` first writes and
  `sync_all`-flushes the restored document's own snapshot (current PID/stamp,
  same text/encoding/line ending, `original_path: None`), then checked-removes
  the offered source only if the file still equals `source`. Result
  `RestoreHandoff { new_path, source_removed, source_cleanup_error }`:
  missing/changed source is benign (`false/false`); removal I/O error sets
  `source_cleanup_error` while the restore still succeeds. Empty text or a
  colliding destination path is rejected before touching disk. A handoff write
  failure leaves the dialog open with an inline localized danger error and
  leaves the source, document, editor and session untouched. The restored text
  opens as a new untitled modified document and never overwrites the original
  path.
- Discard: `remove_record_checked` removes only the offered record when it
  equals the offered `RecoveryRecord`; an I/O error keeps the dialog open with
  an inline error; Not Now/Escape keeps the snapshot. `pending_source` tracks a
  source whose cleanup after handoff failed or was missing; the next successful
  snapshot write or clear retries checked removal and reports failures.
- Cleanup on lifecycle: successful save, load, New, discard, or clean close
  clears only this session's snapshot (`remove_record`, re-tracked on failure)
  and any `pending_source`; other instances' or offered/sibling snapshots are
  never touched. No folder-wide deletion exists.
- Surfaced failures (no document text/paths in messages): status bar danger
  label `Recovery copy not saved` / `Копия не сохранена` when modified and
  `write_failed`; `Old recovery copy not removed` / `Старая копия не удалена`
  when cleanup failed (own/pending source, or the startup stale-temp cleanup);
  the unsaved prompt appends `RecoveryCloseWarning` when `write_failed`; the
  recovery dialog shows inline `RecoveryRestoreFailed` / `RecoveryDiscardFailed`.
- `process_alive(pid)` on Windows: `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`
  + `GetExitCodeProcess` (`STILL_ACTIVE == 259`); `ERROR_ACCESS_DENIED` is
  treated as alive (conservative). `pid == 0` is dead. PID reuse, exit code
  259 or access denied can keep a dead snapshot from being offered (never
  overwrite live data).
- Snapshots are the only place document text is stored on disk; they are never
  written to settings, logs, error messages, or the add-on folder.

## File dialogs (`file_dialog.rs`)

0.1.1 (released 2026-12-28) replaced the legacy 0.1.0 `comdlg32`
dialogs (`GetOpenFileNameW`/`GetSaveFileNameW`) with the COM Common Item
Dialogs:

- `IFileOpenDialog` / `IFileSaveDialog` are created with `CoCreateInstance` on
  a dedicated STA thread (`COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE`,
  balanced `CoUninitialize` via `ComGuard`); the UI thread stays free while a
  GPUI background task awaits the result. The owner HWND comes from GPUI
  (`raw-window-handle`); `Show` is modal to the rustypad window.
- Localized title, filter labels and file-name patterns are passed from `i18n`:
  Open has a text-files filter (`*.txt;*.md;*.log;*.csv;*.json;*.toml;*.xml;
  *.yaml;*.yml`) plus All files; Save As has a single All files filter (the
  suggested name already carries `.txt`, so any extension is kept and no
  default extension is forced).
- Options: Open sets `FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST |
  FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR`; Save As sets
  `FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_PATHMUSTEXIST |
  FOS_NOCHANGEDIR | FOS_NOREADONLYRETURN`. Existing Windows dialog defaults are
  preserved (`GetOptions` then `SetOptions`).
- Starting folder: the current document's folder, else Documents (or the
  profile folder as fallback) via `SHGetKnownFolderPath`; `SetFolder` uses
  `SHCreateItemFromParsingName` with the `\\?\` verbatim prefix stripped
  (`\\?\UNC\server\share` → `\\server\share`), because the shell parsing
  function rejects verbatim paths. A folder that cannot be resolved is ignored
  and Windows' default starting folder is used. Save As sets the initial file
  name with `SetFileName`.
- Result: `Show` success → `GetResult` → `IShellItem::GetDisplayName(
  SIGDN_FILESYSPATH)` copied into a `PathBuf` and freed with `CoTaskMemFree`;
  single selection. `pick_open_file`/`pick_save_file` return
  `Result<Option<PathBuf>, FileDialogError>`: user Cancel (including
  `ERROR_CANCELLED`) is `Ok(None)`; COM initialization, thread start,
  `CoCreateInstance`, configuration, non-cancel `Show`, `GetResult` or
  `GetDisplayName` failures return `FileDialogError`, and `app.rs` shows a
  localized modal error (`FileDialogErrorTitle`/`FileDialogErrorMessage`, EN/RU)
  instead of silently doing nothing. New `unsafe` call sites carry `// SAFETY:`
  comments; non-Windows returns `Ok(None)`.
- Features in `Cargo.toml` (`windows` 0.62.2, unchanged version; third-party
  `Cargo.lock` pins unchanged, no new crates; root version 0.1.1):
  `Win32_UI_Shell` + `Win32_UI_Shell_Common` (and `Win32_System_Com`);
  `Win32_UI_Controls_Dialogs` was removed. `Win32_Storage_FileSystem`,
  `Win32_Security` and `Win32_Security_Authorization` are used by
  save/`ReplaceFileW` and its DACL test.

RustyFiles' own Open/Save picker is **not a documented add-on API**: it is a
per-user (HKCU) COM hook (`rustyfiles_dialog.dll`) for `FileOpenDialog`/
`FileSaveDialog` (`IFileOpenDialog`/`IFileSaveDialog`) that forwards to
`rustyfiles.exe --pick <pipe>` (details in `docs/INTEGRATION.md` §3.1). Because
rustypad uses those COM dialogs, the hook intercepts them: with the user's
RustyFiles integration enabled, its picker appears (in the running RustyFiles
process); otherwise the modern standard Windows dialog is shown. Hook bypasses:
`RUSTYFILES_WINDOWS_DIALOG` truthy and `RUSTYFILES_DIALOG_OFF` set (any value)
go straight to the standard Windows dialog; the source-verified hook DLL falls
back to the real Windows dialog if `--pick` fails or times out.

- **No environment mutation.** An earlier draft cleared inherited
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` at startup (`use_default_picker_session`, copied
  from a RustyNotes workaround). Source review showed a normal RustyFiles launch
  does not set those variables for add-on children and clearing them broke
  legitimate environment-isolated instances (the picker escaped to the default
  profile). The clearing was removed: rustypad leaves its environment untouched,
  including `RUSTYFILES_LOOK`, so the picker stays in the launching
  instance/config group. With `--pick` in an isolated config group and no
  running RustyFiles instance in that group, a picker-only RustyFiles process
  starts using that isolated config.
- Live checks on 2026-12-28 (isolated `RUSTYPAD_CONFIG_DIR`, evidence in ignored
  `.agent/reports/live-dialog-*`): hook ON Open EN/RU and Save As EN with the
  RustyFiles picker in the running session (owner disabled while modal,
  foreground picker, Escape closes, owner re-enabled, app alive); hook OFF
  `RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN and
  `RUSTYFILES_DIALOG_OFF=1` Open showing the standard modern Windows `#32770`
  dialog; Save As new `copy.txt` with typed content and overwrite confirm prompt
  (second Enter) on an existing file; selecting an existing file by row + Select
  (`second.txt - rustypad`); Cancel keeping Untitled and restoring focus (typing
  `a` without reactivation produced `*Untitled` and a recovery snapshot);
  Unicode + spaces folder/files (`папка с пробелами и ёлкой`, `первый файл.txt`,
  `второй файл.txt`, Save As `новый файл с пробелами.txt`); recovery snapshot
  created while the Save As picker was open, surviving Escape, kill and restore;
  isolated env variables producing a picker-only RustyFiles process with files
  only in the isolated config and normal sessions untouched.
- Not live-simulated: hook available but `--pick` helper failing (DLL fallback
  is source-verified; simulating it live would require altering the user's
  hook/sidecar, so hook-off live variants stand in); the COM failure modal is
  unit-tested/code-inspected, not injected live; the standard Windows dialog's
  Unicode/spaces path was not separately automated (picker Unicode/spaces and
  CLI/save tests cover Unicode). Manual checks are in the owner's local
  `docs/MANUAL_TESTING.md`.

## File safety (`file_io.rs`)

1. Reading checks metadata first, rejects directories and files >16 MiB
   (`MAX_FILE_SIZE`), applies a hard `take(MAX+1)` cap, detects UTF-32/UTF-16
   BOMs before binary checks, strips UTF-8 BOM, refuses NUL bytes, invalid
   UTF-8, and disallowed control characters, detects dominant line ending
   (CRLF wins ties, default CRLF), normalizes to LF, and records the
   `DiskFingerprint` (raw length, mtime, SHA-256, `resolved_target:
   Option<PathBuf>` — the resolved final path captured at load/save time when
   available — and `logical_target: Option<PathBuf>`; both fields come from the
   same single `resolve_target` call at load, no independent second parent
   resolution). Link resolution failures
   during read (loops, >64 hops) return `ReadFileError::SymlinkLoop`, formatted
   in English and Russian.
2. Writing resolves the logical path to its target (its final `second`
   `ResolvedTarget` supplies both `DiskFingerprint.resolved_target` and
   `logical_target` after save, so both fingerprint fields come from one
   resolution) and verifies the resolved target, then writes and replaces:
   - **Resolution (`resolve_target`)**: `std::path::absolute`, then per loop
     iteration canonicalize the parent folder (following intermediate symbolic
     links and directory junctions), inspect the leaf with `symlink_metadata`,
     and follow a leaf symbolic link via `read_link` (absolute targets used as
     is, relative targets joined to the canonical parent; root-relative joins
     behave like Windows) up to `MAX_SYMLINK_HOPS = 64`. The result is the
     resolved non-link path plus whether an entry exists there, and captures
     `logical_path` (canonical location of the logical path itself without
     following a leaf link) in the same resolution pass. A dangling
     leaf link resolves to its missing target path. Missing parent →
     `ParentMissing`; access denied → `PermissionDenied`; loop/too deep
     (Windows error 1921, Unix `ELOOP`) or >64 hops → `SymlinkLoop`; other
     I/O → `SaveError::Io`. The link itself is never replaced or deleted.
   - **Checks**: `SaveExpectation` (`Absent`, `ConfirmedOverwrite`,
     `Match(fingerprint)`), read-only and directory checks run against the
     resolved target; the logical path is kept in `document.path`, the window
     title, dialogs and error messages (e.g. `ReadOnly()` carries the logical
     link path). `Match` compares the saved `resolved_target` with the current
     resolved path and `logical_target`/`is_retargeted` first: a retargeted link
     (even with identical content, length and mtime) → `ConflictKind::Retargeted`
     — including a link retargeted to a **missing** target, to a directory, or
     with a changed junction parent (review fix: previously
     `DeletedExternally`/`IsDirectory`, which could let "Save Again" create a
     file at an unexpected new target). A deleted file/link (not retargeted) →
     `Conflict(DeletedExternally)`; directory → `IsDirectory`; changed
     length/mtime/SHA-256 → `Conflict(ModifiedExternally)`. `Absent` with an
     existing target → `Conflict(Appeared)`. `ConfirmedOverwrite` accepts an
     existing file or a dangling link (saving through it creates the target
     when the target's folder exists); a missing target folder is
     `ParentMissing`.
   - **Temp file and replace**: a unique sibling temp
     `.name.rustypad-<pid>-<attempt>.tmp` (`create_new`, up to 100 attempts) is
     created in the resolved target's folder, written with `write_all` +
     `sync_all`, and closed. The expectation/resolution is verified again; if
     the resolved target changed in between, the save stops with
     `ConflictKind::Retargeted`. On Windows an existing resolved target is
     replaced with `ReplaceFileW(resolved_target, temp, null, 0, null, null)`
     (flags 0: no `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*`; no backup name;
     temp in the target folder so the same-volume requirement is met). New or
     absent targets (and non-Windows) use `fs::rename(temp, resolved_target)`.
     Failures remove the temp file and leave the target untouched, except the
     explicit `Replace*` errors below.
   - **What `ReplaceFileW` preserves**: creation time, DACL, alternate data
     streams, hidden and system attributes. There is one local Windows
     preservation test, `windows_replace_preserves_hidden_ads_acl_and_creation_time`,
     which asserts hidden and system attributes in addition to DACL (SDDL via
     `icacls` + `GetNamedSecurityInfoW`/
     `ConvertSecurityDescriptorToStringSecurityDescriptorW`), ADS and creation
     time; there is no separate attribute test. It
     also preserves short name/object ID/encryption/compression per the Windows
     documentation, but rustypad does not claim or test EFS/encryption/
     compression/owner/SACL preservation, and EFS detection is still not
     implemented. `ReplaceFileW` breaks hard links: other hard-link names keep
     the old content (documented and tested).
   - **Error mapping**: `ReplaceFileW` Win32 2 → `Conflict(DeletedExternally)`
     (not `ParentMissing`), 5/32/33 → `PermissionDenied`, 1175 →
     `ReplaceRemoveFailed`, 1176 → `ReplaceMoveFailed`, 1177 →
     `ReplaceIncomplete`, anything else → `Io`. 1175/1176/1177 keep the temp
     file (`keeps_temporary_file`) and have explicit English/Russian messages
     stating the possible states honestly: 1175 both names kept; 1176 the temp
     holds the new text and the original may be missing or still old because
     no backup name was requested; 1177 the old file was renamed to an unknown
     name in the same folder and the temp holds the new text. The `Replace*`
     errors store and display the temp path without the Windows
     `\\?\`/`\\?\UNC\` verbatim prefix (`display_path`) and say "temporary
     file" / "во временном файле" (no "next to it"/"рядом"). Other failures
     still remove the temp file.
   - **Best-effort race note**: resolution is repeated just before the replace,
     but a link swap between that final re-check and `ReplaceFileW`/rename
     remains a best-effort race (no handle-relative NT API is used). An
     external content change between the second hash check and `ReplaceFileW`
     is best-effort; the absent-target rename can overwrite a file that
     appeared concurrently; the temp file inherits the folder ACL, so a kept
     1175–1177 temp can be broader than a restrictive target DACL.
   - **Path comparison**: `DiskFingerprint.resolved_target` is compared with
     `same_resolved_path` / the public `same_file_path` after resolving links:
     exact equality first; then, for existing paths, exact `fs::canonicalize`
     comparison (on-disk case and long name instead of an 8.3 alias; distinct
     files in case-sensitive Windows folders stay distinct); if exactly one
     path exists they are different; only when both paths are missing or
     cannot be canonicalized does an ASCII-case-insensitive lexical comparison
     apply as a best-effort fallback.
3. UI save flow opens the conflict dialog for external modifications, deletions,
   appeared files and retargeted links, and carries pending actions through
   save prompts. `ConflictKind::Retargeted` uses its own title
   (`ConflictRetargetedTitle`) and message (`conflict_retargeted_message`, EN/RU)
   with only `Cancel` and `Reload from Disk` (no overwrite button); the message
   states that rustypad did not write to the new target. A Save As retarget race
   for a **different chosen path** shows the localized
   `save_as_retargeted_message` error instead of offering Reload (which would
   load a foreign link target into the current document). The EN/RU strings
   and pure `is_retargeted`/retarget logic are unit/integration tested; the app
   branch (`is_open_document_path`/`handle_save_error`) is code-inspected only,
   the actual race was not injected live, and the Save As retarget race itself
   is not automated. The app's same-document check (`same_as_current_path`)
   uses `file_io::same_file_path`.

## UI (`app.rs`)

- `Editor` entity holds document metadata, editor `Entity<TextareaState>`,
  dialog/menu state, settings, resolved appearance, fonts, language, look
  watcher, `Materials`, recovery state, and focus handles.
- Title bar: 40 px × scale, dynamic brand width, measured menu buttons,
  centered document title with modified dot, 46 px × scale caption buttons using
  `WindowControlArea`. Caption buttons rely on Windows hit-testing; close is
  intercepted via `window.on_window_should_close` for unsaved prompts.
- Menus: in-window overlay; opening focuses root (typing cannot edit behind);
  click backdrop/Escape closes; Settings menu has Appearance (Follow RustyFiles)
  and local theme options with check marks; toggling saves settings and
  re-resolves appearance immediately. Popup/card uses semantic `card` colour.
- Dialogs: `.occlude()`d backdrop, focused card with `rustypadDialog` key
  context (`Enter` confirm, `Escape` cancel), localized titles/messages, scale
  aware wrapping buttons. Recovered dialog keeps snapshot on Escape/Not Now.
  A file-dialog failure (`FileDialogError`) opens a localized modal error
  (`FileDialogErrorTitle`/`FileDialogErrorMessage`); Cancel is not an error. A
  Save As retarget race for a different chosen path shows the localized
  `save_as_retargeted_message` error instead of a Reload option (the branch is
  code-inspected; the race is not injected live or automated).
- Status bar: localized `New document`, cursor position, encoding/line ending
  labels, a danger-coloured recovery warning when a snapshot write or cleanup
  failed (`RecoveryStatusFailed` / `RecoveryCleanupFailed`), localized state.
- Recovery dialog: inline danger-coloured `RecoveryRestoreFailed` /
  `RecoveryDiscardFailed` message inside the card when a Restore/Discard action
  failed; the dialog stays open and the offered snapshot remains for retry.
- Conflict dialog: variants for `ModifiedExternally`, `DeletedExternally`,
  `Appeared` and `Retargeted`. `Retargeted` has its own title/message and only
  `Cancel` + `Reload from Disk` (no overwrite button); saving does not write to
  the new link target.
- Unsaved-changes dialog: message from `i18n::unsaved_message(lang,
  recovery_write_failed)`, which appends `RecoveryCloseWarning` when the latest
  text could not be copied to the recovery folder.
- Window title: `*Name - rustypad` (localized Untitled when no path).
- Menus/dialogs/editor use semantic palette; chrome never hard-codes theme
  colours. Window materials and palette state are synchronized in
  `recompute_appearance`, look poll, glass poll, and appearance settings.

## Testing strategy

- Unit tests: cli, file_io helpers (including `ReplaceFileW` error-code
  mapping 2/5/32/33/1175/1176/1177, `keeps_temporary_file` and
  `display_path` verbatim-prefix stripping), document
  cursor, look parsing/colours/path/watcher, theme priority/palettes/alpha
  composition/glass washes/Black, materials fallback table, settings
  parsing/paths/legacy migration, i18n completeness/fallback/errors/unsaved
  recovery warning/retargeted and `Replace*` strings, `file_dialog` helpers
  (UTF-16/filter buffers, owner handle, verbatim prefix stripping), recovery
  roundtrip/corruption/identity checks/handoff/stale-temp cleanup/liveness.
- Integration tests: `tests/file_io.rs` (35 test functions), `tests/recovery.rs`
  (16; real child processes, byte-identical isolation checks, handoff, stale
  temps, isolated add-on Remove/Update filesystem simulation) and
  `tests/startup.rs` (6). Current suite total on 2026-12-28: `cargo test`
  reports **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6
  `startup`; `--nocapture` prints 11 `SKIP ... Windows error 1314` lines, so
  **127 tests actually executed** locally = 81 unit + 24 `file_io` + 16
  `recovery` + 6 `startup`. **11 file-symlink test bodies skipped locally** on
  the non-admin development machine because Developer Mode is off (Windows
  error 1314; explicit `SKIP`; the helper panics/fails instead of skipping
  when `CI` or `GITHUB_ACTIONS` is set so CI cannot silently pass):
  dangling symlink, deleted symlink, symlink loop, retarget to directory,
  read-only target, retarget to missing, retarget existing, cross-folder
  symlink, relative symlink, Save As over symlink, symlink save; they are not
  counted as verified. The executed `file_io` tests cover junction folder
  following and junction retarget, hard-link alias old content, the single
  Windows `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`, which asserts
  hidden and system attributes plus DACL, ADS and creation time), symlink
  target/relative-chain save, cross-folder symlink save (link in one folder,
  target in another: target updated, no temp debris beside the link, plus Save
  As over it), Save As over a symlink, retargeted-link conflicts (retarget to
  existing, missing or directory target; with identical metadata), deleted
  symlink, read-only target behind a symlink, dangling-link policy and symlink
  loop (read and save). Junction retarget, hard-link and `ReplaceFileW`
  DACL/ADS/hidden/system/creation-time checks ran and passed locally; the 11
  skipped symlink bodies are not verified locally. They did not skip in CI:
  public CI run `52206337057` and release build job `161450786533` both passed
  `cargo test --locked`, and the helper fails closed under `CI`/`GITHUB_ACTIONS`
  (inferred from the passing jobs because raw CI logs require GitHub sign-in).
  A local symlink-capable (Developer Mode/elevated) run remains optional. Full
  `check.bat` (`RUSTYPAD_NO_PAUSE=1`)
  passed on 2026-12-28 (fmt `--check`, check, clippy `-D warnings`, tests,
  debug + release builds, `cargo audit` 0.23.0 exit 0 with two allowed
  unmaintained-crate warnings). Independent review: round 1 on base `50229b4`
  **APPROVE WITH FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target
  bug, MEDIUM stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the
  full v0.1.1 candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH;
  documentation/wording findings plus optional LOW fingerprint hardening); all
  findings addressed, final delta re-review confirmed before the local commit;
  residual risk limited to the 11 symlink bodies that could not execute
  locally. `save_as_retargeted_message` EN/RU strings and the pure
  `is_retargeted`/retarget logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the Save As retarget race itself is
  not automated. `test-recovery-e2e.bat` passed 8/8 (`E2E_RECOVERY_OK`); local
  package `dist\rustypad-0.1.1-x64.zip` (re-ran 2026-12-28: 6,579,126 bytes,
  SHA-256 `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z) must never be used as
  catalog provenance; the earlier 6,579,007-byte `07595d81...f7f9967` local
  build is historical. Catalog tests with the updated entry passed (13/13
  `addons_page`, 1/1 `who_made_an_addon` at `fc23e843`); catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9) and
  the catalog now lists 0.1.1 (experimental). Fresh upstream check 2026-12-29:
  `main` = `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237);
  `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut rule
  (no impact on rustypad); releases API rate-limited (403), latest stable/
  prerelease not re-queried on 2026-12-29.
- 0.1.1 file-dialog live checks (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`,
  evidence in ignored `.agent/reports/live-dialog-*`): hook ON Open EN/RU +
  Save As EN opened the RustyFiles picker in the running session with owner
  modality and Escape/re-enable; hook OFF (`RUSTYFILES_WINDOWS_DIALOG=1` Open
  EN/RU + Save As EN, `RUSTYFILES_DIALOG_OFF=1` Open) showed the standard
  modern Windows `#32770` dialog; Save As new `copy.txt` and overwrite confirm
  prompt; opening an existing file by selecting its row; Cancel restoring owner
  focus (typing worked and created a snapshot); Unicode + spaces folder/files;
  recovery snapshot created while the Save As picker was open and restored
  after kill; isolated `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE` spawning a picker-only RustyFiles process that
  wrote only in the isolated config and left normal sessions untouched
  (proving the environment is not cleared). Source-verified but not
  live-simulated: hook available with failing helper (DLL falls back to the
  real Windows dialog); COM failure modal covered by unit tests/code
  inspection; standard Windows dialog Unicode/spaces not separately automated.
- Isolated stand (2026-12-28; local fixture, not the published 0.1.1 package):
  public v0.1.0 install via HTTPS entry, Open with unsaved text/snapshot; local
  update simulation 0.1.0 → 0.1.1 using the local ZIP (installed.json 0.1.1,
  old folder removed, settings.json bytes and recovery preserved); Open 0.1.1
  with recovery offer/restore; Remove while 0.1.1 ran with unsaved text;
  standalone extracted 0.1.1 restore + Unicode/space save; look.json live
  follow after update (dark 27,27,27 → light 255,255,255 within ~1.3 s without
  `RUSTYFILES_LOOK`). The full `test-addon-lifecycle.bat` was not run end to
  end; a real public 0.1.0 → public 0.1.1 update (and public HTTPS
  install/live look/Remove with the published 0.1.1 package) remains untested.
- Default-editor/Settings integration is not implemented: the RustyFiles
  add-on contract has no generic add-on settings page or editor role; the
  manual `text_editor_path` workaround/limitations and required upstream
  enhancement are in `docs/INTEGRATION.md` §3.2.
- Scripts: `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`) drives the
  built `rustypad.exe` with real Win32 window messages in an isolated `%TEMP%`
  config (8 checks, `E2E_RECOVERY_OK`); it requires an interactive Windows
  desktop and is not in `check.bat`/CI. `test-addon-lifecycle.bat` is an
  owner-guided isolated Remove/Update simulation under `dist\test-addon` with a
  JSON report (full interactive flow needs owner clicks).
- CI/release verification: `cargo fmt`, check, clippy, tests, release build,
  pinned `cargo-audit` 0.23.0 in `.github/workflows/ci.yml`; `release.yml`
  (build + publish jobs) YAML/AST/mock-tested locally and then verified live on
  the clean-history public repo `thebefast6239/rustypad` (2026-12-27): CI run
  `52125419364` success, Release run `52125424062` both jobs success, release
  `v0.1.0` published with 4 assets by `github-actions[bot]`; final catalog
  entry/patch generated (script fixes `0635357` + `073a5c4`) and upstream
  `addons_page` tests passed 13/13 at `f93bce69` and `c34d2e7c` (earlier 13/13
  at `fc08c41`); public HTTPS install/Open/live look/Remove + recovery verified
  in an isolated RustyFiles copy.
- Verification performed by the agent with real windows: visual captures of
  light/dark/Black/Russian/scaling/menus/dialogs; live look changes with text
  preserved; real materials (Mica, Mica Alt, Acrylic, HyperGlass) and fallback
  transitions; real isolated RustyFiles install/open/theme/accent/text
  size/material live sync/remove/update simulation; forced-remove recovery; and
  the public HTTPS run (see above). The recovery status-bar warnings and inline
  dialog error visuals, the interactive lifecycle flow and the real-process E2E
  script are recorded separately in `docs/PROJECT_STATUS.md`.
- Not covered automatically: headless GPUI UI tests, physical keyboard/clipboard
  automation, DPI 125/150% manual display checks, version-to-version update via
  a second public release, full interactive lifecycle flow, forced GPU
  failure/old-Windows runtime fallback, ARM64, and the live file-dialog matrix
  (hook ON/OFF, RustyFiles running/not, picker file selection) which is done
  through manual/automated screen checks rather than `cargo test`.

## Known limits (0.1.0 and 0.1.1 released; catalog now lists 0.1.1)

- Single window/document; no tabs, find/replace, line numbers, or recent files
  (planned for 0.2.0 only; not implemented in 0.1.1).
- UTF-8 only; 16 MiB read cap; whole document in memory. Saves are not capped
  at 16 MiB (refusing Save could block saving an open document and risk loss;
  a streaming/raised-limit feature is separate).
- Saving (0.1.1): symbolic links and junctions are resolved and their
  target is updated; existing Windows targets use `ReplaceFileW`, whose single
  preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`) asserts
  hidden and system attributes plus DACL, ADS and creation time. Hard links are
  broken by `ReplaceFileW` (other hard-link names keep the old content).
  `resolve_target` captures `logical_path` in the same pass, so
  `DiskFingerprint.resolved_target` and `logical_target` come from one
  resolution (load: one `resolve_target` call; after save: the final `second`
  `ResolvedTarget`), with no independent second parent resolution.
  EFS/encryption/compression/owner/SACL preservation is
  not claimed or tested; EFS detection is not implemented. Read-only targets
  (including targets behind a link) are refused. A retargeted link (including
  to a missing target or directory) is `Retargeted`; reading a symlink loop has
  a localized error; a Save As retarget race for a different chosen path shows
  `save_as_retargeted_message`, not Reload (strings and pure retarget logic are
  tested; the app branch is code-inspected only, the race was not injected
  live and is not automated). Resolution is repeated just before
  the replace, but a swap between the final re-check and `ReplaceFileW`/rename
  remains a best-effort race (no handle-relative NT API); an external content
  change between the second hash check and `ReplaceFileW` is best-effort; the
  absent-target rename can overwrite a concurrently appeared file; the temp
  inherits the folder ACL (kept 1175–1177 temps can be broader than a
  restrictive target DACL). `same_file_path` compares existing paths by exact
  canonical final path (on-disk case and long name instead of an 8.3 alias;
  distinct files in case-sensitive folders stay distinct), treats differing
  existence as different, and uses an ASCII-case-insensitive fallback only when
  both paths are missing or cannot be canonicalized. **11 file-symlink test
  bodies** skip locally on the non-admin machine (error 1314; never report
  them as verified locally); junction retarget, hard-link and `ReplaceFileW`
  metadata tests ran locally; the public CI and release build test jobs
  passed and the helper fails closed under `CI`/`GITHUB_ACTIONS`, so they ran
  in CI (inferred; raw CI logs require GitHub sign-in). The
  `Replace*` messages show the temp path without the `\\?\` prefix. The 0.1.0
  release itself still used rename (replaced links and lost these attributes).
- File dialogs (0.1.1): Open/Save As use COM
  `IFileOpenDialog`/`IFileSaveDialog`. RustyFiles' own picker appears only when
  the user's per-user RustyFiles integration hook is enabled (not a documented
  add-on API); otherwise the modern Windows dialog is shown. Failures other
  than Cancel show a localized modal error. rustypad does **not** modify its
  environment: `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` are inherited unchanged so
  the picker stays in the launching instance/config group (an isolated group
  with no running instance starts a picker-only RustyFiles process using that
  isolated config). Live checks covered hook ON/OFF, EN/RU, Save As
  new/overwrite, selecting an existing file by row, Cancel/focus, Unicode +
  spaces, recovery during an open dialog and isolated-env routing; not
  live-simulated: hook available but its helper failing (source-verified DLL
  fallback), injected COM failure (unit-tested path), standard Windows dialog
  Unicode/spaces separately. The 0.1.0 release used legacy `comdlg32` dialogs,
  which the hook did not intercept.
- **No RustyFiles Settings page or default-editor integration in 0.1.1.** The
  add-on contract has no generic add-on settings/actions/editor registration;
  settings are hardcoded for five first-party add-ons and
  `has_settings("rustypad")` is false. The existing
  Settings → System → Tools → Text editor (F4) path is a manual workaround with
  limitations (installed copies only via `current` junction; requires the
  user's action; multi-select opens only the first file; no theme/lang args).
  A desired toggle requires upstream changes (see `docs/INTEGRATION.md` §3.2).
- Orphaned sibling save temp files (`.name.rustypad-<pid>-<attempt>.tmp`) can
  remain after a crash before rename; they may hold the newest bytes. They are
  also kept deliberately on `ReplaceFileW` errors 1175/1176/1177 because the
  message points the user to that file. They are left in place rather than
  auto-deleted; recovery snapshots are the primary protection.
- External file changes detected on save, not watched continuously.
- Save As relies on Windows' overwrite prompt for existing chosen paths.
- Recovery: up to ~900 ms of typing after a pause, or up to ~2 s during
  continuous typing, can be lost on forced termination (the 2 s watchdog is
  armed only on the first change of a typing streak). Periodic timer writes do
  not call `sync_all` (weaker power-loss durability than document save; forced
  process termination is safe); restore handoff and pre-prompt flushes use
  `sync_all`. Writes serialise and write the whole document JSON synchronously
  on the UI thread (large 16 MiB documents may cause jank; not benchmarked).
  PID reuse, exit code 259 or access denied are treated as alive (snapshot not
  offered, never overwritten). Partial or invalid dead-owner temp files are
  preserved indefinitely. A persistent snapshot delete failure can leave a
  stale copy offered later (warning shown); a restore handoff write failure
  blocks restore until fixed (source kept); a startup cleanup failure warning
  lasts until the next start.
- No code signing; unsigned binaries. Public releases `v0.1.0` (tag
  `31ceda6`, 2026-12-27) and `v0.1.1` (tag `v0.1.1` =
  `2f5f72737cc555e216760d1d3a391a53a1496925`, 2026-12-28, id `500278352`,
  4 assets by `github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256
  `dafd1863...0a1c6e`) exist; local `main` is 3 docs commits ahead of
  `origin/main` (`0168aa1`, `be6283e`, `b679e91`). `rustypad` 0.1.0 was listed
  in upstream `addons.json` as a community add-on marked `experimental`: PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged
  2026-12-27T21:05:44Z (merge commit `c4f5c954`; maintainer commit `471d0a4c`
  reformatted spacing/apostrophes only; 24th of 25 entries at verified `main`
  `fc23e843`/`b7be8850`, last `dockplay`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; only `addons.json`, +9/-9;
  maintainer comment 2026-12-28T15:09:04Z); the catalog now lists 0.1.1
  (experimental; 29 entries at 2026-12-29 `main` `fecd741`, `rustypad` index
  23, last `rustytree`, entry equal to `dist/addons-entry.json`).
- ARM64 not built/verified; only x64 packaged.
- HyperGlass stays `Starting` while the window is hidden, minimised, or fully
  covered (rf-glass design); it starts once visible and falls back if it fails.
- Upstream `rf-app` catalog tests passed with the final regenerated
  public-release 0.1.0 entry at `f93bce69` and `c34d2e7c` (13/13 each,
  `who_made_an_addon` 1/1 each; earlier 13/13 at `fc08c41`); the entry was
  merged via PR #7018 and upstream `main` at `fc23e843` still has 25 entries
  (rustypad 24th). The tests are generic catalog/list/search/logo/locale checks
  and do not assert rustypad-specific URL/SHA-256/size (those come from release
  verification and `prepare-addon-entry.ps1`). For 0.1.1, replace the existing
  entry (the rewritten/fixed script does this; the 0.1.1 live run exited 0 and
  upstream catalog tests with the updated entry passed 13/13 `addons_page` and
  1/1 `who_made_an_addon` at `fc23e843`, 2907/2919 filtered out); PR #7111 is
  merged (2026-12-28T15:08:44Z, merge commit `9af80104`) and 0.1.1 is listed in
  the catalog (29 entries at 2026-12-29 `main` `fecd741`, `rustypad` index 23,
  last `rustytree`, entry equal to `dist/addons-entry.json`), while public
  HTTPS 0.1.1 install/live look/Remove and a real public update remain
  unverified.
- Real version-to-version update through a second public release is untested
  (only local same-bytes simulations and the 2026-12-28 isolated stand update
  using the local 0.1.1 ZIP exist). A real public 0.1.0 → 0.1.1 update (and
  public HTTPS install/live look/Remove with the published 0.1.1 package) is
  pending now that 0.1.1 is released.
- The RustyFiles contract has no generic add-on "open this selected file" API
  and no default-editor integration; Settings → File types can pass a path,
  but stores versioned absolute paths. RustyFiles' own Open/Save picker is
  likewise not a documented add-on API (see "File dialogs" above); its COM hook
  is available to apps using `IFileOpenDialog`/`IFileSaveDialog`.
