# Security Policy

rustypad edits users' files, so file integrity and privacy are taken seriously.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.1 (latest public release) | Yes — listed in the RustyFiles catalog |
| 0.1.2 (local release candidate) | Development build only; not published or supported as a release yet |

The repository is at version 0.1.2 as a local release candidate (not pushed,
tagged, published or cataloged). Older builds are not supported.

## Reporting a vulnerability

**Please do not open a public issue for a security problem.**

Once the repository is public on GitHub, use **Security → Report a
vulnerability** (GitHub private vulnerability reporting) on the repository page.
If private reporting is not available, contact the maintainer privately through
the contact options on their GitHub profile. Do not include real user documents
or secrets in a report; use minimal synthetic examples.

Please include:

- rustypad version and Windows version;
- a clear description of the problem and its impact;
- steps to reproduce (with synthetic test files only);
- whether the issue could cause data loss, silent file modification, or code
  execution.

This is a volunteer project, so responses are provided on a best-effort basis.
There is no bug bounty program.

## Security-relevant properties of rustypad

- rustypad has no telemetry, analytics, ads, accounts, or background network
  requests. It does not open network connections at runtime.
- Files are read only when the user opens them or passes a path on the command
  line. In the 0.1.2 line, reading supports UTF-8 (with or without BOM), UTF-16
  LE/BE (with or without BOM), Windows-1251, Windows-1252, CP866 and KOI8-R;
  detection is strict and legacy, ambiguous or BOM-less UTF-16 files open only
  through an explicit user choice with previews — never by silent conversion.
  Binary files, invalid data and files larger than 32 MiB raw / 64 MiB decoded
  are refused untouched; unrepresentable characters on save are reported before
  disk is touched. The published 0.1.1 release reads UTF-8 only with a 16 MB
  limit.
- Saves are atomic (temporary file in the same folder, flushed, then renamed)
  and check the target's recorded fingerprint before replacing it. Read-only
  files are never overwritten. External changes prompt the user instead of
  being overwritten silently.
- Settings live in `%APPDATA%\rustypad\settings.json` and contain only
  preferences (appearance mode, local theme, word wrap; in 0.1.2 also line
  numbers, editor font/size and restore-session). `recent.json` stores file
  paths only (10 entries). Per-process session files
  (`session-<pid>-<stamp>.json` beside settings) store metadata only (paths,
  cursor, anchor, scroll) — never document text — and are restored only for
  dead-owner sessions and clean path tabs. Local recovery snapshots of unsaved
  text live outside the add-on folder in `%LOCALAPPDATA%\rustypad\recovery`
  per modified tab and are removed after save/discard/clean close. Cleanup
  touches only exact-identity record(s) of the current session or the offered
  snapshot (never folder-wide deletion), so multiple rustypad processes share
  the folder safely; the **File → Recovery Snapshots…** manager can restore a
  snapshot into a new tab or delete one identity-checked record after
  confirmation (no bulk/automatic deletion); write or cleanup failures are
  surfaced to the user. The 49 interface locale catalogs are embedded in the
  executable. Document contents are never stored in settings, recents,
  session files, logs, error messages, or the add-on folder.
- `look.json` is read-only input from RustyFiles (or located two folders above
  the program); rustypad never writes it. Malformed or hostile files are ignored
  with fallback to the last valid look.
- No autostart entries, scheduled tasks, services or elevation. Published 0.1.1
  uses read-only registry access. In 0.1.2 development builds, **Set up**
  registers a `.txt` candidate under the current user only (`winreg`
  transaction; no elevation). Windows controls `UserChoice`; rustypad never
  writes it. The launch command quotes both paths and uses `--`. **Remove
  listing** and the exact single `--uninstall` argument remove matching values
  owned by this copy (other arguments do not run cleanup); no settings, recents,
  session or recovery records or documents are deleted. `RUSTYPAD_CONFIG_DIR`/
  `RUSTYFILES_CONFIG_DIR` isolate the app from system registration. Select
  another default before removal and unregister a standalone copy before moving
  it. Real registry registration/removal is not live-verified (unit tests use
  rolled-back synthetic transactions). **Do not add `uninstall` to the catalog
  entry before maintainer coordination** — see
  [integration](docs/INTEGRATION.md#editor-integration-unreleased).
- Builds are not code-signed. Download binaries only from the repository's
  GitHub Releases once published, and verify the published SHA-256 checksum.

## Out of scope for this policy

- Issues in third-party dependencies that do not affect rustypad's build or
  runtime; please report those upstream as well.
- Reports that require the attacker to already control the user's machine,
  clipboard, or administrator account, unless they reveal a specific rustypad
  weakness.
- Social engineering or denial-of-service against GitHub infrastructure.

## Dependency checks

`cargo audit` (pinned `cargo-audit` 0.23.0) runs as part of `check.bat`, CI,
and the tag release workflow. Current result (2026-12-29 local check for the
0.1.2 candidate; public CI has not run for 0.1.2): exit 0, no known
vulnerabilities, two allowed unmaintained transitive-dependency warnings
without fixed upgrades (`paste 1.0.15` RUSTSEC-2024-0436, `ttf-parser 0.25.1`
RUSTSEC-2026-0192). Dependencies are pinned in `Cargo.lock`; `rf-glass` is
pinned to a RustyFiles git commit and `vendor/gpui_renderer_d3d11` is an
Apache-2.0 copy of the official 0.3.0 crate with one documented line changed.
0.1.2 adds no network/runtime dependency for localization (embedded JSON) or
encodings (Windows API); `winreg 0.56` (transactions) is used only for the
explicit `.txt` registration/cleanup. See `THIRD_PARTY_NOTICES.md`.
