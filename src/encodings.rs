//! Text encoding detection, strict decoding and encoding.
//!
//! rustypad opens UTF-8 and UTF-16 (with byte-order mark) directly. BOM-less
//! UTF-16 and legacy Windows code pages (Windows-1251, Windows-1252, CP866,
//! KOI8-R) are never guessed silently: detection returns ranked candidates
//! with a readable preview and the user chooses an encoding explicitly.
//!
//! Decoding is strict. Encoding writes the requested byte-order mark and line
//! endings, and reports every character the chosen encoding cannot represent
//! instead of substituting a placeholder. Legacy code pages are converted with
//! the Windows `MultiByteToWideChar` API (no extra dependency); on non-Windows
//! platforms only UTF-8 and UTF-16 are available.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// Line-ending convention used when writing a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineEnding {
    /// Unix line endings (`\n`).
    Lf,
    /// Windows line endings (`\r\n`).
    Crlf,
}

impl LineEnding {
    /// The default for new documents on Windows.
    pub const DEFAULT: Self = Self::Crlf;

    /// Short label shown in the status bar.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::Crlf => "CRLF",
        }
    }

    /// Longer description used in messages.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Lf => "LF (Unix)",
            Self::Crlf => "CRLF (Windows)",
        }
    }
}

/// Text encoding rustypad can read and write without invisible conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextEncoding {
    /// UTF-8 without a byte-order mark.
    Utf8,
    /// UTF-8 with a leading byte-order mark.
    Utf8Bom,
    /// UTF-16 little-endian with a byte-order mark.
    Utf16LeBom,
    /// UTF-16 big-endian with a byte-order mark.
    Utf16BeBom,
    /// UTF-16 little-endian without a byte-order mark (explicit choice only).
    Utf16Le,
    /// UTF-16 big-endian without a byte-order mark (explicit choice only).
    Utf16Be,
    /// Windows-1251 Cyrillic code page (legacy, explicit choice only).
    Windows1251,
    /// Windows-1252 Western European code page (legacy, explicit choice only).
    Windows1252,
    /// CP866 DOS Cyrillic code page (legacy, explicit choice only).
    Cp866,
    /// KOI8-R Cyrillic code page (legacy, explicit choice only).
    Koi8R,
}

impl TextEncoding {
    /// Every supported encoding in display order.
    pub const ALL: &'static [Self] = &[
        Self::Utf8,
        Self::Utf8Bom,
        Self::Utf16LeBom,
        Self::Utf16BeBom,
        Self::Utf16Le,
        Self::Utf16Be,
        Self::Windows1251,
        Self::Windows1252,
        Self::Cp866,
        Self::Koi8R,
    ];

    /// Encodings offered when choosing how to save. BOM-less UTF-16 is only
    /// offered for reopening, never as a new save choice.
    pub const SAVE_CHOICES: &'static [Self] = &[
        Self::Utf8,
        Self::Utf8Bom,
        Self::Utf16LeBom,
        Self::Utf16BeBom,
        Self::Windows1251,
        Self::Windows1252,
        Self::Cp866,
        Self::Koi8R,
    ];

    /// Encodings offered when reopening a file from disk.
    pub const REOPEN_CHOICES: &'static [Self] = Self::ALL;

    /// Short label shown in the status bar and encoding lists.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 BOM",
            Self::Utf16LeBom => "UTF-16 LE",
            Self::Utf16BeBom => "UTF-16 BE",
            Self::Utf16Le => "UTF-16 LE (no BOM)",
            Self::Utf16Be => "UTF-16 BE (no BOM)",
            Self::Windows1251 => "Windows-1251",
            Self::Windows1252 => "Windows-1252",
            Self::Cp866 => "CP866",
            Self::Koi8R => "KOI8-R",
        }
    }

    /// Byte-order mark written for this encoding, or an empty slice.
    pub fn bom(self) -> &'static [u8] {
        match self {
            Self::Utf8Bom => &[0xEF, 0xBB, 0xBF],
            Self::Utf16LeBom => &[0xFF, 0xFE],
            Self::Utf16BeBom => &[0xFE, 0xFF],
            _ => &[],
        }
    }

    /// Whether this encoding writes a byte-order mark.
    pub fn has_bom(self) -> bool {
        !self.bom().is_empty()
    }

    /// Whether this is a legacy Windows code page.
    pub fn is_legacy(self) -> bool {
        matches!(
            self,
            Self::Windows1251 | Self::Windows1252 | Self::Cp866 | Self::Koi8R
        )
    }

    /// Whether this is a UTF-16 variant.
    pub fn is_utf16(self) -> bool {
        matches!(
            self,
            Self::Utf16LeBom | Self::Utf16BeBom | Self::Utf16Le | Self::Utf16Be
        )
    }
}

/// Errors from strict decoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes are not valid UTF-8.
    InvalidUtf8,
    /// The bytes are not valid UTF-16 (odd length or an unpaired surrogate).
    InvalidUtf16,
    /// The operating system could not convert the legacy code page bytes.
    InvalidBytes,
    /// Legacy code pages are only available on Windows.
    UnsupportedPlatform,
}

/// Characters of `text` that an encoding cannot represent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnrepresentableReport {
    /// Encoding that was requested.
    pub encoding: TextEncoding,
    /// Total number of characters that cannot be represented.
    pub count: usize,
    /// Up to three distinct unrepresentable characters, in document order.
    pub samples: Vec<char>,
}

/// One possible encoding for an ambiguous file, with a readable preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectionCandidate {
    /// Candidate encoding.
    pub encoding: TextEncoding,
    /// Sanitized preview of the decoded text (at most [`PREVIEW_MAX_CHARS`]).
    pub preview: String,
}

/// Result of inspecting raw file bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detection {
    /// One unambiguous text encoding; the file can be opened directly.
    Exact(TextEncoding),
    /// The bytes fit one or more candidate encodings; the user must choose.
    Confirm(Vec<DetectionCandidate>),
    /// The content looks binary and is refused.
    Binary,
    /// The bytes claim to be UTF-8 (with a BOM) but are not valid UTF-8.
    InvalidUtf8,
    /// A byte-order mark for an encoding rustypad does not support yet.
    Unsupported(&'static str),
}

/// Maximum number of characters kept in a decoded preview.
pub const PREVIEW_MAX_CHARS: usize = 512;

/// Maximum number of characters shown from the first non-empty preview line.
pub const PREVIEW_LINE_MAX_CHARS: usize = 64;

/// Whether a control character is allowed in plain text.
fn is_allowed_control(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\x0C')
}

/// Whether every control character in `text` is allowed in plain text.
fn text_passes_control_gate(text: &str) -> bool {
    !text
        .chars()
        .any(|c| c.is_control() && !is_allowed_control(c))
}

/// Sanitizes decoded text for a single preview value: line breaks are kept,
/// every other control character and the BOM character become spaces, and the
/// result is truncated to [`PREVIEW_MAX_CHARS`] characters.
fn make_preview(text: &str) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut chars = text.chars().peekable();
    while count < PREVIEW_MAX_CHARS {
        let Some(c) = chars.next() else {
            break;
        };
        let mapped = match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    continue;
                }
                ' '
            }
            '\n' => '\n',
            c if c.is_control() || c == '\u{FEFF}' => ' ',
            c => c,
        };
        out.push(mapped);
        count += 1;
    }
    out
}

/// First non-empty trimmed line of a preview, truncated to
/// [`PREVIEW_LINE_MAX_CHARS`] characters, or an empty string when the preview
/// has no non-empty line.
pub fn preview_line(preview: &str) -> String {
    for line in preview.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(PREVIEW_LINE_MAX_CHARS).collect();
        }
    }
    String::new()
}

/// Inspects raw bytes and decides whether they are an exact known encoding,
/// need an explicit user choice, are binary, or are unsupported.
///
/// Detection never accepts a legacy code page or BOM-less UTF-16 silently: it
/// returns [`Detection::Confirm`] with every plausible candidate.
pub fn detect(raw: &[u8]) -> Detection {
    // 1. UTF-32 byte-order marks are recognised but not supported.
    if raw.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) || raw.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return Detection::Unsupported("UTF-32");
    }
    // 2. UTF-16 with a byte-order mark is decoded strictly.
    if let Some((encoding, big_endian)) = utf16_bom(raw) {
        return match decode_utf16(&raw[2..], big_endian, false) {
            Ok(text) if text_passes_control_gate(&text) => Detection::Exact(encoding),
            _ => Detection::Binary,
        };
    }
    // 3. UTF-8 with a byte-order mark must still be valid UTF-8.
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return match std::str::from_utf8(&raw[3..]) {
            Ok(text) if text_passes_control_gate(text) => Detection::Exact(TextEncoding::Utf8Bom),
            Ok(_) => Detection::Binary,
            Err(_) => Detection::InvalidUtf8,
        };
    }
    // 4. NUL bytes without a BOM: BOM-less UTF-16 candidates or binary.
    if raw.contains(&0) {
        return detect_utf16_without_bom(raw);
    }
    // 5. Plain UTF-8 (including empty and whitespace-only files).
    match std::str::from_utf8(raw) {
        Ok(text) if text_passes_control_gate(text) => return Detection::Exact(TextEncoding::Utf8),
        Ok(_) => return Detection::Binary,
        Err(_) => {}
    }
    // 6. Invalid UTF-8 without NUL bytes: legacy code pages are explicit choices.
    detect_legacy(raw)
}

fn utf16_bom(raw: &[u8]) -> Option<(TextEncoding, bool)> {
    if raw.starts_with(&[0xFF, 0xFE]) {
        Some((TextEncoding::Utf16LeBom, false))
    } else if raw.starts_with(&[0xFE, 0xFF]) {
        Some((TextEncoding::Utf16BeBom, true))
    } else {
        None
    }
}

fn detect_utf16_without_bom(raw: &[u8]) -> Detection {
    if raw.len() < 2 || !raw.len().is_multiple_of(2) {
        return Detection::Binary;
    }
    let units = raw.len() / 2;
    let mut even_nuls = 0usize;
    let mut odd_nuls = 0usize;
    for (index, &byte) in raw.iter().enumerate() {
        if byte == 0 {
            if index % 2 == 0 {
                even_nuls += 1;
            } else {
                odd_nuls += 1;
            }
        }
    }
    // A NUL must dominate one byte parity (>= 30% of code units) and be rare
    // on the other (<= 5%):
    //   LE: `41 00 42 00` (NULs at odd indices); BE: `00 41 00 42`.
    let dominant = (units * 3).div_ceil(10).max(1);
    let rare = units / 20;
    let le_plausible = odd_nuls >= dominant && even_nuls <= rare;
    let be_plausible = even_nuls >= dominant && odd_nuls <= rare;

    let mut candidates = Vec::new();
    if le_plausible && let Some(text) = decode_utf16_if_text(raw, false) {
        candidates.push(DetectionCandidate {
            encoding: TextEncoding::Utf16Le,
            preview: make_preview(&text),
        });
    }
    if be_plausible && let Some(text) = decode_utf16_if_text(raw, true) {
        candidates.push(DetectionCandidate {
            encoding: TextEncoding::Utf16Be,
            preview: make_preview(&text),
        });
    }
    if candidates.is_empty() {
        Detection::Binary
    } else {
        Detection::Confirm(candidates)
    }
}

/// Strictly decodes UTF-16 and keeps the result only when it passes the
/// plain-text control gate.
fn decode_utf16_if_text(raw: &[u8], big_endian: bool) -> Option<String> {
    let text = decode_utf16(raw, big_endian, true).ok()?;
    text_passes_control_gate(&text).then_some(text)
}

fn detect_legacy(raw: &[u8]) -> Detection {
    #[cfg(windows)]
    {
        // ASCII control bytes (other than whitespace) or DEL in non-UTF-8 bytes
        // look binary rather than like a legacy text file.
        if raw
            .iter()
            .any(|&b| (b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0C)) || b == 0x7F)
        {
            return Detection::Binary;
        }
        let mut decoded: Vec<(TextEncoding, String)> = Vec::new();
        for encoding in [
            TextEncoding::Windows1251,
            TextEncoding::Windows1252,
            TextEncoding::Cp866,
            TextEncoding::Koi8R,
        ] {
            if let Ok(text) = decode(encoding, raw)
                && text_passes_control_gate(&text)
            {
                decoded.push((encoding, text));
            }
        }
        if decoded.is_empty() {
            return Detection::InvalidUtf8;
        }
        // Rank by script: when Cyrillic letters dominate across the candidate
        // decodings, Cyrillic code pages come first; otherwise Windows-1252
        // leads. The order is deterministic and never skips confirmation.
        let (mut cyrillic, mut latin) = (0usize, 0usize);
        for (_, text) in &decoded {
            for c in text.chars() {
                if is_cyrillic_letter(c) {
                    cyrillic += 1;
                } else if is_latin_letter(c) {
                    latin += 1;
                }
            }
        }
        let order: [TextEncoding; 4] = if cyrillic > latin {
            [
                TextEncoding::Windows1251,
                TextEncoding::Cp866,
                TextEncoding::Koi8R,
                TextEncoding::Windows1252,
            ]
        } else {
            [
                TextEncoding::Windows1252,
                TextEncoding::Windows1251,
                TextEncoding::Cp866,
                TextEncoding::Koi8R,
            ]
        };
        let candidates: Vec<DetectionCandidate> = order
            .into_iter()
            .filter_map(|encoding| {
                decoded
                    .iter()
                    .find(|(candidate, _)| *candidate == encoding)
                    .map(|(_, text)| DetectionCandidate {
                        encoding,
                        preview: make_preview(text),
                    })
            })
            .collect();
        Detection::Confirm(candidates)
    }
    #[cfg(not(windows))]
    {
        let _ = raw;
        // Legacy code pages require the Windows conversion API.
        Detection::InvalidUtf8
    }
}

#[cfg(windows)]
fn is_cyrillic_letter(c: char) -> bool {
    matches!(c as u32, 0x0400..=0x052F)
}

#[cfg(windows)]
fn is_latin_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c as u32, 0x00C0..=0x024F)
}

/// Strictly decodes `raw` in `encoding` without applying the plain-text
/// control gate (callers decide whether control characters are acceptable).
pub fn decode(encoding: TextEncoding, raw: &[u8]) -> Result<String, DecodeError> {
    match encoding {
        TextEncoding::Utf8 | TextEncoding::Utf8Bom => decode_utf8(raw),
        TextEncoding::Utf16Le | TextEncoding::Utf16LeBom => decode_utf16(raw, false, true),
        TextEncoding::Utf16Be | TextEncoding::Utf16BeBom => decode_utf16(raw, true, true),
        _ => decode_legacy(encoding, raw),
    }
}

fn decode_utf8(raw: &[u8]) -> Result<String, DecodeError> {
    // A leading BOM is not document text; an explicit UTF-8 choice drops it.
    let payload = if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &raw[3..]
    } else {
        raw
    };
    std::str::from_utf8(payload)
        .map(str::to_owned)
        .map_err(|_| DecodeError::InvalidUtf8)
}

fn decode_utf16(
    raw: &[u8],
    big_endian: bool,
    strip_leading_bom: bool,
) -> Result<String, DecodeError> {
    if !raw.len().is_multiple_of(2) {
        return Err(DecodeError::InvalidUtf16);
    }
    let mut units = Vec::with_capacity(raw.len() / 2);
    for pair in raw.as_chunks::<2>().0 {
        let unit = if big_endian {
            u16::from_be_bytes([pair[0], pair[1]])
        } else {
            u16::from_le_bytes([pair[0], pair[1]])
        };
        units.push(unit);
    }
    let units = if strip_leading_bom && units.first() == Some(&0xFEFF) {
        &units[1..]
    } else {
        &units[..]
    };
    let mut text = String::with_capacity(units.len());
    for decoded in char::decode_utf16(units.iter().copied()) {
        match decoded {
            Ok(c) => text.push(c),
            Err(_) => return Err(DecodeError::InvalidUtf16),
        }
    }
    Ok(text)
}

#[cfg(windows)]
fn legacy_codepage(encoding: TextEncoding) -> Option<u32> {
    match encoding {
        TextEncoding::Windows1251 => Some(1251),
        TextEncoding::Windows1252 => Some(1252),
        TextEncoding::Cp866 => Some(866),
        TextEncoding::Koi8R => Some(20866),
        _ => None,
    }
}

#[cfg(windows)]
fn decode_legacy(encoding: TextEncoding, raw: &[u8]) -> Result<String, DecodeError> {
    use windows::Win32::Globalization::{MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};

    let Some(codepage) = legacy_codepage(encoding) else {
        return Err(DecodeError::UnsupportedPlatform);
    };
    if raw.is_empty() {
        return Ok(String::new());
    }
    // SAFETY: `raw` is a readable slice; a null output pointer asks Windows
    // for the required UTF-16 length without writing to memory.
    let required =
        unsafe { MultiByteToWideChar(codepage, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), raw, None) };
    if required <= 0 {
        return Err(DecodeError::InvalidBytes);
    }
    let mut units = vec![0u16; required as usize];
    // SAFETY: `units` has room for exactly `required` UTF-16 units returned by
    // the sizing call; both slices stay valid for the call and are not aliased.
    let written = unsafe {
        MultiByteToWideChar(
            codepage,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
            raw,
            Some(&mut units),
        )
    };
    if written <= 0 || written > required {
        return Err(DecodeError::InvalidBytes);
    }
    units.truncate(written as usize);
    String::from_utf16(&units).map_err(|_| DecodeError::InvalidBytes)
}

#[cfg(not(windows))]
fn decode_legacy(_encoding: TextEncoding, _raw: &[u8]) -> Result<String, DecodeError> {
    Err(DecodeError::UnsupportedPlatform)
}

/// Encodes normalized document text in `encoding` with `line_ending`, adding
/// the encoding's byte-order mark when it has one.
///
/// Line endings are written as requested (`\r\n` for [`LineEnding::Crlf`],
/// `\n` for [`LineEnding::Lf`]). When any character cannot be represented in
/// the chosen encoding, returns [`UnrepresentableReport`] and no bytes.
pub fn encode(
    encoding: TextEncoding,
    text: &str,
    line_ending: LineEnding,
) -> Result<Vec<u8>, UnrepresentableReport> {
    let normalized = with_line_endings(text, line_ending);
    let text = normalized.as_ref();
    match encoding {
        TextEncoding::Utf8 => Ok(text.as_bytes().to_vec()),
        TextEncoding::Utf8Bom => {
            let mut out = Vec::with_capacity(3 + text.len());
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(text.as_bytes());
            Ok(out)
        }
        TextEncoding::Utf16Le => Ok(encode_utf16(text, false, false)),
        TextEncoding::Utf16LeBom => Ok(encode_utf16(text, false, true)),
        TextEncoding::Utf16Be => Ok(encode_utf16(text, true, false)),
        TextEncoding::Utf16BeBom => Ok(encode_utf16(text, true, true)),
        TextEncoding::Windows1251
        | TextEncoding::Windows1252
        | TextEncoding::Cp866
        | TextEncoding::Koi8R => encode_legacy(encoding, text),
    }
}

/// Rewrites line breaks (`\r\n`, lone `\r`, `\n`) to the requested style.
fn with_line_endings(text: &str, line_ending: LineEnding) -> Cow<'_, str> {
    let has_cr = text.contains('\r');
    let needs_change = has_cr
        || match line_ending {
            LineEnding::Crlf => text.contains('\n'),
            LineEnding::Lf => false,
        };
    if !needs_change {
        return Cow::Borrowed(text);
    }
    let replacement = match line_ending {
        LineEnding::Crlf => "\r\n",
        LineEnding::Lf => "\n",
    };
    let mut out = String::with_capacity(text.len() + 32);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push_str(replacement);
        } else if c == '\n' {
            out.push_str(replacement);
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

fn encode_utf16(text: &str, big_endian: bool, with_bom: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + text.len() * 2);
    if with_bom {
        if big_endian {
            out.extend_from_slice(&[0xFE, 0xFF]);
        } else {
            out.extend_from_slice(&[0xFF, 0xFE]);
        }
    }
    for unit in text.encode_utf16() {
        let bytes = if big_endian {
            unit.to_be_bytes()
        } else {
            unit.to_le_bytes()
        };
        out.extend_from_slice(&bytes);
    }
    out
}

fn all_unrepresentable(encoding: TextEncoding, text: &str) -> UnrepresentableReport {
    let mut count = 0usize;
    let mut samples: Vec<char> = Vec::new();
    for c in text.chars() {
        count += 1;
        if samples.len() < 3 && !samples.contains(&c) {
            samples.push(c);
        }
    }
    UnrepresentableReport {
        encoding,
        count,
        samples,
    }
}

#[cfg(windows)]
fn encode_legacy(encoding: TextEncoding, text: &str) -> Result<Vec<u8>, UnrepresentableReport> {
    use std::collections::HashMap;

    use windows::Win32::Globalization::{MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};

    let Some(codepage) = legacy_codepage(encoding) else {
        return Err(all_unrepresentable(encoding, text));
    };
    // Single-byte code pages map every one of the 256 byte values to one UTF-16
    // code unit. Decoding all 256 bytes once yields the exact reverse table of
    // characters the code page can represent, without best-fit substitutions.
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    let mut units = vec![0u16; 256];
    // SAFETY: `bytes` has 256 readable bytes and `units` has room for 256
    // UTF-16 units; the call writes at most `units.len()` units.
    let written = unsafe {
        MultiByteToWideChar(
            codepage,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
            &bytes,
            Some(&mut units),
        )
    };
    if written != 256 {
        return Err(all_unrepresentable(encoding, text));
    }
    let mut reverse: HashMap<char, u8> = HashMap::with_capacity(256);
    for (index, unit) in units.iter().enumerate() {
        if let Some(c) = char::from_u32(u32::from(*unit))
            && (!c.is_control() || is_allowed_control(c))
        {
            // Undefined code page bytes decode to C1 controls (for example
            // CP1251 U+0098 or CP1252 U+0081); never map them back to bytes.
            reverse.entry(c).or_insert(index as u8);
        }
    }
    let mut out = Vec::with_capacity(text.len());
    let mut count = 0usize;
    let mut samples: Vec<char> = Vec::new();
    for c in text.chars() {
        if let Some(&byte) = reverse.get(&c) {
            out.push(byte);
        } else {
            count += 1;
            if samples.len() < 3 && !samples.contains(&c) {
                samples.push(c);
            }
        }
    }
    if count > 0 {
        return Err(UnrepresentableReport {
            encoding,
            count,
            samples,
        });
    }
    Ok(out)
}

#[cfg(not(windows))]
fn encode_legacy(encoding: TextEncoding, text: &str) -> Result<Vec<u8>, UnrepresentableReport> {
    Err(all_unrepresentable(encoding, text))
}

/// Formats a character for a user-facing "cannot be saved" message: printable
/// characters are quoted, while control characters, whitespace and the
/// byte-order-mark character are shown as `U+XXXX` code points.
pub fn format_sample(ch: char) -> String {
    if ch.is_control() || ch.is_whitespace() || ch == '\u{FEFF}' {
        format!("U+{:04X}", ch as u32)
    } else {
        format!("'{ch}'")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(encoding: TextEncoding) -> DetectionCandidate {
        DetectionCandidate {
            encoding,
            preview: String::new(),
        }
    }

    #[test]
    fn labels_boms_and_kinds_cover_every_encoding() {
        let labels: Vec<&str> = TextEncoding::ALL.iter().map(|e| e.label()).collect();
        assert_eq!(
            labels,
            vec![
                "UTF-8",
                "UTF-8 BOM",
                "UTF-16 LE",
                "UTF-16 BE",
                "UTF-16 LE (no BOM)",
                "UTF-16 BE (no BOM)",
                "Windows-1251",
                "Windows-1252",
                "CP866",
                "KOI8-R",
            ]
        );
        assert!(!TextEncoding::Utf8.has_bom());
        assert_eq!(TextEncoding::Utf8Bom.bom(), &[0xEF, 0xBB, 0xBF]);
        assert_eq!(TextEncoding::Utf16LeBom.bom(), &[0xFF, 0xFE]);
        assert_eq!(TextEncoding::Utf16BeBom.bom(), &[0xFE, 0xFF]);
        assert!(!TextEncoding::Utf16Le.has_bom());
        assert!(!TextEncoding::Utf16Be.has_bom());
        assert!(TextEncoding::Utf16Le.is_utf16() && TextEncoding::Utf16BeBom.is_utf16());
        assert!(!TextEncoding::Utf8.is_utf16());
        assert!(TextEncoding::Windows1251.is_legacy());
        assert!(TextEncoding::Windows1252.is_legacy());
        assert!(TextEncoding::Cp866.is_legacy());
        assert!(TextEncoding::Koi8R.is_legacy());
        assert!(!TextEncoding::Utf8.is_legacy() && !TextEncoding::Utf16LeBom.is_legacy());
    }

    #[test]
    fn choice_lists_are_complete_and_deduplicated() {
        assert_eq!(TextEncoding::ALL.len(), 10);
        assert_eq!(TextEncoding::REOPEN_CHOICES, TextEncoding::ALL);
        assert_eq!(
            TextEncoding::SAVE_CHOICES,
            &[
                TextEncoding::Utf8,
                TextEncoding::Utf8Bom,
                TextEncoding::Utf16LeBom,
                TextEncoding::Utf16BeBom,
                TextEncoding::Windows1251,
                TextEncoding::Windows1252,
                TextEncoding::Cp866,
                TextEncoding::Koi8R,
            ]
        );
        for encoding in TextEncoding::ALL {
            assert!(
                TextEncoding::REOPEN_CHOICES.contains(encoding),
                "{encoding:?}"
            );
            assert_eq!(
                TextEncoding::ALL.iter().filter(|e| *e == encoding).count(),
                1
            );
        }
        assert!(!TextEncoding::SAVE_CHOICES.contains(&TextEncoding::Utf16Le));
        assert!(!TextEncoding::SAVE_CHOICES.contains(&TextEncoding::Utf16Be));
    }

    #[test]
    fn serde_names_preserve_existing_recovery_json() {
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf8).unwrap(),
            "\"Utf8\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf8Bom).unwrap(),
            "\"Utf8Bom\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf16LeBom).unwrap(),
            "\"Utf16LeBom\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf16BeBom).unwrap(),
            "\"Utf16BeBom\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf16Le).unwrap(),
            "\"Utf16Le\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Utf16Be).unwrap(),
            "\"Utf16Be\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Windows1251).unwrap(),
            "\"Windows1251\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Windows1252).unwrap(),
            "\"Windows1252\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Cp866).unwrap(),
            "\"Cp866\""
        );
        assert_eq!(
            serde_json::to_string(&TextEncoding::Koi8R).unwrap(),
            "\"Koi8R\""
        );
        for encoding in TextEncoding::ALL {
            let json = serde_json::to_string(encoding).unwrap();
            let back: TextEncoding = serde_json::from_str(&json).unwrap();
            assert_eq!(back, *encoding);
        }
        assert_eq!(
            serde_json::from_str::<TextEncoding>("\"Utf8Bom\"").unwrap(),
            TextEncoding::Utf8Bom
        );
        assert_eq!(
            serde_json::from_str::<TextEncoding>("\"Windows1251\"").unwrap(),
            TextEncoding::Windows1251
        );
        assert_eq!(
            serde_json::to_string(&LineEnding::Crlf).unwrap(),
            "\"crlf\""
        );
        assert_eq!(serde_json::to_string(&LineEnding::Lf).unwrap(), "\"lf\"");
    }

    #[test]
    fn detects_plain_utf8_and_empty_content() {
        assert_eq!(detect(b""), Detection::Exact(TextEncoding::Utf8));
        assert_eq!(detect(b"hello\n"), Detection::Exact(TextEncoding::Utf8));
        assert_eq!(
            detect("Привет, мир! 😀\t\r\n\x0C".as_bytes()),
            Detection::Exact(TextEncoding::Utf8)
        );
        assert_eq!(
            detect(b"p@ss:word = 1"),
            Detection::Exact(TextEncoding::Utf8)
        );
    }

    #[test]
    fn detects_utf8_bom_and_strips_it_on_decode() {
        let raw = b"\xEF\xBB\xBFone\ntwo\n";
        assert_eq!(detect(raw), Detection::Exact(TextEncoding::Utf8Bom));
        assert_eq!(decode(TextEncoding::Utf8Bom, raw).unwrap(), "one\ntwo\n");
        // An explicit plain UTF-8 choice also treats the BOM as not text.
        assert_eq!(decode(TextEncoding::Utf8, raw).unwrap(), "one\ntwo\n");
        assert_eq!(
            detect(b"\xEF\xBB\xBF"),
            Detection::Exact(TextEncoding::Utf8Bom)
        );
        assert_eq!(decode(TextEncoding::Utf8Bom, b"\xEF\xBB\xBF").unwrap(), "");
    }

    #[test]
    fn utf8_bom_with_invalid_or_control_bytes_is_refused() {
        assert_eq!(detect(b"\xEF\xBB\xBF\xFF"), Detection::InvalidUtf8);
        assert_eq!(detect(b"\xEF\xBB\xBFabc\xC3"), Detection::InvalidUtf8);
        assert_eq!(detect(b"\xEF\xBB\xBFa\x01b"), Detection::Binary);
        assert_eq!(detect(b"\xEF\xBB\xBFa\x7Fb"), Detection::Binary);
    }

    #[test]
    fn detects_utf16_le_and_be_with_bom() {
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("Привет 😀\r\n".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(detect(&le), Detection::Exact(TextEncoding::Utf16LeBom));
        assert_eq!(
            decode(TextEncoding::Utf16LeBom, &le).unwrap(),
            "Привет 😀\r\n"
        );

        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("Привет 😀\r\n".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(detect(&be), Detection::Exact(TextEncoding::Utf16BeBom));
        assert_eq!(
            decode(TextEncoding::Utf16BeBom, &be).unwrap(),
            "Привет 😀\r\n"
        );
        // Explicit BOM-less UTF-16 variants decode with the chosen endianness.
        assert_eq!(
            decode(TextEncoding::Utf16Le, &le[2..]).unwrap(),
            "Привет 😀\r\n"
        );
        assert_eq!(
            decode(TextEncoding::Utf16Be, &be[2..]).unwrap(),
            "Привет 😀\r\n"
        );
        // Explicit choice on BOM bytes also drops the leading U+FEFF.
        assert_eq!(decode(TextEncoding::Utf16Le, &le).unwrap(), "Привет 😀\r\n");
        assert_eq!(decode(TextEncoding::Utf16Be, &be).unwrap(), "Привет 😀\r\n");
    }

    #[test]
    fn bom_only_utf16_files_are_empty_text() {
        assert_eq!(
            detect(&[0xFF, 0xFE]),
            Detection::Exact(TextEncoding::Utf16LeBom)
        );
        assert_eq!(
            detect(&[0xFE, 0xFF]),
            Detection::Exact(TextEncoding::Utf16BeBom)
        );
        assert_eq!(decode(TextEncoding::Utf16LeBom, &[0xFF, 0xFE]).unwrap(), "");
        assert_eq!(decode(TextEncoding::Utf16BeBom, &[0xFE, 0xFF]).unwrap(), "");
    }

    #[test]
    fn invalid_utf16_with_bom_is_binary() {
        // Odd payload length.
        assert_eq!(detect(&[0xFF, 0xFE, 0x41]), Detection::Binary);
        assert_eq!(detect(&[0xFE, 0xFF, 0x00]), Detection::Binary);
        // Lone high surrogate 0xD800 in little-endian.
        assert_eq!(detect(&[0xFF, 0xFE, 0x00, 0xD8]), Detection::Binary);
        // Lone low surrogate 0xDC00 in big-endian.
        assert_eq!(detect(&[0xFE, 0xFF, 0xDC, 0x00]), Detection::Binary);
        // Control character inside valid UTF-16.
        assert_eq!(detect(&[0xFF, 0xFE, 0x01, 0x00]), Detection::Binary);
        assert_eq!(
            decode(TextEncoding::Utf16Le, &[0x00, 0xD8]),
            Err(DecodeError::InvalidUtf16)
        );
        assert_eq!(
            decode(TextEncoding::Utf16Be, &[0xDC, 0x00]),
            Err(DecodeError::InvalidUtf16)
        );
        assert_eq!(
            decode(TextEncoding::Utf16Le, &[0x41]),
            Err(DecodeError::InvalidUtf16)
        );
    }

    #[test]
    fn utf32_boms_are_recognised_as_unsupported() {
        assert_eq!(
            detect(&[0xFF, 0xFE, 0x00, 0x00, 0x41, 0, 0, 0]),
            Detection::Unsupported("UTF-32")
        );
        assert_eq!(
            detect(&[0x00, 0x00, 0xFE, 0xFF, 0, 0, 0, 0x41]),
            Detection::Unsupported("UTF-32")
        );
    }

    #[test]
    fn all_zero_bytes_are_binary() {
        assert_eq!(detect(&[0u8; 8]), Detection::Binary);
        assert_eq!(detect(&[0u8; 2]), Detection::Binary);
        assert_eq!(detect(&[0u8; 4]), Detection::Binary);
    }

    #[test]
    fn bom_less_utf16_limits_are_pinned_and_never_silent() {
        // Cyrillic-heavy BOM-less UTF-16LE: only the ASCII space contributes a
        // NUL, far below the 30% parity-dominance threshold, so the content is
        // refused rather than guessed.
        let cyrillic: Vec<u8> = "Привет мир"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert!(cyrillic.contains(&0));
        assert_eq!(detect(&cyrillic), Detection::Binary);

        // Emoji-only BOM-less UTF-16LE whose low surrogate ends in 0x00
        // (U+DE00) puts NULs at even byte indices, so the parity heuristic
        // considers the opposite endianness. The strict BE decode succeeds as
        // unrelated BMP characters, which is offered only as Confirm with a
        // preview — never opened silently as an exact encoding.
        let emoji_emoji: Vec<u8> = "😀😀".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(emoji_emoji.contains(&0));
        match detect(&emoji_emoji) {
            Detection::Confirm(candidates) => {
                assert_eq!(candidates.len(), 1);
                assert_eq!(candidates[0].encoding, TextEncoding::Utf16Be);
                assert!(!candidates[0].preview.is_empty());
            }
            other => panic!("expected Confirm for emoji-only LE bytes, got {other:?}"),
        }

        // Emoji-only BOM-less UTF-16LE without any NUL byte is not UTF-8. On
        // Windows legacy detection only returns explicit candidates (Confirm),
        // never a silent Exact open; other platforms report invalid UTF-8.
        let emoji_no_nul: Vec<u8> = "😊😊".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(!emoji_no_nul.contains(&0));
        #[cfg(windows)]
        match detect(&emoji_no_nul) {
            Detection::Confirm(candidates) => assert!(!candidates.is_empty()),
            other => panic!("expected explicit legacy candidates, got {other:?}"),
        }
        #[cfg(not(windows))]
        assert_eq!(detect(&emoji_no_nul), Detection::InvalidUtf8);
    }

    #[cfg(windows)]
    #[test]
    fn every_cp1252_undefined_byte_excludes_windows1252_and_keeps_other_candidates() {
        for byte in [0x81u8, 0x8D, 0x8F, 0x90, 0x9D] {
            let raw = [b'a', byte];
            match detect(&raw) {
                Detection::Confirm(candidates) => {
                    assert!(!candidates.is_empty(), "byte {byte:#04X}");
                    assert!(
                        candidates
                            .iter()
                            .all(|candidate| candidate.encoding != TextEncoding::Windows1252),
                        "byte {byte:#04X} must exclude Windows-1252"
                    );
                }
                other => panic!("expected Confirm for byte {byte:#04X}, got {other:?}"),
            }
        }
    }

    #[test]
    fn nul_and_control_bytes_are_binary() {
        assert_eq!(detect(b"hello\0world"), Detection::Binary);
        assert_eq!(detect(b"hello\x01world"), Detection::Binary);
        assert_eq!(detect(b"abc\x7Fdef"), Detection::Binary);
        assert_eq!(detect(b"line\0"), Detection::Binary);
        // Short odd-length NUL runs are not UTF-16.
        assert_eq!(detect(b"H\0i"), Detection::Binary);
        assert_eq!(detect(b"\0"), Detection::Binary);
        // NULs spread across both byte parities are not UTF-16 either.
        assert_eq!(detect(b"A\0\0\0B\0"), Detection::Binary);
    }

    #[test]
    fn plausible_nul_parity_with_invalid_utf16_falls_back_to_binary() {
        // Little-endian NUL parity (odd index 1), but units [0x0041, 0xD841]
        // contain an unpaired surrogate.
        let raw = [0x41, 0x00, 0x41, 0xD8];
        assert_eq!(detect(&raw), Detection::Binary);
    }

    #[test]
    fn bom_less_utf16_le_and_be_require_explicit_confirmation() {
        let text = "Hello, world!\nSecond line — Привет 😀";
        let le: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let be: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        // The heuristic needs NUL dominance; ASCII-heavy text qualifies.
        let ascii = "Hello, world!\nSecond line.";
        let le_ascii: Vec<u8> = ascii.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let be_ascii: Vec<u8> = ascii.encode_utf16().flat_map(u16::to_be_bytes).collect();

        match detect(&le_ascii) {
            Detection::Confirm(candidates) => {
                assert_eq!(candidates.len(), 1);
                assert_eq!(candidates[0].encoding, TextEncoding::Utf16Le);
                assert!(candidates[0].preview.starts_with("Hello, world!"));
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
        match detect(&be_ascii) {
            Detection::Confirm(candidates) => {
                assert_eq!(candidates.len(), 1);
                assert_eq!(candidates[0].encoding, TextEncoding::Utf16Be);
                assert!(candidates[0].preview.starts_with("Hello, world!"));
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
        // Pure ASCII UTF-16 without BOM may also pass the parity heuristic.
        let _ = (le, be);
        // Small case: b"H\0i\0".
        match detect(b"H\0i\0") {
            Detection::Confirm(candidates) => {
                assert_eq!(candidates.len(), 1);
                assert_eq!(candidates[0].encoding, TextEncoding::Utf16Le);
                assert_eq!(candidates[0].preview, "Hi");
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
    }

    #[cfg(windows)]
    #[test]
    fn cp1251_bytes_are_ranked_first_for_cyrillic_text() {
        let raw = b"\xCF\xF0\xE8\xE2\xE5\xF2";
        match detect(raw) {
            Detection::Confirm(candidates) => {
                assert_eq!(
                    candidates.iter().map(|c| c.encoding).collect::<Vec<_>>(),
                    vec![
                        TextEncoding::Windows1251,
                        TextEncoding::Cp866,
                        TextEncoding::Koi8R,
                        TextEncoding::Windows1252,
                    ]
                );
                assert_eq!(candidates[0].preview, "Привет");
                assert!(!candidates[1].preview.is_empty());
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
        assert_eq!(decode(TextEncoding::Windows1251, raw).unwrap(), "Привет");
    }

    #[cfg(windows)]
    #[test]
    fn cp1252_bytes_are_ranked_first_for_western_text() {
        let raw = b"Caf\xE9 na\xEFve";
        match detect(raw) {
            Detection::Confirm(candidates) => {
                assert_eq!(candidates[0].encoding, TextEncoding::Windows1252);
                assert_eq!(candidates[0].preview, "Café naïve");
                assert_eq!(candidates.len(), 4);
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
        assert_eq!(
            decode(TextEncoding::Windows1252, raw).unwrap(),
            "Café naïve"
        );
    }

    #[cfg(windows)]
    #[test]
    fn cp1252_undefined_bytes_invalidate_the_cp1252_candidate() {
        // 0x81 is undefined in Windows-1252 and maps to a C1 control.
        let raw = b"Caf\xE9 \x81";
        match detect(raw) {
            Detection::Confirm(candidates) => {
                assert!(
                    candidates
                        .iter()
                        .all(|c| c.encoding != TextEncoding::Windows1252)
                );
                assert!(!candidates.is_empty());
            }
            other => panic!("expected Confirm without Windows-1252, got {other:?}"),
        }
        // CP1251 0x98 is the other undefined byte that becomes U+0098.
        let raw = b"\xCF\xF0\xE8\x98";
        match detect(raw) {
            Detection::Confirm(candidates) => {
                assert!(
                    candidates
                        .iter()
                        .all(|c| c.encoding != TextEncoding::Windows1251)
                );
            }
            other => panic!("expected Confirm without Windows-1251, got {other:?}"),
        }
    }

    #[cfg(windows)]
    #[test]
    fn legacy_bytes_with_ascii_controls_are_binary() {
        assert_eq!(detect(b"\xCF\xF0\x01"), Detection::Binary);
        assert_eq!(detect(b"\xCF\xF0\x7F"), Detection::Binary);
        // 0x81 is a valid CP1251/CP866/KOI8-R letter but a C1 control in
        // CP1252, so candidates remain without Windows-1252.
        let only_controls = vec![0x81u8; 6];
        match detect(&only_controls) {
            Detection::Confirm(candidates) => {
                assert!(
                    candidates
                        .iter()
                        .all(|c| c.encoding != TextEncoding::Windows1252)
                );
            }
            other => panic!("expected Confirm, got {other:?}"),
        }
    }

    #[cfg(windows)]
    #[test]
    fn legacy_decode_returns_control_characters_for_undefined_bytes() {
        // The control gate lives in file_io/detection, not in `decode`.
        assert_eq!(
            decode(TextEncoding::Windows1252, &[0x81]).unwrap(),
            "\u{0081}"
        );
        assert_eq!(
            decode(TextEncoding::Windows1251, &[0x98]).unwrap(),
            "\u{0098}"
        );
        assert_eq!(decode(TextEncoding::Windows1251, b"").unwrap(), "");
    }

    #[cfg(not(windows))]
    #[test]
    fn legacy_encodings_are_unsupported_off_windows() {
        assert_eq!(
            decode(TextEncoding::Windows1251, b"\xCF\xF0"),
            Err(DecodeError::UnsupportedPlatform)
        );
        let report = encode(TextEncoding::Cp866, "abc", LineEnding::Lf).unwrap_err();
        assert_eq!(report.encoding, TextEncoding::Cp866);
        assert_eq!(report.count, 3);
        assert_eq!(report.samples, vec!['a', 'b', 'c']);
        assert_eq!(detect(b"\xCF\xF0"), Detection::InvalidUtf8);
    }

    #[test]
    fn decode_rejects_invalid_utf8() {
        assert_eq!(
            decode(TextEncoding::Utf8, &[0xFF]),
            Err(DecodeError::InvalidUtf8)
        );
        assert_eq!(
            decode(TextEncoding::Utf8Bom, b"\xEF\xBB\xBF\xC3"),
            Err(DecodeError::InvalidUtf8)
        );
        assert_eq!(decode(TextEncoding::Utf8, b"ok").unwrap(), "ok");
    }

    #[test]
    fn encode_writes_requested_line_endings_and_boms() {
        let text = "a\nb\n";
        assert_eq!(
            encode(TextEncoding::Utf8, text, LineEnding::Lf).unwrap(),
            b"a\nb\n"
        );
        assert_eq!(
            encode(TextEncoding::Utf8, text, LineEnding::Crlf).unwrap(),
            b"a\r\nb\r\n"
        );
        assert_eq!(
            encode(TextEncoding::Utf8, "a\r\nb\rc", LineEnding::Lf).unwrap(),
            b"a\nb\nc"
        );
        assert_eq!(
            encode(TextEncoding::Utf8Bom, "hi", LineEnding::Lf).unwrap(),
            b"\xEF\xBB\xBFhi"
        );
        assert_eq!(
            encode(TextEncoding::Utf8Bom, "", LineEnding::Lf).unwrap(),
            b"\xEF\xBB\xBF"
        );
        assert_eq!(
            encode(TextEncoding::Utf16LeBom, "a\n", LineEnding::Lf).unwrap(),
            b"\xFF\xFEa\0\n\0"
        );
        assert_eq!(
            encode(TextEncoding::Utf16BeBom, "a\n", LineEnding::Lf).unwrap(),
            b"\xFE\xFF\0a\0\n"
        );
        assert_eq!(
            encode(TextEncoding::Utf16Le, "a\n", LineEnding::Lf).unwrap(),
            b"a\0\n\0"
        );
        assert_eq!(
            encode(TextEncoding::Utf16Be, "a\n", LineEnding::Lf).unwrap(),
            b"\0a\0\n"
        );
    }

    #[test]
    fn utf16_encode_roundtrips_emoji_and_cyrillic_line_endings() {
        let text = "Привет 😀\nвторая строка\n";
        for encoding in [
            TextEncoding::Utf16LeBom,
            TextEncoding::Utf16BeBom,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be,
        ] {
            let bytes = encode(encoding, text, LineEnding::Crlf).unwrap();
            assert_eq!(bytes, encode(encoding, text, LineEnding::Crlf).unwrap());
            let decoded = decode(encoding, &bytes).unwrap();
            assert_eq!(decoded, "Привет 😀\r\nвторая строка\r\n");
        }
    }

    #[test]
    fn utf8_roundtrip_preserves_leading_bom_character_in_text() {
        let text = "\u{FEFF}visible\n";
        let bytes = encode(TextEncoding::Utf8Bom, text, LineEnding::Lf).unwrap();
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        assert_eq!(decode(TextEncoding::Utf8Bom, &bytes).unwrap(), text);
    }

    #[cfg(windows)]
    #[test]
    fn legacy_encodings_roundtrip_known_bytes() {
        let cp1251 = encode(
            TextEncoding::Windows1251,
            "Привет, мир! № ёЁ",
            LineEnding::Lf,
        )
        .unwrap();
        assert_eq!(
            cp1251,
            b"\xCF\xF0\xE8\xE2\xE5\xF2\x2C\x20\xEC\xE8\xF0\x21\x20\xB9\x20\xB8\xA8"
        );
        assert_eq!(
            decode(TextEncoding::Windows1251, &cp1251).unwrap(),
            "Привет, мир! № ёЁ"
        );
        assert_eq!(
            encode(TextEncoding::Windows1251, "€", LineEnding::Lf).unwrap(),
            b"\x88"
        );

        let cp1252 = encode(
            TextEncoding::Windows1252,
            "Café € naïve — “quotes”",
            LineEnding::Lf,
        )
        .unwrap();
        assert_eq!(
            cp1252,
            b"\x43\x61\x66\xE9\x20\x80\x20\x6E\x61\xEF\x76\x65\x20\x97\x20\x93\x71\x75\x6F\x74\x65\x73\x94"
        );
        assert_eq!(
            decode(TextEncoding::Windows1252, &cp1252).unwrap(),
            "Café € naïve — “quotes”"
        );

        let cp866 = encode(TextEncoding::Cp866, "Привет, мир! ─│┌┐", LineEnding::Lf).unwrap();
        assert_eq!(
            cp866,
            b"\x8F\xE0\xA8\xA2\xA5\xE2\x2C\x20\xAC\xA8\xE0\x21\x20\xC4\xB3\xDA\xBF"
        );
        assert_eq!(
            decode(TextEncoding::Cp866, &cp866).unwrap(),
            "Привет, мир! ─│┌┐"
        );

        let koi8 = encode(TextEncoding::Koi8R, "Привет, мир! ёЁ", LineEnding::Lf).unwrap();
        assert_eq!(
            koi8,
            b"\xF0\xD2\xC9\xD7\xC5\xD4\x2C\x20\xCD\xC9\xD2\x21\x20\xA3\xB3"
        );
        assert_eq!(
            decode(TextEncoding::Koi8R, &koi8).unwrap(),
            "Привет, мир! ёЁ"
        );
    }

    #[cfg(windows)]
    #[test]
    fn legacy_line_endings_are_rewritten() {
        let bytes = encode(TextEncoding::Windows1251, "а\r\nб\rв\n", LineEnding::Crlf).unwrap();
        // CRLF output: each break becomes 0D 0A.
        assert_eq!(
            decode(TextEncoding::Windows1251, &bytes).unwrap(),
            "а\r\nб\r\nв\r\n"
        );
        let lf = encode(TextEncoding::Windows1251, "а\r\nб", LineEnding::Lf).unwrap();
        assert_eq!(decode(TextEncoding::Windows1251, &lf).unwrap(), "а\nб");
    }

    #[cfg(windows)]
    #[test]
    fn unrepresentable_characters_are_counted_and_sampled_in_order() {
        let report = encode(TextEncoding::Windows1252, "Привет", LineEnding::Lf).unwrap_err();
        assert_eq!(report.encoding, TextEncoding::Windows1252);
        assert_eq!(report.count, 6);
        assert_eq!(report.samples, vec!['П', 'р', 'и']);

        // Duplicates are counted but sampled only once.
        let report = encode(TextEncoding::Windows1252, "ЖжЖжЖ", LineEnding::Lf).unwrap_err();
        assert_eq!(report.count, 5);
        assert_eq!(report.samples, vec!['Ж', 'ж']);

        let report =
            encode(TextEncoding::Windows1252, "aЖbжcあdあe😀f", LineEnding::Lf).unwrap_err();
        assert_eq!(report.count, 5);
        assert_eq!(report.samples, vec!['Ж', 'ж', 'あ']);

        // CP1251 represents € and Cyrillic but not CJK or emoji.
        let report = encode(TextEncoding::Windows1251, "€あ😀", LineEnding::Lf).unwrap_err();
        assert_eq!(report.encoding, TextEncoding::Windows1251);
        assert_eq!(report.count, 2);
        assert_eq!(report.samples, vec!['あ', '😀']);

        // KOI8-R has no number sign (№).
        let report = encode(TextEncoding::Koi8R, "№", LineEnding::Lf).unwrap_err();
        assert_eq!(report.encoding, TextEncoding::Koi8R);
        assert_eq!(report.count, 1);
        assert_eq!(report.samples, vec!['№']);

        // CP866 cannot store the euro sign.
        let report = encode(TextEncoding::Cp866, "€", LineEnding::Lf).unwrap_err();
        assert_eq!(report.count, 1);
        assert_eq!(report.samples, vec!['€']);
    }

    #[cfg(windows)]
    #[test]
    fn representable_legacy_text_succeeds() {
        assert_eq!(
            encode(TextEncoding::Windows1252, "Hello, world!", LineEnding::Lf).unwrap(),
            b"Hello, world!"
        );
        assert_eq!(
            encode(TextEncoding::Windows1251, "", LineEnding::Lf).unwrap(),
            Vec::<u8>::new()
        );
        // Allowed whitespace controls stay representable.
        assert_eq!(
            encode(TextEncoding::Windows1251, "a\tb\x0C", LineEnding::Lf).unwrap(),
            b"a\tb\x0C"
        );
    }

    #[cfg(windows)]
    #[test]
    fn legacy_encoding_never_maps_c1_controls_to_undefined_bytes() {
        let report = encode(TextEncoding::Windows1251, "a\u{0098}b", LineEnding::Lf).unwrap_err();
        assert_eq!(report.encoding, TextEncoding::Windows1251);
        assert_eq!(report.count, 1);
        assert_eq!(report.samples, vec!['\u{0098}']);

        for ch in ['\u{0081}', '\u{008D}', '\u{008F}', '\u{0090}', '\u{009D}'] {
            let report =
                encode(TextEncoding::Windows1252, &format!("x{ch}"), LineEnding::Lf).unwrap_err();
            assert_eq!(report.encoding, TextEncoding::Windows1252, "char {ch:?}");
            assert_eq!(report.count, 1, "char {ch:?}");
            assert_eq!(report.samples, vec![ch], "char {ch:?}");
        }
    }

    #[test]
    fn format_sample_quotes_printable_and_escapes_special_characters() {
        assert_eq!(format_sample('Ж'), "'Ж'");
        assert_eq!(format_sample('😀'), "'😀'");
        assert_eq!(format_sample('\t'), "U+0009");
        assert_eq!(format_sample('\n'), "U+000A");
        assert_eq!(format_sample(' '), "U+0020");
        assert_eq!(format_sample('\u{00A0}'), "U+00A0");
        assert_eq!(format_sample('\u{0098}'), "U+0098");
        assert_eq!(format_sample('\u{FEFF}'), "U+FEFF");
        assert_eq!(format_sample('\x7F'), "U+007F");
    }

    #[test]
    fn preview_line_picks_first_non_empty_trimmed_line_and_truncates() {
        assert_eq!(preview_line(""), "");
        assert_eq!(preview_line("   \n\t\n"), "");
        assert_eq!(preview_line("\n\n  Привет, мир!  \nsecond"), "Привет, мир!");
        let long = "я".repeat(100);
        let picked = preview_line(&format!("\n{long}\n"));
        assert_eq!(picked.chars().count(), PREVIEW_LINE_MAX_CHARS);
        assert!(picked.chars().all(|c| c == 'я'));
        // Multi-byte characters are truncated on a character boundary.
        let emoji = "😀".repeat(80);
        let picked = preview_line(&emoji);
        assert_eq!(picked.chars().count(), PREVIEW_LINE_MAX_CHARS);
    }

    #[test]
    fn previews_sanitize_controls_and_keep_line_breaks() {
        let raw = "a\tb\nc";
        assert_eq!(
            decode_utf16_if_text(
                &raw.encode_utf16()
                    .flat_map(u16::to_le_bytes)
                    .collect::<Vec<_>>(),
                false
            ),
            Some("a\tb\nc".to_string())
        );
        // Candidate previews are built from decoded text with controls mapped
        // to spaces, except newlines which are kept for line extraction.
        let preview = make_preview("a\tb\r\nc\u{0085}d\u{FEFF}e");
        assert_eq!(preview, "a b\nc d e");
        let long = "x".repeat(PREVIEW_MAX_CHARS + 50);
        assert_eq!(make_preview(&long).chars().count(), PREVIEW_MAX_CHARS);
    }

    #[test]
    fn detection_candidate_equality_and_preview_line_work_together() {
        let first = candidate(TextEncoding::Utf8);
        assert_eq!(first.clone(), first);
        let detection = Detection::Confirm(vec![first]);
        assert_eq!(detection.clone(), detection);
        assert_ne!(Detection::Binary, Detection::InvalidUtf8);
    }
}
