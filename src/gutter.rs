//! Pure layout math for the line-number gutter.
//!
//! rustypad draws line numbers beside `TextareaState` from the engine's public
//! layout data instead of switching to the code-editor mode (see the M5.1
//! architecture note). Everything in this module is GPUI-free so the width,
//! visible-row and label rules can be unit tested.

use std::ops::Range;

/// Minimum gutter width in logical pixels at scale 1.
pub const MIN_WIDTH: f32 = 36.0;
/// Left inset of the number column at scale 1.
pub const PAD_LEFT: f32 = 10.0;
/// Gap between the number column and the editor text at scale 1.
pub const PAD_RIGHT: f32 = 8.0;

/// Number of decimal digits needed for 1-based line numbers up to
/// `line_count`.
///
/// A document always has at least one logical line, even when empty, so the
/// result is always at least 1.
pub fn digit_count(line_count: usize) -> usize {
    let mut digits = 1;
    let mut value = line_count.max(1);
    while value >= 10 {
        value /= 10;
        digits += 1;
    }
    digits
}

/// Gutter width in logical pixels for `digit_count` digits:
/// `10 × scale + digits × digit_advance + 8 × scale`, at least `36 × scale`.
///
/// `digit_advance` is the measured advance of `"0"` in the effective editor
/// font and size. Negative or zero inputs are clamped to the minimum width.
pub fn gutter_width(scale: f32, digit_count: usize, digit_advance: f32) -> f32 {
    let scale = scale.max(0.0);
    let advance = digit_advance.max(0.0);
    let digits = digit_count.max(1) as f32;
    (PAD_LEFT * scale + digits * advance + PAD_RIGHT * scale).max(MIN_WIDTH * scale)
}

/// Horizontal offset of a right-aligned line number inside the gutter.
///
/// `label_width` is the shaped width of the number. The label keeps its right
/// edge `8 × scale` from the gutter's right edge and never crosses the
/// `10 × scale` left inset.
pub fn label_offset_x(gutter_width: f32, scale: f32, label_width: f32) -> f32 {
    let scale = scale.max(0.0);
    let right = gutter_width - PAD_RIGHT * scale;
    let left_limit = PAD_LEFT * scale;
    (right - label_width.max(0.0)).max(left_limit)
}

/// A line number to paint at a display row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GutterLabel {
    /// Zero-based logical (buffer) line.
    pub buffer_line: usize,
    /// One-based number shown in the gutter.
    pub line_number: usize,
    /// First visual (display) row of the logical line, where its number is
    /// drawn.
    pub display_row: usize,
    /// Whether the active cursor is on this logical line.
    pub active: bool,
}

/// Display-row span visible in the gutter.
///
/// `scroll_y` is the editor's non-positive vertical scroll offset,
/// `line_height` one row in pixels, `viewport_height` the text viewport
/// height and `total_rows` the document's display-row count. `overscan` adds
/// that many rows past the visible bottom as a small paint buffer, clamped to
/// `total_rows`. Invalid inputs return an empty range.
pub fn visible_row_span(
    scroll_y: f64,
    line_height: f64,
    viewport_height: f64,
    total_rows: usize,
    overscan: usize,
) -> Range<usize> {
    if total_rows == 0
        || !scroll_y.is_finite()
        || !line_height.is_finite()
        || !viewport_height.is_finite()
        || line_height <= 0.0
        || viewport_height <= 0.0
    {
        return 0..0;
    }
    let scrolled = (-scroll_y).max(0.0);
    let first_f = (scrolled / line_height).floor();
    let first = if first_f.is_finite() {
        (first_f.max(0.0) as usize).min(total_rows)
    } else {
        0
    };
    // A row occupies [row * line_height, (row + 1) * line_height). The last
    // row intersecting the viewport is the one before ceil(bottom / height).
    let bottom_f = ((scrolled + viewport_height) / line_height).ceil();
    let end = if bottom_f.is_finite() {
        let end = bottom_f.max(0.0) as usize;
        end.saturating_add(overscan).min(total_rows)
    } else {
        total_rows
    };
    if first >= end {
        first..first
    } else {
        first..end
    }
}

/// Builds the visible line-number labels.
///
/// `display_row_to_buffer_line` maps a display row to its logical (buffer)
/// line, and `first_display_row` returns the first display row of a logical
/// line (`None` when the line has no rendered row). Only a line whose first
/// display row is inside `visible_rows` gets a label, so soft-wrapped
/// continuation rows never repeat a number and a wrapped line scrolled past
/// its first row shows none. `cursor_line` is the logical line of the active
/// cursor.
pub fn row_labels(
    visible_rows: Range<usize>,
    mut display_row_to_buffer_line: impl FnMut(usize) -> usize,
    mut first_display_row: impl FnMut(usize) -> Option<usize>,
    cursor_line: usize,
) -> Vec<GutterLabel> {
    let mut labels = Vec::new();
    if visible_rows.is_empty() {
        return labels;
    }
    let mut previous_line = None;
    for display_row in visible_rows {
        let buffer_line = display_row_to_buffer_line(display_row);
        if previous_line == Some(buffer_line) {
            continue;
        }
        previous_line = Some(buffer_line);
        let Some(first_row) = first_display_row(buffer_line) else {
            continue;
        };
        if first_row != display_row {
            // The line continues from above the visible span; its number
            // scrolled off with the first visual row.
            continue;
        }
        labels.push(GutterLabel {
            buffer_line,
            line_number: buffer_line.saturating_add(1),
            display_row: first_row,
            active: buffer_line == cursor_line,
        });
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_count_matches_line_number_widths() {
        for (lines, expected) in [
            (0, 1),
            (1, 1),
            (9, 1),
            (10, 2),
            (99, 2),
            (100, 3),
            (999, 3),
            (1000, 4),
            (99_999, 5),
            (100_000, 6),
            (9_999_999, 7),
        ] {
            assert_eq!(digit_count(lines), expected, "{lines} lines");
        }
    }

    #[test]
    fn gutter_width_follows_ui_spec_and_minimum() {
        let close = |actual: f32, expected: f32| {
            assert!(
                (actual - expected).abs() < 1e-4,
                "actual {actual}, expected {expected}"
            );
        };
        // One digit: 10 + 9 + 8 = 27 < 36 minimum.
        close(gutter_width(1.0, 1, 9.0), 36.0);
        // Three digits: 10 + 27 + 8 = 45.
        close(gutter_width(1.0, 3, 9.0), 45.0);
        // The insets scale with text percentage; the digit advance is already
        // in scaled editor pixels.
        close(gutter_width(1.25, 3, 9.0), 12.5 + 27.0 + 10.0);
        close(gutter_width(0.87, 1, 9.0), 36.0 * 0.87);
        close(gutter_width(1.0, 5, 9.0), 63.0);
        // Non-positive advances fall back to the minimum width.
        close(gutter_width(1.0, 1, 0.0), 36.0);
        close(gutter_width(1.0, 1, -4.0), 36.0);
        // Zero digits still reserves one digit's width (minimum).
        close(gutter_width(1.0, 0, 9.0), 36.0);
    }

    #[test]
    fn label_offset_right_aligns_and_keeps_the_left_inset() {
        // width 45, right pad 8, label 18 -> 19 from the gutter's left edge.
        assert_eq!(label_offset_x(45.0, 1.0, 18.0), 19.0);
        // width 36, right pad 8, label 9 -> 19.
        assert_eq!(label_offset_x(36.0, 1.0, 9.0), 19.0);
        // A wider label never crosses the 10 px left inset.
        assert_eq!(label_offset_x(45.0, 1.0, 100.0), 10.0);
        // Scale applies to both insets.
        assert_eq!(label_offset_x(56.25, 1.25, 22.5), 23.75);
        assert_eq!(label_offset_x(45.0, 1.0, 0.0), 37.0);
    }

    #[test]
    fn visible_row_span_matches_scroll_and_viewport() {
        assert_eq!(visible_row_span(0.0, 20.0, 400.0, 100, 0), 0..20);
        assert_eq!(visible_row_span(0.0, 20.0, 400.0, 100, 1), 0..21);
        assert_eq!(visible_row_span(-100.0, 20.0, 400.0, 100, 0), 5..25);
        // A partial row at either edge stays included.
        assert_eq!(visible_row_span(-110.0, 20.0, 400.0, 100, 0), 5..26);
        assert_eq!(visible_row_span(-1900.0, 20.0, 400.0, 100, 0), 95..100);
        assert_eq!(visible_row_span(-5000.0, 20.0, 400.0, 100, 1), 100..100);
        // A viewport shorter than one row still covers row 0.
        assert_eq!(visible_row_span(0.0, 20.0, 5.0, 10, 0), 0..1);
        // Positive offsets (above the top) clamp to the first row.
        assert_eq!(visible_row_span(50.0, 20.0, 400.0, 10, 0), 0..10);
        // Overscan never exceeds the row count.
        assert_eq!(visible_row_span(0.0, 20.0, 100.0, 7, 5), 0..7);
    }

    #[test]
    fn visible_row_span_rejects_invalid_inputs() {
        assert_eq!(visible_row_span(0.0, 20.0, 400.0, 0, 1), 0..0);
        assert_eq!(visible_row_span(0.0, 0.0, 400.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(0.0, -20.0, 400.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(0.0, 20.0, 0.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(f64::NAN, 20.0, 400.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(0.0, f64::NAN, 400.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(0.0, 20.0, f64::NAN, 10, 1), 0..0);
        assert_eq!(
            visible_row_span(f64::NEG_INFINITY, 20.0, 400.0, 10, 1),
            0..0
        );
        assert_eq!(visible_row_span(0.0, f64::INFINITY, 400.0, 10, 1), 0..0);
        assert_eq!(visible_row_span(0.0, 20.0, f64::INFINITY, 10, 1), 0..0);
    }

    #[test]
    fn row_labels_number_only_the_first_visual_row_of_each_line() {
        // Three logical lines: line 0 wraps over display rows 0-1, line 1 over
        // rows 2-3, and line 2 over rows 4-5.
        let lines = [0usize, 0, 1, 1, 2, 2];
        let first_rows = [Some(0usize), Some(2), Some(4)];
        let labels = row_labels(0..6, |row| lines[row], |line| first_rows[line], 1);
        assert_eq!(
            labels,
            vec![
                GutterLabel {
                    buffer_line: 0,
                    line_number: 1,
                    display_row: 0,
                    active: false,
                },
                GutterLabel {
                    buffer_line: 1,
                    line_number: 2,
                    display_row: 2,
                    active: true,
                },
                GutterLabel {
                    buffer_line: 2,
                    line_number: 3,
                    display_row: 4,
                    active: false,
                },
            ]
        );
    }

    #[test]
    fn row_labels_skip_lines_scrolled_past_their_first_row() {
        let lines = [0usize, 0, 1, 1, 2, 2];
        let first_rows = [Some(0usize), Some(2), Some(4)];
        let labels = row_labels(1..4, |row| lines[row], |line| first_rows[line], 0);
        // Line 0's number is above the visible span, so its visible
        // continuation row (1) draws nothing; line 2 is below the span.
        assert_eq!(
            labels,
            vec![GutterLabel {
                buffer_line: 1,
                line_number: 2,
                display_row: 2,
                active: false,
            }]
        );
        // Extending the span to line 2's first row brings its number back.
        let labels = row_labels(1..5, |row| lines[row], |line| first_rows[line], 2);
        assert_eq!(
            labels,
            vec![
                GutterLabel {
                    buffer_line: 1,
                    line_number: 2,
                    display_row: 2,
                    active: false,
                },
                GutterLabel {
                    buffer_line: 2,
                    line_number: 3,
                    display_row: 4,
                    active: true,
                },
            ]
        );
    }

    #[test]
    fn row_labels_handle_unwrapped_trailing_and_hidden_lines() {
        // Plain document: every line has exactly one row, including the
        // trailing empty line after a final newline.
        let labels = row_labels(0..3, |row| row, |line| (line < 3).then_some(line), 2);
        assert_eq!(
            labels.iter().map(|l| l.line_number).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert!(labels[2].active);
        assert!(!labels[0].active && !labels[1].active);

        // A line without rendered rows is skipped; empty ranges are safe.
        let labels = row_labels(0..2, |row| row, |line| (line == 0).then_some(0), 0);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].line_number, 1);
        assert!(labels[0].active);
        assert!(row_labels(0..0, |row| row, Some, 0).is_empty());
    }
}
