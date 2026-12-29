//! Integration tests for the persistent recent-files list.
//!
//! Every test works in an isolated `TempDir`; real user settings, recent lists
//! and documents are never touched. The list stores only paths, never
//! document contents.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::TempDir;
use rustypad::recent::{RECENT_LIMIT, RECENT_MENU_LIMIT, RecentList, menu_entries, normalize_path};
use rustypad::settings::Settings;

fn write_note(dir: &TempDir, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).expect("write fixture file");
    path
}

fn normalized(path: &Path) -> PathBuf {
    normalize_path(path).expect("fixture path normalizes")
}

#[test]
fn add_orders_dedupes_and_persists_across_loads() {
    let dir = TempDir::new("recent-order");
    let file = dir.join("recent.json");
    let alpha = write_note(&dir, "alpha.txt", "alpha");
    let beta = write_note(&dir, "beta.txt", "beta");
    let gamma = write_note(&dir, "gamma.txt", "gamma");

    let mut list = RecentList::load(&file);
    assert!(list.paths.is_empty());
    list.add(&alpha, &file);
    list.add(&beta, &file);
    list.add(&gamma, &file);
    // Re-adding moves the existing path to the front instead of duplicating.
    list.add(&alpha, &file);

    let loaded = RecentList::load(&file);
    assert_eq!(
        loaded.paths,
        vec![normalized(&alpha), normalized(&gamma), normalized(&beta)]
    );
    assert_eq!(list.paths, loaded.paths);
}

#[test]
fn add_truncates_stored_list_to_recent_limit() {
    let dir = TempDir::new("recent-limit");
    let file = dir.join("recent.json");
    let mut list = RecentList::load(&file);
    let mut files = Vec::new();
    for index in 0..(RECENT_LIMIT + 3) {
        let path = write_note(&dir, &format!("note-{index}.txt"), "x");
        list.add(&path, &file);
        files.push(path);
    }
    let loaded = RecentList::load(&file);
    assert_eq!(loaded.paths.len(), RECENT_LIMIT);
    assert_eq!(loaded.paths[0], normalized(&files[RECENT_LIMIT + 2]));
    assert_eq!(loaded.paths[RECENT_LIMIT - 1], normalized(&files[3]));
    assert!(!loaded.paths.contains(&normalized(&files[2])));
}

#[test]
fn clear_writes_empty_versioned_list() {
    let dir = TempDir::new("recent-clear");
    let file = dir.join("recent.json");
    let note = write_note(&dir, "notes.txt", "hello");
    let mut list = RecentList::load(&file);
    list.add(&note, &file);
    let before: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(before["version"], 1);
    assert_eq!(before["paths"].as_array().unwrap().len(), 1);

    list.clear(&file).expect("clear writes");
    assert!(list.paths.is_empty());
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(text, r#"{"version":1,"paths":[]}"#);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["version"], 1);
    assert!(value["paths"].as_array().unwrap().is_empty());
    assert!(RecentList::load(&file).paths.is_empty());
}

#[test]
fn corrupt_wrong_version_and_non_array_files_load_empty_and_stay_untouched() {
    let dir = TempDir::new("recent-corrupt");
    let file = dir.join("recent.json");
    let valid = write_note(&dir, "valid.txt", "valid");
    let valid_json = serde_json::to_string(&valid.to_string_lossy()).unwrap();

    let payloads: Vec<Vec<u8>> = vec![
        b"{ not json".to_vec(),
        b"[]".to_vec(),
        br#"{"version":2,"paths":["C:\\x.txt"]}"#.to_vec(),
        format!(r#"{{"version":1,"paths":{valid_json}}}"#).into_bytes(),
        br#"{"version":1}"#.to_vec(),
    ];
    for payload in payloads {
        fs::write(&file, &payload).unwrap();
        let loaded = RecentList::load(&file);
        assert!(loaded.paths.is_empty(), "{payload:?}");
        assert_eq!(
            fs::read(&file).unwrap(),
            payload,
            "corrupt/unsupported file is left untouched by load"
        );
    }

    // The next write replaces the unreadable file with a valid versioned list.
    let mut list = RecentList::load(&file);
    list.add(&valid, &file);
    assert_eq!(RecentList::load(&file).paths, vec![normalized(&valid)]);
}

#[test]
fn missing_file_loads_empty_without_creating_anything() {
    let dir = TempDir::new("recent-missing");
    let file = dir.join("recent.json");
    assert!(RecentList::load(&file).paths.is_empty());
    assert!(!file.exists(), "reading must not create recent.json");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "no files are created by loading a missing list"
    );
}

#[test]
fn stored_json_contains_only_version_and_paths_never_document_text() {
    let dir = TempDir::new("recent-no-content");
    let file = dir.join("recent.json");
    let secret = "SECRET_DOCUMENT_BODY_SHOULD_NOT_BE_STORED";
    let note = write_note(&dir, "заметка с пробелами.txt", secret);
    let mut list = RecentList::load(&file);
    list.add(&note, &file);

    let text = fs::read_to_string(&file).unwrap();
    assert!(!text.contains(secret));
    assert!(!text.contains("SECRET_DOCUMENT_BODY"));
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let object = value.as_object().unwrap();
    assert_eq!(object.len(), 2, "only version and paths are stored: {text}");
    assert_eq!(object["version"], 1);
    let paths = object["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(
        paths[0],
        serde_json::Value::String(normalized(&note).to_string_lossy().into_owned())
    );
}

#[test]
fn invalid_paths_are_rejected_without_changing_the_file() {
    let dir = TempDir::new("recent-invalid");
    let file = dir.join("recent.json");
    let note = write_note(&dir, "kept.txt", "kept");
    let mut list = RecentList::load(&file);
    list.add(&note, &file);
    let before = fs::read(&file).unwrap();

    let overlong = dir.path().join("x".repeat(5000));
    for candidate in [
        PathBuf::new(),
        PathBuf::from("bad\nname.txt"),
        PathBuf::from("bad\tname.txt"),
        overlong,
    ] {
        let updated = list.add(&candidate, &file);
        assert_eq!(updated, vec![normalized(&note)]);
        assert_eq!(
            fs::read(&file).unwrap(),
            before,
            "invalid candidate leaves recent.json unchanged"
        );
    }
    assert_eq!(RecentList::load(&file).paths, vec![normalized(&note)]);
}

#[test]
fn sequential_writers_merge_entries_from_the_latest_file() {
    let dir = TempDir::new("recent-merge");
    let file = dir.join("recent.json");
    let first = write_note(&dir, "first.txt", "1");
    let second = write_note(&dir, "second.txt", "2");
    let third = write_note(&dir, "third.txt", "3");

    let mut writer_a = RecentList::load(&file);
    let mut writer_b = RecentList::load(&file);
    writer_a.add(&first, &file);
    // writer_b still holds the empty list it loaded before writer_a wrote.
    writer_b.add(&second, &file);
    let mut writer_c = RecentList::load(&file);
    writer_c.add(&third, &file);

    let loaded = RecentList::load(&file);
    assert_eq!(
        loaded.paths,
        vec![normalized(&third), normalized(&second), normalized(&first)]
    );
}

#[test]
fn menu_entries_from_stored_list_honors_limit_and_missing_files() {
    let dir = TempDir::new("recent-menu");
    let file = dir.join("recent.json");
    let mut list = RecentList::load(&file);
    let mut files = Vec::new();
    for index in 0..(RECENT_MENU_LIMIT + 2) {
        let path = write_note(&dir, &format!("заметка {index}.txt"), "x");
        list.add(&path, &file);
        files.push(path);
    }
    // Remove the third-newest fixture from disk; its row stays as missing.
    let missing_index = RECENT_MENU_LIMIT - 3;
    fs::remove_file(&files[missing_index]).unwrap();

    let loaded = RecentList::load(&file);
    assert_eq!(loaded.paths.len(), RECENT_MENU_LIMIT + 2);
    let entries = menu_entries(&loaded.paths, RECENT_MENU_LIMIT, |path| path.is_file());
    assert_eq!(entries.len(), RECENT_MENU_LIMIT);
    // Entries are newest first: files were added oldest..newest.
    for (offset, entry) in entries.iter().enumerate() {
        let fixture_index = files.len() - 1 - offset;
        let expected = normalized(&files[fixture_index]);
        assert_eq!(entry.path, expected);
        assert_eq!(entry.missing, fixture_index == missing_index);
        assert!(entry.label.starts_with("заметка"));
        assert!(entry.detail.contains("rustypad-test-"));
        assert!(!entry.detail.is_empty());
    }
    assert!(entries.iter().any(|entry| entry.missing));
}

#[test]
fn settings_recent_path_sits_beside_settings_path() {
    match (Settings::default_path(), Settings::recent_path()) {
        (Some(settings), Some(recent)) => {
            assert_eq!(
                recent.file_name().and_then(|name| name.to_str()),
                Some("recent.json")
            );
            assert_eq!(recent.parent(), settings.parent());
        }
        (None, None) => {}
        (settings, recent) => {
            panic!("settings path {settings:?} and recent path {recent:?} disagree")
        }
    }
}
