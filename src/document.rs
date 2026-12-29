//! In-memory document metadata shared by the UI and tests.

use std::path::{Path, PathBuf};

use crate::file_io::{DiskFingerprint, LineEnding, LoadedFile, TextEncoding, normalize_newlines};

/// Metadata for the open document. The text itself lives in the editor state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    /// Where the document was loaded from or last saved, if anywhere.
    pub path: Option<PathBuf>,
    /// Encoding to use when writing the file.
    pub encoding: TextEncoding,
    /// Line ending to use when writing the file.
    pub line_ending: LineEnding,
    /// Normalized (`\n`) text as it was last loaded or saved.
    pub saved_text: String,
    /// Disk state recorded at load or save time, when `path` exists.
    pub disk: Option<DiskFingerprint>,
}

impl Default for Document {
    fn default() -> Self {
        Self::untitled()
    }
}

impl Document {
    /// A fresh, empty document that has never been saved.
    pub fn untitled() -> Self {
        Self {
            path: None,
            encoding: TextEncoding::Utf8,
            line_ending: LineEnding::DEFAULT,
            saved_text: String::new(),
            disk: None,
        }
    }

    /// Builds document metadata from a file that was just read.
    pub fn from_loaded(path: PathBuf, loaded: LoadedFile) -> Self {
        Self {
            path: Some(path),
            encoding: loaded.encoding,
            line_ending: loaded.line_ending,
            saved_text: loaded.text,
            disk: Some(loaded.fingerprint),
        }
    }

    /// Replaces metadata after a successful save.
    pub fn mark_saved(
        &mut self,
        path: PathBuf,
        saved_text: String,
        encoding: TextEncoding,
        fingerprint: DiskFingerprint,
    ) {
        self.path = Some(path);
        self.saved_text = saved_text;
        self.encoding = encoding;
        self.disk = Some(fingerprint);
    }

    /// Replaces everything after reloading a file from disk.
    pub fn reload(&mut self, loaded: LoadedFile) {
        self.encoding = loaded.encoding;
        self.line_ending = loaded.line_ending;
        self.saved_text = loaded.text;
        self.disk = Some(loaded.fingerprint);
    }

    /// Whether `current_text` differs from the last saved text.
    ///
    /// Raw clipboard input may contain CRLF; both sides are compared with
    /// normalized line endings so line-ending style alone never marks a
    /// document as modified.
    pub fn is_modified(&self, current_text: &str) -> bool {
        normalize_newlines(current_text).as_ref() != self.saved_text
    }

    /// File name for the title bar, or `Untitled` for a new document.
    pub fn display_name(&self) -> String {
        self.path.as_deref().and_then(Path::file_name).map_or_else(
            || "Untitled".to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// Native window title, including the conventional `*` for unsaved edits.
    pub fn window_title(&self, modified: bool) -> String {
        format!(
            "{}{} - rustypad",
            if modified { "*" } else { "" },
            self.display_name()
        )
    }
}

/// Documents whose text is larger than this use the large-document editing
/// mode: edits mark the document modified until the next save or load instead
/// of materializing and comparing the full text on every keystroke, and the
/// loaded text is not kept as a second saved copy.
pub const LARGE_DOC_THRESHOLD: usize = 16 * 1024 * 1024;

/// Lines longer than this (in bytes, without a `\n`) make rustypad disable
/// word wrap for the document as a performance guard: laying out a single
/// enormous line with soft wrap is very slow. The guard is re-evaluated on
/// load, reload, recovery restore and save; toggling Word Wrap never enables
/// wrapping for such a tab. Wrapping is a view setting only, so the text on
/// disk is never changed.
pub const LONG_LINE_BYTES: usize = 40_000;

/// Whether a document of `len` UTF-8 bytes uses the large-document mode.
pub fn is_large_doc_len(len: usize) -> bool {
    len > LARGE_DOC_THRESHOLD
}

/// Length in bytes of the longest line in `text`, where only `\n` ends a
/// line. Documents are stored with normalized line endings, so a stray `\r`
/// counts as an ordinary byte.
pub fn longest_line_bytes(text: &str) -> usize {
    let mut longest = 0usize;
    let mut current = 0usize;
    for &byte in text.as_bytes() {
        if byte == b'\n' {
            longest = longest.max(current);
            current = 0;
        } else {
            current += 1;
        }
    }
    longest.max(current)
}

/// Whether any line in `text` is longer than [`LONG_LINE_BYTES`].
pub fn has_very_long_line(text: &str) -> bool {
    let mut current = 0usize;
    for &byte in text.as_bytes() {
        if byte == b'\n' {
            current = 0;
        } else {
            current += 1;
            if current > LONG_LINE_BYTES {
                return true;
            }
        }
    }
    false
}

/// Caret location shown in the status bar (1-based line and column).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorPosition {
    /// Line number, starting at 1.
    pub line: usize,
    /// Column counted in Unicode scalar values, starting at 1.
    pub column: usize,
}

/// Maps a UTF-8 byte offset in `text` to a 1-based line and column.
///
/// Offsets inside a multi-byte character or beyond the end are clamped to the
/// nearest valid character boundary. A `\r` before `\n` does not add a column,
/// so CRLF pasted into the editor still reports sensible positions.
pub fn cursor_position(text: &str, byte_offset: usize) -> CursorPosition {
    let mut offset = byte_offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let prefix = &text[..offset];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
    let column = prefix[line_start..].chars().filter(|&c| c != '\r').count() + 1;
    CursorPosition { line, column }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_position_counts_unicode_characters_not_bytes() {
        let text = "Привет\n😀 мир\nlast";
        assert_eq!(
            cursor_position(text, 0),
            CursorPosition { line: 1, column: 1 }
        );
        // After "Привет" (12 bytes): line 1, column 7.
        assert_eq!(
            cursor_position(text, 12),
            CursorPosition { line: 1, column: 7 }
        );
        // After the emoji on line 2: one column, not four bytes or two UTF-16 units.
        let after_emoji = text.find("😀").unwrap() + "😀".len();
        assert_eq!(
            cursor_position(text, after_emoji),
            CursorPosition { line: 2, column: 2 }
        );
    }

    #[test]
    fn cursor_position_clamps_to_character_boundaries_and_end() {
        let text = "Привет";
        let inside_cyrillic = 1; // second byte of a two-byte character
        assert_eq!(
            cursor_position(text, inside_cyrillic),
            CursorPosition { line: 1, column: 1 }
        );
        assert_eq!(
            cursor_position(text, 9_999),
            CursorPosition { line: 1, column: 7 }
        );
    }

    #[test]
    fn longest_line_counts_bytes_between_newlines() {
        assert_eq!(longest_line_bytes(""), 0);
        assert_eq!(longest_line_bytes("one\ntwo\nthree"), 5);
        assert_eq!(longest_line_bytes("abc\n"), 3);
        assert_eq!(longest_line_bytes("\n\nabc"), 3);
        // Bytes, not characters: two Cyrillic letters are four UTF-8 bytes.
        assert_eq!(longest_line_bytes("да\nx"), 4);
    }

    #[test]
    fn long_line_guard_triggers_only_above_forty_thousand_bytes() {
        assert_eq!(LONG_LINE_BYTES, 40_000);
        let exact = "a".repeat(LONG_LINE_BYTES);
        assert!(!has_very_long_line(&exact));
        assert_eq!(longest_line_bytes(&exact), LONG_LINE_BYTES);
        let over = "a".repeat(LONG_LINE_BYTES + 1);
        assert!(has_very_long_line(&over));
        assert_eq!(longest_line_bytes(&over), LONG_LINE_BYTES + 1);

        // A newline resets the run: two lines at the limit are accepted.
        let two_lines = format!(
            "{}\n{}",
            "a".repeat(LONG_LINE_BYTES),
            "b".repeat(LONG_LINE_BYTES)
        );
        assert!(!has_very_long_line(&two_lines));
        assert_eq!(longest_line_bytes(&two_lines), LONG_LINE_BYTES);

        // Only `\n` ends a line; a carriage return counts as an ordinary byte.
        let cr_only = format!("{}\r", "a".repeat(LONG_LINE_BYTES));
        assert!(has_very_long_line(&cr_only));
        assert_eq!(longest_line_bytes(&cr_only), LONG_LINE_BYTES + 1);

        // The long run does not have to be the first line.
        let last_line = format!("short\n{}", "z".repeat(LONG_LINE_BYTES + 1));
        assert!(has_very_long_line(&last_line));

        // Mixed newlines: `\n` resets the run even after a full-length line;
        // an unnormalized CRLF counts the CR as an ordinary byte, so a line
        // at the limit followed by CRLF trips the guard (documents are stored
        // normalized to `\n`, so real saved text is unaffected).
        let lf_edges = format!(
            "{}\n{}\n",
            "a".repeat(LONG_LINE_BYTES),
            "b".repeat(LONG_LINE_BYTES)
        );
        assert!(!has_very_long_line(&lf_edges));
        assert_eq!(longest_line_bytes(&lf_edges), LONG_LINE_BYTES);
        let crlf_edge = format!("{}\r\n", "a".repeat(LONG_LINE_BYTES));
        assert!(has_very_long_line(&crlf_edge));
        assert_eq!(longest_line_bytes(&crlf_edge), LONG_LINE_BYTES + 1);

        // A long line after many short lines is still detected.
        let mut many_short = String::new();
        for _ in 0..100 {
            many_short.push_str("short line\n");
        }
        many_short.push_str(&"q".repeat(LONG_LINE_BYTES + 1));
        assert!(has_very_long_line(&many_short));
    }

    #[test]
    fn large_document_threshold_is_strict() {
        assert_eq!(LARGE_DOC_THRESHOLD, 16 * 1024 * 1024);
        assert!(!is_large_doc_len(0));
        assert!(!is_large_doc_len(LARGE_DOC_THRESHOLD));
        assert!(is_large_doc_len(LARGE_DOC_THRESHOLD + 1));
    }

    #[test]
    fn cursor_position_handles_crlf_offsets() {
        let text = "ab\r\ncd";
        assert_eq!(
            cursor_position(text, 2),
            CursorPosition { line: 1, column: 3 }
        );
        assert_eq!(
            cursor_position(text, 4),
            CursorPosition { line: 2, column: 1 }
        );
        assert_eq!(
            cursor_position(text, 6),
            CursorPosition { line: 2, column: 3 }
        );
    }
}
