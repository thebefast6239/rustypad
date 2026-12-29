//! Pure editor font and size resolution policy.
//!
//! Document text follows RustyFiles' `look.json` typography by default: the
//! look interface font is the first editor family candidate (falling back to
//! the monospace chain when it is not installed) and the size scales with
//! `text_percent`. An explicit local override replaces the family and/or the
//! size for the document text only; interface chrome keeps following
//! `look.json`. Everything here is independent of GPUI so the policy and the
//! font-picker list helpers can be tested without a window.

use std::ops::Range;

/// Default editor text size in logical pixels at `text_percent = 100`.
pub const BASE_EDITOR_SIZE: f32 = 15.0;

/// Smallest accepted explicit editor size override, in logical pixels.
///
/// The override range matches the Editor Font dialog stepper (9..=32 px).
/// Persisted values outside this range (for example 8 px or 33..=48 px from
/// earlier builds) normalize to `None` and fall back to following the look
/// typography.
pub const MIN_OVERRIDE_SIZE: u16 = 9;
/// Largest accepted explicit editor size override, in logical pixels.
pub const MAX_OVERRIDE_SIZE: u16 = 32;
/// Smallest size offered by the Editor Font dialog stepper.
pub const DIALOG_MIN_SIZE: u16 = MIN_OVERRIDE_SIZE;
/// Largest size offered by the Editor Font dialog stepper.
pub const DIALOG_MAX_SIZE: u16 = MAX_OVERRIDE_SIZE;
/// Maximum accepted length, in bytes, of an editor font family override.
pub const MAX_FAMILY_LEN: usize = 128;
/// Lowest `text_percent` value; lower values are clamped defensively.
pub const MIN_TEXT_PERCENT: u16 = 75;
/// Highest `text_percent` value; higher values are clamped defensively.
pub const MAX_TEXT_PERCENT: u16 = 125;
/// Final fallback family understood by GPUI's text system.
pub const SYSTEM_UI_FONT: &str = ".SystemUIFont";

/// Monospace fallback chain for the current platform, in preference order.
#[cfg(windows)]
pub const MONO_FALLBACKS: &[&str] = &["Cascadia Mono", "Cascadia Code", "Consolas", "Courier New"];
/// Monospace fallback chain for the current platform, in preference order.
#[cfg(not(windows))]
pub const MONO_FALLBACKS: &[&str] = &[
    "JetBrains Mono",
    "Menlo",
    "DejaVu Sans Mono",
    "Liberation Mono",
];

const WINDOWS_MONO_FALLBACKS: &[&str] =
    &["Cascadia Mono", "Cascadia Code", "Consolas", "Courier New"];
const OTHER_MONO_FALLBACKS: &[&str] = &[
    "JetBrains Mono",
    "Menlo",
    "DejaVu Sans Mono",
    "Liberation Mono",
];

/// Trims and validates an explicit editor font family override. Blank names,
/// names longer than [`MAX_FAMILY_LEN`] bytes, names containing control
/// characters and GPUI's internal [`SYSTEM_UI_FONT`] sentinel (compared
/// case-insensitively) are rejected, so the sentinel can never be persisted as
/// a user font override.
pub fn normalize_override_family(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_FAMILY_LEN
        || trimmed.chars().any(char::is_control)
        || trimmed.eq_ignore_ascii_case(SYSTEM_UI_FONT)
    {
        return None;
    }
    Some(trimmed.to_string())
}

/// Validates an explicit editor size override. Only
/// [`MIN_OVERRIDE_SIZE`]..=[`MAX_OVERRIDE_SIZE`] pixels (9..=32, the same range
/// as the Editor Font dialog stepper) are accepted.
pub fn normalize_override_size(value: u16) -> Option<u16> {
    (MIN_OVERRIDE_SIZE..=MAX_OVERRIDE_SIZE)
        .contains(&value)
        .then_some(value)
}

fn push_unique_choice(choices: &mut Vec<String>, name: &str) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    if choices
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(trimmed))
    {
        return;
    }
    choices.push(trimmed.to_string());
}

/// Ordered editor font family candidates for GPUI's installed-font probe.
///
/// An explicit override wins; otherwise the look file's interface font is the
/// first candidate (the default "follow RustyFiles" behavior). Both fall back
/// through the platform monospace chain and finally GPUI's system UI font.
/// The result never contains duplicates (compared case-insensitively).
pub fn editor_font_choices(
    look_font: Option<&str>,
    override_family: Option<&str>,
    platform_windows: bool,
) -> Vec<String> {
    let mut choices = Vec::new();
    if let Some(name) = override_family {
        push_unique_choice(&mut choices, name);
    }
    if choices.is_empty()
        && let Some(name) = look_font
    {
        push_unique_choice(&mut choices, name);
    }
    let fallbacks = if platform_windows {
        WINDOWS_MONO_FALLBACKS
    } else {
        OTHER_MONO_FALLBACKS
    };
    for name in fallbacks {
        push_unique_choice(&mut choices, name);
    }
    push_unique_choice(&mut choices, SYSTEM_UI_FONT);
    choices
}

/// Effective editor text size in logical pixels. An explicit override wins
/// (clamped to [`MIN_OVERRIDE_SIZE`]..=[`MAX_OVERRIDE_SIZE`]); otherwise the
/// base size scales with `text_percent` (clamped to
/// [`MIN_TEXT_PERCENT`]..=[`MAX_TEXT_PERCENT`]).
pub fn editor_px(override_size: Option<u16>, text_percent: u16) -> f32 {
    if let Some(size) = override_size {
        return f32::from(size.clamp(MIN_OVERRIDE_SIZE, MAX_OVERRIDE_SIZE));
    }
    let percent = text_percent.clamp(MIN_TEXT_PERCENT, MAX_TEXT_PERCENT);
    BASE_EDITOR_SIZE * f32::from(percent) / 100.0
}

/// Maps the Editor Font dialog's mode and values to the settings override
/// pair. Following RustyFiles clears both overrides; Custom stores the
/// normalized family and size. A field whose value is invalid normalizes to
/// `None` (callers validate dialog input before applying).
pub fn apply_choice(custom: bool, family: &str, size: u16) -> (Option<String>, Option<u16>) {
    if !custom {
        return (None, None);
    }
    (
        normalize_override_family(family),
        normalize_override_size(size),
    )
}

/// Rounded size within the dialog stepper range (9..=32 px) for an effective
/// editor pixel size. Non-finite values fall back to the minimum size.
pub fn dialog_size_from_px(px: f32) -> u16 {
    let rounded = if px.is_finite() {
        px.round()
    } else {
        f32::from(DIALOG_MIN_SIZE)
    };
    rounded.clamp(f32::from(DIALOG_MIN_SIZE), f32::from(DIALOG_MAX_SIZE)) as u16
}

/// Seeds the Editor Font dialog's custom family and size. Once the user has
/// edited the custom typography (`custom_edited`), their values are kept
/// (clamped to the dialog range); otherwise the values follow the current
/// effective look typography (`follow_family` / `follow_px`).
pub fn dialog_seed(
    custom_edited: bool,
    follow_family: &str,
    follow_px: f32,
    family: &str,
    size: u16,
) -> (String, u16) {
    if custom_edited {
        return (
            family.to_string(),
            size.clamp(DIALOG_MIN_SIZE, DIALOG_MAX_SIZE),
        );
    }
    (follow_family.to_string(), dialog_size_from_px(follow_px))
}

/// One visual row in the font picker list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontListRow {
    /// Header above the curated editing fonts.
    RecommendedHeader,
    /// Header above the remaining installed fonts.
    AllFontsHeader,
    /// A selectable installed font family.
    Font(String),
}

/// Index of the first selectable font row, if any.
pub fn first_font_row(rows: &[FontListRow]) -> Option<usize> {
    rows.iter()
        .position(|row| matches!(row, FontListRow::Font(_)))
}

/// Index of the font row whose family matches `family` case-insensitively.
/// Header rows never match.
pub fn row_for_family(rows: &[FontListRow], family: &str) -> Option<usize> {
    let needle = family.trim().to_lowercase();
    rows.iter().position(|row| match row {
        FontListRow::Font(name) => name.trim().to_lowercase() == needle,
        FontListRow::RecommendedHeader | FontListRow::AllFontsHeader => false,
    })
}

fn sort_names_ci(names: &mut [&str]) {
    names.sort_by_key(|name| name.to_lowercase());
}

/// Builds the font picker rows for the installed font names.
///
/// Installed names are deduplicated case-insensitively. With an empty filter
/// the list shows a recommended section (the provided fallback families that
/// are installed, preserving their order) followed by every remaining
/// installed family sorted alphabetically. A non-empty filter returns only
/// matching font rows (case-insensitive substring), alphabetically sorted and
/// without section headers.
pub fn build_font_rows(
    installed: &[String],
    recommended: &[&str],
    filter: &str,
) -> Vec<FontListRow> {
    let mut unique: Vec<&str> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for name in installed {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        unique.push(trimmed);
    }
    if unique.is_empty() {
        // No installed families: no orphan section headers either.
        return Vec::new();
    }

    let needle = filter.trim().to_lowercase();
    if !needle.is_empty() {
        let mut matches: Vec<&str> = unique
            .iter()
            .copied()
            .filter(|name| name.to_lowercase().contains(&needle))
            .collect();
        sort_names_ci(&mut matches);
        return matches
            .into_iter()
            .map(|name| FontListRow::Font(name.to_string()))
            .collect();
    }

    let mut rows = vec![FontListRow::RecommendedHeader];
    let mut recommended_keys: Vec<String> = Vec::new();
    let mut recommended_rows: Vec<&str> = Vec::new();
    for &candidate in recommended {
        let key = candidate.trim().to_lowercase();
        if key.is_empty() || recommended_keys.contains(&key) {
            continue;
        }
        if let Some(actual) = unique
            .iter()
            .copied()
            .find(|name| name.to_lowercase() == key)
        {
            recommended_keys.push(key);
            recommended_rows.push(actual);
        }
    }
    for name in recommended_rows {
        rows.push(FontListRow::Font(name.to_string()));
    }

    rows.push(FontListRow::AllFontsHeader);
    let mut remaining: Vec<&str> = unique
        .iter()
        .copied()
        .filter(|name| !recommended_keys.contains(&name.to_lowercase()))
        .collect();
    sort_names_ci(&mut remaining);
    for name in remaining {
        rows.push(FontListRow::Font(name.to_string()));
    }
    rows
}

/// Next/previous selectable font row from `current`, skipping headers and
/// wrapping around. Returns `None` when the list has no font rows.
pub fn next_font_row_selection(
    rows: &[FontListRow],
    current: Option<usize>,
    forward: bool,
) -> Option<usize> {
    let len = rows.len();
    if len == 0 || first_font_row(rows).is_none() {
        return None;
    }
    let step = |index: usize| -> usize {
        if forward {
            (index + 1) % len
        } else {
            (index + len - 1) % len
        }
    };
    let mut index = match current {
        Some(index) if index < len => step(index),
        Some(_) => {
            if forward {
                0
            } else {
                len - 1
            }
        }
        None => {
            if forward {
                0
            } else {
                len - 1
            }
        }
    };
    for _ in 0..len {
        if matches!(rows[index], FontListRow::Font(_)) {
            return Some(index);
        }
        index = step(index);
    }
    None
}

/// Fixed-height window of list rows that keeps `selected` visible. The window
/// is centred on the selection where possible and clamped to the list bounds.
/// `selected` values beyond the list are clamped to the last row.
pub fn font_list_window(selected: usize, visible_rows: usize, total_rows: usize) -> Range<usize> {
    if total_rows == 0 || visible_rows == 0 {
        return 0..0;
    }
    if total_rows <= visible_rows {
        return 0..total_rows;
    }
    let selected = selected.min(total_rows - 1);
    let max_start = total_rows - visible_rows;
    let start = selected.saturating_sub(visible_rows / 2).min(max_start);
    start..start + visible_rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_string()).collect()
    }

    fn row_names(rows: &[FontListRow]) -> Vec<String> {
        rows.iter()
            .filter_map(|row| match row {
                FontListRow::Font(name) => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn base_editor_size_matches_legacy_constant() {
        assert_eq!(BASE_EDITOR_SIZE, 15.0);
        assert_eq!(editor_px(None, 100), 15.0);
    }

    #[test]
    fn choices_prefer_explicit_override() {
        let choices = editor_font_choices(Some("Verdana"), Some("Consolas"), true);
        assert_eq!(choices[0], "Consolas");
        assert!(!choices.iter().any(|name| name == "Verdana"));
        assert_eq!(choices.last().map(String::as_str), Some(SYSTEM_UI_FONT));
    }

    #[test]
    fn choices_follow_look_font_by_default() {
        let choices = editor_font_choices(Some("Verdana"), None, true);
        assert_eq!(choices[0], "Verdana");
        assert_eq!(choices[1], "Cascadia Mono");
        assert!(choices.contains(&"Consolas".to_string()));
    }

    #[test]
    fn choices_without_look_or_override_use_mono_chain() {
        assert_eq!(
            editor_font_choices(None, None, true),
            fonts(&[
                "Cascadia Mono",
                "Cascadia Code",
                "Consolas",
                "Courier New",
                ".SystemUIFont"
            ])
        );
        assert_eq!(
            editor_font_choices(None, None, false),
            fonts(&[
                "JetBrains Mono",
                "Menlo",
                "DejaVu Sans Mono",
                "Liberation Mono",
                ".SystemUIFont"
            ])
        );
    }

    #[test]
    fn choices_ignore_blank_look_and_override() {
        let choices = editor_font_choices(Some("  Verdana  "), Some("   "), true);
        assert_eq!(choices[0], "Verdana");
        let choices = editor_font_choices(Some("  "), None, true);
        assert_eq!(choices[0], "Cascadia Mono");
    }

    #[test]
    fn choices_dedupe_case_insensitively() {
        let choices = editor_font_choices(None, Some("consolas"), true);
        assert_eq!(choices[0], "consolas");
        assert_eq!(
            choices
                .iter()
                .filter(|name| name.eq_ignore_ascii_case("consolas"))
                .count(),
            1
        );
        let choices = editor_font_choices(Some("Verdana"), None, false);
        assert_eq!(choices[0], "Verdana");
    }

    #[test]
    fn normalize_family_trims_and_rejects_invalid_values() {
        assert_eq!(
            normalize_override_family("  Cascadia Mono  "),
            Some("Cascadia Mono".to_string())
        );
        assert_eq!(normalize_override_family(""), None);
        assert_eq!(normalize_override_family("   "), None);
        assert_eq!(normalize_override_family("Con\nsolas"), None);
        assert_eq!(normalize_override_family("Con\ttrol"), None);
        assert_eq!(normalize_override_family("bad\u{0007}name"), None);
        let long = "x".repeat(MAX_FAMILY_LEN + 1);
        assert_eq!(normalize_override_family(&long), None);
        let limit = "x".repeat(MAX_FAMILY_LEN);
        assert_eq!(normalize_override_family(&limit), Some(limit));
        assert_eq!(normalize_override_family(SYSTEM_UI_FONT), None);
        assert_eq!(normalize_override_family(".systemuifont"), None);
        assert_eq!(normalize_override_family("  .SystemUIFont  "), None);
    }

    #[test]
    fn normalize_size_only_accepts_nine_to_thirty_two() {
        assert_eq!(normalize_override_size(0), None);
        assert_eq!(normalize_override_size(7), None);
        assert_eq!(normalize_override_size(8), None);
        assert_eq!(normalize_override_size(9), Some(9));
        assert_eq!(normalize_override_size(15), Some(15));
        assert_eq!(normalize_override_size(32), Some(32));
        assert_eq!(normalize_override_size(33), None);
        assert_eq!(normalize_override_size(48), None);
        assert_eq!(normalize_override_size(999), None);
    }

    #[test]
    fn editor_px_uses_override_and_clamps_defensively() {
        assert_eq!(editor_px(Some(20), 100), 20.0);
        assert_eq!(editor_px(Some(20), 125), 20.0);
        assert_eq!(editor_px(Some(0), 100), 9.0);
        assert_eq!(editor_px(Some(8), 100), 9.0);
        assert_eq!(editor_px(Some(33), 100), 32.0);
        assert_eq!(editor_px(Some(999), 100), 32.0);
    }

    #[test]
    fn editor_px_scales_with_text_percent() {
        assert_eq!(editor_px(None, 100), 15.0);
        assert!((editor_px(None, 87) - 13.05).abs() < 1e-4);
        assert!((editor_px(None, 112) - 16.8).abs() < 1e-4);
        assert_eq!(editor_px(None, 125), 18.75);
        assert_eq!(editor_px(None, 10), editor_px(None, MIN_TEXT_PERCENT));
        assert_eq!(editor_px(None, 400), editor_px(None, MAX_TEXT_PERCENT));
    }

    #[test]
    fn build_font_rows_groups_recommended_then_sorted_rest() {
        let installed = fonts(&[
            "Zebra Sans",
            "Consolas",
            "Arial",
            "Cascadia Mono",
            "Verdana",
        ]);
        let rows = build_font_rows(&installed, &["Cascadia Mono", "Consolas"], "");
        assert_eq!(rows[0], FontListRow::RecommendedHeader);
        assert_eq!(
            row_names(&rows[..3]),
            vec!["Cascadia Mono".to_string(), "Consolas".to_string()]
        );
        assert_eq!(rows[3], FontListRow::AllFontsHeader);
        assert_eq!(
            rows,
            vec![
                FontListRow::RecommendedHeader,
                FontListRow::Font("Cascadia Mono".into()),
                FontListRow::Font("Consolas".into()),
                FontListRow::AllFontsHeader,
                FontListRow::Font("Arial".into()),
                FontListRow::Font("Verdana".into()),
                FontListRow::Font("Zebra Sans".into()),
            ]
        );
    }

    #[test]
    fn build_font_rows_dedupes_and_excludes_recommended_from_all() {
        let installed = fonts(&["Consolas", "consolas", "Arial", "ARIAL", "  "]);
        let rows = build_font_rows(&installed, &["Consolas"], "");
        assert_eq!(
            rows,
            vec![
                FontListRow::RecommendedHeader,
                FontListRow::Font("Consolas".into()),
                FontListRow::AllFontsHeader,
                FontListRow::Font("Arial".into()),
            ]
        );
    }

    #[test]
    fn build_font_rows_ignores_uninstalled_recommended_families() {
        let installed = fonts(&["Arial", "Verdana"]);
        let rows = build_font_rows(&installed, &["Cascadia Mono", "Consolas"], "");
        assert_eq!(
            rows,
            vec![
                FontListRow::RecommendedHeader,
                FontListRow::AllFontsHeader,
                FontListRow::Font("Arial".into()),
                FontListRow::Font("Verdana".into()),
            ]
        );
    }

    #[test]
    fn build_font_rows_filters_case_insensitively_without_headers() {
        let installed = fonts(&["Verdana", "Segoe UI", "consolas", "Courier New"]);
        let rows = build_font_rows(&installed, &["Consolas"], "  CO ");
        assert_eq!(
            rows,
            vec![
                FontListRow::Font("consolas".into()),
                FontListRow::Font("Courier New".into()),
            ]
        );
        let rows = build_font_rows(&installed, &["Consolas"], "sego");
        assert_eq!(rows, vec![FontListRow::Font("Segoe UI".into())]);
    }

    #[test]
    fn build_font_rows_filter_without_matches_is_empty() {
        let installed = fonts(&["Verdana", "Consolas"]);
        assert!(build_font_rows(&installed, &["Consolas"], "NoSuchFont").is_empty());
    }

    #[test]
    fn build_font_rows_empty_installed_has_no_headers() {
        assert!(build_font_rows(&[], &["Consolas"], "").is_empty());
        assert!(build_font_rows(&[], &["Consolas"], "con").is_empty());
        let blanks = fonts(&["   ", ""]);
        assert!(build_font_rows(&blanks, &["Consolas"], "").is_empty());
    }

    #[test]
    fn next_font_row_selection_skips_headers_and_wraps() {
        let rows = vec![
            FontListRow::RecommendedHeader,
            FontListRow::Font("Cascadia Mono".into()),
            FontListRow::Font("Consolas".into()),
            FontListRow::AllFontsHeader,
            FontListRow::Font("Arial".into()),
        ];
        assert_eq!(next_font_row_selection(&rows, None, true), Some(1));
        assert_eq!(next_font_row_selection(&rows, None, false), Some(4));
        assert_eq!(next_font_row_selection(&rows, Some(1), true), Some(2));
        assert_eq!(next_font_row_selection(&rows, Some(2), true), Some(4));
        assert_eq!(next_font_row_selection(&rows, Some(4), true), Some(1));
        assert_eq!(next_font_row_selection(&rows, Some(1), false), Some(4));
        assert_eq!(next_font_row_selection(&rows, Some(4), false), Some(2));
    }

    #[test]
    fn next_font_row_selection_without_font_rows_is_none() {
        assert_eq!(next_font_row_selection(&[], None, true), None);
        let headers = vec![FontListRow::RecommendedHeader, FontListRow::AllFontsHeader];
        assert_eq!(next_font_row_selection(&headers, None, true), None);
        assert_eq!(next_font_row_selection(&headers, None, false), None);
    }

    #[test]
    fn font_list_window_keeps_selection_visible_and_clamps() {
        assert_eq!(font_list_window(0, 6, 30), 0..6);
        assert_eq!(font_list_window(2, 6, 30), 0..6);
        assert_eq!(font_list_window(3, 6, 30), 0..6);
        assert_eq!(font_list_window(4, 6, 30), 1..7);
        assert_eq!(font_list_window(10, 6, 30), 7..13);
        assert_eq!(font_list_window(29, 6, 30), 24..30);
        assert_eq!(font_list_window(300, 6, 30), 24..30);
    }

    #[test]
    fn font_list_window_handles_small_and_empty_lists() {
        assert_eq!(font_list_window(0, 6, 0), 0..0);
        assert_eq!(font_list_window(3, 0, 10), 0..0);
        assert_eq!(font_list_window(0, 6, 4), 0..4);
        assert_eq!(font_list_window(3, 6, 6), 0..6);
        assert_eq!(font_list_window(9, 6, 6), 0..6);
    }

    #[test]
    fn row_for_family_matches_case_insensitively_and_skips_headers() {
        let rows = vec![
            FontListRow::RecommendedHeader,
            FontListRow::Font("Cascadia Mono".into()),
            FontListRow::AllFontsHeader,
            FontListRow::Font("Consolas".into()),
            FontListRow::Font("Verdana".into()),
        ];
        assert_eq!(row_for_family(&rows, "Consolas"), Some(3));
        assert_eq!(row_for_family(&rows, "consolas"), Some(3));
        assert_eq!(row_for_family(&rows, "  CONSOLAS "), Some(3));
        assert_eq!(row_for_family(&rows, "Cascadia Mono"), Some(1));
        assert_eq!(row_for_family(&rows, "Verdana"), Some(4));
        assert_eq!(row_for_family(&rows, "Arial"), None);
        assert_eq!(row_for_family(&rows, ""), None);
        assert_eq!(row_for_family(&rows, "Recommended for editing"), None);
        assert_eq!(row_for_family(&[], "Consolas"), None);
        let headers_only = vec![FontListRow::RecommendedHeader, FontListRow::AllFontsHeader];
        assert_eq!(row_for_family(&headers_only, "Consolas"), None);
    }

    #[test]
    fn filter_change_keeps_selection_only_when_family_is_visible() {
        let installed = fonts(&["Consolas", "Verdana", "Courier New"]);
        let rows = build_font_rows(&installed, &["Consolas"], "co");
        assert_eq!(
            row_for_family(&rows, "Consolas"),
            Some(0),
            "chosen family stays visible for a matching filter"
        );
        assert_eq!(
            row_for_family(&rows, "Verdana"),
            None,
            "chosen family filtered out clears the highlight"
        );
        let all_rows = build_font_rows(&installed, &["Consolas"], "");
        assert_eq!(row_for_family(&all_rows, "Verdana"), Some(4));
        let empty = build_font_rows(&installed, &["Consolas"], "no-match");
        assert!(empty.is_empty());
        assert_eq!(row_for_family(&empty, "Consolas"), None);
    }

    #[test]
    fn next_font_row_selection_starts_at_first_and_last_font_rows() {
        let rows = vec![
            FontListRow::Font("Arial".into()),
            FontListRow::AllFontsHeader,
            FontListRow::Font("Consolas".into()),
            FontListRow::RecommendedHeader,
        ];
        assert_eq!(next_font_row_selection(&rows, None, true), Some(0));
        assert_eq!(next_font_row_selection(&rows, None, false), Some(2));
    }

    #[test]
    fn apply_choice_maps_follow_and_custom_modes() {
        assert_eq!(apply_choice(false, "Consolas", 20), (None, None));
        assert_eq!(apply_choice(false, "", 0), (None, None));
        assert_eq!(
            apply_choice(true, "  Consolas  ", 16),
            (Some("Consolas".to_string()), Some(16))
        );
        assert_eq!(
            apply_choice(true, "Consolas", 9),
            (Some("Consolas".to_string()), Some(9))
        );
        assert_eq!(
            apply_choice(true, "Consolas", 32),
            (Some("Consolas".to_string()), Some(32))
        );
        assert_eq!(apply_choice(true, "", 16), (None, Some(16)));
        assert_eq!(apply_choice(true, SYSTEM_UI_FONT, 16), (None, Some(16)));
        assert_eq!(
            apply_choice(true, "Consolas", 8),
            (Some("Consolas".to_string()), None)
        );
        assert_eq!(
            apply_choice(true, "Consolas", 33),
            (Some("Consolas".to_string()), None)
        );
    }

    #[test]
    fn dialog_size_from_px_rounds_and_clamps_to_dialog_range() {
        assert_eq!(dialog_size_from_px(15.0), 15);
        assert_eq!(dialog_size_from_px(13.05), 13);
        assert_eq!(dialog_size_from_px(16.8), 17);
        assert_eq!(dialog_size_from_px(9.0), 9);
        assert_eq!(dialog_size_from_px(32.0), 32);
        assert_eq!(dialog_size_from_px(1.0), 9);
        assert_eq!(dialog_size_from_px(48.0), 32);
        assert_eq!(dialog_size_from_px(f32::NAN), 9);
        assert_eq!(dialog_size_from_px(f32::INFINITY), 9);
    }

    #[test]
    fn dialog_seed_follows_until_custom_typography_is_edited() {
        let (family, size) = dialog_seed(false, "Segoe UI Variable Text", 16.8, "Consolas", 20);
        assert_eq!(family, "Segoe UI Variable Text");
        assert_eq!(size, 17);
        let (family, size) = dialog_seed(false, "Verdana", 48.0, "Consolas", 20);
        assert_eq!(family, "Verdana");
        assert_eq!(size, 32);
        let (family, size) = dialog_seed(true, "Verdana", 16.8, "Consolas", 20);
        assert_eq!(family, "Consolas");
        assert_eq!(size, 20);
        let (family, size) = dialog_seed(true, "Verdana", 16.8, "Consolas", 99);
        assert_eq!(family, "Consolas");
        assert_eq!(size, 32);
    }
}
