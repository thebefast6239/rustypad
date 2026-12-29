//! Integration tests for document metadata and command-line startup.

use std::ffi::OsString;
use std::path::PathBuf;

use rustypad::cli::{RequestedTheme, is_uninstall_invocation, parse_startup_args};
use rustypad::document::{CursorPosition, Document, cursor_position};
use rustypad::file_io::{LineEnding, LoadedFile, TextEncoding};

fn os(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

#[test]
fn a_fresh_document_is_untitled_clean_and_defaults_to_crlf() {
    let doc = Document::untitled();
    assert_eq!(doc.display_name(), "Untitled");
    assert_eq!(doc.window_title(false), "Untitled - rustypad");
    assert_eq!(doc.window_title(true), "*Untitled - rustypad");
    assert!(!doc.is_modified(""));
    assert!(doc.is_modified("x"));
    assert_eq!(doc.encoding, TextEncoding::Utf8);
    assert_eq!(doc.line_ending, LineEnding::Crlf);
    assert!(doc.path.is_none() && doc.disk.is_none());
}

#[test]
fn modification_ignores_line_ending_differences_only() {
    let loaded = LoadedFile {
        text: "one\ntwo\n".to_string(),
        encoding: TextEncoding::Utf8,
        line_ending: LineEnding::Crlf,
        fingerprint: rustypad::file_io::DiskFingerprint {
            len: 9,
            modified: None,
            sha256: [0; 32],
            resolved_target: None,
            logical_target: None,
        },
    };
    let doc = Document::from_loaded(PathBuf::from(r"C:\Notes\список.txt"), loaded);

    assert_eq!(doc.display_name(), "список.txt");
    assert_eq!(doc.window_title(true), "*список.txt - rustypad");
    assert!(!doc.is_modified("one\ntwo\n"));
    assert!(
        !doc.is_modified("one\r\ntwo\r\n"),
        "CRLF pasted into the buffer is not a real edit"
    );
    assert!(doc.is_modified("one\ntwo\nthree\n"));
    assert!(doc.is_modified("one\nTwo\n"));
}

#[test]
fn reload_replaces_text_and_disk_state() {
    let mut doc = Document::untitled();
    let loaded = LoadedFile {
        text: "from disk\n".to_string(),
        encoding: TextEncoding::Utf8Bom,
        line_ending: LineEnding::Lf,
        fingerprint: rustypad::file_io::DiskFingerprint {
            len: 10,
            modified: None,
            sha256: [1; 32],
            resolved_target: None,
            logical_target: None,
        },
    };
    doc.reload(loaded);
    assert_eq!(doc.saved_text, "from disk\n");
    assert_eq!(doc.encoding, TextEncoding::Utf8Bom);
    assert_eq!(doc.line_ending, LineEnding::Lf);
    assert_eq!(doc.disk.as_ref().unwrap().sha256, [1; 32]);
    assert!(!doc.is_modified("from disk\n"));
}

#[test]
fn cursor_positions_cover_unicode_lines_and_empty_text() {
    assert_eq!(
        cursor_position("", 0),
        CursorPosition { line: 1, column: 1 }
    );
    let text = "Привет\n😀 мир\n";
    assert_eq!(
        cursor_position(text, text.len()),
        CursorPosition { line: 3, column: 1 }
    );
    let after_hello = text.find('\n').unwrap();
    assert_eq!(
        cursor_position(text, after_hello),
        CursorPosition { line: 1, column: 7 }
    );
}

#[test]
fn rustyfiles_style_arguments_and_unicode_paths_are_parsed() {
    let options = parse_startup_args(os(&[
        "--theme",
        "dark",
        "--lang",
        "ru",
        r"B:\Мои заметки\привет мир.txt",
    ]));
    assert_eq!(options.theme, Some(RequestedTheme::Dark));
    assert_eq!(options.lang.as_deref(), Some("ru"));
    assert_eq!(
        options.paths,
        vec![PathBuf::from(r"B:\Мои заметки\привет мир.txt")]
    );
}

#[test]
fn unknown_rustyfiles_arguments_are_ignored_quietly() {
    let options = parse_startup_args(os(&[
        "--theme",
        "light",
        "--font-scale",
        "120",
        "--lang",
        "en",
    ]));
    assert_eq!(options.theme, Some(RequestedTheme::Light));
    assert_eq!(options.lang.as_deref(), Some("en"));
    assert!(options.paths.is_empty());
}

#[test]
fn multiple_positional_paths_are_collected_in_order() {
    let options = parse_startup_args(os(&["first.txt", "second.txt", "third.txt"]));
    assert_eq!(
        options.paths,
        vec![
            PathBuf::from("first.txt"),
            PathBuf::from("second.txt"),
            PathBuf::from("third.txt"),
        ]
    );
    assert_eq!(options.theme, None);
    assert_eq!(options.lang, None);
}

#[test]
fn repeated_open_flags_append_paths_in_order() {
    let options = parse_startup_args(os(&[
        "--open",
        "first.txt",
        "--theme",
        "light",
        "--open=second.txt",
        "--open",
        r"B:\Мои заметки\третий файл.txt",
    ]));
    assert_eq!(options.theme, Some(RequestedTheme::Light));
    assert_eq!(
        options.paths,
        vec![
            PathBuf::from("first.txt"),
            PathBuf::from("second.txt"),
            PathBuf::from(r"B:\Мои заметки\третий файл.txt"),
        ]
    );
}

#[test]
fn host_patch_style_arguments_open_the_unicode_path_after_double_dash() {
    let options = parse_startup_args(os(&[
        "--theme",
        "dark",
        "--lang",
        "ru",
        "--",
        r"B:\Мои заметки\привет мир.txt",
    ]));
    assert_eq!(options.theme, Some(RequestedTheme::Dark));
    assert_eq!(options.lang.as_deref(), Some("ru"));
    assert_eq!(
        options.paths,
        vec![PathBuf::from(r"B:\Мои заметки\привет мир.txt")]
    );
}

#[test]
fn unknown_long_flag_consumes_its_value_before_paths() {
    let options = parse_startup_args(os(&[
        "--future-option",
        "value",
        "--theme",
        "dark",
        "notes.txt",
    ]));
    assert_eq!(options.theme, Some(RequestedTheme::Dark));
    assert_eq!(options.paths, vec![PathBuf::from("notes.txt")]);
}

#[test]
fn uninstall_invocation_requires_exactly_the_single_flag() {
    assert!(is_uninstall_invocation(os(&["--uninstall"])));
    assert!(!is_uninstall_invocation(os(&["--uninstall", "notes.txt"])));
    assert!(!is_uninstall_invocation(os(&["--theme", "dark"])));
    assert!(!is_uninstall_invocation(os(&[])));
    assert!(!is_uninstall_invocation(os(&["--UNINSTALL"])));
}
