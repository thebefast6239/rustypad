//! Integration tests for encoding detection, explicit choices and safe saves.
//!
//! Every test writes fixtures into an isolated `TempDir`; real user documents
//! are never touched. Legacy code page tests require Windows.

mod common;

use std::fs;

use common::TempDir;
use rustypad::encodings::{LineEnding, TextEncoding};
#[cfg(windows)]
use rustypad::encodings::{decode, encode, preview_line};
#[cfg(windows)]
use rustypad::file_io::SaveError;
use rustypad::file_io::{
    ReadFileError, SaveExpectation, read_text_file, read_text_file_with_encoding, write_text_file,
};
use rustypad::recovery::{RECOVERY_VERSION, RecoveryRecord, read_record, write_record};

fn utf16_bytes(text: &str, big_endian: bool, bom: bool) -> Vec<u8> {
    let mut out = Vec::new();
    if bom {
        if big_endian {
            out.extend_from_slice(&[0xFE, 0xFF]);
        } else {
            out.extend_from_slice(&[0xFF, 0xFE]);
        }
    }
    for unit in text.encode_utf16() {
        if big_endian {
            out.extend_from_slice(&unit.to_be_bytes());
        } else {
            out.extend_from_slice(&unit.to_le_bytes());
        }
    }
    out
}

#[cfg(windows)]
fn dir_names(dir: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn utf8_no_bom_and_utf8_bom_round_trip_byte_for_byte() {
    let dir = TempDir::new("utf8-roundtrip");

    let plain_text = "Привет, мир! 😀\nsecond line\n";
    let plain = dir.join("plain.txt");
    let plain_bytes = plain_text.as_bytes().to_vec();
    fs::write(&plain, &plain_bytes).unwrap();
    let loaded = read_text_file(&plain).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    assert_eq!(loaded.text, plain_text);
    write_text_file(
        &plain,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&plain).unwrap(), plain_bytes);

    let bom_bytes = b"\xEF\xBB\xBFone\r\ntwo\r\n".to_vec();
    let bom_path = dir.join("bom.txt");
    fs::write(&bom_path, &bom_bytes).unwrap();
    let loaded = read_text_file(&bom_path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf8Bom);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, "one\ntwo\n");
    write_text_file(
        &bom_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&bom_path).unwrap(), bom_bytes);
}

#[test]
fn utf16_with_bom_round_trips_cyrillic_emoji_and_line_endings() {
    let dir = TempDir::new("utf16-bom-roundtrip");
    let text = "Привет, мир! 😀\r\nвторая строка\r\n";
    let normalized = "Привет, мир! 😀\nвторая строка\n";

    let le_path = dir.join("le.txt");
    let le_bytes = utf16_bytes(text, false, true);
    fs::write(&le_path, &le_bytes).unwrap();
    let loaded = read_text_file(&le_path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf16LeBom);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, normalized);
    write_text_file(
        &le_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&le_path).unwrap(), le_bytes);

    let be_path = dir.join("be.txt");
    let be_bytes = utf16_bytes(text, true, true);
    fs::write(&be_path, &be_bytes).unwrap();
    let loaded = read_text_file(&be_path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf16BeBom);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, normalized);
    write_text_file(
        &be_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&be_path).unwrap(), be_bytes);

    // BOM-only files are empty UTF-16 text and stay BOM-only when saved.
    for (name, bytes, encoding) in [
        ("empty-le.txt", vec![0xFF, 0xFE], TextEncoding::Utf16LeBom),
        ("empty-be.txt", vec![0xFE, 0xFF], TextEncoding::Utf16BeBom),
    ] {
        let path = dir.join(name);
        fs::write(&path, &bytes).unwrap();
        let loaded = read_text_file(&path).unwrap();
        assert_eq!(loaded.encoding, encoding);
        assert_eq!(loaded.text, "");
        write_text_file(
            &path,
            "",
            LineEnding::DEFAULT,
            loaded.encoding,
            SaveExpectation::Match(&loaded.fingerprint),
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn bom_less_utf16_asks_for_confirmation_and_loads_explicitly() {
    let dir = TempDir::new("utf16-nobom");
    let text = "Hello, world!\nSecond line.\n";

    let le_path = dir.join("le-nobom.txt");
    let le_bytes = utf16_bytes(text, false, false);
    fs::write(&le_path, &le_bytes).unwrap();
    match read_text_file(&le_path).unwrap_err() {
        ReadFileError::EncodingChoice {
            path: error_path,
            candidates,
        } => {
            assert_eq!(error_path, le_path);
            assert_eq!(candidates.len(), 1);
            assert_eq!(candidates[0].encoding, TextEncoding::Utf16Le);
            assert!(candidates[0].preview.starts_with("Hello, world!"));
        }
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
    // Detection alone never opens the file.
    let loaded = read_text_file_with_encoding(&le_path, TextEncoding::Utf16Le).unwrap();
    assert_eq!(loaded.text, text);
    assert_eq!(loaded.encoding, TextEncoding::Utf16Le);
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    write_text_file(
        &le_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&le_path).unwrap(), le_bytes);

    let be_path = dir.join("be-nobom.txt");
    let be_bytes = utf16_bytes(text, true, false);
    fs::write(&be_path, &be_bytes).unwrap();
    match read_text_file(&be_path).unwrap_err() {
        ReadFileError::EncodingChoice { candidates, .. } => {
            assert_eq!(candidates.len(), 1);
            assert_eq!(candidates[0].encoding, TextEncoding::Utf16Be);
        }
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
    let loaded = read_text_file_with_encoding(&be_path, TextEncoding::Utf16Be).unwrap();
    assert_eq!(loaded.text, text);
    assert_eq!(loaded.encoding, TextEncoding::Utf16Be);
    write_text_file(
        &be_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&be_path).unwrap(), be_bytes);
}

#[cfg(windows)]
#[test]
fn cp1251_asks_for_encoding_and_round_trips() {
    let dir = TempDir::new("cp1251");
    let path = dir.join("russian.txt");
    let bytes = b"\xCF\xF0\xE8\xE2\xE5\xF2\x2C\x20\xEC\xE8\xF0\x21\x20\xB9\x20\xB8\xA8\x0D\x0A";
    fs::write(&path, bytes).unwrap();
    match read_text_file(&path).unwrap_err() {
        ReadFileError::EncodingChoice { candidates, .. } => {
            assert_eq!(candidates.len(), 4);
            assert_eq!(candidates[0].encoding, TextEncoding::Windows1251);
            assert_eq!(preview_line(&candidates[0].preview), "Привет, мир! № ёЁ");
        }
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
    let loaded = read_text_file_with_encoding(&path, TextEncoding::Windows1251).unwrap();
    assert_eq!(loaded.text, "Привет, мир! № ёЁ\n");
    assert_eq!(loaded.encoding, TextEncoding::Windows1251);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[cfg(windows)]
#[test]
fn cp1252_ranks_windows_1252_first_and_round_trips() {
    let dir = TempDir::new("cp1252");
    let path = dir.join("western.txt");
    let bytes = b"Caf\xE9 \x80 na\xEFve \x97 \x93quotes\x94\n";
    fs::write(&path, bytes).unwrap();
    match read_text_file(&path).unwrap_err() {
        ReadFileError::EncodingChoice { candidates, .. } => {
            assert_eq!(candidates[0].encoding, TextEncoding::Windows1252);
            assert_eq!(
                preview_line(&candidates[0].preview),
                "Café € naïve — “quotes”"
            );
        }
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
    let loaded = read_text_file_with_encoding(&path, TextEncoding::Windows1252).unwrap();
    assert_eq!(loaded.text, "Café € naïve — “quotes”\n");
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[cfg(windows)]
#[test]
fn mixed_line_endings_in_legacy_files_follow_the_dominant_style() {
    let dir = TempDir::new("legacy-mixed-endings");
    let path = dir.join("mixed.txt");
    // "а\r\nб\r\nв\n" in Windows-1251.
    let bytes = b"\xE0\x0D\x0A\xE1\x0D\x0A\xE2\x0A";
    fs::write(&path, bytes).unwrap();
    let loaded = read_text_file_with_encoding(&path, TextEncoding::Windows1251).unwrap();
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, "а\nб\nв\n");
    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        b"\xE0\x0D\x0A\xE1\x0D\x0A\xE2\x0D\x0A"
    );
}

#[cfg(windows)]
#[test]
fn cp866_and_koi8r_round_trip_explicitly() {
    let dir = TempDir::new("legacy-other");

    let cp866_path = dir.join("dos.txt");
    let cp866_bytes = b"\x8F\xE0\xA8\xA2\xA5\xE2\x2C\x20\xAC\xA8\xE0\x21\x20\xC4\xB3\xDA\xBF\n";
    fs::write(&cp866_path, cp866_bytes).unwrap();
    match read_text_file(&cp866_path).unwrap_err() {
        ReadFileError::EncodingChoice { candidates, .. } => assert!(
            candidates
                .iter()
                .any(|candidate| candidate.encoding == TextEncoding::Cp866),
            "CP866 must be offered as a candidate"
        ),
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
    let loaded = read_text_file_with_encoding(&cp866_path, TextEncoding::Cp866).unwrap();
    assert_eq!(loaded.text, "Привет, мир! ─│┌┐\n");
    write_text_file(
        &cp866_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&cp866_path).unwrap(), cp866_bytes);

    let koi_path = dir.join("koi8r.txt");
    let koi_bytes = b"\xF0\xD2\xC9\xD7\xC5\xD4\x2C\x20\xCD\xC9\xD2\x21\x20\xA3\xB3\n";
    fs::write(&koi_path, koi_bytes).unwrap();
    let loaded = read_text_file_with_encoding(&koi_path, TextEncoding::Koi8R).unwrap();
    assert_eq!(loaded.text, "Привет, мир! ёЁ\n");
    write_text_file(
        &koi_path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&koi_path).unwrap(), koi_bytes);
}

#[cfg(windows)]
#[test]
fn cp1252_undefined_byte_excludes_cp1252_candidate() {
    let dir = TempDir::new("cp1252-undefined");
    let path = dir.join("odd.txt");
    fs::write(&path, b"Caf\xE9 \x81").unwrap();
    match read_text_file(&path).unwrap_err() {
        ReadFileError::EncodingChoice { candidates, .. } => {
            assert!(
                candidates
                    .iter()
                    .all(|candidate| candidate.encoding != TextEncoding::Windows1252)
            );
            assert!(!candidates.is_empty());
        }
        other => panic!("expected EncodingChoice, got {other:?}"),
    }
}

#[test]
fn explicit_utf8_read_drops_bom_and_explicit_save_writes_target_bytes() {
    let dir = TempDir::new("explicit-utf8");
    let path = dir.join("bom.txt");
    fs::write(&path, b"\xEF\xBB\xBFhello\n").unwrap();

    let loaded = read_text_file_with_encoding(&path, TextEncoding::Utf8).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.text, "hello\n");
    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"hello\n");

    // Converting the same file to UTF-8 with BOM adds the mark.
    let loaded = read_text_file(&path).unwrap();
    write_text_file(
        &path,
        &loaded.text,
        LineEnding::Lf,
        TextEncoding::Utf8Bom,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFhello\n");
    assert_eq!(
        read_text_file(&path).unwrap().encoding,
        TextEncoding::Utf8Bom
    );
}

#[test]
fn conversion_save_writes_utf16_and_legacy_line_endings() {
    let dir = TempDir::new("conversion");
    let path = dir.join("doc.txt");
    write_text_file(
        &path,
        "Привет\nмир\n",
        LineEnding::Crlf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    let saved = write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        TextEncoding::Utf16LeBom,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(
        saved.len,
        2 + ("Привет\r\nмир\r\n".encode_utf16().count() as u64) * 2
    );
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes, utf16_bytes("Привет\r\nмир\r\n", false, true));
    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf16LeBom);
    assert_eq!(loaded.text, "Привет\nмир\n");
    assert_eq!(loaded.line_ending, LineEnding::Crlf);

    #[cfg(windows)]
    {
        let saved = write_text_file(
            &path,
            &loaded.text,
            loaded.line_ending,
            TextEncoding::Windows1251,
            SaveExpectation::Match(&loaded.fingerprint),
        )
        .unwrap();
        let expected = b"\xCF\xF0\xE8\xE2\xE5\xF2\x0D\x0A\xEC\xE8\xF0\x0D\x0A";
        assert_eq!(saved.len, expected.len() as u64);
        assert_eq!(fs::read(&path).unwrap(), expected);
        // The file is now a legacy byte stream: loading normally asks first.
        assert!(matches!(
            read_text_file(&path).unwrap_err(),
            ReadFileError::EncodingChoice { .. }
        ));
        let loaded = read_text_file_with_encoding(&path, TextEncoding::Windows1251).unwrap();
        assert_eq!(loaded.text, "Привет\nмир\n");
        assert_eq!(loaded.encoding, TextEncoding::Windows1251);
    }
}

#[cfg(windows)]
#[test]
fn unrepresentable_text_stops_before_any_disk_change() {
    let dir = TempDir::new("unrepresentable");
    let path = dir.join("doc.txt");
    let original = "Привет\n".as_bytes().to_vec();
    fs::write(&path, &original).unwrap();
    let loaded = read_text_file(&path).unwrap();

    let error = write_text_file(
        &path,
        "Привет\n",
        LineEnding::Crlf,
        TextEncoding::Windows1252,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(
        error,
        SaveError::Unrepresentable {
            path: path.clone(),
            encoding: TextEncoding::Windows1252,
            count: 6,
            samples: vec!['П', 'р', 'и'],
        }
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(
        dir_names(&dir),
        vec!["doc.txt"],
        "no temporary file is left"
    );

    // Encoding is checked before the expectation and before any disk access.
    let missing = dir.join("missing.txt");
    let error = write_text_file(
        &missing,
        "Ж",
        LineEnding::Lf,
        TextEncoding::Windows1252,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert!(matches!(error, SaveError::Unrepresentable { count: 1, .. }));
    assert!(!missing.exists());
    assert_eq!(dir_names(&dir), vec!["doc.txt"]);

    // An unrepresentable conversion does not overwrite a conflicting file.
    fs::write(&path, "changed outside\n").unwrap();
    let error = write_text_file(
        &path,
        "Привет\n",
        LineEnding::Crlf,
        TextEncoding::Windows1252,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert!(matches!(error, SaveError::Unrepresentable { .. }));
    assert_eq!(fs::read_to_string(&path).unwrap(), "changed outside\n");
}

#[cfg(windows)]
#[test]
fn existing_utf16_target_is_replaced_and_round_trips() {
    let dir = TempDir::new("utf16-replace");
    let path = dir.join("notes.txt");
    write_text_file(
        &path,
        "старый текст\n",
        LineEnding::Crlf,
        TextEncoding::Utf16LeBom,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf16LeBom);
    assert_eq!(loaded.text, "старый текст\n");

    write_text_file(
        &path,
        "новый текст 😀\n",
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes, utf16_bytes("новый текст 😀\r\n", false, true));
    assert_eq!(
        decode(TextEncoding::Utf16LeBom, &bytes).unwrap(),
        "новый текст 😀\r\n"
    );
    let reloaded = read_text_file(&path).unwrap();
    assert_eq!(reloaded.text, "новый текст 😀\n");
    assert_eq!(reloaded.encoding, TextEncoding::Utf16LeBom);
    assert_eq!(dir_names(&dir), vec!["notes.txt"]);
}

#[test]
fn recovery_json_parses_old_and_new_encoding_names() {
    assert_eq!(RECOVERY_VERSION, 1);
    let dir = TempDir::new("recovery-json");
    let old_json = r#"{"version":1,"pid":4242,"stamp":7,"saved_at_ms":1000,"original_path":"C:\\Notes\\a.txt","encoding":"Utf8Bom","line_ending":"crlf","text":"old marker"}"#;
    let old_path = dir.join("recovery-4242-7.json");
    fs::write(&old_path, old_json).unwrap();
    let old = read_record(&old_path).expect("old Utf8Bom record must still parse");
    assert_eq!(old.encoding, TextEncoding::Utf8Bom);
    assert_eq!(old.line_ending, LineEnding::Crlf);
    assert_eq!(old.text, "old marker");

    let new_json = r#"{"version":1,"pid":4242,"stamp":8,"saved_at_ms":2000,"original_path":null,"encoding":"Windows1251","line_ending":"lf","text":"Привет"}"#;
    let new_path = dir.join("recovery-4242-8.json");
    fs::write(&new_path, new_json).unwrap();
    let new = read_record(&new_path).expect("new Windows1251 record must parse");
    assert_eq!(new.encoding, TextEncoding::Windows1251);
    assert_eq!(new.line_ending, LineEnding::Lf);
    assert_eq!(new.text, "Привет");

    // Every new encoding variant survives a recovery write/read cycle.
    for (index, encoding) in [
        TextEncoding::Utf16LeBom,
        TextEncoding::Utf16BeBom,
        TextEncoding::Utf16Le,
        TextEncoding::Utf16Be,
        TextEncoding::Windows1251,
        TextEncoding::Windows1252,
        TextEncoding::Cp866,
        TextEncoding::Koi8R,
    ]
    .into_iter()
    .enumerate()
    {
        let record = RecoveryRecord {
            version: RECOVERY_VERSION,
            pid: std::process::id(),
            stamp: 100 + index as u64,
            saved_at_ms: 3000 + index as u64,
            original_path: Some(r"C:\Notes\список.txt".to_string()),
            encoding,
            line_ending: LineEnding::Crlf,
            text: "восстановленный текст".to_string(),
        };
        let path = write_record(dir.path(), &record).unwrap();
        assert_eq!(read_record(&path), Some(record));
    }
}

#[test]
fn utf32_binary_and_invalid_utf8_are_still_refused() {
    let dir = TempDir::new("refused");
    let utf32 = dir.join("utf32.txt");
    let utf32_bytes = b"\xFF\xFE\x00\x00H\x00\x00\x00";
    fs::write(&utf32, utf32_bytes).unwrap();
    assert_eq!(
        read_text_file(&utf32).unwrap_err(),
        ReadFileError::UnsupportedEncoding {
            path: utf32.clone(),
            encoding: "UTF-32",
        }
    );
    assert_eq!(fs::read(&utf32).unwrap(), utf32_bytes);

    let nul = dir.join("nul.bin");
    fs::write(&nul, b"hello\0world").unwrap();
    assert_eq!(
        read_text_file(&nul).unwrap_err(),
        ReadFileError::Binary(nul.clone())
    );

    let control = dir.join("control.bin");
    fs::write(&control, b"hello\x01world").unwrap();
    assert_eq!(
        read_text_file(&control).unwrap_err(),
        ReadFileError::Binary(control.clone())
    );

    let bad_bom = dir.join("bad-bom.txt");
    fs::write(&bad_bom, b"\xEF\xBB\xBF\xFF").unwrap();
    assert_eq!(
        read_text_file(&bad_bom).unwrap_err(),
        ReadFileError::InvalidUtf8(bad_bom.clone())
    );

    let invalid = dir.join("invalid.txt");
    fs::write(&invalid, b"\xCF\xF0\xE8").unwrap();
    #[cfg(windows)]
    assert!(matches!(
        read_text_file(&invalid).unwrap_err(),
        ReadFileError::EncodingChoice { .. }
    ));
    #[cfg(not(windows))]
    assert_eq!(
        read_text_file(&invalid).unwrap_err(),
        ReadFileError::InvalidUtf8(invalid.clone())
    );

    // Invalid bytes together with ASCII controls are binary on Windows.
    let mixed = dir.join("mixed.bin");
    fs::write(&mixed, b"\xCF\x01").unwrap();
    #[cfg(windows)]
    assert_eq!(
        read_text_file(&mixed).unwrap_err(),
        ReadFileError::Binary(mixed.clone())
    );
    #[cfg(not(windows))]
    assert_eq!(
        read_text_file(&mixed).unwrap_err(),
        ReadFileError::InvalidUtf8(mixed.clone())
    );
}

#[test]
fn utf16_bom_invalid_payloads_are_refused_as_binary() {
    let dir = TempDir::new("utf16-invalid");
    let cases: &[(&str, &[u8])] = &[
        ("odd-le.txt", b"\xFF\xFE\x41"),
        ("odd-be.txt", b"\xFE\xFF\x00"),
        ("high-surrogate-le.txt", b"\xFF\xFE\x00\xD8"),
        ("low-surrogate-be.txt", b"\xFE\xFF\xDC\x00"),
        ("lone-surrogate-pair.txt", b"\xFF\xFE\x00\xD8\x41\x00"),
    ];
    for (name, bytes) in cases {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        assert_eq!(
            read_text_file(&path).unwrap_err(),
            ReadFileError::Binary(path.clone()),
            "case {name}"
        );
        assert_eq!(fs::read(&path).unwrap(), *bytes, "case {name} untouched");
    }
}

#[test]
fn explicit_utf8_read_rejects_disallowed_control_characters() {
    let dir = TempDir::new("explicit-utf8-control");
    let path = dir.join("control.txt");
    fs::write(&path, b"a\x01b").unwrap();
    assert_eq!(
        read_text_file_with_encoding(&path, TextEncoding::Utf8).unwrap_err(),
        ReadFileError::DecodeFailed {
            path: path.clone(),
            encoding: TextEncoding::Utf8,
        }
    );
    assert_eq!(fs::read(&path).unwrap(), b"a\x01b");
}

#[cfg(windows)]
#[test]
fn explicit_decode_failures_keep_the_file_untouched() {
    let dir = TempDir::new("decode-failed");
    let odd_bom = dir.join("odd.txt");
    fs::write(&odd_bom, b"\xEF\xBB\xBF").unwrap();
    let error = read_text_file_with_encoding(&odd_bom, TextEncoding::Utf16LeBom).unwrap_err();
    assert_eq!(
        error,
        ReadFileError::DecodeFailed {
            path: odd_bom.clone(),
            encoding: TextEncoding::Utf16LeBom,
        }
    );
    assert_eq!(fs::read(&odd_bom).unwrap(), b"\xEF\xBB\xBF");

    // CP1252 0x81 decodes to a C1 control character, which plain text refuses.
    let control = dir.join("c1.txt");
    fs::write(&control, b"\x81").unwrap();
    assert_eq!(
        read_text_file_with_encoding(&control, TextEncoding::Windows1252).unwrap_err(),
        ReadFileError::DecodeFailed {
            path: control.clone(),
            encoding: TextEncoding::Windows1252,
        }
    );
    assert_eq!(fs::read(&control).unwrap(), b"\x81");

    // Explicit encoders agree on the raw bytes for the fixture encodings.
    assert_eq!(
        encode(TextEncoding::Windows1251, "Привет", LineEnding::Lf).unwrap(),
        b"\xCF\xF0\xE8\xE2\xE5\xF2"
    );
}
