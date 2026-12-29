//! Literal find and replace over UTF-8 text (no GPUI and no file I/O).
//!
//! The matcher is deliberately literal: the query is never compiled as a
//! regular expression, so metacharacters such as `.`, `*`, `[` and `(` only
//! match themselves. Matches are non-overlapping and found left to right.
//!
//! Case-insensitive search folds both sides with [`char::to_lowercase`] and
//! maps folded byte offsets back to the original text. Lowercase expansion
//! can turn one original character into several folded characters (for example
//! `İ` -> `i` + combining dot above); a match that starts or ends inside such
//! an expansion covers the whole original character, so returned ranges are
//! always valid character boundaries of the original text. This is
//! context-free lowercase folding, not full Unicode case folding:
//!
//! - `ß` (and `ẞ`) fold to `ß`, not to `ss`, so `STRASSE` does not match
//!   `Straße` case-insensitively.
//! - Greek final sigma `ς` stays `ς`, so `ΟΣ` does not match `ος`.
//! - Whole-word boundaries treat only [`char::is_alphanumeric`] or `_` as word
//!   characters; combining marks are not alphanumeric, so a letter followed by
//!   a combining mark is treated like two characters at the word boundary.

use std::ops::Range;

/// Maximum number of match ranges stored by [`find_all`].
///
/// `total` still counts every match found; navigation and counters use the
/// stored ranges, so documents with more than this many matches can be
/// navigated only through the first [`MAX_STORED_MATCHES`] matches. Replace
/// operations use a separate single pass and are not affected by the cap.
pub const MAX_STORED_MATCHES: usize = 200_000;

/// Bookkeeping for a pending find search.
///
/// `generation` tags every search request. Whenever the document text changes
/// (typing, Replace one/Replace All, programmatic `set_value` reloads or
/// recovery restores), [`FindInvalidation::on_text_changed`] advances the
/// generation and clears `searching`, pending navigation/reveal flags and any
/// anchor override. A background search or debounce timer that captured an
/// older generation must then ignore its result: applying it is never valid
/// because its snapshot no longer matches the document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindInvalidation {
    /// Generation of the current search request or applied result.
    pub generation: u64,
    /// Cached matches no longer reflect the current text, query or options.
    pub dirty: bool,
    /// A background search is in flight for `generation`.
    pub searching: bool,
    /// The next applied result should select/reveal even while the panel is
    /// closed (large-document F3/Shift+F3).
    pub reveal_on_result: bool,
    /// Direction requested by a navigation-triggered background search.
    pub nav_forward: Option<bool>,
    /// Byte offset overriding the previous-match anchor for the next result
    /// (set after Replace one/Replace All).
    pub anchor_override: Option<usize>,
}

impl FindInvalidation {
    /// Advances the generation for a new search or optimistic mutation and
    /// returns the new value. In-flight results tagged with the old generation
    /// become stale.
    pub fn bump_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    /// Applies the text-change invalidation rule: bump the generation, mark
    /// cached matches dirty, clear `searching`, and drop pending
    /// navigation/reveal/anchor work. No in-flight background result captured
    /// under the previous generation may be applied afterwards. Callers may
    /// schedule a fresh recompute only when the find panel is open.
    pub fn on_text_changed(&mut self) {
        self.bump_generation();
        self.dirty = true;
        self.searching = false;
        self.reveal_on_result = false;
        self.nav_forward = None;
        self.anchor_override = None;
    }
}

/// Matching options for [`find_all`] and [`replace_all_plan`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    /// Match letter case exactly. Defaults to `false` (case-insensitive).
    pub case_sensitive: bool,
    /// Require the match not to be adjacent to another word character.
    pub whole_word: bool,
}

/// One literal match as UTF-8 byte offsets into the original text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchRange {
    /// Start byte offset (inclusive, always a character boundary).
    pub start: usize,
    /// End byte offset (exclusive, always a character boundary).
    pub end: usize,
}

/// Result of [`find_all`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FindResult {
    /// Stored matches in ascending order, capped at [`MAX_STORED_MATCHES`].
    pub ranges: Vec<MatchRange>,
    /// Total number of matches found, including matches beyond the cap.
    pub total: usize,
    /// Whether `total` exceeds the number of ranges stored in `ranges`.
    pub truncated: bool,
}

/// Finds every literal occurrence of `query` in `text`.
///
/// An empty query never matches. Matches are non-overlapping and returned in
/// ascending order. See the module documentation for the Unicode, whole-word
/// and storage-cap rules.
pub fn find_all(text: &str, query: &str, opts: FindOptions) -> FindResult {
    let mut result = FindResult::default();
    if query.is_empty() {
        return result;
    }
    scan_matches(text, query, opts, |range| {
        result.total += 1;
        if result.ranges.len() < MAX_STORED_MATCHES {
            result.ranges.push(range);
        } else {
            result.truncated = true;
        }
    });
    result
}

/// Plans a Replace All on `text`: returns the complete new text and the number
/// of replacements made.
///
/// The replacement is built in a single pass over the original text, so
/// replacement text that itself contains the query is never searched again.
/// An empty query replaces nothing and returns a copy of `text`. There is no
/// stored-range cap: every match is replaced and counted.
pub fn replace_all_plan(
    text: &str,
    query: &str,
    replacement: &str,
    opts: FindOptions,
) -> (String, usize) {
    if query.is_empty() {
        return (text.to_string(), 0);
    }
    let mut output = String::with_capacity(text.len());
    let mut last_end = 0usize;
    let mut count = 0usize;
    scan_matches(text, query, opts, |range| {
        if range.start < last_end || range.end <= range.start {
            return;
        }
        output.push_str(&text[last_end..range.start]);
        output.push_str(replacement);
        last_end = range.end;
        count += 1;
    });
    if count == 0 {
        return (text.to_string(), 0);
    }
    output.push_str(&text[last_end..]);
    (output, count)
}

/// Index of the match to select when moving forward or backward from the
/// current match index, wrapping at both ends.
///
/// Returns `None` when there are no matches. With no current match, forward
/// navigation starts at the first match and backward navigation at the last.
/// An out-of-range current index is clamped to the last match first.
pub fn next_index(current: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match current {
        None => Some(if forward { 0 } else { len - 1 }),
        Some(index) => {
            let index = index.min(len - 1);
            Some(if forward {
                (index + 1) % len
            } else {
                (index + len - 1) % len
            })
        }
    }
}

/// Index of the first match whose start offset is at or after `offset`,
/// wrapping to the first match when no stored match starts at or after it.
///
/// Returns `None` for an empty range list.
pub fn first_at_or_after(ranges: &[MatchRange], offset: usize) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    let index = ranges.partition_point(|range| range.start < offset);
    Some(if index < ranges.len() { index } else { 0 })
}

/// Index of the closest match to `offset` in the given direction, wrapping.
///
/// Forward picks the first match starting at or after `offset` (see
/// [`first_at_or_after`]); backward picks the last match starting strictly
/// before `offset`, wrapping to the last match when `offset` is at or before
/// the first match. Returns `None` for an empty range list.
pub fn nearest_index(ranges: &[MatchRange], offset: usize, forward: bool) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    if forward {
        first_at_or_after(ranges, offset)
    } else {
        let index = ranges.partition_point(|range| range.start < offset);
        Some(if index == 0 {
            ranges.len() - 1
        } else {
            index - 1
        })
    }
}

/// Index chosen when navigating relative to a previous match during a
/// recompute that invalidated the cached match positions.
///
/// Forward picks the first match starting at or after `previous.end`, wrapping
/// to the first match. Backward picks the last match ending at or before
/// `previous.start` (strictly before the previous match; adjacent matches that
/// touch its start are still before it), wrapping to the last match. With no
/// previous match, forward picks the first match and backward the last match.
pub fn next_after_previous(
    ranges: &[MatchRange],
    previous: Option<MatchRange>,
    forward: bool,
) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    let Some(previous) = previous else {
        return Some(if forward { 0 } else { ranges.len() - 1 });
    };
    if forward {
        let index = ranges.partition_point(|range| range.start < previous.end);
        Some(if index < ranges.len() { index } else { 0 })
    } else {
        let count = ranges.partition_point(|range| range.end <= previous.start);
        Some(if count == 0 {
            ranges.len() - 1
        } else {
            count - 1
        })
    }
}

/// Target match after a navigation-triggered recompute: relative to the
/// previous current match when one was cached, otherwise relative to the
/// caret (`cursor`): forward uses [`first_at_or_after`], backward uses
/// [`nearest_index`] with the same wrap rules as next/previous navigation.
pub fn navigation_target_index(
    ranges: &[MatchRange],
    previous: Option<MatchRange>,
    cursor: usize,
    forward: bool,
) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    match previous {
        Some(previous) => next_after_previous(ranges, Some(previous), forward),
        None if forward => first_at_or_after(ranges, cursor),
        None => nearest_index(ranges, cursor, false),
    }
}

/// Target match for a Replace one fresh scan.
///
/// An explicit `anchor_override` (set after the previous replacement to the
/// byte offset just past the inserted replacement) wins: the first match
/// starting at or after it is chosen, wrapping to the first match. Otherwise
/// the previous match is reused when it still exists in `ranges`, else the
/// first match starting at or after the previous start, else the first match
/// at or after `cursor`.
pub fn replace_target_index(
    ranges: &[MatchRange],
    anchor_override: Option<usize>,
    previous: Option<MatchRange>,
    cursor: usize,
) -> Option<usize> {
    if ranges.is_empty() {
        return None;
    }
    if let Some(anchor) = anchor_override {
        return first_at_or_after(ranges, anchor);
    }
    if let Some(previous) = previous {
        if let Some(index) = ranges.iter().position(|range| *range == previous) {
            return Some(index);
        }
        return first_at_or_after(ranges, previous.start);
    }
    first_at_or_after(ranges, cursor)
}

/// Whether `range` is still a valid literal match of `query` in `text` under
/// `opts`. Used by the Replace one fast path to validate a cached range
/// without rescanning the whole document.
pub fn cached_match_is_valid(
    text: &str,
    range: MatchRange,
    query: &str,
    opts: FindOptions,
) -> bool {
    if query.is_empty() || range.start >= range.end || range.end > text.len() {
        return false;
    }
    if !text.is_char_boundary(range.start) || !text.is_char_boundary(range.end) {
        return false;
    }
    if opts.whole_word && !has_word_boundaries(text, range.start, range.end) {
        return false;
    }
    let Some(slice) = text.get(range.start..range.end) else {
        return false;
    };
    let single = FindOptions {
        case_sensitive: opts.case_sensitive,
        whole_word: false,
    };
    let matches = find_all(slice, query, single);
    matches
        .ranges
        .first()
        .is_some_and(|first| first.start == 0 && first.end == slice.len())
}

/// Visible display-row span for a viewport of `viewport_height` pixels at
/// `current_scroll_y` (non-positive when scrolled down, one row is
/// `line_height` pixels).
///
/// `total_rows` is `DisplayMap::display_row_count()`. The engine's
/// `visible_row_range()` is a padded buffer-line prefetch range, so the
/// viewport is computed directly from the scroll offset and height instead:
/// wrapping only makes display rows shorter units, never wider ones.
pub fn display_viewport(
    current_scroll_y: f64,
    viewport_height: f64,
    line_height: f64,
    total_rows: usize,
) -> Range<usize> {
    if total_rows == 0
        || !current_scroll_y.is_finite()
        || !viewport_height.is_finite()
        || !line_height.is_finite()
        || line_height <= 0.0
        || viewport_height <= 0.0
    {
        return 0..0;
    }
    let scrolled = (-current_scroll_y).max(0.0);
    let first = (scrolled / line_height).floor();
    let first = if first.is_finite() {
        (first.max(0.0) as usize).min(total_rows)
    } else {
        0
    };
    let rows = (viewport_height / line_height).ceil().max(1.0);
    let rows = if rows.is_finite() {
        (rows as usize).max(1)
    } else {
        1
    };
    first..(first.saturating_add(rows).min(total_rows))
}

/// Computes a new vertical scroll offset so `target_row` becomes visible with
/// at least `margin_rows` rows of clearance inside the viewport.
///
/// `visible_start..visible_end` are the currently visible display rows (end
/// exclusive, see [`display_viewport`]), `line_height` is one row in pixels,
/// and `current_scroll_y` uses the editor's convention of non-positive values
/// when scrolling down (0 is the top of the document).
/// Returns `None` when the target already lies within the safe interior, when
/// the viewport is too small to keep the margin (`<= 2 * margin_rows` rows),
/// when the inputs are invalid, or when no scroll change is needed.
pub fn reveal_scroll(
    current_scroll_y: f64,
    visible_start: usize,
    visible_end: usize,
    target_row: usize,
    line_height: f64,
    margin_rows: usize,
) -> Option<f64> {
    if !current_scroll_y.is_finite() || !line_height.is_finite() || line_height <= 0.0 {
        return None;
    }
    if visible_end <= visible_start {
        return None;
    }
    let visible_count = visible_end - visible_start;
    if visible_count <= margin_rows.saturating_mul(2) {
        return None;
    }
    let safe_start = visible_start + margin_rows;
    let safe_end = visible_end - 1 - margin_rows;
    if target_row >= safe_start && target_row <= safe_end {
        return None;
    }
    let new_top = if target_row < safe_start {
        // Keep the target `margin_rows` rows below the top edge, clamped to
        // the start of the document.
        target_row.saturating_sub(margin_rows)
    } else {
        // Keep the target `margin_rows` rows above the bottom edge.
        target_row - (visible_count - 1 - margin_rows)
    };
    let delta_rows = new_top as f64 - visible_start as f64;
    let new_scroll_y = (current_scroll_y - delta_rows * line_height).min(0.0);
    if new_scroll_y == current_scroll_y {
        None
    } else {
        Some(new_scroll_y)
    }
}

/// Extracts the query prefill for a single-line text selection.
///
/// Returns `None` for an empty selection, a selection containing a line break
/// (`\n` or `\r`) or a tab (`\t`; single-line fields drop tabs), or a
/// selection longer than 256 characters. The selected text is returned
/// exactly, without trimming spaces. `selected` is clamped to `text` and to
/// character boundaries first.
pub fn selection_prefill(text: &str, selected: Range<usize>) -> Option<String> {
    if selected.is_empty() {
        return None;
    }
    let range = clamp_range_to_text(text, selected);
    if range.is_empty() {
        return None;
    }
    let slice = text.get(range)?;
    if slice.is_empty() || slice.chars().any(|c| c == '\n' || c == '\r' || c == '\t') {
        return None;
    }
    if slice.chars().count() > 256 {
        return None;
    }
    Some(slice.to_string())
}

/// Removes characters single-line find/replace fields do not accept (`\t`,
/// `\r`, `\n`) so the stored query/replacement text and the visible field
/// value always agree. Spaces and all other Unicode characters are kept.
pub fn single_line_field_text(text: &str) -> String {
    text.chars()
        .filter(|&c| c != '\t' && c != '\r' && c != '\n')
        .collect()
}

/// Clamps `range` to `text` and to character boundaries, returning a sorted,
/// valid range. Used to restore a selection after the whole text was replaced.
pub fn clamp_range_to_text(text: &str, range: Range<usize>) -> Range<usize> {
    let len = text.len();
    let mut start = range.start.min(range.end).min(len);
    let mut end = range.end.max(range.start).min(len);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    while end < len && !text.is_char_boundary(end) {
        end += 1;
    }
    if end < start {
        end = start;
    }
    start..end
}

/// Whether `c` counts as a word character for whole-word matching.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether the match at `start..end` is not adjacent to a word character.
fn has_word_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before_ok = text[..start]
        .chars()
        .next_back()
        .is_none_or(|c| !is_word_char(c));
    let after_ok = text[end..].chars().next().is_none_or(|c| !is_word_char(c));
    before_ok && after_ok
}

/// Invokes `on_match` for every match in ascending order.
fn scan_matches(text: &str, query: &str, opts: FindOptions, mut on_match: impl FnMut(MatchRange)) {
    if query.is_empty() {
        return;
    }
    if opts.case_sensitive {
        for (start, matched) in text.match_indices(query) {
            let end = start + matched.len();
            if opts.whole_word && !has_word_boundaries(text, start, end) {
                continue;
            }
            on_match(MatchRange { start, end });
        }
        return;
    }

    let (folded_text, specials) = fold_with_map(text);
    let folded_query: String = query.chars().flat_map(|c| c.to_lowercase()).collect();
    if folded_query.is_empty() {
        return;
    }
    let mut last_end = 0usize;
    for (folded_start, matched) in folded_text.match_indices(&folded_query) {
        let folded_end = folded_start + matched.len();
        let start = map_folded_start(folded_start, &specials);
        let end = map_folded_end(folded_end, &specials);
        // Two folded matches that fall inside the same expanded original
        // character map to the same original range; keep only the first, and
        // never emit ranges that overlap an accepted match.
        if start < last_end || end <= start {
            continue;
        }
        if opts.whole_word && !has_word_boundaries(text, start, end) {
            continue;
        }
        last_end = end;
        on_match(MatchRange { start, end });
    }
}

/// A character whose lowercase form is not a same-length single character, so
/// folded offsets after it are shifted or fall inside its expansion.
struct FoldSpecial {
    folded_start: usize,
    folded_end: usize,
    orig_start: usize,
    orig_end: usize,
    /// Folded bytes minus original bytes for all specials up to and including
    /// this one.
    cum_delta_after: isize,
}

/// Builds the lowercase-folded text and the sparse offset mapping for the
/// characters whose folding changes byte length or character count.
fn fold_with_map(text: &str) -> (String, Vec<FoldSpecial>) {
    let mut folded = String::with_capacity(text.len());
    let mut specials = Vec::new();
    let mut cum_delta: isize = 0;
    for (orig_start, ch) in text.char_indices() {
        let orig_end = orig_start + ch.len_utf8();
        let folded_start = folded.len();
        let mut lowered_count = 0usize;
        for lower in ch.to_lowercase() {
            folded.push(lower);
            lowered_count += 1;
        }
        let folded_end = folded.len();
        if lowered_count != 1 || folded_end - folded_start != ch.len_utf8() {
            let delta = (folded_end - folded_start) as isize - (orig_end - orig_start) as isize;
            cum_delta += delta;
            specials.push(FoldSpecial {
                folded_start,
                folded_end,
                orig_start,
                orig_end,
                cum_delta_after: cum_delta,
            });
        }
    }
    (folded, specials)
}

fn apply_fold_delta(offset: usize, delta: isize) -> usize {
    let adjusted = (offset as isize) - delta;
    if adjusted <= 0 { 0 } else { adjusted as usize }
}

fn map_folded_start(offset: usize, specials: &[FoldSpecial]) -> usize {
    let index = specials.partition_point(|special| special.folded_end <= offset);
    if let Some(special) = specials.get(index)
        && special.folded_start < offset
        && offset < special.folded_end
    {
        return special.orig_start;
    }
    let delta = if index == 0 {
        0
    } else {
        specials[index - 1].cum_delta_after
    };
    apply_fold_delta(offset, delta)
}

fn map_folded_end(offset: usize, specials: &[FoldSpecial]) -> usize {
    let index = specials.partition_point(|special| special.folded_end <= offset);
    if let Some(special) = specials.get(index)
        && special.folded_start < offset
        && offset < special.folded_end
    {
        return special.orig_end;
    }
    let delta = if index == 0 {
        0
    } else {
        specials[index - 1].cum_delta_after
    };
    apply_fold_delta(offset, delta)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn insensitive() -> FindOptions {
        FindOptions::default()
    }

    fn sensitive() -> FindOptions {
        FindOptions {
            case_sensitive: true,
            whole_word: false,
        }
    }

    fn whole_word() -> FindOptions {
        FindOptions {
            case_sensitive: false,
            whole_word: true,
        }
    }

    fn starts(result: &FindResult) -> Vec<usize> {
        result.ranges.iter().map(|range| range.start).collect()
    }

    fn slices<'a>(text: &'a str, result: &FindResult) -> Vec<&'a str> {
        result
            .ranges
            .iter()
            .map(|range| &text[range.start..range.end])
            .collect()
    }

    fn assert_valid_boundaries(text: &str, result: &FindResult) {
        for range in &result.ranges {
            assert!(range.start <= range.end, "start must not follow end");
            assert!(text.is_char_boundary(range.start));
            assert!(text.is_char_boundary(range.end));
        }
    }

    #[test]
    fn empty_query_never_matches_and_empty_replacement_is_allowed() {
        let result = find_all("abc", "", insensitive());
        assert_eq!(result, FindResult::default());
        assert!(find_all("", "", sensitive()).ranges.is_empty());
        let (text, count) = replace_all_plan("abc", "", "x", insensitive());
        assert_eq!((text.as_str(), count), ("abc", 0));
        let (text, count) = replace_all_plan("aaa", "a", "", sensitive());
        assert_eq!((text.as_str(), count), ("", 3));
    }

    #[test]
    fn metacharacters_are_literal() {
        let text = "a.b*c[d](e)? + {2,3} \\ ^ $ |";
        for query in [
            ".", "*", "[", "]", "(", ")", "?", "+", "{", "}", "\\", "^", "$", "|",
        ] {
            let result = find_all(text, query, sensitive());
            assert_eq!(result.total, 1, "query {query:?}");
            assert_eq!(slices(text, &result), vec![query]);
        }
        let dot = find_all("a.b ab", ".", sensitive());
        assert_eq!(dot.total, 1);
        assert_eq!(slices("a.b ab", &dot), vec!["."]);
        let star = find_all("abc", "a.c", sensitive());
        assert_eq!(star.total, 0, "dot in query must not match any character");
        let (replaced, count) = replace_all_plan(text, ".", "!", sensitive());
        assert_eq!(count, 1);
        assert!(replaced.starts_with("a!b*c[d](e)?"));
    }

    #[test]
    fn case_sensitive_matches_exact_case_only() {
        let text = "Foo foo FOO foo";
        let result = find_all(text, "foo", sensitive());
        assert_eq!(result.total, 2);
        assert_eq!(slices(text, &result), vec!["foo", "foo"]);
        assert_eq!(starts(&result), vec![4, 12]);
        let upper = find_all(text, "FOO", sensitive());
        assert_eq!(starts(&upper), vec![8]);
        assert_eq!(find_all(text, "Foo", sensitive()).total, 1);
    }

    #[test]
    fn case_insensitive_matches_ascii_in_any_case() {
        let text = "Foo foo FOO fOo";
        let result = find_all(text, "foo", insensitive());
        assert_eq!(result.total, 4);
        assert_eq!(starts(&result), vec![0, 4, 8, 12]);
        assert_eq!(slices(text, &result), vec!["Foo", "foo", "FOO", "fOo"]);
        assert!(!result.truncated);
    }

    #[test]
    fn case_insensitive_matches_cyrillic_in_any_case() {
        let text = "Привет привет ПРИВЕТ";
        let result = find_all(text, "привет", insensitive());
        assert_eq!(result.total, 3);
        assert_valid_boundaries(text, &result);
        assert_eq!(slices(text, &result), vec!["Привет", "привет", "ПРИВЕТ"]);
        // Each Cyrillic letter is two UTF-8 bytes: 12 bytes, a space, 12 bytes, ...
        assert_eq!(starts(&result), vec![0, 13, 26]);

        let sensitive = find_all(text, "привет", sensitive());
        assert_eq!(sensitive.total, 1);
        assert_eq!(starts(&sensitive), vec![13]);
    }

    #[test]
    fn case_insensitive_query_with_mixed_script_and_emoji_keeps_offsets() {
        let text = "😀 Привет 😀 привет 😀 ПРИВЕТ";
        let result = find_all(text, "пРиВеТ", insensitive());
        assert_eq!(result.total, 3);
        assert_valid_boundaries(text, &result);
        assert_eq!(slices(text, &result), vec!["Привет", "привет", "ПРИВЕТ"]);
        let emoji = find_all(text, "😀", sensitive());
        assert_eq!(emoji.total, 3);
        assert_eq!(slices(text, &emoji), vec!["😀", "😀", "😀"]);
        // The emoji is four bytes, so the offsets account for it.
        assert_eq!(starts(&result), vec![5, 23, 41]);
    }

    #[test]
    fn query_not_found_and_empty_text() {
        assert_eq!(
            find_all("hello", "world", insensitive()),
            FindResult::default()
        );
        assert_eq!(
            find_all("hello", "world", sensitive()),
            FindResult::default()
        );
        assert_eq!(find_all("", "x", insensitive()), FindResult::default());
        assert_eq!(find_all("абв", "г", insensitive()).total, 0);
    }

    #[test]
    fn whole_word_respects_latin_digits_underscore_and_punctuation() {
        let text = "cat scatter cat_ cat1 cat. (cat) _cat cat";
        let result = find_all(text, "cat", whole_word());
        assert_eq!(slices(text, &result), vec!["cat", "cat", "cat", "cat"]);
        assert_eq!(result.total, 4);
        for range in &result.ranges {
            let before = text[..range.start].chars().next_back();
            let after = text[range.end..].chars().next();
            assert!(before.is_none_or(|c| !(c.is_alphanumeric() || c == '_')));
            assert!(after.is_none_or(|c| !(c.is_alphanumeric() || c == '_')));
        }
    }

    #[test]
    fn whole_word_handles_start_and_end_of_text() {
        let text = "dog";
        let result = find_all(text, "dog", whole_word());
        assert_eq!(result.total, 1);
        assert_eq!(slices(text, &result), vec!["dog"]);
        assert_eq!(find_all("dogs", "dog", whole_word()).total, 0);
        assert_eq!(find_all("hotdog", "dog", whole_word()).total, 0);
        assert_eq!(find_all("dog-cat", "dog", whole_word()).total, 1);
        assert_eq!(find_all("digits123", "123", whole_word()).total, 0);
        assert_eq!(find_all(" (123) ", "123", whole_word()).total, 1);
    }

    #[test]
    fn whole_word_matches_cyrillic_words() {
        let text = "кот с котом кот, кот_ кот2 КОТ";
        let result = find_all(text, "кот", whole_word());
        assert_valid_boundaries(text, &result);
        assert_eq!(slices(text, &result), vec!["кот", "кот", "КОТ"]);
        assert_eq!(result.total, 3);
    }

    #[test]
    fn whole_word_is_case_sensitive_when_requested() {
        let text = "Cat cat CAT cat.";
        let opts = FindOptions {
            case_sensitive: true,
            whole_word: true,
        };
        let result = find_all(text, "cat", opts);
        assert_eq!(slices(text, &result), vec!["cat", "cat"]);
        assert_eq!(result.total, 2);
    }

    #[test]
    fn whole_word_only_applies_at_match_edges() {
        // A query that starts/ends with punctuation only checks the outer
        // characters around the whole match.
        let text = "(b) a(b) (b) x(b)y (b).";
        let result = find_all(text, "(b)", whole_word());
        assert_eq!(result.total, 3);
        assert_eq!(slices(text, &result), vec!["(b)", "(b)", "(b)"]);
    }

    #[test]
    fn overlapping_queries_find_non_overlapping_matches_left_to_right() {
        let text = "aaaa";
        let result = find_all(text, "aa", sensitive());
        assert_eq!(result.total, 2);
        assert_eq!(starts(&result), vec![0, 2]);
        assert_eq!(find_all("aaa", "aa", sensitive()).total, 1);
        assert_eq!(find_all("aaaaa", "aa", sensitive()).total, 2);
        let (replaced, count) = replace_all_plan(text, "aa", "x", sensitive());
        assert_eq!((replaced.as_str(), count), ("xx", 2));
    }

    #[test]
    fn matches_can_span_newlines_literally() {
        let text = "one\ntwo\none\ntwo";
        let multiline = find_all(text, "one\ntwo", sensitive());
        assert_eq!(multiline.total, 2);
        assert_eq!(slices(text, &multiline), vec!["one\ntwo", "one\ntwo"]);
        let single = find_all(text, "one", sensitive());
        assert_eq!(single.total, 2);
        let result = find_all("foo\r\nbar", "foo\nbar", sensitive());
        assert_eq!(result.total, 0, "line endings are matched literally");
        let (replaced, count) = replace_all_plan("a\nb\na", "a\nb", "x", sensitive());
        assert_eq!((replaced.as_str(), count), ("x\na", 1));
    }

    #[test]
    fn lowercase_expansion_maps_matches_to_whole_original_characters() {
        // 'İ' lowercases to two characters: 'i' plus a combining dot above.
        let text = "İ";
        let result = find_all(text, "i\u{307}", insensitive());
        assert_eq!(result.total, 1);
        assert_eq!(result.ranges, vec![MatchRange { start: 0, end: 2 }]);
        assert_eq!(slices(text, &result), vec!["İ"]);

        // A query matching only part of the expansion still covers the whole
        // original character and stays on character boundaries.
        let partial = find_all(text, "i", insensitive());
        assert_eq!(partial.total, 1);
        assert_eq!(partial.ranges, vec![MatchRange { start: 0, end: 2 }]);
        assert_valid_boundaries(text, &partial);

        // The ASCII query without the combining dot does not match the
        // expanded folded text, but a real ASCII i does.
        let word = "İstanbul";
        assert_eq!(find_all(word, "istanbul", insensitive()).total, 0);
        let folded_query = find_all(word, "i\u{307}stanbul", insensitive());
        assert_eq!(folded_query.total, 1);
        assert_eq!(slices(word, &folded_query), vec!["İstanbul"]);
    }

    #[test]
    fn lowercase_expansion_offsets_stay_correct_after_the_expanded_character() {
        let text = "İ x i İ";
        let result = find_all(text, "i", insensitive());
        // Every i-like character maps to its full original character.
        assert_valid_boundaries(text, &result);
        assert_eq!(slices(text, &result), vec!["İ", "i", "İ"]);
        let x = find_all(text, "x", insensitive());
        assert_eq!(slices(text, &x), vec!["x"]);
        assert_eq!(&text[x.ranges[0].start..x.ranges[0].end], "x");
    }

    #[test]
    fn byte_length_changing_lowercase_maps_to_original_character() {
        // U+212A KELVIN SIGN is three bytes and lowercases to ASCII 'k'.
        let kelvin = '\u{212A}';
        let kelvin_string = kelvin.to_string();
        let text = format!("k K {kelvin}");
        let result = find_all(&text, "k", insensitive());
        assert_eq!(result.total, 3);
        assert_valid_boundaries(&text, &result);
        assert_eq!(
            slices(&text, &result),
            vec!["k", "K", kelvin_string.as_str()]
        );
        let last = result.ranges[2];
        assert_eq!(last.end - last.start, 3);
        // Case-sensitive search does not fold the Kelvin sign.
        assert_eq!(find_all(&text, "k", sensitive()).total, 1);
    }

    #[test]
    fn sharp_s_and_final_sigma_document_lowercase_folding_limits() {
        // Lowercase folding is not full case folding: ß does not become ss.
        assert_eq!(find_all("Straße", "STRASSE", insensitive()).total, 0);
        let sharp = find_all("Straße", "STRAẞE", insensitive());
        assert_eq!(sharp.total, 1);
        assert_eq!(slices("Straße", &sharp), vec!["Straße"]);
        // Context-free lowercase folds Σ to σ, never to final sigma ς.
        assert_eq!(find_all("ΟΣ", "ος", insensitive()).total, 0);
        assert_eq!(find_all("ΟΣ", "οσ", insensitive()).total, 1);
    }

    #[test]
    fn combining_marks_are_not_word_characters() {
        // Documented limitation: `е` followed by a combining acute accent is
        // still treated as a whole word because the combining mark is not
        // alphanumeric.
        let text = "е\u{301}х";
        let result = find_all(text, "е", whole_word());
        assert_eq!(result.total, 1);
        assert_eq!(slices(text, &result), vec!["е"]);
        let opts = FindOptions {
            case_sensitive: true,
            whole_word: true,
        };
        assert_eq!(find_all(text, "е", opts).total, 1);
    }

    #[test]
    fn replace_all_replaces_every_match_and_counts_them() {
        let text = "foo bar foo baz foo";
        let (replaced, count) = replace_all_plan(text, "foo", "qux", insensitive());
        assert_eq!((replaced.as_str(), count), ("qux bar qux baz qux", 3));
        let (replaced, count) = replace_all_plan("Foo foo FOO", "foo", "x", insensitive());
        assert_eq!((replaced.as_str(), count), ("x x x", 3));
        let (replaced, count) = replace_all_plan("Foo foo FOO", "foo", "x", sensitive());
        assert_eq!((replaced.as_str(), count), ("Foo x FOO", 1));
    }

    #[test]
    fn replace_all_replacement_containing_query_does_not_recurse() {
        let (replaced, count) = replace_all_plan("aa aa", "aa", "aaa", sensitive());
        assert_eq!((replaced.as_str(), count), ("aaa aaa", 2));
        let (replaced, count) = replace_all_plan("a", "a", "aa", sensitive());
        assert_eq!((replaced.as_str(), count), ("aa", 1));
        let (replaced, count) = replace_all_plan("foo", "foo", "bar foo", sensitive());
        assert_eq!((replaced.as_str(), count), ("bar foo", 1));
        let (replaced, count) = replace_all_plan("foo foo", "foo", "", sensitive());
        assert_eq!((replaced.as_str(), count), (" ", 2));
    }

    #[test]
    fn replace_all_with_no_matches_returns_original_text() {
        let (replaced, count) = replace_all_plan("abc", "z", "y", insensitive());
        assert_eq!((replaced.as_str(), count), ("abc", 0));
        let (replaced, count) = replace_all_plan("", "z", "y", sensitive());
        assert_eq!((replaced.as_str(), count), ("", 0));
        let (replaced, count) = replace_all_plan("abc", "A", "y", sensitive());
        assert_eq!((replaced.as_str(), count), ("abc", 0));
    }

    #[test]
    fn replace_all_honors_cyrillic_case_and_whole_word_options() {
        let text = "кот котом КОТ кот";
        let (replaced, count) = replace_all_plan(text, "кот", "пёс", whole_word());
        assert_eq!((replaced.as_str(), count), ("пёс котом пёс пёс", 3));
        let (replaced, count) = replace_all_plan(text, "кот", "пёс", sensitive());
        assert_eq!((replaced.as_str(), count), ("пёс пёсом КОТ пёс", 3));
        let (replaced, count) = replace_all_plan(text, "КОТ", "x", insensitive());
        assert_eq!((replaced.as_str(), count), ("x xом x x", 4));
    }

    #[test]
    fn replace_all_with_lowercase_expansion_uses_original_ranges() {
        let (replaced, count) = replace_all_plan("a İ b İ c", "i\u{307}", "I", insensitive());
        assert_eq!((replaced.as_str(), count), ("a I b I c", 2));
        let (replaced, count) = replace_all_plan("İxİ", "i", "y", insensitive());
        assert_eq!((replaced.as_str(), count), ("yxy", 2));
    }

    #[test]
    fn replace_all_is_not_limited_by_the_stored_match_cap() {
        // 2 * (MAX_STORED_MATCHES + 1) bytes of 'a' give MAX_STORED_MATCHES + 1
        // non-overlapping "aa" matches.
        let text = "a".repeat(MAX_STORED_MATCHES * 2 + 2);
        let (replaced, count) = replace_all_plan(&text, "aa", "b", sensitive());
        assert_eq!(count, MAX_STORED_MATCHES + 1);
        assert_eq!(replaced.len(), MAX_STORED_MATCHES + 1);
        assert!(replaced.chars().all(|c| c == 'b'));
    }

    #[test]
    fn find_all_caps_stored_ranges_but_keeps_counting_total() {
        // 400_002 'a's contain 200_001 non-overlapping "aa" matches.
        let text = "a".repeat(400_002);
        let result = find_all(&text, "aa", sensitive());
        assert_eq!(result.total, 200_001);
        assert_eq!(result.ranges.len(), MAX_STORED_MATCHES);
        assert!(result.truncated);
        let last = result.ranges[MAX_STORED_MATCHES - 1];
        assert_eq!(
            last,
            MatchRange {
                start: 399_998,
                end: 400_000
            }
        );
    }

    #[test]
    fn find_all_exactly_at_cap_is_not_truncated() {
        let text = "a".repeat(MAX_STORED_MATCHES * 2);
        let result = find_all(&text, "aa", sensitive());
        assert_eq!(result.total, MAX_STORED_MATCHES);
        assert_eq!(result.ranges.len(), MAX_STORED_MATCHES);
        assert!(!result.truncated);
    }

    #[test]
    fn next_index_wraps_forward_and_backward() {
        assert_eq!(next_index(None, 3, true), Some(0));
        assert_eq!(next_index(None, 3, false), Some(2));
        assert_eq!(next_index(Some(0), 3, true), Some(1));
        assert_eq!(next_index(Some(1), 3, true), Some(2));
        assert_eq!(next_index(Some(2), 3, true), Some(0));
        assert_eq!(next_index(Some(0), 3, false), Some(2));
        assert_eq!(next_index(Some(2), 3, false), Some(1));
        assert_eq!(next_index(Some(1), 3, false), Some(0));
    }

    #[test]
    fn next_index_handles_empty_single_and_out_of_range() {
        assert_eq!(next_index(None, 0, true), None);
        assert_eq!(next_index(None, 0, false), None);
        assert_eq!(next_index(Some(0), 0, true), None);
        assert_eq!(next_index(Some(0), 1, true), Some(0));
        assert_eq!(next_index(Some(0), 1, false), Some(0));
        assert_eq!(next_index(None, 1, true), Some(0));
        assert_eq!(next_index(Some(9), 3, true), Some(0));
        assert_eq!(next_index(Some(9), 3, false), Some(1));
    }

    #[test]
    fn first_at_or_after_finds_and_wraps() {
        let ranges = vec![
            MatchRange { start: 2, end: 4 },
            MatchRange { start: 6, end: 8 },
            MatchRange { start: 10, end: 12 },
        ];
        assert_eq!(first_at_or_after(&ranges, 0), Some(0));
        assert_eq!(first_at_or_after(&ranges, 2), Some(0));
        assert_eq!(first_at_or_after(&ranges, 3), Some(1));
        assert_eq!(first_at_or_after(&ranges, 6), Some(1));
        assert_eq!(first_at_or_after(&ranges, 7), Some(2));
        assert_eq!(first_at_or_after(&ranges, 10), Some(2));
        assert_eq!(first_at_or_after(&ranges, 11), Some(0));
        assert_eq!(first_at_or_after(&ranges, 99), Some(0));
        assert_eq!(first_at_or_after(&[], 0), None);
    }

    #[test]
    fn nearest_index_backward_selects_previous_match_and_wraps() {
        let ranges = vec![
            MatchRange { start: 2, end: 4 },
            MatchRange { start: 6, end: 8 },
            MatchRange { start: 10, end: 12 },
        ];
        assert_eq!(nearest_index(&ranges, 0, true), Some(0));
        assert_eq!(nearest_index(&ranges, 0, false), Some(2));
        assert_eq!(nearest_index(&ranges, 2, false), Some(2));
        assert_eq!(nearest_index(&ranges, 3, false), Some(0));
        assert_eq!(nearest_index(&ranges, 6, false), Some(0));
        assert_eq!(nearest_index(&ranges, 7, false), Some(1));
        assert_eq!(nearest_index(&ranges, 10, false), Some(1));
        assert_eq!(nearest_index(&ranges, 11, false), Some(2));
        assert_eq!(nearest_index(&ranges, 99, false), Some(2));
        assert_eq!(nearest_index(&[], 0, true), None);
        assert_eq!(nearest_index(&[], 0, false), None);
    }

    #[test]
    fn reveal_scroll_returns_none_when_target_is_already_comfortably_visible() {
        // rows 0..20 visible, margin 1: safe rows are 1..=18.
        let y = -3.0 * 24.0;
        for target in 1..=18 {
            assert_eq!(reveal_scroll(y, 0, 20, target, 24.0, 1), None);
        }
        assert_eq!(reveal_scroll(0.0, 0, 20, 1, 24.0, 1), None);
    }

    #[test]
    fn reveal_scroll_scrolls_down_for_a_target_below_the_margin() {
        // Rows 0..20 visible at top, target 25: new top = 25 - (20 - 1 - 1) = 7.
        let new_y = reveal_scroll(0.0, 0, 20, 25, 20.0, 1).expect("should scroll");
        assert!(new_y < 0.0, "scrolling down makes y negative");
        assert_eq!(new_y, -7.0 * 20.0);
        // After the scroll the target sits one row above the bottom edge:
        // new visible rows 7..27, target 25 -> offset 18 of 20 (margin 1).
        assert_eq!(25.0 - 7.0, 18.0);
        // Scrolling farther down from an existing offset.
        let new_y = reveal_scroll(-5.0 * 20.0, 5, 25, 30, 20.0, 1).expect("should scroll");
        assert_eq!(new_y, -12.0 * 20.0);
    }

    #[test]
    fn reveal_scroll_scrolls_up_for_a_target_above_the_margin() {
        // Visible rows 20..40, target 10, margin 1: new top = 10 - 1 = 9.
        let current = -20.0 * 20.0;
        let new_y = reveal_scroll(current, 20, 40, 10, 20.0, 1).expect("should scroll");
        assert!(new_y > current, "scrolling up moves y toward zero");
        assert_eq!(new_y, -9.0 * 20.0);
        // Target row 0 cannot have a margin above it; the scroll clamps to 0.
        let new_y = reveal_scroll(-5.0 * 20.0, 5, 25, 0, 20.0, 1).expect("should scroll");
        assert_eq!(new_y, 0.0);
        // Already at the top with target row 0: no change.
        assert_eq!(reveal_scroll(0.0, 0, 20, 0, 20.0, 1), None);
    }

    #[test]
    fn reveal_scroll_handles_small_viewports_and_invalid_inputs() {
        // Two rows cannot keep one row of margin on both sides.
        assert_eq!(reveal_scroll(0.0, 0, 2, 1, 20.0, 1), None);
        assert_eq!(reveal_scroll(0.0, 5, 5, 1, 20.0, 1), None);
        assert_eq!(reveal_scroll(0.0, 6, 5, 1, 20.0, 1), None);
        // Three rows with margin 1: the middle row is safe, the others scroll.
        assert_eq!(reveal_scroll(0.0, 0, 3, 1, 20.0, 1), None);
        assert_eq!(reveal_scroll(0.0, 0, 3, 2, 20.0, 1), Some(-20.0));
        // Invalid line heights never produce a scroll.
        for height in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(reveal_scroll(0.0, 0, 20, 10, height, 1), None);
        }
        assert_eq!(reveal_scroll(f64::NAN, 0, 20, 10, 20.0, 1), None);
        // Zero margin: the first and last visible rows are already safe.
        assert_eq!(reveal_scroll(0.0, 0, 20, 0, 20.0, 0), None);
        assert_eq!(reveal_scroll(0.0, 0, 20, 19, 20.0, 0), None);
        assert_eq!(reveal_scroll(0.0, 0, 20, 20, 20.0, 0), Some(-20.0));
    }

    #[test]
    fn selection_prefill_returns_exact_single_line_selection() {
        let text = "one two three\nfour";
        assert_eq!(selection_prefill(text, 4..7), Some("two".to_string()));
        // No trimming: surrounding spaces are kept exactly.
        assert_eq!(selection_prefill(text, 3..8), Some(" two ".to_string()));
        assert_eq!(
            selection_prefill("  spaced  ", 0..10),
            Some("  spaced  ".to_string())
        );
    }

    #[test]
    fn selection_prefill_rejects_empty_multiline_and_long_selections() {
        assert_eq!(selection_prefill("hello", 0..0), None);
        assert_eq!(selection_prefill("hello", 2..2), None);
        // Contains \n or \r.
        assert_eq!(selection_prefill("one\ntwo", 0..7), None);
        assert_eq!(selection_prefill("one\rtwo", 0..7), None);
        assert_eq!(
            selection_prefill("one two", 0..7),
            Some("one two".to_string()),
            "spaces are allowed on a single line"
        );
        // Boundary: 256 characters allowed, 257 rejected.
        let exactly = "я".repeat(256);
        assert_eq!(
            selection_prefill(&exactly, 0..exactly.len()),
            Some(exactly.clone())
        );
        let too_long = "я".repeat(257);
        assert_eq!(selection_prefill(&too_long, 0..too_long.len()), None);
    }

    #[test]
    fn selection_prefill_clamps_out_of_range_and_partial_boundaries() {
        let text = "Привет";
        // 0..3 ends inside the second Cyrillic letter; it is clamped outward to
        // a full character (2 bytes each): 0..4 -> "Пр".
        assert_eq!(selection_prefill(text, 0..3), Some("Пр".to_string()));
        assert_eq!(selection_prefill(text, 0..999), Some("Привет".to_string()));
        assert_eq!(selection_prefill(text, 999..1000), None);
        let emoji = "😀 ok";
        // 1 is inside the four-byte emoji; start rounds down to 0.
        assert_eq!(selection_prefill(emoji, 1..7), Some("😀 ok".to_string()));
    }

    #[test]
    fn clamp_range_to_text_keeps_valid_character_boundaries() {
        let text = "Привет";
        assert_eq!(clamp_range_to_text(text, 0..12), 0..12);
        assert_eq!(clamp_range_to_text(text, 0..999), 0..12);
        assert_eq!(clamp_range_to_text(text, 999..1000), 12..12);
        // Inside a two-byte Cyrillic character: start moves left, end right.
        assert_eq!(clamp_range_to_text(text, 3..3), 2..4);
        assert_eq!(clamp_range_to_text(text, 1..2), 0..2);
        // Reversed ranges are sorted into a valid range.
        assert_eq!(
            clamp_range_to_text(text, std::ops::Range { start: 6, end: 2 }),
            2..6
        );
        let emoji = "😀";
        assert_eq!(clamp_range_to_text(emoji, 1..2), 0..4);
    }

    #[test]
    fn find_invalidation_on_text_change_clears_pending_work() {
        let mut pending = FindInvalidation {
            generation: 7,
            dirty: false,
            searching: true,
            reveal_on_result: true,
            nav_forward: Some(true),
            anchor_override: Some(42),
        };
        pending.on_text_changed();
        assert_eq!(pending.generation, 8);
        assert!(pending.dirty);
        assert!(!pending.searching);
        assert!(!pending.reveal_on_result);
        assert_eq!(pending.nav_forward, None);
        assert_eq!(pending.anchor_override, None);

        // Generation wraps like u64 arithmetic and still differs from the old
        // value, so a stale background result tagged u64::MAX is rejected.
        let mut wrapping = FindInvalidation {
            generation: u64::MAX,
            searching: true,
            ..FindInvalidation::default()
        };
        wrapping.on_text_changed();
        assert_eq!(wrapping.generation, 0);
        assert!(!wrapping.searching);

        let mut bumped = FindInvalidation::default();
        assert_eq!(bumped.bump_generation(), 1);
        assert_eq!(bumped.bump_generation(), 2);
        assert!(!bumped.dirty);
    }

    #[test]
    fn next_after_previous_forward_skips_the_previous_match_and_wraps() {
        let ranges = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 4, end: 7 },
            MatchRange { start: 10, end: 13 },
        ];
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 0, end: 3 }), true),
            Some(1)
        );
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 4, end: 7 }), true),
            Some(2)
        );
        // No match starts at or after the end of the last match: wrap to 0.
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 10, end: 13 }), true),
            Some(0)
        );
        // A match adjacent to the previous end counts as after it.
        let adjacent = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 3, end: 6 },
        ];
        assert_eq!(
            next_after_previous(&adjacent, Some(MatchRange { start: 0, end: 3 }), true),
            Some(1)
        );
        // No previous match selects the first stored match.
        assert_eq!(next_after_previous(&ranges, None, true), Some(0));
        assert_eq!(next_after_previous(&[], None, true), None);
    }

    #[test]
    fn next_after_previous_backward_is_strictly_before_the_previous_match() {
        let ranges = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 4, end: 7 },
            MatchRange { start: 10, end: 13 },
        ];
        // The previous match itself must not be selected again.
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 10, end: 13 }), false),
            Some(1)
        );
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 4, end: 7 }), false),
            Some(0)
        );
        // Nothing ends at or before the first match start: wrap to the last.
        assert_eq!(
            next_after_previous(&ranges, Some(MatchRange { start: 0, end: 3 }), false),
            Some(2)
        );
        // An adjacent match ending exactly at the previous start is before it.
        let adjacent = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 3, end: 6 },
        ];
        assert_eq!(
            next_after_previous(&adjacent, Some(MatchRange { start: 3, end: 6 }), false),
            Some(0)
        );
        assert_eq!(
            next_after_previous(&adjacent, Some(MatchRange { start: 0, end: 3 }), false),
            Some(1)
        );
        assert_eq!(next_after_previous(&ranges, None, false), Some(2));
        assert_eq!(next_after_previous(&[], None, false), None);
    }

    #[test]
    fn navigation_target_index_uses_previous_or_cursor_fallback() {
        let ranges = vec![
            MatchRange { start: 2, end: 4 },
            MatchRange { start: 8, end: 10 },
        ];
        assert_eq!(
            navigation_target_index(&ranges, Some(MatchRange { start: 8, end: 10 }), 0, true),
            Some(0)
        );
        assert_eq!(
            navigation_target_index(&ranges, Some(MatchRange { start: 8, end: 10 }), 0, false),
            Some(0)
        );
        // No valid previous match: forward picks the first at/after the cursor,
        // backward picks the previous match relative to the cursor, wrapping.
        assert_eq!(navigation_target_index(&ranges, None, 5, true), Some(1));
        assert_eq!(navigation_target_index(&ranges, None, 5, false), Some(0));
        assert_eq!(navigation_target_index(&ranges, None, 0, true), Some(0));
        assert_eq!(navigation_target_index(&ranges, None, 0, false), Some(1));
        assert_eq!(navigation_target_index(&ranges, None, 99, true), Some(0));
        assert_eq!(navigation_target_index(&ranges, None, 99, false), Some(1));
        assert_eq!(navigation_target_index(&[], None, 0, true), None);
        assert_eq!(navigation_target_index(&[], None, 0, false), None);
    }

    #[test]
    fn display_viewport_uses_scroll_and_height_not_padded_lines() {
        // 20 visible rows of 20 px, 100 display rows total.
        assert_eq!(display_viewport(0.0, 400.0, 20.0, 100), 0..20);
        // Scrolled down 5 rows.
        assert_eq!(display_viewport(-100.0, 400.0, 20.0, 100), 5..25);
        // Partial scroll rounds the first visible row down.
        assert_eq!(display_viewport(-110.0, 400.0, 20.0, 100), 5..25);
        // Clamps at the end of the document and with tiny inputs.
        assert_eq!(display_viewport(-1900.0, 400.0, 20.0, 100), 95..100);
        assert_eq!(display_viewport(-5000.0, 400.0, 20.0, 100), 100..100);
        // A viewport smaller than one row still includes one row.
        assert_eq!(display_viewport(0.0, 5.0, 20.0, 10), 0..1);
        // Wrapped long lines are just more display rows; the viewport still
        // spans exactly `ceil(height / line_height)` rows (the old padded
        // buffer-line mapping could count 24 rows for a 20-row viewport).
        assert_eq!(display_viewport(0.0, 400.0, 20.0, 1000).len(), 20);
        // Invalid or empty inputs yield an empty span.
        assert_eq!(display_viewport(0.0, 400.0, 20.0, 0), 0..0);
        assert_eq!(display_viewport(0.0, 400.0, 0.0, 10), 0..0);
        assert_eq!(display_viewport(f64::NAN, 400.0, 20.0, 10), 0..0);
        assert_eq!(display_viewport(0.0, f64::INFINITY, 20.0, 10), 0..0);
        assert_eq!(display_viewport(50.0, 400.0, 20.0, 10), 0..10);
    }

    #[test]
    fn reveal_scroll_targets_display_rows() {
        // 20 display rows visible from 0; target on row 20 (wrapped line below
        // the viewport) must scroll even though a buffer-line mapping would
        // have counted the padded prefetch rows as visible.
        let scroll = reveal_scroll(0.0, 0, 20, 20, 20.0, 1).expect("must scroll");
        assert!(scroll < 0.0);
        let viewport = display_viewport(scroll, 400.0, 20.0, 100);
        assert!(viewport.start <= 20 && 20 < viewport.end, "target visible");
    }

    #[test]
    fn selection_prefill_rejects_tabs_consistently_with_single_line_fields() {
        assert_eq!(selection_prefill("one\ttwo", 0..7), None);
        assert_eq!(selection_prefill("a\tb", 0..3), None);
        assert_eq!(selection_prefill("\t", 0..1), None);
        // Spaces remain allowed.
        assert_eq!(
            selection_prefill("one two", 0..7),
            Some("one two".to_string())
        );
        assert_eq!(selection_prefill("one\ttwo", 0..3), Some("one".to_string()));
    }

    #[test]
    fn single_line_field_text_strips_tabs_and_line_breaks_only() {
        assert_eq!(single_line_field_text("a\tb\r\nc d"), "abc d");
        assert_eq!(single_line_field_text("Привет\t мир"), "Привет мир");
        assert_eq!(single_line_field_text("\t\r\n"), "");
        assert_eq!(single_line_field_text("  spaced  "), "  spaced  ");
        assert_eq!(single_line_field_text("foo.*[bar]"), "foo.*[bar]");
        assert_eq!(single_line_field_text("😀"), "😀");
    }

    #[test]
    fn cached_match_is_valid_checks_range_query_and_boundaries() {
        let text = "foo bar Foo";
        let opts = insensitive();
        assert!(cached_match_is_valid(
            text,
            MatchRange { start: 0, end: 3 },
            "foo",
            opts
        ));
        assert!(cached_match_is_valid(
            text,
            MatchRange { start: 8, end: 11 },
            "foo",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 4, end: 7 },
            "foo",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 0, end: 4 },
            "foo",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 9, end: 99 },
            "foo",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 3, end: 3 },
            "foo",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 0, end: 3 },
            "",
            opts
        ));
        assert!(!cached_match_is_valid(
            text,
            MatchRange { start: 8, end: 11 },
            "foo",
            sensitive()
        ));
        // Multi-byte character boundaries.
        let cyrillic = "Привет мир";
        assert!(!cached_match_is_valid(
            cyrillic,
            MatchRange { start: 1, end: 3 },
            "р",
            opts
        ));
        let word = FindOptions {
            case_sensitive: false,
            whole_word: true,
        };
        assert!(cached_match_is_valid(
            cyrillic,
            MatchRange { start: 0, end: 12 },
            "привет",
            word
        ));
        // Whole-word adjacency in the full text is checked, not just the slice.
        assert!(!cached_match_is_valid(
            cyrillic,
            MatchRange { start: 0, end: 4 },
            "пр",
            word
        ));
        // Expansion mapping: an interior folded match still maps to the whole
        // original character in the cached range.
        let expanded = "İ";
        assert!(cached_match_is_valid(
            expanded,
            MatchRange { start: 0, end: 2 },
            "i",
            opts
        ));
        assert!(!cached_match_is_valid(
            expanded,
            MatchRange { start: 0, end: 1 },
            "i",
            opts
        ));
    }

    #[test]
    fn replace_target_index_prefers_anchor_then_previous_then_cursor() {
        let ranges = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 4, end: 7 },
            MatchRange { start: 8, end: 11 },
        ];
        // Explicit anchor override (after Replace one) wins: first match with
        // start >= anchor, wrapping to the first.
        assert_eq!(
            replace_target_index(&ranges, Some(7), Some(MatchRange { start: 0, end: 3 }), 0),
            Some(2)
        );
        assert_eq!(replace_target_index(&ranges, Some(4), None, 0), Some(1));
        assert_eq!(replace_target_index(&ranges, Some(99), None, 0), Some(0));
        // "foo" -> "foo foo": replacing the first "foo" in "foo foo" gives
        // "foo foo foo" with the inserted replacement ending at byte 7; the
        // next replace must pick the match at byte 8, not the old 0..3 match.
        let replaced_ranges = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 4, end: 7 },
            MatchRange { start: 8, end: 11 },
        ];
        assert_eq!(
            replace_target_index(
                &replaced_ranges,
                Some(7),
                Some(MatchRange { start: 0, end: 3 }),
                3
            ),
            Some(2)
        );
        // On a single "foo" -> "foo foo" the anchor is past the last match, so
        // the choice wraps to the first match.
        let two = vec![
            MatchRange { start: 0, end: 3 },
            MatchRange { start: 4, end: 7 },
        ];
        assert_eq!(
            replace_target_index(&two, Some(7), Some(MatchRange { start: 0, end: 3 }), 3),
            Some(0)
        );

        // Without an anchor override the previous match is reused if present.
        assert_eq!(
            replace_target_index(&ranges, None, Some(MatchRange { start: 4, end: 7 }), 0),
            Some(1)
        );
        // A stale previous range falls back to the first match at/after its
        // start, then to the cursor when there is no previous range.
        assert_eq!(
            replace_target_index(&ranges, None, Some(MatchRange { start: 5, end: 8 }), 0),
            Some(2)
        );
        assert_eq!(replace_target_index(&ranges, None, None, 5), Some(2));
        assert_eq!(replace_target_index(&ranges, None, None, 99), Some(0));
        assert_eq!(replace_target_index(&[], Some(0), None, 0), None);
    }
}
