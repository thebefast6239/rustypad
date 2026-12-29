//! Integration tests for per-process session files and session folder rules.
//!
//! Every test uses an isolated `TempDir`; real user settings, sessions and
//! documents are never touched. Real short-lived child processes are used for
//! liveness checks and are always killed and reaped by `ChildGuard`.

mod common;

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use common::TempDir;
use rustypad::recovery::process_alive;
use rustypad::session::{
    MAX_SESSION_TABS, SESSION_KEEP_DEAD, SESSION_VERSION, SessionRecord, SessionTab,
    find_restorable, prune_dead_sessions, read_session, remove_session_checked, write_session,
};
use rustypad::settings::{Settings, session_dir_in};

/// A real live child process that is always killed and reaped exactly once,
/// including when a test fails.
struct ChildGuard {
    child: Option<Child>,
    pid: u32,
}

impl ChildGuard {
    fn pid(&self) -> u32 {
        self.pid
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Spawns a harmless sleeper that stays alive for the duration of a test.
fn spawn_sleeper() -> ChildGuard {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("ping");
        command.args(["-n", "30", "127.0.0.1"]);
        command
    } else {
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    };
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn live child process");
    let pid = child.id();
    let guard = ChildGuard {
        child: Some(child),
        pid,
    };
    assert!(
        process_alive(pid),
        "fresh child process {pid} must be alive"
    );
    guard
}

/// Spawns a short-lived child, reaps it, and returns its now-dead PID.
fn dead_pid() -> u32 {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "exit", "0"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "exit", "0"]);
        command
    };
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn short-lived child process");
    let pid = child.id();
    child.wait().expect("reap short-lived child process");
    assert!(
        !process_alive(pid),
        "reaped child process {pid} must be dead"
    );
    pid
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

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read session dir")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn write_and_read_round_trip_keeps_unicode_paths_and_leaves_no_temp() {
    let temp = TempDir::new("session-roundtrip");
    let dir = temp.join("session");
    let original = record(
        4242,
        7,
        1000,
        vec![
            tab(r"C:\Notes\список.txt", 128, Some(64), -120.5),
            tab(r"C:\Notes\привет мир.txt", 5, None, 0.0),
        ],
    );
    let path = write_session(&dir, &original).expect("write session");
    assert_eq!(path, dir.join("session-4242-7.json"));
    assert_eq!(read_session(&path), Some(original.clone()));
    assert_eq!(file_names(&dir), vec!["session-4242-7.json".to_string()]);

    // Rewriting the same pid+stamp replaces the file atomically.
    let mut updated = original.clone();
    updated.saved_at_ms = 2000;
    updated.active_tab = 1;
    updated.tabs[0].cursor = 12;
    let path2 = write_session(&dir, &updated).expect("rewrite session");
    assert_eq!(path2, path);
    assert_eq!(read_session(&path), Some(updated));
    assert_eq!(file_names(&dir), vec!["session-4242-7.json".to_string()]);
}

#[test]
fn session_json_contains_only_metadata_never_document_text() {
    let temp = TempDir::new("session-no-text");
    // The API has no text field at all; this guards the persisted schema
    // against accidentally introduced content fields.
    let original = record(
        55,
        3,
        1234,
        vec![tab(r"C:\Notes\secret-draft.txt", 10, Some(2), -40.0)],
    );
    let path = write_session(temp.path(), &original).expect("write session");
    let text = fs::read_to_string(&path).expect("read session json");
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid json");
    let object = value.as_object().expect("record object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "active_tab",
            "pid",
            "saved_at_ms",
            "stamp",
            "tabs",
            "version"
        ]
    );
    let tabs = object["tabs"].as_array().expect("tabs array");
    assert_eq!(tabs.len(), 1);
    let mut tab_keys: Vec<&str> = tabs[0]
        .as_object()
        .expect("tab object")
        .keys()
        .map(String::as_str)
        .collect();
    tab_keys.sort_unstable();
    assert_eq!(tab_keys, vec!["anchor", "cursor", "path", "scroll_y"]);
    assert!(!text.contains("recovery_stamp"));
    assert!(!text.contains("\"text\""));
}

#[test]
fn write_sanitizes_tab_cap_invalid_paths_and_scroll_values() {
    let temp = TempDir::new("session-sanitize");
    let mut tabs = vec![
        tab("", 0, None, 0.0),
        tab("line\nbreak.txt", 0, None, 0.0),
        tab("bell\u{7}.txt", 0, None, 0.0),
    ];
    for index in 0..(MAX_SESSION_TABS + 5) {
        tabs.push(tab(
            &format!(r"C:\Notes\file{index}.txt"),
            index,
            None,
            if index == 0 { f64::NAN } else { -1.5 },
        ));
    }
    let original = record(70, 1, 100, tabs);
    let path = write_session(temp.path(), &original).expect("write session");
    let loaded = read_session(&path).expect("read session");
    assert_eq!(loaded.tabs.len(), MAX_SESSION_TABS);
    assert_eq!(loaded.tabs[0].path, r"C:\Notes\file0.txt");
    assert_eq!(loaded.tabs[0].scroll_y, 0.0);
    assert_eq!(loaded.tabs[1].scroll_y, -1.5);
    assert!(
        loaded
            .tabs
            .iter()
            .all(|tab| !tab.path.is_empty() && !tab.path.chars().any(char::is_control))
    );
}

#[test]
fn find_restorable_uses_real_process_liveness_and_ignores_live_own_and_corrupt() {
    let temp = TempDir::new("session-find");
    let live = spawn_sleeper();
    let dead = dead_pid();
    let own_pid = std::process::id();

    let dead_old = record(dead, 1, 100, vec![tab(r"C:\Notes\old.txt", 1, None, 0.0)]);
    let dead_new = record(dead, 2, 300, vec![tab(r"C:\Notes\new.txt", 2, None, 0.0)]);
    let live_newer = record(
        live.pid(),
        1,
        900,
        vec![tab(r"C:\Notes\live.txt", 0, None, 0.0)],
    );
    let own_newest = record(
        own_pid,
        1,
        1000,
        vec![tab(r"C:\Notes\own.txt", 0, None, 0.0)],
    );
    write_session(temp.path(), &dead_old).unwrap();
    write_session(temp.path(), &dead_new).unwrap();
    write_session(temp.path(), &live_newer).unwrap();
    write_session(temp.path(), &own_newest).unwrap();
    // Corrupt, future and non-canonical files are never offered and stay intact.
    fs::write(temp.join("session-9999-1.json"), b"{ not json").unwrap();
    let mut future = record(
        9998,
        1,
        5000,
        vec![tab(r"C:\Notes\future.txt", 0, None, 0.0)],
    );
    future.version = 99;
    fs::write(
        temp.join("session-9998-1.json"),
        serde_json::to_vec(&future).unwrap(),
    )
    .unwrap();
    fs::write(
        temp.join("session-09997-1.json"),
        serde_json::to_vec(&record(
            9997,
            1,
            6000,
            vec![tab(r"C:\Notes\other.txt", 0, None, 0.0)],
        ))
        .unwrap(),
    )
    .unwrap();

    let (path, found) =
        find_restorable(temp.path(), own_pid, process_alive).expect("dead session to restore");
    assert_eq!(path, temp.path().join(format!("session-{dead}-2.json")));
    assert_eq!(found, dead_new);

    // The live child is still alive while it is referenced here.
    assert!(process_alive(live.pid()));
}

#[test]
fn prune_removes_only_old_dead_sessions_and_keeps_live_own_and_invalid_files() {
    let temp = TempDir::new("session-prune");
    let live = spawn_sleeper();
    let dead = dead_pid();
    let own_pid = std::process::id();

    let dead_records: Vec<SessionRecord> = (0..5)
        .map(|index| {
            record(
                dead,
                index + 1,
                100 + index * 10,
                vec![tab(&format!(r"C:\Notes\dead{index}.txt"), 0, None, 0.0)],
            )
        })
        .collect();
    for record in &dead_records {
        write_session(temp.path(), record).unwrap();
    }
    let live_record = record(
        live.pid(),
        1,
        5000,
        vec![tab(r"C:\Notes\live.txt", 0, None, 0.0)],
    );
    write_session(temp.path(), &live_record).unwrap();
    let own_record = record(
        own_pid,
        1,
        6000,
        vec![tab(r"C:\Notes\own.txt", 0, None, 0.0)],
    );
    write_session(temp.path(), &own_record).unwrap();
    fs::write(temp.join("session-77777-1.json"), b"{ not json").unwrap();
    fs::write(temp.join("session-077777-1.json"), b"{}").unwrap();

    let removed = prune_dead_sessions(temp.path(), SESSION_KEEP_DEAD, own_pid, process_alive);
    assert_eq!(removed, 2);
    for (index, record) in dead_records.iter().enumerate() {
        let exists = record.path_in(temp.path()).is_file();
        assert_eq!(exists, index >= 2, "dead record {index}");
    }
    assert!(live_record.path_in(temp.path()).is_file());
    assert!(own_record.path_in(temp.path()).is_file());
    assert!(temp.join("session-77777-1.json").is_file());
    assert!(temp.join("session-077777-1.json").is_file());
    let _ = live.pid();
}

#[test]
fn checked_removal_consumes_only_the_restored_dead_session() {
    let temp = TempDir::new("session-consume");
    let dead = dead_pid();
    let offered = record(dead, 1, 100, vec![tab(r"C:\Notes\todo.txt", 3, None, 0.0)]);
    let path = write_session(temp.path(), &offered).unwrap();
    let sibling = record(dead, 2, 200, vec![tab(r"C:\Notes\other.txt", 0, None, 0.0)]);
    let sibling_path = write_session(temp.path(), &sibling).unwrap();
    let corrupt = temp.join("session-88888-1.json");
    fs::write(&corrupt, b"{ not json").unwrap();

    assert!(remove_session_checked(temp.path(), &offered).unwrap());
    assert!(!path.exists());
    assert_eq!(read_session(&sibling_path), Some(sibling));
    assert!(corrupt.is_file());
    assert!(!remove_session_checked(temp.path(), &offered).unwrap());

    // A replaced record under the same name is not removed with the old value.
    let mut replaced = offered.clone();
    replaced.saved_at_ms = 999;
    write_session(temp.path(), &replaced).unwrap();
    assert!(!remove_session_checked(temp.path(), &offered).unwrap());
    assert_eq!(read_session(&path), Some(replaced));
}

#[test]
fn session_dir_rules_isolate_from_the_addon_folder() {
    let temp = TempDir::new("session-dirs");
    let addon = temp.join("rustypad-0.1.2-x64");
    let override_dir = temp.join("config");
    let local = temp.join("local-app-data");
    let appdata = temp.join("app-data");

    assert_eq!(
        session_dir_in(Some(&override_dir), Some(&local), Some(&appdata)),
        Some(override_dir.join("session"))
    );
    #[cfg(windows)]
    {
        assert_eq!(
            session_dir_in(None, Some(&local), Some(&appdata)),
            Some(local.join("rustypad").join("session"))
        );
        assert_eq!(
            session_dir_in(None, None, Some(&appdata)),
            Some(appdata.join("rustypad").join("session"))
        );
    }
    #[cfg(not(windows))]
    {
        assert_eq!(
            session_dir_in(None, Some(&local), Some(&appdata)),
            Some(local.join("rustypad").join("session"))
        );
        assert_eq!(
            session_dir_in(None, None, Some(&appdata)),
            Some(
                appdata
                    .join(".local")
                    .join("share")
                    .join("rustypad")
                    .join("session")
            )
        );
    }
    assert_eq!(session_dir_in(None, None, None), None);
    assert_eq!(
        session_dir_in(Some(Path::new("")), Some(&local), Some(&appdata)),
        session_dir_in(None, Some(&local), Some(&appdata))
    );

    let resolved = session_dir_in(Some(&override_dir), Some(&local), Some(&appdata)).unwrap();
    assert!(!resolved.starts_with(&addon));
    assert_eq!(resolved, override_dir.join("session"));
    // Settings::session_dir mirrors the same rule for the live environment.
    match (Settings::session_dir(), Settings::recovery_dir()) {
        (Some(session), Some(recovery)) => {
            assert_eq!(
                session.file_name().and_then(|n| n.to_str()),
                Some("session")
            );
            assert_eq!(session.parent(), recovery.parent());
        }
        (None, None) => {}
        (session, recovery) => panic!("session {session:?} and recovery {recovery:?} disagree"),
    }
}
