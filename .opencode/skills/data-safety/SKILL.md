---
name: data-safety
description: File preservation, atomic saves, external-change conflicts, read-only protection and recovery snapshot rules for rustypad; mandatory before any save/recovery change.
---

# Data safety rules

User data safety is priority #1 for rustypad. Use this skill before touching
`src/file_io.rs`, `src/recovery.rs`, `src/document.rs`, save/open flows in
`src/app.rs`, settings persistence, packaging/remove behavior, or when auditing
data-loss risk.

## Reading (`src/file_io.rs`)

- Check metadata first; reject directories and files > 16 MiB
  (`MAX_FILE_SIZE = 16 * 1024 * 1024`), also apply a hard `take(MAX + 1)` cap.
- Detect UTF-32/UTF-16 BOMs before binary checks and refuse them with a clear
  unsupported-encoding error (never silently convert).
- Strip UTF-8 BOM and remember `TextEncoding::{Utf8, Utf8Bom}`; refuse NUL bytes,
  invalid UTF-8, and disallowed control characters (allowed: `\t`, `\n`, `\r`,
  `\x0C`).
- Detect dominant line ending (CRLF wins ties, default CRLF), normalize text to
  `\n` for editing, restore original convention on save.
- Fingerprint = raw byte length + mtime (when available) + SHA-256 of raw bytes.
- On any read error, the file is untouched.

## Writing (`file_io::write_text_file` is the only allowed save path)

Current implementation (0.1.1, released 2026-12-28 as tag `v0.1.1` =
`2f5f727` on `main`; base commit `50229b4` plus 0.1.1 review/release commits;
the 0.1.0 release used temp+rename only):

- **Resolve first (`resolve_target`).** `std::path::absolute(logical)`, then
  canonicalize the parent folder (follows intermediate symbolic links and
  directory junctions) and follow the leaf symlink chain with
  `symlink_metadata`/`read_link` up to `MAX_SYMLINK_HOPS = 64` (absolute and
  relative targets; root-relative targets joined like Windows). Result:
  resolved non-link path + `exists` + `logical_path` (canonical location of
  the logical path itself without following a leaf link), captured in the
  **same resolution pass**. Missing parent → `ParentMissing`; access
  denied → `PermissionDenied`; loop (Windows error 1921, Unix `ELOOP`) or >64
  hops → `SymlinkLoop`; other → `SaveError::Io`. **The link itself is never
  replaced or deleted** (except the old 0.1.0 release behavior).
- **Checks run on the resolved target** while the logical path stays in
  `document.path`, window title, dialogs and messages (e.g. `ReadOnly(logical)`).
  `SaveExpectation`: `Absent` → `Conflict(Appeared)` if a target exists;
  `ConfirmedOverwrite` → accepts existing file or dangling link; `Match(fp)` →
  retargeted resolved path `Conflict(Retargeted)` first (even with identical
  content/len/mtime), **including retarget to a missing target, to a directory
  or with a changed junction parent** (`DiskFingerprint.logical_target` +
  `is_retargeted`), then a deleted file/link → `Conflict(DeletedExternally)`,
  directory `IsDirectory`, changed len/mtime/SHA-256 `Conflict(ModifiedExternally)`.
  Directories/read-only targets are refused. Reading through a link loop is
  localized `ReadFileError::SymlinkLoop` EN/RU (0.1.1 review fix). A Save As
  retarget race for a **different chosen path** shows
  `save_as_retargeted_message` instead of offering Reload (which would load a
  foreign link into the current document); a retarget of the document's own
  path keeps `Cancel` + `Reload from Disk`. The EN/RU strings and pure
  `is_retargeted`/retarget logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the Save As retarget race itself is
  not automated.
- **Temp:** unique sibling `.name.rustypad-<pid>-<attempt>.tmp` in the resolved
  target's folder with `create_new` (retry to 100), `write_all` + `sync_all`,
  drop handle. Verify expectation again; if the resolved path changed →
  `Conflict(Retargeted)`.
- **Replace:** on Windows, if the resolved target exists →
  `ReplaceFileW(resolved, temp, null, 0, null, null)` (flags 0: no
  `REPLACEFILE_WRITE_THROUGH`, no `IGNORE_*`; no backup name; same folder meets
  the same-volume requirement). If the target is absent (new file, dangling
  link whose target folder exists) or non-Windows → `fs::rename(temp, target)`.
  Preserved locally verified: creation time, DACL, ADS, hidden and system
  attributes — asserted by the single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`, which checks
  hidden and system attributes plus DACL (SDDL), ADS and creation time; there
  is no separate attribute test. Per Windows docs it also preserves short
  name/object ID/encryption/compression, but rustypad does not claim or test
  EFS/owner/SACL preservation. Hard links are
  broken by `ReplaceFileW` (other hard-link names keep old content).
  `DiskFingerprint` records `resolved_target: Option<PathBuf>`,
  `logical_target: Option<PathBuf>` and the post-save checksum/length; both
  fingerprint fields come from one resolution (at load one `resolve_target`
  call; after save from the final `second` `ResolvedTarget`), with no
  independent second parent resolution.
- **Error mapping:** `ReplaceFileW` Win32 2 → `Conflict(DeletedExternally)`
  (not `ParentMissing`), 5/32/33 → `PermissionDenied`, 1175 →
  `ReplaceRemoveFailed`, 1176 → `ReplaceMoveFailed`, 1177 → `ReplaceIncomplete`,
  other → `Io`. 1175/1176/1177 **keep the temp file**
  (`keeps_temporary_file`) because the message tells the user where the new
  text is; the EN/RU messages state the honest possible states (1175 both names
  kept; 1176 temp holds new text, original may be missing or old because no
  backup was requested; 1177 old file renamed to an unknown name in the same
  folder, temp holds new text). The `Replace*` errors store the temp path
  normalized by `display_path` (no `\\?\` / `\\?\UNC\` verbatim prefix) and the
  wording says "temporary file"/"во временном файле" (no "next to it"/"рядом").
  Other failures remove the temp and leave the target untouched.
- Never write directly/truncate the destination, never silently overwrite an
  externally changed/deleted/retargeted file; UI conflict dialog:
  `ModifiedExternally` (`Cancel` / `Reload from Disk` / `Overwrite Anyway`),
  `DeletedExternally` (`Cancel` / `Save Again`), `Appeared` (`Cancel` /
  `Overwrite`), `Retargeted` (**only `Cancel` + `Reload from Disk`**; own
  title/message EN+RU; states rustypad did not write to the new target).
- `same_file_path` (public) / `same_resolved_path`: resolve links first, then
  compare exact equality; for existing paths compare exact `fs::canonicalize`
  results (canonicalize returns on-disk case and the long name instead of an
  8.3 alias, so distinct files in case-sensitive Windows folders stay
  distinct); if exactly one path exists they are different; only when both
  paths are missing or cannot be canonicalized does an ASCII-case-insensitive
  lexical comparison apply (best-effort). If link resolution itself fails,
  `same_file_path` falls back to absolute lexical paths.
- Save As relies on Windows' own overwrite prompt for an existing chosen path
  (`FOS_OVERWRITEPROMPT`).
- Documented limits (do not silently "fix" without a dedicated task):
  - a link swap between the final resolution re-check and `ReplaceFileW`/rename
    is a best-effort race (no handle-relative NT API); Windows `ReplaceFileW`
    requires the replacement on the same volume, met because the temp is
    created in the target folder;
  - an external content change between the second hash check and `ReplaceFileW`
    is best-effort; the absent-target rename can overwrite a file that appeared
    concurrently; the temp file inherits the folder ACL, so a kept 1175–1177
    temp can be broader than a restrictive target DACL;
  - EFS detection is not implemented; EFS/encryption/compression/owner/SACL
    preservation is not claimed or verified; hard links are broken (by design
    of `ReplaceFileW`, documented and tested);
  - orphaned sibling save temp files can remain after a crash before replace
    and may hold the newest bytes; they are kept deliberately on 1175–1177 and
    left in place rather than auto-deleted;
  - saves are not capped at the 16 MiB read limit (refusing Save could block
    saving an open document and risk loss);
  - external changes are detected on save (not live-watched).

## Local recovery (`src/recovery.rs`, `src/app.rs`, `src/i18n.rs`)

- Folder: `%LOCALAPPDATA%\rustypad\recovery` (or `<RUSTYPAD_CONFIG_DIR>\
  recovery`); never inside add-on folder. Snapshots are the only place document
  text is persisted besides explicit document saves. Never log/print document
  text; never store it in settings or error messages. Snapshot files are JSON.
- Record schema v1 (unchanged): `version` (1), `pid`, `stamp`, `saved_at_ms`,
  `original_path` (optional), `encoding`, `line_ending`, normalized `text`.
- File identity: canonical name `recovery-<pid>-<stamp>.json` (plain decimal
  digits, no leading zeros). `read_record` accepts a file only when the name
  parses canonically and the JSON has `version == 1` with matching `pid` and
  `stamp`. Corrupt, incomplete, future-version, mismatched, non-canonical and
  unrelated files are ignored and **preserved**. Empty-text records are
  readable/listed but never offered.
- **No folder-wide deletion.** `recovery::remove_all` is gone; never reintroduce
  enumeration-and-delete. Only exact-identity record operations are allowed:
  - `remove_record(path)` — removes one known session snapshot path; missing
    file is `Ok`, other I/O errors are returned;
  - `remove_record_checked(dir, record)` — reads the canonical path, requires
    the file to still equal `record` (pid/stamp/version/content equality), then
    removes it; missing/replaced/corrupt/future/mismatched files stay untouched;
    read/removal I/O errors are returned.
  Several rustypad processes share the folder safely. A discard/restore/cleanup
  must never touch other live or dead instances' snapshots, offered/sibling
  snapshots, or invalid files.
- Writes: `write_record` (atomic `fs::File::create` temp + `write_all` +
  rename; used by debounce timers) and `write_record_synced` (adds
  `sync_all` before close/rename; used by restore handoff and pre-prompt flush).
  Temp is `<name>.json.tmp`; any failure removes the temp and leaves the
  previous final snapshot untouched. Writes are synchronous on the UI thread in
  0.1.0.
- Timing: while modified and non-empty, typing marks dirty and arms a 900 ms
  trailing debounce (`RECOVERY_DEBOUNCE`) plus a single 2 s max-interval
  watchdog (`RECOVERY_MAX_INTERVAL`) that fires once while typing continues
  without a pause. No leading write on the first keystroke. `flush_recovery_sync`
  runs before **every** unsaved prompt (window close and menu New/Open/Exit),
  cancels timers, and rewrites synced when dirty, write failed, or the recorded
  snapshot file is missing. `session_path` is updated only after a successful
  write; failures keep the previous known-good path, `dirty = true`,
  `write_failed = true`.
- Restore handoff (`handoff_restore(dir, source, new_record) -> RestoreHandoff
  { new_path, source_removed, source_cleanup_error }`): reject empty text or a
  colliding destination path before touching disk; write + `sync_all` the
  restored document's new snapshot (current pid/stamp, same text/encoding/line
  ending, `original_path: None`) FIRST; only then checked-remove the offered
  source. Missing/changed source → `false/false` (benign); removal I/O error →
  `false/true` (new snapshot is safe; source cleanup retried via
  `pending_source` on next write/clear). If the handoff write fails, the
  dialog stays open with inline localized `RecoveryRestoreFailed`, and the
  source, document, editor and session stay untouched. Restored text opens as a
  new untitled modified document and never overwrites the original path.
- Discard: removes only the offered record via `remove_record_checked`; I/O
  error keeps the dialog open with inline `RecoveryDiscardFailed`. Not Now /
  Escape keeps the snapshot. Only one dead snapshot is offered per start;
  siblings stay for later starts.
- Startup: `cleanup_stale_temps` / `cleanup_stale_temps_in(dir, own_pid, alive)`
  runs before `find_recoverable` and returns `TempCleanupReport { promoted,
  removed, failed }`. Only canonical `recovery-<pid>-<stamp>.json.tmp` of dead
  PIDs (own/live skipped) are considered: a complete valid non-empty dead-owner
  temp is promoted to its final name when no final exists or the final is older
  (`saved_at_ms`); a redundant older temp is removed when a valid final is at
  least as new; partial/corrupt/empty/future/mismatch temps and corrupt/future/
  mismatched finals stay untouched; failures counted. Any `failed > 0` shows
  "Old recovery copy not removed" in the status bar until the next start.
  `find_recoverable` picks the newest non-empty record whose PID is not alive
  and not the current process.
- Lifecycle: successful save, load, New, discard, clean close clear only this
  session's snapshot + `pending_source` (`clear_recovery_sync`); removal failure
  is re-tracked and sets cleanup warning. Never touches offered/sibling
  snapshots.
- Surfaced failures (no text/paths in messages, EN+RU in `src/i18n.rs`):
  status bar danger `RecoveryStatusFailed` (`Recovery copy not saved` /
  `Копия не сохранена`) when modified and `write_failed`;
  `RecoveryCleanupFailed` (`Old recovery copy not removed` / `Старая копия не
  удалена`) when own/pending source cleanup or startup stale-temp cleanup
  failed; unsaved prompt uses `i18n::unsaved_message(lang, recovery_failed)`
  which appends `RecoveryCloseWarning`; recovery dialog inline
  `RecoveryRestoreFailed` / `RecoveryDiscardFailed`.
- Liveness (`process_alive`): Windows `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`
  + `GetExitCodeProcess` (`STILL_ACTIVE == 259`); access denied treated as
  alive; `pid == 0` dead. PID reuse / exit code 259 / access denied keep a dead
  snapshot from being offered (conservative, never overwrites live data).
- Honest limits (do not overclaim): up to ~900 ms of typing after a pause or
  ~2 s during continuous typing can be lost on forced termination; timer
  snapshots are not `sync_all` (power-loss durability weaker than document
  save; forced process termination is safe); full-document JSON serialise+write
  synchronously on the UI thread every ≤2 s can jank on large 16 MiB documents
  (not benchmarked); partial dead-owner temps are preserved indefinitely;
  persistent delete failure can leave a duplicate/stale snapshot (warning
  shown; data preserved); handoff write failure blocks restore until fixed
  (source kept); startup cleanup warning lasts until next start.

## Tests and review requirements

- Changes here need unit/integration tests with temp directories (never real
  user documents): encoding/BOM, CRLF/LF, binary/oversize refusal, conflict
  detection, read-only/dir errors, atomic failure leaves target untouched,
  junction folder following and junction retarget, hard-link alias behavior,
  the single Windows `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`: hidden +
  system plus DACL/ADS/creation time),
  symlink target/relative-chain save, cross-folder symlink save (target
  updated, no temp debris in the link folder, plus Save As over it), Save As
  over a symlink, retargeted-link conflicts (existing/missing/directory target,
  identical metadata), deleted symlink, read-only target behind a link,
  dangling-link policy, symlink loop (read + save), `ReplaceFileW` error
  mapping + kept temp + `display_path` verbatim-prefix stripping, recovery
  roundtrip/identity/corruption/handoff/stale-temp/multi-instance
  (`tests/file_io.rs` 35 test functions, 24 executed locally; `tests/recovery.rs`
  16 integration tests with real child processes; unit tests in
  `src/file_io.rs`, `src/recovery.rs` and `src/i18n.rs`). **11 file-symlink
  test bodies skip on a non-admin machine without Developer Mode** (Windows
  error 1314; explicit `SKIP`; they fail instead of skipping when
  `CI`/`GITHUB_ACTIONS` is set) — never report them as verified locally. Full
  `check.bat` passed on 2026-12-28: `cargo test --locked` reports **138 passed**
  = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`; `--nocapture` prints
  11 `SKIP ... Windows error 1314` lines, so **127 tests actually executed**
  locally = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; the 11
  file-symlink bodies are not verified locally. The helper fails closed under
  `CI`/`GITHUB_ACTIONS`; the public CI run `52206337057` and release workflow
  run `52209788540` both passed `cargo test --locked` (release `v0.1.1`, ZIP
  6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`), so they did not skip in CI
  (inferred from the passing jobs; raw CI logs require GitHub sign-in).
  Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
  BLOCKER/HIGH), round 2 on the full candidate **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; documentation/wording findings plus optional LOW fingerprint
  hardening); all findings addressed and final delta re-review confirmed before
  the local commit. Local package `dist\rustypad-0.1.1-x64.zip` (re-ran
  2026-12-28: 6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`) is local-only, never catalog values; the earlier
  6,579,007-byte `07595d81...f7f9967` local build is historical. Catalog PR
  #7111 was merged 2026-12-28T15:08:44Z (merge commit `9af80104`) and the
  catalog now lists 0.1.1 (experimental; 29 entries at 2026-12-29 `main`
  `fecd741a`, `rustypad` index 23, last `rustytree`).
- `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`) is the automated
  real-process check (Win32 window messages, isolated temp config,
  `E2E_RECOVERY_OK`) — requires an interactive desktop, not in `check.bat`/CI,
  not a substitute for manual GUI review. Manual steps live in the owner's
  local, Git-ignored `docs/MANUAL_TESTING.md` §6.
- Data-safety changes require the full relevant checks and **mandatory
  independent `reviewer`** before handoff; BLOCKER/HIGH findings block.
- Report honestly what was automated-tested vs simulated vs manually verified
  vs unverified.
