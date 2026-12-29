//! Local recovery snapshots for unsaved text.
//!
//! RustyFiles updates or removes an add-on from its own interface and may end
//! a running add-on process without a graceful close. To make that safe for
//! unsaved work, rustypad keeps a local snapshot of modified documents in its
//! own data folder (`%LOCALAPPDATA%\rustypad\recovery` or beside an isolated
//! `RUSTYPAD_CONFIG_DIR`). Snapshots are:
//!
//! - written atomically only while a document has unsaved changes;
//! - deleted after a successful save, a discarded prompt, or a clean close;
//! - offered once at the next start if their owning process is no longer alive;
//! - restored only into a new, unsaved document, so recovery can never
//!   overwrite an original file;
//! - handed over by writing the restored document's new snapshot before
//!   removing the offered source snapshot, reporting any source-cleanup I/O
//!   error so it can be retried without risking the restore;
//! - deleted only by exact snapshot identity, never by enumerating and
//!   clearing the shared folder (several rustypad processes may run at once).
//!
//! Snapshot files hold document text, so they live in this dedicated folder
//! and are never written to logs, settings, or the add-on folder.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::file_io::{LineEnding, TextEncoding};

/// Snapshot layout version.
pub const RECOVERY_VERSION: u32 = 1;
const PREFIX: &str = "recovery-";
const SUFFIX: &str = ".json";
static STAMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// One unsaved-document snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryRecord {
    /// Snapshot layout version.
    pub version: u32,
    /// Process that wrote the snapshot.
    pub pid: u32,
    /// Unique per session within the process.
    pub stamp: u64,
    /// Wall clock time of the last write, in milliseconds since the Unix epoch.
    pub saved_at_ms: u64,
    /// File the document came from, if it had a path.
    pub original_path: Option<String>,
    /// Encoding to keep if the text is restored.
    pub encoding: TextEncoding,
    /// Line ending to keep if the text is restored.
    pub line_ending: LineEnding,
    /// Normalized (`\n`) document text.
    pub text: String,
}

/// Result of handing a recovered snapshot over to a restored document's own
/// snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreHandoff {
    /// Path of the freshly written snapshot for the restored document.
    pub new_path: PathBuf,
    /// Whether the offered source snapshot was removed.
    pub source_removed: bool,
    /// Whether checking or removing the offered source snapshot failed with an
    /// I/O error (as opposed to the source simply being missing or already
    /// changed). The new snapshot is still written; source cleanup should be
    /// retried later.
    pub source_cleanup_error: bool,
}

/// Outcome of cleaning up leftover recovery temporary files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TempCleanupReport {
    /// Complete snapshots promoted from a dead process's temporary file.
    pub promoted: usize,
    /// Redundant temporary files removed because a newer final snapshot exists.
    pub removed: usize,
    /// Temporary files left untouched because an operation failed.
    pub failed: usize,
}

/// Milliseconds since the Unix epoch.
pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// A unique session stamp for this process.
pub fn new_session_stamp() -> u64 {
    let counter = STAMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    now_millis().wrapping_mul(1000).wrapping_add(counter)
}

impl RecoveryRecord {
    /// Builds a snapshot for the current process.
    pub fn new(
        stamp: u64,
        original_path: Option<String>,
        encoding: TextEncoding,
        line_ending: LineEnding,
        text: String,
    ) -> Self {
        Self {
            version: RECOVERY_VERSION,
            pid: std::process::id(),
            stamp,
            saved_at_ms: now_millis(),
            original_path,
            encoding,
            line_ending,
            text,
        }
    }

    /// Snapshot path inside `dir`.
    pub fn path_in(&self, dir: &Path) -> PathBuf {
        dir.join(format!("{PREFIX}{}-{}{SUFFIX}", self.pid, self.stamp))
    }
}

/// Parses `recovery-<pid>-<stamp>.json`, accepting only the canonical spelling
/// with plain decimal digits for both numbers.
fn parse_record_file_name(name: &str) -> Option<(u32, u64)> {
    let rest = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let (pid_text, stamp_text) = rest.split_once('-')?;
    let all_digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(pid_text) || !all_digits(stamp_text) {
        return None;
    }
    let pid = pid_text.parse::<u32>().ok()?;
    let stamp = stamp_text.parse::<u64>().ok()?;
    // Reject non-canonical spellings such as leading zeros.
    (name == format!("{PREFIX}{pid}-{stamp}{SUFFIX}")).then_some((pid, stamp))
}

/// Parses `recovery-<pid>-<stamp>.json.tmp`, accepting only the canonical
/// spelling.
fn parse_temp_file_name(name: &str) -> Option<(u32, u64)> {
    parse_record_file_name(name.strip_suffix(".tmp")?)
}

/// Parses snapshot bytes and checks that the record belongs to `pid` and
/// `stamp` with the supported layout version.
fn parse_record_bytes(bytes: &[u8], pid: u32, stamp: u64) -> Option<RecoveryRecord> {
    let record: RecoveryRecord = serde_json::from_slice(bytes).ok()?;
    (record.version == RECOVERY_VERSION && record.pid == pid && record.stamp == stamp)
        .then_some(record)
}

/// Reads one snapshot payload and checks that it belongs to `pid` and `stamp`.
fn read_record_file(path: &Path, pid: u32, stamp: u64) -> Option<RecoveryRecord> {
    let bytes = fs::read(path).ok()?;
    parse_record_bytes(&bytes, pid, stamp)
}

/// Writes a snapshot atomically and returns its path. The temporary file is
/// removed if any step fails.
pub fn write_record(dir: &Path, record: &RecoveryRecord) -> io::Result<PathBuf> {
    write_record_file(dir, record, false)
}

/// Writes a snapshot atomically, flushes its contents to disk, and returns its
/// path. The temporary file is removed if any step fails.
pub fn write_record_synced(dir: &Path, record: &RecoveryRecord) -> io::Result<PathBuf> {
    write_record_file(dir, record, true)
}

fn write_record_file(dir: &Path, record: &RecoveryRecord, sync: bool) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = record.path_in(dir);
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec(record)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let write_result = (|| -> io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&bytes)?;
        if sync {
            file.sync_all()?;
        }
        Ok(())
    })();
    if let Err(error) = write_result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(path)
}

/// Reads one snapshot file; corrupt, incomplete, future-version, or
/// file-name/record-mismatched files are ignored and left untouched.
pub fn read_record(path: &Path) -> Option<RecoveryRecord> {
    let (pid, stamp) = parse_record_file_name(path.file_name()?.to_str()?)?;
    read_record_file(path, pid, stamp)
}

/// Deletes one snapshot; a missing file counts as already removed. Other I/O
/// failures are returned to the caller.
pub fn remove_record(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Removes one snapshot only if the file still equals `record`. Returns `true`
/// only when a file was actually removed; missing, replaced, corrupt,
/// future-version, or mismatched files are left untouched. Read and removal
/// I/O failures (other than a missing file) are returned to the caller.
pub fn remove_record_checked(dir: &Path, record: &RecoveryRecord) -> io::Result<bool> {
    let path = record.path_in(dir);
    match fs::read(&path) {
        Ok(bytes) => {
            if parse_record_bytes(&bytes, record.pid, record.stamp).as_ref() != Some(record) {
                return Ok(false);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    }
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Handoff of a recovered snapshot to a new document session.
///
/// The restored document's snapshot is written (and flushed) first. Only then
/// is the offered source snapshot removed, and only when its file still equals
/// `source`. The new snapshot is safe even when the old source cannot be
/// removed, so an I/O error while checking or deleting the source still
/// returns `Ok` with `source_removed == false` and
/// `source_cleanup_error == true`; a missing or already-changed source reports
/// `source_removed == false` and `source_cleanup_error == false`. The caller
/// can retry source cleanup later. Rejects empty text and any handoff that
/// would write over the source snapshot before touching the disk.
pub fn handoff_restore(
    dir: &Path,
    source: &RecoveryRecord,
    new_record: &RecoveryRecord,
) -> io::Result<RestoreHandoff> {
    if source.text.is_empty() || new_record.text.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "recovery handoff requires non-empty text",
        ));
    }
    if new_record.path_in(dir) == source.path_in(dir) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "recovery handoff would overwrite the source snapshot",
        ));
    }
    let new_path = write_record_synced(dir, new_record)?;
    let (source_removed, source_cleanup_error) = match remove_record_checked(dir, source) {
        Ok(true) => (true, false),
        Ok(false) => (false, false),
        Err(_) => (false, true),
    };
    Ok(RestoreHandoff {
        new_path,
        source_removed,
        source_cleanup_error,
    })
}

/// Cleans up leftover recovery temporary files written by processes that are
/// no longer alive. See [`cleanup_stale_temps_in`].
pub fn cleanup_stale_temps(dir: &Path) -> TempCleanupReport {
    cleanup_stale_temps_in(dir, std::process::id(), process_alive)
}

/// Cleans up leftover recovery temporary files from dead processes without
/// touching live owners, the caller's own files, invalid/partial files, or
/// unknown final snapshots.
///
/// Only names matching `recovery-<pid>-<stamp>.json.tmp` are considered. A
/// complete, valid temp file from a dead process is promoted to its final
/// name when no final snapshot exists, or when the existing final snapshot is
/// older. When the existing final snapshot is at least as new, the redundant
/// temp file is removed. Existing corrupt/future/mismatched final snapshots
/// are never overwritten, and partial or invalid temp files are preserved.
pub fn cleanup_stale_temps_in(
    dir: &Path,
    own_pid: u32,
    alive: impl Fn(u32) -> bool,
) -> TempCleanupReport {
    let promote = |temp_path: &Path, final_path: &Path, report: &mut TempCleanupReport| {
        match fs::rename(temp_path, final_path) {
            Ok(()) => report.promoted += 1,
            // Another starting instance already moved the temp file.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => report.failed += 1,
        }
    };
    let mut report = TempCleanupReport::default();
    let Ok(entries) = fs::read_dir(dir) else {
        return report;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some((pid, stamp)) = file_name.to_str().and_then(parse_temp_file_name) else {
            continue;
        };
        if pid == own_pid || alive(pid) {
            continue;
        }
        let temp_path = entry.path();
        let Some(temp_record) = read_record_file(&temp_path, pid, stamp) else {
            // Partial, corrupt, future-version, or mismatched temp: preserve it.
            continue;
        };
        if temp_record.text.is_empty() {
            continue;
        }
        let final_path = dir.join(format!("{PREFIX}{pid}-{stamp}{SUFFIX}"));
        match fs::symlink_metadata(&final_path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                promote(&temp_path, &final_path, &mut report);
            }
            Ok(_) => {
                let Some(final_record) = read_record(&final_path) else {
                    // Unknown, corrupt, future-version, or mismatched final:
                    // keep both files untouched.
                    continue;
                };
                if final_record.saved_at_ms >= temp_record.saved_at_ms {
                    match fs::remove_file(&temp_path) {
                        Ok(()) => report.removed += 1,
                        // Already removed (for example by another starting
                        // instance): nothing left to clean up.
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {
                            report.removed += 1;
                        }
                        Err(_) => report.failed += 1,
                    }
                } else {
                    promote(&temp_path, &final_path, &mut report);
                }
            }
            Err(_) => report.failed += 1,
        }
    }
    report
}

/// Lists all valid snapshot files in `dir`, newest first, reporting directory
/// open errors. A missing directory counts as empty; invalid, corrupt,
/// future-version, mismatched or non-canonically named files are skipped and
/// preserved. Individual unreadable directory entries are skipped rather than
/// failing the whole listing.
pub fn list_records_checked(dir: &Path) -> io::Result<Vec<RecoveryRecord>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut records: Vec<RecoveryRecord> = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        if let Some(record) = read_record(&entry.path()) {
            records.push(record);
        }
    }
    sort_records_newest_first(&mut records);
    Ok(records)
}

/// Sorts snapshots newest first (`saved_at_ms`, then `stamp`, then `pid`
/// descending so the order is deterministic).
fn sort_records_newest_first(records: &mut [RecoveryRecord]) {
    records.sort_by_key(|record| std::cmp::Reverse((record.saved_at_ms, record.stamp, record.pid)));
}

/// Lists all valid snapshot files in `dir`, newest first. Directory open
/// failures yield an empty list; per-entry errors are skipped (see
/// [`list_records_checked`], which reports directory open errors).
pub fn list_records(dir: &Path) -> Vec<RecoveryRecord> {
    list_records_checked(dir).unwrap_or_default()
}

/// One row of the Recovery Snapshots manager: a valid snapshot, its canonical
/// file path and whether its owning process is still running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagerSnapshot {
    /// The valid snapshot record.
    pub record: RecoveryRecord,
    /// Canonical file path inside the recovery folder.
    pub path: PathBuf,
    /// Whether the snapshot's owning process is still alive.
    pub live: bool,
}

/// Builds Recovery Snapshots manager rows from valid records: own-process and
/// empty-text snapshots are excluded (restoring an empty snapshot always
/// fails), live-owner rows are flagged, and rows are sorted newest first
/// (`saved_at_ms` desc, then `stamp` desc, then `pid` desc).
pub fn manager_snapshots(
    records: Vec<RecoveryRecord>,
    dir: &Path,
    own_pid: u32,
    alive: impl Fn(u32) -> bool,
) -> Vec<ManagerSnapshot> {
    let mut snapshots: Vec<ManagerSnapshot> = records
        .into_iter()
        .filter(|record| record.pid != own_pid && !record.text.is_empty())
        .map(|record| {
            let live = alive(record.pid);
            let path = record.path_in(dir);
            ManagerSnapshot { record, path, live }
        })
        .collect();
    snapshots.sort_by_key(|snapshot| {
        std::cmp::Reverse((
            snapshot.record.saved_at_ms,
            snapshot.record.stamp,
            snapshot.record.pid,
        ))
    });
    snapshots
}

/// Picks the newest non-empty snapshot whose process is not alive and is not
/// `own_pid`, using a caller-supplied liveness check.
pub fn find_recoverable_for_process(
    dir: &Path,
    own_pid: u32,
    alive: impl Fn(u32) -> bool,
) -> Option<RecoveryRecord> {
    list_records(dir)
        .into_iter()
        .find(|record| !record.text.is_empty() && record.pid != own_pid && !alive(record.pid))
}

/// Picks the newest non-empty snapshot whose process is not alive, using a
/// caller-supplied liveness check.
pub fn find_recoverable_in(dir: &Path, alive: impl Fn(u32) -> bool) -> Option<RecoveryRecord> {
    find_recoverable_for_process(dir, std::process::id(), alive)
}

/// Picks the newest non-empty snapshot left by a process that is no longer
/// running.
pub fn find_recoverable(dir: &Path) -> Option<RecoveryRecord> {
    find_recoverable_for_process(dir, std::process::id(), process_alive)
}

/// Whether a process with `pid` is still running.
#[cfg(windows)]
pub fn process_alive(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, GetLastError};
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // GetExitCodeProcess reports STILL_ACTIVE as 259.
    const STILL_ACTIVE: u32 = 259;
    if pid == 0 {
        return false;
    }
    // SAFETY: `OpenProcess` returns either a valid owned handle or an error;
    // the handle is closed exactly once, and `exit_code` points to a live u32.
    unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(handle) => {
                let mut exit_code = 0u32;
                let queried = GetExitCodeProcess(handle, &mut exit_code).is_ok();
                let _ = CloseHandle(handle);
                queried && exit_code == STILL_ACTIVE
            }
            // Access denied means the process exists but belongs to someone else.
            Err(_) => GetLastError() == ERROR_ACCESS_DENIED,
        }
    }
}

/// Whether a process with `pid` is still running.
#[cfg(not(windows))]
pub fn process_alive(pid: u32) -> bool {
    pid != 0 && Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustypad-recovery-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn record(pid: u32, stamp: u64, saved: u64, text: &str) -> RecoveryRecord {
        RecoveryRecord {
            version: RECOVERY_VERSION,
            pid,
            stamp,
            saved_at_ms: saved,
            original_path: Some(r"C:\Notes\Привет.txt".to_string()),
            encoding: TextEncoding::Utf8Bom,
            line_ending: LineEnding::Crlf,
            text: text.to_string(),
        }
    }

    fn write_temp(dir: &Path, record: &RecoveryRecord) -> PathBuf {
        let path = record.path_in(dir).with_extension("json.tmp");
        fs::write(&path, serde_json::to_vec(record).unwrap()).unwrap();
        path
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_snapshot_round_trips_unicode_text_and_exact_metadata() {
        let dir = temp_dir("roundtrip");
        let original = record(4242, 7, 1000, "Привет, мир!\n😀\n");
        let path = write_record(&dir, &original).unwrap();
        assert!(path.starts_with(&dir));
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("recovery-4242-7")
        );
        let loaded = read_record(&path).unwrap();
        assert_eq!(loaded, original);
        assert_eq!(loaded.encoding, TextEncoding::Utf8Bom);
        assert_eq!(loaded.line_ending, LineEnding::Crlf);
        assert_eq!(loaded.text, "Привет, мир!\n😀\n");
        assert!(
            fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .all(|e| !e.file_name().to_string_lossy().ends_with(".tmp"))
        );
        remove_record(&path).unwrap();
        assert!(!path.exists());
        remove_record(&path).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writing_again_replaces_the_same_session_snapshot() {
        let dir = temp_dir("replace");
        let first = record(77, 1, 100, "first");
        let path = write_record(&dir, &first).unwrap();
        let second = record(77, 1, 200, "second version");
        let path2 = write_record_synced(&dir, &second).unwrap();
        assert_eq!(path, path2);
        assert_eq!(read_record(&path).unwrap().text, "second version");
        assert_eq!(list_records(&dir).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_empty_and_future_snapshots_are_ignored() {
        let dir = temp_dir("corrupt");
        fs::write(dir.join("recovery-1-1.json"), b"{ not json").unwrap();
        fs::write(dir.join("unrelated.json"), b"{}").unwrap();
        let mut future = record(2, 2, 300, "future");
        future.version = 99;
        fs::write(
            dir.join("recovery-2-2.json"),
            serde_json::to_vec(&future).unwrap(),
        )
        .unwrap();
        let good = record(3, 3, 100, "good");
        write_record(&dir, &good).unwrap();
        let empty = record(4, 4, 500, "");
        write_record(&dir, &empty).unwrap();

        assert_eq!(list_records(&dir), vec![empty.clone(), good.clone()]);
        let found = find_recoverable_in(&dir, |_| false).unwrap();
        assert_eq!(found.text, "good", "newest non-empty snapshot is chosen");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_name_and_record_mismatches_are_ignored_and_preserved() {
        let dir = temp_dir("mismatch");
        let genuine = record(10, 1, 100, "genuine");
        write_record(&dir, &genuine).unwrap();
        let bytes = serde_json::to_vec(&genuine).unwrap();

        // Valid record bytes stored under another pid/stamp file name.
        let wrong_stamp = dir.join("recovery-10-2.json");
        fs::write(&wrong_stamp, &bytes).unwrap();
        let wrong_pid = dir.join("recovery-11-1.json");
        fs::write(&wrong_pid, &bytes).unwrap();
        // Non-canonical or malformed names.
        let malformed = [
            "recovery-010-1.json",
            "recovery-+10-1.json",
            "recovery-10-1-1.json",
            "recovery-12-1.JSON",
            "recovery-10--1.json",
        ];
        for name in malformed {
            fs::write(dir.join(name), &bytes).unwrap();
        }

        assert_eq!(read_record(&wrong_stamp), None);
        assert_eq!(read_record(&wrong_pid), None);
        for name in malformed {
            assert_eq!(read_record(&dir.join(name)), None, "{name}");
        }
        assert_eq!(list_records(&dir), vec![genuine.clone()]);
        assert_eq!(find_recoverable_in(&dir, |_| false), Some(genuine));

        // Mismatched files are never deleted by cleanup or checked removal.
        assert!(wrong_stamp.is_file() && wrong_pid.is_file());
        for name in malformed {
            assert!(dir.join(name).is_file(), "{name} must be preserved");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshots_of_live_processes_are_not_offered() {
        let dir = temp_dir("alive");
        let old = record(10, 1, 100, "older");
        let new = record(20, 2, 200, "newer");
        write_record(&dir, &old).unwrap();
        write_record(&dir, &new).unwrap();
        let alive = |pid: u32| pid == 20;
        assert_eq!(find_recoverable_in(&dir, alive).unwrap().text, "older");
        assert_eq!(find_recoverable_in(&dir, |_| true), None);

        // A record claiming this process's own pid is never self-restored.
        let own = record(std::process::id(), 3, 300, "own");
        write_record(&dir, &own).unwrap();
        assert_eq!(
            find_recoverable_in(&dir, |_| false).unwrap().text,
            "newer",
            "own pid is excluded while another dead process has newer text"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_recoverable_for_process_respects_own_pid_and_empty_text() {
        let dir = temp_dir("find-explicit");
        let own_pid = 700;
        let live_pid = 701;
        let dead_old = record(702, 1, 100, "old dead");
        let live_new = record(live_pid, 1, 300, "live newer");
        let own_new = record(own_pid, 1, 400, "own newer");
        let empty_newest = record(703, 1, 500, "");
        write_record(&dir, &dead_old).unwrap();
        write_record(&dir, &live_new).unwrap();
        write_record(&dir, &own_new).unwrap();
        write_record(&dir, &empty_newest).unwrap();

        // The newest record is empty and therefore never offered; own and live
        // processes are skipped as well.
        assert_eq!(
            find_recoverable_for_process(&dir, own_pid, |pid| pid == live_pid),
            Some(dead_old.clone())
        );
        assert_eq!(find_recoverable_for_process(&dir, own_pid, |_| true), None);
        assert_eq!(
            find_recoverable_for_process(&dir, own_pid, |_| false).map(|found| found.text),
            Some("live newer".to_string()),
            "explicit own pid is excluded"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checked_removal_deletes_only_the_offered_record() {
        let dir = temp_dir("checked");
        let offered = record(20, 1, 100, "offered");
        let path = write_record(&dir, &offered).unwrap();
        let sibling = record(21, 1, 100, "sibling");
        let sibling_path = write_record(&dir, &sibling).unwrap();

        assert!(remove_record_checked(&dir, &offered).unwrap());
        assert!(!path.exists());
        assert!(
            !remove_record_checked(&dir, &offered).unwrap(),
            "second removal reports nothing was removed"
        );
        assert!(sibling_path.is_file(), "sibling snapshot is never touched");
        assert_eq!(read_record(&sibling_path), Some(sibling));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checked_removal_preserves_replaced_corrupt_and_future_files() {
        let dir = temp_dir("checked-replaced");
        let offered = record(30, 1, 100, "offered");
        let path = write_record(&dir, &offered).unwrap();

        // Same session path, newer content: the offered record is stale.
        let replaced = record(30, 1, 200, "replaced");
        write_record(&dir, &replaced).unwrap();
        assert!(!remove_record_checked(&dir, &offered).unwrap());
        assert_eq!(read_record(&path), Some(replaced));

        // Corrupt payload at the same path.
        fs::write(&path, b"{ not json").unwrap();
        assert!(!remove_record_checked(&dir, &offered).unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"{ not json");

        // Future-version payload at the same path.
        let mut future = offered.clone();
        future.version = 99;
        fs::write(&path, serde_json::to_vec(&future).unwrap()).unwrap();
        assert!(!remove_record_checked(&dir, &offered).unwrap());
        assert_eq!(
            fs::read(&path).unwrap(),
            serde_json::to_vec(&future).unwrap()
        );

        // Missing file: nothing to remove.
        fs::remove_file(&path).unwrap();
        assert!(!remove_record_checked(&dir, &offered).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checked_removal_reports_io_errors_instead_of_treating_them_as_gone() {
        let dir = temp_dir("checked-errors");
        let offered = record(40, 1, 100, "offered");
        let path = offered.path_in(&dir);
        fs::create_dir_all(&path).unwrap();
        assert!(remove_record_checked(&dir, &offered).is_err());
        assert!(path.is_dir(), "existing path is not removed on failure");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_handoff_writes_new_snapshot_and_removes_only_the_source() {
        let dir = temp_dir("handoff");
        let source = record(4242, 7, 1000, "recovered text");
        let source_path = write_record(&dir, &source).unwrap();
        let sibling = record(4343, 8, 1100, "other instance");
        let sibling_path = write_record(&dir, &sibling).unwrap();
        let new_record = record(std::process::id(), 99, 2000, "recovered text");

        let handoff = handoff_restore(&dir, &source, &new_record).unwrap();
        assert_eq!(handoff.new_path, new_record.path_in(&dir));
        assert!(handoff.source_removed);
        assert!(!handoff.source_cleanup_error);
        assert!(!source_path.exists());
        assert_eq!(read_record(&handoff.new_path), Some(new_record));
        assert_eq!(
            read_record(&sibling_path),
            Some(sibling),
            "other snapshots are never touched"
        );
        assert!(
            file_names(&dir).iter().all(|name| !name.ends_with(".tmp")),
            "no temporary file is left behind"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_handoff_failure_keeps_source_and_succeeds_on_retry() {
        let dir = temp_dir("handoff-fail");
        let source = record(4242, 7, 1000, "recovered text");
        let source_path = write_record(&dir, &source).unwrap();
        let new_record = record(std::process::id(), 99, 2000, "recovered text");
        let blocked = new_record.path_in(&dir);
        let temp_path = blocked.with_extension("json.tmp");
        // A directory at the destination path makes the atomic rename fail.
        fs::create_dir_all(&blocked).unwrap();

        assert!(handoff_restore(&dir, &source, &new_record).is_err());
        assert_eq!(read_record(&source_path), Some(source.clone()));
        assert!(!temp_path.exists(), "temporary file is cleaned up");

        fs::remove_dir_all(&blocked).unwrap();
        let handoff = handoff_restore(&dir, &source, &new_record).unwrap();
        assert!(handoff.source_removed);
        assert!(!handoff.source_cleanup_error);
        assert!(!source_path.exists());
        assert_eq!(read_record(&handoff.new_path), Some(new_record));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_handoff_reports_only_source_cleanup_io_errors() {
        let dir = temp_dir("handoff-cleanup-error");
        let own = std::process::id();

        // Source path exists as a directory: checking/removing it is an I/O
        // error, not a benign missing/changed source. The new snapshot is
        // still written and the blocked path is preserved.
        let blocked_source = record(4242, 7, 1000, "recovered text");
        let blocked_source_path = blocked_source.path_in(&dir);
        fs::create_dir_all(&blocked_source_path).unwrap();
        let new_record = record(own, 99, 2000, "recovered text");

        let handoff = handoff_restore(&dir, &blocked_source, &new_record).unwrap();
        assert_eq!(handoff.new_path, new_record.path_in(&dir));
        assert!(!handoff.source_removed);
        assert!(handoff.source_cleanup_error);
        assert_eq!(read_record(&handoff.new_path), Some(new_record));
        assert!(blocked_source_path.is_dir());

        // Missing source: benign, no cleanup error.
        let missing_source = record(4242, 8, 1000, "missing source");
        let new_after_missing = record(own, 100, 2000, "new after missing");
        let handoff = handoff_restore(&dir, &missing_source, &new_after_missing).unwrap();
        assert!(!handoff.source_removed);
        assert!(!handoff.source_cleanup_error);
        assert_eq!(read_record(&handoff.new_path), Some(new_after_missing));

        // Already replaced source: benign, no cleanup error; replaced content
        // stays untouched.
        let offered = record(4242, 9, 1000, "original");
        let offered_path = write_record(&dir, &offered).unwrap();
        let replaced = record(4242, 9, 3000, "replaced");
        write_record(&dir, &replaced).unwrap();
        let new_after_replaced = record(own, 101, 2000, "new after replaced");
        let handoff = handoff_restore(&dir, &offered, &new_after_replaced).unwrap();
        assert!(!handoff.source_removed);
        assert!(!handoff.source_cleanup_error);
        assert_eq!(read_record(&offered_path), Some(replaced));
        assert_eq!(read_record(&handoff.new_path), Some(new_after_replaced));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_handoff_rejects_empty_text_and_source_collision() {
        let dir = temp_dir("handoff-reject");
        let source = record(4242, 7, 1000, "source");
        let source_path = write_record(&dir, &source).unwrap();
        let own = std::process::id();

        let empty_new = record(own, 99, 2000, "");
        let error = handoff_restore(&dir, &source, &empty_new).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);

        let empty_source = record(4242, 8, 1000, "");
        let fresh_new = record(own, 99, 2000, "new");
        let error = handoff_restore(&dir, &empty_source, &fresh_new).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);

        let colliding = record(source.pid, source.stamp, 3000, "collides");
        let error = handoff_restore(&dir, &source, &colliding).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);

        assert_eq!(read_record(&source_path), Some(source));
        assert_eq!(file_names(&dir), vec!["recovery-4242-7.json".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_temp_cleanup_promotes_newest_complete_and_drops_redundant() {
        let dir = temp_dir("cleanup");
        let own_pid = std::process::id();

        // Dead-owner complete temp without a final snapshot: promoted.
        let dead = record(500, 1, 1000, "dead temp text");
        let dead_temp = write_temp(&dir, &dead);

        // Dead-owner temp older than an existing final: removed.
        let older_final = record(501, 1, 2000, "newer final");
        let older_final_path = write_record(&dir, &older_final).unwrap();
        let older_temp = write_temp(&dir, &record(501, 1, 1000, "older temp"));

        // Dead-owner temp newer than an existing final: promoted over it.
        let stale_final = record(502, 1, 1000, "stale final");
        let stale_final_path = write_record(&dir, &stale_final).unwrap();
        let newer_temp_record = record(502, 1, 3000, "newer temp");
        let newer_temp = write_temp(&dir, &newer_temp_record);

        let report = cleanup_stale_temps_in(&dir, own_pid, |_| false);
        assert_eq!(
            report,
            TempCleanupReport {
                promoted: 2,
                removed: 1,
                failed: 0,
            }
        );
        assert!(!dead_temp.exists());
        let dead_final = dead.path_in(&dir);
        assert_eq!(read_record(&dead_final), Some(dead));
        assert!(!older_temp.exists());
        assert_eq!(read_record(&older_final_path), Some(older_final));
        assert!(!newer_temp.exists());
        assert_eq!(read_record(&stale_final_path), Some(newer_temp_record));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_temp_cleanup_preserves_live_invalid_and_unknown_files() {
        let dir = temp_dir("cleanup-keep");
        let own_pid = std::process::id();
        let alive_pid = 600;

        let own_temp = write_temp(&dir, &record(own_pid, 1, 1000, "own temp"));
        let live_temp = write_temp(&dir, &record(alive_pid, 1, 1000, "live temp"));

        let dead = 601;
        let partial = dead_temp_path(&dir, dead, 1);
        fs::write(&partial, b"{\"version\":1").unwrap();
        let empty_temp = write_temp(&dir, &record(dead, 2, 1000, ""));
        let mut future_temp_record = record(dead, 3, 1000, "future");
        future_temp_record.version = 99;
        let future_temp = write_temp(&dir, &future_temp_record);
        let mismatch_temp = dead_temp_path(&dir, dead, 4);
        fs::write(
            &mismatch_temp,
            serde_json::to_vec(&record(dead, 99, 1000, "mismatch")).unwrap(),
        )
        .unwrap();

        // Valid dead-owner temp beside a corrupt final: both stay untouched.
        let corrupt_final_record = record(602, 1, 1000, "corrupt final");
        let corrupt_final_path = corrupt_final_record.path_in(&dir);
        fs::write(&corrupt_final_path, b"{ not json").unwrap();
        let blocked_temp = write_temp(&dir, &record(602, 1, 5000, "valid temp"));

        // Valid dead-owner temp beside a future-version final: both untouched.
        let mut future_final = record(603, 1, 1000, "future final");
        future_final.version = 99;
        let future_final_path = future_final.path_in(&dir);
        fs::write(
            &future_final_path,
            serde_json::to_vec(&future_final).unwrap(),
        )
        .unwrap();
        let future_temp_beside_final = write_temp(&dir, &record(603, 1, 5000, "valid temp"));

        // Unrelated names are never considered.
        let unrelated = dir.join("notes.txt");
        fs::write(&unrelated, b"keep").unwrap();
        let unrelated_temp = dir.join("other.json.tmp");
        fs::write(&unrelated_temp, b"keep").unwrap();

        let report = cleanup_stale_temps_in(&dir, own_pid, |pid| pid == alive_pid);
        assert_eq!(report, TempCleanupReport::default());
        for path in [
            &own_temp,
            &live_temp,
            &partial,
            &empty_temp,
            &future_temp,
            &mismatch_temp,
            &blocked_temp,
            &corrupt_final_path,
            &future_temp_beside_final,
            &future_final_path,
            &unrelated,
            &unrelated_temp,
        ] {
            assert!(path.is_file(), "{} must be preserved", path.display());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    fn dead_temp_path(dir: &Path, pid: u32, stamp: u64) -> PathBuf {
        dir.join(format!("recovery-{pid}-{stamp}.json.tmp"))
    }

    #[test]
    fn remove_record_reports_io_failures_and_ignores_missing_files() {
        let dir = temp_dir("remove-errors");
        assert!(remove_record(&dir.join("missing.json")).is_ok());
        assert!(
            remove_record(&dir).is_err(),
            "a directory is reported instead of silently ignored"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn current_process_is_alive_and_invalid_pids_are_not() {
        assert!(process_alive(std::process::id()));
        assert!(!process_alive(0));
        assert!(!process_alive(u32::MAX));
        let dir = temp_dir("missing");
        let missing = dir.join("does-not-exist");
        assert_eq!(find_recoverable_in(&missing, |_| false), None);
        assert_eq!(
            cleanup_stale_temps_in(&missing, std::process::id(), |_| false),
            TempCleanupReport::default()
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_records_checked_reports_directory_errors_and_skips_invalid_files() {
        let dir = temp_dir("list-checked");
        // A missing directory is empty, not an error.
        assert!(
            list_records_checked(&dir.join("missing"))
                .expect("missing folder is empty, not an error")
                .is_empty()
        );
        assert_eq!(list_records(&dir.join("missing")), Vec::new());

        // A file where the recovery folder is expected is an error.
        let file_as_dir = dir.join("not-a-directory");
        fs::write(&file_as_dir, b"file").unwrap();
        assert!(list_records_checked(&file_as_dir).is_err());
        assert_eq!(list_records(&file_as_dir), Vec::new());

        // Valid snapshots are returned newest first; corrupt, future,
        // mismatched and non-canonical files are skipped and preserved.
        let older = record(10, 1, 100, "older");
        let newer = record(11, 2, 300, "newer");
        write_record(&dir, &older).unwrap();
        write_record(&dir, &newer).unwrap();
        let corrupt = dir.join("recovery-12-1.json");
        fs::write(&corrupt, b"{ not json").unwrap();
        let mut future = record(13, 1, 500, "future");
        future.version = 99;
        let future_path = dir.join("recovery-13-1.json");
        fs::write(&future_path, serde_json::to_vec(&future).unwrap()).unwrap();
        let mismatched = dir.join("recovery-14-1.json");
        fs::write(
            &mismatched,
            serde_json::to_vec(&record(15, 1, 600, "x")).unwrap(),
        )
        .unwrap();
        let non_canonical = dir.join("recovery-016-1.json");
        fs::write(
            &non_canonical,
            serde_json::to_vec(&record(16, 1, 700, "y")).unwrap(),
        )
        .unwrap();

        assert_eq!(
            list_records_checked(&dir).unwrap(),
            vec![newer.clone(), older.clone()]
        );
        assert_eq!(list_records(&dir), vec![newer, older]);
        for path in [&corrupt, &future_path, &mismatched, &non_canonical] {
            assert!(path.is_file(), "{} must be preserved", path.display());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn manager_snapshots_exclude_own_pid_flag_live_and_sort_newest_first() {
        let dir = Path::new(r"C:\Users\me\AppData\Local\rustypad\recovery");
        let own = record(10, 1, 500, "own");
        let live = record(20, 1, 400, "live");
        let dead_newer_stamp = record(31, 5, 300, "dead stamp 5");
        let dead_older_stamp = record(32, 2, 300, "dead stamp 2");
        let dead_old = record(33, 1, 100, "dead old");
        let empty = record(34, 9, 900, "");
        let snapshots = manager_snapshots(
            vec![
                dead_old.clone(),
                own.clone(),
                empty,
                dead_older_stamp.clone(),
                live.clone(),
                dead_newer_stamp.clone(),
            ],
            dir,
            10,
            |pid| pid == 20,
        );
        let order: Vec<&RecoveryRecord> = snapshots.iter().map(|entry| &entry.record).collect();
        assert_eq!(
            order,
            vec![&live, &dead_newer_stamp, &dead_older_stamp, &dead_old]
        );
        assert!(snapshots[0].live);
        assert!(snapshots[1..].iter().all(|entry| !entry.live));
        assert!(
            snapshots.iter().all(|entry| entry.record.pid != own.pid),
            "own-process snapshots are never listed"
        );
        assert!(
            snapshots.iter().all(|entry| !entry.record.text.is_empty()),
            "empty-text snapshots are never listed"
        );
        for entry in &snapshots {
            assert_eq!(entry.path, entry.record.path_in(dir));
            assert_eq!(entry.path.parent(), Some(dir));
        }
        // Empty input and an always-alive process still produce no own rows.
        assert_eq!(
            manager_snapshots(Vec::new(), dir, 10, |_| false),
            Vec::new()
        );
        assert!(manager_snapshots(vec![own.clone()], dir, 10, |_| true).is_empty());
    }
}
