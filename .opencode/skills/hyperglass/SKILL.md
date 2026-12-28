---
name: hyperglass
description: Real HyperGlass integration through pinned rf-glass, DirectComposition renderer patch, material lifecycle, fallbacks and verification limits.
---

# HyperGlass and window materials

Use when touching materials, `rf-glass`, DirectComposition, GPUI transparency,
window lifetimes, or when verifying Mica/Mica Alt/Acrylic/Solid/HyperGlass.

## Real sources and pins

- `rf-glass` = git dependency on `gelenmedya/rustyfiles` rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` (Cargo.lock version reports
  `1.3.5-beta.2`). Do not float to `main`; update only by explicit task with
  compatibility review/tests.
- Local source for verification:
  `~/.cargo/git/checkouts/rustyfiles-*/d8a815d/crates/rf-glass/src/`.
- `gpui_renderer_d3d11` 0.3.0 vendored at `vendor/gpui_renderer_d3d11` with one
  line in `src/directx_renderer.rs`:
  `comp_device.CreateTargetForHwnd(hwnd, true)` (official crate had `false`).
  This makes GPUI's content the topmost DirectComposition target so `rf-glass`
  can create its own target with `topmost = false` behind it; without it
  `rf-glass` fails with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. The
  documented change matches RustyFiles' `rf-gpui` fork. Apache-2.0 license kept
  in `vendor/gpui_renderer_d3d11/LICENSE-APACHE`; see `THIRD_PARTY_NOTICES.md`.
  Revisit only when upstream GPUI no longer needs it.
- Upstream note (fresh audit 2026-12-28 verified `main` `fc23e843`,
  "rustyfiles 1.3.5-beta.3"; 15 commits since `b7be8850` with zero net `.rs`
  changes; `rf-glass` source unchanged; follow-up check 2026-12-28T03:09:52Z
  found the same `main`, 0 commits since; earlier checks 2026-12-27 `b7be8850`,
  `fc08c41`, catalog follow-up `f93bce69`/`c34d2e7c`; also fresh check
  2026-12-29 `main` `fecd741a`): rustypad was listed in the RustyFiles add-on
  catalog as 0.1.0 first (community, experimental; PR #7018 merged 2026-12-27),
  and the catalog now lists **0.1.1** (experimental) after PR #7111 merged
  2026-12-28T15:08:44Z. 0.1.1 is publicly released (tag `v0.1.1` = `2f5f727`; public CI run
  `52206337057` success; release workflow run `52209788540` both jobs success;
  release id `500278352`, 4 assets by `github-actions[bot]`, ZIP 6,575,782
  bytes, SHA-256 `dafd1863...0a1c6e`); its updated catalog entry/patch were
  generated from the real release and upstream catalog tests passed (13/13
  `addons_page`, 1/1 `who_made_an_addon`); catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (title `rustypad
  in the add-on list is 0.1.1`, head `5627d0a`, base `fc23e843`, only
  `addons.json` +9/-9) was merged 2026-12-28T15:08:44Z (merge commit
  `9af80104`), so the catalog lists 0.1.1 (experimental); fresh 2026-12-29
  upstream `main` `fecd741a` has 29 entries, `rustypad` index 23, last
  `rustytree`, entry equal to `dist/addons-entry.json`; `docs/addons.md` gained
  a Start-menu shortcut rule (no impact on rustypad); releases API rate-limited
  (403), stable/prerelease not re-queried on 2026-12-29.
  `rf-gpui` pin unchanged (`99997d0a...`). Earlier `crates/rf-glass/src/engine.rs`
  changed +63/-7 since `11c2033` (Windows 10/Dock glass internals, no public
  API change, not in our pinned rev; rustypad targets Windows 11 and falls back
  on failure). Keep the pin `d8a815d`; do not update automatically; treat as a
  separate dependency task with material tests.

## Verified rf-glass API used by rustypad (`src/materials.rs`)

- `rf_glass::attach(hwnd: isize, dark: bool) -> bool`
- `rf_glass::set_look(LookParams { frost, tint, refraction, saturation })`
  (`surface` is NOT passed to rf-glass; rustypad applies it as its own wash via
  `theme::glass_washes`).
- `rf_glass::set_flat_maximized(true)`
- `rf_glass::set_freeze_when_behind(false)`
- `rf_glass::set_freezable(hwnd, true)` after successful attach
- `rf_glass::state(hwnd) -> GlassState::{Off, Starting, Running, Failed(String)}`
- `rf_glass::set_dark(hwnd, dark)` on theme change while attached
- `rf_glass::detach(hwnd)`
- `rf_glass::shown(hwnd)` when first observed Running

## Material decision and lifecycle (`src/materials.rs`)

- Pure `effective_material(requested, black_theme, build, glass_failed)`:
  - Black theme → always `Solid` (opaque `#000000`, no materials/glass).
  - `Mica`/`MicaAlt`/`Acrylic` require Windows 11 22H2+ (`build >= 22621`;
    unknown build `0` treated as capable and DWM call decides); below that →
    `Solid`.
  - `Glass` stays `Glass` until `glass_failed`, then `Acrylic` if supported,
    else `Solid`.
- `apply_base` on Windows:
  - Clear legacy accent policy via `set_background_appearance(Opaque)` first
    (otherwise DWM backdrop can stay hidden after Transparent/Mica states).
  - Sync `DWMWA_USE_IMMERSIVE_DARK_MODE` with active theme (light Mica fix).
  - DWM `DWMWA_SYSTEMBACKDROP_TYPE`: Mica `2`, Acrylic `3`, Mica Alt `4`,
    none `1`. GPUI appearance `MicaBackdrop`/`MicaAltBackdrop`; GPUI
    `WindowBackgroundAppearance::Transparent` only once glass is Running.
- When `Glass` first requested and phase Off: keep Mica while Starting (or
  Solid where Mica unsupported), attach rf-glass. On `Running` first observed:
  clear DWM backdrop, set GPUI background `Transparent`, mark `shown`,
  palette switches to glass washes. On `Failed`: set failed, detach, apply
  fallback (Acrylic/Solid), palette changes. Any material change away from
  Glass or `Drop`/window close detaches the engine.
- `Palette::new` uses raw semantic alpha over materials; Solid/Black composite
  over opaque ground; glass washes replace window/content alpha with
  RustyFiles `glass_washes(dark, surface)` (50 → dark 0.18/0.22, light
  0.20/0.35; 100 → 0.40/0.45 dark or 0.30/0.50 light).
- Glass stays `Starting` while window hidden/minimised/fully covered; this is
  `rf-glass` behaviour, not a bug.

## Verification rules

- `PrintWindow`/headless methods do not prove Mica/Acrylic/HyperGlass. Judge
  materials with real screen captures over a known colourful background/window
  (see existing captures in `docs/screenshots/` and baseline evidence in
  `docs/PROJECT_STATUS.md`).
- Automated tests cover pure fallback table, glass values clamp/washes and
  theme/material rules; forced GPU failure and old Windows are not verified at
  runtime on the current machine. Distinguish tested logic from real hardware
  verification.
- Do not replace HyperGlass with a visual imitation or claim materials work
  without a real capture. Do not remove the renderer patch unless proven
  unnecessary with the current GPUI + rf-glass pin.
