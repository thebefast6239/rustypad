# Security Policy

rustypad edits users' files, so file integrity and privacy are taken seriously.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes (current development line) |

Older or unreleased builds are not supported.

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
  line. Binary files, unsupported encodings (UTF-16/UTF-32 starting with a
  BOM), invalid UTF-8, and files larger than 16 MB are refused untouched.
- Saves are atomic (temporary file in the same folder, flushed, then renamed)
  and check the target's recorded fingerprint before replacing it. Read-only
  files are never overwritten. External changes prompt the user instead of
  being overwritten silently.
- Settings live in `%APPDATA%\rustypad\settings.json` and contain only the
  appearance mode, local theme and word-wrap preference. Local recovery
  snapshots of unsaved text live outside the add-on folder in
  `%LOCALAPPDATA%\rustypad\recovery` while a document is modified and are
  removed after save/discard/clean close. Cleanup touches only exact-identity
  record(s) of the current session or the offered snapshot (never folder-wide
  deletion), so multiple rustypad processes share the folder safely; write or
  cleanup failures are surfaced to the user. Document contents are never stored
  in settings, logs, error messages, or the add-on folder.
- `look.json` is read-only input from RustyFiles (or located two folders above
  the program); rustypad never writes it. Malformed or hostile files are ignored
  with fallback to the last valid look.
- No autostart entries, scheduled tasks, services or elevation. Published 0.1.1
  uses read-only registry access. In development builds, **Set up** registers
  a `.txt` candidate under the current user only. Windows controls `UserChoice`;
  rustypad never writes it. The launch command quotes both paths and uses `--`.
  **Remove listing** and the single `--uninstall` argument remove matching
  values owned by this copy. No settings, recovery records or documents are
  deleted. Select another default before removal and unregister a standalone
  copy before moving it. See [integration](docs/INTEGRATION.md#editor-integration-unreleased).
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
and the tag release workflow. Current result: no known vulnerabilities, two
allowed unmaintained transitive-dependency warnings without fixed upgrades
(`paste 1.0.15` RUSTSEC-2024-0436, `ttf-parser 0.25.1` RUSTSEC-2026-0192).
Dependencies are pinned in `Cargo.lock`; `rf-glass` is pinned to a RustyFiles
git commit and `vendor/gpui_renderer_d3d11` is an Apache-2.0 copy of the
official 0.3.0 crate with one documented line changed. See
`THIRD_PARTY_NOTICES.md`.
