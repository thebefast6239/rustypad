<div align="center">

<img src="assets/icon-256.png" alt="rustypad icon" width="120">

# rustypad

**Lightweight. Native. Simple.**

A small, native plain-text editor for Windows, built in Rust with GPUI as an independent community add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles). Fast to open, quiet on screen, follows rustyfiles' look live, and protects every document.

[![CI](https://github.com/thebefast6239/rustypad/actions/workflows/ci.yml/badge.svg)](https://github.com/thebefast6239/rustypad/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/thebefast6239/rustypad?color=ff7a00)](https://github.com/thebefast6239/rustypad/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI-c4642d)](https://www.gpui.rs/)
[![rustyfiles add-on](https://img.shields.io/badge/rustyfiles-add--on-ff7a00)](https://github.com/gelenmedya/rustyfiles)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-3b3b3b)](#install)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)

[What's new](#whats-new) · [Install](#install) · [Features](#features) · [Appearance](#appearance) · [Safe files](#safe-files) · [rustyfiles](#rustyfiles-integration) · [Build](#build-from-source) · [Tests](#tests-and-verification) · [Limitations](#limitations) · [Docs](#documentation)

<a href="docs/screenshots/rustypad-and-rustyfiles.png"><img src="docs/screenshots/rustypad-and-rustyfiles.png" alt="rustyfiles and rustypad side by side with the same dark HyperGlass look" width="900"></a><br>
<sub>rustyfiles and rustypad side by side, sharing the same dark HyperGlass look. <i>0.1.1, Windows 11.</i></sub>

</div>

> [!NOTE]
> rustypad is an independent MIT project. It is not a rustyfiles fork and is not affiliated with or endorsed by the rustyfiles author. It is listed in the rustyfiles add-on catalog as a community add-on marked **experimental** (the catalog now lists 0.1.1; every new community add-on starts experimental). The binaries are not code-signed. Every screenshot shows made-up sample text (a multilingual "Hello, World!", emoji-prefixed code snippets and original ASCII cats); captions name the version it was taken from, and the add-on card in the hero is a local preview entry. The tracked screenshots are from 0.1.1; curated 0.1.2 captures are staged locally for owner review under the gitignored `dist\screenshots-0.1.2\` (QA evidence folder) and are not committed until the owner approves refreshing the catalog/repository screenshots.

> [!WARNING]
> **Latest public release: 0.1.1, listed in the rustyfiles add-on catalog.** Public release [`v0.1.1`](https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1) was published on 2026-12-28 by GitHub Actions from tag `v0.1.1` (commit `2f5f727`); the official package is `rustypad-0.1.1-x64.zip` (6,575,782 bytes, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`). Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged by maintainer `gelenmedya` on 2026-12-28T15:08:44Z, and rustypad 0.1.1 (experimental) is in **Settings → Add-ons**.
>
> **Current development version: 0.1.2 (local release candidate — not pushed, tagged, published or listed in the catalog).** The repository (`Cargo.toml`, `Cargo.lock`, Windows `VERSIONINFO`) is at 0.1.2. A local candidate package `dist\rustypad-0.1.2-x64.zip` exists only on the build machine and is **not** official provenance. The public repository, latest release and catalog entry remain at 0.1.1 until the owner pushes, tags, publishes and updates the catalog. See [What's new](#whats-new) and [Tests and verification](#tests-and-verification).

## What's new

| Version | |
|---|---|
| **0.1.2** *(local release candidate; not published)* | Tabs, UTF-16/legacy encodings with explicit choice, larger files up to 32 MiB raw / 64 MiB decoded with background loading, find/replace, line numbers (default on), recent files, editor font/size overrides, drag-and-drop, session restore, recovery snapshots manager, all 49 rustyfiles languages followed live from `look.json`, keyboard/accessibility work, opt-in Windows `.txt` registration with `--uninstall` (development builds), proposed rustyfiles host patch |
| **0.1.1** *(released 2026-12-28)* | Modern COM file dialogs and optional rustyfiles Open/Save picker; symlink/junction-safe saving with `ReplaceFileW` metadata preservation; retarget conflicts; localized link-loop and dialog errors; no environment mutation; new app icon and rustyfiles file icon in the title bar |
| **0.1.0** | First public release: native GPUI editor, rustyfiles `look.json` live following, Solid/Mica/Mica Alt/Acrylic/HyperGlass materials, English/Russian, safe UTF-8 editing and local recovery. Listed in the rustyfiles add-on catalog |

### 0.1.2 — Everyday comfort and full localization (local release candidate)

0.1.2 is implemented and verified locally but **not yet released**. Final QA
on the 0.1.2 build (HEAD `73584a0`) passed all checks with no defects (see
[Tests and verification](#tests-and-verification)). Highlights:

- **Tabs.** Several documents in one window, each with its own editor state, undo history, modified marker, encoding, fingerprint, recovery snapshot, find state, cursor and scroll. `Ctrl+Tab` / `Ctrl+Shift+Tab` switch tabs; `Ctrl+N` and `Ctrl+W` work; closing modified tabs prompts one by one. The command line accepts multiple file paths, each opened in a tab.
- **Encodings.** UTF-8 (with or without BOM), UTF-16 LE/BE (with or without BOM), Windows-1251, Windows-1252, CP866 and KOI8-R. Detection is strict; legacy or ambiguous files and BOM-less UTF-16 show an explicit chooser with previews — never silent conversion. Save/Reopen with an explicit encoding, Save as UTF-8, a confirmation before conversion, and an unrepresentable-character error before touching disk. No new crate (Windows API only).
- **Larger files.** Read limit raised to 32 MiB raw / 64 MiB decoded with explicit refusal messages. Files over 8 MiB load in the background with progress and Cancel; recovery writes over 2 MiB run in the background; a large-document mode above 16 MiB and a long-line wrap guard above 40 KB avoid UI stalls.
- **Find and replace.** `Ctrl+F` / `Ctrl+H`, `F3` / `Shift+F3`, case-sensitive and Unicode-aware whole-word options, match counter / no-match state, replace one, and Replace All with confirmation and a single Undo step. Per-tab panel; find highlights stay visible while the panel is focused.
- **Line numbers.** A custom gutter, on by default (`line_numbers: true`), toggled from View; never copied to the clipboard or saved into the file; scales with font and `text_percent`.
- **Recent files.** `recent.json` beside settings (10 stored, 5 shown in the menu), atomic merge, Clear, missing entries disabled as `(not found)`, isolated by `RUSTYPAD_CONFIG_DIR`.
- **Editor font and size.** Default follows the `look.json` font family at `15 × text_percent` px; optional overrides `editor_font` / `editor_font_size` (9–32 px) in **Settings → Editor Font** (search/filter, recommended/all lists, preview, Follow/Custom, keyboard navigation). Live look updates preserve text, cursor and undo.
- **Drag and drop.** Files dropped on the window open in tabs through the normal safe open pipeline (max 20; folders skipped with a localized notice; duplicate/error notices). No hover overlay.
- **Session restore.** On by default (`restore_session: true`); per-process session JSON stores metadata only (paths, cursor, anchor, scroll) and never document text; only dead-owner sessions are restored; only clean path tabs; a 32 MiB synchronous restore budget skips larger sets with a dismissible notice strip; stale dead temp files are cleaned. Command-line paths skip restore. Unsaved text is still restored only through recovery snapshots.
- **Recovery snapshots manager.** **File → Recovery Snapshots…** lists snapshots in a 5-row paged modal (dead and live rows; live badge; this process's own snapshots excluded). Restore opens the snapshot in a new tab via handoff; Delete removes one identity-checked record after a localized confirmation (Cancel is primary; Enter/Escape cancel; Delete button in danger colour). Refresh, paging, keyboard focus cycling and accessibility roles are implemented; there is no bulk or automatic deletion. Listing is synchronous.
- **All 49 rustyfiles languages.** `en`, `tr` and the 47 rustyfiles locale catalogs are embedded in the binary, parsed lazily, with English fallback. The interface language follows `look.json` `language` live (`look.json` → `--lang` → Windows system; rustyfiles writes the resolved code; system RTL tags resolve to English as upstream does, while explicit `ar`, `he-IL` or `fa-IR` are opt-in). A live language change updates menus, tabs, title, status, find, font dialog, recovery manager, session notice and open dialogs without losing the document. Native file dialogs keep the language captured when opened. The 47 translations are AI-authored and **not** native-speaker reviewed; no upstream rustyfiles locale data was copied. RTL text is shaped correctly, but layout stays left-to-right (crates.io GPUI 0.3.0 lacks RTL layout mirroring).
- **Keyboard and accessibility.** `F10` activates the menu bar (arrow keys wrap and skip disabled/separators/sections, Left/Right switch menus, Enter/Space activate, Escape dismisses, focus returns after actions). Recovery manager and Editor Font dialog support Tab/Shift+Tab virtual focus, Space/Enter activation and visible focus rings; session notice dismisses with Escape; find panel, tabs, dialogs, editor and buttons expose accessible roles/names/selected state. Known platform limits (no ARIA live/hidden/disabled, no global Tab traversal, no Alt mnemonics, no High Contrast adaptation, screen-reader speech not automated) are documented in [docs/MANUAL_TESTING.md](docs/MANUAL_TESTING.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
- **Contrast tests.** Built-in Solid Light/Dark/Black essentials pass (text, secondary text, accent text, danger; accent ≥ 3); documented exceptions: Light tertiary (~3.32), Dark tertiary on card (~4.21) and window (~4.48) are below 4.5 to keep rustyfiles palette fidelity. Custom `look.json` colours or a system accent can lower contrast.
- **Windows `.txt` registration and `--uninstall` (development builds, not in the published 0.1.1 ZIP).** **Settings → .txt files in Windows → Set up** registers a per-user candidate and opens Windows Default Apps; `--uninstall` performs headless ownership-checked cleanup. Only exact `--uninstall` runs cleanup, before settings/recovery/UI startup. Catalog `uninstall` coordination is still pending (see [Integration](#rustyfiles-integration)).
- **Proposed rustyfiles host patch.** The separate, optional [host patch](integration/) is rebased to upstream `main` `bf12bb79`; it adds an Add-ons page and F4 editor choice. It is unmerged, its full host compile/tests were not run (network unavailable), and it is not required for 0.1.2 to work standalone or as a catalog add-on.

**Deferred to 0.1.3 (not in 0.1.2):** syntax highlighting and Markdown preview. Both were assessed and honestly deferred: `look.json` has no syntax colour contract (15 semantic colours; muted roles share RGB with text and do not show as colour-only decorations), and Markdown would need its own renderer and UI spec; the `gpui-base` `TextView` was rejected (markdown 1.0.0 panics cannot be caught under `panic = "abort"`, unsafe default link/HTML/image behavior). See `.agent/reports/0.1.2-m7-decision.md` in the local workspace and [docs/ROADMAP.md](docs/ROADMAP.md).

### 0.1.1 — Fixes and integration *(released 2026-12-28)*

This public release addressed the feedback from the rustyfiles maintainer after 0.1.0 and the findings of two independent review rounds:

- **Safe saves through links.** Saves resolve symbolic links and directory junctions and update the target in place; the link is never replaced. Existing Windows files use `ReplaceFileW` so creation time, DACL permissions, alternate data streams, hidden and system attributes survive. New files still use a sibling temporary file and rename.
- **Retarget protection.** If a link is retargeted to another file, a missing target, a directory or a changed junction parent between opening and saving, rustypad reports a conflict and does not write to the new target. Deleted files/links are still reported as deleted. A Save As retarget race shows an error instead of offering Reload into a foreign link.
- **Modern dialogs.** Open and Save As use COM `IFileOpenDialog`/`IFileSaveDialog` with localized titles and filters. When the user has enabled rustyfiles' optional Open/Save integration, rustyfiles' own picker appears; otherwise the modern standard Windows dialog is shown. Dialog failures show a localized error instead of silently acting like Cancel. See [rustyfiles integration](#rustyfiles-integration).
- **No environment mutation.** rustypad leaves `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` untouched, so the optional picker stays in the launching rustyfiles instance/config and isolated profiles remain isolated.
- **New look in the title bar and on the taskbar.** The application icon is the new dark document with an ember lightning bolt; the top-left brand mark is the official rustyfiles default file icon (`file.svg`).

## Install

The latest published release is **0.1.1**; everything published is on the [releases page](https://github.com/thebefast6239/rustypad/releases/latest). **0.1.2 is a local release candidate and is not published yet.**

| How | What to do |
|---|---|
| **rustyfiles add-on** | Open **Settings → Add-ons**, find **rustypad** and press **Install** (the catalog lists 0.1.1 as experimental). Press **Open** to start it |
| **Standalone** | Download `rustypad-0.1.1-x64.zip` from the release page, unpack `rustypad.exe` and run it. No installer, no administrator rights |
| **Portable / test copy** | Run `test-addon.bat` to prepare an isolated rustyfiles test stand under `dist\test-addon` without touching your main rustyfiles settings |

The program has no Authenticode signature yet: Windows may show "Windows protected your PC" at first start. [SECURITY.md](SECURITY.md) explains security and data handling.

### rustyfiles add-on layout

The release ZIP contains exactly `rustypad.exe`, `README.md`, `LICENSE` and `THIRD_PARTY_NOTICES.md` at its root. rustyfiles installs it under `<add-ons folder>\rustypad\<version>\`, keeps `installed.json`, and updates it through the catalog's pinned version, URL, SHA-256 and size. Settings, `recent.json`, session files and recovery data stay outside the add-on folder and survive updates and removal.

## Features

| | |
|---|---|
| **Editing** | Multi-document tabs in one window, selection, clipboard, Select All, Undo/Redo, word wrap, modified indicator, find and replace, line numbers (default on), drag-and-drop open |
| **Encoding** | UTF-8 (BOM optional), UTF-16 LE/BE (BOM optional), Windows-1251/1252, CP866, KOI8-R; strict detection and explicit chooser; CRLF and LF preserved per file; 32 MiB raw / 64 MiB decoded limit with explicit refusal |
| **Safe files** | External-change detection before saving, read-only protection, atomic replacement, `ReplaceFileW` metadata preservation, symlink/junction-aware saving, retarget conflicts, unrepresentable-character refusal before saving |
| **Recovery** | Local snapshots of unsaved text per tab survive forced termination, add-on updates and removal; **File → Recovery Snapshots…** manager with identity-checked Restore/Delete |
| **Session** | Metadata-only session restore (paths, cursor, scroll) for clean path tabs after dead-owner exit; an unsaved document is still recovered only from its recovery snapshot |
| **Appearance** | Live rustyfiles `look.json` following: themes, semantic palette, accent, font, text scaling, language (49 languages), materials and HyperGlass values |
| **Typography** | Editor font family and size follow `look.json` / `text_percent` by default; optional **Settings → Editor Font** override with preview and live look preservation |
| **Recent files** | 10 stored / 5 in the File menu, atomic merge, missing entries disabled as `(not found)`, Clear |
| **Materials** | Solid, Mica, Mica Alt, Acrylic (Windows DWM) and HyperGlass through rustyfiles' `rf-glass`, with Acrylic/Solid fallbacks |
| **Languages** | All 49 rustyfiles interface languages (English, Turkish and 47 locale catalogs), switched live from `look.json`; English fallback; document text is never translated |
| **Keyboard / a11y** | F10 menu-bar keyboard access, focus rings, virtual Tab cycles in custom dialogs/panels, accessible names/roles for tabs, dialogs, editor, buttons and notices |
| **Quiet** | No Electron/WebView, no accounts, no telemetry, no ads, no background network calls, no self-updater |

### Appearance

rustypad reads [rustyfiles' `look.json`](docs/ARCHITECTURE.md) at startup and watches it while running. Theme, accent, semantic colours, interface font, text scale, language and material apply live without touching open documents, undo history, selection or cursor.

<p align="center">
  <img src="docs/screenshots/rustypad-light.png" alt="rustypad in light theme" width="270">
  <img src="docs/screenshots/rustypad-dark.png" alt="rustypad in dark theme" width="270">
  <img src="docs/screenshots/rustypad-black.png" alt="rustypad in Black theme" width="270"><br>
  <sub>Light, Dark and pure Black themes with the same minimal chrome and sample document. <i>0.1.1, Windows 11.</i></sub>
</p>

<p align="center">
  <img src="docs/screenshots/rustypad-glass.png" alt="rustypad with HyperGlass over a colourful background" width="640"><br>
  <sub>HyperGlass over a colourful background, using rustyfiles' own rf-glass engine. <i>0.1.1, Windows 11.</i></sub>
</p>

- Following rustyfiles is the default: rustypad follows theme, accent, font, text size, language and material from `look.json`.
- A local theme override (**Settings → Local theme**: System, Light, Dark, Black) is explicit and reversible via **Settings → Follow RustyFiles**. **Black** is opaque pure black with no material or glass.
- Invalid, empty, missing or future-version `look.json` files never crash the app; the last valid look is kept.
- HyperGlass adjusts frost, tint, refraction, saturation and surface wash; where it cannot run, Acrylic (or Solid) is used.
- **Language:** the 49 embedded catalogs are AI-authored and not native-speaker reviewed. The interface language comes from `look.json` `language`, then `--lang`, then the Windows UI language, with English fallback. RTL scripts (Arabic, Hebrew, Persian) render right-to-left inside left-to-right chrome/layout; GPUI 0.3.0 from crates.io has no RTL layout mirroring. See [docs/LOCALIZATION.md](docs/LOCALIZATION.md).
- **Contrast:** the built-in Solid palettes pass their essential contrast checks, with documented exceptions for tertiary text in Light and Dark (rustyfiles palette fidelity); custom colours or accents can reduce contrast further.

### Safe files

- Reading supports UTF-8 (with or without BOM), UTF-16 LE/BE (with or without BOM), Windows-1251, Windows-1252, CP866 and KOI8-R. Detection is strict; legacy, ambiguous or BOM-less UTF-16 files open only through an explicit chooser with previews, never by silent conversion. Binary files, invalid data and files over 32 MiB raw / 64 MiB decoded are refused with explicit messages. Saving with an explicit encoding is available, including Save as UTF-8 and a confirmation before converting; characters the target encoding cannot represent are reported before disk is touched.
- Before saving, rustypad checks that the file on disk still matches what was opened or last saved. If another program changed or deleted it, you choose Reload from Disk, Overwrite Anyway (where allowed) or Cancel.
- **Symbolic links and junctions are resolved.** Saving through a link updates the real target and keeps the link intact, including relative links, chains, cross-folder links and dangling links (the target is created when its folder exists). Symlink loops are reported in the interface language.
- **Existing files on Windows are replaced with `ReplaceFileW`**, preserving creation time, DACL permissions, alternate data streams, hidden and system attributes. New or absent targets use a sibling temporary file and rename.
- **Retargeted links are conflicts.** If a link now points to another file - even a missing file or directory - rustypad will not write to the new target. Deleting the link or its target is reported as deleted, not retargeted.
- `ReplaceFileW` errors 2/5/32/33/1175/1176/1177 are mapped explicitly. On 1175-1177 the new text is kept in the temporary file, and the message says honestly what may have happened (with the path shown without the `\\?\` prefix).
- Hard links are broken by `ReplaceFileW`: other hard-link names keep the old content. EFS/encryption/compression/owner/SACL preservation is **not** claimed or verified. A link swap between the final check and the replace, an external change between the check and the replace, and a file appearing during a new-file rename are best-effort races. A kept error temporary file inherits the folder's ACL.

### Recovery

Unsaved text is written to local recovery snapshots in `%LOCALAPPDATA%\rustypad\recovery` (or `<RUSTYPAD_CONFIG_DIR>\recovery`), one per modified tab. Snapshots are flushed after ~900 ms of stopped typing and at least every 2 seconds during continuous typing, and synchronously before an unsaved prompt; writes over 2 MiB run in the background.

If rustypad is terminated (for example by a rustyfiles update or Remove) while text is unsaved, the next start offers **Restore**, **Discard** or **Not Now**. Restore writes and flushes the new document's snapshot before releasing the old snapshot, so even a forced kill right after Restore keeps the text. Snapshots are removed only by exact identity, never by deleting the whole folder; corrupt, future or unrelated files are preserved and stale temporary files from dead processes are salvaged.

**File → Recovery Snapshots…** opens a paged list of recovery snapshots with dead/live state, live snapshots of other running instances, and this process's own snapshots excluded. Restore opens the snapshot in a new tab via the same handoff; Delete removes only the single identity-checked record after a confirmation (Cancel is the primary action; Enter/Escape cancel; Delete is shown as the dangerous action). There is no bulk delete and no automatic expiry. The list is read synchronously.

### Session restore

With `restore_session: true` (default), rustypad writes a per-process session file (metadata only: paths, cursor, anchor, scroll — never document text) and restores only clean path tabs from dead-owner sessions on the next start. Unmodified tabs beyond a 32 MiB synchronous restore budget are skipped with a dismissible notice strip; stale dead temp files are cleaned. Command-line paths skip restore. Unsaved text is **never** restored from a session file — only from recovery snapshots.

### Command line

```text
rustypad.exe [--theme system|light|dark|black] [--lang <code|system>] [--open <path>] [--] [file...]
```

rustyfiles launches add-ons with `--theme` and `--lang` and sets `RUSTYFILES_LOOK` to the path of `look.json`. rustypad accepts unknown future flags quietly, handles spaces and Unicode/Cyrillic paths, and opens one or more path arguments (including multiple positional paths) as tabs. `--uninstall` (development builds only, exact single argument) performs headless `.txt` cleanup before any settings/recovery/UI startup.

## rustyfiles integration

rustypad is built as a rustyfiles add-on and works standalone as well.

- **Look and language:** reads `RUSTYFILES_LOOK` (when set) or `<add-ons folder>\look.json` two folders above the program, and watches it live. The interface language follows `look.json` `language` (all 49 rustyfiles languages) and `--lang`, switching live without losing the document. Native Open/Save As dialogs keep the language captured when opened.
- **Add-on lifecycle:** installed, updated and removed by rustyfiles. Settings (`%APPDATA%\rustypad\settings.json`), `recent.json`, session files and recovery data survive updates and removal. Installed builds of rustyfiles containing [#7238](https://github.com/gelenmedya/rustyfiles/pull/7238) manage Start and HyperSearch shortcuts when the Start option is on.
- **Open/Save dialogs:** rustypad uses the standard modern COM dialogs. rustyfiles' optional per-user hook can present its own picker when the user has enabled **"rustyfiles in Open / Save dialogs"**. This hook is not a documented add-on API; when it is disabled or unavailable, the standard modern Windows dialog is used. `RUSTYFILES_WINDOWS_DIALOG=1` and `RUSTYFILES_DIALOG_OFF=1` bypass the hook for testing.
- **Environment stays untouched:** rustypad does not clear or rewrite `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE` or `RUSTYFILES_LOOK`. An isolated rustyfiles instance keeps its picker in its own config/instance group; if no rustyfiles instance is running in that group, rustyfiles' `--pick` helper starts a picker-only process with the same isolated config.
- **Text editor (F4):** the [proposed rustyfiles patch](integration/) (rebased to upstream `main` `bf12bb79`, unmerged, full host compile/tests not run) adds an Add-ons page and a rustypad button in System → Tools. On unpatched installed copies, Browse to `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe` for single-file F4. The patch also opens multiple selected files in separate windows and gates `--uninstall` for 0.1.0/0.1.1.
- **Windows .txt default (unreleased):** in the 0.1.2 development build use **Settings → .txt files in Windows → Set up**, then choose rustypad for `.txt` in Windows. To undo, select another default in Windows and use **Remove listing** before moving or deleting a standalone copy. This command is absent from the published 0.1.1 ZIP. The catalog `uninstall` field must **not** be added to the live listing until rollout with the rustyfiles maintainer is coordinated: unpatched rustyfiles hosts run the current catalog's `uninstall` argument against whichever version is installed (including 0.1.0/0.1.1). See [integration details](docs/INTEGRATION.md#editor-integration-unreleased).

> [!IMPORTANT]
> The rustyfiles picker and the `current` junction layout are not documented add-on APIs. They are used as the upstream application provides them and may change. See [docs/INTEGRATION.md](docs/INTEGRATION.md) and [docs/UPSTREAM_TRACKING.md](docs/UPSTREAM_TRACKING.md). The latest verified upstream `main` is `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (2026-12-29); the catalog still lists rustypad 0.1.1.

## Build from source

On Windows 11 x64 you need:

- [rustup](https://rustup.rs/). It installs the pinned Rust 1.100.0 toolchain from [rust-toolchain.toml](rust-toolchain.toml)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with "Desktop development with C++" and the Windows SDK
- For regenerating icons only: [Inkscape](https://inkscape.org/) 1.2+ (renders `assets/icon.svg` via `scripts\generate-icon.ps1`)

```powershell
git clone https://github.com/thebefast6239/rustypad
cd rustypad
cargo run --locked                    # debug build and run
cargo build --release --locked        # target\release\rustypad.exe
```

Helper scripts (double-click friendly, safe to rerun):

| Script | What it does |
|---|---|
| `setup.bat` | Verifies/installs prerequisites and pinned `cargo-audit` 0.23.0 |
| `run.bat` | Builds debug and starts rustypad; forwards file arguments |
| `check.bat` | fmt, check, clippy, tests, debug + release builds, `cargo audit` 0.23.0 |
| `build.bat` | Release build |
| `package.bat` | Builds the local catalog-shaped ZIP, `.sha256`, icon and manifest under `dist\` |
| `test-addon.bat` | Isolated rustyfiles test stand under `dist\test-addon` |
| `test-addon-lifecycle.bat` | Owner-guided isolated install/Open/Remove/recovery/update simulation |
| `test-recovery-e2e.bat` | Automated real-process recovery check with Win32 window messages (11 checks) |
| `test-tabs-e2e.bat` | Automated real-process tabs check with Win32 window messages (11 checks) |
| `test-ui-e2e.bat` | Automated real-process UI check: F10 menus, find/replace, live language change, font dialog, recovery manager, session notice (25 checks; needs an interactive desktop; not in `check.bat`/CI) |
| `addon-check.bat` | Local readiness report |

The crate is split into non-UI modules (`document`, `file_io`, `encodings`, `file_dialog`, `look`, `theme`, `fonts`, `materials`, `settings`, `recovery`, `session`, `recent`, `workspace`, `find`, `gutter`, `i18n`, `cli`, `associations`, `assets`) and the UI under `src/app/` (`mod.rs`, `render.rs`), keeping logic testable. Locale catalogs live in `src/locales/*.json`. GPUI 0.3.0 comes from crates.io; `rf-glass` is pinned to rustyfiles' audited commit and `vendor/gpui_renderer_d3d11` carries the single-line composition patch needed by HyperGlass. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Tests and verification

**0.1.2 local release candidate (2026-12-29; not pushed, tagged, published or cataloged):**

| Check | Result |
|---|---|
| `check.bat` (`RUSTYPAD_NO_PAUSE=1`, local) | **PASS** - fmt `--check`, check, clippy `-D warnings`, tests, debug + release builds, `cargo audit` 0.23.0 exit 0 (0 vulnerabilities; 2 allowed unmaintained-crate warnings `paste 1.0.15`, `ttf-parser 0.25.1`). Log `.agent/reports/0.1.2-final-check.log` |
| `cargo test --locked` (local) | **480 reported passed; 469 actually executed locally** = 355 unit + 17 `encodings` + 41 `file_io` + 10 `language` + 10 `recent` + 16 `recovery` + 7 `session` + 8 `settings` + 11 `startup` + 5 `theme_contrast`. **11 file-symlink test bodies skipped locally** (non-admin, Windows error 1314) - not counted as verified locally; the helper fails closed under `CI`/`GITHUB_ACTIONS`, and public CI has not yet run for 0.1.2 |
| `test-tabs-e2e.bat` | **11/11**, `E2E_TABS_OK` |
| `test-recovery-e2e.bat` | **11/11**, `E2E_RECOVERY_OK` |
| `test-ui-e2e.bat` | **25/25** on the final 0.1.2 build (`E2E_UI_OK`, no flakes/retries, all processes stopped); also earlier 25/25 on the `bd37eb3` code build (PowerShell 5.1 twice, `.bat`, PowerShell 7.7.1); requires an interactive desktop; not in `check.bat`/CI |
| Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256 `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`) | **ALL PASS, no defects.** Final E2E on this build: tabs **11/11** (`E2E_TABS_OK`), recovery **11/11** (`E2E_RECOVERY_OK`), UI E2E **25/25** (`E2E_UI_OK`). de-DE discard recheck **9/9** (Recovered dialog `Nicht jetzt \| Löschen \| Wiederherstellen`, `Löschen` == ButtonDelete; Not Now keeps the snapshot/original; Löschen removes the snapshot and leaves the original; fits at 125%; fr-FR `Supprimer` spot-check PASS; no missing glyphs). Startup/Open error real GUI checks **28/28**: single missing path closes cleanly (exit 0) via Enter, Escape, OK click, WM_CLOSE/X (EN); multi-path both orders (`missing valid`, `valid missing`) open the valid tab clean, show one localized single-error dialog, ignore WM_CLOSE while modal, Enter/OK click dismiss keeps the doc editable (typed marker, exact snapshot, title `*valid.txt`), Don't Save exits 0 with the original unchanged; RU quick pass (localized dialog `Не удалось открыть файл`/`ОК`, WM_CLOSE ignored, Escape dismisses, typing works, localized unsaved dialog, exit 0). Earlier QA: keyboard/accessibility PASS after fixes (Space key-up leak fixed `96d5b86`); localization PASS on `4b32b81` (22/22 `look.json` language/precedence/fallback scenarios, live `de→fr→zh-Hans→ar→ru` in 150–400 ms preserving text/modified/undo/redo, live find/font/manager/session notice/open startup error dialog, 19-language layout sheets without missing-glyph boxes, 49/49 `--lang` startup smoke); narrow-scaled find/replace wrap fix PASS 28/28 (de/es/ru/en). Honest limit: native File→Open dialog failure is not automated (in-session dialog message path covered by multi-path batch error over an open doc + structured-notice tests; message body verified visually, not as a UIA text node). Curated owner screenshots: 18 PNGs captured in QA evidence (`ui-verify-0.1.2-final-7c1e3b9a\owner-screens\`), staged for owner review in local gitignored `dist\screenshots-0.1.2\`; tracked `docs/screenshots/` remain 0.1.1 until approved |
| `package.bat` (local release build) | **PASS** - local ZIP `dist\rustypad-0.1.2-x64.zip` built locally (current local size/SHA-256 are recorded in the local release state/`AGENTS.md` and are never catalog values), with `.sha256`, `package-manifest.json`, `rustypad-256.png`; exe `VERSIONINFO` 0.1.2. **Local-build only — never catalog values** |
| `addon-check.bat` | exit 0: Stage A PASS; Stages B/C `[----]` locally (no public `release-metadata.json` in `dist\`; catalog still 0.1.1) |
| Integration checks (M9, local) | Host patch rebased to `bf12bb79`, `git apply --check` clean in a temp clone and rustfmt parse OK; **full host crate compile/tests NOT run** (network unavailable). Standalone logic confirms the 0.1.0/0.1.1 suffix skip and 0.1.2 exact `--uninstall` gate. `test-addon.ps1`, `test-addon-lifecycle.ps1`, `prepare-addon-entry.ps1` parse with 0 errors in PS 5.1/7.7.1; offline catalog fixtures pass (new 0.1.2 with `-LegacyRemovalReviewed`, old 0.1.1 without `uninstall`, `locales.zh-Hans` preserved, outputs byte-identical PS 5.1/7). `--uninstall` run twice in an isolated `RUSTYPAD_CONFIG_DIR`: exit 0, no window/process, config unchanged, real HKCU untouched; real registry cleanup and registration are not live-verified |
| Upstream check (2026-12-29T17:54–17:58Z) | `main` `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`; workspace `1.3.6-beta.1`; `addons.json` 145,025 bytes, 34 entries, `rustypad` still index 23 at 0.1.1 (with `locales.zh-Hans`, no `uninstall`); `docs/addons.md`, `docs/addons/look.md`, `docs/addons/catalogue.md` unchanged vs `34496a8`; no generic settings/editor API and no upstream old-host uninstall gate; Releases API unavailable that session |

**Latest public release — 0.1.1 (2026-12-28; history, unchanged):**

| Check | Result |
|---|---|
| Public CI run [`52206337057`](https://github.com/thebefast6239/rustypad/actions/runs/52206337057) | **success** on `main` at `2f5f727`; `cargo test --locked`, audit, builds all passed. Non-blocking Node.js 20 deprecation annotation for the pinned actions |
| Release run [`52209788540`](https://github.com/thebefast6239/rustypad/actions/runs/52209788540) | **success** on tag `v0.1.1` (`2f5f727`): both `build` and `publish` jobs green; release [`v0.1.1`](https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1) published 2026-12-28T02:55:24Z by `github-actions[bot]` with 4 assets |
| Official `rustypad-0.1.1-x64.zip` | **6,575,782 bytes**, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e` |
| `cargo test --locked` (0.1.1) | 138 reported; 127 actually executed locally (81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`); 11 file-symlink bodies skipped locally (not counted; the helper fails closed under CI and the public CI/release-build test jobs passed) |
| `test-recovery-e2e.bat` (0.1.1) | 8/8, `E2E_RECOVERY_OK` |
| Catalog update | `prepare-addon-entry.ps1` fixed and live run against `v0.1.1` exit 0; upstream catalog tests with the updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon`); catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) **merged** 2026-12-28T15:08:44Z by `gelenmedya` (commit `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9); catalog lists 0.1.1 (experimental). Public HTTPS install/live look/Remove with the published 0.1.1 package and a real public 0.1.0 → 0.1.1 update remain unverified |
| Independent review (0.1.1) | Round 1 on `50229b4`: APPROVE WITH FIXES (MEDIUM retarget bug + stale version/docs); round 2 on full candidate: APPROVE WITH FIXES (no BLOCKER/HIGH; documentation findings + fingerprint hardening); findings fixed; delta re-review confirmed before the local commit |

**Not yet verified for 0.1.2:** public push/CI/tag/release/catalog (all owner-only external steps; the version is not published); real public HTTPS 0.1.2 install/Open/live look/Remove and real public 0.1.1 → 0.1.2 update; full host patch compile/tests and real Windows `.txt` registration/uninstall on a disposable profile (owner safety — unit tests use rolled-back transactions under a synthetic root; isolated `--uninstall` left real HKCU untouched); the 11 file-symlink test bodies locally (never executed on this non-admin machine; skip locally, public CI has not yet run for 0.1.2); native File→Open dialog failure automation (in-session message path verified via multi-path batch error; message body checked visually, not as a UIA text node); native-speaker review of the 47 translations; screen-reader speech; physical DPI 125/150%, physical Cyrillic/IME; drag-and-drop from real Explorer was verified in QA on the M5c build (OLE drop), hover overlay is intentionally absent; forced GPU failure/old Windows fallback; ARM64. The local package hash/size is never a catalog value. Curated 0.1.2 screenshots are staged locally for owner review; tracked `docs/screenshots/` remain 0.1.1 until approved.

## Limitations

- **Translations:** the 47 non-English/Russian locales are AI-authored with a safety glossary and validation, not reviewed by native speakers; awkward wording or terminology may remain.
- **RTL layout:** Arabic, Hebrew and Persian render RTL text, but the interface layout stays left-to-right (crates.io GPUI 0.3.0 has no RTL layout mirroring; same caveat as the host). System RTL language tags resolve to English (upstream parity); explicit `ar`/`he-IL`/`fa-IR` are opt-in. No per-script font stacks (DirectWrite fallback worked in QA for CJK, Indic, Khmer, Thai, Arabic, Hebrew, Persian, Armenian, Georgian and Greek).
- **Native file dialogs** keep the language captured when opened; a live language change cannot retitle an open dialog.
- **Large files:** limit is 32 MiB raw / 64 MiB decoded; whole document stays in memory; synchronous Reopen, conflict reload and Replace All on large documents can block briefly; undo back to the original content in large-document modified mode still shows modified.
- **Layout observations:** at 125% text scaling the custom Editor Font dialog does not auto-scroll to below-fold focused controls; a narrow-scaled find/replace row wraps with left alignment in some locales; an early ellipsis on the Arabic tab label is cosmetic.
- **Recovery manager** reads snapshot files synchronously when listing; no bulk/automatic deletion.
- **Contrast:** Light tertiary (~3.32) and Dark tertiary on card (~4.21) / window (~4.48) are below 4.5 for rustyfiles palette fidelity; custom `look.json` colours or system accent can lower contrast further.
- **Syntax highlighting and Markdown preview** are deferred to 0.1.3 (no syntax colour contract in `look.json`; Markdown needs its own renderer/UI spec).
- **File safety limits (0.1.1 behaviour retained):** hard links are broken by `ReplaceFileW`; link-swap, external-change and new-file rename races are best-effort; a kept 1175–1177 temporary file inherits the folder's ACL; EFS/encryption/compression/owner/SACL preservation is not claimed.
- **Platform:** Windows 11 x64 is the target and only verified platform. ARM64, macOS and Linux are not provided. Binaries are not code-signed. Windows DPI 125/150% and physical Cyrillic/IME are not verified in this environment.
- **rustyfiles integration:** add-on settings / default-editor toggle is not available upstream and is not implemented; the manual `text_editor_path` workaround has limitations (installed copies only, one file per launch from F4 on unpatched hosts). The separate host patch is optional, unmerged, and was not compiled/tested against the full host crate due to unavailable network at the time.

## Your data

- Settings: `%APPDATA%\rustypad\settings.json` (legacy `%APPDATA%\RustyPad\settings.json` read fallback). Fields: appearance mode, local theme, word wrap, line numbers, editor font, editor font size, restore session — never document text.
- Recent files: `recent.json` beside settings (paths only; 10 stored, 5 shown).
- Session: per-process `session-<pid>-<stamp>.json` beside settings (paths, cursor, anchor, scroll only; never document text; restored only for dead-owner sessions and clean path tabs).
- Recovery: `%LOCALAPPDATA%\rustypad\recovery\recovery-<pid>-<stamp>.json` (unsaved text only, while modified, one per tab).
- Interface catalogs: 49 embedded JSON files inside the executable; nothing is written beside the add-on folder.
- `RUSTYPAD_CONFIG_DIR` redirects settings, `recent.json`, session and recovery for tests; `RUSTYFILES_LOOK`/`look.json` is read-only to rustypad.
- **No network access, no telemetry, no ads, no accounts, no self-updater.** No autostart entries or administrator requests. Document contents never appear in logs, settings or error messages.
- In 0.1.2 development builds, the optional **Settings → .txt files in Windows → Set up** registers a per-user `.txt` candidate under `HKCU\Software` and opens Windows Default Apps; Windows controls `UserChoice`, and rustypad never writes it. **Remove listing** and exact `--uninstall` remove only matching values owned by this copy; no settings, recovery records or documents are deleted. The released 0.1.1 ZIP has read-only registry access only. See [SECURITY.md](SECURITY.md) and [docs/INTEGRATION.md](docs/INTEGRATION.md).

## Documentation

| Document | Contents |
|---|---|
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | Modules, look.json contract, materials, encodings, large files, file safety, dialogs, recovery, session, a11y |
| [INTEGRATION.md](docs/INTEGRATION.md) | rustyfiles contract, picker/dialog research, editor integration status, host patch, catalog rollout |
| [LOCALIZATION.md](docs/LOCALIZATION.md) | 49 languages, language selection rules, catalogs, planned RTL/font limits, verification |
| [PROJECT_STATUS.md](docs/PROJECT_STATUS.md) | Verified state (0.1.2 local candidate and 0.1.1 release history), evidence, pending items |
| [ROADMAP.md](docs/ROADMAP.md) | 0.1.0/0.1.1 history, 0.1.2 local candidate, 0.1.3 candidates |
| [RELEASE.md](docs/RELEASE.md) | Release stages, CI/release workflow, catalog update procedure |
| [ADDON_COMPLIANCE.md](docs/ADDON_COMPLIANCE.md) | Requirement-by-requirement add-on audit and 0.1.2 development delta |
| [ADDON_SUBMISSION.md](docs/ADDON_SUBMISSION.md) | Catalog submission record (0.1.0) and merged 0.1.1 catalog update |
| [UPSTREAM_TRACKING.md](docs/UPSTREAM_TRACKING.md) | Audited rustyfiles revisions and contract tracking |
| [CHANGELOG.md](CHANGELOG.md) | Version history |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Dependency licenses and notices |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Contributing, security and community |

## License

[MIT](LICENSE). rustypad is an independent community project, not affiliated with or endorsed by the rustyfiles author.
