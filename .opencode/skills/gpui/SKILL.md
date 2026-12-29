---
name: gpui
description: How rustypad uses GPUI 0.3.0, gpui-component 1.1.0, state, events, themes and editor preservation; how to verify real APIs before coding.
---

# GPUI and gpui-component in rustypad

Use for any UI, editor state, event, theme, focus, window or API change.

## Actual stack (verified from Cargo.toml / Cargo.lock)

- Rust `1.100.0`, edition 2024, `x86_64-pc-windows-msvc`, pinned in
  `rust-toolchain.toml`.
- `gpui = "=0.3.0"` (default-features off, feature `windows-manifest`),
  `gpui_platform = "=0.3.0"` from crates.io.
- `gpui-component = "=1.1.0"` used only for the multiline editing engine:
  `gpui_component::input::{Textarea, TextareaState}` plus edit actions. Chrome
  (title bar, menus, status bar, dialogs, palette) is rustypad's own.
- `rf-glass` pinned git dependency from RustyFiles rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (`hyperglass` skill).
- `gpui_renderer_d3d11` 0.3.0 vendored under `vendor/gpui_renderer_d3d11` with
  one-line `CreateTargetForHwnd(hwnd, true)` change via `[patch.crates-io]`.
- `windows` 0.62.2 direct dependency for Win32/DWM/registry/dialogs.
- Local registry sources exist under
  `~/.cargo/registry/src/index.crates.io-*/gpui-0.3.0/` and
  `gpui-component-1.1.0/`; pinned RustyFiles checkout under
  `~/.cargo/git/checkouts/rustyfiles-*/d8a815d/`.

## Architecture map (0.1.2, 2026-12-29)

- `src/app/mod.rs` + `src/app/render.rs` — `Editor` GPUI view/state and
  painting split in M1. Single window with **multiple document tabs**
  (`src/workspace.rs`): per-tab `Document`, `Entity<TextareaState>`, modified
  flag, encoding/fingerprint, recovery, find state, cursor/scroll; dialogs/menu
  state (file-dialog error, Save As retarget error, encoding chooser, recovery
  snapshots manager, Editor Font, session notice), `Settings`, resolved
  appearance/fonts/language, `LookWatcher`, `Materials`, `RecoveryState`, F10
  menu keyboard, accessibility roles/focus rings, focus handles. Do not split
  further by rewriting stable code.
- Pure/logic modules: `src/workspace.rs` (tab policy), `src/find.rs`
  (case/Unicode whole-word/replace), `src/encodings.rs` (UTF-16/legacy
  code pages via Windows API), `src/gutter.rs`, `src/fonts.rs`,
  `src/recent.rs`, `src/session.rs` (metadata-only sessions), `src/look.rs`,
  `src/theme.rs`, `src/materials.rs`, `src/settings.rs`, `src/recovery.rs`,
  `src/file_io.rs`, `src/document.rs`, `src/cli.rs`, `src/i18n.rs` +
  `src/locales/*.json` (49 languages), `src/file_dialog.rs`,
  `src/associations.rs`, `src/assets.rs`.
- Keep pure decisions outside GPUI window code where practical so they remain
  unit-testable without creating a window.

## State and live update rules (critical)

- Appearance changes (look update, theme settings, material sync) must never
  recreate the `Editor` entity or call `TextareaState::set_value`; they only
  update palette, fonts, component theme, language strings, window title,
  material and schedule polling. This preserves document text, selection,
  cursor, modified state and Undo/Redo.
- `InputEvent::Change` subscription updates `modified`, window title and
  recovery schedule. Recovery state (`RecoveryState` in `src/app.rs`) marks
  dirty and arms a 900 ms trailing debounce plus a single 2 s max-interval
  watchdog while typing continues (no leading write on the first keystroke).
  Before every unsaved prompt `flush_recovery_sync` cancels timers and writes
  the snapshot synced when dirty/failed/missing. `clear_recovery_sync` removes
  only the current session's own snapshot path (checked/tracked on failure) and
  any pending handoff source — never sibling/offered snapshots. Restore failure
  keeps the recovery dialog open with an inline danger error
  (`RecoveryDialogError::RestoreFailed`/`DiscardFailed`).
- Look watcher polls every 500 ms (byte compare); glass polls 50 ms while
  starting, 500 ms running; recovery timers 900 ms trailing + 2 s max interval.
- Status bar can show a danger-coloured recovery warning
  (`RecoveryStatusFailed` / `RecoveryCleanupFailed`); the unsaved dialog uses
  `i18n::unsaved_message(lang, recovery_write_failed)`. All are semantic-palette
  `danger` colour.
- Menus/dialogs use semantic `Palette` from `theme.rs`; key contexts:
  `rustypadDialog` (`src/app.rs::DIALOG_CONTEXT`) with Enter confirm / Escape
  cancel; backdrop `.occlude()`; focus returns to editor.
- Dialog scale/measure: buttons wrap with scale-aware max width; menus measure
  localized labels via `window.text_system().layout_line` and dynamic brand
  width.
- `apply_component_theme` must resync component colours, mono/UI sizes
  (scaled by `text_percent / 100`), caret, selection, scrollbar and highlight
  after every palette change.
- Window title bar: 40 px × scale, 46 px × scale caption buttons using
  `WindowControlArea`; close intercepted by `window.on_window_should_close` for
  unsaved prompts. GPUI coordinates are logical pixels; Windows DPI is handled
  by GPUI — never multiply by DPI again.
- Status bar 28 px; text sizes 87/93/100/112/125% via `text_percent`.

## API verification policy (mandatory)

Before using an unfamiliar or changed API:
1. Inspect the exact local source in Cargo registry/git checkout (grep for
   `pub fn`/struct fields/traits).
2. Confirm the crate version in `Cargo.lock`; check Cargo features actually
   enabled in `Cargo.toml`.
3. For missing local sources, check official docs/repository for that exact
   version; no guessing from memory or latest main.
4. Prefer a minimal compile check or existing unit test that proves usage.
5. Never update dependencies just to use a new API without an explicit task,
   reason and tests.

## Build and check commands

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
```

## Known limitations / cautions

- No headless UI test harness; pure logic has unit tests and visual checks are
  manual/real captures. Do not claim GUI checks you did not perform. Real
  process window-message scripts exist: `test-recovery-e2e.bat` (11 checks),
  `test-tabs-e2e.bat` (11 checks), `test-ui-e2e.bat` (25 checks: F10
  menus/settings, Select All refocus, find/replace, look language de→fr live +
  font dialog keyboard, recovery manager, session notice UIA Escape); they
  need an interactive desktop and are not in `check.bat`/CI.
- Recovery writes: whole-document JSON timers on the UI thread every ≤2 s while
  typing/paused, but writes **>2 MiB run on a background thread** (0.1.2).
  Large-doc modified mode >16 MiB; long-line wrap guard >40 KB.
- **0.1.2 — Everyday comfort and full localization — is a local release
  candidate** (2026-12-29; version 0.1.2 in `Cargo.toml`/lock/rc; bump
  `4795261`; final code HEAD `73584a0`; all commits local, **not pushed,
  tagged, published or cataloged**). Latest public release/catalog remains
  **0.1.1** (tag `v0.1.1` = `2f5f727`; catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged
  2026-12-28T15:08:44Z; catalog lists 0.1.1 experimental). Fresh upstream
  check 2026-12-29T17:54–17:58Z: `main`
  `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`, `addons.json` 145,025 B, 34
  entries, `rustypad` index 23 unchanged 0.1.1 with `locales.zh-Hans`, no
  `uninstall`; no generic settings/editor API; no upstream uninstall gate;
  Releases API unavailable.
- 0.1.2 GPUI/UI facts: multi-document tabs (`src/workspace.rs`); custom line
  number gutter default ON (`src/gutter.rs`); find/replace panel per tab
  (`src/find.rs`, wraps at narrow scaled sizes); Editor Font dialog
  (`src/fonts.rs`) with Follow/Custom, preview, search and keyboard; recovery
  snapshots manager modal (5-row paging, live/dead rows, identity-checked
  Delete with Cancel primary, Tab cycle, focus rings, a11y roles); session
  restore metadata-only (`src/session.rs`) + dismissible notice strip; F10
  menu keyboard; Space activation on key-up (avoids `WM_CHAR` leak);
  structured notices retranslate open dialogs live; 49 languages embedded
  (`src/locales/*.json`) with `look.json` language live; RTL text shaped but
  **layout stays LTR** (crates.io GPUI 0.3.0 lacks `set_layout_rtl`); native
  file dialogs keep open-time language; no per-script font stacks (DirectWrite
  fallback verified in QA for CJK/Indic/Khmer/Thai/Arabic/Hebrew/Persian/
  Armenian/Georgian/Greek); contrast tests pass essentials with documented
  Light/Dark tertiary exceptions; GPUI limits: no ARIA live/hidden/disabled, no
  global Tab traversal, modal background not hidden, no Alt mnemonics, no High
  Contrast adaptation.
- 0.1.2 local checks (2026-12-29): `check.bat` exit 0; `cargo test --locked`
  reports 480 passed (355 lib + 17 encodings + 41 file_io + 10 language + 10
  recent + 16 recovery + 7 session + 8 settings + 11 startup + 5
  theme_contrast), 11 file-symlink bodies skip locally (`Windows error 1314`;
  469 executed; public CI not yet run for 0.1.2). **Final QA on the 0.1.2 build
  (HEAD `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects** — final E2E tabs 11/11, recovery 11/11, UI E2E 25/25
  (`E2E_UI_OK`, no flakes/retries); **de-DE discard recheck 9/9**
  (`Nicht jetzt | Löschen | Wiederherstellen`, `Löschen` == ButtonDelete; Not
  Now keeps snapshot/original; Löschen removes snapshot, leaves original;
  fits at 125%; fr-FR `Supprimer` spot-check PASS; no missing glyphs);
  **startup/Open error real GUI checks 28/28** (single missing path
  Enter/Escape/OK/WM_CLOSE/X; multi-path both orders, valid tab clean, one
  localized error, modal WM_CLOSE ignored, dismiss keeps doc editable, Don't
  Save exits 0 original unchanged; RU quick pass; native File→Open dialog
  failure not automated, in-session message path covered by multi-path batch
  error + structured-notice tests, body verified visually not as UIA text
  node). GUI QA passed keyboard/a11y after fixes, 49 languages (22/22
  scenarios, 49/49 smoke, 19 layouts, live switches), find wrap 28/28. Curated
  18 owner screenshots staged in local `dist\screenshots-0.1.2\`; tracked
  `docs/screenshots/` remain 0.1.1 until approved. M7 syntax highlighting +
  Markdown preview **deferred to 0.1.3** (no code).
- 0.1.1 history: COM dialogs + optional picker (no env mutation); symlink-aware
  `ReplaceFileW` save safety; review rounds 1/2 **APPROVE WITH FIXES** (no
  BLOCKER/HIGH), findings addressed, delta re-review confirmed; 138 tests
  reported / 127 local; 11 symlink tests ran in CI per fail-closed helper.
- Windows DPI 125/150%, physical Cyrillic/IME, screen-reader speech and real
  drag/snap remain manual checklist items unless explicitly verified.
- Local GPUI renderer patch is required for HyperGlass on official GPUI 0.3.0;
  revisit on any GPUI update.
