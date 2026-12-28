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
> rustypad is an independent MIT project. It is not a rustyfiles fork and is not affiliated with or endorsed by the rustyfiles author. It is listed in the rustyfiles add-on catalog as a community add-on marked **experimental** (the catalog still lists 0.1.0 until the 0.1.1 catalog update is merged; every new community add-on starts experimental). The binaries are not code-signed. Every screenshot shows made-up sample text (a multilingual "Hello, World!", emoji-prefixed code snippets and original ASCII cats); captions name the version it was taken from, and the add-on card in the hero is a local preview entry.

> [!WARNING]
> **Current status: 0.1.1 released.** Public release [`v0.1.1`](https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1) was published on 2026-12-28 by GitHub Actions from tag `v0.1.1` (commit `2f5f727`); the official package is `rustypad-0.1.1-x64.zip` (6,575,782 bytes, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`). The rustyfiles add-on catalog still lists 0.1.0 until the 0.1.1 catalog update is merged; catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) is open (changes only `addons.json`; all build/test jobs in its upstream PR CI passed, and the overall red status comes from the pre-existing `deny` job failing on other upstream PRs too). See [What's new](#whats-new) and [Tests and verification](#tests-and-verification).

## What's new

| Version | |
|---|---|
| **0.1.1** *(released 2026-12-28)* | Modern COM file dialogs and optional rustyfiles Open/Save picker; symlink/junction-safe saving with `ReplaceFileW` metadata preservation; retarget conflicts; localized link-loop and dialog errors; no environment mutation; new app icon and rustyfiles file icon in the title bar |
| **0.1.0** | First public release: native GPUI editor, rustyfiles `look.json` live following, Solid/Mica/Mica Alt/Acrylic/HyperGlass materials, English/Russian, safe UTF-8 editing and local recovery. Listed in the rustyfiles add-on catalog |

### 0.1.1 — Fixes and integration

This release addresses the feedback from the rustyfiles maintainer after 0.1.0 and the findings of two independent review rounds:

- **Safe saves through links.** Saves resolve symbolic links and directory junctions and update the target in place; the link is never replaced. Existing Windows files use `ReplaceFileW` so creation time, DACL permissions, alternate data streams, hidden and system attributes survive. New files still use a sibling temporary file and rename.
- **Retarget protection.** If a link is retargeted to another file, a missing target, a directory or a changed junction parent between opening and saving, rustypad reports a conflict and does not write to the new target. Deleted files/links are still reported as deleted. A Save As retarget race shows an error instead of offering Reload into a foreign link.
- **Modern dialogs.** Open and Save As use COM `IFileOpenDialog`/`IFileSaveDialog` with localized titles and filters. When the user has enabled rustyfiles' optional Open/Save integration, rustyfiles' own picker appears; otherwise the modern standard Windows dialog is shown. Dialog failures show a localized error instead of silently acting like Cancel. See [rustyfiles integration](#rustyfiles-integration).
- **No environment mutation.** rustypad leaves `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` untouched, so the optional picker stays in the launching rustyfiles instance/config and isolated profiles remain isolated.
- **New look in the title bar and on the taskbar.** The application icon is the new dark document with an ember lightning bolt; the top-left brand mark is the official rustyfiles default file icon (`file.svg`).

### Planned for 0.2.0 (not implemented)

Tabs, find and replace, line numbers, recent files, monospace font selection, drag and drop and larger-file handling are planned for 0.2.0 only. They are not part of 0.1.1.

## Install

Everything published is on the [releases page](https://github.com/thebefast6239/rustypad/releases/latest).

| How | What to do |
|---|---|
| **rustyfiles add-on** | Open **Settings → Add-ons**, find **rustypad** and press **Install** (the catalog still lists 0.1.0 as experimental until the 0.1.1 catalog update is merged). Press **Open** to start it |
| **Standalone** | Download `rustypad-0.1.1-x64.zip` from the release page, unpack `rustypad.exe` and run it. No installer, no administrator rights |
| **Portable / test copy** | Run `test-addon.bat` to prepare an isolated rustyfiles test stand under `dist\test-addon` without touching your main rustyfiles settings |

The program has no Authenticode signature yet: Windows may show "Windows protected your PC" at first start. [SECURITY.md](SECURITY.md) explains security and data handling.

### rustyfiles add-on layout

The release ZIP contains exactly `rustypad.exe`, `README.md`, `LICENSE` and `THIRD_PARTY_NOTICES.md` at its root. rustyfiles installs it under `<add-ons folder>\rustypad\<version>\`, keeps `installed.json`, and updates it through the catalog's pinned version, URL, SHA-256 and size. Settings and recovery data stay outside the add-on folder and survive updates and removal.

## Features

| | |
|---|---|
| **Editing** | Single-window plain-text editor with selection, clipboard, Select All, Undo/Redo, word wrap and modified indicator |
| **Encoding** | UTF-8 with or without BOM; Cyrillic, other Unicode and emoji; CRLF and LF preserved per file; 16 MB limit with explicit refusal |
| **Safe files** | External-change detection before saving, read-only protection, atomic replacement, `ReplaceFileW` metadata preservation, symlink/junction-aware saving |
| **Recovery** | Local snapshots of unsaved text survive forced termination, add-on updates and removal |
| **Appearance** | Live rustyfiles `look.json` following: themes, semantic palette, accent, font, text scaling, language, materials and HyperGlass values |
| **Materials** | Solid, Mica, Mica Alt, Acrylic (Windows DWM) and HyperGlass through rustyfiles' `rf-glass`, with Acrylic/Solid fallbacks |
| **Languages** | English and Russian, switched live from rustyfiles; English fallback; document text is never translated |
| **Quiet** | No Electron/WebView, no accounts, no telemetry, no ads, no background network calls, no registry writes, no self-updater |

### Appearance

rustypad reads [rustyfiles' `look.json`](docs/ARCHITECTURE.md) at startup and watches it while running. Theme, accent, semantic colours, interface font, text scale, language and material apply live without touching the open document, undo history, selection or cursor.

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

### Safe files

- Reading refuses binary files, UTF-16/UTF-32, invalid UTF-8 and files over 16 MB instead of guessing or converting.
- Before saving, rustypad checks that the file on disk still matches what was opened or last saved. If another program changed or deleted it, you choose Reload from Disk, Overwrite Anyway (where allowed) or Cancel.
- **Symbolic links and junctions are resolved.** Saving through a link updates the real target and keeps the link intact, including relative links, chains, cross-folder links and dangling links (the target is created when its folder exists). Symlink loops are reported in English and Russian.
- **Existing files on Windows are replaced with `ReplaceFileW`**, preserving creation time, DACL permissions, alternate data streams, hidden and system attributes. New or absent targets use a sibling temporary file and rename.
- **Retargeted links are conflicts.** If a link now points to another file - even a missing file or directory - rustypad will not write to the new target. Deleting the link or its target is reported as deleted, not retargeted.
- `ReplaceFileW` errors 2/5/32/33/1175/1176/1177 are mapped explicitly. On 1175-1177 the new text is kept in the temporary file, and the message says honestly what may have happened (with the path shown without the `\\?\` prefix).
- Hard links are broken by `ReplaceFileW`: other hard-link names keep the old content. EFS/encryption/compression/owner/SACL preservation is **not** claimed or verified. A link swap between the final check and the replace, an external change between the check and the replace, and a file appearing during a new-file rename are best-effort races. A kept error temporary file inherits the folder's ACL.

### Recovery

Unsaved text is written to local recovery snapshots in `%LOCALAPPDATA%\rustypad\recovery` (or `<RUSTYPAD_CONFIG_DIR>\recovery`). Snapshots are flushed after ~900 ms of stopped typing and at least every 2 seconds during continuous typing, and synchronously before an unsaved prompt.

If rustypad is terminated (for example by a rustyfiles update or Remove) while text is unsaved, the next start offers **Restore**, **Discard** or **Not Now**. Restore writes and flushes the new document's snapshot before releasing the old snapshot, so even a forced kill right after Restore keeps the text. Snapshots are removed only by exact identity, never by deleting the whole folder; corrupt, future or unrelated files are preserved and stale temporary files from dead processes are salvaged.

### Command line

```text
rustypad.exe [--theme system|light|dark|black] [--lang <code|system>] [--open <path>] [--] [file]
```

rustyfiles launches add-ons with `--theme` and `--lang` and sets `RUSTYFILES_LOOK` to the path of `look.json`. rustypad accepts unknown future flags quietly, handles spaces and Unicode/Cyrillic paths, and also opens a file path passed as one positional argument.

## rustyfiles integration

rustypad is built as a rustyfiles add-on and works standalone as well.

- **Look and language:** reads `RUSTYFILES_LOOK` (when set) or `<add-ons folder>\look.json` two folders above the program, and watches it live. The interface language follows the rustyfiles look file or `--lang`.
- **Add-on lifecycle:** installed, updated and removed by rustyfiles; no `uninstall` argument is needed because rustypad changes nothing outside its own settings and recovery folders. Settings (`%APPDATA%\rustypad\settings.json`) and recovery data survive updates and removal.
- **Open/Save dialogs:** rustypad uses the standard modern COM dialogs. rustyfiles' optional per-user hook can present its own picker when the user has enabled **"rustyfiles in Open / Save dialogs"**. This hook is not a documented add-on API; when it is disabled or unavailable, the standard modern Windows dialog is used. `RUSTYFILES_WINDOWS_DIALOG=1` and `RUSTYFILES_DIALOG_OFF=1` bypass the hook for testing.
- **Environment stays untouched:** rustypad does not clear or rewrite `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE` or `RUSTYFILES_LOOK`. An isolated rustyfiles instance keeps its picker in its own config/instance group; if no rustyfiles instance is running in that group, rustyfiles' `--pick` helper starts a picker-only process with the same isolated config.
- **Default text editor:** the desired **rustyfiles → Add-ons → rustypad → Settings → "Use rustypad as the default text editor"** toggle is **not implemented**, because rustyfiles currently has no generic add-on settings or editor-registration API (settings pages are hardcoded for five first-party add-ons). A manual workaround is to choose **Settings → System → Tools → Text editor (F4) → Browse** and select `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe`; this works for installed rustyfiles copies only, breaks for portable/isolated copies and versioned paths, and multi-file F4 opens only the first file. rustypad never changes that setting by itself. Details and the upstream proposal are in [docs/INTEGRATION.md](docs/INTEGRATION.md).

> [!IMPORTANT]
> The rustyfiles picker and the `current` junction layout are not documented add-on APIs. They are used as the upstream application provides them and may change. See [docs/INTEGRATION.md](docs/INTEGRATION.md) and [docs/UPSTREAM_TRACKING.md](docs/UPSTREAM_TRACKING.md).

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
| `test-recovery-e2e.bat` | Automated real-process recovery check with Win32 window messages |
| `addon-check.bat` | Local readiness report |

The crate is split into desktop modules (`document`, `file_io`, `file_dialog`, `look`, `theme`, `materials`, `settings`, `recovery`, `i18n`, `cli`, `app`) with non-UI logic kept testable. GPUI 0.3.0 comes from crates.io; `rf-glass` is pinned to rustyfiles' audited commit and `vendor/gpui_renderer_d3d11` carries the single-line composition patch needed by HyperGlass. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Tests and verification

**Current status (2026-12-28, 0.1.1 released):**

| Check | Result |
|---|---|
| Public CI run [`52206337057`](https://github.com/thebefast6239/rustypad/actions/runs/52206337057) | **success** on `main` at `2f5f727` (job "Format, lint, test, build, audit (Windows x64)"); `cargo test --locked`, audit, builds all passed. Non-blocking annotation: Node.js 20 deprecation warning for the pinned actions (they still succeeded; not re-pinned) |
| Release run [`52209788540`](https://github.com/thebefast6239/rustypad/actions/runs/52209788540) | **success** on tag `v0.1.1` (`2f5f727`): read-only `build` job and write-only `publish` job both green; release [`v0.1.1`](https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1) published 2026-12-28T02:55:24Z by `github-actions[bot]` with exactly 4 assets all uploaded by `github-actions[bot]` |
| Official `rustypad-0.1.1-x64.zip` | **6,575,782 bytes**, SHA-256 `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e` (from `release-metadata.json`; `.sha256`, `rustypad-256.png` and `release-metadata.json` are the other 3 release assets) |
| `check.bat` (local) | **PASS** - fmt `--check`, check, clippy `-D warnings`, tests, debug + release builds, `cargo audit` 0.23.0 exit 0 (2 allowed unmaintained-crate warnings `paste`, `ttf-parser`; no known vulnerabilities) |
| `cargo test --locked` (local) | **138 reported passed; 127 tests actually executed** (81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`). **11 file-symlink test bodies skipped locally** (non-admin, Windows error 1314) - not counted as verified locally; the helper fails instead of skipping under `CI`/`GITHUB_ACTIONS`, so the green CI and release-build test jobs mean they ran there (inferred from the passing jobs; raw CI logs require GitHub sign-in) |
| `test-recovery-e2e.bat` | **8/8**, `E2E_RECOVERY_OK` |
| `package.bat` | Local build PASS (`origin: local-build`; local-only hash/size are never catalog values) |
| `addon-check.bat` | Stage A PASS; Stages B/C show `[----]` locally because the public release metadata is not copied into `dist\` (the 0.1.1 catalog entry/patch generated from the real release are in `dist\`) |
| Catalog update prep | `prepare-addon-entry.ps1` fixed during the real run and run against the real `v0.1.1` release (exit 0) generates the updated `rustypad` entry and minimal patch; upstream catalog tests with the updated entry passed (13/13 `addons_page`, 1/1 `who_made_an_addon`); catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) is open (not merged). Its upstream PR CI run `52219521222` overall failed only because the pre-existing `deny` job fails on other upstream PRs too (build/test jobs including `test` passed; PR changes only `addons.json`); the catalog still lists 0.1.0 |
| Independent review | Round 1 on `50229b4`: APPROVE WITH FIXES (MEDIUM retarget bug + stale version/docs); round 2 on full candidate: APPROVE WITH FIXES (no BLOCKER/HIGH; documentation findings + fingerprint hardening); findings fixed; delta re-review confirmed |

**Live checks on 2026-12-28** (isolated configs; evidence in `.agent/reports/`, not tracked): rustyfiles picker with hook enabled (Open EN/RU, Save As, overwrite prompt, opening an existing file, Cancel and focus restoration, Unicode + spaces, recovery during an open dialog, isolated env opens picker-only process in the isolated profile); standard modern Windows dialog with the hook disabled; recovered text after kill; isolated rustyfiles stand with public 0.1.0 install, local manifest simulation to local 0.1.1 (settings/recovery preserved, old version removed), Open/restore, Remove with unsaved text, standalone recovery/save and live `look.json` theme switch.

**Not yet verified:** the 11 file-symlink test bodies have never been executed locally on this non-admin machine (they are skipped); the public CI and release-build test jobs passed and the helper fails closed under `CI`/`GITHUB_ACTIONS`, so they ran there, but direct CI log text is not publicly readable without GitHub sign-in. Still untested: real public 0.1.0 → public 0.1.1 update with the published 0.1.1 release (the 2026-12-28 stand update used a local build); `install/Open/live look/Remove` over HTTPS with the published 0.1.1 release; live rustyfiles-unavailable fallback (source-verified DLL fallback to standard dialog); injected COM dialog failure; standard Windows dialog Unicode path; full interactive `test-addon-lifecycle.bat`; DPI 125/150%, physical Cyrillic/IME, full appearance click-through, forced GPU failure/old Windows fallback and ARM64. The local package hash/size is never a catalog value.

## Limitations

- Single window, single document. Tabs, find/replace, line numbers, recent files, font selection, drag and drop and larger-file handling are future 0.2.0 work.
- UTF-8 (with or without BOM) only; UTF-16/UTF-32 and legacy encodings are refused without conversion. Files larger than 16 MB are refused.
- Existing-file metadata preservation covers creation time, DACL, ADS, hidden and system attributes; EFS/encryption/compression/owner/SACL are not preserved or verified, and hard links are broken by `ReplaceFileW`.
- Link-swap, external-change and new-file rename races are narrowed by re-checking before replacement but remain best-effort; a kept 1175-1177 temporary file inherits the folder's ACL.
- rustyfiles add-on settings / default-editor toggle is not available upstream; the manual `text_editor_path` workaround has the limitations above.
- Windows 11 x64 is the target and only verified platform. ARM64, macOS and Linux are not provided. Binaries are not code-signed.

## Your data

- Settings: `%APPDATA%\rustypad\settings.json` (legacy `%APPDATA%\RustyPad\settings.json` read fallback). Only appearance mode, local theme and word wrap.
- Recovery: `%LOCALAPPDATA%\rustypad\recovery\recovery-<pid>-<stamp>.json` (unsaved text only, while modified).
- `RUSTYPAD_CONFIG_DIR` redirects settings and recovery for tests; `RUSTYFILES_LOOK`/`look.json` is read-only to rustypad.
- **No network access, no telemetry, no ads, no accounts, no self-updater.** No registry writes, no autostart entries, no file associations, no administrator requests. Document contents never appear in logs, settings or error messages; recovery snapshots are the only place document text is stored.
- rustypad keeps nothing inside the versioned add-on folder and never modifies rustyfiles settings or Windows file associations. See [SECURITY.md](SECURITY.md).

## Documentation

| Document | Contents |
|---|---|
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | Modules, look.json contract, materials, file safety, dialogs, recovery |
| [INTEGRATION.md](docs/INTEGRATION.md) | rustyfiles contract, picker/dialog research, editor integration status |
| [PROJECT_STATUS.md](docs/PROJECT_STATUS.md) | Verified state, review history, live/stand evidence, pending items |
| [ROADMAP.md](docs/ROADMAP.md) | 0.1.0, 0.1.1, 0.2.0 and later plans |
| [RELEASE.md](docs/RELEASE.md) | Release stages, CI/release workflow, catalog update procedure |
| [ADDON_COMPLIANCE.md](docs/ADDON_COMPLIANCE.md) | Requirement-by-requirement add-on audit |
| [ADDON_SUBMISSION.md](docs/ADDON_SUBMISSION.md) | Catalog submission record (0.1.0) and 0.1.1 catalog update (release facts, PR draft, pending submission) |
| [UPSTREAM_TRACKING.md](docs/UPSTREAM_TRACKING.md) | Audited rustyfiles revisions and contract tracking |
| [CHANGELOG.md](CHANGELOG.md) | Version history |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Dependency licenses and notices |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Contributing, security and community |

## License

[MIT](LICENSE). rustypad is an independent community project, not affiliated with or endorsed by the rustyfiles author.
