//! Integration tests for safe file reading and writing.

mod common;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use common::TempDir;
use rustypad::file_io::{
    ConflictKind, LineEnding, MAX_FILE_SIZE, MAX_FILE_SIZE_LABEL, ReadFileError, SaveError,
    SaveExpectation, TextEncoding, read_text_file, read_text_file_cancellable,
    read_text_file_with_encoding, read_text_file_with_encoding_cancellable, same_file_path,
    write_text_file,
};

#[test]
fn saves_and_reads_utf8_with_cyrillic_and_emoji() {
    let dir = TempDir::new("unicode");
    let path = dir.join("Привет мир.txt");
    let text = "Привет, rustypad! 😀\nВторая строка — ёлка, ёж и 👩‍💻.\n";

    let fingerprint = write_text_file(
        &path,
        text,
        LineEnding::Crlf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .expect("new file should save");
    assert_eq!(fingerprint.len, fs::metadata(&path).unwrap().len());

    let raw = fs::read(&path).unwrap();
    assert!(raw.starts_with("Привет".as_bytes()));
    assert!(raw.ends_with(b"\r\n"));
    assert!(!raw.starts_with(&[0xEF, 0xBB, 0xBF]));

    let loaded = read_text_file(&path).expect("saved file should load");
    assert_eq!(loaded.text, text);
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.fingerprint.sha256, fingerprint.sha256);
}

#[test]
fn empty_files_round_trip_as_utf8_text() {
    let dir = TempDir::new("empty");
    let path = dir.join("empty.txt");
    fs::write(&path, b"").unwrap();

    let loaded = read_text_file(&path).expect("empty file is valid text");
    assert_eq!(loaded.text, "");
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.fingerprint.len, 0);

    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"");
}

#[test]
fn lf_files_stay_lf_and_utf8_bom_is_preserved() {
    let dir = TempDir::new("bom-lf");
    let path = dir.join("unix-with-bom.txt");
    fs::write(&path, b"\xEF\xBB\xBFone\ntwo\n").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf8Bom);
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    assert_eq!(loaded.text, "one\ntwo\n");

    write_text_file(
        &path,
        "one\ntwo\nthree\n",
        LineEnding::Lf,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFone\ntwo\nthree\n");
}

#[test]
fn crlf_files_are_normalized_in_memory_and_restored_with_crlf() {
    let dir = TempDir::new("crlf");
    let path = dir.join("windows.txt");
    fs::write(&path, b"first\r\nsecond\r\n").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.text, "first\nsecond\n");
    assert_eq!(loaded.line_ending, LineEnding::Crlf);

    write_text_file(
        &path,
        "first\nsecond\nthird\n",
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"first\r\nsecond\r\nthird\r\n");
}

#[test]
fn mixed_line_endings_follow_the_dominant_style() {
    let dir = TempDir::new("mixed");
    let path = dir.join("mixed.txt");
    fs::write(&path, b"a\r\nb\r\nc\nd").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, "a\nb\nc\nd");

    write_text_file(
        &path,
        &loaded.text,
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        b"a\nb\nc\nd",
        "explicit LF removes stray CR bytes"
    );
}

#[test]
fn paths_with_spaces_and_unicode_work_for_save_as() {
    let dir = TempDir::new("paths");
    let folder = dir.join("Мои документы 2026");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("заметка с пробелами и 😀.txt");

    write_text_file(
        &path,
        "содержимое\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.text, "содержимое\n");
    assert!(path.is_file());
}

#[test]
fn a_missing_file_is_reported_as_not_found() {
    let dir = TempDir::new("missing");
    let path = dir.join("does-not-exist.txt");
    let error = read_text_file(&path).unwrap_err();
    assert_eq!(error, ReadFileError::NotFound(path));
    assert!(error.user_message().contains("could not be found"));
}

#[test]
fn same_file_path_compares_missing_paths_case_insensitively_only_on_windows() {
    let dir = TempDir::new("same-file-missing");
    let upper = dir.join("Missing.TXT");
    let lower = dir.join("missing.txt");
    let other = dir.join("other.txt");

    assert!(!upper.exists(), "the fixture path must be missing");
    assert!(!lower.exists(), "the fixture path must be missing");
    #[cfg(windows)]
    {
        assert!(same_file_path(&upper, &lower));
        assert!(!same_file_path(&upper, &other));
    }
    #[cfg(not(windows))]
    {
        assert!(!same_file_path(&upper, &lower));
    }
}

#[cfg(windows)]
#[test]
fn same_file_path_compares_existing_case_aliases_by_canonical_identity() {
    let dir = TempDir::new("same-file-existing");
    let real = dir.join("Note.txt");
    fs::write(&real, "x").unwrap();
    let alias = dir.join("NOTE.TXT");
    assert!(same_file_path(&real, &alias));
    assert!(same_file_path(&alias, &real));
}

#[test]
fn a_directory_is_not_opened_as_a_document() {
    let dir = TempDir::new("directory");
    let error = read_text_file(dir.path()).unwrap_err();
    assert_eq!(error, ReadFileError::IsDirectory(dir.path().to_path_buf()));

    let destination = dir.join("sub");
    fs::create_dir_all(&destination).unwrap();
    let save_error = write_text_file(
        &destination,
        "x",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap_err();
    assert_eq!(save_error, SaveError::IsDirectory(destination));
}

#[test]
fn binary_files_are_refused_and_left_untouched() {
    let dir = TempDir::new("binary");
    let cases: &[(&str, &[u8], ReadFileError)] = &[
        (
            "nul.bin",
            b"hello\0world",
            ReadFileError::Binary(Default::default()),
        ),
        (
            "control.bin",
            b"hello\x01world",
            ReadFileError::Binary(Default::default()),
        ),
        (
            "utf32le.txt",
            b"\xFF\xFE\0\0H\0\0\0",
            ReadFileError::UnsupportedEncoding {
                path: Default::default(),
                encoding: "UTF-32",
            },
        ),
        (
            "utf32be.txt",
            b"\0\0\xFE\xFF\0\0\0H",
            ReadFileError::UnsupportedEncoding {
                path: Default::default(),
                encoding: "UTF-32",
            },
        ),
    ];

    for (name, bytes, expected) in cases {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        let mut expected = expected.clone();
        match &mut expected {
            ReadFileError::Binary(p)
            | ReadFileError::UnsupportedEncoding { path: p, .. }
            | ReadFileError::InvalidUtf8(p) => *p = path.clone(),
            _ => {}
        }
        let error = read_text_file(&path).unwrap_err();
        assert_eq!(error, expected, "case {name}");
        assert_eq!(
            fs::read(&path).unwrap(),
            *bytes,
            "case {name} must not change the file"
        );
        assert!(!error.user_message().is_empty());
    }
}

#[test]
fn utf16_with_bom_files_load_and_round_trip_byte_for_byte() {
    let dir = TempDir::new("utf16-bom");
    let text = "Hello, мир! 😀\n";
    let mut le = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        le.extend_from_slice(&unit.to_le_bytes());
    }
    let mut be = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        be.extend_from_slice(&unit.to_be_bytes());
    }
    for (name, bytes, encoding) in [
        ("le.txt", le, TextEncoding::Utf16LeBom),
        ("be.txt", be, TextEncoding::Utf16BeBom),
    ] {
        let path = dir.join(name);
        fs::write(&path, &bytes).unwrap();
        let loaded = read_text_file(&path).expect("UTF-16 with BOM should load");
        assert_eq!(loaded.encoding, encoding, "case {name}");
        assert_eq!(loaded.text, text, "case {name}");
        assert_eq!(loaded.line_ending, LineEnding::Lf, "case {name}");
        write_text_file(
            &path,
            &loaded.text,
            loaded.line_ending,
            loaded.encoding,
            SaveExpectation::Match(&loaded.fingerprint),
        )
        .expect("save with the same encoding should succeed");
        assert_eq!(fs::read(&path).unwrap(), bytes, "case {name}");
    }
}

#[test]
fn legacy_bytes_ask_for_an_encoding_on_windows_only() {
    let dir = TempDir::new("legacy-encoding-choice");
    let path = dir.join("cp1251.txt");
    let bytes = b"\xCF\xF0\xE8\xE2\xE5\xF2";
    fs::write(&path, bytes).unwrap();
    let error = read_text_file(&path).unwrap_err();
    #[cfg(windows)]
    {
        let ReadFileError::EncodingChoice {
            path: error_path,
            candidates,
        } = error
        else {
            panic!("expected EncodingChoice, got {error:?}");
        };
        assert_eq!(error_path, path);
        assert!(!candidates.is_empty());
        assert_eq!(candidates[0].encoding, TextEncoding::Windows1251);
        assert_eq!(candidates[0].preview, "Привет");
    }
    #[cfg(not(windows))]
    {
        assert_eq!(error, ReadFileError::InvalidUtf8(path.clone()));
    }
    assert_eq!(fs::read(&path).unwrap(), bytes, "the file is untouched");
    assert!(!read_text_file(&path).unwrap_err().user_message().is_empty());
}

#[test]
fn files_over_the_size_limit_are_refused_without_reading_them() {
    assert_eq!(MAX_FILE_SIZE, 32 * 1024 * 1024);
    assert_eq!(MAX_FILE_SIZE_LABEL, "32 MB");
    let dir = TempDir::new("large");
    let path = dir.join("large.txt");
    let file = fs::File::create(&path).unwrap();
    file.set_len(MAX_FILE_SIZE + 1).unwrap();
    drop(file);

    let error = read_text_file(&path).unwrap_err();
    match &error {
        ReadFileError::TooLarge { size, .. } => assert_eq!(*size, MAX_FILE_SIZE + 1),
        other => panic!("unexpected error: {other:?}"),
    }
    let message = error.user_message();
    assert!(message.contains("32 MB"));
    assert!(
        message.contains(&(MAX_FILE_SIZE + 1).to_string()),
        "the exact oversize byte count stays in the message"
    );
    let localized = rustypad::i18n::read_error_message(rustypad::i18n::Language::Ru, &error);
    assert!(localized.contains("32 МБ"));
    assert!(localized.contains("large.txt"));
    assert_eq!(fs::metadata(&path).unwrap().len(), MAX_FILE_SIZE + 1);

    // The cancellable reader applies the same cap and message.
    let cancel = AtomicBool::new(false);
    let progress = AtomicU64::new(0);
    let error = read_text_file_cancellable(&path, &cancel, &progress).unwrap_err();
    assert!(matches!(error, ReadFileError::TooLarge { .. }));
    assert_eq!(progress.load(Ordering::Relaxed), 0);
}

#[test]
fn eight_mib_file_saves_and_reads_back_with_fingerprint_intact() {
    let dir = TempDir::new("eight-mib-roundtrip");
    let path = dir.join("eight-mib.txt");
    // Just over the 8 MiB background-load threshold, so this also covers the
    // read path a large file takes without needing a GUI.
    let target_len = 8 * 1024 * 1024 + 1;
    let line = "rustypad 8 MiB save and read roundtrip line\n";
    let mut content = String::with_capacity(target_len);
    while content.len() + line.len() <= target_len {
        content.push_str(line);
    }
    while content.len() < target_len {
        content.push('x');
    }
    assert_eq!(content.len(), target_len);

    let written = write_text_file(
        &path,
        &content,
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .expect("8 MiB file should save");
    assert_eq!(written.len, target_len as u64);
    let expected_hash: [u8; 32] = Sha256::digest(content.as_bytes()).into();
    assert_eq!(written.sha256, expected_hash);
    assert_eq!(
        fs::metadata(&path).expect("saved file metadata").len(),
        target_len as u64
    );

    let loaded = read_text_file(&path).expect("8 MiB file should load");
    assert_eq!(loaded.text.len(), target_len);
    assert_eq!(loaded.text, content);
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    assert_eq!(loaded.fingerprint.len, target_len as u64);
    assert_eq!(loaded.fingerprint.sha256, expected_hash);
    assert_eq!(loaded.fingerprint.len, written.len);
    assert_eq!(loaded.fingerprint.sha256, written.sha256);
    assert_eq!(loaded.fingerprint.resolved_target, written.resolved_target);
    assert_eq!(loaded.fingerprint.logical_target, written.logical_target);

    // The cancellable reader used for background opens reports the same data.
    let cancel = AtomicBool::new(false);
    let progress = AtomicU64::new(0);
    let background = read_text_file_cancellable(&path, &cancel, &progress)
        .expect("8 MiB file should load through the cancellable reader");
    assert_eq!(background, loaded);
    assert_eq!(progress.load(Ordering::Relaxed), target_len as u64);
}

#[test]
fn cancellable_reads_report_progress_and_match_regular_reads() {
    let dir = TempDir::new("cancellable-progress");
    let path = dir.join("large.txt");
    let line = "0123456789 abcdefghijklmnopqrstuvwxyz\n";
    let mut content = String::new();
    // Just over 2 MiB so the reader crosses several 1 MiB chunks.
    while content.len() < 2 * 1024 * 1024 + 512 * 1024 {
        content.push_str(line);
    }
    fs::write(&path, &content).unwrap();
    let raw_len = fs::metadata(&path).unwrap().len();

    let cancel = AtomicBool::new(false);
    let progress = AtomicU64::new(0);
    let loaded = read_text_file_cancellable(&path, &cancel, &progress).unwrap();
    assert_eq!(loaded.text, content);
    assert_eq!(loaded.fingerprint.len, raw_len);
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(progress.load(Ordering::Relaxed), raw_len);

    let cancel = AtomicBool::new(false);
    let progress = AtomicU64::new(0);
    let explicit =
        read_text_file_with_encoding_cancellable(&path, TextEncoding::Utf8, &cancel, &progress)
            .unwrap();
    assert_eq!(explicit, loaded);
    assert_eq!(progress.load(Ordering::Relaxed), raw_len);
    assert_eq!(
        explicit,
        read_text_file_with_encoding(&path, TextEncoding::Utf8).unwrap()
    );
    assert_eq!(loaded, read_text_file(&path).unwrap());
}

#[test]
fn cancellable_reads_report_the_same_errors_as_regular_reads() {
    let dir = TempDir::new("cancellable-errors");
    let cancel = AtomicBool::new(false);
    let progress = AtomicU64::new(0);

    let missing = dir.join("missing.txt");
    assert_eq!(
        read_text_file_cancellable(&missing, &cancel, &progress).unwrap_err(),
        read_text_file(&missing).unwrap_err()
    );
    assert_eq!(
        read_text_file_cancellable(dir.path(), &cancel, &progress).unwrap_err(),
        ReadFileError::IsDirectory(dir.path().to_path_buf())
    );

    for (name, bytes) in [
        ("binary.txt", b"hello\0world".as_slice()),
        ("utf32.txt", b"\xFF\xFE\0\0H\0\0\0".as_slice()),
        ("bad-utf8.txt", b"\xC3\x28".as_slice()),
    ] {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        let expected = read_text_file(&path).unwrap_err();
        let progress = AtomicU64::new(0);
        let actual = read_text_file_cancellable(&path, &cancel, &progress).unwrap_err();
        assert_eq!(actual, expected, "case {name}");
        assert_eq!(
            progress.load(Ordering::Relaxed),
            bytes.len() as u64,
            "progress reflects the raw bytes read before detection failed ({name})"
        );
        assert_eq!(fs::read(&path).unwrap(), bytes, "case {name} is untouched");
    }

    // Explicit encoding decode failures match too.
    let odd = dir.join("odd.txt");
    fs::write(&odd, b"\x00\xD8").unwrap();
    let expected = read_text_file_with_encoding(&odd, TextEncoding::Utf16LeBom).unwrap_err();
    let actual = read_text_file_with_encoding_cancellable(
        &odd,
        TextEncoding::Utf16LeBom,
        &cancel,
        &progress,
    )
    .unwrap_err();
    assert_eq!(actual, expected);
    assert!(matches!(actual, ReadFileError::DecodeFailed { .. }));
}

#[test]
fn pre_cancelled_reads_return_cancelled_without_reading() {
    let dir = TempDir::new("cancellable-pre");
    let path = dir.join("notes.txt");
    fs::write(&path, b"hello\n").unwrap();
    let cancel = AtomicBool::new(true);
    let progress = AtomicU64::new(0);
    assert_eq!(
        read_text_file_cancellable(&path, &cancel, &progress).unwrap_err(),
        ReadFileError::Cancelled
    );
    assert_eq!(progress.load(Ordering::Relaxed), 0);

    let cancel = AtomicBool::new(true);
    let progress = AtomicU64::new(0);
    assert_eq!(
        read_text_file_with_encoding_cancellable(&path, TextEncoding::Utf8, &cancel, &progress)
            .unwrap_err(),
        ReadFileError::Cancelled
    );
    assert_eq!(progress.load(Ordering::Relaxed), 0);

    // Cancellation is checked before any file access: even a missing path
    // reports Cancelled instead of NotFound.
    let missing = dir.join("missing.txt");
    let cancel = AtomicBool::new(true);
    let progress = AtomicU64::new(0);
    assert_eq!(
        read_text_file_cancellable(&missing, &cancel, &progress).unwrap_err(),
        ReadFileError::Cancelled
    );
    assert_eq!(fs::read(&path).unwrap(), b"hello\n");

    let cancelled = ReadFileError::Cancelled;
    assert!(cancelled.user_message().contains("cancelled"));
    assert!(
        !rustypad::i18n::read_error_message(rustypad::i18n::Language::Ru, &cancelled).is_empty()
    );
}

#[test]
fn save_stops_when_the_file_changed_in_another_program() {
    let dir = TempDir::new("external-change");
    let path = dir.join("shared.txt");
    write_text_file(
        &path,
        "original\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    fs::write(&path, "edited elsewhere!\n").unwrap();
    let error = write_text_file(
        &path,
        "my unsaved edit\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::ModifiedExternally));
    assert_eq!(fs::read_to_string(&path).unwrap(), "edited elsewhere!\n");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        1,
        "no temp files are left behind"
    );

    // An explicit overwrite is allowed once the user confirms it.
    write_text_file(
        &path,
        "my unsaved edit\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "my unsaved edit\n");
}

#[test]
fn changing_only_the_modification_time_still_counts_as_external_change() {
    let dir = TempDir::new("touched");
    let path = dir.join("touched.txt");
    write_text_file(
        &path,
        "same\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    // Rewriting the same bytes gives a new modification time on NTFS.
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(&path, "same\n").unwrap();

    let error = write_text_file(
        &path,
        "new\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::ModifiedExternally));
    assert_eq!(fs::read_to_string(&path).unwrap(), "same\n");
}

#[test]
fn save_stops_when_the_file_was_deleted_externally() {
    let dir = TempDir::new("deleted");
    let path = dir.join("gone.txt");
    write_text_file(
        &path,
        "hello\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    fs::remove_file(&path).unwrap();

    let error = write_text_file(
        &path,
        "still here\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::DeletedExternally));
    assert!(
        !path.exists(),
        "a deleted file is not silently recreated by a regular Save"
    );

    write_text_file(
        &path,
        "still here\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "still here\n");
}

#[test]
fn creating_a_new_file_does_not_overwrite_a_file_that_appeared() {
    let dir = TempDir::new("appeared");
    let path = dir.join("new.txt");
    fs::write(&path, "already here").unwrap();

    let error = write_text_file(
        &path,
        "new content",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Appeared));
    assert_eq!(fs::read_to_string(&path).unwrap(), "already here");
}

#[test]
#[allow(
    clippy::permissions_set_readonly_false,
    reason = "clears the read-only attribute so the temporary directory can be removed"
)]
fn read_only_files_are_not_overwritten() {
    let dir = TempDir::new("readonly");
    let path = dir.join("locked.txt");
    write_text_file(
        &path,
        "keep me\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();

    for expectation in [
        SaveExpectation::Match(&loaded.fingerprint),
        SaveExpectation::ConfirmedOverwrite,
    ] {
        let error = write_text_file(
            &path,
            "overwrite\n",
            LineEnding::Lf,
            TextEncoding::Utf8,
            expectation,
        )
        .unwrap_err();
        assert_eq!(error, SaveError::ReadOnly(path.clone()));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "keep me\n");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        1,
        "no temp files are left behind"
    );

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
}

#[test]
fn saving_into_a_missing_folder_reports_the_parent_folder() {
    let dir = TempDir::new("no-parent");
    let path = dir.join("missing-folder").join("note.txt");
    let error = write_text_file(
        &path,
        "text",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(error, SaveError::ParentMissing(path));
}

#[test]
fn a_file_locked_by_another_process_is_reported_as_access_denied() {
    let dir = TempDir::new("exclusive");
    let path = dir.join("in-use.txt");
    fs::write(&path, "busy").unwrap();

    let mut options = fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    let mut lock = options.open(&path).unwrap();
    lock.write_all(b"").unwrap();

    let read_error = read_text_file(&path).unwrap_err();
    #[cfg(windows)]
    assert_eq!(read_error, ReadFileError::PermissionDenied(path.clone()));

    let save_error = write_text_file(
        &path,
        "changed",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap_err();
    #[cfg(windows)]
    assert_eq!(save_error, SaveError::PermissionDenied(path.clone()));

    drop(lock);
    assert_eq!(fs::read_to_string(&path).unwrap(), "busy");
}

#[test]
fn saved_text_always_uses_the_requested_line_endings_and_bom() {
    let dir = TempDir::new("encode");
    let path = dir.join("encoded.txt");
    write_text_file(
        &path,
        "a\r\nb\rc\n",
        LineEnding::Crlf,
        TextEncoding::Utf8Bom,
        SaveExpectation::Absent,
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFa\r\nb\r\nc\r\n");

    let loaded = read_text_file(&path).unwrap();
    write_text_file(
        &path,
        &loaded.text,
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"a\nb\nc\n");
}

fn create_file_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link)
    }
    #[cfg(not(windows))]
    {
        std::os::unix::fs::symlink(target, link)
    }
}

/// Creates a file symlink or reports an explicit skip when Windows lacks the
/// privilege (error 1314). A CI runner must never skip silently.
fn file_symlink_or_skip(target: &Path, link: &Path, context: &str) -> bool {
    match create_file_symlink(target, link) {
        Ok(()) => true,
        Err(error) if cfg!(windows) && error.raw_os_error() == Some(1314) => {
            assert!(
                std::env::var_os("CI").is_none() && std::env::var_os("GITHUB_ACTIONS").is_none(),
                "{context}: symbolic links cannot be created in CI (Windows error 1314: {error})"
            );
            eprintln!(
                "SKIP {context}: creating symbolic links needs Developer Mode or an administrator (Windows error 1314)"
            );
            false
        }
        Err(error) => panic!("{context}: could not create symbolic link: {error}"),
    }
}

#[cfg(windows)]
fn create_junction(link: &Path, target: &Path) {
    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new("cmd");
    command.arg("/C");
    command.raw_arg(format!(
        "mklink /J \"{}\" \"{}\"",
        link.display(),
        target.display()
    ));
    let status = command.status().expect("run mklink /J");
    assert!(
        status.success(),
        "mklink /J failed for {link:?} -> {target:?}"
    );
}

#[cfg(windows)]
#[test]
fn junction_directories_are_followed_for_new_and_existing_files() {
    let dir = TempDir::new("junction");
    let real = dir.join("real-folder");
    fs::create_dir(&real).unwrap();
    let junction = dir.join("junction-folder");
    create_junction(&junction, &real);

    let via_junction = junction.join("note.txt");
    let real_file = real.join("note.txt");
    write_text_file(
        &via_junction,
        "first\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .expect("new file through a junction folder");
    assert_eq!(fs::read_to_string(&real_file).unwrap(), "first\n");
    assert!(same_file_path(&via_junction, &real_file));

    let loaded = read_text_file(&via_junction).unwrap();
    assert_eq!(loaded.text, "first\n");
    assert!(loaded.fingerprint.resolved_target.is_some());
    write_text_file(
        &via_junction,
        "second\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&real_file).unwrap(), "second\n");
    assert!(junction.is_dir());
    assert_eq!(fs::read_dir(&real).unwrap().count(), 1);

    write_text_file(
        &via_junction,
        "third\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&real_file).unwrap(), "third\n");
    assert!(junction.is_dir());
    assert_eq!(fs::read_dir(&real).unwrap().count(), 1);
}

#[cfg(windows)]
#[test]
fn a_junction_retargeted_to_a_folder_without_the_file_is_a_conflict() {
    let dir = TempDir::new("junction-retarget-missing");
    let old = dir.join("old");
    let new = dir.join("new");
    fs::create_dir(&old).unwrap();
    fs::create_dir(&new).unwrap();
    let old_note = old.join("note.txt");
    let new_note = new.join("note.txt");
    fs::write(&old_note, "original\n").unwrap();
    let junction = dir.join("junction");
    create_junction(&junction, &old);
    let via_junction = junction.join("note.txt");
    let loaded = read_text_file(&via_junction).unwrap();

    fs::remove_dir(&junction).unwrap();
    create_junction(&junction, &new);

    let error = write_text_file(
        &via_junction,
        "new content\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Retargeted));
    assert!(
        !new_note.exists(),
        "the new folder must not receive the file"
    );
    assert_eq!(fs::read_to_string(&old_note).unwrap(), "original\n");
    assert!(junction.is_dir());
}

#[test]
fn hard_link_alias_keeps_the_old_content_when_the_saved_name_is_replaced() {
    let dir = TempDir::new("hardlink");
    let path = dir.join("note.txt");
    let alias = dir.join("alias.txt");
    write_text_file(
        &path,
        "old\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    fs::hard_link(&path, &alias).unwrap();
    let loaded = read_text_file(&path).unwrap();

    write_text_file(
        &path,
        "new\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new\n");
    assert_eq!(
        fs::read_to_string(&alias).unwrap(),
        "old\n",
        "ReplaceFileW replaces the directory entry; other hard links keep the old content"
    );
}

#[cfg(windows)]
#[test]
fn windows_replace_preserves_hidden_ads_acl_and_creation_time() {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{
        ConvertSecurityDescriptorToStringSecurityDescriptorW, GetNamedSecurityInfoW,
        SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};
    use windows::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM, FILE_FLAGS_AND_ATTRIBUTES, SetFileAttributesW,
    };
    use windows::core::{PCWSTR, PWSTR};

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn dacl_sddl(path: &Path) -> String {
        let path_w = wide(path);
        let mut descriptor = PSECURITY_DESCRIPTOR(std::ptr::null_mut());
        // SAFETY: path_w is NUL-terminated; descriptor is filled by Windows and
        // freed below with LocalFree.
        let result = unsafe {
            GetNamedSecurityInfoW(
                PCWSTR(path_w.as_ptr()),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                None,
                None,
                &mut descriptor,
            )
        };
        assert_eq!(result.0, 0, "GetNamedSecurityInfoW failed: {result:?}");
        let mut text = PWSTR(std::ptr::null_mut());
        // SAFETY: descriptor is valid; the returned string is freed below.
        let converted = unsafe {
            ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor,
                SDDL_REVISION_1,
                DACL_SECURITY_INFORMATION,
                &mut text,
                None,
            )
        };
        assert!(
            converted.is_ok(),
            "ConvertSecurityDescriptorToStringSecurityDescriptorW failed: {converted:?}"
        );
        // SAFETY: `text` is a valid NUL-terminated COM-allocated string.
        let sddl = unsafe { text.to_string().expect("SDDL is valid UTF-16") };
        // SAFETY: both pointers were allocated by the security APIs.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(text.0 as *mut c_void)));
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        sddl
    }

    fn set_attributes(path: &Path, attributes: u32) {
        let path_w = wide(path);
        // SAFETY: path_w is NUL-terminated and attributes is a valid flag set.
        unsafe {
            SetFileAttributesW(
                PCWSTR(path_w.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(attributes),
            )
        }
        .expect("set file attributes");
    }

    let dir = TempDir::new("replace-metadata");
    let path = dir.join("preserved.txt");
    write_text_file(
        &path,
        "before\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let created_before = fs::metadata(&path).unwrap().created().unwrap();
    let attributes_before = fs::metadata(&path).unwrap().file_attributes();
    set_attributes(
        &path,
        attributes_before | FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0,
    );

    let stream = format!("{}:rustypad-test", path.display());
    fs::write(&stream, b"alternate stream data").unwrap();

    let sddl_initial = dacl_sddl(&path);
    let status = std::process::Command::new("icacls")
        .arg(&path)
        .args(["/grant", "*S-1-5-32-545:(R)"])
        .status()
        .expect("run icacls");
    assert!(status.success(), "icacls /grant failed");
    let sddl_before = dacl_sddl(&path);
    assert_ne!(
        sddl_before, sddl_initial,
        "the test ACE must change the DACL"
    );

    // Make sure a newly created temporary file would have a later creation time.
    std::thread::sleep(std::time::Duration::from_millis(40));
    let loaded = read_text_file(&path).unwrap();
    write_text_file(
        &path,
        "after\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "after\n");
    let meta = fs::metadata(&path).unwrap();
    assert_eq!(
        meta.created().unwrap(),
        created_before,
        "ReplaceFileW must preserve the creation time"
    );
    assert_ne!(
        meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN.0,
        0,
        "ReplaceFileW must preserve the hidden attribute"
    );
    assert_ne!(
        meta.file_attributes() & FILE_ATTRIBUTE_SYSTEM.0,
        0,
        "ReplaceFileW must preserve the system attribute"
    );
    assert_eq!(
        dacl_sddl(&path),
        sddl_before,
        "ReplaceFileW must preserve the DACL"
    );
    assert_eq!(
        fs::read(&stream).unwrap(),
        b"alternate stream data",
        "ReplaceFileW must preserve alternate data streams"
    );
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("preserved.txt")]);

    set_attributes(
        &path,
        attributes_before & !(FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0),
    );
}

#[test]
fn symlinked_files_update_the_target_and_keep_the_link() {
    let dir = TempDir::new("symlink-save");
    let real = dir.join("real.txt");
    fs::write(&real, "v1\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&real, &link, "symlink save") {
        return;
    }
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(same_file_path(&link, &real));

    let loaded = read_text_file(&link).unwrap();
    assert_eq!(loaded.text, "v1\n");
    assert!(loaded.fingerprint.resolved_target.is_some());
    let saved = write_text_file(
        &link,
        "v2\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&real).unwrap(), "v2\n");
    assert_eq!(fs::read_to_string(&link).unwrap(), "v2\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), real);
    assert_eq!(
        saved.resolved_target, loaded.fingerprint.resolved_target,
        "the resolved target stays the same"
    );
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        2,
        "no temporary files are left behind"
    );

    // An external edit at the target is still detected through the link.
    fs::write(&real, "edited elsewhere\n").unwrap();
    let error = write_text_file(
        &link,
        "my edit\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&saved),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::ModifiedExternally));
    assert_eq!(fs::read_to_string(&real).unwrap(), "edited elsewhere\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn relative_and_chained_symlinks_update_the_real_file() {
    let dir = TempDir::new("symlink-chain");
    let real = dir.join("real.txt");
    fs::write(&real, "v1\n").unwrap();
    let relative = dir.join("relative.txt");
    if !file_symlink_or_skip(Path::new("real.txt"), &relative, "relative symlink") {
        return;
    }
    let chain = dir.join("chain.txt");
    create_file_symlink(Path::new("relative.txt"), &chain).unwrap();

    let loaded = read_text_file(&chain).unwrap();
    let saved = write_text_file(
        &chain,
        "v2\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&real).unwrap(), "v2\n");
    assert_eq!(saved.resolved_target, loaded.fingerprint.resolved_target);
    assert!(
        fs::symlink_metadata(&relative)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::symlink_metadata(&chain)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&relative).unwrap(), Path::new("real.txt"));
    assert_eq!(fs::read_link(&chain).unwrap(), Path::new("relative.txt"));
}

#[test]
fn cross_folder_symlink_updates_the_target_folder_without_debris_by_the_link() {
    let dir = TempDir::new("symlink-cross-folder");
    let link_folder = dir.join("links");
    let target_folder = dir.join("targets");
    fs::create_dir(&link_folder).unwrap();
    fs::create_dir(&target_folder).unwrap();
    let target = target_folder.join("real.txt");
    fs::write(&target, "v1\n").unwrap();
    let link = link_folder.join("note-link.txt");
    if !file_symlink_or_skip(&target, &link, "cross-folder symlink") {
        return;
    }

    let loaded = read_text_file(&link).unwrap();
    let saved = write_text_file(
        &link,
        "v2\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "v2\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        saved
            .resolved_target
            .as_deref()
            .is_some_and(|path| path.ends_with(Path::new("targets").join("real.txt")))
    );
    assert_eq!(
        fs::read_dir(&link_folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("note-link.txt")],
        "the temp file must not be created beside the link"
    );
    assert_eq!(
        fs::read_dir(&target_folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("real.txt")]
    );

    write_text_file(
        &link,
        "v3\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "v3\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_dir(&link_folder).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&target_folder).unwrap().count(), 1);
}

#[test]
fn save_as_over_an_existing_symlink_updates_the_target_and_keeps_the_link() {
    let dir = TempDir::new("symlink-save-as");
    let real = dir.join("real.txt");
    fs::write(&real, "v1\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&real, &link, "save as over symlink") {
        return;
    }

    write_text_file(
        &link,
        "replaced\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&real).unwrap(), "replaced\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), real);
}

#[test]
fn a_retargeted_symlink_is_a_conflict_and_the_new_target_is_not_written() {
    let dir = TempDir::new("symlink-retarget");
    let first = dir.join("first.txt");
    let second = dir.join("second.txt");
    fs::write(&first, "same\n").unwrap();
    fs::write(&second, "same\n").unwrap();
    let first_modified = fs::metadata(&first).unwrap().modified().unwrap();
    let second_file = fs::OpenOptions::new().write(true).open(&second).unwrap();
    second_file.set_modified(first_modified).unwrap();
    drop(second_file);

    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&first, &link, "symlink retarget") {
        return;
    }
    let loaded = read_text_file(&link).unwrap();
    fs::remove_file(&link).unwrap();
    create_file_symlink(&second, &link).unwrap();

    let error = write_text_file(
        &link,
        "new content\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Retargeted));
    assert_eq!(error.conflict_kind(), Some(ConflictKind::Retargeted));
    assert_eq!(fs::read_to_string(&first).unwrap(), "same\n");
    assert_eq!(fs::read_to_string(&second).unwrap(), "same\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), second);
}

#[test]
fn a_symlink_retargeted_to_a_missing_file_is_a_conflict() {
    let dir = TempDir::new("symlink-retarget-missing");
    let first = dir.join("first.txt");
    let missing = dir.join("missing.txt");
    fs::write(&first, "original\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&first, &link, "symlink retarget to missing") {
        return;
    }
    let loaded = read_text_file(&link).unwrap();
    fs::remove_file(&link).unwrap();
    create_file_symlink(&missing, &link).unwrap();

    let error = write_text_file(
        &link,
        "new content\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Retargeted));
    assert!(
        !missing.exists(),
        "the new unexpected target must not be created by Save Again"
    );
    assert_eq!(fs::read_to_string(&first).unwrap(), "original\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), missing);
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        2,
        "no temporary files are left behind"
    );
}

#[test]
fn a_symlink_retargeted_to_a_directory_is_a_conflict() {
    let dir = TempDir::new("symlink-retarget-dir");
    let first = dir.join("first.txt");
    let folder = dir.join("folder");
    fs::write(&first, "original\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&first, &link, "symlink retarget to directory") {
        return;
    }
    let loaded = read_text_file(&link).unwrap();
    fs::remove_file(&link).unwrap();
    // Point at the future directory while it is still missing, then create it,
    // so the link creation does not depend on file-vs-directory validation.
    create_file_symlink(&folder, &link).unwrap();
    fs::create_dir(&folder).unwrap();

    let error = write_text_file(
        &link,
        "new content\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Retargeted));
    assert_eq!(fs::read_to_string(&first).unwrap(), "original\n");
    assert!(folder.is_dir());
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), folder);
}

#[test]
fn a_deleted_symlink_is_reported_as_deleted_not_retargeted() {
    let dir = TempDir::new("symlink-deleted");
    let real = dir.join("real.txt");
    fs::write(&real, "keep\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&real, &link, "deleted symlink") {
        return;
    }
    let loaded = read_text_file(&link).unwrap();
    fs::remove_file(&link).unwrap();

    let error = write_text_file(
        &link,
        "new content\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::DeletedExternally));
    assert!(
        fs::symlink_metadata(&link).is_err(),
        "a deleted link must not be recreated by a regular save"
    );
    assert_eq!(fs::read_to_string(&real).unwrap(), "keep\n");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
#[allow(
    clippy::permissions_set_readonly_false,
    reason = "clears the read-only attribute so the temporary directory can be removed"
)]
fn a_read_only_target_behind_a_symlink_is_refused() {
    let dir = TempDir::new("symlink-readonly");
    let real = dir.join("real.txt");
    fs::write(&real, "keep\n").unwrap();
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&real, &link, "read-only symlink target") {
        return;
    }
    let mut permissions = fs::metadata(&real).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&real, permissions).unwrap();
    let loaded = read_text_file(&link).unwrap();

    for expectation in [
        SaveExpectation::Match(&loaded.fingerprint),
        SaveExpectation::ConfirmedOverwrite,
    ] {
        let error = write_text_file(
            &link,
            "overwrite\n",
            LineEnding::Lf,
            TextEncoding::Utf8,
            expectation,
        )
        .unwrap_err();
        assert_eq!(error, SaveError::ReadOnly(link.clone()));
    }
    assert_eq!(fs::read_to_string(&real).unwrap(), "keep\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);

    let mut permissions = fs::metadata(&real).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&real, permissions).unwrap();
}

#[test]
fn a_dangling_symlink_is_kept_and_its_target_can_be_created() {
    let dir = TempDir::new("symlink-dangling");
    let target = dir.join("target.txt");
    let link = dir.join("link.txt");
    if !file_symlink_or_skip(&target, &link, "dangling symlink") {
        return;
    }
    assert_eq!(
        read_text_file(&link).unwrap_err(),
        ReadFileError::NotFound(link.clone())
    );

    write_text_file(
        &link,
        "created\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "created\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), target);
    assert!(same_file_path(&link, &target));

    let loaded = read_text_file(&link).unwrap();
    fs::remove_file(&target).unwrap();
    let error = write_text_file(
        &link,
        "x\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::DeletedExternally));
    assert!(!target.exists());
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );

    write_text_file(
        &link,
        "recreated\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "recreated\n");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );

    let missing_dir_target = dir.join("missing-folder").join("target.txt");
    let link_to_missing_folder = dir.join("link-to-missing-folder.txt");
    create_file_symlink(&missing_dir_target, &link_to_missing_folder).unwrap();
    let error = write_text_file(
        &link_to_missing_folder,
        "x\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(
        error,
        SaveError::ParentMissing(link_to_missing_folder.clone())
    );
    assert!(
        fs::symlink_metadata(&link_to_missing_folder)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!missing_dir_target.exists());
}

#[test]
fn a_symlink_loop_is_rejected_and_links_are_left_untouched() {
    let dir = TempDir::new("symlink-loop");
    let first = dir.join("first.txt");
    let second = dir.join("second.txt");
    if !file_symlink_or_skip(&second, &first, "symlink loop") {
        return;
    }
    create_file_symlink(&first, &second).unwrap();

    let read_error = read_text_file(&first).unwrap_err();
    assert_eq!(read_error, ReadFileError::SymlinkLoop(first.clone()));
    assert!(!read_error.user_message().is_empty());

    let error = write_text_file(
        &first,
        "x\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(error, SaveError::SymlinkLoop(first.clone()));
    assert!(
        fs::symlink_metadata(&first)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::symlink_metadata(&second)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!error.user_message().is_empty());
}
