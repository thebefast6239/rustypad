//! Multi-tab workspace policy and dropped-path classification (no GPUI).
//!
//! Indices used here are positions in the tab strip snapshot taken by the
//! caller. The application maps them to stable tab identifiers or snapshots of
//! the tabs it is operating on. Dropped-path classification inspects path
//! metadata only to skip folders; it never reads or writes file contents.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Maximum number of dropped files opened from one drop. Folders are skipped
/// separately and do not consume the file quota; duplicates are ignored before
/// the cap is applied.
pub const MAX_DROP_FILES: usize = 20;

/// Result of classifying the paths of a drag-and-drop onto the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DropClassification {
    /// Files to open (including missing paths, whose open reports a localized
    /// error), in drop order, capped to the caller's file limit.
    pub files: Vec<PathBuf>,
    /// Number of folders (directory paths) skipped.
    pub folders: usize,
    /// Number of dropped files beyond the file cap that were not opened.
    pub excess: usize,
}

/// Splits dropped paths into files to open, skipped folders and excess files.
///
/// Empty paths are ignored, duplicates are removed by exact path equality
/// (preserving first occurrence order), directories are counted in `folders`
/// and skipped, and non-directories — including missing paths — are accepted
/// as files until `max_files` is reached; files beyond the cap are counted in
/// `excess`. Folders never consume the file quota.
pub fn classify_dropped_paths(paths: &[PathBuf], max_files: usize) -> DropClassification {
    let mut result = DropClassification::default();
    // Exact path equality dedupe in O(1) average per dropped path. `Path`'s
    // Eq/Hash ignore trailing separators and repeated separators, which keeps
    // behavior identical to a linear exact-duplicate scan.
    let mut seen: HashSet<PathBuf> = HashSet::with_capacity(paths.len());
    for path in paths {
        if path.as_os_str().is_empty() {
            continue;
        }
        if !seen.insert(path.clone()) {
            continue;
        }
        if path.is_dir() {
            result.folders += 1;
            continue;
        }
        if result.files.len() >= max_files {
            result.excess += 1;
            continue;
        }
        result.files.push(path.clone());
    }
    result
}

/// Position of a tab in the document tab strip.
pub type TabIndex = usize;

/// Whether a snapshot file written by a stale background recovery write must
/// be kept rather than removed.
///
/// A file is kept when its tab still exists and either still has unsaved
/// modifications (the file may be the only fallback snapshot when a newer
/// synchronous write failed) or the tab's current session path already owns
/// that file (a newer snapshot was written to the same path). When the tab is
/// gone, or still exists unmodified without owning the path, the stale file is
/// removed.
pub fn stale_snapshot_should_be_kept(
    tab_exists: bool,
    tab_modified: bool,
    session_path_equals_written_path: bool,
) -> bool {
    tab_exists && (tab_modified || session_path_equals_written_path)
}

/// Whether a completed, stale or skipped background recovery write should
/// re-arm the normal recovery debounce/watchdog timers instead of writing
/// immediately: only when the tab still exists, is modified and dirty, and no
/// other write is already in flight.
pub fn completion_should_rearm(
    tab_exists: bool,
    modified: bool,
    dirty: bool,
    write_in_flight: bool,
) -> bool {
    tab_exists && modified && dirty && !write_in_flight
}

/// Whether an orphan snapshot path is owned by a live tab and must therefore
/// never be deleted as an orphan. `live_paths` holds the current session and
/// in-flight snapshot paths of every open tab.
pub fn orphan_path_is_live(path: &Path, live_paths: &[PathBuf]) -> bool {
    live_paths.iter().any(|live| live == path)
}

/// Whether a tab is a pristine untitled document that may be reused by a new
/// open request or replaced without an unsaved-changes prompt.
///
/// A tab is pristine only when it has no file path, no on-disk fingerprint,
/// empty text, no unsaved edits, and no recovery snapshot state.
pub fn is_pristine_untitled(
    has_path: bool,
    has_disk: bool,
    text_empty: bool,
    modified: bool,
    has_recovery: bool,
) -> bool {
    !has_path && !has_disk && text_empty && !modified && !has_recovery
}

/// How an open request should be handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenDecision {
    /// The target is already open in this tab; activate it without reloading.
    ActivateExisting(TabIndex),
    /// Load the target into the active pristine untitled tab.
    ReusePristine(TabIndex),
    /// Open the target in a new tab.
    NewTab,
}

/// Chooses how to open a target given the existing tab holding it (if any),
/// the active tab (if any), and whether the active tab is pristine.
pub fn decide_open(
    existing: Option<TabIndex>,
    active: Option<TabIndex>,
    active_is_pristine: bool,
) -> OpenDecision {
    if let Some(existing) = existing {
        return OpenDecision::ActivateExisting(existing);
    }
    match active {
        Some(active) if active_is_pristine => OpenDecision::ReusePristine(active),
        _ => OpenDecision::NewTab,
    }
}

/// Active tab after closing `closed_index`, when `remaining_len` tabs remain.
///
/// Prefers the right neighbour (same index); when the closed tab was last,
/// activates the new last tab. Returns `None` when no tabs remain.
pub fn next_active_after_close(closed_index: TabIndex, remaining_len: usize) -> Option<TabIndex> {
    if remaining_len == 0 {
        None
    } else {
        Some(closed_index.min(remaining_len - 1))
    }
}

/// Next active tab for wrap-around navigation in a strip of `len` tabs.
///
/// Returns `0` defensively for an empty strip and clamps out-of-range
/// `active` values to the strip before wrapping.
pub fn cycle_tab(active: TabIndex, len: usize, forward: bool) -> TabIndex {
    if len == 0 {
        return 0;
    }
    let active = active.min(len - 1);
    if forward {
        (active + 1) % len
    } else {
        (active + len - 1) % len
    }
}

/// Indices of modified tabs in strip order.
pub fn modified_tab_indices(modified: &[bool]) -> Vec<TabIndex> {
    modified
        .iter()
        .enumerate()
        .filter_map(|(index, is_modified)| is_modified.then_some(index))
        .collect()
}

/// Pending modified tabs to prompt about when closing the window, in strip
/// order. Indices refer to the tab strip snapshot used to build the plan;
/// callers map them to stable tab identifiers or snap the tabs themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosePlan {
    remaining: Vec<TabIndex>,
}

impl ClosePlan {
    /// Builds a close plan from per-tab modified flags in strip order.
    pub fn new(modified: &[bool]) -> Self {
        Self {
            remaining: modified_tab_indices(modified),
        }
    }

    /// Whether no tabs remain to be prompted about.
    pub fn is_empty(&self) -> bool {
        self.remaining.is_empty()
    }
}

impl Iterator for ClosePlan {
    type Item = TabIndex;

    /// Removes and returns the next tab index to prompt about.
    fn next(&mut self) -> Option<TabIndex> {
        if self.remaining.is_empty() {
            None
        } else {
            Some(self.remaining.remove(0))
        }
    }
}

/// Scroll start after removing the tab at `removed_index` from a strip whose
/// visible window currently starts at `start`.
///
/// Removing a tab left of the window shifts the window left with it so the
/// same tabs stay visible; removing at or after the start keeps it unchanged
/// (the caller clamps the result to the remaining strip).
pub fn scroll_start_after_removal(start: TabIndex, removed_index: TabIndex) -> TabIndex {
    if removed_index < start {
        start.saturating_sub(1)
    } else {
        start
    }
}

/// Contiguous range of tabs visible from `start` within `available` width.
///
/// The tab at `start` is always included when `widths` is not empty, even if
/// that single tab is wider than `available`. `start` is clamped to the last
/// tab; an empty strip yields `0..0`.
pub fn visible_tab_window(
    start: TabIndex,
    widths: &[f32],
    available: f32,
) -> std::ops::Range<TabIndex> {
    if widths.is_empty() {
        return 0..0;
    }
    let start = start.min(widths.len() - 1);
    let mut end = start;
    let mut used = 0.0;
    while end < widths.len() {
        let next = used + widths[end].max(0.0);
        if end > start && next > available {
            break;
        }
        used = next;
        end += 1;
    }
    start..end
}

/// Chooses a scroll start that keeps `active` inside the visible tab window.
///
/// When `active` is already visible, `start` is kept unchanged. When it lies
/// left of the window, `active` becomes the first visible tab. When it lies
/// right of the window, the window scrolls right far enough to show `active`,
/// filling to the left while the tabs fit in `available`.
pub fn scroll_start_to_show(
    active: TabIndex,
    widths: &[f32],
    available: f32,
    start: TabIndex,
) -> TabIndex {
    if widths.is_empty() {
        return 0;
    }
    let active = active.min(widths.len() - 1);
    let start = start.min(widths.len() - 1);
    let visible = visible_tab_window(start, widths, available);
    if active >= visible.start && active < visible.end {
        return start;
    }
    if active < visible.start {
        return active;
    }
    let mut new_start = active;
    let mut used = widths[active].max(0.0);
    while new_start > 0 {
        let previous = widths[new_start - 1].max(0.0);
        if used + previous > available {
            break;
        }
        new_start -= 1;
        used += previous;
    }
    new_start
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_snapshot_is_kept_only_for_live_modified_or_owned_paths() {
        // Tab gone: the stale file is never kept, even if it was modified.
        assert!(!stale_snapshot_should_be_kept(false, false, false));
        assert!(!stale_snapshot_should_be_kept(false, true, false));
        assert!(!stale_snapshot_should_be_kept(false, true, true));
        // Tab exists and is still modified: keep as a fallback snapshot.
        assert!(stale_snapshot_should_be_kept(true, true, false));
        assert!(stale_snapshot_should_be_kept(true, true, true));
        // A newer snapshot owns the deterministic path: never delete it.
        assert!(stale_snapshot_should_be_kept(true, false, true));
        // Clean tab without ownership: the stale file is obsolete.
        assert!(!stale_snapshot_should_be_kept(true, false, false));
    }

    #[test]
    fn completion_rearms_only_for_existing_modified_dirty_tabs_without_write() {
        assert!(completion_should_rearm(true, true, true, false));
        assert!(!completion_should_rearm(false, true, true, false));
        assert!(!completion_should_rearm(true, false, true, false));
        assert!(!completion_should_rearm(true, true, false, false));
        assert!(!completion_should_rearm(true, true, true, true));
    }

    #[test]
    fn orphan_paths_owned_by_live_tabs_are_protected() {
        let live = PathBuf::from(r"C:\recovery\recovery-1-2.json");
        let other = PathBuf::from(r"C:\recovery\recovery-1-3.json");
        let live_paths = vec![live.clone()];
        assert!(orphan_path_is_live(&live, &live_paths));
        assert!(!orphan_path_is_live(&other, &live_paths));
        assert!(!orphan_path_is_live(&live, &[]));
        assert!(!orphan_path_is_live(
            Path::new("recovery-1-2.json"),
            &live_paths
        ));
    }

    #[test]
    fn pristine_untitled_requires_every_clean_condition() {
        assert!(is_pristine_untitled(false, false, true, false, false));
        assert!(!is_pristine_untitled(true, false, true, false, false));
        assert!(!is_pristine_untitled(false, true, true, false, false));
        assert!(!is_pristine_untitled(false, false, false, false, false));
        assert!(!is_pristine_untitled(false, false, true, true, false));
        assert!(!is_pristine_untitled(false, false, true, false, true));
    }

    #[test]
    fn decide_open_activates_existing_even_when_active_pristine() {
        assert_eq!(
            decide_open(Some(2), Some(0), true),
            OpenDecision::ActivateExisting(2)
        );
        assert_eq!(
            decide_open(Some(0), Some(0), false),
            OpenDecision::ActivateExisting(0)
        );
        assert_eq!(
            decide_open(Some(3), None, false),
            OpenDecision::ActivateExisting(3)
        );
    }

    #[test]
    fn decide_open_reuses_pristine_active_tab() {
        assert_eq!(
            decide_open(None, Some(1), true),
            OpenDecision::ReusePristine(1)
        );
        assert_eq!(
            decide_open(None, Some(0), true),
            OpenDecision::ReusePristine(0)
        );
    }

    #[test]
    fn decide_open_opens_new_tab_without_pristine_active() {
        assert_eq!(decide_open(None, Some(1), false), OpenDecision::NewTab);
        assert_eq!(decide_open(None, None, true), OpenDecision::NewTab);
        assert_eq!(decide_open(None, None, false), OpenDecision::NewTab);
    }

    #[test]
    fn next_active_after_close_chooses_right_neighbour_or_last() {
        assert_eq!(next_active_after_close(1, 3), Some(1));
        assert_eq!(next_active_after_close(0, 3), Some(0));
        assert_eq!(next_active_after_close(2, 2), Some(1));
        assert_eq!(next_active_after_close(5, 3), Some(2));
    }

    #[test]
    fn next_active_after_close_returns_none_when_empty() {
        assert_eq!(next_active_after_close(0, 0), None);
        assert_eq!(next_active_after_close(3, 0), None);
    }

    #[test]
    fn cycle_tab_wraps_forward_and_backward() {
        assert_eq!(cycle_tab(0, 3, true), 1);
        assert_eq!(cycle_tab(1, 3, true), 2);
        assert_eq!(cycle_tab(2, 3, true), 0);
        assert_eq!(cycle_tab(0, 3, false), 2);
        assert_eq!(cycle_tab(2, 3, false), 1);
        assert_eq!(cycle_tab(1, 3, false), 0);
    }

    #[test]
    fn cycle_tab_handles_empty_single_and_out_of_range() {
        assert_eq!(cycle_tab(0, 0, true), 0);
        assert_eq!(cycle_tab(4, 0, false), 0);
        assert_eq!(cycle_tab(0, 1, true), 0);
        assert_eq!(cycle_tab(0, 1, false), 0);
        // Out-of-range active tabs are clamped to the last tab first.
        assert_eq!(cycle_tab(9, 3, true), 0);
        assert_eq!(cycle_tab(9, 3, false), 1);
    }

    #[test]
    fn modified_tab_indices_preserves_order() {
        assert_eq!(
            modified_tab_indices(&[false, true, false, true, true]),
            vec![1, 3, 4]
        );
        assert_eq!(
            modified_tab_indices(&[false, false]),
            Vec::<TabIndex>::new()
        );
        assert_eq!(modified_tab_indices(&[]), Vec::<TabIndex>::new());
    }

    #[test]
    fn close_plan_orders_and_consumes_modified_tabs() {
        let mut plan = ClosePlan::new(&[true, false, true, true]);
        assert!(!plan.is_empty());
        assert_eq!(plan.clone(), ClosePlan::new(&[true, false, true, true]));
        assert_eq!(plan.next(), Some(0));
        assert_eq!(plan.next(), Some(2));
        assert_eq!(plan.next(), Some(3));
        assert_eq!(plan.next(), None);
        assert!(plan.is_empty());
    }

    #[test]
    fn close_plan_with_no_modified_tabs_is_empty() {
        let mut plan = ClosePlan::new(&[false, false, false]);
        assert!(plan.is_empty());
        assert_eq!(plan.next(), None);
        let mut empty = ClosePlan::new(&[]);
        assert!(empty.is_empty());
        assert_eq!(empty.next(), None);
    }

    #[test]
    fn scroll_start_after_removal_shifts_only_when_a_left_tab_is_removed() {
        // Removed before the visible start: the window shifts left with it.
        assert_eq!(scroll_start_after_removal(3, 0), 2);
        assert_eq!(scroll_start_after_removal(3, 2), 2);
        // Removed at the visible start: the next tab takes the same slot.
        assert_eq!(scroll_start_after_removal(3, 3), 3);
        // Removed after the visible start: no shift.
        assert_eq!(scroll_start_after_removal(3, 4), 3);
        // Start of the strip and removing the only/last tab.
        assert_eq!(scroll_start_after_removal(0, 0), 0);
        assert_eq!(scroll_start_after_removal(1, 0), 0);
        assert_eq!(scroll_start_after_removal(2, 0), 1);
    }

    #[test]
    fn visible_tab_window_fits_tabs_from_start() {
        let widths = [100.0, 120.0, 90.0, 150.0];
        assert_eq!(visible_tab_window(0, &widths, 500.0), 0..4);
        assert_eq!(visible_tab_window(0, &widths, 250.0), 0..2);
        assert_eq!(visible_tab_window(0, &widths, 219.0), 0..1);
        assert_eq!(visible_tab_window(1, &widths, 250.0), 1..3);
        assert_eq!(visible_tab_window(2, &widths, 150.0), 2..3);
        assert_eq!(visible_tab_window(3, &widths, 1000.0), 3..4);
    }

    #[test]
    fn visible_tab_window_clamps_start_and_handles_degenerate_widths() {
        let widths = [100.0, 100.0];
        assert_eq!(visible_tab_window(9, &widths, 500.0), 1..2);
        // A single tab is always shown even when it is wider than the space.
        assert_eq!(visible_tab_window(0, &widths, 50.0), 0..1);
        assert_eq!(visible_tab_window(0, &widths, 0.0), 0..1);
        assert_eq!(visible_tab_window(0, &widths, -10.0), 0..1);
        assert_eq!(visible_tab_window(0, &[], 100.0), 0..0);
        assert_eq!(visible_tab_window(4, &[], 100.0), 0..0);
    }

    #[test]
    fn scroll_start_to_show_keeps_visible_active_unchanged() {
        let widths = [100.0, 100.0, 100.0, 100.0];
        assert_eq!(scroll_start_to_show(1, &widths, 250.0, 0), 0);
        assert_eq!(scroll_start_to_show(2, &widths, 250.0, 1), 1);
    }

    #[test]
    fn scroll_start_to_show_moves_left_to_active() {
        let widths = [100.0, 100.0, 100.0, 100.0];
        assert_eq!(scroll_start_to_show(0, &widths, 250.0, 2), 0);
        assert_eq!(scroll_start_to_show(1, &widths, 250.0, 3), 1);
    }

    #[test]
    fn scroll_start_to_show_moves_right_and_fills_left_when_possible() {
        let widths = [100.0, 100.0, 100.0, 100.0];
        // Active 3 not visible from start 0 with 250: show 2..4 (both fit).
        assert_eq!(scroll_start_to_show(3, &widths, 250.0, 0), 2);
        // Active 2 not visible from start 0 with 150: only one tab fits.
        assert_eq!(scroll_start_to_show(2, &widths, 150.0, 0), 2);
        // Narrow window with uneven widths.
        let uneven = [60.0, 130.0, 100.0, 60.0];
        let start = scroll_start_to_show(3, &uneven, 160.0, 0);
        let window = visible_tab_window(start, &uneven, 160.0);
        assert!(window.contains(&3), "active tab must be visible");
        assert_eq!(start, 2, "tab 3 plus tab 2 fits, tab 1 does not");
    }

    #[test]
    fn scroll_start_to_show_handles_single_wide_and_empty_strips() {
        let widths = [300.0, 120.0];
        assert_eq!(scroll_start_to_show(0, &widths, 200.0, 0), 0);
        assert_eq!(scroll_start_to_show(1, &widths, 200.0, 0), 1);
        assert_eq!(scroll_start_to_show(0, &[], 200.0, 0), 0);
        assert_eq!(scroll_start_to_show(5, &widths, 200.0, 0), 1);
    }

    mod drop_tests {
        use super::super::*;
        use std::fs;
        use std::sync::atomic::{AtomicU64, Ordering};

        static NEXT: AtomicU64 = AtomicU64::new(0);

        struct TempDir(PathBuf);

        impl TempDir {
            fn new(label: &str) -> Self {
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "rustypad-workspace-drop-test-{}-{label}-{id}",
                    std::process::id()
                ));
                let _ = fs::remove_dir_all(&path);
                fs::create_dir_all(&path).unwrap();
                Self(path)
            }
        }

        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        #[test]
        fn drop_classification_separates_files_folders_missing_and_empty() {
            let dir = TempDir::new("separate");
            let folder = dir.0.join("folder");
            fs::create_dir_all(&folder).unwrap();
            let file = dir.0.join("notes.txt");
            fs::write(&file, "text").unwrap();
            let missing = dir.0.join("missing.txt");
            let classification = classify_dropped_paths(
                &[
                    PathBuf::new(),
                    file.clone(),
                    folder.clone(),
                    missing.clone(),
                    PathBuf::new(),
                ],
                MAX_DROP_FILES,
            );
            assert_eq!(classification.files, vec![file, missing]);
            assert_eq!(classification.folders, 1);
            assert_eq!(classification.excess, 0);
        }

        #[test]
        fn drop_classification_dedupes_paths_preserving_order() {
            let dir = TempDir::new("dedupe");
            let folder = dir.0.join("folder");
            fs::create_dir_all(&folder).unwrap();
            let first = dir.0.join("first.txt");
            let second = dir.0.join("second.txt");
            fs::write(&first, "a").unwrap();
            fs::write(&second, "b").unwrap();
            let classification = classify_dropped_paths(
                &[
                    first.clone(),
                    folder.clone(),
                    second.clone(),
                    first.clone(),
                    folder.clone(),
                    second.clone(),
                ],
                MAX_DROP_FILES,
            );
            assert_eq!(classification.files, vec![first, second]);
            assert_eq!(classification.folders, 1);
            assert_eq!(classification.excess, 0);
        }

        #[test]
        fn drop_classification_caps_files_and_counts_excess_without_folders_using_quota() {
            let dir = TempDir::new("limit");
            let folder = dir.0.join("folder");
            fs::create_dir_all(&folder).unwrap();
            let mut paths = vec![folder.clone()];
            for index in 0..(MAX_DROP_FILES + 3) {
                paths.push(dir.0.join(format!("file-{index}.txt")));
            }
            let classification = classify_dropped_paths(&paths, MAX_DROP_FILES);
            assert_eq!(classification.folders, 1);
            assert_eq!(classification.files.len(), MAX_DROP_FILES);
            assert_eq!(classification.excess, 3);
            assert_eq!(classification.files[0], paths[1]);
            assert_eq!(
                classification.files[MAX_DROP_FILES - 1],
                paths[MAX_DROP_FILES]
            );
            // Duplicate files beyond the cap are deduped before counting excess.
            let mut with_dupes = paths.clone();
            with_dupes.push(paths[1].clone());
            let deduped = classify_dropped_paths(&with_dupes, MAX_DROP_FILES);
            assert_eq!(deduped.excess, 3);
            assert_eq!(deduped.files.len(), MAX_DROP_FILES);
        }

        #[test]
        fn drop_classification_honors_custom_and_zero_limits() {
            let dir = TempDir::new("custom-limit");
            let files: Vec<PathBuf> = (0..4)
                .map(|index| dir.0.join(format!("note-{index}.txt")))
                .collect();
            let limited = classify_dropped_paths(&files, 2);
            assert_eq!(limited.files, vec![files[0].clone(), files[1].clone()]);
            assert_eq!(limited.excess, 2);
            let none = classify_dropped_paths(&files, 0);
            assert!(none.files.is_empty());
            assert_eq!(none.excess, 4);
        }

        #[test]
        fn drop_classification_keeps_unicode_and_space_names_intact() {
            let dir = TempDir::new("unicode");
            let folder = dir.0.join("папка с пробелами");
            fs::create_dir_all(&folder).unwrap();
            let cyrillic = dir.0.join("заметка с пробелами.txt");
            let emoji = dir.0.join("notes 📝.txt");
            fs::write(&cyrillic, "x").unwrap();
            fs::write(&emoji, "y").unwrap();
            let classification = classify_dropped_paths(
                &[cyrillic.clone(), folder.clone(), emoji.clone()],
                MAX_DROP_FILES,
            );
            assert_eq!(classification.files, vec![cyrillic, emoji]);
            assert_eq!(classification.folders, 1);
            assert_eq!(classification.excess, 0);
        }

        #[test]
        fn drop_classification_treats_trailing_separator_folder_as_folder() {
            let dir = TempDir::new("trailing");
            let folder = dir.0.join("dir");
            fs::create_dir_all(&folder).unwrap();
            let with_separator =
                PathBuf::from(format!("{}{}", folder.display(), std::path::MAIN_SEPARATOR));
            let classification = classify_dropped_paths(&[with_separator], MAX_DROP_FILES);
            assert!(classification.files.is_empty());
            assert_eq!(classification.folders, 1);
            assert_eq!(classification.excess, 0);
        }
    }
}
