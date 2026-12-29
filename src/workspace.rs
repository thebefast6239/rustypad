//! Pure multi-tab workspace policy (no GPUI and no file I/O).
//!
//! Indices used here are positions in the tab strip snapshot taken by the
//! caller. The application maps them to stable tab identifiers or snapshots of
//! the tabs it is operating on.

/// Position of a tab in the document tab strip.
pub type TabIndex = usize;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
