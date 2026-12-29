//! Per-process session metadata for restoring open file tabs.
//!
//! Session files live in their own folder (`%LOCALAPPDATA%\rustypad\session`
//! with an `APPDATA` fallback, or `<RUSTYPAD_CONFIG_DIR>\session`) and are
//! named canonically `session-<pid>-<stamp>.json`. Each rustypad process owns
//! one file so several processes never overwrite each other's state, and only
//! files written by processes that are no longer running are offered for
//! restore.
//!
//! A session stores only cleanly reopenable metadata for tabs that have a
//! saved path: absolute file paths, cursor/selection offsets and scroll
//! offsets — never document text. The version-1 schema is clean-only: there is
//! no `recovery_stamp`, hash or snapshot overlay field, and unsaved text is
//! never blended into session tabs. Unsaved text stays exclusively in the
//! separate recovery snapshots folder; restoring a session only reopens clean
//! file tabs from disk, and the existing recovery dialog still offers unsaved
//! text as an untitled document afterwards.
//!
//! Restoring a session is synchronous and bounded by
//! [`SESSION_RESTORE_BYTE_BUDGET`] (32 MiB of raw file bytes across all
//! restored tabs), so a session with many or very large files cannot freeze
//! startup indefinitely. Files beyond that budget are skipped with the
//! session-skipped notice; the user can open them afterwards via recent files
//! or the command line (background loading during restore is not implemented).
//!
//! Writes are atomic through a sibling `<name>.json.tmp` file; leftover
//! temporary files from dead processes are removed at startup by
//! [`cleanup_stale_session_temps`]. Corrupt, future-version, file-name-
//! mismatched or non-canonical files are ignored and left untouched; removal is
//! always identity-checked against the exact record and never deletes
//! live-owner, corrupt or foreign files.

use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Session layout version.
pub const SESSION_VERSION: u32 = 1;
/// Maximum number of tabs stored in or restored from one session.
pub const MAX_SESSION_TABS: usize = 100;
/// Number of newest dead-owner session files kept when pruning.
pub const SESSION_KEEP_DEAD: usize = 3;
/// Maximum total raw file bytes restored synchronously at startup. Files that
/// would exceed this budget are skipped with the skipped notice.
pub const SESSION_RESTORE_BYTE_BUDGET: u64 = 32 * 1024 * 1024;
/// Maximum characters accepted in a stored session tab path (matches the
/// recent-files limit).
const MAX_SESSION_PATH_CHARS: usize = 4096;
const PREFIX: &str = "session-";
const SUFFIX: &str = ".json";

/// One process's session metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    /// Session layout version (must be [`SESSION_VERSION`]).
    pub version: u32,
    /// Process that wrote the session.
    pub pid: u32,
    /// Unique per process run; part of the canonical file name.
    pub stamp: u64,
    /// Wall clock time of the last write, in milliseconds since the Unix epoch.
    pub saved_at_ms: u64,
    /// Index of the active tab in [`Self::tabs`].
    pub active_tab: usize,
    /// Path tabs in strip order (never untitled or loading tabs).
    pub tabs: Vec<SessionTab>,
}

/// Whether `next_len` more raw bytes fit within `budget` after `used` bytes
/// have already been accepted. Never overflows.
pub fn session_budget_allows(used: u64, next_len: u64, budget: u64) -> bool {
    next_len <= budget && used.saturating_add(next_len) <= budget
}

/// Metadata for one saved-path tab. No document text is ever stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionTab {
    /// Absolute file path. Empty, overlong (> 4096 chars), relative or
    /// control-character paths are skipped during sanitization.
    pub path: String,
    /// Caret position in UTF-8 bytes (clamped to the text when restored).
    #[serde(default)]
    pub cursor: usize,
    /// Selection anchor in UTF-8 bytes; `None` for a collapsed caret.
    #[serde(default)]
    pub anchor: Option<usize>,
    /// Vertical scroll offset in logical pixels (`<= 0.0`; normalized to `0.0`
    /// when non-finite or positive).
    #[serde(default)]
    pub scroll_y: f64,
}

impl SessionTab {
    /// Builds one path-tab entry.
    pub fn new(
        path: impl Into<String>,
        cursor: usize,
        anchor: Option<usize>,
        scroll_y: f64,
    ) -> Self {
        Self {
            path: path.into(),
            cursor,
            anchor,
            scroll_y,
        }
    }
}

impl SessionRecord {
    /// Builds a version-1 record for the current process.
    pub fn new(stamp: u64, active_tab: usize, tabs: Vec<SessionTab>) -> Self {
        Self {
            version: SESSION_VERSION,
            pid: std::process::id(),
            stamp,
            saved_at_ms: crate::recovery::now_millis(),
            active_tab,
            tabs,
        }
    }

    /// Path of this record's canonical file inside `dir`.
    pub fn path_in(&self, dir: &Path) -> PathBuf {
        dir.join(canonical_file_name(self.pid, self.stamp))
    }
}

/// Canonical session file name `session-<pid>-<stamp>.json`.
fn canonical_file_name(pid: u32, stamp: u64) -> String {
    format!("{PREFIX}{pid}-{stamp}{SUFFIX}")
}

/// Parses `session-<pid>-<stamp>.json`, accepting only the canonical spelling
/// with plain decimal digits for both numbers (no leading zeros, signs, extra
/// separators or different case).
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
    (name == canonical_file_name(pid, stamp)).then_some((pid, stamp))
}

/// Parses `session-<pid>-<stamp>.json.tmp`, accepting only the canonical
/// spelling.
fn parse_temp_file_name(name: &str) -> Option<(u32, u64)> {
    let final_name = name.strip_suffix(".tmp")?;
    let (pid, stamp) = parse_record_file_name(final_name)?;
    (name == format!("{PREFIX}{pid}-{stamp}{SUFFIX}.tmp")).then_some((pid, stamp))
}

/// Normalizes a scroll offset: finite negative values are kept, anything else
/// (non-finite, positive or either signed zero) becomes `0.0`.
fn sanitize_scroll_y(scroll_y: f64) -> f64 {
    if scroll_y.is_finite() && scroll_y < 0.0 {
        scroll_y
    } else {
        0.0
    }
}

/// Whether a stored tab path is usable: non-empty, at most
/// [`MAX_SESSION_PATH_CHARS`] characters, free of control characters and
/// absolute (so a session restored from a different working directory can
/// never resolve a relative path to the wrong file).
fn valid_tab_path(path: &str) -> bool {
    !path.is_empty()
        && path.chars().count() <= MAX_SESSION_PATH_CHARS
        && !path.chars().any(char::is_control)
        && Path::new(path).is_absolute()
}

/// Returns a copy with sanitized tabs (valid absolute paths, cap of
/// [`MAX_SESSION_TABS`], normalized scroll offsets) and `active_tab` remapped
/// through the kept tabs: if the original active tab is kept its new index is
/// used; otherwise the last kept tab (or 0 when none remain) is selected.
fn sanitize_record(record: &SessionRecord) -> SessionRecord {
    let mut sanitized = record.clone();
    let original_active = record.active_tab;
    let mut kept = Vec::with_capacity(record.tabs.len().min(MAX_SESSION_TABS));
    let mut kept_active = None;
    for (index, tab) in record.tabs.iter().enumerate() {
        if kept.len() >= MAX_SESSION_TABS {
            break;
        }
        if !valid_tab_path(&tab.path) {
            continue;
        }
        if index == original_active {
            kept_active = Some(kept.len());
        }
        let mut tab = tab.clone();
        tab.scroll_y = sanitize_scroll_y(tab.scroll_y);
        kept.push(tab);
    }
    sanitized.active_tab = if kept.is_empty() {
        0
    } else {
        kept_active.unwrap_or(kept.len() - 1)
    };
    sanitized.tabs = kept;
    sanitized
}

/// Parses session bytes and checks that the record belongs to `pid` and
/// `stamp` with the supported layout version, returning the sanitized record.
fn parse_record_bytes(bytes: &[u8], pid: u32, stamp: u64) -> Option<SessionRecord> {
    let record: SessionRecord = serde_json::from_slice(bytes).ok()?;
    if record.version != SESSION_VERSION || record.pid != pid || record.stamp != stamp {
        return None;
    }
    Some(sanitize_record(&record))
}

/// Writes a session record atomically to its canonical file and returns the
/// path. The temporary file is removed if any step fails.
pub fn write_session(dir: &Path, record: &SessionRecord) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let sanitized = sanitize_record(record);
    let path = sanitized.path_in(dir);
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec(&sanitized)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let write_result = (|| -> io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&bytes)?;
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

/// Reads one session file. Corrupt, incomplete, future-version, mismatched or
/// non-canonically named files are ignored and left untouched.
pub fn read_session(path: &Path) -> Option<SessionRecord> {
    let (pid, stamp) = parse_record_file_name(path.file_name()?.to_str()?)?;
    let bytes = fs::read(path).ok()?;
    parse_record_bytes(&bytes, pid, stamp)
}

/// Lists every valid session file in `dir` as `(path, record)`.
fn valid_sessions(dir: &Path) -> Vec<(PathBuf, SessionRecord)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let record = read_session(&path)?;
            Some((path, record))
        })
        .collect()
}

/// Sorts sessions newest first: `saved_at_ms`, then `stamp`, then `pid`
/// descending so the order is deterministic.
fn sort_newest_first(sessions: &mut [(PathBuf, SessionRecord)]) {
    sessions.sort_by_key(|(_, record)| {
        std::cmp::Reverse((record.saved_at_ms, record.stamp, record.pid))
    });
}

/// Picks the newest valid session file whose process is neither `own_pid` nor
/// reported alive by `alive`. Live-owner, own, corrupt, future-version,
/// mismatched and non-canonical files are ignored and never modified.
pub fn find_restorable(
    dir: &Path,
    own_pid: u32,
    alive: impl Fn(u32) -> bool,
) -> Option<(PathBuf, SessionRecord)> {
    let mut sessions = valid_sessions(dir);
    sessions.retain(|(_, record)| record.pid != own_pid && !alive(record.pid));
    sort_newest_first(&mut sessions);
    sessions.into_iter().next()
}

/// Removes one session file only if the file still equals `record` (same
/// canonical name, version, pid, stamp and sanitized contents). Returns `true`
/// only when a file was actually removed; missing, replaced, corrupt,
/// future-version or mismatched files are left untouched. Read and removal
/// I/O failures (other than a missing file) are returned to the caller.
///
/// Caller contract: pass only a record the caller has already selected for
/// consumption (either the exact dead-owner session returned by
/// [`find_restorable`] or this process's own record). This function verifies
/// exact file identity but does not check process liveness itself, so callers
/// must verify the selection/dead-owner rule before calling it.
pub fn remove_session_checked(dir: &Path, record: &SessionRecord) -> io::Result<bool> {
    let path = record.path_in(dir);
    let expected = sanitize_record(record);
    match fs::read(&path) {
        Ok(bytes) => {
            let parsed = parse_record_bytes(&bytes, record.pid, record.stamp);
            if parsed.as_ref() != Some(&expected) {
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

/// Removes dead-owner session files beyond the newest `keep_newest`, using
/// identity-checked removal. Never touches files belonging to `own_pid` or
/// live processes, nor corrupt, future-version, mismatched or non-canonical
/// files. Individual I/O errors are ignored. Returns the number of files
/// actually removed.
pub fn prune_dead_sessions(
    dir: &Path,
    keep_newest: usize,
    own_pid: u32,
    alive: impl Fn(u32) -> bool,
) -> usize {
    let mut sessions = valid_sessions(dir);
    sessions.retain(|(_, record)| record.pid != own_pid && !alive(record.pid));
    sort_newest_first(&mut sessions);
    let mut removed = 0;
    for (_, record) in sessions.into_iter().skip(keep_newest) {
        if matches!(remove_session_checked(dir, &record), Ok(true)) {
            removed += 1;
        }
    }
    removed
}

/// Removes leftover session temporary files named canonically
/// `session-<pid>-<stamp>.json.tmp` whose owning process is neither `own_pid`
/// nor reported alive by `alive`. Live-owner, own-process, non-canonical and
/// foreign files are never touched; I/O errors are ignored. Returns the number
/// of files actually removed.
pub fn cleanup_stale_session_temps(dir: &Path, own_pid: u32, alive: impl Fn(u32) -> bool) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some((pid, _stamp)) = parse_temp_file_name(name) else {
            continue;
        };
        if pid == own_pid || alive(pid) {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// Clamps `offset` to `text.len()` and down to the nearest UTF-8 character
/// boundary.
fn clamp_char_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Resolves a stored cursor/anchor pair against `text`, returning the clamped
/// selection range and the engine's `reversed` flag (caret at the range start).
///
/// `anchor == None` or `anchor == cursor` yields a collapsed `cursor..cursor`
/// range with `reversed = false`. Both offsets are clamped to character
/// boundaries and to the text length.
pub fn clamped_cursor_geometry(
    text: &str,
    cursor: usize,
    anchor: Option<usize>,
) -> (Range<usize>, bool) {
    let cursor = clamp_char_boundary(text, cursor);
    let Some(anchor) = anchor else {
        return (cursor..cursor, false);
    };
    let anchor = clamp_char_boundary(text, anchor);
    if anchor == cursor {
        (cursor..cursor, false)
    } else if cursor < anchor {
        (cursor..anchor, true)
    } else {
        (anchor..cursor, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustypad-session-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn tab(path: &str, cursor: usize, anchor: Option<usize>, scroll: f64) -> SessionTab {
        SessionTab::new(path, cursor, anchor, scroll)
    }

    fn record(pid: u32, stamp: u64, saved_at_ms: u64, tabs: Vec<SessionTab>) -> SessionRecord {
        SessionRecord {
            version: SESSION_VERSION,
            pid,
            stamp,
            saved_at_ms,
            active_tab: 0,
            tabs,
        }
    }

    fn valid_record(pid: u32, stamp: u64, saved: u64) -> SessionRecord {
        record(
            pid,
            stamp,
            saved,
            vec![tab(r"C:\Notes\список.txt", 12, Some(4), -120.5)],
        )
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
    fn session_record_round_trips_through_json() {
        let original = record(
            4242,
            7,
            1_000,
            vec![
                tab(r"C:\Notes\Привет.txt", 128, Some(64), -120.5),
                tab(r"C:\Notes\second.txt", 3, None, 0.0),
            ],
        );
        let bytes = serde_json::to_vec(&original).unwrap();
        let parsed: SessionRecord = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(parsed, original);
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("\"version\":1"));
        assert!(text.contains("\"pid\":4242"));
        assert!(text.contains("\"stamp\":7"));
        assert!(text.contains("\"saved_at_ms\":1000"));
        assert!(text.contains("\"anchor\":null"));
        assert!(text.contains("\"scroll_y\":-120.5"));
    }

    #[test]
    fn unknown_fields_are_tolerated_and_optional_tab_fields_default() {
        let json = br#"{
            "version":1,"pid":9,"stamp":3,"saved_at_ms":50,"active_tab":0,
            "future_field":{"nested":true},
            "tabs":[{"path":"C:\\a.txt","future_tab":"x"}]
        }"#;
        let record = parse_record_bytes(json, 9, 3).unwrap();
        assert_eq!(record.tabs.len(), 1);
        assert_eq!(record.tabs[0], tab(r"C:\a.txt", 0, None, 0.0));
        let json = br#"{
            "version":1,"pid":9,"stamp":3,"saved_at_ms":50,"active_tab":0,
            "tabs":[{"path":"C:\\a.txt","cursor":5,"anchor":2,"scroll_y":-4.0}]
        }"#;
        let record = parse_record_bytes(json, 9, 3).unwrap();
        assert_eq!(record.tabs[0], tab(r"C:\a.txt", 5, Some(2), -4.0));
    }

    #[test]
    fn canonical_file_names_are_parsed_and_non_canonical_names_rejected() {
        assert_eq!(parse_record_file_name("session-42-7.json"), Some((42, 7)));
        assert_eq!(parse_record_file_name("session-0-0.json"), Some((0, 0)));
        for name in [
            "session-042-7.json",
            "session-42-07.json",
            "session-+42-7.json",
            "session-42--7.json",
            "session-42-7-1.json",
            "session-42-7.JSON",
            "session-42-7.json.tmp",
            "recovery-42-7.json",
            "session-.json",
            "session-42-.json",
            "session-42-7.txt",
            "session-42-7.json ",
        ] {
            assert_eq!(parse_record_file_name(name), None, "{name}");
        }
    }

    #[test]
    fn write_and_read_session_round_trip_without_temp_files() {
        let dir = temp_dir("roundtrip");
        let original = valid_record(4242, 7, 1000);
        let path = write_session(&dir, &original).unwrap();
        assert_eq!(path, dir.join("session-4242-7.json"));
        let loaded = read_session(&path).unwrap();
        assert_eq!(loaded, original);
        assert!(
            file_names(&dir) == vec!["session-4242-7.json".to_string()],
            "no temporary file is left behind"
        );
        // Writing the same pid+stamp again replaces the file atomically.
        let mut newer = original.clone();
        newer.saved_at_ms = 2000;
        newer.tabs[0].cursor = 99;
        let path2 = write_session(&dir, &newer).unwrap();
        assert_eq!(path2, path);
        assert_eq!(read_session(&path), Some(newer));
        assert_eq!(file_names(&dir), vec!["session-4242-7.json".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_failure_cleans_up_the_temporary_file() {
        let dir = temp_dir("write-fail");
        let offered = valid_record(50, 1, 100);
        // A directory at the destination path makes the atomic rename fail.
        fs::create_dir_all(offered.path_in(&dir)).unwrap();
        assert!(write_session(&dir, &offered).is_err());
        assert!(
            !dir.join("session-50-1.json.tmp").exists(),
            "temporary file is removed after a failed write"
        );
        assert!(offered.path_in(&dir).is_dir());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_future_mismatched_and_non_canonical_files_are_ignored() {
        let dir = temp_dir("invalid");
        let good = valid_record(10, 1, 100);
        write_session(&dir, &good).unwrap();
        let bytes = serde_json::to_vec(&good).unwrap();

        // File-name/record pid+stamp mismatches.
        fs::write(dir.join("session-10-2.json"), &bytes).unwrap();
        fs::write(dir.join("session-11-1.json"), &bytes).unwrap();
        // Future version under its own canonical name.
        let mut future = valid_record(12, 1, 500);
        future.version = 99;
        fs::write(
            dir.join("session-12-1.json"),
            serde_json::to_vec(&future).unwrap(),
        )
        .unwrap();
        // Corrupt payload.
        fs::write(dir.join("session-13-1.json"), b"{ not json").unwrap();
        // Non-canonical names with otherwise valid bytes.
        let renamed = valid_record(14, 1, 600);
        let renamed_bytes = serde_json::to_vec(&renamed).unwrap();
        for name in [
            "session-014-1.json",
            "session-14-01.json",
            "session-14-1.JSON",
            "session-14-1.json.tmp",
            "unrelated.json",
        ] {
            fs::write(dir.join(name), &renamed_bytes).unwrap();
        }

        assert_eq!(read_session(&dir.join("session-10-2.json")), None);
        assert_eq!(read_session(&dir.join("session-11-1.json")), None);
        assert_eq!(read_session(&dir.join("session-12-1.json")), None);
        assert_eq!(read_session(&dir.join("session-13-1.json")), None);
        assert_eq!(read_session(&dir), None);
        assert_eq!(read_session(&dir.join("missing.json")), None);
        assert_eq!(
            find_restorable(&dir, 99, |_| false),
            Some((dir.join("session-10-1.json"), good.clone()))
        );
        // All invalid files stay preserved.
        assert!(dir.join("session-12-1.json").is_file());
        assert!(dir.join("session-13-1.json").is_file());
        assert!(dir.join("session-014-1.json").is_file());
        assert!(dir.join("session-14-1.json.tmp").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tabs_are_capped_and_invalid_paths_skipped_on_read_and_write() {
        let dir = temp_dir("sanitize");
        let mut tabs = Vec::new();
        for index in 0..(MAX_SESSION_TABS + 20) {
            tabs.push(tab(&format!(r"C:\Notes\n{index}.txt"), index, None, 0.0));
        }
        let mut original = record(30, 1, 100, tabs);
        original.tabs.insert(0, tab("", 0, None, 0.0));
        original.tabs.insert(1, tab("bad\npath.txt", 0, None, 0.0));
        original
            .tabs
            .insert(2, tab("bad\u{7}path.txt", 0, None, 0.0));
        let path = write_session(&dir, &original).unwrap();
        let loaded = read_session(&path).unwrap();
        assert_eq!(loaded.tabs.len(), MAX_SESSION_TABS);
        assert_eq!(loaded.tabs[0].path, r"C:\Notes\n0.txt");
        assert_eq!(
            loaded.tabs[MAX_SESSION_TABS - 1].path,
            format!(r"C:\Notes\n{}.txt", MAX_SESSION_TABS - 1)
        );
        // Raw file bytes never contain the invalid entries.
        let raw = fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("bad\\npath.txt"));

        // Hand-written file with invalid paths and 120 tabs is sanitized on read.
        let mut many = vec![tab("", 0, None, 0.0), tab(r"C:\Notes\ok.txt", 0, None, 0.0)];
        for index in 0..120 {
            many.push(tab(&format!(r"C:\Notes\f{index}.txt"), 0, None, 0.0));
        }
        let hand = record(31, 1, 100, many);
        let hand_bytes = serde_json::to_vec(&hand).unwrap();
        let hand_path = hand.path_in(&dir);
        fs::write(&hand_path, hand_bytes).unwrap();
        let loaded = read_session(&hand_path).unwrap();
        assert_eq!(loaded.tabs.len(), MAX_SESSION_TABS);
        assert_eq!(loaded.tabs[0].path, r"C:\Notes\ok.txt");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scroll_offsets_are_normalized_but_valid_negative_values_kept() {
        let dir = temp_dir("scroll");
        let original = record(
            40,
            1,
            100,
            vec![
                tab(r"C:\a.txt", 0, None, -12.25),
                tab(r"C:\b.txt", 0, None, 0.0),
                tab(r"C:\c.txt", 0, None, 50.0),
                tab(r"C:\d.txt", 0, None, f64::NAN),
                tab(r"C:\e.txt", 0, None, f64::INFINITY),
                tab(r"C:\f.txt", 0, None, f64::NEG_INFINITY),
                tab(r"C:\g.txt", 0, None, -0.0),
            ],
        );
        let path = write_session(&dir, &original).unwrap();
        let loaded = read_session(&path).unwrap();
        let scrolls: Vec<f64> = loaded.tabs.iter().map(|tab| tab.scroll_y).collect();
        assert_eq!(scrolls, vec![-12.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(
            scrolls[6].is_sign_positive(),
            "signed negative zero normalized"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_restorable_picks_newest_dead_owner_and_skips_live_own_and_invalid() {
        let dir = temp_dir("find");
        let own_pid = 800;
        let live_pid = 801;
        let dead_a = valid_record(802, 1, 100);
        let dead_b = valid_record(803, 1, 300);
        let live_newest = valid_record(live_pid, 1, 900);
        let own_newest = valid_record(own_pid, 1, 1000);
        write_session(&dir, &dead_a).unwrap();
        write_session(&dir, &dead_b).unwrap();
        write_session(&dir, &live_newest).unwrap();
        write_session(&dir, &own_newest).unwrap();
        fs::write(dir.join("session-804-1.json"), b"{ not json").unwrap();
        let mut future = valid_record(805, 1, 6000);
        future.version = 2;
        fs::write(
            dir.join("session-805-1.json"),
            serde_json::to_vec(&future).unwrap(),
        )
        .unwrap();

        let found = find_restorable(&dir, own_pid, |pid| pid == live_pid).unwrap();
        assert_eq!(found.0, dir.join("session-803-1.json"));
        assert_eq!(found.1, dead_b);
        // Nothing dead/live allowed: only own remains.
        let only_own = temp_dir("find-own");
        write_session(&only_own, &own_newest).unwrap();
        assert_eq!(find_restorable(&only_own, own_pid, |_| false), None);
        // The own pid argument is honored for the record that process wrote.
        assert_eq!(find_restorable(&dir, 803, |_| false).unwrap().1.pid, 800);
        // Missing directory yields None.
        assert_eq!(
            find_restorable(&dir.join("missing"), own_pid, |_| false),
            None
        );
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&only_own);
    }

    #[test]
    fn find_restorable_tie_breaks_by_stamp_descending() {
        let dir = temp_dir("tie");
        let older_stamp = valid_record(900, 5, 500);
        let newer_stamp = valid_record(901, 9, 500);
        write_session(&dir, &older_stamp).unwrap();
        write_session(&dir, &newer_stamp).unwrap();
        let found = find_restorable(&dir, 1, |_| false).unwrap();
        assert_eq!(found.1, newer_stamp);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_checked_deletes_only_the_exact_record() {
        let dir = temp_dir("remove");
        let offered = valid_record(20, 1, 100);
        let path = write_session(&dir, &offered).unwrap();
        let sibling = valid_record(21, 1, 100);
        let sibling_path = write_session(&dir, &sibling).unwrap();

        assert!(remove_session_checked(&dir, &offered).unwrap());
        assert!(!path.exists());
        assert!(!remove_session_checked(&dir, &offered).unwrap());
        assert!(sibling_path.is_file());
        assert_eq!(read_session(&sibling_path), Some(sibling));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_checked_preserves_replaced_corrupt_future_and_reports_errors() {
        let dir = temp_dir("remove-preserve");
        let offered = valid_record(30, 1, 100);
        let path = write_session(&dir, &offered).unwrap();

        let mut replaced = offered.clone();
        replaced.saved_at_ms = 200;
        write_session(&dir, &replaced).unwrap();
        assert!(!remove_session_checked(&dir, &offered).unwrap());
        assert_eq!(read_session(&path), Some(replaced.clone()));

        fs::write(&path, b"{ not json").unwrap();
        assert!(!remove_session_checked(&dir, &offered).unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"{ not json");

        let mut future = offered.clone();
        future.version = 99;
        let future_bytes = serde_json::to_vec(&future).unwrap();
        fs::write(&path, &future_bytes).unwrap();
        assert!(!remove_session_checked(&dir, &offered).unwrap());
        assert_eq!(fs::read(&path).unwrap(), future_bytes);

        fs::remove_file(&path).unwrap();
        assert!(!remove_session_checked(&dir, &offered).unwrap());

        // A directory at the target path is an I/O error, not a benign miss.
        let blocked = valid_record(31, 1, 100);
        fs::create_dir_all(blocked.path_in(&dir)).unwrap();
        assert!(remove_session_checked(&dir, &blocked).is_err());
        assert!(blocked.path_in(&dir).is_dir());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prune_keeps_newest_dead_owners_and_never_touches_live_own_or_invalid() {
        let dir = temp_dir("prune");
        let own_pid = 700;
        let live_pid = 701;
        let dead: Vec<SessionRecord> = (0..5)
            .map(|index| valid_record(710 + index, 1, 100 + u64::from(index) * 10))
            .collect();
        for record in &dead {
            write_session(&dir, record).unwrap();
        }
        let own = valid_record(own_pid, 1, 1000);
        let live = valid_record(live_pid, 1, 2000);
        write_session(&dir, &own).unwrap();
        write_session(&dir, &live).unwrap();
        // Corrupt and non-canonical files stay untouched.
        fs::write(dir.join("session-750-1.json"), b"{ not json").unwrap();
        fs::write(dir.join("session-0751-1.json"), b"{}").unwrap();
        fs::write(dir.join("notes.txt"), b"keep").unwrap();

        let removed = prune_dead_sessions(&dir, SESSION_KEEP_DEAD, own_pid, |pid| pid == live_pid);
        assert_eq!(removed, 2);
        assert!(!dead[0].path_in(&dir).exists());
        assert!(!dead[1].path_in(&dir).exists());
        for record in &dead[2..] {
            assert_eq!(read_session(&record.path_in(&dir)), Some(record.clone()));
        }
        assert!(own.path_in(&dir).is_file());
        assert!(live.path_in(&dir).is_file());
        assert!(dir.join("session-750-1.json").is_file());
        assert!(dir.join("session-0751-1.json").is_file());
        assert!(dir.join("notes.txt").is_file());

        // Keeping zero prunes all remaining dead sessions only.
        let removed_all = prune_dead_sessions(&dir, 0, own_pid, |pid| pid == live_pid);
        assert_eq!(removed_all, 3);
        for record in &dead {
            assert!(!record.path_in(&dir).exists());
        }
        assert!(own.path_in(&dir).is_file());
        assert!(live.path_in(&dir).is_file());
        // Missing directory is a no-op.
        assert_eq!(
            prune_dead_sessions(&dir.join("missing"), 3, own_pid, |_| false),
            0
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn geometry_returns_collapsed_ranges_for_cursor_only() {
        let text = "Привет, мир";
        assert_eq!(clamped_cursor_geometry(text, 0, None), (0..0, false));
        assert_eq!(clamped_cursor_geometry(text, 4, None), (4..4, false));
        assert_eq!(
            clamped_cursor_geometry(text, text.len(), None),
            (text.len()..text.len(), false)
        );
        assert_eq!(clamped_cursor_geometry(text, 4, Some(4)), (4..4, false));
    }

    #[test]
    fn geometry_handles_forward_reversed_and_out_of_range_selection() {
        let text = "Привет, мир";
        // Forward selection: caret at the end (cursor > anchor).
        assert_eq!(clamped_cursor_geometry(text, 10, Some(4)), (4..10, false));
        // Reversed selection: caret at the start (cursor < anchor).
        assert_eq!(clamped_cursor_geometry(text, 4, Some(10)), (4..10, true));
        // Out-of-range offsets clamp to the text length.
        assert_eq!(
            clamped_cursor_geometry(text, 999, Some(2)),
            (2..text.len(), false)
        );
        assert_eq!(
            clamped_cursor_geometry(text, 999, Some(500)),
            (text.len()..text.len(), false)
        );
    }

    #[test]
    fn geometry_clamps_offsets_inside_multibyte_characters() {
        let text = "Привет😀";
        // Each Cyrillic letter is 2 bytes; byte 1 is inside the first letter.
        assert_eq!(clamped_cursor_geometry(text, 1, None), (0..0, false));
        // Anchor byte 3 is inside the second letter -> clamps down to 2.
        assert_eq!(clamped_cursor_geometry(text, 6, Some(3)), (2..6, false));
        assert_eq!(clamped_cursor_geometry(text, 3, Some(6)), (2..6, true));
        // Inside the 4-byte emoji clamps to its first byte.
        let emoji_start = text.find('😀').unwrap();
        assert_eq!(
            clamped_cursor_geometry(text, emoji_start + 2, None),
            (emoji_start..emoji_start, false)
        );
        assert_eq!(clamped_cursor_geometry("", 5, Some(9)), (0..0, false));
    }

    #[test]
    fn new_record_uses_current_process_and_version() {
        let created = SessionRecord::new(123, 1, vec![tab(r"C:\a.txt", 0, None, 0.0)]);
        assert_eq!(created.version, SESSION_VERSION);
        assert_eq!(created.pid, std::process::id());
        assert_eq!(created.stamp, 123);
        assert_eq!(created.active_tab, 1);
        assert!(created.saved_at_ms > 0);
        assert_eq!(
            created.path_in(Path::new("C:\\x")),
            Path::new("C:\\x").join(format!("session-{}-123.json", std::process::id()))
        );
    }

    #[test]
    fn path_validation_rejects_relative_overlong_and_control_paths() {
        let dir = temp_dir("paths");
        let max_ok = format!(r"C:\{}", "a".repeat(MAX_SESSION_PATH_CHARS - 3));
        assert_eq!(max_ok.chars().count(), MAX_SESSION_PATH_CHARS);
        assert!(valid_tab_path(&max_ok));
        let too_long = format!(r"C:\{}", "a".repeat(MAX_SESSION_PATH_CHARS - 2));
        assert_eq!(too_long.chars().count(), MAX_SESSION_PATH_CHARS + 1);
        assert!(!valid_tab_path(&too_long));
        assert!(!valid_tab_path("relative.txt"));
        assert!(!valid_tab_path(""));
        assert!(!valid_tab_path("C:\\bad\npath.txt"));
        assert!(!valid_tab_path("C:\\bad\u{7}path.txt"));
        #[cfg(not(windows))]
        {
            assert!(valid_tab_path("/home/me/a.txt"));
            assert!(!valid_tab_path("home/me/a.txt"));
        }

        let original = record(
            33,
            1,
            100,
            vec![
                tab("relative.txt", 0, None, 0.0),
                tab(&too_long, 0, None, 0.0),
                tab(r"C:\Notes\kept.txt", 5, None, 0.0),
            ],
        );
        let path = write_session(&dir, &original).unwrap();
        let loaded = read_session(&path).unwrap();
        assert_eq!(loaded.tabs.len(), 1);
        assert_eq!(loaded.tabs[0].path, r"C:\Notes\kept.txt");
        let raw = fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("relative.txt"));
        assert!(!raw.contains(&too_long));

        // Hand-written files are sanitized the same way on read.
        let hand = record(
            34,
            1,
            100,
            vec![
                tab("relative.txt", 0, None, 0.0),
                tab(&too_long, 0, None, 0.0),
            ],
        );
        let hand_path = hand.path_in(&dir);
        fs::write(&hand_path, serde_json::to_vec(&hand).unwrap()).unwrap();
        let loaded = read_session(&hand_path).unwrap();
        assert!(loaded.tabs.is_empty());
        assert_eq!(loaded.active_tab, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn active_tab_is_remapped_after_filtering_and_truncation() {
        let dir = temp_dir("active-remap");
        // Active tab index 2 points at the second kept tab after the invalid
        // first tab is filtered out.
        let mut hand = record(
            35,
            1,
            100,
            vec![
                tab("relative.txt", 0, None, 0.0),
                tab(r"C:\Notes\first.txt", 0, None, 0.0),
                tab(r"C:\Notes\active.txt", 0, None, 0.0),
            ],
        );
        hand.active_tab = 2;
        let hand_path = hand.path_in(&dir);
        fs::write(&hand_path, serde_json::to_vec(&hand).unwrap()).unwrap();
        let loaded = read_session(&hand_path).unwrap();
        assert_eq!(loaded.tabs.len(), 2);
        assert_eq!(loaded.active_tab, 1);
        assert_eq!(loaded.tabs[1].path, r"C:\Notes\active.txt");

        // Active tab pointing at a filtered-out tab falls back to the last
        // kept tab.
        let mut filtered_active = record(
            36,
            1,
            100,
            vec![
                tab(r"C:\Notes\a.txt", 0, None, 0.0),
                tab("relative.txt", 0, None, 0.0),
                tab(r"C:\Notes\b.txt", 0, None, 0.0),
            ],
        );
        filtered_active.active_tab = 1;
        let sanitized = sanitize_record(&filtered_active);
        assert_eq!(sanitized.tabs.len(), 2);
        assert_eq!(sanitized.active_tab, 1);

        // Active tab beyond the 100-tab cap (truncated away) falls back to the
        // last kept tab; a kept active index stays unchanged.
        let mut tabs = Vec::new();
        for index in 0..(MAX_SESSION_TABS + 5) {
            tabs.push(tab(&format!(r"C:\Notes\t{index}.txt"), index, None, 0.0));
        }
        let mut truncated = record(37, 1, 100, tabs);
        truncated.active_tab = MAX_SESSION_TABS + 2;
        let sanitized = sanitize_record(&truncated);
        assert_eq!(sanitized.tabs.len(), MAX_SESSION_TABS);
        assert_eq!(sanitized.active_tab, MAX_SESSION_TABS - 1);
        truncated.active_tab = 5;
        assert_eq!(sanitize_record(&truncated).active_tab, 5);

        // No kept tabs at all remaps to 0.
        let mut empty = record(38, 1, 100, vec![tab("relative.txt", 0, None, 0.0)]);
        empty.active_tab = 3;
        let sanitized = sanitize_record(&empty);
        assert!(sanitized.tabs.is_empty());
        assert_eq!(sanitized.active_tab, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_budget_helper_enforces_raw_byte_boundaries() {
        let budget = SESSION_RESTORE_BYTE_BUDGET;
        assert_eq!(budget, 32 * 1024 * 1024);
        assert!(session_budget_allows(0, 0, budget));
        assert!(session_budget_allows(0, budget, budget));
        assert!(!session_budget_allows(0, budget + 1, budget));
        assert!(session_budget_allows(4, budget - 4, budget));
        assert!(!session_budget_allows(4, budget - 3, budget));
        assert!(!session_budget_allows(budget, 1, budget));
        assert!(session_budget_allows(10, 0, 10));
        assert!(!session_budget_allows(0, 5, 4));
        assert!(!session_budget_allows(u64::MAX, 1, budget));
        assert!(!session_budget_allows(u64::MAX - 1, 5, u64::MAX - 1));
        assert!(session_budget_allows(u64::MAX - 1, 1, u64::MAX));
    }

    #[test]
    fn stale_temp_cleanup_removes_only_dead_canonical_temps() {
        let dir = temp_dir("temps");
        fs::write(dir.join("session-501-1.json.tmp"), b"partial dead one").unwrap();
        fs::write(dir.join("session-502-1.json.tmp"), b"dead two").unwrap();
        fs::write(dir.join("session-503-1.json.tmp"), b"live").unwrap();
        fs::write(dir.join("session-504-1.json.tmp"), b"own").unwrap();
        let preserved = [
            "session-0501-1.json.tmp",
            "session-509-1.JSON.tmp",
            "session-501-1.json",
            "session-501-1.json.tmp.tmp",
            "session-abc-1.json.tmp",
            "session-501-1.json.tmp.bak",
            "notes.tmp",
            "recovery-501-1.json.tmp",
        ];
        for name in preserved {
            fs::write(dir.join(name), b"keep").unwrap();
        }
        let own_pid = 504;
        let removed = cleanup_stale_session_temps(&dir, own_pid, |pid| pid == 503);
        assert_eq!(removed, 2);
        assert!(!dir.join("session-501-1.json.tmp").exists());
        assert!(!dir.join("session-502-1.json.tmp").exists());
        for name in preserved {
            assert!(
                dir.join(name).is_file(),
                "{name} must be preserved by temp cleanup"
            );
        }
        assert_eq!(
            cleanup_stale_session_temps(&dir.join("missing"), own_pid, |_| false),
            0
        );
        assert_eq!(cleanup_stale_session_temps(&dir, own_pid, |_| true), 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
