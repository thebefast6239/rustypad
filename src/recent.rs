//! Persistent recent-files list stored outside the add-on folder.
//!
//! The list lives beside `settings.json` as `recent.json` with the format
//! `{"version":1,"paths":["..."]}`. Only file paths are stored — never
//! document contents, titles or folder listings. The list is bounded to
//! [`RECENT_LIMIT`] entries and the File menu shows at most
//! [`RECENT_MENU_LIMIT`] of them. Additions are merge-on-write: the latest
//! file on disk is read, duplicates are removed with
//! [`crate::file_io::same_file_path`], the new path is inserted at the front
//! and the file is written atomically through a sibling temporary file.
//! Writes are best effort and are not batched: each `add` or `clear` rewrites
//! this small file immediately, and a failed write leaves memory ahead of disk
//! until the next successful write.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::file_io::same_file_path;

/// Version stored in `recent.json`.
pub const RECENT_VERSION: u32 = 1;
/// Maximum number of paths kept in `recent.json`.
pub const RECENT_LIMIT: usize = 10;
/// Maximum number of entries shown in the File menu's recent section.
pub const RECENT_MENU_LIMIT: usize = 5;
/// Maximum accepted path length in characters (after normalization).
pub const MAX_PATH_CHARS: usize = 4096;
/// Maximum characters of a recent file name shown in the File menu.
pub const MENU_LABEL_MAX_CHARS: usize = 26;
/// Maximum characters of the trailing folder segment in a recent-file hint.
pub const FOLDER_HINT_MAX_CHARS: usize = 24;

/// The persisted recent-files list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentList {
    /// Paths newest first, bounded to [`RECENT_LIMIT`].
    pub paths: Vec<PathBuf>,
}

#[derive(Serialize)]
struct RecentFile<'a> {
    version: u32,
    paths: &'a [String],
}

/// One row of the File menu's recent section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentEntry {
    /// Normalized absolute path opened when the row is clicked.
    pub path: PathBuf,
    /// Middle-ellipsized file name (preserves the extension).
    pub label: String,
    /// Short folder hint shown trailing the name, e.g. `C:\…\Docs`.
    pub detail: String,
    /// Whether the file did not exist when the menu was built.
    pub missing: bool,
}

/// Validates and normalizes a candidate recent path.
///
/// Returns `None` for empty paths, non-Unicode paths (so a lossy path is never
/// persisted), paths longer than [`MAX_PATH_CHARS`] characters and paths
/// containing control characters. Relative paths are made absolute with
/// [`std::path::absolute`] (or kept as-is if that fails).
pub fn normalize_path(candidate: &Path) -> Option<PathBuf> {
    if candidate.as_os_str().is_empty() {
        return None;
    }
    let raw = candidate.to_str()?;
    if raw.is_empty() || !valid_path_text(raw) {
        return None;
    }
    let absolute = std::path::absolute(candidate).unwrap_or_else(|_| candidate.to_path_buf());
    let text = absolute.to_str()?;
    if text.is_empty() || !valid_path_text(text) {
        return None;
    }
    Some(absolute)
}

fn valid_path_text(text: &str) -> bool {
    text.chars().count() <= MAX_PATH_CHARS && !text.chars().any(char::is_control)
}

/// Returns `existing` with `candidate` inserted at the front, removing
/// duplicates (matched with [`same_file_path`]), skipping invalid entries and
/// truncating to [`RECENT_LIMIT`]. Returns `None` when the candidate itself is
/// invalid.
pub fn normalized_add(existing: &[PathBuf], candidate: &Path) -> Option<Vec<PathBuf>> {
    let normalized = normalize_path(candidate)?;
    let mut result: Vec<PathBuf> = Vec::with_capacity(RECENT_LIMIT.min(existing.len() + 1));
    result.push(normalized);
    for entry in existing {
        if result.len() >= RECENT_LIMIT {
            break;
        }
        let Some(entry) = normalize_path(entry) else {
            continue;
        };
        if result.iter().any(|kept| same_file_path(kept, &entry)) {
            continue;
        }
        result.push(entry);
    }
    Some(result)
}

/// Middle-ellipsizes `name` to at most `max_chars` characters, keeping the
/// extension (when it fits) at the end. For example:
/// `very-long-name-for-notes.txt` becomes
/// `very-long-nam…or-notes.txt` at 26 characters.
pub fn ellipsize_middle(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars {
        return name.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let budget = max_chars - 1; // one character is the ellipsis
    let tail = match extension_len(&chars) {
        Some(extension) if extension + 2 <= max_chars => (budget / 2).max(extension),
        _ => budget / 2,
    }
    .min(budget);
    let head = budget - tail;
    let mut out = String::with_capacity(max_chars);
    out.extend(chars.iter().take(head));
    out.push('…');
    out.extend(chars.iter().skip(chars.len() - tail));
    out
}

/// Length in characters of the file extension including its dot, when the
/// name has an extension after a non-leading, non-trailing dot.
fn extension_len(chars: &[char]) -> Option<usize> {
    let dot = chars.iter().rposition(|character| *character == '.')?;
    if dot == 0 || dot + 1 >= chars.len() {
        return None;
    }
    Some(chars.len() - dot)
}

/// End-ellipsizes `text` to at most `max_chars` characters, keeping the
/// beginning (which identifies a folder name).
fn ellipsize_end(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

/// Short folder hint for a recent file: the drive (or root) and the last
/// parent folder, with an ellipsis when intermediate folders are omitted.
/// For example `C:\Users\me\Docs\notes.txt` becomes `C:\…\Docs`, and
/// `C:\Docs\notes.txt` becomes `C:\Docs`. A displayed folder name longer than
/// [`FOLDER_HINT_MAX_CHARS`] characters is end-ellipsized; the drive/root
/// prefix is preserved.
pub fn folder_detail(path: &Path) -> String {
    let Some(parent) = path.parent() else {
        return String::new();
    };
    if parent.as_os_str().is_empty() {
        return String::new();
    }
    #[cfg(windows)]
    let separator = '\\';
    #[cfg(not(windows))]
    let separator = '/';
    let mut prefix = String::new();
    let mut has_root = false;
    let mut folders: Vec<String> = Vec::new();
    for component in parent.components() {
        match component {
            Component::Prefix(value) => {
                prefix.push_str(&value.as_os_str().to_string_lossy());
            }
            Component::RootDir => has_root = true,
            Component::Normal(name) => folders.push(name.to_string_lossy().into_owned()),
            Component::CurDir | Component::ParentDir => {}
        }
    }
    let mut base = prefix;
    if (has_root || !base.is_empty()) && !base.ends_with(separator) {
        base.push(separator);
    }
    match folders.as_slice() {
        [] => base,
        [only] => {
            let only = ellipsize_end(only, FOLDER_HINT_MAX_CHARS);
            format!("{base}{only}")
        }
        [.., last] => {
            let last = ellipsize_end(last, FOLDER_HINT_MAX_CHARS);
            if base.is_empty() {
                format!("…{separator}{last}")
            } else {
                format!("{base}…{separator}{last}")
            }
        }
    }
}

fn file_name_display(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Builds the bounded menu rows for the stored paths, newest first.
///
/// Invalid entries and duplicates are skipped. `exists` is called exactly
/// once per included entry (the caller checks the filesystem when the File
/// menu opens, never per frame). Order and limit apply to the included rows,
/// so missing files still count toward `limit` until aged out or cleared.
pub fn menu_entries(
    paths: &[PathBuf],
    limit: usize,
    exists: impl Fn(&Path) -> bool,
) -> Vec<RecentEntry> {
    let mut entries: Vec<RecentEntry> = Vec::new();
    if limit == 0 {
        return entries;
    }
    for path in paths {
        if entries.len() >= limit {
            break;
        }
        let Some(normalized) = normalize_path(path) else {
            continue;
        };
        if entries
            .iter()
            .any(|entry| same_file_path(&entry.path, &normalized))
        {
            continue;
        }
        let label = ellipsize_middle(&file_name_display(&normalized), MENU_LABEL_MAX_CHARS);
        let detail = folder_detail(&normalized);
        let missing = !exists(&normalized);
        entries.push(RecentEntry {
            path: normalized,
            label,
            detail,
            missing,
        });
    }
    entries
}

/// Parses a `recent.json` payload. A wrong version, non-object root or
/// non-array `paths` is rejected as a whole; individual invalid entries are
/// skipped, duplicates (matched with [`same_file_path`]) keep their first
/// occurrence and the result is capped to [`RECENT_LIMIT`] so aliases never
/// consume slots.
fn parse_paths(bytes: &[u8]) -> Option<Vec<PathBuf>> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let object = value.as_object()?;
    if object.get("version").and_then(|version| version.as_u64()) != Some(u64::from(RECENT_VERSION))
    {
        return None;
    }
    let raw_paths = object.get("paths")?.as_array()?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in raw_paths {
        if paths.len() >= RECENT_LIMIT {
            break;
        }
        let Some(text) = entry.as_str() else {
            continue;
        };
        let Some(path) = normalize_path(Path::new(text)) else {
            continue;
        };
        if paths.iter().any(|kept| same_file_path(kept, &path)) {
            continue;
        }
        paths.push(path);
    }
    Some(paths)
}

impl RecentList {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads the list from `path`. A missing, unreadable, corrupt or
    /// unsupported-version file yields an empty list and is left untouched on
    /// disk until the next write.
    pub fn load(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        Self::parse_json(&bytes)
    }

    /// Lenient in-memory parse of a `recent.json` payload.
    pub fn parse_json(bytes: &[u8]) -> Self {
        Self {
            paths: parse_paths(bytes).unwrap_or_default(),
        }
    }

    /// Writes the list atomically through a sibling temporary file, creating
    /// the parent folder when needed.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let Some(parent) = path.parent() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "recent list path has no folder",
            ));
        };
        fs::create_dir_all(parent)?;
        let entries: Vec<String> = self
            .paths
            .iter()
            .take(RECENT_LIMIT)
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let json = serde_json::to_vec(&RecentFile {
            version: RECENT_VERSION,
            paths: &entries,
        })
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let temp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&temp, json)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }

    /// Adds `candidate` to the front of the list stored at `path` using
    /// merge-on-write: the latest valid file on disk is read best effort,
    /// duplicates are removed, the candidate is inserted and the merged list
    /// is saved atomically. An invalid candidate leaves the list and file
    /// unchanged. Returns the updated in-memory list.
    ///
    /// Persistence is best effort: a failed write is ignored, so the updated
    /// in-memory list may differ from the file on disk until the next
    /// successful write.
    pub fn add(&mut self, candidate: &Path, path: &Path) -> Vec<PathBuf> {
        let Some(normalized) = normalize_path(candidate) else {
            return self.paths.clone();
        };
        // Read the latest on-disk list so another rustypad process's entries
        // are not discarded. A missing/corrupt file falls back to the
        // in-memory list; a valid empty file (cleared elsewhere) stays empty.
        let existing = match fs::read(path) {
            Ok(bytes) => parse_paths(&bytes).unwrap_or_else(|| self.paths.clone()),
            Err(_) => self.paths.clone(),
        };
        let merged = normalized_add(&existing, &normalized).unwrap_or(existing);
        self.paths = merged;
        let _ = self.save(path);
        self.paths.clone()
    }

    /// Clears the list in memory and writes the empty list atomically to
    /// `path`. If the write fails the in-memory list is still cleared; the
    /// file on disk may keep the old entries until the next successful write.
    pub fn clear(&mut self, path: &Path) -> io::Result<()> {
        self.paths.clear();
        self.save(path)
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
            "rustypad-recent-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn abs(name: &str) -> PathBuf {
        normalize_path(&std::env::temp_dir().join(name)).unwrap()
    }

    #[test]
    fn normalize_path_makes_relative_paths_absolute() {
        let normalized = normalize_path(Path::new("notes.txt")).unwrap();
        assert!(normalized.is_absolute(), "{normalized:?}");
        assert!(normalized.ends_with("notes.txt"));
    }

    #[test]
    fn normalize_path_rejects_empty_control_and_overlong_paths() {
        assert_eq!(normalize_path(Path::new("")), None);
        assert_eq!(normalize_path(Path::new("bad\nname.txt")), None);
        assert_eq!(normalize_path(Path::new("bad\tname.txt")), None);
        assert_eq!(normalize_path(Path::new("bad\0name.txt")), None);
        let long_relative = PathBuf::from("a".repeat(MAX_PATH_CHARS + 1));
        assert_eq!(normalize_path(&long_relative), None);
        let long_absolute = std::env::temp_dir().join("a".repeat(MAX_PATH_CHARS + 10));
        assert_eq!(normalize_path(&long_absolute), None);
        assert!(normalize_path(Path::new(" spaced name.txt ")).is_some());
    }

    #[cfg(windows)]
    #[test]
    fn normalize_path_rejects_non_unicode_paths() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        // An unpaired UTF-16 surrogate makes the path non-Unicode; it must
        // never be persisted through a lossy conversion.
        let non_unicode = PathBuf::from(OsString::from_wide(&[0x0061, 0xD800, 0x0062]));
        assert!(non_unicode.to_str().is_none());
        assert_eq!(normalize_path(&non_unicode), None);
        let existing = vec![abs("recent-unicode-kept.txt")];
        assert_eq!(normalized_add(&existing, &non_unicode), None);
    }

    #[test]
    fn normalized_add_inserts_at_front_and_dedupes() {
        let first = abs("recent-first.txt");
        let second = abs("recent-second.txt");
        let added = normalized_add(&[first.clone(), second.clone()], &second).unwrap();
        assert_eq!(added, vec![second.clone(), first.clone()]);
        let unchanged = normalized_add(&added, &first).unwrap();
        assert_eq!(unchanged, vec![first, second]);
    }

    #[test]
    fn normalized_add_truncates_to_recent_limit() {
        let existing: Vec<PathBuf> = (0..RECENT_LIMIT)
            .map(|index| abs(&format!("recent-limit-old-{index}.txt")))
            .collect();
        let candidate = abs("recent-limit-new.txt");
        let added = normalized_add(&existing, &candidate).unwrap();
        assert_eq!(added.len(), RECENT_LIMIT);
        assert_eq!(added[0], candidate);
        assert!(!added.contains(&existing[RECENT_LIMIT - 1]));
        assert_eq!(added[1], existing[0]);
    }

    #[test]
    fn normalized_add_skips_invalid_existing_entries() {
        let good = abs("recent-good.txt");
        let candidate = abs("recent-candidate.txt");
        let existing = vec![
            PathBuf::from("bad\npath"),
            PathBuf::from(""),
            PathBuf::from("a".repeat(MAX_PATH_CHARS + 5)),
            good.clone(),
        ];
        let added = normalized_add(&existing, &candidate).unwrap();
        assert_eq!(added, vec![candidate, good]);
    }

    #[test]
    fn normalized_add_rejects_invalid_candidates() {
        let existing = vec![abs("recent-kept.txt")];
        assert_eq!(normalized_add(&existing, Path::new("")), None);
        assert_eq!(normalized_add(&existing, Path::new("bad\x07name")), None);
        let long = PathBuf::from("x".repeat(MAX_PATH_CHARS + 1));
        assert_eq!(normalized_add(&existing, &long), None);
    }

    #[cfg(windows)]
    #[test]
    fn normalized_add_dedupes_missing_paths_case_insensitively_on_windows() {
        let existing = vec![PathBuf::from(r"C:\DoesNotExist\Notes.txt")];
        let candidate = PathBuf::from(r"c:\doesnotexist\notes.txt");
        let added = normalized_add(&existing, &candidate).unwrap();
        assert_eq!(added.len(), 1);
    }

    #[test]
    fn load_missing_file_returns_empty_list() {
        let dir = temp_dir("missing");
        let list = RecentList::load(&dir.join("recent.json"));
        assert!(list.paths.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_corrupt_or_wrong_shape_file_is_empty_and_untouched() {
        let dir = temp_dir("corrupt");
        let file = dir.join("recent.json");
        for payload in [
            b"{ not json".as_slice(),
            b"[]",
            b"\"text\"",
            br#"{"version":2,"paths":["C:\\x.txt"]}"#,
            br#"{"paths":["C:\\x.txt"]}"#,
            br#"{"version":1,"paths":"C:\\x.txt"}"#,
            br#"{"version":1}"#,
        ] {
            fs::write(&file, payload).unwrap();
            let list = RecentList::load(&file);
            assert!(list.paths.is_empty(), "{payload:?}");
            assert_eq!(fs::read(&file).unwrap(), payload, "file preserved");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_dedupes_same_file_aliases_keeping_first_order() {
        let dir = temp_dir("load-alias");
        fs::create_dir_all(dir.join("sub")).unwrap();
        let file = dir.join("Dup.txt");
        let other = dir.join("other.txt");
        fs::write(&file, "x").unwrap();
        fs::write(&other, "y").unwrap();
        let alias = dir.join("sub").join("..").join("Dup.txt");
        let payload = serde_json::json!({
            "version": 1,
            "paths": [
                file.to_string_lossy(),
                alias.to_string_lossy(),
                other.to_string_lossy(),
            ],
        });
        let list = RecentList::parse_json(payload.to_string().as_bytes());
        assert_eq!(
            list.paths,
            vec![
                normalize_path(&file).unwrap(),
                normalize_path(&other).unwrap()
            ]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_skips_invalid_entries_and_caps_at_limit() {
        let paths: Vec<String> = (0..RECENT_LIMIT + 3)
            .map(|index| {
                std::env::temp_dir()
                    .join(format!("recent-load-{index}.txt"))
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        let mut entries: Vec<serde_json::Value> = paths
            .iter()
            .map(|path| serde_json::Value::String(path.clone()))
            .collect();
        entries.insert(1, serde_json::Value::String("bad\npath".to_string()));
        entries.insert(2, serde_json::Value::from(42));
        entries.insert(3, serde_json::Value::String(String::new()));
        let payload = serde_json::json!({"version": 1, "paths": entries, "extra": true});
        let list = RecentList::parse_json(payload.to_string().as_bytes());
        assert_eq!(list.paths.len(), RECENT_LIMIT);
        assert_eq!(list.paths[0], normalize_path(Path::new(&paths[0])).unwrap());
        assert_eq!(
            list.paths[RECENT_LIMIT - 1],
            normalize_path(Path::new(&paths[RECENT_LIMIT - 1])).unwrap()
        );
    }

    #[test]
    fn save_and_load_round_trip_with_versioned_shape() {
        let dir = temp_dir("roundtrip");
        let file = dir.join("recent.json");
        let list = RecentList {
            paths: vec![abs("recent-roundtrip-a.txt"), abs("recent-roundtrip-b.txt")],
        };
        list.save(&file).unwrap();
        assert_eq!(RecentList::load(&file), list);
        let text = fs::read_to_string(&file).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        let object = value.as_object().unwrap();
        assert_eq!(object.len(), 2);
        assert_eq!(object["version"], 1);
        assert_eq!(object["paths"].as_array().unwrap().len(), 2);
        assert!(text.starts_with(r#"{"version":1,"paths":["#), "{text}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_creates_missing_parent_folders() {
        let dir = temp_dir("parents");
        let file = dir.join("nested").join("deeper").join("recent.json");
        let list = RecentList {
            paths: vec![abs("recent-nested.txt")],
        };
        list.save(&file).unwrap();
        assert_eq!(RecentList::load(&file), list);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_writes_empty_versioned_list() {
        let dir = temp_dir("clear");
        let file = dir.join("recent.json");
        let mut list = RecentList {
            paths: vec![abs("recent-clear.txt")],
        };
        list.save(&file).unwrap();
        list.clear(&file).unwrap();
        assert!(list.paths.is_empty());
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            r#"{"version":1,"paths":[]}"#
        );
        assert!(RecentList::load(&file).paths.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_merges_with_latest_file_from_sequential_writers() {
        let dir = temp_dir("merge");
        let file = dir.join("recent.json");
        let first = dir.join("first.txt");
        let second = dir.join("second.txt");
        let third = dir.join("third.txt");
        let mut writer_a = RecentList::load(&file);
        let mut writer_b = RecentList::load(&file);
        writer_a.add(&first, &file);
        writer_b.add(&second, &file);
        writer_a.add(&third, &file);
        let loaded = RecentList::load(&file);
        assert_eq!(
            loaded.paths,
            vec![
                normalize_path(&third).unwrap(),
                normalize_path(&second).unwrap(),
                normalize_path(&first).unwrap(),
            ]
        );
        assert_eq!(writer_a.paths, loaded.paths);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_rejects_invalid_candidate_without_writing() {
        let dir = temp_dir("invalid-add");
        let file = dir.join("recent.json");
        let mut list = RecentList {
            paths: vec![abs("recent-kept-invalid.txt")],
        };
        list.save(&file).unwrap();
        let before = fs::read(&file).unwrap();
        let returned = list.add(Path::new("bad\npath.txt"), &file);
        assert_eq!(returned, list.paths);
        assert_eq!(fs::read(&file).unwrap(), before);
        let returned = list.add(Path::new(""), &file);
        assert_eq!(returned, list.paths);
        let returned = list.add(&PathBuf::from("y".repeat(MAX_PATH_CHARS + 1)), &file);
        assert_eq!(returned.len(), 1);
        assert_eq!(fs::read(&file).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_uses_valid_empty_file_from_another_instance() {
        let dir = temp_dir("cleared-elsewhere");
        let file = dir.join("recent.json");
        let candidate = dir.join("new.txt");
        let mut list = RecentList {
            paths: vec![dir.join("old.txt")],
        };
        // Another process cleared the list; adding after that starts fresh.
        RecentList::default().save(&file).unwrap();
        let updated = list.add(&candidate, &file);
        assert_eq!(updated, vec![normalize_path(&candidate).unwrap()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn add_falls_back_to_memory_when_disk_file_is_corrupt() {
        let dir = temp_dir("corrupt-merge");
        let file = dir.join("recent.json");
        fs::write(&file, b"{ broken").unwrap();
        let candidate = dir.join("candidate.txt");
        let existing = dir.join("memory.txt");
        let mut list = RecentList {
            paths: vec![existing.clone()],
        };
        let updated = list.add(&candidate, &file);
        assert_eq!(
            updated,
            vec![
                normalize_path(&candidate).unwrap(),
                normalize_path(&existing).unwrap()
            ]
        );
        assert_eq!(RecentList::load(&file).paths, updated);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_entries_respects_order_limit_and_missing() {
        let paths = vec![
            abs("recent-menu-1.txt"),
            abs("recent-menu-2.txt"),
            abs("recent-menu-3.txt"),
        ];
        let entries = menu_entries(&paths, 2, |path| path != paths[0]);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, paths[0]);
        assert!(entries[0].missing);
        assert_eq!(entries[1].path, paths[1]);
        assert!(!entries[1].missing);
        let all = menu_entries(&paths, RECENT_MENU_LIMIT, |_| true);
        assert_eq!(all.len(), 3);
        assert!(all.iter().all(|entry| !entry.missing));
    }

    #[test]
    fn menu_entries_dedupes_and_skips_invalid_entries() {
        let good = abs("recent-menu-dedupe.txt");
        let paths = vec![
            PathBuf::from(""),
            PathBuf::from("bad\tpath"),
            good.clone(),
            good.clone(),
            abs("recent-menu-after.txt"),
        ];
        let checks = std::cell::Cell::new(0);
        let entries = menu_entries(&paths, RECENT_MENU_LIMIT, |_| {
            checks.set(checks.get() + 1);
            true
        });
        assert_eq!(entries.len(), 2);
        assert_eq!(checks.get(), 2, "existence checked once per included entry");
        assert_eq!(entries[0].path, good);
    }

    #[test]
    fn menu_entries_checks_existence_once_per_entry_and_honors_limit() {
        let paths: Vec<PathBuf> = (0..8)
            .map(|index| abs(&format!("recent-menu-count-{index}.txt")))
            .collect();
        let checks = std::cell::Cell::new(0);
        let entries = menu_entries(&paths, RECENT_MENU_LIMIT, |_| {
            checks.set(checks.get() + 1);
            true
        });
        assert_eq!(entries.len(), RECENT_MENU_LIMIT);
        assert_eq!(checks.get(), RECENT_MENU_LIMIT);
        assert!(menu_entries(&paths, 0, |_| panic!("no checks for zero limit")).is_empty());
    }

    #[test]
    fn menu_entries_builds_labels_and_folder_details_for_unicode_names() {
        let dir = temp_dir("меню");
        let nested = dir.join("Документы").join("заметки");
        let file = nested.join("очень длинное имя файла для заметок.txt");
        let entries = menu_entries(std::slice::from_ref(&file), 5, |path| path == file);
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert!(!entry.missing);
        assert!(entry.label.chars().count() <= MENU_LABEL_MAX_CHARS);
        assert!(entry.label.contains('…'));
        assert!(entry.label.ends_with(".txt"));
        assert!(entry.label.starts_with("очень"));
        assert!(entry.detail.ends_with("заметки"));
        assert!(entry.detail.contains('…'));
        let short = nested.join("список.txt");
        let short_entries = menu_entries(&[short], 5, |_| true);
        assert_eq!(short_entries[0].label, "список.txt");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ellipsize_middle_preserves_extension_and_fits_limit() {
        let shortened = ellipsize_middle("very-long-name-for-notes.txt", 26);
        assert!(shortened.chars().count() <= 26);
        assert!(shortened.contains('…'));
        assert!(shortened.ends_with(".txt"));
        assert_eq!(ellipsize_middle("notes.txt", 26), "notes.txt");
        assert_eq!(
            ellipsize_middle("exactly-26-characters-name", 26),
            "exactly-26-characters-name"
        );
    }

    #[test]
    fn ellipsize_middle_handles_unicode_and_tiny_limits() {
        let name = "Очень длинное имя файла с заметками.txt";
        let shortened = ellipsize_middle(name, 22);
        assert_eq!(shortened.chars().count(), 22);
        assert!(shortened.ends_with(".txt"));
        assert!(shortened.contains('…'));
        let no_ext = "a".repeat(40);
        let shortened = ellipsize_middle(&no_ext, 10);
        assert_eq!(shortened.chars().count(), 10);
        assert_eq!(shortened, "aaaaa…aaaa");
        assert_eq!(ellipsize_middle("abcdef", 0), "");
        assert_eq!(ellipsize_middle("abcdef", 1), "…");
        assert!(ellipsize_middle("abcdef", 2).chars().count() <= 2);
        // A leading dot is not treated as an extension separator.
        let dotfile = ".very-long-hidden-configuration-file";
        let shortened = ellipsize_middle(dotfile, 12);
        assert_eq!(shortened.chars().count(), 12);
    }

    #[cfg(windows)]
    #[test]
    fn folder_detail_shows_drive_and_last_folder_or_ellipsis() {
        assert_eq!(
            folder_detail(Path::new(r"C:\Users\me\Documents\notes.txt")),
            r"C:\…\Documents"
        );
        assert_eq!(folder_detail(Path::new(r"C:\Docs\notes.txt")), r"C:\Docs");
        assert_eq!(folder_detail(Path::new(r"C:\notes.txt")), r"C:\");
        assert_eq!(folder_detail(Path::new("notes.txt")), "");
    }

    #[test]
    fn folder_detail_handles_relative_and_deep_paths() {
        assert_eq!(folder_detail(Path::new("notes.txt")), "");
        assert_eq!(folder_detail(Path::new("folder/notes.txt")), "folder");
        let deep = Path::new("one").join("two").join("three").join("notes.txt");
        let detail = folder_detail(&deep);
        assert!(detail.starts_with('…'));
        assert!(detail.ends_with("three"));
    }

    #[test]
    fn folder_detail_caps_long_folder_segments_with_end_ellipsis() {
        let long = "very-long-project-folder-name-for-notes";
        let deep = Path::new("parent")
            .join("nested")
            .join(long)
            .join("notes.txt");
        let detail = folder_detail(&deep);
        assert!(detail.starts_with('…'));
        let shown = detail.rsplit(['\\', '/']).next().unwrap();
        assert_eq!(shown.chars().count(), FOLDER_HINT_MAX_CHARS);
        assert!(shown.ends_with('…'));
        assert!(shown.starts_with("very-long-project"));
        // A single (non-omitted) folder is capped too.
        let shallow = Path::new(long).join("notes.txt");
        let detail = folder_detail(&shallow);
        assert!(!detail.starts_with('…'));
        let shown = detail.rsplit(['\\', '/']).next().unwrap();
        assert_eq!(shown.chars().count(), FOLDER_HINT_MAX_CHARS);
        assert!(shown.ends_with('…'));
        assert_eq!(ellipsize_end("short", 24), "short");
        assert_eq!(ellipsize_end("abcdef", 0), "");
        assert_eq!(ellipsize_end("abcdef", 1), "…");
        assert_eq!(ellipsize_end("abcdef", 4), "abc…");
    }

    #[cfg(windows)]
    #[test]
    fn folder_detail_caps_long_unicode_folders_and_keeps_drive_prefix() {
        let long = "очень-длинное-название-папки-с-заметками";
        let shallow = Path::new(r"C:\").join(long).join("notes.txt");
        let detail = folder_detail(&shallow);
        assert!(detail.starts_with(r"C:\"), "{detail}");
        assert!(!detail.contains(r"…\"), "{detail}");
        let shown = detail.strip_prefix(r"C:\").unwrap();
        assert_eq!(shown.chars().count(), FOLDER_HINT_MAX_CHARS);
        assert!(shown.ends_with('…'));

        let deep = Path::new(r"C:\Users\me").join(long).join("notes.txt");
        let detail = folder_detail(&deep);
        assert!(detail.starts_with(r"C:\…\"), "{detail}");
        let shown = detail.rsplit('\\').next().unwrap();
        assert_eq!(shown.chars().count(), FOLDER_HINT_MAX_CHARS);
        assert!(shown.ends_with('…'));
    }

    #[test]
    fn add_and_clear_leave_no_temporary_files_behind() {
        let dir = temp_dir("temps");
        let file = dir.join("recent.json");
        let mut list = RecentList::default();
        list.add(&dir.join("note.txt"), &file);
        list.clear(&file).unwrap();
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["recent.json".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }
}
