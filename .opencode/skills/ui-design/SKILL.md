---
name: ui-design
description: RustyFiles-native visual language for rustypad: semantic palette, themes, typography, density, scaling, live look preservation and verification standards.
---

# rustypad UI design (ecosystem-native)

Use when designing, reviewing or implementing any visual/UX change. Read
`docs/ARCHITECTURE.md` and the `gpui`, `hyperglass`, `windows` skills for
technical details. Owner reviews significant visual changes.

## Identity and priorities

Current repository: **0.1.2 local release candidate** (2026-12-29; latest
public release/catalog remains 0.1.1). 0.1.2 adds tabs, find/replace, line
numbers, recent files, editor font dialog, drag-and-drop, session restore,
recovery snapshots manager, 49 languages, keyboard/a11y and contrast tests;
syntax highlighting and Markdown preview are deferred to 0.1.3.

- rustypad is a lightweight native plain-text editor and natural RustyFiles
  ecosystem add-on — not a Notepad clone, not a file manager, not VS Code/IDE.
- Follow RustyFiles current look via `look.json` by default; no independent
  decorative design system or stray hard-coded chrome colours.
- Priorities: data safety, RustyFiles compatibility, stability, correctness,
  visual integrity, usability, performance, extras.
- Minimal, calm, predictable UI; every control does something real; no dead
  buttons/stubs; no heavy animations.

## Semantic palette

- 16 semantic colours: `window`, `sidebar`, `content`, `card`, `text`,
  `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`,
  `accent_text`, `hover`, `pressed`, `selection`, `danger`.
- Input from look.json `colors` (and top-level `accent` overriding accent),
  parsed as `#RRGGBB` or `#RRGGBBAA`; unknown/invalid individual values fall
  back to built-in theme defaults (Light/Dark/Black mirror RustyFiles).
- Alpha rules: Solid and Black composite translucent colours over the opaque
  ground (`#F3F3F3`, `#202020`, `#000000`); DWM materials and glass keep raw
  alpha over the backdrop; glass (`material: glass`, shown) uses RustyFiles
  `glass_washes(dark, surface)` replacing window/content alpha.
- Derived roles (accent hover/pressed/soft, backdrop, scrollbar thumbs, close
  button colours) come from the semantic palette; no independent brand accent.
  Accent inherits from Windows for standalone fallback (read-only registry).
- Black theme is opaque pure black, Solid, no materials/HyperGlass.

## Themes and inheritance priority

1. Explicit local override (Settings → Local theme System/Light/Dark/Black)
   replaces theme palette + material with Solid; typography/language still
   follow look.json.
2. Follow RustyFiles (default) with valid look.json.
3. Standalone without look.json: `--theme`/`--lang` if valid, else Windows
   system light/dark, built-in palette, Solid, default UI font, 100% text.
4. Built-in safe palettes/fonts fallback.
- `Settings → Follow RustyFiles` is always available to return to inheritance;
  legacy 0.1.0 settings must never block following.

## Typography, density, layout

- UI font: requested `font` from look.json if installed, else Segoe UI Variable
  Text / Segoe UI / platform fallback. Editor font follows the `look.json` font
  family by default (monospace fallback chain) at `15 × text_percent` px;
  optional overrides `editor_font` / `editor_font_size` (9..=32) in Settings →
  Editor Font (search/filter, recommended/all, preview, Follow/Custom,
  keyboard; `src/fonts.rs`).
- Text scaling: 87 / 93 / 100 / 112 / 125% (`text_percent`, clamped 75..125)
  scales UI text, menus, buttons, dialogs, status bar, related dimensions.
  Base UI 12.5 px, editor 15 px; title bar 40 px × scale (caption buttons
  46 px × scale); status bar 28 px. Menus measured from localized labels.
- Custom line-number gutter (`src/gutter.rs`) is ON by default
  (`line_numbers: true`), toggled from View, never inserted into the document
  or clipboard, scales with font/scale. Tabs strip in the title area with
  per-tab modified marker and accessible roles/names/selected state.
- Hairline borders, modest radii, compact density, large editing surface;
  follow Windows snap/maximise/resize/controls via native GPUI
  `WindowControlArea`.
- Dialogs block editor (`.occlude()`), wrap text, focus dialog and return
  focus to editor; Enter confirms primary/safe action, Escape cancels (Recovery
  keeps snapshot on Escape/"Not Now"; recovery manager Delete confirmation has
  Cancel primary, Enter/Escape cancel, danger Delete button).
- Localization (0.1.2): all 49 RustyFiles languages in
  `src/locales/*.json` (230 keys; source `en.json`; embedded JSON, English
  fallback); language follows `look.json` `language` → `--lang` → system;
  document content never translated. Update **all 49 catalogs** for label
  changes (placeholder/plural parity tests must pass). RTL text is shaped but
  layout stays LTR (GPUI 0.3.0 crates.io lacks layout mirroring); native file
  dialogs keep open-time language; 47 translations are AI-authored and not
  native-speaker reviewed.
- Contrast: built-in Solid Light/Dark/Black essentials pass tests
  (`tests/theme_contrast.rs`); documented exceptions Light tertiary ~3.32,
  Dark tertiary card ~4.21 / window ~4.48 (<4.5, RustyFiles palette fidelity);
  custom colours/system accent can lower contrast.
- Keyboard: F10 menu bar (arrows wrap/skip disabled/separators/sections,
  Left/Right switch, Enter/Space on key-up, Escape, focus restore); virtual
  Tab/Shift+Tab cycles with Space/Enter and visible focus rings in recovery
  manager and Editor Font dialog; session notice Escape. GPUI 0.3.0 limits:
  no ARIA live/hidden/disabled, no global Tab traversal, modal background not
  hidden from UIA, no Alt mnemonics, no High Contrast adaptation.

## Live look preservation (non-negotiable)

- Theme/palette/accent/font/size/language/material/glass updates apply live
  without editor recreation or `TextareaState::set_value`; document text,
  selection, cursor, modified marker and Undo/Redo must survive.
- No repaint/material work when resolved appearance is unchanged.
- State changes sync materials/theme immediately; failures keep last good look.

## Verification standards

- Judge appearance with real captures of the running app, not mockups. Mica/
  Acrylic/HyperGlass require real screen capture over a known background/window
  (PrintWindow is insufficient). Existing tracked screenshots in
  `docs/screenshots/` are from **0.1.1** (light, dark, black, HyperGlass over
  colorful window, HyperGlass over real RustyFiles, side-by-side, Russian
  settings/About, English unsaved dialog). **Curated 0.1.2 owner screenshots
  (18 PNGs) were captured by QA on the final 0.1.2 build** (light/dark EN/RU,
  de/zh/ar/fr, 125% wrapped German replace; About shows `rustypad 0.1.2`;
  includes font dialog, recovery manager live+dead, recent menu, encoding
  chooser) and are staged for owner review in local gitignored
  `dist\screenshots-0.1.2\` (QA evidence folder
  `ui-verify-0.1.2-final-7c1e3b9a\owner-screens\`). Tracked
  `docs/screenshots/` remain 0.1.1 until the owner approves the refresh — do
  not claim tracked 0.1.2 screenshots before then.
- Check Light/Dark/Black, custom palette, accent, font, all five text sizes,
  49-language labels/layouts (long de/ru/CJK at 125% and 760×500 minimum),
  RTL text shaping (layout remains LTR), find/replace wrapping, tab strip,
  line numbers, dialogs/manager/font dialog focus rings and keyboard, hover/
  pressed/selection/caret, scaling 125/150% DPI (manual), and no clipping/
  overlap/black rectangles. Known cosmetic issues: Arabic tab label early
  ellipsis; Editor Font dialog below-fold focus does not auto-scroll at 125%;
  find row wraps with left blank.
- Report honestly: automated tests vs real GUI capture vs simulation vs owner
  manual check vs unverified.
