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

## Architecture map

- `src/app.rs` — `Editor` GPUI view (single window, single document). Holds
  `Document`, `Entity<TextareaState>`, modified flag, dialogs/menu state
  (including the localized `FileDialogError` modal and the Save As retarget
  error), `Settings`, resolved appearance/fonts/language, `LookWatcher`,
  `Materials`, `RecoveryState` and focus handles. Do not split by rewriting
  stable code.
- `src/look.rs` — pure look.json parsing/watcher. `src/theme.rs` — appearance
  priority, semantic palettes, `glass_washes`, font resolution,
  `apply_component_theme`. `src/materials.rs` — DWM + HyperGlass controller.
  `src/settings.rs`, `src/recovery.rs`, `src/file_io.rs`, `src/document.rs`,
  `src/cli.rs`, `src/i18n.rs`, `src/file_dialog.rs`, `src/assets.rs`.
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
  manual/real captures. Do not claim GUI checks you did not perform. A real
  process window-message script exists for recovery (`test-recovery-e2e.bat`),
  not for general UI review.
- Recovery writes serialise and write the whole document JSON synchronously on
  the UI thread every ≤2 s while typing/paused (large 16 MiB documents may
  jank; not benchmarked).
- Single window/document; 0.1.0 was listed in RustyFiles first (experimental,
  PR #7018 merged 2026-12-27; 24th of 25 entries at `fc23e843`/`b7be8850`),
  and the catalog now lists **0.1.1** (experimental) after PR #7111 merged
  2026-12-28T15:08:44Z (merge commit `9af80104`; fresh 2026-12-29 upstream
  `main` `fecd741a`, 29 entries, `rustypad` index 23, last `rustytree`).
  **0.1.1 — Fixes and integration** is released (tag `v0.1.1` = `2f5f727` on
  `main`; public CI run `52206337057` success; release run `52209788540` both
  jobs success; release id `500278352`, published 2026-12-28, 4 assets by
  `github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`; the
  RustyFiles catalog now lists 0.1.1 — catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged by
  maintainer `gelenmedya` on 2026-12-28T15:08:44Z, merge commit
  `9af801044d017ae152193ebc77310580fc39a352`, only `addons.json` +9/-9): RustyFiles-style COM file dialogs
  (`IFileOpenDialog`/`IFileSaveDialog`, `FileDialogError` localized modal error
  on failure, Cancel = `Ok(None)`, optional RustyFiles picker via its per-user
  hook when enabled, standard Windows dialog otherwise; **no environment
  mutation** — `RUSTYFILES_CONFIG_DIR`/`RUSTYFILES_INSTANCE`/
  `RUSTYFILES_MULTI_INSTANCE`/`RUSTYFILES_LOOK` inherited unchanged, the
  earlier clearing was removed) and symlink-aware/`ReplaceFileW` save safety
  (retargeted-link conflict dialog has only Cancel + Reload from Disk; Save As
  retarget race for a different path shows `save_as_retargeted_message`, whose
  strings/pure retarget logic are tested while the app branch is code-inspected
  only and the race is not automated; `resolve_target` captures `logical_path`
  in the same pass so both fingerprint fields come from one resolution);
  locally tested (`cargo test --locked` reports 138 passed = 81 unit + 35
  `file_io` + 16 `recovery` + 6 `startup`; 127 tests actually executed locally;
  11 file-symlink test bodies skip locally and are not counted as verified
  locally — the fail-closed helper plus passing CI `52206337057` and release
  build job `161450786533` mean they ran in CI, inferred because raw CI logs
  require GitHub sign-in). Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
  BLOCKER/HIGH), round 2 on the full candidate **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit. Tabs/find-replace/line numbers and the rest of the
  Everyday comfort features are planned for **0.2.0 only** and not implemented
  in 0.1.1. RustyFiles has no generic add-on settings/editor contract
  (`has_settings("rustypad") == false`); a Settings page / "default text
  editor" toggle requires upstream changes and is not implemented in 0.1.1
  (manual `text_editor_path` workaround only).
- Windows DPI 125/150%, physical Cyrillic/IME and real drag/snap remain manual
  checklist items unless explicitly verified.
- Local GPUI renderer patch is required for HyperGlass on official GPUI 0.3.0;
  revisit on any GPUI update.
