//! Main window state, menus, dialogs, and the file workflow.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::{
    App, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable as _, KeyBinding,
    ScrollHandle, Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions, actions,
    prelude::*, px, size,
};
use gpui_component::input::{
    Copy, Cut, InputEvent, InputState, Paste, Redo, SelectAll, TextareaState, Undo,
};
use gpui_platform::application;

use crate::assets::Assets;
#[cfg(windows)]
use crate::cli::is_uninstall_invocation;
use crate::cli::{StartupOptions, parse_startup_args};
use crate::document::{Document, has_very_long_line, is_large_doc_len};
use crate::encodings::{DetectionCandidate, TextEncoding};
use crate::file_dialog;
use crate::file_io::{
    ConflictKind, LoadedFile, MAX_FILE_SIZE, ReadFileError, SaveError, SaveExpectation,
    normalize_newlines, read_text_file, read_text_file_cancellable, read_text_file_with_encoding,
    read_text_file_with_encoding_cancellable, same_file_path, write_text_file,
};
use crate::find::{self, FindOptions, FindResult, MatchRange};
use crate::fonts::{self, FontListRow};
use crate::i18n::{self, Key, Language};
use crate::look::{self, LookColor, LookEvent, LookWatcher};
use crate::materials::{Materials, PollOutcome, hwnd_of};
use crate::recent::{self, RecentEntry, RecentList};
use crate::recovery::{self, ManagerSnapshot, RecoveryRecord};
use crate::session::{self, SessionRecord};
use crate::settings::{AppearanceMode, Settings, ThemeSetting};
use crate::theme::{self, Fonts, Palette, ResolvedAppearance};
use crate::workspace::{self, OpenDecision};

mod render;

/// Product name shown in menus, the title bar and dialogs.
pub const APP_NAME: &str = "rustypad";
/// Key context attached to the modal dialog surface.
pub const DIALOG_CONTEXT: &str = "rustypadDialog";
/// Key context attached to the root view.
pub const ROOT_CONTEXT: &str = "rustypadRoot";
/// Key context attached to the find/replace panel strip.
pub const FIND_CONTEXT: &str = "rustypadFind";
/// Key context attached to the find panel's virtual focus sink (non-input
/// controls only; the text fields must never inherit it, or Enter would be
/// intercepted while typing). Space activation is handled on key-up by the
/// sink itself, not by a key-down binding (see `render_find_panel`).
pub const FIND_CONTROLS_CONTEXT: &str = "rustypadFindControls";
/// Key context attached to the open menu popup. Up/Down/Left/Right/Enter are
/// bound only here while the popup owns focus; the editor and dialog contexts
/// are unaffected. Space activation is handled on key-up by the popup itself,
/// so focus does not leave the menu before Windows delivers the Space
/// character message (see `render_menu_overlay`).
pub const MENU_CONTEXT: &str = "rustypadMenu";

const TOPBAR_HEIGHT: f32 = 40.0;
const STATUSBAR_HEIGHT: f32 = 28.0;
const BASE_UI_SIZE: f32 = 12.5;
const CAPTION_BUTTON_WIDTH: f32 = 46.0;
const LOOK_POLL_INTERVAL: Duration = Duration::from_millis(500);
const RECOVERY_DEBOUNCE: Duration = Duration::from_millis(900);
const RECOVERY_MAX_INTERVAL: Duration = Duration::from_millis(2000);
/// Quiet period after the last tab, cursor, selection, scroll or path change
/// before the process's session metadata file is rewritten (best effort).
const SESSION_SAVE_DEBOUNCE: Duration = Duration::from_millis(2000);
/// Files larger than this (and within [`MAX_FILE_SIZE`]) are opened through a
/// loading placeholder tab while a worker thread reads, detects and decodes
/// them. Smaller files keep the synchronous open path.
const BACKGROUND_LOAD_THRESHOLD: u64 = 8 * 1024 * 1024;
/// Tabs whose text exceeds this size write recovery snapshots on a background
/// worker; smaller tabs keep the synchronous timer path. Pre-prompt flushes
/// stay synchronous for every size.
const RECOVERY_BACKGROUND_THRESHOLD: usize = 2 * 1024 * 1024;
/// How often the foreground task of a background load refreshes the progress
/// display and checks whether the worker has finished.
const LOAD_PROGRESS_INTERVAL: Duration = Duration::from_millis(80);
/// Quiet period after the last query, option or text change before a find
/// search starts (matches the 120 ms typing debounce in the architecture).
const FIND_DEBOUNCE: Duration = Duration::from_millis(120);
/// Documents with at most this many UTF-8 bytes search on the UI thread after
/// the debounce; larger documents search on a background worker with a
/// generation guard (the counter shows "Searching…" meanwhile).
const FIND_SYNC_THRESHOLD: usize = 2 * 1024 * 1024;
/// Rows of clearance kept around the current match when scrolling it into view.
const FIND_REVEAL_MARGIN_ROWS: usize = 1;
/// Snapshot rows visible at once in the Recovery Snapshots manager (fixed
/// paging window instead of a scroll handle).
const RECOVERY_MANAGER_VISIBLE_ROWS: usize = 5;

/// Whether a file of `size` bytes opens through the background loading tab.
/// Files above [`MAX_FILE_SIZE`] are left to the synchronous read path so the
/// ordinary too-large refusal appears immediately without a placeholder flash.
fn should_background_load(size: u64) -> bool {
    size > BACKGROUND_LOAD_THRESHOLD && size <= MAX_FILE_SIZE
}

/// Whether a tab with `text_len` bytes of text writes recovery snapshots on a
/// background worker instead of synchronously.
fn recovery_write_is_background(text_len: usize) -> bool {
    text_len > RECOVERY_BACKGROUND_THRESHOLD
}

/// Recovers a poisoned mutex instead of panicking. The guarded values are
/// short-lived I/O serialization and plain state, not invariant-bearing data.
fn lock_ignore_poison<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

actions!(
    rustypad,
    [
        NewDocument,
        OpenDocument,
        SaveDocument,
        SaveDocumentAs,
        NextTab,
        PreviousTab,
        CloseTab,
        Quit,
        DialogConfirm,
        DialogCancel,
        DialogUp,
        DialogDown,
        DialogDelete,
        DialogDeleteConfirm,
        DialogFocusNext,
        DialogFocusPrev,
        RefreshRecoveryManager,
        ToggleMenuBar,
        MenuUp,
        MenuDown,
        MenuLeft,
        MenuRight,
        MenuActivate,
        DismissMenu,
        OpenFind,
        OpenReplace,
        FindNext,
        FindPrevious,
        FindFocusNext,
        FindFocusPrevious,
        FindActivate,
        FindToggleUp,
        FindToggleDown
    ]
);

/// Keyboard shortcuts registered once at startup.
pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("ctrl-n", NewDocument, None),
        KeyBinding::new("ctrl-o", OpenDocument, None),
        KeyBinding::new("ctrl-s", SaveDocument, None),
        KeyBinding::new("ctrl-shift-s", SaveDocumentAs, None),
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PreviousTab, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        // Registered after `gpui_component::init`, so these no-context bindings
        // outrank the input engine's Ctrl+F/Ctrl+H actions (Search/Replace).
        KeyBinding::new("ctrl-f", OpenFind, None),
        KeyBinding::new("ctrl-h", OpenReplace, None),
        KeyBinding::new("f3", FindNext, None),
        KeyBinding::new("shift-f3", FindPrevious, None),
        // In the find panel, Tab/Shift+Tab move the virtual focus. The input
        // engine's own Tab handler propagates for single-line fields, so the
        // FIND_CONTEXT binding runs next; when the panel focus sink is focused
        // it is the only Tab binding. Enter only activates non-input controls
        // (FIND_CONTROLS_CONTEXT is not an ancestor of the inputs); Space uses
        // the focus sink's key-up handler for the same reason as the menu.
        KeyBinding::new("tab", FindFocusNext, Some(FIND_CONTEXT)),
        KeyBinding::new("shift-tab", FindFocusPrevious, Some(FIND_CONTEXT)),
        KeyBinding::new("enter", FindActivate, Some(FIND_CONTROLS_CONTEXT)),
        // Up and Down both toggle the focused Match case / Whole word control
        // when a panel control has virtual focus (other focus positions no-op,
        // and the input fields are outside FIND_CONTROLS_CONTEXT so their own
        // Up/Down cursor movement is unaffected).
        KeyBinding::new("up", FindToggleUp, Some(FIND_CONTROLS_CONTEXT)),
        KeyBinding::new("down", FindToggleDown, Some(FIND_CONTROLS_CONTEXT)),
        // F10 opens the File menu (or closes an open menu). It is global like
        // the other shortcuts and has no conflict with text input.
        KeyBinding::new("f10", ToggleMenuBar, None),
        // Menu popup navigation only applies while the popup owns focus
        // (MENU_CONTEXT is attached to the popup element itself). Space
        // activates on key-up via the popup's own handler: activating on
        // key-down refocuses the editor before Windows translates the same key
        // into WM_CHAR, which would insert U+0020 into the document.
        KeyBinding::new("up", MenuUp, Some(MENU_CONTEXT)),
        KeyBinding::new("down", MenuDown, Some(MENU_CONTEXT)),
        KeyBinding::new("left", MenuLeft, Some(MENU_CONTEXT)),
        KeyBinding::new("right", MenuRight, Some(MENU_CONTEXT)),
        KeyBinding::new("enter", MenuActivate, Some(MENU_CONTEXT)),
        KeyBinding::new("escape", DismissMenu, Some(ROOT_CONTEXT)),
        KeyBinding::new("enter", DialogConfirm, Some(DIALOG_CONTEXT)),
        KeyBinding::new("escape", DialogCancel, Some(DIALOG_CONTEXT)),
        KeyBinding::new("tab", DialogFocusNext, Some(DIALOG_CONTEXT)),
        KeyBinding::new("shift-tab", DialogFocusPrev, Some(DIALOG_CONTEXT)),
        KeyBinding::new("up", DialogUp, Some(DIALOG_CONTEXT)),
        KeyBinding::new("down", DialogDown, Some(DIALOG_CONTEXT)),
        KeyBinding::new("delete", DialogDelete, Some(DIALOG_CONTEXT)),
        KeyBinding::new("alt-d", DialogDeleteConfirm, Some(DIALOG_CONTEXT)),
        KeyBinding::new("f5", RefreshRecoveryManager, Some(DIALOG_CONTEXT)),
        // The editor engine binds Ctrl+Z and Ctrl+Y on Windows; add the other
        // common redo chord without replacing any of its navigation keys.
        KeyBinding::new("ctrl-shift-z", Redo, Some("Input")),
    ]
}

/// Stable identity of a document tab. Tabs keep their identity while other
/// tabs are opened or closed, so timers, subscriptions and close plans never
/// refer to a raw index that can shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct TabId(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuKind {
    File,
    Edit,
    View,
    Settings,
}

impl MenuKind {
    const ALL: [MenuKind; 4] = [
        MenuKind::File,
        MenuKind::Edit,
        MenuKind::View,
        MenuKind::Settings,
    ];

    fn label(self, language: Language) -> &'static str {
        match self {
            Self::File => i18n::text(language, Key::MenuFile),
            Self::Edit => i18n::text(language, Key::MenuEdit),
            Self::View => i18n::text(language, Key::MenuView),
            Self::Settings => i18n::text(language, Key::MenuSettings),
        }
    }

    fn index(self) -> usize {
        match self {
            Self::File => 0,
            Self::Edit => 1,
            Self::View => 2,
            Self::Settings => 3,
        }
    }
}

/// Next/previous top-level menu for Left/Right navigation, wrapping at both
/// ends.
fn adjacent_menu_kind(kind: MenuKind, forward: bool) -> MenuKind {
    let len = MenuKind::ALL.len();
    let index = kind.index().min(len.saturating_sub(1));
    let next = if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    };
    MenuKind::ALL[next]
}

/// Result of clicking a top-level menu button: clicking the open menu closes
/// it, clicking another menu switches to it.
fn toggle_menu_kind(current: Option<MenuKind>, toggled: MenuKind) -> Option<MenuKind> {
    if current == Some(toggled) {
        None
    } else {
        Some(toggled)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MenuAction {
    FileNew,
    FileOpen,
    OpenRecent(PathBuf),
    ClearRecent,
    FileSave,
    FileSaveAs,
    FileSaveWithEncoding,
    FileSaveAsUtf8,
    FileReopenWithEncoding,
    OpenRecoverySnapshots,
    FileExit,
    EditUndo,
    EditRedo,
    EditCut,
    EditCopy,
    EditPaste,
    EditSelectAll,
    EditFind,
    EditFindNext,
    EditFindPrevious,
    EditReplace,
    ToggleWordWrap,
    ToggleLineNumbers,
    AppearanceFollowRustyFiles,
    AppearanceLocal(ThemeSetting),
    EditorFont,
    ToggleRestoreSession,
    #[cfg(windows)]
    TextDefaults,
    About,
}

enum MenuRow {
    Item {
        label: String,
        shortcut: Option<String>,
        action: MenuAction,
        checkable: bool,
        checked: bool,
        disabled: bool,
    },
    Separator,
    Section(&'static str),
}

/// Whether a menu row can receive keyboard highlight and activation.
fn menu_row_actionable(row: &MenuRow) -> bool {
    matches!(
        row,
        MenuRow::Item {
            disabled: false,
            ..
        }
    )
}

/// Next actionable menu row from `current` in `down` direction, wrapping at
/// both ends and skipping separators, section headers and disabled items. With
/// no current row it starts at the first actionable row going down or the last
/// one going up. Returns `None` when no row is actionable.
fn next_menu_row(rows: &[MenuRow], current: Option<usize>, down: bool) -> Option<usize> {
    let len = rows.len();
    if len == 0 {
        return None;
    }
    let Some(start) = current.filter(|&index| index < len) else {
        return if down {
            rows.iter().position(menu_row_actionable)
        } else {
            rows.iter().rposition(menu_row_actionable)
        };
    };
    for step in 1..=len {
        let candidate = if down {
            (start + step) % len
        } else {
            (start + len - step) % len
        };
        if menu_row_actionable(&rows[candidate]) {
            return Some(candidate);
        }
    }
    None
}

/// Action for a menu row, re-checking that the row is an enabled item. Returns
/// `None` for separators, sections, disabled items and out-of-range indices.
fn menu_row_action(rows: &[MenuRow], index: usize) -> Option<MenuAction> {
    match rows.get(index) {
        Some(MenuRow::Item {
            action,
            disabled: false,
            ..
        }) => Some(action.clone()),
        _ => None,
    }
}

/// Row activated by Enter/Space for the current menu highlight. Mouse-opened
/// menus start with no highlight and activate the first actionable row, the
/// same row a first Down press would highlight. A highlighted non-actionable
/// row never activates anything.
fn menu_activation_index(rows: &[MenuRow], highlight: Option<usize>) -> Option<usize> {
    match highlight {
        Some(index) => menu_row_actionable(rows.get(index)?).then_some(index),
        None => next_menu_row(rows, None, true),
    }
}

/// Whether a just-activated menu should return focus to the editor: only when
/// the closing popup still owns focus (the action did not move it elsewhere)
/// and no dialog or file picker is active.
fn menu_activation_should_refocus_editor(
    menu_focused: bool,
    dialog_open: bool,
    picker_busy: bool,
) -> bool {
    menu_focused && !dialog_open && !picker_busy
}

/// Label for a recent-file menu row. Missing entries append the localized
/// "(not found)" suffix; the name itself is shortened further so the suffix
/// stays intact inside the File menu width.
fn recent_menu_label(entry: &RecentEntry, missing_label: &str) -> String {
    if !entry.missing {
        return entry.label.clone();
    }
    // Space, two parentheses and the localized suffix take this many chars.
    let suffix_chars = missing_label.chars().count() + 3;
    let name_budget = 30usize.saturating_sub(suffix_chars).max(8);
    format!(
        "{} ({missing_label})",
        recent::ellipsize_middle(&entry.label, name_budget)
    )
}

/// Builds the File-menu row for one recent file. Missing files stay as disabled
/// rows with the localized missing suffix; both states keep the trailing folder
/// hint when present.
fn recent_menu_row(entry: &RecentEntry, missing_label: &str) -> MenuRow {
    let label = recent_menu_label(entry, missing_label);
    MenuRow::Item {
        label,
        shortcut: (!entry.detail.is_empty()).then(|| entry.detail.clone()),
        action: MenuAction::OpenRecent(entry.path.clone()),
        checkable: false,
        checked: false,
        disabled: entry.missing,
    }
}

/// One pending unsaved-changes prompt in a close sequence.
///
/// `tab` is the tab currently being asked about. `remaining` lists the other
/// modified tabs (in strip order) that were part of the same close request and
/// still need to be resolved. `close_window` distinguishes closing the whole
/// window from closing a single tab.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CloseStep {
    tab: TabId,
    remaining: Vec<TabId>,
    close_window: bool,
}

/// Work to continue after a save (or reload) succeeds.
#[derive(Clone, Debug, PartialEq, Eq)]
enum PendingAction {
    CloseStep(CloseStep),
    ReopenEncoding { tab: TabId },
}

/// Everything a save attempt carries besides the tab and destination: an
/// optional target encoding (explicit conversion) and the continuation to run
/// after a successful write. Both survive Save As picker round-trips and
/// conflict prompts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SaveRequest {
    encoding_override: Option<TextEncoding>,
    continuation: Option<PendingAction>,
}

/// What an unsaved-changes prompt continues with after the user chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
enum UnsavedNext {
    Close(CloseStep),
    ReopenEncoding { tab: TabId },
}

impl UnsavedNext {
    fn tab(&self) -> TabId {
        match self {
            Self::Close(step) => step.tab,
            Self::ReopenEncoding { tab } => *tab,
        }
    }
}

/// Which list of encodings the chooser offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EncodingMode {
    Reopen,
    Save,
}

impl EncodingMode {
    fn choices(self) -> &'static [TextEncoding] {
        match self {
            Self::Reopen => TextEncoding::REOPEN_CHOICES,
            Self::Save => TextEncoding::SAVE_CHOICES,
        }
    }
}

/// Initial selection for the Save-mode encoding chooser: the document's
/// current encoding when it is an offered save choice, otherwise UTF-8
/// (BOM-less UTF-16 is not offered for saving).
fn save_mode_initial(encoding: TextEncoding) -> TextEncoding {
    if TextEncoding::SAVE_CHOICES.contains(&encoding) {
        encoding
    } else {
        TextEncoding::Utf8
    }
}

/// A queued batch of files being opened one after another. The batch stays
/// alive while an ambiguous-encoding dialog waits for the user's choice.
#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenBatch {
    startup: bool,
    errors: Vec<(String, ReadFileError)>,
    opened_any: bool,
}

/// What the "Save as UTF-8" button in the unrepresentable-text dialog should
/// do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Utf8Rescue {
    /// The document is already UTF-8 (only the failed save attempt carried
    /// another encoding override), so a normal save is enough.
    NormalSave,
    /// The document uses another encoding and needs conversion confirmation.
    ConfirmConversion,
}

/// Chooses the follow-up for "Save as UTF-8" after an unrepresentable save.
fn utf8_rescue_action(current: TextEncoding) -> Utf8Rescue {
    if current == TextEncoding::Utf8 {
        Utf8Rescue::NormalSave
    } else {
        Utf8Rescue::ConfirmConversion
    }
}

/// Language-free content of a message dialog or queued notice.
///
/// Titles and messages are rendered from these fields every frame with
/// [`notice_title`] and [`notice_message`], so a live `look.json` language
/// switch updates an open dialog or queued notice without recreating it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum NoticeContent {
    /// One or more files failed to open; the title is the "too large" variant
    /// only when every failure is a size refusal.
    ReadErrors(Vec<(String, ReadFileError)>),
    /// Reopening a tab with a chosen encoding failed.
    ReadError(ReadFileError),
    /// Reloading a changed file from disk failed.
    ReloadError(ReadFileError),
    /// Saving failed for a reason without a dedicated conflict dialog.
    SaveError(SaveError),
    /// Save As found that the chosen symbolic link had been retargeted.
    SaveAsRetargeted {
        /// Display name of the chosen destination file.
        name: String,
    },
    /// The native Open/Save dialog could not be shown.
    FileDialogError,
    /// A drop skipped folders; any dropped files were still opened.
    DropFolders {
        /// Number of skipped folders.
        count: usize,
    },
    /// A drop exceeded the per-drop file limit.
    DropTooMany {
        /// Total distinct file paths dropped.
        total_files: usize,
        /// Maximum number of files opened per drop.
        max: usize,
    },
    /// Outcome of a Windows "default text editor" change.
    DefaultsOutcome(Key),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Dialog {
    Unsaved {
        next: UnsavedNext,
    },
    Conflict {
        tab: TabId,
        path: PathBuf,
        kind: ConflictKind,
        continuation: Option<PendingAction>,
        encoding_override: Option<TextEncoding>,
    },
    StartupOpenError {
        content: NoticeContent,
    },
    Message {
        content: NoticeContent,
    },
    Recovered {
        record: RecoveryRecord,
    },
    RecoveryManager,
    RecoveryDeleteConfirm {
        record: RecoveryRecord,
    },
    AmbiguousEncoding {
        path: PathBuf,
        candidates: Vec<DetectionCandidate>,
        selected: Option<TextEncoding>,
    },
    EncodingChooser {
        tab: TabId,
        mode: EncodingMode,
        selected: TextEncoding,
    },
    ConvertConfirm {
        tab: TabId,
        target: TextEncoding,
        from_chooser: bool,
    },
    Unrepresentable {
        tab: TabId,
        encoding: TextEncoding,
        count: usize,
        samples: Vec<char>,
    },
    ReplaceAll {
        tab: TabId,
        query: String,
        replacement: String,
        options: FindOptions,
        count: usize,
    },
    /// Marker for the Editor Font dialog; its live state lives in
    /// `Editor::font_dialog` because it owns an input entity.
    EditorFont,
    #[cfg(windows)]
    TextDefaults,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ButtonKind {
    Primary,
    Secondary,
}

/// Recovery dialog error shown inline when a recovery action failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecoveryDialogError {
    RestoreFailed,
    DiscardFailed,
}

/// Virtual-focus controls of the Recovery Snapshots manager. Row selection is
/// represented by `focus == None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecoveryControl {
    Restore,
    Delete,
    Refresh,
    Close,
}

/// Virtual-focus order of the Recovery Snapshots manager's controls.
const RECOVERY_CONTROLS: [RecoveryControl; 4] = [
    RecoveryControl::Restore,
    RecoveryControl::Delete,
    RecoveryControl::Refresh,
    RecoveryControl::Close,
];

/// Whether a manager control is enabled: Restore and Delete need a selected
/// dead-owner snapshot; Refresh and Close are always available.
fn recovery_control_enabled(control: RecoveryControl, has_dead_selection: bool) -> bool {
    match control {
        RecoveryControl::Restore | RecoveryControl::Delete => has_dead_selection,
        RecoveryControl::Refresh | RecoveryControl::Close => true,
    }
}

/// Next/previous enabled manager stop for Tab/Shift+Tab. `None` represents the
/// row list: it is a stop only while a dead-owner row is selected, so the cycle
/// is `None (row list) → Restore → Delete → Refresh → Close → None` with a dead
/// selection and `Refresh ↔ Close` without one. Disabled stops are skipped; a
/// stale current stop enters the cycle at the first/last enabled stop.
fn recovery_focus_step(
    current: Option<RecoveryControl>,
    forward: bool,
    has_dead_selection: bool,
) -> Option<RecoveryControl> {
    let mut stops: Vec<Option<RecoveryControl>> = Vec::with_capacity(RECOVERY_CONTROLS.len() + 1);
    if has_dead_selection {
        stops.push(None);
    }
    for control in RECOVERY_CONTROLS {
        if recovery_control_enabled(control, has_dead_selection) {
            stops.push(Some(control));
        }
    }
    let Some(current_index) = stops.iter().position(|stop| *stop == current) else {
        return if forward {
            stops.first().copied().flatten()
        } else {
            stops.last().copied().flatten()
        };
    };
    let len = stops.len();
    let next = if forward {
        (current_index + 1) % len
    } else {
        (current_index + len - 1) % len
    };
    stops.get(next).copied().flatten()
}

/// Clears a Restore/Delete virtual focus when the list no longer has a selected
/// dead-owner row (for example after Refresh or Delete removed the last one).
/// The clamped stop becomes the row list (`None`); Refresh and Close stay
/// focused.
fn recovery_focus_clamped(
    focus: Option<RecoveryControl>,
    has_dead_selection: bool,
) -> Option<RecoveryControl> {
    match focus {
        Some(control) if !recovery_control_enabled(control, has_dead_selection) => None,
        other => other,
    }
}

/// State of the modal Recovery Snapshots manager while `Dialog::RecoveryManager`
/// (or its delete confirmation) is open.
struct RecoveryManagerState {
    entries: Vec<ManagerSnapshot>,
    selected: Option<usize>,
    error: Option<Key>,
    /// First row of the fixed paging window.
    stack_start: usize,
    /// Virtual-focus control; `None` means the row list.
    focus: Option<RecoveryControl>,
}

impl RecoveryManagerState {
    /// Whether a non-live (dead-owner) snapshot row is currently selected.
    fn has_dead_selection(&self) -> bool {
        self.selected
            .and_then(|index| self.entries.get(index))
            .is_some_and(|entry| !entry.live)
    }
}

/// Which localized startup notice applies to session files that were skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SessionNoticeKind {
    Missing,
    Skipped,
}

/// Structured startup notice listing session files that were not reopened.
/// The localized text is derived at render time so a language change updates
/// the strip immediately.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SessionNotice {
    kind: SessionNoticeKind,
    names: Vec<String>,
}

impl SessionNotice {
    fn text(&self, language: Language) -> String {
        match self.kind {
            SessionNoticeKind::Missing => i18n::session_missing_notice(language, &self.names),
            SessionNoticeKind::Skipped => i18n::session_skipped_notice(language, &self.names),
        }
    }
}

/// What the root Escape action should dismiss, in precedence order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EscapeTarget {
    Dialog,
    Menu,
    Find,
    Notice,
    None,
}

/// Root Escape precedence: a modal dialog owns Escape; otherwise the open menu
/// closes first, then the find panel, then the dismissible session notice.
fn root_escape_target(
    dialog_open: bool,
    menu_open: bool,
    find_open: bool,
    notice_open: bool,
) -> EscapeTarget {
    if dialog_open {
        EscapeTarget::Dialog
    } else if menu_open {
        EscapeTarget::Menu
    } else if find_open {
        EscapeTarget::Find
    } else if notice_open {
        EscapeTarget::Notice
    } else {
        EscapeTarget::None
    }
}

/// Per-tab session state for local recovery snapshots.
struct RecoveryState {
    session_stamp: u64,
    session_path: Option<PathBuf>,
    pending_source: Option<RecoveryRecord>,
    dirty: bool,
    trailing_seq: u64,
    max_seq: u64,
    max_armed: bool,
    write_failed: bool,
    cleanup_failed: bool,
    /// Version of the tab's text for recovery writes. Incremented on every
    /// change, on clear/restore and on a synchronous snapshot write, so an
    /// in-flight background write can tell whether newer edits happened.
    text_seq: u64,
    /// Bumped on clear, restore/handoff and synchronous writes. A background
    /// worker checks it after acquiring the write lock and skips writing when
    /// the generation changed, so a stale snapshot can never overwrite or
    /// resurrect a newer/cleared one.
    generation: Arc<AtomicU64>,
    /// Whether a background snapshot write is currently in flight for this tab.
    write_in_flight: bool,
    /// The `text_seq` captured by the in-flight background write.
    in_flight_seq: u64,
    /// Deterministic snapshot path of the in-flight background write. Kept on
    /// the tab so a clear/close can remove a just-written stale file even
    /// before the completion callback runs.
    in_flight_path: Option<PathBuf>,
}

impl RecoveryState {
    fn new() -> Self {
        Self {
            session_stamp: recovery::new_session_stamp(),
            session_path: None,
            pending_source: None,
            dirty: false,
            trailing_seq: 0,
            max_seq: 0,
            max_armed: false,
            write_failed: false,
            cleanup_failed: false,
            text_seq: 0,
            generation: Arc::new(AtomicU64::new(0)),
            write_in_flight: false,
            in_flight_seq: 0,
            in_flight_path: None,
        }
    }
}

/// A file being read for a placeholder tab in the background.
struct TabLoad {
    request_id: u64,
    /// Absolute path being opened; shown in the tab label, title bar, status
    /// bar and error labels while the document itself does not exist yet.
    path: PathBuf,
    /// Raw size reported by file metadata (bytes). Progress is the number of
    /// raw bytes read so far.
    total: u64,
    progress: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
    /// Set once the user clicked Cancel; the tab is removed when the worker
    /// reports that it stopped.
    cancelling: bool,
    /// Whether the placeholder reused an existing pristine untitled tab; such
    /// a placeholder reverts to pristine instead of being removed on failure
    /// or cancellation.
    reused_pristine: bool,
}

/// Result of the background worker for a large-document recovery snapshot.
enum BackgroundRecoveryWrite {
    /// A newer synchronous write or clear bumped the generation before the
    /// worker acquired the lock; nothing was written.
    Skipped,
    /// The atomic snapshot write was attempted.
    Written(std::io::Result<PathBuf>),
}

/// Which find/replace text field an input event came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FindField {
    Query,
    Replace,
}

impl FindField {
    fn control(self) -> FindControl {
        match self {
            Self::Query => FindControl::Query,
            Self::Replace => FindControl::ReplaceField,
        }
    }
}

/// One virtual-focus stop in the find/replace panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FindControl {
    Query,
    ReplaceField,
    MatchCase,
    WholeWord,
    Prev,
    Next,
    ReplaceOne,
    ReplaceAll,
    Close,
}

const FIND_MODE_CONTROLS: [FindControl; 6] = [
    FindControl::Query,
    FindControl::MatchCase,
    FindControl::WholeWord,
    FindControl::Prev,
    FindControl::Next,
    FindControl::Close,
];

const REPLACE_MODE_CONTROLS: [FindControl; 9] = [
    FindControl::Query,
    FindControl::ReplaceField,
    FindControl::MatchCase,
    FindControl::WholeWord,
    FindControl::Prev,
    FindControl::Next,
    FindControl::ReplaceOne,
    FindControl::ReplaceAll,
    FindControl::Close,
];

/// Virtual-focus order for the find panel in the given mode.
fn find_controls(replace_mode: bool) -> &'static [FindControl] {
    if replace_mode {
        &REPLACE_MODE_CONTROLS
    } else {
        &FIND_MODE_CONTROLS
    }
}

/// Position of `control` in the panel's virtual-focus order.
fn find_control_index(replace_mode: bool, control: FindControl) -> usize {
    find_controls(replace_mode)
        .iter()
        .position(|candidate| *candidate == control)
        .unwrap_or(0)
}

/// Next virtual-focus index, wrapping at both ends.
///
/// Only used by tests: interactive focus movement uses
/// [`next_enabled_control`], which skips disabled controls.
#[cfg(test)]
fn find_focus_step(index: usize, len: usize, forward: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let index = index.min(len - 1);
    if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    }
}

/// The text field a control focuses, when it is one of the two fields.
fn find_control_field(control: FindControl) -> Option<FindField> {
    match control {
        FindControl::Query => Some(FindField::Query),
        FindControl::ReplaceField => Some(FindField::Replace),
        _ => None,
    }
}

/// Whether a find panel control is enabled for activation and keyboard focus.
///
/// Query/replace fields, toggles and Close are always enabled while the panel
/// can be used. Prev/Next and Replace/Replace All need a non-empty query, no
/// search in flight, and at least one match. Disabled controls are skipped by
/// Tab/Shift+Tab and never receive the focus ring.
fn find_control_enabled(
    control: FindControl,
    query_empty: bool,
    searching: bool,
    total: usize,
    actions_allowed: bool,
) -> bool {
    if !actions_allowed {
        return false;
    }
    match control {
        FindControl::Query
        | FindControl::ReplaceField
        | FindControl::MatchCase
        | FindControl::WholeWord
        | FindControl::Close => true,
        FindControl::Prev
        | FindControl::Next
        | FindControl::ReplaceOne
        | FindControl::ReplaceAll => !query_empty && !searching && total > 0,
    }
}

/// Next enabled index in `order` after `current`, wrapping at both ends and
/// skipping indices for which `enabled` is false. Returns `current` when
/// nothing is enabled or `order` is empty. When `current` is not part of
/// `order`, scanning starts from the beginning (forward) or end (backward).
fn next_enabled_control(
    order: &[usize],
    current: usize,
    forward: bool,
    enabled: impl Fn(usize) -> bool,
) -> usize {
    if order.is_empty() {
        return current;
    }
    if let Some(position) = order.iter().position(|&index| index == current) {
        let len = order.len();
        let mut pos = position;
        for _ in 0..len {
            pos = if forward {
                (pos + 1) % len
            } else {
                (pos + len - 1) % len
            };
            let index = order[pos];
            if enabled(index) {
                return index;
            }
        }
        current
    } else if forward {
        order
            .iter()
            .copied()
            .find(|&index| enabled(index))
            .unwrap_or(current)
    } else {
        order
            .iter()
            .rev()
            .copied()
            .find(|&index| enabled(index))
            .unwrap_or(current)
    }
}

/// Per-tab find/replace state, created lazily the first time the panel opens
/// for that tab. Kept while the panel is closed so the last query,
/// replacement, options and matches survive reopening and F3/Shift+F3 still
/// work on the tab's last query.
struct FindState {
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    query_text: String,
    replacement_text: String,
    options: FindOptions,
    matches: FindResult,
    current: Option<usize>,
    dirty: bool,
    searching: bool,
    generation: u64,
    open: bool,
    replace_mode: bool,
    /// Index into `find_controls(replace_mode)` of the virtually focused
    /// control.
    focus_index: usize,
    /// Overrides the anchor offset used by the next applied search result
    /// (set after Replace one / Replace All).
    anchor_override: Option<usize>,
    /// Direction for a navigation-triggered search result.
    nav_forward: Option<bool>,
    /// Select the current match on the next applied result even while the
    /// panel is closed (F3/Shift+F3 on a large document).
    reveal_on_result: bool,
    _subscriptions: Vec<Subscription>,
}

impl FindState {
    /// Applies the text-change invalidation rule (see
    /// [`find::FindInvalidation::on_text_changed`]): any in-flight search or
    /// debounce timer captured an older generation and can no longer apply,
    /// cached matches become dirty, and pending navigation/reveal/anchor work
    /// is dropped.
    fn invalidate_for_text_change(&mut self) {
        let mut pending = find::FindInvalidation {
            generation: self.generation,
            dirty: self.dirty,
            searching: self.searching,
            reveal_on_result: self.reveal_on_result,
            nav_forward: self.nav_forward,
            anchor_override: self.anchor_override,
        };
        pending.on_text_changed();
        self.generation = pending.generation;
        self.dirty = pending.dirty;
        self.searching = pending.searching;
        self.reveal_on_result = pending.reveal_on_result;
        self.nav_forward = pending.nav_forward;
        self.anchor_override = pending.anchor_override;
    }

    /// Starts a fresh synchronous scan: bumps the generation so an in-flight
    /// debounce timer or background search becomes stale, and clears the
    /// `searching` flag. The anchor override is left for the caller to consume.
    fn begin_sync_scan(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.searching = false;
        self.reveal_on_result = false;
        self.nav_forward = None;
        self.generation
    }
}

/// Number of font rows visible at once in the Editor Font dialog list window.
const FONT_LIST_VISIBLE_ROWS: usize = 6;

/// Virtual-focus stops of the Editor Font dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FontControl {
    Filter,
    FontList,
    SizeMinus,
    SizePlus,
    Cancel,
    Apply,
}

const FONT_CUSTOM_CONTROLS: [FontControl; 6] = [
    FontControl::Filter,
    FontControl::FontList,
    FontControl::SizeMinus,
    FontControl::SizePlus,
    FontControl::Cancel,
    FontControl::Apply,
];

const FONT_FOLLOW_CONTROLS: [FontControl; 2] = [FontControl::Cancel, FontControl::Apply];

/// Virtual-focus order for the Editor Font dialog in the given mode.
fn font_controls(custom: bool) -> &'static [FontControl] {
    if custom {
        &FONT_CUSTOM_CONTROLS
    } else {
        &FONT_FOLLOW_CONTROLS
    }
}

/// Whether a font dialog control is enabled and reachable by Tab/Space.
/// FontList needs visible installed-font rows; the size steppers stop at the
/// dialog's size bounds; Apply needs a valid custom family.
fn font_control_enabled(
    control: FontControl,
    custom: bool,
    has_font_rows: bool,
    size: u16,
    apply_enabled: bool,
) -> bool {
    match control {
        FontControl::Filter => custom,
        FontControl::FontList => custom && has_font_rows,
        FontControl::SizeMinus => custom && size > fonts::DIALOG_MIN_SIZE,
        FontControl::SizePlus => custom && size < fonts::DIALOG_MAX_SIZE,
        FontControl::Cancel => true,
        FontControl::Apply => apply_enabled,
    }
}

/// Next enabled font dialog control for Tab/Shift+Tab, wrapping at both ends.
fn font_focus_step(
    current: FontControl,
    forward: bool,
    custom: bool,
    has_font_rows: bool,
    size: u16,
    apply_enabled: bool,
) -> FontControl {
    let controls = font_controls(custom);
    let order: Vec<usize> = (0..controls.len()).collect();
    let current_index = controls
        .iter()
        .position(|control| *control == current)
        .unwrap_or(usize::MAX);
    let next = next_enabled_control(&order, current_index, forward, |index| {
        controls.get(index).is_some_and(|control| {
            font_control_enabled(*control, custom, has_font_rows, size, apply_enabled)
        })
    });
    controls.get(next).copied().unwrap_or(FontControl::Cancel)
}

/// Keeps a font dialog's virtual focus on an enabled control present in the
/// current mode, falling back to Cancel. Switching to Follow clears a focus
/// that only exists in Custom mode.
fn font_focus_clamped(
    control: FontControl,
    custom: bool,
    has_font_rows: bool,
    size: u16,
    apply_enabled: bool,
) -> FontControl {
    let controls = font_controls(custom);
    if controls.contains(&control)
        && font_control_enabled(control, custom, has_font_rows, size, apply_enabled)
    {
        control
    } else {
        FontControl::Cancel
    }
}

/// Live state of the modal Editor Font dialog. It owns the search field
/// entity and its subscription, so closing the dialog drops both.
struct FontDialogState {
    /// `false` = Follow RustyFiles, `true` = custom family/size override.
    custom: bool,
    /// Currently chosen custom family (preview + applied value).
    family: String,
    /// Currently chosen custom size in pixels (dialog range 9..=32).
    size: u16,
    /// Whether the user explicitly changed the custom family or size in this
    /// dialog session. Until then, switching to Custom reseeds the values from
    /// the current follow typography (so a live look change is not stale).
    custom_edited: bool,
    /// Current text of the font search field.
    filter: String,
    /// Rows for the current filter and installed font list.
    rows: Vec<FontListRow>,
    /// Highlighted row index in `rows` (always a font row when `Some`).
    selected_row: Option<usize>,
    /// First visible row of the fixed-height list window.
    scroll_start: usize,
    /// Single-line font search field created when the dialog opens.
    filter_input: Entity<InputState>,
    /// Effective editor family while following RustyFiles.
    follow_family: String,
    /// Effective editor size in pixels while following RustyFiles.
    follow_px: f32,
    /// Installed font families cached when the dialog opened.
    installed: Vec<String>,
    /// Virtual-focus control. Filter means the search field itself holds focus.
    focus: FontControl,
    /// Keeps the filter field's input events connected while the dialog exists.
    _subscription: Subscription,
}

impl FontDialogState {
    /// Recomputes the visible window start from the highlighted row.
    fn sync_window(&mut self) {
        let selected = self.selected_row.unwrap_or(0);
        let range = fonts::font_list_window(selected, FONT_LIST_VISIBLE_ROWS, self.rows.len());
        self.scroll_start = range.start;
    }
}

/// Cloned font family name from a list row, or `None` for header rows.
fn font_row_name(row: Option<&FontListRow>) -> Option<String> {
    match row {
        Some(FontListRow::Font(name)) => Some(name.clone()),
        _ => None,
    }
}

/// Session-relevant editor geometry of one tab. Editor state notifications
/// also fire on cursor blinking, so the session-save debounce is only
/// rescheduled when this signature actually changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SessionGeometry {
    cursor: usize,
    anchor: Option<usize>,
    scroll_y_bits: u64,
}

/// Reads a tab editor's current cursor, selection anchor and scroll offset.
fn session_geometry_of(state: &TextareaState) -> SessionGeometry {
    let (range, reversed) = state
        .selections()
        .into_iter()
        .next()
        .unwrap_or((0..0, false));
    let cursor = if reversed { range.start } else { range.end };
    let anchor = if range.is_empty() {
        None
    } else if reversed {
        Some(range.end)
    } else {
        Some(range.start)
    };
    let scroll_y = state.scroll_y_f64();
    let scroll_y = if scroll_y.is_finite() && scroll_y < 0.0 {
        scroll_y
    } else {
        0.0
    };
    SessionGeometry {
        cursor,
        anchor,
        scroll_y_bits: scroll_y.to_bits(),
    }
}

/// One open document tab. The editor entity stays alive (and preserves its
/// cursor, selection, scroll position and undo history) while the tab is
/// inactive; only the active tab is rendered.
struct Tab {
    id: TabId,
    editor: Entity<TextareaState>,
    document: Document,
    modified: bool,
    recovery: RecoveryState,
    /// Last session-relevant geometry seen for this tab.
    session_geometry: SessionGeometry,
    /// Present while a large file is loading into this placeholder tab.
    load: Option<TabLoad>,
    /// Large-document modified mode: the document is over
    /// [`crate::document::LARGE_DOC_THRESHOLD`], keeps no saved-text copy and
    /// counts any edit as modified until the next save or load.
    large_doc: bool,
    /// The text contains a line longer than
    /// [`crate::document::LONG_LINE_BYTES`], so word wrap is forced off for
    /// this tab as a performance guard.
    wrap_forced_off: bool,
    /// Word wrap last applied to the editor state; avoids re-laying out a tab
    /// when the effective value did not change.
    soft_wrap: bool,
    /// Per-tab find/replace state, created lazily on the first find open.
    find: Option<FindState>,
    /// Keeps the per-tab editor subscriptions alive while the tab exists;
    /// dropping the tab drops them and releases the editor entity.
    _subscriptions: Vec<Subscription>,
}

/// Startup data passed from [`run`] into the window view.
struct StartupState {
    startup: StartupOptions,
    settings: Settings,
    fonts: Fonts,
    appearance: ResolvedAppearance,
    language: Language,
    watcher: LookWatcher,
    recovery_dir: Option<PathBuf>,
    recovery_cleanup_failed: bool,
    system_accent: Option<LookColor>,
}

/// The main editor view.
pub struct Editor {
    tabs: Vec<Tab>,
    active: TabId,
    next_tab_id: u64,
    next_load_request: u64,
    /// Serializes every recovery snapshot write/removal (synchronous paths and
    /// background workers of all tabs) so temporary files and final renames
    /// cannot interleave or leave an older snapshot newest.
    recovery_write_lock: Arc<Mutex<()>>,
    /// Set once the window is actually closing; stops background completions
    /// from continuing the open queue or updating a dying view.
    closing: bool,
    tab_scroll_start: usize,
    dialog: Option<Dialog>,
    open_queue: VecDeque<PathBuf>,
    open_batch: Option<OpenBatch>,
    open_menu: Option<MenuKind>,
    /// Highlighted actionable row of the open menu popup.
    menu_highlight: Option<usize>,
    /// Scroll state of the open menu popup (kept across frames).
    menu_scroll: ScrollHandle,
    picker_busy: bool,
    /// Persistent recent-files list (`recent.json` beside settings).
    recent: RecentList,
    /// Cached File-menu recent rows. Existence is checked once when the File
    /// menu opens and again after the list changes; `menu_rows` never touches
    /// the filesystem per frame.
    recent_menu: Option<Vec<RecentEntry>>,
    /// Structured notices queued by a drop (skipped folders, excess files).
    /// Rendered in the current interface language and shown one after another
    /// as modal dialogs once the open batch finishes and no other dialog is
    /// open.
    pending_notices: Vec<NoticeContent>,
    settings: Settings,
    startup: StartupOptions,
    appearance: ResolvedAppearance,
    fonts: Fonts,
    /// Editor family override used for the current `fonts` resolution.
    resolved_editor_override: Option<String>,
    /// Editor size override used for the last component-theme application.
    resolved_editor_size: Option<u16>,
    /// State of the open Editor Font dialog, if any.
    font_dialog: Option<FontDialogState>,
    language: Language,
    system_accent: Option<LookColor>,
    materials: Materials,
    glass_poll_generation: Option<u32>,
    look: LookWatcher,
    recovery_dir: Option<PathBuf>,
    recovery_stale_cleanup_failed: bool,
    /// Folder for this process's session metadata file (`<config>/session`).
    session_dir: Option<PathBuf>,
    /// Per-process stamp embedded in the canonical session file name.
    session_stamp: u64,
    /// Path of this process's own session file after a successful write.
    session_path: Option<PathBuf>,
    /// Generation counter for the trailing session-save debounce.
    session_save_seq: u64,
    /// Snapshot captured when a window close begins; written synchronously
    /// when the close succeeds.
    session_final: Option<SessionRecord>,
    /// Guards against writing the close snapshot twice.
    session_final_written: bool,
    /// Dismissible startup strip listing session files that were not reopened.
    session_notice: Option<SessionNotice>,
    /// Snapshot files whose removal failed when their tab was closed. They are
    /// kept here so cleanup stays retried after the tab itself is gone.
    orphan_snapshot_paths: Vec<PathBuf>,
    /// Handoff source snapshots whose checked removal failed when their tab
    /// was closed. They are kept here so cleanup stays retried after the tab
    /// itself is gone.
    orphan_sources: Vec<RecoveryRecord>,
    recovery_offered_error: Option<RecoveryDialogError>,
    /// State of the open Recovery Snapshots manager dialog, if any.
    recovery_manager: Option<RecoveryManagerState>,
    root_focus: FocusHandle,
    dialog_focus: FocusHandle,
    /// Focus handle for the open menu popup's keyboard navigation.
    menu_focus: FocusHandle,
    /// Focus handle for the find panel's non-input controls.
    find_focus: FocusHandle,
    last_window_title: String,
    subscriptions: Vec<Subscription>,
}

/// Localized in-app document name: the file name, or the localized "Untitled"
/// label when the document has not been saved to a path yet. `untitled_ordinal`
/// is added only when several untitled tabs exist so each can be told apart.
fn tab_title(language: Language, path: Option<&Path>, untitled_ordinal: Option<usize>) -> String {
    match path.and_then(Path::file_name) {
        Some(name) => name.to_string_lossy().into_owned(),
        None => {
            let base = i18n::text(language, Key::Untitled);
            match untitled_ordinal {
                Some(ordinal) => format!("{base} {ordinal}"),
                None => base.to_string(),
            }
        }
    }
}

/// The path a tab currently represents for titles and duplicate detection:
/// the file being loaded while a background-load placeholder is shown,
/// otherwise the document's path.
fn tab_effective_path(tab: &Tab) -> Option<&Path> {
    tab.load
        .as_ref()
        .map(|load| load.path.as_path())
        .or(tab.document.path.as_deref())
}

/// 1-based ordinal of the untitled tab at `index` among all untitled tabs
/// (those with `path == None`) in strip order, or `None` when the strip has at
/// most one untitled tab or the tab at `index` has a path.
fn untitled_ordinal(paths: &[Option<&Path>], index: usize) -> Option<usize> {
    let total = paths.iter().filter(|path| path.is_none()).count();
    if total <= 1 || !paths.get(index).is_some_and(|path| path.is_none()) {
        return None;
    }
    Some(
        paths
            .iter()
            .take(index + 1)
            .filter(|path| path.is_none())
            .count(),
    )
}

/// File label used to prefix an open error in a multi-file failure summary.
fn error_file_label(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Whether an open failure is a refusal because the file exceeds a size
/// limit (raw file size or decoded text size).
fn is_too_large_error(error: &ReadFileError) -> bool {
    matches!(
        error,
        ReadFileError::TooLarge { .. } | ReadFileError::TextTooLarge { .. }
    )
}

/// Localized dialog title for failed opens: a specific "too large" title when
/// every failure is a size refusal, otherwise the generic open-error title.
fn open_error_title(language: Language, errors: &[(String, ReadFileError)]) -> &'static str {
    let all_too_large =
        !errors.is_empty() && errors.iter().all(|(_, error)| is_too_large_error(error));
    i18n::text(
        language,
        if all_too_large {
            Key::ErrorTooLargeTitle
        } else {
            Key::ErrorOpenTitle
        },
    )
}

/// Builds the localized message for one or more failed opens. A single error
/// keeps its full localized explanation; several errors are prefixed with the
/// file name so each failure can be told apart. File contents never appear.
fn open_error_message(language: Language, errors: &[(String, ReadFileError)]) -> String {
    match errors {
        [] => String::new(),
        [(_, error)] => i18n::read_error_message(language, error),
        _ => errors
            .iter()
            .map(|(name, error)| format!("{name}: {}", i18n::read_error_message(language, error)))
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

/// Localized title for a structured dialog/notice, evaluated at render time.
fn notice_title(content: &NoticeContent, language: Language) -> &'static str {
    match content {
        NoticeContent::ReadErrors(errors) => open_error_title(language, errors),
        NoticeContent::ReadError(error) => {
            if is_too_large_error(error) {
                i18n::text(language, Key::ErrorTooLargeTitle)
            } else {
                i18n::text(language, Key::ErrorOpenTitle)
            }
        }
        NoticeContent::ReloadError(error) => {
            if is_too_large_error(error) {
                i18n::text(language, Key::ErrorTooLargeTitle)
            } else {
                i18n::text(language, Key::ErrorReloadTitle)
            }
        }
        NoticeContent::SaveError(_) | NoticeContent::SaveAsRetargeted { .. } => {
            i18n::text(language, Key::ErrorSaveTitle)
        }
        NoticeContent::FileDialogError => i18n::text(language, Key::FileDialogErrorTitle),
        NoticeContent::DropFolders { .. } => i18n::text(language, Key::DropFoldersTitle),
        NoticeContent::DropTooMany { .. } => i18n::text(language, Key::DropTooManyTitle),
        NoticeContent::DefaultsOutcome(_) => i18n::text(language, Key::TextDefaults),
    }
}

/// Localized message for a structured dialog/notice, evaluated at render time.
fn notice_message(content: &NoticeContent, language: Language) -> String {
    match content {
        NoticeContent::ReadErrors(errors) => open_error_message(language, errors),
        NoticeContent::ReadError(error) | NoticeContent::ReloadError(error) => {
            i18n::read_error_message(language, error)
        }
        NoticeContent::SaveError(error) => i18n::save_error_message(language, error),
        NoticeContent::SaveAsRetargeted { name } => {
            i18n::save_as_retargeted_message(language, name)
        }
        NoticeContent::FileDialogError => {
            i18n::text(language, Key::FileDialogErrorMessage).to_string()
        }
        NoticeContent::DropFolders { count } => i18n::drop_folders_message(language, *count),
        NoticeContent::DropTooMany { total_files, max } => {
            i18n::drop_too_many_message(language, *total_files, *max)
        }
        NoticeContent::DefaultsOutcome(key) => i18n::text(language, *key).to_string(),
    }
}

/// Picks the start of the visible paging window so `selected` stays inside a
/// `visible`-row window, keeping `previous_start` when possible and clamping
/// to the list length.
fn recovery_window_start(
    previous_start: usize,
    selected: Option<usize>,
    len: usize,
    visible: usize,
) -> usize {
    if len == 0 || visible == 0 {
        return 0;
    }
    let max_start = len.saturating_sub(visible);
    let mut start = previous_start.min(max_start);
    let Some(selected) = selected else {
        return start;
    };
    let selected = selected.min(len - 1);
    if selected < start {
        start = selected;
    } else if selected >= start + visible {
        start = selected + 1 - visible;
    }
    start.min(max_start)
}

/// Row to select after refreshing (or initially opening) the manager: the same
/// dead-owner snapshot (matched by pid and stamp) when it is still listed,
/// otherwise the first dead-owner row. Live rows are never selected.
fn recovery_selection_after_refresh(
    entries: &[ManagerSnapshot],
    previous: Option<(u32, u64)>,
) -> Option<usize> {
    if let Some((pid, stamp)) = previous
        && let Some(index) = entries
            .iter()
            .position(|entry| !entry.live && entry.record.pid == pid && entry.record.stamp == stamp)
    {
        return Some(index);
    }
    entries.iter().position(|entry| !entry.live)
}

/// Row to select after deleting the row at `previous_index`: the nearest
/// remaining dead-owner row (preferring the same index or later, then earlier),
/// or `None` when no dead row remains.
fn recovery_selection_after_delete(
    entries: &[ManagerSnapshot],
    previous_index: usize,
) -> Option<usize> {
    if entries.is_empty() {
        return None;
    }
    let len = entries.len();
    let start = previous_index.min(len - 1);
    (start..len)
        .find(|&index| !entries[index].live)
        .or_else(|| (0..start).rev().find(|&index| !entries[index].live))
}

/// Moves the manager keyboard selection among dead-owner rows only. Live rows
/// are skipped; the selection clamps at the first/last dead row. Returns
/// `None` when the list has no dead row.
fn move_recovery_selection(
    entries: &[ManagerSnapshot],
    current: Option<usize>,
    down: bool,
) -> Option<usize> {
    let len = entries.len();
    let dead_at = |index: usize| entries.get(index).is_some_and(|entry| !entry.live);
    let Some(current) = current.filter(|&index| index < len) else {
        return if down {
            (0..len).find(|&index| dead_at(index))
        } else {
            (0..len).rev().find(|&index| dead_at(index))
        };
    };
    if down {
        if dead_at(current) {
            return (current + 1..len)
                .find(|&index| dead_at(index))
                .or(Some(current));
        }
        (current + 1..len)
            .find(|&index| dead_at(index))
            .or_else(|| (0..len).find(|&index| dead_at(index)))
    } else if dead_at(current) {
        (0..current)
            .rev()
            .find(|&index| dead_at(index))
            .or(Some(current))
    } else {
        (0..current)
            .rev()
            .find(|&index| dead_at(index))
            .or_else(|| (0..len).rev().find(|&index| dead_at(index)))
    }
}

/// File name shown for a snapshot: its original file name, or the localized
/// "Unsaved document" label when the document had no path.
fn recovery_snapshot_name(language: Language, original_path: Option<&str>) -> String {
    original_path
        .and_then(|path| Path::new(path).file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| i18n::text(language, Key::RecoverySnapshotNoPath).to_string())
}

impl Editor {
    fn new(window: &mut Window, cx: &mut Context<Self>, state: StartupState) -> Self {
        let hwnd = hwnd_of(window);
        let mut materials = Materials::new(hwnd);
        let initial_glass = materials.sync(
            window,
            state.appearance.material,
            state.appearance.dark(),
            state.appearance.glass,
            state.appearance.black(),
        );

        let initial_editor_override = state.settings.editor_font.clone();
        let initial_editor_size = state.settings.editor_font_size;
        let recent = match Settings::recent_path() {
            Some(path) => RecentList::load(&path),
            None => RecentList::default(),
        };
        let mut this = Self {
            tabs: Vec::new(),
            active: TabId(0),
            next_tab_id: 0,
            next_load_request: 0,
            recovery_write_lock: Arc::new(Mutex::new(())),
            closing: false,
            tab_scroll_start: 0,
            dialog: None,
            open_queue: VecDeque::new(),
            open_batch: None,
            open_menu: None,
            menu_highlight: None,
            menu_scroll: ScrollHandle::new(),
            picker_busy: false,
            recent,
            recent_menu: None,
            pending_notices: Vec::new(),
            settings: state.settings,
            startup: state.startup,
            appearance: state.appearance,
            fonts: state.fonts,
            resolved_editor_override: initial_editor_override,
            resolved_editor_size: initial_editor_size,
            font_dialog: None,
            language: state.language,
            system_accent: state.system_accent,
            materials,
            glass_poll_generation: None,
            look: state.watcher,
            recovery_dir: state.recovery_dir,
            recovery_stale_cleanup_failed: state.recovery_cleanup_failed,
            session_dir: Settings::session_dir(),
            session_stamp: recovery::new_session_stamp(),
            session_path: None,
            session_save_seq: 0,
            session_final: None,
            session_final_written: false,
            session_notice: None,
            orphan_snapshot_paths: Vec::new(),
            orphan_sources: Vec::new(),
            recovery_offered_error: None,
            recovery_manager: None,
            root_focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
            menu_focus: cx.focus_handle(),
            find_focus: cx.focus_handle(),
            last_window_title: String::new(),
            subscriptions: Vec::new(),
        };

        // Follow Windows' light/dark setting where the resolved theme depends
        // on it (standalone System, local System, or a look file without a
        // concrete theme).
        this.subscriptions
            .push(cx.observe_window_appearance(window, |this, window, cx| {
                this.recompute_appearance(window, cx);
            }));
        // Resizing the window (or moving it to a display with a different
        // scale) changes the tab strip width; keep the active tab visible.
        this.subscriptions
            .push(cx.observe_window_bounds(window, |this, window, cx| {
                this.ensure_active_tab_visible(window);
                cx.notify();
            }));

        // The window always owns at least one tab while it exists; startup
        // opens reuse this pristine untitled tab.
        let initial = this.create_tab(window, cx);
        this.active = initial;

        // CLI/explicit startup paths take priority over session restore; a
        // dead session file is left untouched for a later bare launch.
        let startup_paths = this.startup.paths.clone();
        if !startup_paths.is_empty() {
            this.open_paths(&startup_paths, true, window, cx);
        } else {
            if this.settings.restore_session {
                this.restore_session_at_startup(window, cx);
            }
            // Unsaved text is offered only after session restore, through the
            // existing recovery dialog, and is never blended into session tabs.
            let recoverable = this
                .recovery_dir
                .as_deref()
                .and_then(recovery::find_recoverable);
            if let Some(record) = recoverable {
                this.open_dialog(Dialog::Recovered { record }, window, cx);
            } else {
                this.refocus_editor(window, cx);
            }
        }

        this.sync_window_title(window);
        let palette = this.palette();
        let editor_px =
            fonts::editor_px(this.settings.editor_font_size, this.appearance.text_percent);
        theme::apply_component_theme(cx, &palette, &this.fonts, editor_px);

        if let Some(generation) = initial_glass {
            this.start_glass_poll(window, cx, generation);
        }
        if this.look.path().is_some() {
            this.start_look_poll(window, cx);
        }
        this
    }

    // ------------------------------------------------------------ look and theme

    fn palette(&self) -> Palette {
        Palette::new(
            &self.appearance,
            self.materials.see_through(),
            self.materials.glass_shown(),
        )
    }

    /// Re-resolves the appearance from the current look file, local settings,
    /// system state and command-line request. Does nothing when the result and
    /// the editor typography overrides are unchanged, so unchanged
    /// `look.json` content never repaints the window.
    fn recompute_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let look_file = self.look.last_good().cloned();
        let system_dark = theme::system_is_dark(window.appearance());
        let next = theme::resolve_appearance(theme::ResolveInput {
            settings: &self.settings,
            startup_theme: self.startup.theme,
            startup_lang: self.startup.lang.as_deref(),
            look: look_file.as_ref(),
            system_is_dark: system_dark,
            system_accent: self.system_accent,
        });
        let appearance_changed = next != self.appearance;
        let editor_override_changed = self.settings.editor_font != self.resolved_editor_override;
        let editor_size_changed = self.settings.editor_font_size != self.resolved_editor_size;
        if !appearance_changed && !editor_override_changed && !editor_size_changed {
            return;
        }
        let font_changed = appearance_changed && next.font != self.appearance.font;
        let language_changed = if appearance_changed {
            let previous_language = self.language;
            self.appearance = next;
            self.language = i18n::resolve_language(
                self.appearance.language_request.as_deref(),
                i18n::system_language(),
            );
            self.language != previous_language
        } else {
            false
        };
        if language_changed {
            self.refresh_find_placeholders(window, cx);
            self.refresh_font_dialog_placeholder(window, cx);
        }
        if font_changed || editor_override_changed {
            self.fonts = theme::resolve_fonts(
                cx,
                Some(&self.appearance.font),
                self.settings.editor_font.as_deref(),
            );
            self.resolved_editor_override = self.settings.editor_font.clone();
        }
        if appearance_changed {
            let generation = self.materials.sync(
                window,
                self.appearance.material,
                self.appearance.dark(),
                self.appearance.glass,
                self.appearance.black(),
            );
            match generation {
                Some(generation) => {
                    if self.glass_poll_generation != Some(generation) {
                        self.start_glass_poll(window, cx, generation);
                    }
                }
                None => self.glass_poll_generation = None,
            }
        }
        if appearance_changed && self.font_dialog.is_some() {
            let follow_family = if font_changed {
                theme::resolve_fonts(cx, Some(&self.appearance.font), None)
                    .editor
                    .to_string()
            } else {
                self.font_dialog
                    .as_ref()
                    .map(|dialog| dialog.follow_family.clone())
                    .unwrap_or_default()
            };
            let follow_px = fonts::editor_px(None, self.appearance.text_percent);
            if let Some(dialog) = self.font_dialog.as_mut() {
                dialog.follow_family = follow_family;
                dialog.follow_px = follow_px;
            }
        }
        self.resolved_editor_size = self.settings.editor_font_size;
        let palette = self.palette();
        let editor_px =
            fonts::editor_px(self.settings.editor_font_size, self.appearance.text_percent);
        theme::apply_component_theme(cx, &palette, &self.fonts, editor_px);
        if appearance_changed {
            self.sync_window_title(window);
            self.ensure_active_tab_visible(window);
        }
        cx.notify();
    }

    /// Updates the Editor Font dialog's search placeholder after a language
    /// change (the dialog can stay open while `look.json` changes).
    fn refresh_font_dialog_placeholder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self
            .font_dialog
            .as_ref()
            .map(|dialog| dialog.filter_input.clone())
        else {
            return;
        };
        let placeholder = i18n::text(self.language, Key::EditorFontSearch);
        input.update(cx, |state, cx| {
            state.set_placeholder(placeholder, window, cx);
        });
    }

    fn start_look_poll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOK_POLL_INTERVAL).await;
                let Ok(()) = this.update_in(cx, |this, window, cx| {
                    if matches!(this.look.poll(), Some(LookEvent::Updated(_))) {
                        this.recompute_appearance(window, cx);
                    }
                }) else {
                    break;
                };
            }
        })
        .detach();
    }

    fn start_glass_poll(&mut self, window: &mut Window, cx: &mut Context<Self>, generation: u32) {
        self.glass_poll_generation = Some(generation);
        cx.spawn_in(window, async move |this, cx| {
            let mut running = false;
            loop {
                let delay = if running { 500 } else { 50 };
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                let Ok((outcome, active)) = this.update_in(cx, |this, window, cx| {
                    let outcome = this.materials.poll(window);
                    if matches!(
                        outcome,
                        PollOutcome::Running {
                            palette_changed: true,
                            ..
                        } | PollOutcome::Failed {
                            palette_changed: true
                        }
                    ) {
                        let palette = this.palette();
                        let editor_px = fonts::editor_px(
                            this.settings.editor_font_size,
                            this.appearance.text_percent,
                        );
                        theme::apply_component_theme(cx, &palette, &this.fonts, editor_px);
                        cx.notify();
                    }
                    let active = this.materials.is_glass_active(generation);
                    (outcome, active)
                }) else {
                    break;
                };
                match outcome {
                    PollOutcome::Idle | PollOutcome::Stopped => break,
                    PollOutcome::Starting => {
                        running = false;
                        if !active {
                            break;
                        }
                    }
                    PollOutcome::Running { .. } => {
                        running = true;
                        if !active {
                            break;
                        }
                    }
                    PollOutcome::Failed { .. } => break,
                }
            }
            let _ = this.update(cx, |this, _| {
                if this.glass_poll_generation == Some(generation) {
                    this.glass_poll_generation = None;
                }
            });
        })
        .detach();
    }

    fn set_appearance_option(
        &mut self,
        mode: AppearanceMode,
        local_theme: Option<ThemeSetting>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.appearance = mode;
        if let Some(theme) = local_theme {
            self.settings.theme = theme;
        }
        self.settings.save();
        self.recompute_appearance(window, cx);
        self.refocus_editor(window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ tab helpers

    fn active_tab_index(&self) -> usize {
        self.tabs
            .iter()
            .position(|tab| tab.id == self.active)
            .unwrap_or(0)
    }

    fn tab_index(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    fn active_tab(&self) -> Option<&Tab> {
        let id = self.active;
        self.tab(id)
    }

    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active;
        self.tab_mut(id)
    }

    fn tab_id_at(&self, index: usize) -> Option<TabId> {
        self.tabs.get(index).map(|tab| tab.id)
    }

    fn tab_display_name(&self, tab: &Tab) -> String {
        let paths: Vec<Option<&Path>> = self.tabs.iter().map(tab_effective_path).collect();
        let ordinal = self
            .tabs
            .iter()
            .position(|candidate| candidate.id == tab.id)
            .and_then(|index| untitled_ordinal(&paths, index));
        tab_title(self.language, tab_effective_path(tab), ordinal)
    }

    fn any_load_in_flight(&self) -> bool {
        self.tabs.iter().any(|tab| tab.load.is_some())
    }

    fn cancel_all_loads(&mut self) {
        for tab in &self.tabs {
            if let Some(load) = &tab.load {
                load.cancel.store(true, Ordering::Relaxed);
            }
        }
    }

    fn active_display_name(&self) -> String {
        self.active_tab().map_or_else(
            || tab_title(self.language, None, None),
            |tab| self.tab_display_name(tab),
        )
    }

    /// Whether the active tab is an untouched untitled document that a new
    /// open request (or recovered document) may reuse without losing anything.
    /// A loading placeholder tab is never pristine.
    fn active_is_pristine(&self, cx: &App) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        if tab.load.is_some() {
            return false;
        }
        // `text().len()` is O(1) and avoids materializing a large document.
        let text_empty = tab.editor.read(cx).text().len() == 0;
        let has_recovery = tab.recovery.session_path.is_some()
            || tab.recovery.pending_source.is_some()
            || tab.recovery.dirty
            || tab.recovery.write_in_flight;
        workspace::is_pristine_untitled(
            tab.document.path.is_some(),
            tab.document.disk.is_some(),
            text_empty,
            tab.modified,
            has_recovery,
        )
    }

    /// Materializes the tab's text once with an exact-size allocation (the
    /// editor's `value()` would build an intermediate `SharedString`).
    fn tab_text(&self, tab_id: TabId, cx: &App) -> String {
        self.tab(tab_id).map_or_else(String::new, |tab| {
            let state = tab.editor.read(cx);
            let rope = state.text();
            let mut text = String::with_capacity(rope.len());
            for chunk in rope.chunks() {
                text.push_str(chunk);
            }
            text
        })
    }

    /// Length of the tab's text in bytes without copying it.
    fn tab_text_len(&self, tab_id: TabId, cx: &App) -> usize {
        self.tab(tab_id)
            .map_or(0, |tab| tab.editor.read(cx).text().len())
    }

    fn set_tab_text(
        &mut self,
        tab_id: TabId,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.tab(tab_id).map(|tab| tab.editor.clone()) else {
            return;
        };
        editor.update(cx, |state, cx| state.set_value(text, window, cx));
        // `set_value` does not emit Change, so a replace of the whole text
        // (load/reload/reopen/recovery restore) must invalidate the find state
        // itself: bump the generation so pending background results are stale,
        // mark matches dirty and clear pending selection/reveal work.
        let find_state = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| (!find.query_text.is_empty(), find.open));
        if let Some((query_nonempty, open)) = find_state {
            if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
                find.invalidate_for_text_change();
            }
            if open && query_nonempty {
                self.schedule_find_recompute(tab_id, window, cx);
            }
            cx.notify();
        }
    }

    /// Creates a pristine untitled tab, appends it to the strip and wires its
    /// per-tab subscriptions. It does not change the active tab.
    fn create_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> TabId {
        let id = TabId(self.next_tab_id);
        self.next_tab_id = self.next_tab_id.wrapping_add(1);
        let wrap = self.settings.word_wrap;
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .soft_wrap(wrap)
                .indent_with_tab(true)
        });
        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &editor,
            window,
            move |this, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.on_tab_change(id, state, window, cx),
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
                InputEvent::PressEnter { .. } => {}
            },
        ));
        // Cursor and selection movements re-render the status bar position and
        // update the title when this tab is active.
        subscriptions.push(
            cx.observe_in(&editor, window, move |this, observed, window, cx| {
                // Cursor, selection and scroll changes notify the editor state;
                // schedule a debounced session metadata refresh only when the
                // session-relevant geometry actually changed (cursor blinking
                // also notifies, but must not keep resetting the debounce).
                this.on_tab_observed(id, &observed, cx);
                if this.active == id {
                    this.sync_window_title(window);
                }
                cx.notify();
            }),
        );
        self.tabs.push(Tab {
            id,
            editor,
            document: Document::untitled(),
            modified: false,
            recovery: RecoveryState::new(),
            session_geometry: SessionGeometry::default(),
            load: None,
            large_doc: false,
            wrap_forced_off: false,
            soft_wrap: wrap,
            find: None,
            _subscriptions: subscriptions,
        });
        id
    }

    fn on_tab_change(
        &mut self,
        tab_id: TabId,
        state: &Entity<TextareaState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab(tab_id).is_none() {
            return;
        }
        // A loading placeholder never has an editable document; any stray
        // event for its hidden editor must not mark it modified or snapshot it.
        if self.tab(tab_id).is_some_and(|tab| tab.load.is_some()) {
            return;
        }
        let is_active = self.active == tab_id;
        let text_len = state.read(cx).text().len();
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.recovery.text_seq = tab.recovery.text_seq.wrapping_add(1);
        }
        let large_mode =
            self.tab(tab_id).is_some_and(|tab| tab.large_doc) || is_large_doc_len(text_len);
        let modified = if large_mode {
            // Large-document modified mode: any edit keeps the document
            // modified until the next save or load. Undoing back to the loaded
            // text still counts as modified. The saved-text copy is not
            // retained, so no full copy or comparison happens per keystroke.
            match self.tab_mut(tab_id) {
                Some(tab) => {
                    if !tab.large_doc {
                        tab.large_doc = true;
                        // Drop the saved copy and its allocation; exact
                        // comparison is not used in this mode.
                        tab.document.saved_text = String::new();
                    }
                    tab.modified = true;
                    true
                }
                None => return,
            }
        } else {
            let text = state.read(cx).value().to_string();
            match self.tab_mut(tab_id) {
                Some(tab) => {
                    tab.modified = tab.document.is_modified(&text);
                    tab.modified
                }
                None => return,
            }
        };
        if is_active {
            self.sync_window_title(window);
        }
        if modified {
            self.schedule_recovery(tab_id, cx);
        } else {
            self.clear_recovery_sync(tab_id);
        }
        // A text change invalidates the tab's find matches. The generation is
        // bumped and pending search/navigation/reveal state is cleared for any
        // existing find state, even while the panel is closed, so an in-flight
        // background result or debounce timer can never apply to the old
        // snapshot. Only an open panel with a non-empty query schedules a new
        // debounced search; a closed panel refreshes on demand (F3/Shift+F3 or
        // the next open), so typing never starts a hidden search.
        let find_state = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| (!find.query_text.is_empty(), find.open));
        if let Some((query_nonempty, panel_open)) = find_state {
            if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
                find.invalidate_for_text_change();
            }
            if panel_open && query_nonempty {
                self.schedule_find_recompute(tab_id, window, cx);
            }
        }
        self.schedule_session_save(cx);
        cx.notify();
    }

    fn activate_tab(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab(tab_id).is_none() {
            return;
        }
        self.active = tab_id;
        self.open_menu = None;
        self.ensure_active_tab_visible(window);
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        // Each tab keeps its own find panel state. If the tab being activated
        // has an open panel with stale matches, refresh them now; focus stays
        // in the editor as usual.
        let find_reschedule = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| find.open && find.dirty && !find.query_text.is_empty());
        if find_reschedule {
            self.schedule_find_recompute(tab_id, window, cx);
        }
        self.schedule_session_save(cx);
        cx.notify();
    }

    fn tab_clicked(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() || self.tab(tab_id).is_none() {
            return;
        }
        if self.active == tab_id {
            // Dismiss any open menu first so it is not left visible but
            // unfocused when the click returns focus to the editor.
            self.dismiss_menu(window, cx);
            self.refocus_editor(window, cx);
            cx.notify();
        } else {
            self.activate_tab(tab_id, window, cx);
        }
    }

    fn cycle_active_tab(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.len() <= 1 {
            return;
        }
        let current = self.active_tab_index();
        let next = workspace::cycle_tab(current, self.tabs.len(), forward);
        if let Some(id) = self.tab_id_at(next) {
            self.activate_tab(id, window, cx);
        }
    }

    /// Ctrl+N / File -> New: adds a pristine untitled tab unless the active
    /// tab is already one. Never prompts and never discards text.
    fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        self.open_menu = None;
        if self.active_is_pristine(cx) {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        }
        let id = self.create_tab(window, cx);
        self.activate_tab(id, window, cx);
    }

    /// Applies the effective word wrap to one tab: the global setting, except
    /// that documents with a very long line stay unwrapped as a performance
    /// guard (see [`crate::document::LONG_LINE_BYTES`]). The guard is evaluated on
    /// load, reload, recovery restore and save; the global Word Wrap toggle
    /// never turns wrapping back on for such a tab. Wrapping is view-only, so
    /// the document text is never changed.
    fn sync_tab_soft_wrap(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.tab_index(tab_id) else {
            return;
        };
        let desired = self.settings.word_wrap && !self.tabs[index].wrap_forced_off;
        if self.tabs[index].soft_wrap == desired {
            return;
        }
        self.tabs[index].soft_wrap = desired;
        let editor = self.tabs[index].editor.clone();
        editor.update(cx, |state, cx| state.set_soft_wrap(desired, window, cx));
    }

    fn sync_all_soft_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<TabId> = self.tabs.iter().map(|tab| tab.id).collect();
        for id in ids {
            self.sync_tab_soft_wrap(id, window, cx);
        }
    }

    /// Installs `document` and `text` into a tab, resetting modification and
    /// the per-document large/long-line flags, clearing any loading state and
    /// applying the effective word wrap. Callers handle recovery cleanup,
    /// activation and focus.
    fn apply_loaded_to_tab(
        &mut self,
        tab_id: TabId,
        document: Document,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let large_doc = is_large_doc_len(text.len());
        let wrap_forced_off = has_very_long_line(text);
        let Some(tab) = self.tab_mut(tab_id) else {
            return;
        };
        tab.document = document;
        tab.modified = false;
        tab.large_doc = large_doc;
        tab.wrap_forced_off = wrap_forced_off;
        tab.load = None;
        // Apply the wrap mode before installing the text so the new document
        // is never laid out with the previous document's wrap setting.
        self.sync_tab_soft_wrap(tab_id, window, cx);
        self.set_tab_text(tab_id, text, window, cx);
    }

    /// Builds document metadata for a loaded file. Large documents do not keep
    /// a duplicate saved-text copy; their modified state is tracked without
    /// exact comparison until the next save or load.
    fn document_from_loaded(absolute: PathBuf, loaded: LoadedFile) -> (Document, String) {
        let LoadedFile {
            text,
            encoding,
            line_ending,
            fingerprint,
        } = loaded;
        let large_doc = is_large_doc_len(text.len());
        let document = Document {
            path: Some(absolute),
            encoding,
            line_ending,
            saved_text: if large_doc {
                String::new()
            } else {
                text.clone()
            },
            disk: Some(fingerprint),
        };
        (document, text)
    }

    fn install_loaded_document(
        &mut self,
        absolute: PathBuf,
        loaded: LoadedFile,
        reuse_pristine: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record_recent(&absolute);
        let (document, text) = Self::document_from_loaded(absolute, loaded);
        let target = if reuse_pristine {
            let id = self.active;
            self.clear_recovery_sync(id);
            id
        } else {
            self.create_tab(window, cx)
        };
        self.apply_loaded_to_tab(target, document, &text, window, cx);
        if reuse_pristine {
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            self.refocus_editor(window, cx);
            cx.notify();
        } else {
            self.activate_tab(target, window, cx);
        }
        self.schedule_session_save(cx);
    }

    /// Starts reading a large file into a placeholder tab on a background
    /// worker. The worker uses the cancellable reader (progress counter and
    /// cancel flag); a foreground task ticks for the progress UI and applies
    /// the result when the worker finishes.
    fn start_background_load(
        &mut self,
        absolute: PathBuf,
        total: u64,
        reuse_pristine: bool,
        encoding: Option<TextEncoding>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab_id = if reuse_pristine {
            self.active
        } else {
            self.create_tab(window, cx)
        };
        if self.tab(tab_id).is_none() {
            return;
        }
        self.next_load_request = self.next_load_request.wrapping_add(1);
        let request_id = self.next_load_request;
        let progress = Arc::new(AtomicU64::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let slot: Arc<Mutex<Option<Result<LoadedFile, ReadFileError>>>> =
            Arc::new(Mutex::new(None));
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.load = Some(TabLoad {
                request_id,
                path: absolute.clone(),
                total,
                progress: progress.clone(),
                cancel: cancel.clone(),
                cancelling: false,
                reused_pristine: reuse_pristine,
            });
        }
        self.open_menu = None;
        if reuse_pristine {
            self.sync_window_title(window);
            self.ensure_active_tab_visible(window);
            self.refocus_editor(window, cx);
        } else {
            self.activate_tab(tab_id, window, cx);
        }
        cx.notify();

        let worker_path = absolute;
        let worker_cancel = cancel.clone();
        let worker_progress = progress.clone();
        let worker_slot = slot.clone();
        cx.background_spawn(async move {
            let result = match encoding {
                Some(encoding) => read_text_file_with_encoding_cancellable(
                    &worker_path,
                    encoding,
                    &worker_cancel,
                    &worker_progress,
                ),
                None => read_text_file_cancellable(&worker_path, &worker_cancel, &worker_progress),
            };
            *lock_ignore_poison(&worker_slot) = Some(result);
        })
        .detach();

        let tick_slot = slot;
        let tick_cancel = cancel;
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(LOAD_PROGRESS_INTERVAL).await;
                let outcome = this.update_in(cx, |this, window, cx| {
                    this.poll_background_load(
                        tab_id,
                        request_id,
                        &tick_slot,
                        &tick_cancel,
                        window,
                        cx,
                    )
                });
                match outcome {
                    Ok(true) => break,
                    Ok(false) => {}
                    Err(_) => {
                        tick_cancel.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            }
        })
        .detach();
    }

    /// Runs on each UI tick while a background load is in flight. Returns
    /// `true` when the polling task should stop (result applied, tab closed or
    /// window closing).
    fn poll_background_load(
        &mut self,
        tab_id: TabId,
        request_id: u64,
        slot: &Arc<Mutex<Option<Result<LoadedFile, ReadFileError>>>>,
        cancel: &Arc<AtomicBool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.closing {
            cancel.store(true, Ordering::Relaxed);
            return true;
        }
        let matches = self
            .tab(tab_id)
            .and_then(|tab| tab.load.as_ref())
            .is_some_and(|load| load.request_id == request_id);
        if !matches {
            // The placeholder tab was closed (or replaced) while the worker
            // was still running. Stop the worker and let the open queue go on.
            cancel.store(true, Ordering::Relaxed);
            self.continue_open_queue_after_load(window, cx);
            return true;
        }
        // A modal dialog or the native file picker is open. Keep a ready
        // result in the shared slot and keep polling without touching document
        // state or dialogs; the first tick after it closes finishes the load.
        if self.dialog.is_some() || self.picker_busy {
            return false;
        }
        let result = { lock_ignore_poison(slot).take() };
        match result {
            None => {
                // Repaint progress for the loading panel.
                cx.notify();
                false
            }
            Some(result) => {
                self.finish_background_load(tab_id, request_id, result, window, cx);
                true
            }
        }
    }

    fn continue_open_queue_after_load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.closing && self.open_batch.is_some() && self.dialog.is_none() && !self.picker_busy
        {
            self.process_open_queue(window, cx);
        }
    }

    /// Turns a loading placeholder back into a pristine untitled tab (when it
    /// reused one) or removes it and activates a neighbour, then refreshes the
    /// title/status/focus. Used when a background load fails or is cancelled.
    fn discard_load_placeholder(
        &mut self,
        tab_id: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(reused) = self
            .tab(tab_id)
            .and_then(|tab| tab.load.as_ref())
            .map(|load| load.reused_pristine)
        else {
            return;
        };
        if reused {
            if let Some(tab) = self.tab_mut(tab_id) {
                tab.load = None;
            }
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            if self.active == tab_id {
                self.refocus_editor(window, cx);
            }
            cx.notify();
        } else {
            self.remove_tab_with_cleanup(tab_id);
            if self.tabs.is_empty() {
                // Defensive: a window always keeps at least one tab.
                let id = self.create_tab(window, cx);
                self.active = id;
            }
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            self.refocus_editor(window, cx);
            cx.notify();
        }
    }

    /// Applies the result of a finished background load to its placeholder
    /// tab, or cleans the placeholder up and records/opens the error.
    fn finish_background_load(
        &mut self,
        tab_id: TabId,
        request_id: u64,
        result: Result<LoadedFile, ReadFileError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((path, cancelled)) = self
            .tab(tab_id)
            .and_then(|tab| tab.load.as_ref())
            .filter(|load| load.request_id == request_id)
            .map(|load| {
                (
                    load.path.clone(),
                    load.cancelling || load.cancel.load(Ordering::Relaxed),
                )
            })
        else {
            self.continue_open_queue_after_load(window, cx);
            return;
        };
        // A Cancel click wins even if the worker finished around the same
        // time: no document is installed, no error/chooser dialog is shown.
        if cancelled {
            self.discard_load_placeholder(tab_id, window, cx);
            self.process_open_queue(window, cx);
            return;
        }
        match result {
            Ok(loaded) => {
                if let Some(batch) = self.open_batch.as_mut() {
                    batch.opened_any = true;
                }
                let reuse_pristine = self
                    .tab(tab_id)
                    .and_then(|tab| tab.load.as_ref())
                    .is_some_and(|load| load.reused_pristine);
                if reuse_pristine {
                    self.clear_recovery_sync(tab_id);
                }
                self.record_recent(&path);
                let (document, text) = Self::document_from_loaded(path, loaded);
                self.apply_loaded_to_tab(tab_id, document, &text, window, cx);
                if self.active == tab_id {
                    self.ensure_active_tab_visible(window);
                    self.sync_window_title(window);
                    self.refocus_editor(window, cx);
                }
                self.schedule_session_save(cx);
                cx.notify();
                self.process_open_queue(window, cx);
            }
            Err(ReadFileError::EncodingChoice {
                path: choice_path,
                candidates,
            }) => {
                self.discard_load_placeholder(tab_id, window, cx);
                self.open_dialog(
                    Dialog::AmbiguousEncoding {
                        path: choice_path,
                        candidates,
                        selected: None,
                    },
                    window,
                    cx,
                );
            }
            Err(ReadFileError::Cancelled) => {
                self.discard_load_placeholder(tab_id, window, cx);
                self.process_open_queue(window, cx);
            }
            Err(error) => {
                self.discard_load_placeholder(tab_id, window, cx);
                if let Some(batch) = self.open_batch.as_mut() {
                    batch.errors.push((error_file_label(&path), error));
                }
                self.process_open_queue(window, cx);
            }
        }
    }

    fn cancel_active_load(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let Some(load) = tab.load.as_mut() else {
            return;
        };
        if load.cancelling {
            return;
        }
        load.cancelling = true;
        load.cancel.store(true, Ordering::Relaxed);
        cx.notify();
    }

    /// Queues each path to open one after another. Files already open simply
    /// activate their tab. Ambiguous encodings pause the queue until the user
    /// picks an encoding or cancels that file. A failed path never closes or
    /// clears other tabs; failures are collected and shown once. At startup,
    /// if nothing at all could be opened, the error dialog closes the window
    /// when dismissed (preserving the 0.1.1 startup rule).
    fn open_paths(
        &mut self,
        paths: &[PathBuf],
        startup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_batch.is_some() {
            self.open_queue.extend(paths.iter().cloned());
            // Resume a batch that was paused only by a picker/dialog which is
            // now gone; `process_open_queue` returns immediately while a dialog,
            // picker or background load is still active.
            self.process_open_queue(window, cx);
            return;
        }
        self.open_queue.extend(paths.iter().cloned());
        self.open_batch = Some(OpenBatch {
            startup,
            errors: Vec::new(),
            opened_any: false,
        });
        self.process_open_queue(window, cx);
    }

    /// Opens queued paths in order until the queue is empty or a file needs an
    /// explicit encoding choice. Never re-enters while a dialog is open.
    fn process_open_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_batch.is_none() || self.closing {
            return;
        }
        loop {
            if self.dialog.is_some() || self.picker_busy || self.any_load_in_flight() {
                return;
            }
            let Some(path) = self.open_queue.pop_front() else {
                break;
            };
            let absolute = std::path::absolute(&path).unwrap_or(path);
            let existing_index = self.tabs.iter().position(|tab| {
                tab_effective_path(tab).is_some_and(|open| same_file_path(open, &absolute))
            });
            let reuse_pristine = match workspace::decide_open(
                existing_index,
                Some(self.active_tab_index()),
                self.active_is_pristine(cx),
            ) {
                OpenDecision::ActivateExisting(index) => {
                    // Already open: activate that tab without reloading.
                    if let Some(id) = self.tab_id_at(index) {
                        if let Some(batch) = self.open_batch.as_mut() {
                            batch.opened_any = true;
                        }
                        self.record_recent(&absolute);
                        self.activate_tab(id, window, cx);
                    }
                    continue;
                }
                OpenDecision::ReusePristine(_) => true,
                OpenDecision::NewTab => false,
            };
            // Large files within the size limit load on a worker thread in a
            // placeholder tab; the queue pauses until that load finishes.
            let background = std::fs::metadata(&absolute)
                .ok()
                .filter(|meta| meta.is_file() && should_background_load(meta.len()));
            if let Some(meta) = background {
                self.start_background_load(absolute, meta.len(), reuse_pristine, None, window, cx);
                return;
            }
            match read_text_file(&absolute) {
                Ok(loaded) => {
                    if let Some(batch) = self.open_batch.as_mut() {
                        batch.opened_any = true;
                    }
                    self.install_loaded_document(absolute, loaded, reuse_pristine, window, cx);
                }
                Err(ReadFileError::EncodingChoice { path, candidates }) => {
                    self.open_dialog(
                        Dialog::AmbiguousEncoding {
                            path,
                            candidates,
                            selected: None,
                        },
                        window,
                        cx,
                    );
                    return;
                }
                Err(error) => {
                    if let Some(batch) = self.open_batch.as_mut() {
                        batch.errors.push((error_file_label(&absolute), error));
                    }
                }
            }
        }
        self.finish_open_batch(window, cx);
    }

    /// Shows the collected errors once the queue is empty and drops the batch.
    /// If every startup path was cancelled in the encoding dialog, the window
    /// simply stays on its pristine untitled tab without an error dialog.
    fn finish_open_batch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = self.open_batch.take() else {
            return;
        };
        if batch.startup {
            // Write the process's own session early (CLI opens also land here,
            // with session restore skipped in favor of the explicit paths).
            self.save_session_now(cx);
        } else {
            self.schedule_session_save(cx);
        }
        if batch.errors.is_empty() {
            self.refocus_editor(window, cx);
            cx.notify();
            // A drop notice queued with the files is shown once the batch has
            // finished without errors (error dialogs go first).
            self.flush_pending_notice(window, cx);
            return;
        }
        let notice = NoticeContent::ReadErrors(batch.errors);
        if batch.startup && !batch.opened_any {
            self.open_dialog(Dialog::StartupOpenError { content: notice }, window, cx);
        } else {
            self.open_dialog(Dialog::Message { content: notice }, window, cx);
        }
    }

    fn confirm_ambiguous_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::AmbiguousEncoding {
            path,
            selected: Some(encoding),
            ..
        }) = self.dialog.clone()
        else {
            return;
        };
        self.confirm_ambiguous_encoding(path, encoding, window, cx);
    }

    fn confirm_ambiguous_encoding(
        &mut self,
        path: PathBuf,
        encoding: TextEncoding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog = None;
        self.open_menu = None;
        let reuse_pristine = self.active_is_pristine(cx);
        let mut batch = self.open_batch.take().unwrap_or(OpenBatch {
            startup: false,
            errors: Vec::new(),
            opened_any: false,
        });
        // A large legacy file chosen explicitly also loads on the background
        // worker so decoding and line-ending normalization do not block the UI.
        let background = std::fs::metadata(&path)
            .ok()
            .filter(|meta| meta.is_file() && should_background_load(meta.len()));
        if let Some(meta) = background {
            self.open_batch = Some(batch);
            self.start_background_load(
                path,
                meta.len(),
                reuse_pristine,
                Some(encoding),
                window,
                cx,
            );
            return;
        }
        match read_text_file_with_encoding(&path, encoding) {
            Ok(loaded) => {
                batch.opened_any = true;
                self.open_batch = Some(batch);
                self.install_loaded_document(path, loaded, reuse_pristine, window, cx);
            }
            Err(error) => {
                batch.errors.push((error_file_label(&path), error));
                self.open_batch = Some(batch);
            }
        }
        self.process_open_queue(window, cx);
    }

    fn cancel_ambiguous_encoding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = None;
        self.process_open_queue(window, cx);
    }

    fn select_ambiguous_encoding(&mut self, encoding: TextEncoding, cx: &mut Context<Self>) {
        if let Some(Dialog::AmbiguousEncoding { selected, .. }) = self.dialog.as_mut() {
            *selected = Some(encoding);
            cx.notify();
        }
    }

    // ------------------------------------------------------------ session

    /// Restores the newest valid session left by a dead process. Only clean
    /// disk content of path tabs is reopened; untitled and loading tabs are
    /// never stored, and unsaved text stays exclusively in recovery snapshots.
    /// Restore is synchronous and bounded by
    /// [`session::SESSION_RESTORE_BYTE_BUDGET`]: files beyond the cumulative
    /// budget are skipped with the skipped notice. Returns `true` when at least
    /// one tab was restored.
    fn restore_session_at_startup(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(dir) = self.session_dir.clone() else {
            return false;
        };
        let own_pid = std::process::id();
        let Some((_path, record)) =
            session::find_restorable(&dir, own_pid, recovery::process_alive)
        else {
            return false;
        };
        let initial_tab = self.active;
        let mut restored_ids: Vec<TabId> = Vec::new();
        let mut restored_by_index: Vec<Option<TabId>> = Vec::new();
        let mut seen_paths: Vec<PathBuf> = Vec::new();
        let mut skipped_names: Vec<String> = Vec::new();
        let mut all_not_found = true;
        let mut restored_bytes: u64 = 0;
        let tab_limit = record.tabs.len().min(session::MAX_SESSION_TABS);
        for entry in record.tabs.iter().take(tab_limit) {
            let raw = PathBuf::from(&entry.path);
            let absolute = std::path::absolute(&raw).unwrap_or(raw);
            if seen_paths
                .iter()
                .any(|existing| same_file_path(existing, &absolute))
            {
                // A duplicate path never creates a second tab.
                restored_by_index.push(None);
                continue;
            }
            seen_paths.push(absolute.clone());
            // Startup restore reads synchronously on the UI thread. Bound the
            // worst case with a cumulative raw-byte budget: large or numerous
            // session files beyond it are skipped with the session notice and
            // can be opened afterwards from recent files or the command line
            // (background loading during restore is not implemented). Missing
            // metadata falls through to `read_text_file` so missing-file
            // wording is preserved.
            let next_len = std::fs::metadata(&absolute).ok().map(|meta| meta.len());
            if let Some(next_len) = next_len
                && !session::session_budget_allows(
                    restored_bytes,
                    next_len,
                    session::SESSION_RESTORE_BYTE_BUDGET,
                )
            {
                all_not_found = false;
                skipped_names.push(error_file_label(&absolute));
                restored_by_index.push(None);
                continue;
            }
            match read_text_file(&absolute) {
                Ok(loaded) => {
                    let target = if restored_ids.is_empty() {
                        initial_tab
                    } else {
                        self.create_tab(window, cx)
                    };
                    // Count only bytes of files that actually restored, using
                    // the raw length recorded by the read itself.
                    restored_bytes = restored_bytes.saturating_add(loaded.fingerprint.len);
                    let (document, text) = Self::document_from_loaded(absolute, loaded);
                    self.apply_loaded_to_tab(target, document, &text, window, cx);
                    if let Some(editor) = self.tab(target).map(|tab| tab.editor.clone()) {
                        let (range, reversed) =
                            session::clamped_cursor_geometry(&text, entry.cursor, entry.anchor);
                        let scroll_y = entry.scroll_y;
                        editor.update(cx, |state, cx| {
                            if range.is_empty() {
                                state.set_selected_range(range, cx);
                            } else {
                                state.set_selected_range_with_direction(range, reversed, cx);
                            }
                            state.set_scroll_y_f64(scroll_y, cx);
                        });
                    }
                    restored_ids.push(target);
                    restored_by_index.push(Some(target));
                }
                Err(error) => {
                    if !matches!(error, ReadFileError::NotFound(_)) {
                        all_not_found = false;
                    }
                    skipped_names.push(error_file_label(&absolute));
                    restored_by_index.push(None);
                }
            }
        }

        let active_target = restored_by_index
            .get(record.active_tab)
            .copied()
            .flatten()
            .or_else(|| restored_ids.last().copied());
        if let Some(target) = active_target {
            self.active = target;
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            self.refocus_editor(window, cx);
        }
        if !skipped_names.is_empty() {
            self.session_notice = Some(SessionNotice {
                kind: if all_not_found {
                    SessionNoticeKind::Missing
                } else {
                    SessionNoticeKind::Skipped
                },
                names: skipped_names,
            });
        }

        // Consume the restored dead-owner file by exact identity, prune other
        // dead-owner sessions beyond the newest few, then persist our own state.
        let _ = session::remove_session_checked(&dir, &record);
        session::prune_dead_sessions(
            &dir,
            session::SESSION_KEEP_DEAD,
            own_pid,
            recovery::process_alive,
        );
        self.save_session_now(cx);
        cx.notify();
        !restored_ids.is_empty()
    }

    /// Called on every editor state notification for a tab; schedules a
    /// debounced session metadata save only when the cursor, selection or
    /// scroll geometry changed.
    fn on_tab_observed(
        &mut self,
        tab_id: TabId,
        editor: &Entity<TextareaState>,
        cx: &mut Context<Self>,
    ) {
        let geometry = {
            let state = editor.read(cx);
            session_geometry_of(state)
        };
        let changed = self.tab_mut(tab_id).is_some_and(|tab| {
            if tab.session_geometry == geometry {
                false
            } else {
                tab.session_geometry = geometry;
                true
            }
        });
        if changed {
            self.schedule_session_save(cx);
        }
    }

    /// Builds this process's session record from path tabs in strip order.
    /// Untitled, loading and non-Unicode-path tabs are skipped; document text
    /// is never read or stored. Returns `None` when no tab has a saved path.
    fn build_session_record(&self, cx: &App) -> Option<SessionRecord> {
        let mut tabs = Vec::new();
        let mut active_index = None;
        for tab in &self.tabs {
            if tab.load.is_some() || tabs.len() >= session::MAX_SESSION_TABS {
                continue;
            }
            let Some(path) = tab.document.path.as_ref().and_then(|path| path.to_str()) else {
                continue;
            };
            let state = tab.editor.read(cx);
            let geometry = session_geometry_of(state);
            if tab.id == self.active {
                active_index = Some(tabs.len());
            }
            tabs.push(session::SessionTab::new(
                path,
                geometry.cursor,
                geometry.anchor,
                f64::from_bits(geometry.scroll_y_bits),
            ));
        }
        if tabs.is_empty() {
            return None;
        }
        let active_tab = active_index.unwrap_or(tabs.len() - 1);
        Some(SessionRecord::new(self.session_stamp, active_tab, tabs))
    }

    /// Schedules a debounced session metadata write. Only paths, cursor,
    /// selection and scroll offsets are persisted; failures are silent.
    fn schedule_session_save(&mut self, cx: &mut Context<Self>) {
        if !self.settings.restore_session || self.session_dir.is_none() || self.closing {
            return;
        }
        self.session_save_seq = self.session_save_seq.wrapping_add(1);
        let seq = self.session_save_seq;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SESSION_SAVE_DEBOUNCE).await;
            let _ = this.update(cx, |this, cx| {
                if this.session_save_seq == seq && this.settings.restore_session && !this.closing {
                    this.save_session_now(cx);
                }
            });
        })
        .detach();
    }

    /// Best-effort removal of this process's own session file. Only the exact
    /// path this process wrote is ever removed.
    fn remove_own_session_file(&mut self) {
        if let Some(path) = self.session_path.take() {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Writes (or removes) this process's session file now. Best effort:
    /// failures never surface to the user because this is convenience state.
    fn save_session_now(&mut self, cx: &mut Context<Self>) {
        self.session_save_seq = self.session_save_seq.wrapping_add(1);
        let Some(dir) = self.session_dir.clone() else {
            return;
        };
        if !self.settings.restore_session {
            self.remove_own_session_file();
            return;
        }
        match self.build_session_record(cx) {
            Some(record) => {
                if let Ok(path) = session::write_session(&dir, &record) {
                    self.session_path = Some(path);
                }
            }
            None => self.remove_own_session_file(),
        }
    }

    /// Writes the snapshot captured when the close began (or removes this
    /// process's session file when there is nothing to save). Runs at most
    /// once per close attempt.
    fn write_final_session(&mut self) {
        if self.session_final_written {
            return;
        }
        self.session_final_written = true;
        self.session_save_seq = self.session_save_seq.wrapping_add(1);
        if !self.settings.restore_session {
            self.session_final = None;
            self.remove_own_session_file();
            return;
        }
        match self.session_final.take() {
            Some(record) => {
                if let Some(dir) = self.session_dir.clone()
                    && let Ok(path) = session::write_session(&dir, &record)
                {
                    self.session_path = Some(path);
                }
            }
            None => self.remove_own_session_file(),
        }
    }

    /// Stops a pending window-close sequence (cancel in a prompt) without
    /// writing the captured close snapshot; the live state is rescheduled.
    fn abort_close_plan(&mut self, cx: &mut Context<Self>) {
        let had_final = self.session_final.take().is_some();
        self.session_final_written = false;
        if had_final {
            self.schedule_session_save(cx);
        }
    }

    /// Settings -> Restore last session: flips the persisted toggle. Turning it
    /// off cancels pending timers and removes the process's own session file so
    /// the next start restores nothing; turning it on schedules a save.
    fn toggle_restore_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.restore_session = !self.settings.restore_session;
        self.settings.save();
        self.session_save_seq = self.session_save_seq.wrapping_add(1);
        if self.settings.restore_session {
            self.schedule_session_save(cx);
        } else {
            self.session_final = None;
            self.session_final_written = false;
            self.remove_own_session_file();
        }
        self.refocus_editor(window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ recovery

    fn cancel_recovery_timers(&mut self, tab_id: TabId) {
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.recovery.trailing_seq = tab.recovery.trailing_seq.wrapping_add(1);
            tab.recovery.max_seq = tab.recovery.max_seq.wrapping_add(1);
            tab.recovery.max_armed = false;
        }
    }

    /// Marks the tab's recovery snapshot dirty and (re)arms the 900 ms trailing
    /// debounce plus a single 2 s maximum-interval watchdog while typing
    /// continues without a pause. Timers refer to the tab by stable id and do
    /// nothing if the tab has been closed.
    fn schedule_recovery(&mut self, tab_id: TabId, cx: &mut Context<Self>) {
        if self.recovery_dir.is_none() {
            return;
        }
        let Some((trailing_seq, arm_max, max_seq)) = self.tab_mut(tab_id).map(|tab| {
            tab.recovery.dirty = true;
            tab.recovery.trailing_seq = tab.recovery.trailing_seq.wrapping_add(1);
            let trailing_seq = tab.recovery.trailing_seq;
            let arm_max = !tab.recovery.max_armed;
            if arm_max {
                tab.recovery.max_armed = true;
                tab.recovery.max_seq = tab.recovery.max_seq.wrapping_add(1);
            }
            (trailing_seq, arm_max, tab.recovery.max_seq)
        }) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RECOVERY_DEBOUNCE).await;
            let _ = this.update(cx, |this, cx| {
                let ready = this.tab(tab_id).is_some_and(|tab| {
                    tab.recovery.trailing_seq == trailing_seq && tab.modified && tab.recovery.dirty
                });
                if ready && this.recovery_dir.is_some() {
                    this.write_recovery_now(tab_id, cx);
                }
            });
        })
        .detach();
        if arm_max {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(RECOVERY_MAX_INTERVAL).await;
                let _ = this.update(cx, |this, cx| {
                    let should_write = match this.tab_mut(tab_id) {
                        Some(tab) if tab.recovery.max_seq == max_seq => {
                            tab.recovery.max_armed = false;
                            tab.modified && tab.recovery.dirty
                        }
                        _ => false,
                    };
                    if should_write && this.recovery_dir.is_some() {
                        this.write_recovery_now(tab_id, cx);
                    }
                });
            })
            .detach();
        }
    }

    fn recovery_record(&self, tab_id: TabId, text: String) -> Option<RecoveryRecord> {
        if text.is_empty() {
            return None;
        }
        let tab = self.tab(tab_id)?;
        Some(RecoveryRecord::new(
            tab.recovery.session_stamp,
            tab.document
                .path
                .as_ref()
                .map(|path| path.display().to_string()),
            tab.document.encoding,
            tab.document.line_ending,
            text,
        ))
    }

    /// Warning inputs that a snapshot write or cleanup retry can change: the
    /// tab's write failure and the workspace-wide cleanup warning (stale-temp
    /// cleanup, per-tab cleanup failures and orphaned closed-tab cleanup).
    fn recovery_flags(&self, tab_id: TabId) -> (bool, bool) {
        let write_failed = self
            .tab(tab_id)
            .is_some_and(|tab| tab.recovery.write_failed);
        (write_failed, self.recovery_cleanup_warning())
    }

    /// Whether any recovery snapshot cleanup is still pending or failed and
    /// should be surfaced in the status bar.
    fn recovery_cleanup_warning(&self) -> bool {
        self.recovery_stale_cleanup_failed
            || !self.orphan_snapshot_paths.is_empty()
            || !self.orphan_sources.is_empty()
            || self.tabs.iter().any(|tab| tab.recovery.cleanup_failed)
    }

    /// Writes the tab's snapshot atomically without forcing it to disk; used
    /// by the debounce timers. Small tabs keep the synchronous path; tabs whose
    /// text exceeds [`RECOVERY_BACKGROUND_THRESHOLD`] write on a background
    /// worker (one write in flight per tab, coalescing further requests).
    fn write_recovery_now(&mut self, tab_id: TabId, cx: &mut Context<Self>) -> bool {
        let text_len = self.tab_text_len(tab_id, cx);
        if recovery_write_is_background(text_len) {
            self.start_background_recovery_write(tab_id, cx)
        } else {
            self.write_recovery_snapshot(tab_id, false, cx)
        }
    }

    /// Writes the tab's snapshot atomically with `sync_all`; used before any
    /// unsaved-changes prompt is shown. Always synchronous for every size so
    /// the prompt cannot appear before a durable snapshot exists.
    fn write_recovery_now_synced(&mut self, tab_id: TabId, cx: &mut Context<Self>) -> bool {
        self.write_recovery_snapshot(tab_id, true, cx)
    }

    /// Serializes a large document's snapshot on a background worker.
    ///
    /// The text is captured on the UI thread (the only copy that cannot be
    /// moved off it), then JSON serialization and the atomic file write run on
    /// the worker under the shared recovery write lock. The worker checks the
    /// tab's generation after acquiring the lock and skips writing when a
    /// synchronous write, restore or clear happened first, so a stale
    /// background snapshot can never overwrite or resurrect a newer/cleared
    /// one.
    fn start_background_recovery_write(&mut self, tab_id: TabId, cx: &mut Context<Self>) -> bool {
        let Some(dir) = self.recovery_dir.clone() else {
            return true;
        };
        let Some(tab) = self.tab(tab_id) else {
            return false;
        };
        if tab.recovery.write_in_flight {
            // Coalesce: the in-flight completion re-arms the recovery timers
            // when the document is still dirty and modified.
            return true;
        }
        let text = self.tab_text(tab_id, cx);
        let Some(record) = self.recovery_record(tab_id, text) else {
            self.clear_recovery_sync(tab_id);
            return true;
        };
        // `write_record` returns this same deterministic path (pid + stamp).
        let snapshot_path = record.path_in(&dir);
        let (seq, generation, captured_generation) = match self.tab_mut(tab_id) {
            Some(tab) => {
                let seq = tab.recovery.text_seq;
                tab.recovery.write_in_flight = true;
                tab.recovery.in_flight_seq = seq;
                tab.recovery.in_flight_path = Some(snapshot_path);
                let generation = tab.recovery.generation.clone();
                let captured = generation.load(Ordering::SeqCst);
                (seq, generation, captured)
            }
            None => return false,
        };
        let lock = self.recovery_write_lock.clone();
        let write_dir = dir;
        let job = cx.background_spawn(async move {
            let _guard = lock_ignore_poison(&lock);
            if generation.load(Ordering::SeqCst) != captured_generation {
                return BackgroundRecoveryWrite::Skipped;
            }
            BackgroundRecoveryWrite::Written(recovery::write_record(&write_dir, &record))
        });
        cx.spawn(async move |this, cx| {
            let outcome = job.await;
            let _ = this.update(cx, |this, cx| {
                this.finish_background_recovery_write(
                    tab_id,
                    seq,
                    captured_generation,
                    outcome,
                    cx,
                );
            });
        })
        .detach();
        true
    }

    /// Removes a snapshot left behind by an obsolete background write. Runs
    /// under the shared write lock; failures stay tracked in the orphan list
    /// for retry and the status-bar cleanup warning.
    fn remove_stale_background_snapshot(&mut self, path: PathBuf) {
        let lock = self.recovery_write_lock.clone();
        let _guard = lock_ignore_poison(&lock);
        if recovery::remove_record(&path).is_err() && !self.orphan_snapshot_paths.contains(&path) {
            self.orphan_snapshot_paths.push(path);
        }
    }

    /// Handles a finished background snapshot write on the UI thread.
    ///
    /// A stale completion (generation changed) never updates the tab's
    /// `session_path` or cleanup flags. If the worker wrote a file, the file is
    /// kept when the tab still exists and either is still modified (it may be
    /// the only fallback snapshot after a failed synchronous write) or the
    /// tab's current session path already owns that path (a newer snapshot was
    /// written there); otherwise it is removed best-effort so a cleared/closed
    /// tab cannot resurrect a snapshot. A current completion claims ownership
    /// of the path (dropping any stale orphan entry for it), clears `dirty`
    /// only when no newer edit happened while the write was in flight, and
    /// cleans up a pending handoff source. When any completion (success, stale
    /// or skipped) leaves the tab modified and dirty, the normal recovery
    /// debounce/watchdog timers are re-armed instead of writing again
    /// immediately, keeping background writes on the normal recovery cadence.
    /// A failed write leaves the document dirty and reports `write_failed`
    /// without retrying immediately.
    fn finish_background_recovery_write(
        &mut self,
        tab_id: TabId,
        seq: u64,
        captured_generation: u64,
        outcome: BackgroundRecoveryWrite,
        cx: &mut Context<Self>,
    ) {
        let before = self.recovery_flags(tab_id);
        if self.tab(tab_id).is_none() {
            if let BackgroundRecoveryWrite::Written(Ok(path)) = outcome {
                self.remove_stale_background_snapshot(path);
            }
            if self.recovery_flags(tab_id) != before {
                cx.notify();
            }
            return;
        }
        let stale = self.tab(tab_id).is_some_and(|tab| {
            tab.recovery.generation.load(Ordering::SeqCst) != captured_generation
        });
        if let Some(tab) = self.tab_mut(tab_id)
            && tab.recovery.write_in_flight
            && tab.recovery.in_flight_seq == seq
        {
            tab.recovery.write_in_flight = false;
            tab.recovery.in_flight_path = None;
        }
        let mut rearm = false;
        if stale {
            if let BackgroundRecoveryWrite::Written(Ok(path)) = outcome {
                let tab_exists = self.tab(tab_id).is_some();
                let tab_modified = self.tab(tab_id).is_some_and(|tab| tab.modified);
                let owns_path = self
                    .tab(tab_id)
                    .and_then(|tab| tab.recovery.session_path.as_deref())
                    == Some(path.as_path());
                if workspace::stale_snapshot_should_be_kept(tab_exists, tab_modified, owns_path) {
                    // The live tab relies on this file now; an old orphan
                    // entry for the same deterministic path must not delete it.
                    self.orphan_snapshot_paths.retain(|orphan| orphan != &path);
                    // Record ownership so a later save, discard or close clears
                    // this fallback snapshot instead of leaving it for the next
                    // launch. The document stays dirty, so a flushed prompt
                    // still rewrites it before asking.
                    if !owns_path && let Some(tab) = self.tab_mut(tab_id) {
                        tab.recovery.session_path = Some(path);
                    }
                } else {
                    self.remove_stale_background_snapshot(path);
                }
            }
            rearm = true;
        } else {
            match outcome {
                BackgroundRecoveryWrite::Skipped => {
                    rearm = true;
                }
                BackgroundRecoveryWrite::Written(Ok(path)) => {
                    // Claiming the path for the live tab drops any stale orphan
                    // entry that could otherwise delete the freshly written file.
                    self.orphan_snapshot_paths.retain(|orphan| orphan != &path);
                    let pending = match self.tab_mut(tab_id) {
                        Some(tab) => {
                            tab.recovery.session_path = Some(path);
                            if tab.recovery.text_seq == seq && tab.modified {
                                tab.recovery.dirty = false;
                            }
                            tab.recovery.write_failed = false;
                            tab.recovery.pending_source.clone()
                        }
                        None => return,
                    };
                    if let Some(source) = pending {
                        let dir = self.recovery_dir.clone();
                        let cleanup_failed = match dir.as_deref() {
                            Some(dir) => {
                                let lock = self.recovery_write_lock.clone();
                                let _guard = lock_ignore_poison(&lock);
                                recovery::remove_record_checked(dir, &source).is_err()
                            }
                            None => true,
                        };
                        if let Some(tab) = self.tab_mut(tab_id) {
                            if cleanup_failed {
                                tab.recovery.cleanup_failed = true;
                            } else {
                                tab.recovery.pending_source = None;
                                tab.recovery.cleanup_failed = false;
                            }
                        }
                    }
                    self.retry_orphan_cleanup();
                    rearm = true;
                }
                BackgroundRecoveryWrite::Written(Err(_)) => {
                    if let Some(tab) = self.tab_mut(tab_id) {
                        tab.recovery.dirty = true;
                        tab.recovery.write_failed = true;
                    }
                }
            }
        }
        if rearm {
            let tab_exists = self.tab(tab_id).is_some();
            let modified = self.tab(tab_id).is_some_and(|tab| tab.modified);
            let dirty = self.tab(tab_id).is_some_and(|tab| tab.recovery.dirty);
            let write_in_flight = self
                .tab(tab_id)
                .is_some_and(|tab| tab.recovery.write_in_flight);
            if workspace::completion_should_rearm(tab_exists, modified, dirty, write_in_flight)
                && self.recovery_dir.is_some()
            {
                self.schedule_recovery(tab_id, cx);
            }
        }
        if self.recovery_flags(tab_id) != before {
            cx.notify();
        }
    }

    fn write_recovery_snapshot(
        &mut self,
        tab_id: TabId,
        synced: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let before = self.recovery_flags(tab_id);
        let written = self.write_recovery_inner(tab_id, synced, cx);
        if self.recovery_flags(tab_id) != before {
            cx.notify();
        }
        written
    }

    fn write_recovery_inner(
        &mut self,
        tab_id: TabId,
        synced: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(dir) = self.recovery_dir.clone() else {
            return true;
        };
        if self.tab(tab_id).is_none() {
            return false;
        }
        let text = self.tab_text(tab_id, cx);
        let Some(record) = self.recovery_record(tab_id, text) else {
            self.clear_recovery_sync(tab_id);
            return true;
        };
        // Invalidate any in-flight background write for this tab and mark the
        // snapshot as corresponding to the current text. The bump happens
        // before waiting for the write lock: a background worker that has not
        // yet acquired the lock skips when it sees the new generation, while a
        // worker already holding the lock finishes first and this newer
        // snapshot replaces its file afterwards.
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.recovery.generation.fetch_add(1, Ordering::SeqCst);
            tab.recovery.text_seq = tab.recovery.text_seq.wrapping_add(1);
        }
        let lock = self.recovery_write_lock.clone();
        let guard = lock_ignore_poison(&lock);
        let result = if synced {
            recovery::write_record_synced(&dir, &record)
        } else {
            recovery::write_record(&dir, &record)
        };
        let written = match result {
            Ok(path) => {
                let pending = match self.tab_mut(tab_id) {
                    Some(tab) => {
                        tab.recovery.session_path = Some(path);
                        tab.recovery.dirty = false;
                        tab.recovery.write_failed = false;
                        tab.recovery.pending_source.clone()
                    }
                    None => return false,
                };
                if let Some(source) = pending {
                    match recovery::remove_record_checked(&dir, &source) {
                        Ok(_) => {
                            if let Some(tab) = self.tab_mut(tab_id) {
                                tab.recovery.pending_source = None;
                                tab.recovery.cleanup_failed = false;
                            }
                        }
                        Err(_) => {
                            if let Some(tab) = self.tab_mut(tab_id) {
                                tab.recovery.cleanup_failed = true;
                            }
                        }
                    }
                }
                true
            }
            Err(_) => {
                // Keep any previous known-good snapshot path untouched and
                // leave the document dirty so the next change or prompt
                // retries the write.
                if let Some(tab) = self.tab_mut(tab_id) {
                    tab.recovery.dirty = true;
                    tab.recovery.write_failed = true;
                }
                false
            }
        };
        drop(guard);
        if written {
            self.retry_orphan_cleanup();
        }
        written
    }

    /// Cancels pending recovery timers for the tab and synchronously flushes
    /// its latest snapshot. Returns `true` when the tab is unmodified or a
    /// current snapshot file exists. Called before every unsaved-changes
    /// prompt for that tab.
    fn flush_recovery_sync(&mut self, tab_id: TabId, cx: &mut Context<Self>) -> bool {
        self.cancel_recovery_timers(tab_id);
        let Some(tab) = self.tab(tab_id) else {
            return true;
        };
        if !tab.modified {
            return true;
        }
        // Also rewrite when the recorded snapshot file disappeared or was
        // replaced while the document was idle, so a forced termination during
        // the prompt cannot leave no snapshot on disk.
        let needs_write = tab.recovery.dirty
            || tab.recovery.write_failed
            || tab
                .recovery
                .session_path
                .as_deref()
                .is_none_or(|path| !path.is_file());
        if needs_write {
            self.write_recovery_now_synced(tab_id, cx)
        } else {
            true
        }
    }

    /// Flushes the latest recovery snapshot for every existing tab in `ids`.
    /// Used before an unsaved-changes prompt so every modified document has a
    /// durable snapshot even if the process is ended while the dialog is open.
    fn flush_modified_tabs(&mut self, ids: &[TabId], cx: &mut Context<Self>) {
        for &id in ids {
            if self.tab(id).is_some() {
                let _ = self.flush_recovery_sync(id, cx);
            }
        }
    }

    /// Cancels pending timers and removes only this tab's snapshot and any
    /// pending handoff source snapshot. Removal failures stay tracked in
    /// `session_path`/`pending_source` and set `cleanup_failed`, so they are
    /// retried instead of being silently forgotten. The startup
    /// `recovery_stale_cleanup_failed` flag is left intact until the next
    /// launch retries stale-temp cleanup. Other tabs' snapshots and other
    /// processes' snapshots in the shared folder are never touched.
    fn clear_recovery_sync(&mut self, tab_id: TabId) {
        self.cancel_recovery_timers(tab_id);
        let dir = self.recovery_dir.clone();
        let Some(tab) = self.tab_mut(tab_id) else {
            return;
        };
        tab.recovery.dirty = false;
        tab.recovery.write_failed = false;
        // Invalidate any in-flight background write before its generation
        // check. A worker that already acquired the lock finishes first; the
        // deterministic in-flight snapshot path is removed below under the
        // same lock so its just-written file cannot survive this clear.
        tab.recovery.generation.fetch_add(1, Ordering::SeqCst);
        tab.recovery.text_seq = tab.recovery.text_seq.wrapping_add(1);
        let session_path = tab.recovery.session_path.take();
        let in_flight_path = tab.recovery.in_flight_path.take();
        let pending = tab.recovery.pending_source.clone();
        let mut cleanup_failed = false;
        if session_path.is_some() || in_flight_path.is_some() || pending.is_some() {
            let lock = self.recovery_write_lock.clone();
            let _guard = lock_ignore_poison(&lock);
            let mut paths: Vec<PathBuf> = Vec::new();
            if let Some(path) = session_path {
                paths.push(path);
            }
            if let Some(path) = in_flight_path
                && !paths.contains(&path)
            {
                paths.push(path);
            }
            let mut failed_paths: Vec<PathBuf> = Vec::new();
            for path in paths {
                if recovery::remove_record(&path).is_err() {
                    cleanup_failed = true;
                    failed_paths.push(path);
                }
            }
            if let Some(source) = pending {
                match dir.as_deref() {
                    Some(dir) => match recovery::remove_record_checked(dir, &source) {
                        Ok(_) => {
                            if let Some(tab) = self.tab_mut(tab_id) {
                                tab.recovery.pending_source = None;
                            }
                        }
                        Err(_) => cleanup_failed = true,
                    },
                    None => cleanup_failed = true,
                }
            }
            if !failed_paths.is_empty() {
                if let Some(tab) = self.tab_mut(tab_id) {
                    tab.recovery.session_path = Some(failed_paths.remove(0));
                }
                for path in failed_paths {
                    if !self.orphan_snapshot_paths.contains(&path) {
                        self.orphan_snapshot_paths.push(path);
                    }
                }
            }
        }
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.recovery.cleanup_failed = cleanup_failed;
        }
        self.retry_orphan_cleanup();
    }

    /// Retries removal of snapshots whose cleanup previously failed, using
    /// only exact single-record removal (never a folder-wide delete). An
    /// orphan path that equals the current session or in-flight snapshot path
    /// of any live tab belongs to that tab and is never deleted as an orphan;
    /// such entries are dropped from the orphan list. Entries whose removal
    /// succeeds or whose source is missing/changed are dropped from the orphan
    /// lists; I/O failures stay tracked for later retries. File operations
    /// hold the shared recovery write lock so they cannot interleave with
    /// background snapshot writes.
    fn retry_orphan_cleanup(&mut self) {
        let Some(dir) = self.recovery_dir.clone() else {
            return;
        };
        if self.orphan_snapshot_paths.is_empty() && self.orphan_sources.is_empty() {
            return;
        }
        let live_paths: Vec<PathBuf> = self
            .tabs
            .iter()
            .flat_map(|tab| {
                [
                    tab.recovery.session_path.clone(),
                    tab.recovery.in_flight_path.clone(),
                ]
            })
            .flatten()
            .collect();
        self.orphan_snapshot_paths
            .retain(|path| !workspace::orphan_path_is_live(path, &live_paths));
        if self.orphan_snapshot_paths.is_empty() && self.orphan_sources.is_empty() {
            return;
        }
        let lock = self.recovery_write_lock.clone();
        let _guard = lock_ignore_poison(&lock);
        self.orphan_snapshot_paths
            .retain(|path| recovery::remove_record(path).is_err());
        self.orphan_sources
            .retain(|source| recovery::remove_record_checked(&dir, source).is_err());
    }

    /// Carries any recovery cleanup failure of `tab_id` into the workspace
    /// orphan lists before the tab is removed, so failed snapshot deletions
    /// survive the tab's removal and remain retried. The caller must have
    /// called `clear_recovery_sync(tab_id)` first. The tab's own
    /// `cleanup_failed` flag is cleared because the failure now lives in the
    /// orphan lists.
    fn release_tab_cleanup(&mut self, tab_id: TabId) {
        let released = self.tab_mut(tab_id).map(|tab| {
            tab.recovery.cleanup_failed = false;
            (
                tab.recovery.session_path.take(),
                tab.recovery.pending_source.take(),
            )
        });
        if let Some((snapshot_path, pending_source)) = released {
            if let Some(path) = snapshot_path
                && !self.orphan_snapshot_paths.contains(&path)
            {
                self.orphan_snapshot_paths.push(path);
            }
            if let Some(source) = pending_source
                && !self.orphan_sources.contains(&source)
            {
                self.orphan_sources.push(source);
            }
        }
        self.retry_orphan_cleanup();
    }

    /// Clears the tab's recovery state and removes it from the strip, keeping
    /// any failed cleanup reachable through the workspace orphan lists.
    fn remove_tab_with_cleanup(&mut self, tab_id: TabId) -> Option<usize> {
        self.clear_recovery_sync(tab_id);
        self.release_tab_cleanup(tab_id);
        self.remove_tab_raw(tab_id)
    }

    fn clear_all_recovery_sync(&mut self) {
        let ids: Vec<TabId> = self.tabs.iter().map(|tab| tab.id).collect();
        for id in ids {
            self.clear_recovery_sync(id);
        }
    }

    /// Restores a valid recovery snapshot into a new untitled modified tab
    /// (reusing the pristine active tab when possible) through the handoff
    /// protocol: the new snapshot is written before the offered source is
    /// removed. Never overwrites an existing non-pristine document. Does not
    /// open or close dialogs; callers handle dialog state and errors.
    fn restore_record_into_new_tab(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), RecoveryDialogError> {
        let Some(dir) = self.recovery_dir.clone() else {
            return Err(RecoveryDialogError::RestoreFailed);
        };
        // Restore into the pristine active tab when possible; never overwrite
        // an existing non-pristine document.
        let reuse_active = self.active_is_pristine(cx);
        let target = if reuse_active {
            self.active
        } else {
            self.create_tab(window, cx)
        };
        let created_new = !reuse_active;
        let Some(stamp) = self.tab(target).map(|tab| tab.recovery.session_stamp) else {
            if created_new {
                self.tabs.retain(|tab| tab.id != target);
            }
            return Err(RecoveryDialogError::RestoreFailed);
        };
        let new_record = RecoveryRecord::new(
            stamp,
            None,
            record.encoding,
            record.line_ending,
            record.text.clone(),
        );
        // Handoff writes the new snapshot and removes the offered source, so
        // it holds the shared recovery write lock like every other snapshot
        // file operation. Bump the target tab's generation and clear its
        // in-flight state under that lock before the handoff writes, so a
        // latent background write for this tab either skips after the handoff
        // or is overwritten by the handoff and can never win afterwards.
        let handoff_result = {
            let lock = self.recovery_write_lock.clone();
            let _guard = lock_ignore_poison(&lock);
            if let Some(tab) = self.tab_mut(target) {
                tab.recovery.generation.fetch_add(1, Ordering::SeqCst);
                tab.recovery.text_seq = tab.recovery.text_seq.wrapping_add(1);
                tab.recovery.write_in_flight = false;
                tab.recovery.in_flight_seq = 0;
                tab.recovery.in_flight_path = None;
            }
            recovery::handoff_restore(&dir, &record, &new_record)
        };
        let handoff = match handoff_result {
            Ok(handoff) => handoff,
            Err(_) => {
                if created_new {
                    self.tabs.retain(|tab| tab.id != target);
                }
                return Err(RecoveryDialogError::RestoreFailed);
            }
        };
        self.cancel_recovery_timers(target);
        let modified = !record.text.is_empty();
        let large_doc = is_large_doc_len(record.text.len());
        let wrap_forced_off = has_very_long_line(&record.text);
        // The handoff snapshot path is now owned by this tab; drop any stale
        // orphan entry for it so retry cleanup can never delete it.
        self.orphan_snapshot_paths
            .retain(|orphan| orphan != &handoff.new_path);
        if let Some(tab) = self.tab_mut(target) {
            tab.recovery.session_path = Some(handoff.new_path);
            tab.recovery.pending_source = if handoff.source_removed {
                None
            } else {
                Some(record.clone())
            };
            tab.recovery.dirty = false;
            tab.recovery.write_failed = false;
            // A benign missing/changed source needs no warning; an I/O cleanup
            // error is surfaced now and retried on the next snapshot write.
            tab.recovery.cleanup_failed = handoff.source_cleanup_error;
            tab.document = Document {
                path: None,
                encoding: record.encoding,
                line_ending: record.line_ending,
                // Restored documents start with no saved text; large snapshots
                // keep it empty as well so no second copy is stored.
                saved_text: String::new(),
                disk: None,
            };
            tab.modified = modified;
            tab.large_doc = large_doc;
            tab.wrap_forced_off = wrap_forced_off;
            tab.load = None;
        }
        // Apply the restored document's wrap mode before installing its text
        // so the restored content is never laid out with the old wrap setting.
        self.sync_tab_soft_wrap(target, window, cx);
        self.set_tab_text(target, &record.text, window, cx);
        self.active = target;
        self.open_menu = None;
        self.ensure_active_tab_visible(window);
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        if modified {
            self.schedule_recovery(target, cx);
        }
        self.schedule_session_save(cx);
        Ok(())
    }

    fn restore_recovered(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::Recovered { .. })) {
            return;
        }
        match self.restore_record_into_new_tab(record, window, cx) {
            Ok(()) => {
                self.recovery_offered_error = None;
                self.dialog = None;
                cx.notify();
            }
            Err(error) => {
                self.recovery_offered_error = Some(error);
                cx.notify();
            }
        }
    }

    fn discard_recovered(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::Recovered { .. })) {
            return;
        }
        let removed = {
            let dir = self.recovery_dir.clone();
            let lock = self.recovery_write_lock.clone();
            let _guard = lock_ignore_poison(&lock);
            match dir.as_deref() {
                Some(dir) => recovery::remove_record_checked(dir, &record),
                None => Ok(false),
            }
        };
        match removed {
            Ok(_) => {
                self.recovery_offered_error = None;
                self.dialog = None;
                self.refocus_editor(window, cx);
                cx.notify();
            }
            Err(_) => {
                self.recovery_offered_error = Some(RecoveryDialogError::DiscardFailed);
                cx.notify();
            }
        }
    }

    // ------------------------------------------------------------ recovery manager

    /// Loads valid recovery snapshots for the manager, excluding snapshots
    /// owned by this process and flagging live owners. A missing recovery
    /// folder lists as empty; other read errors map to the inline load error.
    fn load_recovery_manager_entries(&self) -> Result<Vec<ManagerSnapshot>, Key> {
        let Some(dir) = self.recovery_dir.as_deref() else {
            return Ok(Vec::new());
        };
        let records =
            recovery::list_records_checked(dir).map_err(|_| Key::RecoveryManagerLoadError)?;
        Ok(recovery::manager_snapshots(
            records,
            dir,
            std::process::id(),
            recovery::process_alive,
        ))
    }

    fn open_recovery_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (entries, error) = match self.load_recovery_manager_entries() {
            Ok(entries) => (entries, None),
            Err(key) => (Vec::new(), Some(key)),
        };
        let selected = recovery_selection_after_refresh(&entries, None);
        self.recovery_manager = Some(RecoveryManagerState {
            entries,
            selected,
            error,
            stack_start: 0,
            focus: None,
        });
        self.open_dialog(Dialog::RecoveryManager, window, cx);
    }

    fn refresh_recovery_manager(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let previous = self.recovery_manager.as_ref().map(|state| {
            (
                state
                    .selected
                    .and_then(|index| state.entries.get(index))
                    .map(|entry| (entry.record.pid, entry.record.stamp)),
                state.stack_start,
            )
        });
        let (previous_key, previous_start) = previous.unwrap_or((None, 0));
        let (entries, error) = match self.load_recovery_manager_entries() {
            Ok(entries) => (entries, None),
            Err(key) => (Vec::new(), Some(key)),
        };
        let selected = recovery_selection_after_refresh(&entries, previous_key);
        let stack_start = recovery_window_start(
            previous_start,
            selected,
            entries.len(),
            RECOVERY_MANAGER_VISIBLE_ROWS,
        );
        if let Some(state) = self.recovery_manager.as_mut() {
            state.entries = entries;
            state.selected = selected;
            state.error = error;
            state.stack_start = stack_start;
            // Refresh may have removed the last dead-owner row; clear a
            // Restore/Delete virtual focus that is no longer valid.
            let has_dead = state.has_dead_selection();
            state.focus = recovery_focus_clamped(state.focus, has_dead);
        }
        cx.notify();
    }

    fn select_recovery_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(state) = self.recovery_manager.as_mut() else {
            return;
        };
        if state.entries.get(index).is_none_or(|entry| entry.live) {
            // Live rows are never selectable.
            return;
        }
        state.selected = Some(index);
        state.focus = None;
        state.stack_start = recovery_window_start(
            state.stack_start,
            Some(index),
            state.entries.len(),
            RECOVERY_MANAGER_VISIBLE_ROWS,
        );
        cx.notify();
    }

    fn move_recovery_manager_selection(&mut self, down: bool, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(state) = self.recovery_manager.as_mut() else {
            return;
        };
        // Up/Down move the row selection only while the row list holds virtual
        // focus; a focused button keeps the selection unchanged.
        if state.focus.is_some() {
            return;
        }
        let selected = move_recovery_selection(&state.entries, state.selected, down);
        state.selected = selected;
        state.stack_start = recovery_window_start(
            state.stack_start,
            selected,
            state.entries.len(),
            RECOVERY_MANAGER_VISIBLE_ROWS,
        );
        cx.notify();
    }

    /// Moves the manager's virtual focus one stop forward or backward via
    /// Tab/Shift+Tab, skipping disabled stops. The row list (`None`) is part of
    /// the cycle while a dead-owner row is selected.
    fn recovery_manager_focus_move(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let (current, has_dead) = match self.recovery_manager.as_ref() {
            Some(state) => (state.focus, state.has_dead_selection()),
            None => return,
        };
        let next = recovery_focus_step(current, forward, has_dead);
        if let Some(state) = self.recovery_manager.as_mut() {
            state.focus = next;
        }
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    /// Activates one manager control. Restore/Delete require a selected
    /// dead-owner row; Refresh reloads the list; Close dismisses the dialog.
    fn activate_recovery_control(
        &mut self,
        control: RecoveryControl,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some((selected, has_dead)) = self
            .recovery_manager
            .as_ref()
            .map(|state| (state.selected, state.has_dead_selection()))
        else {
            return;
        };
        match control {
            RecoveryControl::Restore => {
                if has_dead && let Some(index) = selected {
                    self.restore_manager_entry(index, window, cx);
                }
            }
            RecoveryControl::Delete => {
                if has_dead && let Some(index) = selected {
                    self.open_recovery_delete_confirm(index, window, cx);
                }
            }
            RecoveryControl::Refresh => self.refresh_recovery_manager(cx),
            RecoveryControl::Close => self.close_dialog(window, cx),
        }
    }

    /// Space key-up on a focused manager control. Unlike Enter on the row list
    /// this never falls back to restoring the selected row when no control is
    /// focused. The dialog card invokes this on key-up so the Space character
    /// message is discarded while the non-text card still holds focus, before
    /// an action can return focus to the editor.
    fn activate_recovery_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(control) = self.recovery_manager.as_ref().and_then(|state| state.focus) else {
            return;
        };
        let has_dead = self
            .recovery_manager
            .as_ref()
            .is_some_and(RecoveryManagerState::has_dead_selection);
        if !recovery_control_enabled(control, has_dead) {
            return;
        }
        self.activate_recovery_control(control, window, cx);
    }

    /// Enter in the manager: activates the virtually focused control, or with
    /// the row list focused restores the selected row (closing the dialog when
    /// there is no selection, as before).
    fn confirm_recovery_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some((focus, selected)) = self
            .recovery_manager
            .as_ref()
            .map(|state| (state.focus, state.selected))
        else {
            return;
        };
        if let Some(control) = focus {
            self.activate_recovery_control(control, window, cx);
            return;
        }
        let Some(index) = selected else {
            // Enter with an empty list or error state behaves like Close.
            self.close_dialog(window, cx);
            return;
        };
        self.restore_manager_entry(index, window, cx);
    }

    fn restore_manager_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(entry) = self
            .recovery_manager
            .as_ref()
            .and_then(|state| state.entries.get(index))
            .cloned()
        else {
            return;
        };
        if entry.live {
            return;
        }
        match self.restore_record_into_new_tab(entry.record, window, cx) {
            Ok(()) => {
                self.recovery_offered_error = None;
                // Closing the manager clears its state, refocuses the restored
                // tab's editor and resumes any paused open queue/notices.
                self.close_dialog(window, cx);
            }
            Err(_) => {
                if let Some(state) = self.recovery_manager.as_mut() {
                    state.error = Some(Key::RecoveryRestoreFailed);
                }
                cx.notify();
            }
        }
    }

    fn open_recovery_delete_confirm(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(entry) = self
            .recovery_manager
            .as_ref()
            .and_then(|state| state.entries.get(index))
            .cloned()
        else {
            return;
        };
        if entry.live {
            return;
        }
        if let Some(state) = self.recovery_manager.as_mut() {
            state.selected = Some(index);
            state.stack_start = recovery_window_start(
                state.stack_start,
                Some(index),
                state.entries.len(),
                RECOVERY_MANAGER_VISIBLE_ROWS,
            );
        }
        // Name and saved time are derived at render time so the confirmation
        // follows the current interface language.
        self.dialog = Some(Dialog::RecoveryDeleteConfirm {
            record: entry.record,
        });
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    fn cancel_recovery_delete_confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryDeleteConfirm { .. })) {
            return;
        }
        self.dialog = Some(Dialog::RecoveryManager);
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    fn confirm_recovery_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::RecoveryDeleteConfirm { record }) = self.dialog.clone() else {
            return;
        };
        let removed = {
            let lock = self.recovery_write_lock.clone();
            let _guard = lock_ignore_poison(&lock);
            match self.recovery_dir.as_deref() {
                Some(dir) => recovery::remove_record_checked(dir, &record),
                None => Ok(false),
            }
        };
        let previous_index = self
            .recovery_manager
            .as_ref()
            .and_then(|state| state.selected)
            .unwrap_or(0);
        let previous_start = self
            .recovery_manager
            .as_ref()
            .map_or(0, |state| state.stack_start);
        match removed {
            Ok(_) => {
                // Deleted, missing or already changed: reload the list and
                // keep the nearest remaining row selected.
                let (entries, error) = match self.load_recovery_manager_entries() {
                    Ok(entries) => (entries, None),
                    Err(key) => (Vec::new(), Some(key)),
                };
                let selected = recovery_selection_after_delete(&entries, previous_index);
                let stack_start = recovery_window_start(
                    previous_start,
                    selected,
                    entries.len(),
                    RECOVERY_MANAGER_VISIBLE_ROWS,
                );
                if let Some(state) = self.recovery_manager.as_mut() {
                    state.entries = entries;
                    state.selected = selected;
                    state.error = error;
                    state.stack_start = stack_start;
                    // Deleting the last dead-owner row clears a Restore/Delete
                    // virtual focus; Refresh/Close stay valid.
                    let has_dead = state.has_dead_selection();
                    state.focus = recovery_focus_clamped(state.focus, has_dead);
                }
                self.dialog = Some(Dialog::RecoveryManager);
                window.focus(&self.dialog_focus, cx);
                cx.notify();
            }
            Err(_) => {
                if let Some(state) = self.recovery_manager.as_mut() {
                    state.error = Some(Key::RecoveryDiscardFailed);
                }
                self.dialog = Some(Dialog::RecoveryManager);
                window.focus(&self.dialog_focus, cx);
                cx.notify();
            }
        }
    }

    // ------------------------------------------------------------ find and replace

    /// Updates the localized placeholders of every per-tab find panel after a
    /// language change. The editor entities themselves are never recreated.
    fn refresh_find_placeholders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let language = self.language;
        let find_placeholder = i18n::text(language, Key::Find);
        let replace_placeholder = i18n::text(language, Key::FindReplace);
        let entries: Vec<(Entity<InputState>, Entity<InputState>)> = self
            .tabs
            .iter()
            .filter_map(|tab| {
                tab.find
                    .as_ref()
                    .map(|find| (find.query.clone(), find.replacement.clone()))
            })
            .collect();
        for (query, replacement) in entries {
            query.update(cx, |state, cx| {
                state.set_placeholder(find_placeholder, window, cx);
            });
            replacement.update(cx, |state, cx| {
                state.set_placeholder(replace_placeholder, window, cx);
            });
        }
    }

    /// Creates the tab's find state and input entities on first use.
    fn ensure_find_state(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab(tab_id).is_none() || self.tab(tab_id).is_some_and(|tab| tab.find.is_some()) {
            return;
        }
        let language = self.language;
        let query_placeholder = i18n::text(language, Key::Find);
        let replace_placeholder = i18n::text(language, Key::FindReplace);
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(query_placeholder));
        let replacement = cx.new(|cx| InputState::new(window, cx).placeholder(replace_placeholder));
        let query_subscription = cx.subscribe_in(
            &query,
            window,
            move |this, state, event: &InputEvent, window, cx| {
                this.on_find_input_event(tab_id, FindField::Query, state, event, window, cx);
            },
        );
        let replacement_subscription = cx.subscribe_in(
            &replacement,
            window,
            move |this, state, event: &InputEvent, window, cx| {
                this.on_find_input_event(tab_id, FindField::Replace, state, event, window, cx);
            },
        );
        let find = FindState {
            query,
            replacement,
            query_text: String::new(),
            replacement_text: String::new(),
            options: FindOptions::default(),
            matches: FindResult::default(),
            current: None,
            dirty: false,
            searching: false,
            generation: 0,
            open: false,
            replace_mode: false,
            focus_index: 0,
            anchor_override: None,
            nav_forward: None,
            reveal_on_result: false,
            _subscriptions: vec![query_subscription, replacement_subscription],
        };
        if let Some(tab) = self.tab_mut(tab_id) {
            tab.find = Some(find);
        }
    }

    fn on_find_input_event(
        &mut self,
        tab_id: TabId,
        field: FindField,
        state: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab(tab_id).and_then(|tab| tab.find.as_ref()).is_none() {
            return;
        }
        match event {
            InputEvent::Change => {
                // Single-line fields reject tabs and line breaks; apply the
                // same filter so the stored text always agrees with the field.
                let raw = state.read(cx).value();
                let cleaned = find::single_line_field_text(&raw);
                let mut query_changed = false;
                {
                    let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                        return;
                    };
                    match field {
                        FindField::Query => {
                            if find.query_text != cleaned {
                                find.query_text = cleaned;
                                find.dirty = true;
                                query_changed = true;
                            }
                        }
                        // Editing the replacement text does not affect which
                        // matches exist; only update the stored replacement.
                        FindField::Replace => find.replacement_text = cleaned,
                    }
                }
                if query_changed {
                    self.schedule_find_recompute(tab_id, window, cx);
                }
                cx.notify();
            }
            InputEvent::PressEnter { shift, .. } => {
                // Enter in either field moves to the next match; Shift+Enter
                // moves to the previous one.
                self.find_navigate(tab_id, !*shift, window, cx);
            }
            InputEvent::Focus => {
                let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                    return;
                };
                find.focus_index = find_control_index(find.replace_mode, field.control());
                let handle = state.read(cx).focus_handle(cx);
                self.set_find_selection_focus(tab_id, Some(handle), cx);
                cx.notify();
            }
            InputEvent::Blur => {}
        }
    }

    /// Opens (or refocuses) the active tab's find/replace panel. In replace
    /// mode both rows are shown; the query field always receives focus with
    /// its content selected, and a single-line selection from the editor
    /// prefills the query when it is short enough.
    fn open_find_panel(&mut self, replace_mode: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        if self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let was_open = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| find.open);
        self.ensure_find_state(tab_id, window, cx);
        // Only prefill when the panel transitions from closed to open; pressing
        // Ctrl+F/Ctrl+H while it is already open keeps the tab's current query
        // (the editor selection may just be the previous match).
        let prefill = if was_open {
            None
        } else {
            let Some(tab) = self.tab(tab_id) else {
                return;
            };
            let state = tab.editor.read(cx);
            let range = state.selected_range();
            let selected_bytes = range.end.saturating_sub(range.start);
            if range.is_empty() || selected_bytes > 1024 {
                None
            } else {
                let selected = state.selected_value().to_string();
                find::selection_prefill(&selected, 0..selected.len())
            }
        };
        let mut set_query = None;
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.open = true;
            find.replace_mode = replace_mode;
            find.focus_index = 0;
            if let Some(prefill) = prefill {
                find.query_text = prefill.clone();
                set_query = Some((find.query.clone(), prefill));
                find.dirty = true;
            }
        }
        let Some(query) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| find.query.clone())
        else {
            return;
        };
        if let Some((entity, text)) = set_query {
            entity.update(cx, |state, cx| state.set_value(text, window, cx));
        }
        self.open_menu = None;
        let query_handle = query.read(cx).focus_handle(cx);
        query.update(cx, |state, cx| {
            state.focus(window, cx);
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        self.set_find_selection_focus(tab_id, Some(query_handle), cx);
        self.schedule_find_recompute(tab_id, window, cx);
        cx.notify();
    }

    /// Closes the active tab's find panel without discarding its query,
    /// replacement, options or matches, and returns focus to the editor.
    fn close_find_panel(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if !find.open {
                return;
            }
            find.open = false;
            find.replace_mode = false;
            // Preserve the real dirty state: clean matches remain usable by
            // F3/Shift+F3 without forcing a recompute that would reselect the
            // current match. Pending background results are still cancelled.
            find.generation = find.generation.wrapping_add(1);
            find.searching = false;
            find.reveal_on_result = false;
            find.nav_forward = None;
            find.anchor_override = None;
        }
        self.set_find_selection_focus(tab_id, None, cx);
        cx.notify();
        if self.active == tab_id && self.dialog.is_none() {
            self.refocus_editor(window, cx);
        }
    }

    /// Whether the active tab has an open find panel.
    fn active_find_open(&self) -> bool {
        self.active_tab()
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| find.open)
    }

    /// Recomputes matches for the tab's current query after the debounce.
    /// Small documents search on the UI thread; large documents hand a text
    /// snapshot to a background worker. Every call bumps the tab's generation,
    /// so stale timers and stale background results are ignored.
    fn schedule_find_recompute(
        &mut self,
        tab_id: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let generation = {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.generation = find.generation.wrapping_add(1);
            let generation = find.generation;
            if find.query_text.is_empty() {
                find.matches = FindResult::default();
                find.current = None;
                find.dirty = false;
                find.searching = false;
                find.reveal_on_result = false;
                find.nav_forward = None;
                find.anchor_override = None;
                cx.notify();
                return;
            }
            find.dirty = true;
            find.reveal_on_result = false;
            find.nav_forward = None;
            generation
        };
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(FIND_DEBOUNCE).await;
            let _ = this.update_in(cx, |this, window, cx| {
                let current_generation = this
                    .tab(tab_id)
                    .and_then(|tab| tab.find.as_ref())
                    .map(|find| find.generation);
                if current_generation != Some(generation) {
                    return;
                }
                let Some(find) = this.tab(tab_id).and_then(|tab| tab.find.as_ref()) else {
                    return;
                };
                if find.query_text.is_empty() {
                    return;
                }
                let text_len = this.tab_text_len(tab_id, cx);
                if text_len <= FIND_SYNC_THRESHOLD {
                    let Some((query, options)) = this.tab(tab_id).and_then(|tab| {
                        tab.find
                            .as_ref()
                            .map(|find| (find.query_text.clone(), find.options))
                    }) else {
                        return;
                    };
                    let text = this.tab_text(tab_id, cx);
                    let result = find::find_all(&text, &query, options);
                    this.apply_find_result(tab_id, generation, result, None, window, cx);
                } else {
                    this.start_background_find(tab_id, generation, window, cx);
                }
            });
        })
        .detach();
    }

    /// Spawns a background literal search for a large document and applies
    /// its result on the UI thread if the tab and generation still match.
    fn start_background_find(
        &mut self,
        tab_id: TabId,
        generation: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((query, options)) = self.tab(tab_id).and_then(|tab| {
            tab.find
                .as_ref()
                .map(|find| (find.query_text.clone(), find.options))
        }) else {
            return;
        };
        if query.is_empty() {
            return;
        }
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if find.generation != generation {
                return;
            }
            find.searching = true;
            find.dirty = true;
        }
        let text = self.tab_text(tab_id, cx);
        cx.notify();
        let job = cx.background_spawn(async move { find::find_all(&text, &query, options) });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.apply_find_result(tab_id, generation, result, None, window, cx);
            });
        })
        .detach();
    }

    /// Recomputes matches synchronously on the UI thread (small documents) and
    /// selects the nearest match in `forward` direction.
    fn find_recompute_sync(
        &mut self,
        tab_id: TabId,
        forward: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some((query, options)) = self.tab(tab_id).and_then(|tab| {
            tab.find
                .as_ref()
                .map(|find| (find.query_text.clone(), find.options))
        }) else {
            return;
        };
        if query.is_empty() {
            return;
        }
        let generation = {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.generation = find.generation.wrapping_add(1);
            find.generation
        };
        let text = self.tab_text(tab_id, cx);
        let result = find::find_all(&text, &query, options);
        self.apply_find_result(tab_id, generation, result, Some(forward), window, cx);
    }

    /// Cancels any pending debounce and starts a background search immediately
    /// for a navigation request (F3/Shift+F3) on a large document.
    fn find_start_background_now(
        &mut self,
        tab_id: TabId,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let generation = {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if find.query_text.is_empty() {
                return;
            }
            find.generation = find.generation.wrapping_add(1);
            find.nav_forward = Some(forward);
            find.reveal_on_result = true;
            find.dirty = true;
            find.generation
        };
        self.start_background_find(tab_id, generation, window, cx);
    }

    /// Applies a finished search result if it is still current.
    ///
    /// Selection target rules:
    /// - Navigation recomputes (explicit `direction` for small documents, or
    ///   `nav_forward` for large F3/Shift+F3) choose relative to the previous
    ///   current match: forward = first match starting at/after its end
    ///   (wrap), backward = last match ending at/before its start (wrap). With
    ///   no previous match they fall back to the caret anchor.
    /// - Other scans with `anchor_override` (after Replace one) choose the
    ///   first match starting at/after the anchor (wrap).
    /// - Other refreshes stay near the previous match start (or caret).
    ///
    /// Selection/reveal happens for navigation requests or while focus is in
    /// the find panel; a refresh triggered while the user types in the editor
    /// only updates matches and counter and never moves the caret/selection.
    fn apply_find_result(
        &mut self,
        tab_id: TabId,
        generation: u64,
        result: FindResult,
        direction: Option<bool>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let find_focus_focused = self.find_focus.is_focused(window);
        let Some((editor, current, reveal)) = self.tab(tab_id).and_then(|tab| {
            let find = tab.find.as_ref()?;
            if find.generation != generation {
                return None;
            }
            let editor = tab.editor.clone();
            let previous = find
                .current
                .and_then(|index| find.matches.ranges.get(index))
                .copied();
            let navigating = direction.is_some() || find.nav_forward.is_some();
            let cursor = editor.read(cx).selected_range().start;
            let current = if navigating {
                let forward = direction.or(find.nav_forward).unwrap_or(true);
                find::navigation_target_index(&result.ranges, previous, cursor, forward)
            } else if let Some(anchor) = find.anchor_override {
                find::first_at_or_after(&result.ranges, anchor)
            } else {
                let base = previous.map(|range| range.start).unwrap_or(cursor);
                find::nearest_index(&result.ranges, base, true)
            };
            let panel_focused = find_focus_focused
                || find.query.read(cx).focus_handle(cx).is_focused(window)
                || find
                    .replacement
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window);
            // A navigation recompute always selects; an automatic refresh while
            // the panel is open selects only when focus is in the panel
            // (query/replacement fields or a virtual control), never while the
            // user types in the editor.
            let reveal =
                direction.is_some() || find.reveal_on_result || (find.open && panel_focused);
            Some((editor, current, reveal))
        }) else {
            return;
        };
        let selected = current.and_then(|index| result.ranges.get(index).copied());
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if find.generation != generation {
                return;
            }
            find.matches = result;
            find.current = current;
            find.dirty = false;
            find.searching = false;
            find.anchor_override = None;
            find.nav_forward = None;
            find.reveal_on_result = false;
        }
        if reveal && let Some(range) = selected {
            Self::select_and_reveal_match(&editor, range, cx);
        }
        cx.notify();
    }

    /// Selects a match in the editor without focusing it and scrolls it into
    /// view with one row of clearance.
    ///
    /// The viewport is computed in display rows (soft-wrapped rows) directly
    /// from the scroll offset, line height and text viewport height. The
    /// engine's `visible_row_range()` is a padded buffer-line prefetch range,
    /// so mapping it would overestimate the viewport on wrapped documents and
    /// could skip the scroll entirely.
    fn select_and_reveal_match(
        editor: &Entity<TextareaState>,
        range: MatchRange,
        cx: &mut Context<Self>,
    ) {
        editor.update(cx, |state, cx| {
            state.set_selected_range(range.start..range.end, cx);
            let view = {
                let display_map = state.display_map();
                let target_row = display_map.offset_to_display_row(range.start, false);
                let total_rows = display_map.display_row_count();
                let line_height = state
                    .line_height()
                    .map(|height| f64::from(f32::from(height)));
                let viewport_height = state
                    .text_bounds()
                    .map(|bounds| f64::from(f32::from(bounds.size.height)))
                    .unwrap_or_else(|| f64::from(f32::from(state.input_bounds().size.height)));
                let scroll_y = state.scroll_y_f64();
                (
                    target_row,
                    total_rows,
                    line_height,
                    viewport_height,
                    scroll_y,
                )
            };
            let (target_row, total_rows, Some(line_height), viewport_height, scroll_y) = view
            else {
                return;
            };
            let span = find::display_viewport(scroll_y, viewport_height, line_height, total_rows);
            if let Some(new_y) = find::reveal_scroll(
                scroll_y,
                span.start,
                span.end,
                target_row,
                line_height,
                FIND_REVEAL_MARGIN_ROWS,
            ) {
                state.set_scroll_y_f64(new_y, cx);
            }
        });
    }

    /// Moves to the next/previous match with wrap-around, refreshing stale
    /// matches first. Does nothing for an empty query; large-document searches
    /// finish asynchronously and select the match when they arrive.
    fn find_navigate(
        &mut self,
        tab_id: TabId,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_use_document_actions() {
            return;
        }
        if self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let Some((query_empty, dirty, searching)) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| (find.query_text.is_empty(), find.dirty, find.searching))
        else {
            return;
        };
        if query_empty || searching {
            return;
        }
        if dirty {
            if self.tab_text_len(tab_id, cx) <= FIND_SYNC_THRESHOLD {
                self.find_recompute_sync(tab_id, forward, window, cx);
            } else {
                self.find_start_background_now(tab_id, forward, window, cx);
            }
            return;
        }
        let Some((len, current)) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| (find.matches.ranges.len(), find.current))
        else {
            return;
        };
        let Some(index) = find::next_index(current, len, forward) else {
            return;
        };
        let range = {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.current = Some(index);
            find.matches.ranges.get(index).copied()
        };
        let Some(editor) = self.tab(tab_id).map(|tab| tab.editor.clone()) else {
            return;
        };
        if let Some(range) = range {
            Self::select_and_reveal_match(&editor, range, cx);
        }
        cx.notify();
    }

    /// F3/Shift+F3 and Edit menu Find Next/Previous: navigate the tab's last
    /// query, or open the Find panel focused on the query when none exists.
    fn find_next_or_open(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        if self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let has_query = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| !find.query_text.is_empty());
        if !has_query {
            self.open_find_panel(false, window, cx);
            return;
        }
        self.find_navigate(tab_id, forward, window, cx);
    }

    /// Focuses one of the panel's text fields and records it as the virtual
    /// focus position.
    fn focus_find_field(
        &mut self,
        tab_id: TabId,
        field: FindField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((entity, replace_mode)) = self.tab(tab_id).and_then(|tab| {
            tab.find.as_ref().map(|find| {
                let entity = match field {
                    FindField::Query => find.query.clone(),
                    FindField::Replace => find.replacement.clone(),
                };
                (entity, find.replace_mode)
            })
        }) else {
            return;
        };
        let handle = entity.read(cx).focus_handle(cx);
        entity.update(cx, |state, cx| state.focus(window, cx));
        if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
            find.focus_index = find_control_index(replace_mode, field.control());
        }
        self.set_find_selection_focus(tab_id, Some(handle), cx);
        cx.notify();
    }

    /// Associates the tab's editor selection with a focus handle inside the
    /// find panel. The editor engine only paints the current match while it
    /// has selection focus (the editor itself or an associated panel), so this
    /// keeps the highlight visible while the query/replacement field or a
    /// panel control is focused.
    fn set_find_selection_focus(
        &mut self,
        tab_id: TabId,
        focus: Option<gpui::FocusHandle>,
        cx: &mut Context<Self>,
    ) {
        if let Some(editor) = self.tab(tab_id).map(|tab| tab.editor.clone()) {
            editor.update(cx, |state, cx| state.set_selection_focus(focus, cx));
        }
    }

    /// Gives virtual focus to a non-input panel control (mouse click or
    /// keyboard Tab). Input fields are focused through [`Self::focus_find_field`].
    fn focus_find_control(
        &mut self,
        tab_id: TabId,
        control: FindControl,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(field) = find_control_field(control) {
            self.focus_find_field(tab_id, field, window, cx);
            return;
        }
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if !find.open {
                return;
            }
            find.focus_index = find_control_index(find.replace_mode, control);
        }
        window.focus(&self.find_focus, cx);
        self.set_find_selection_focus(tab_id, Some(self.find_focus.clone()), cx);
        cx.notify();
    }

    /// Moves the panel's virtual focus one stop forward or backward (wrapping)
    /// and focuses the target field or the panel focus sink.
    fn find_focus_move(
        &mut self,
        tab_id: TabId,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((replace_mode, focus_index, open, query_empty, searching, total)) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| {
                (
                    find.replace_mode,
                    find.focus_index,
                    find.open,
                    find.query_text.is_empty(),
                    find.searching,
                    find.matches.total,
                )
            })
        else {
            return;
        };
        if !open {
            return;
        }
        let controls = find_controls(replace_mode);
        let actions_allowed = self.can_use_document_actions();
        let order: Vec<usize> = (0..controls.len()).collect();
        let next = next_enabled_control(&order, focus_index, forward, |index| {
            controls.get(index).is_some_and(|control| {
                find_control_enabled(*control, query_empty, searching, total, actions_allowed)
            })
        });
        let Some(control) = controls.get(next).copied() else {
            return;
        };
        if let Some(field) = find_control_field(control) {
            self.focus_find_field(tab_id, field, window, cx);
            return;
        }
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.focus_index = next;
        }
        window.focus(&self.find_focus, cx);
        self.set_find_selection_focus(tab_id, Some(self.find_focus.clone()), cx);
        cx.notify();
    }

    /// Toggles Match case or Whole word and re-runs the search.
    fn toggle_find_option(
        &mut self,
        tab_id: TabId,
        control: FindControl,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if !find.open {
                return;
            }
            match control {
                FindControl::MatchCase => {
                    find.options.case_sensitive = !find.options.case_sensitive
                }
                FindControl::WholeWord => find.options.whole_word = !find.options.whole_word,
                _ => return,
            }
            find.dirty = true;
        }
        self.schedule_find_recompute(tab_id, window, cx);
        cx.notify();
    }

    /// Enter/Space on the virtually focused non-input control.
    /// Up/Down on the virtual panel focus: both toggle the focused Match case
    /// or Whole word control; any other focus position is a no-op. (Designer
    /// spec: Up/Down changes toggles.)
    fn find_toggle_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        let Some((open, replace_mode, focus_index, query_empty, total, searching)) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| {
                (
                    find.open,
                    find.replace_mode,
                    find.focus_index,
                    find.query_text.is_empty(),
                    find.matches.total,
                    find.searching,
                )
            })
        else {
            return;
        };
        if !open {
            return;
        }
        let Some(control) = find_controls(replace_mode).get(focus_index).copied() else {
            return;
        };
        if !matches!(control, FindControl::MatchCase | FindControl::WholeWord) {
            return;
        }
        if !find_control_enabled(
            control,
            query_empty,
            searching,
            total,
            self.can_use_document_actions(),
        ) {
            return;
        }
        self.toggle_find_option(tab_id, control, window, cx);
    }

    fn find_activate_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        let Some((open, replace_mode, focus_index, query_empty, total, searching)) = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .map(|find| {
                (
                    find.open,
                    find.replace_mode,
                    find.focus_index,
                    find.query_text.is_empty(),
                    find.matches.total,
                    find.searching,
                )
            })
        else {
            return;
        };
        if !open {
            return;
        }
        let Some(control) = find_controls(replace_mode).get(focus_index).copied() else {
            return;
        };
        let enabled = find_control_enabled(
            control,
            query_empty,
            searching,
            total,
            self.can_use_document_actions(),
        );
        match control {
            FindControl::Query | FindControl::ReplaceField => {
                if let Some(field) = find_control_field(control) {
                    self.focus_find_field(tab_id, field, window, cx);
                }
            }
            FindControl::MatchCase | FindControl::WholeWord => {
                self.toggle_find_option(tab_id, control, window, cx);
            }
            FindControl::Prev => {
                if enabled {
                    self.find_navigate(tab_id, false, window, cx);
                }
            }
            FindControl::Next => {
                if enabled {
                    self.find_navigate(tab_id, true, window, cx);
                }
            }
            FindControl::ReplaceOne => {
                if enabled {
                    self.find_replace_one(window, cx);
                }
            }
            FindControl::ReplaceAll => {
                if enabled {
                    self.open_replace_all_dialog(window, cx);
                }
            }
            FindControl::Close => self.close_find_panel(tab_id, window, cx),
        }
    }

    /// Replaces the current match in the active tab and leaves the next match
    /// selected once the text-change search settles.
    ///
    /// Fast path: when cached matches are clean (`!dirty && !searching`) and
    /// the chosen range still matches the current text, the cached ranges are
    /// reused without a full scan. Otherwise a fresh synchronous scan runs and
    /// first bumps the generation and clears `searching`, so any pending
    /// debounce timer or background search is invalidated. That fresh scan
    /// (like Replace All's count and plan) runs on the UI thread, so on large
    /// documents in a dirty/searching state it can pause for a scan duration;
    /// this is a documented M4 limitation. The advance anchor (just past the
    /// inserted replacement) is restored in a deferred effect queued after the
    /// Change event's text-change invalidation, so Replace advances even when
    /// the replacement itself contains the query.
    fn find_replace_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        if self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let Some((query, replacement, options, old_range, anchor_override, clean)) =
            self.tab(tab_id).and_then(|tab| {
                tab.find.as_ref().map(|find| {
                    let old_range = find
                        .current
                        .and_then(|index| find.matches.ranges.get(index))
                        .copied();
                    (
                        find.query_text.clone(),
                        find.replacement_text.clone(),
                        find.options,
                        old_range,
                        find.anchor_override,
                        !find.dirty && !find.searching,
                    )
                })
            })
        else {
            return;
        };
        if query.is_empty() {
            return;
        }
        let Some(editor) = self.tab(tab_id).map(|tab| tab.editor.clone()) else {
            return;
        };
        let cursor = editor.read(cx).selected_range().start;
        // Clean and empty: there is nothing to replace and no stale scan.
        if clean
            && self
                .tab(tab_id)
                .and_then(|tab| tab.find.as_ref())
                .is_some_and(|find| find.matches.ranges.is_empty())
        {
            return;
        }
        let text = self.tab_text(tab_id, cx);
        let mut cached_target = None;
        if clean {
            cached_target = self.tab(tab_id).and_then(|tab| {
                let find = tab.find.as_ref()?;
                let index = find::replace_target_index(
                    &find.matches.ranges,
                    anchor_override,
                    old_range,
                    cursor,
                )?;
                let range = find.matches.ranges.get(index).copied()?;
                find::cached_match_is_valid(&text, range, &query, options).then_some((index, range))
            });
        }
        let (fresh_matches, index, range) = if let Some((index, range)) = cached_target {
            (None, index, range)
        } else {
            // Fresh synchronous scan: invalidate pending debounce timers and
            // background results before scanning.
            {
                let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                    return;
                };
                find.begin_sync_scan();
            }
            let fresh = find::find_all(&text, &query, options);
            if fresh.ranges.is_empty() {
                if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
                    find.matches = fresh;
                    find.current = None;
                    find.dirty = false;
                    find.searching = false;
                    find.anchor_override = None;
                }
                cx.notify();
                return;
            }
            let index =
                find::replace_target_index(&fresh.ranges, anchor_override, old_range, cursor)
                    .unwrap_or(0);
            let range = fresh.ranges[index];
            (Some(fresh), index, range)
        };
        let anchor = range.start.saturating_add(replacement.len());
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            if let Some(fresh) = fresh_matches {
                find.matches = fresh;
            }
            find.current = Some(index);
            find.dirty = false;
            find.searching = false;
            find.anchor_override = None;
        }
        editor.update(cx, |state, cx| {
            state.set_selected_range(range.start..range.end, cx);
            state.replace(replacement, window, cx);
        });
        // `replace` queues InputEvent::Change; when it flushes, on_tab_change
        // invalidates the find state (bumping the generation and clearing
        // anchor_override). Restore the advance anchor in a deferred effect
        // queued after that Change event so the next recompute or fresh scan
        // continues just past the inserted replacement.
        cx.defer_in(window, move |this, _window, cx| {
            if let Some(find) = this.tab_mut(tab_id).and_then(|tab| tab.find.as_mut())
                && find.open
                && !find.query_text.is_empty()
            {
                find.anchor_override = Some(anchor);
            }
            cx.notify();
        });
        cx.notify();
    }

    /// Opens the Replace All confirmation with a fresh match count. Does
    /// nothing when the query is empty or nothing matches.
    ///
    /// The count scan is synchronous on the UI thread and bumps the generation
    /// with `searching` cleared first, invalidating any pending debounce timer
    /// or background search. On large documents this count scan (and the plan
    /// scan on confirmation) still runs synchronously; that is a documented
    /// limitation of M4.
    fn open_replace_all_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let tab_id = self.active;
        if self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let Some((query, replacement, options, old_range)) = self.tab(tab_id).and_then(|tab| {
            tab.find.as_ref().map(|find| {
                let old_range = find
                    .current
                    .and_then(|index| find.matches.ranges.get(index))
                    .copied();
                (
                    find.query_text.clone(),
                    find.replacement_text.clone(),
                    find.options,
                    old_range,
                )
            })
        }) else {
            return;
        };
        if query.is_empty() {
            return;
        }
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.begin_sync_scan();
        }
        let text = self.tab_text(tab_id, cx);
        let fresh = find::find_all(&text, &query, options);
        if fresh.total == 0 {
            if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
                find.matches = fresh;
                find.current = None;
                find.dirty = false;
                find.searching = false;
                find.anchor_override = None;
            }
            cx.notify();
            return;
        }
        let current = old_range
            .and_then(|old| {
                fresh
                    .ranges
                    .iter()
                    .position(|range| *range == old)
                    .or_else(|| find::first_at_or_after(&fresh.ranges, old.start))
            })
            .or_else(|| {
                let anchor = self
                    .tab(tab_id)
                    .map(|tab| tab.editor.read(cx).selected_range().start)
                    .unwrap_or(0);
                find::nearest_index(&fresh.ranges, anchor, true)
            });
        let count = fresh.total;
        if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
            find.matches = fresh;
            find.current = current;
            find.dirty = false;
            find.searching = false;
            find.anchor_override = None;
        }
        self.open_dialog(
            Dialog::ReplaceAll {
                tab: tab_id,
                query,
                replacement,
                options,
                count,
            },
            window,
            cx,
        );
    }

    /// Cancel/Escape on the Replace All confirmation: closes the dialog, keeps
    /// the panel open and returns focus to its replacement (or query) field.
    fn cancel_replace_all_dialog(
        &mut self,
        tab_id: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(&self.dialog, Some(Dialog::ReplaceAll { tab, .. }) if *tab == tab_id) {
            return;
        }
        self.dialog = None;
        self.open_menu = None;
        let replace_mode = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| find.replace_mode);
        if self.tab(tab_id).and_then(|tab| tab.find.as_ref()).is_some() {
            let field = if replace_mode {
                FindField::Replace
            } else {
                FindField::Query
            };
            self.focus_find_field(tab_id, field, window, cx);
        } else {
            self.refocus_editor(window, cx);
        }
        cx.notify();
    }

    /// Confirms Replace All: recomputes the replacement plan on the current
    /// text, applies it in one engine call (one undo step), restores the
    /// selection and scroll position best-effort, and returns focus to the
    /// panel's replacement field. Only the dialog's tab is touched.
    ///
    /// The plan scan is synchronous on the UI thread; it bumps the generation
    /// and clears `searching` before scanning so pending timers/background
    /// searches are invalidated. Large documents still build the replacement
    /// plan synchronously here (documented M4 limitation; no background
    /// replace).
    fn replace_all_confirm(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::ReplaceAll {
            tab,
            query,
            replacement,
            options,
            ..
        }) = self.dialog.clone()
        else {
            return;
        };
        if tab != tab_id {
            return;
        }
        if self.active != tab_id || self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            // Only the active tab may be changed; an unexpected tab switch
            // simply closes the dialog without touching any document.
            self.dialog = None;
            self.open_menu = None;
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        }
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.begin_sync_scan();
        }
        let text = self.tab_text(tab_id, cx);
        let (new_text, count) = find::replace_all_plan(&text, &query, &replacement, options);
        if count == 0 {
            if let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) {
                find.dirty = true;
            }
            self.cancel_replace_all_dialog(tab_id, window, cx);
            if self
                .tab(tab_id)
                .and_then(|tab| tab.find.as_ref())
                .is_some_and(|find| find.open && !find.query_text.is_empty())
            {
                self.schedule_find_recompute(tab_id, window, cx);
            }
            return;
        }
        let Some(editor) = self.tab(tab_id).map(|tab| tab.editor.clone()) else {
            return;
        };
        let (saved_range, saved_reversed, saved_scroll) = {
            let state = editor.read(cx);
            let (range, reversed) = state
                .selections()
                .into_iter()
                .next()
                .unwrap_or((0..0, false));
            (range, reversed, state.scroll_y_f64())
        };
        let clamped = find::clamp_range_to_text(&new_text, saved_range);
        let reversed = saved_reversed && clamped.start < clamped.end;
        self.dialog = None;
        self.open_menu = None;
        {
            let Some(find) = self.tab_mut(tab_id).and_then(|tab| tab.find.as_mut()) else {
                return;
            };
            find.begin_sync_scan();
            find.matches = FindResult::default();
            find.current = None;
            find.dirty = true;
            find.searching = false;
            find.anchor_override = None;
        }
        // `replace_all` is one atomic engine edit and emits Change; the
        // subscription invalidates the find state again, schedules recovery
        // and schedules a fresh find pass. While the panel is open the restored
        // selection start (clamped.start) anchors the follow-up current match.
        editor.update(cx, |state, cx| {
            state.replace_all(new_text, window, cx);
            state.set_selected_range_with_direction(clamped, reversed, cx);
            state.set_scroll_y_f64(saved_scroll, cx);
        });
        let replace_mode = self
            .tab(tab_id)
            .and_then(|tab| tab.find.as_ref())
            .is_some_and(|find| find.replace_mode);
        let field = if replace_mode {
            FindField::Replace
        } else {
            FindField::Query
        };
        self.focus_find_field(tab_id, field, window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ editor font dialog

    /// Opens the modal Editor Font dialog, seeded from the current effective
    /// editor typography and the installed font families.
    fn open_font_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() || self.picker_busy {
            return;
        }
        let installed = cx.text_system().all_font_names();
        let follow_family = theme::resolve_fonts(cx, Some(&self.appearance.font), None)
            .editor
            .to_string();
        let follow_px = fonts::editor_px(None, self.appearance.text_percent);
        let effective_family = self.fonts.editor.to_string();
        let effective_px =
            fonts::editor_px(self.settings.editor_font_size, self.appearance.text_percent);
        let size = fonts::dialog_size_from_px(effective_px);
        let rows = fonts::build_font_rows(&installed, fonts::MONO_FALLBACKS, "");
        let selected_row = fonts::row_for_family(&rows, &effective_family);
        let custom =
            self.settings.editor_font.is_some() || self.settings.editor_font_size.is_some();
        // Keep Enter's existing "apply the dialog" behavior on open: do not
        // start with the filter field focused. Custom mode starts on the font
        // list when it has rows, otherwise on Cancel.
        let focus = if custom && fonts::first_font_row(&rows).is_some() {
            FontControl::FontList
        } else {
            FontControl::Cancel
        };
        let placeholder = i18n::text(self.language, Key::EditorFontSearch);
        let filter_input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscription = cx.subscribe_in(
            &filter_input,
            window,
            |this, state, event: &InputEvent, window, cx| {
                this.on_font_filter_event(state, event, window, cx);
            },
        );
        let mut font_dialog = FontDialogState {
            custom,
            family: effective_family,
            size,
            custom_edited: false,
            filter: String::new(),
            rows,
            selected_row,
            scroll_start: 0,
            filter_input,
            follow_family,
            follow_px,
            installed,
            focus,
            _subscription: subscription,
        };
        font_dialog.sync_window();
        self.font_dialog = Some(font_dialog);
        self.open_dialog(Dialog::EditorFont, window, cx);
    }

    /// Rebuilds the font list when the search field changes. Enter while the
    /// search field is focused picks the first visible result instead of
    /// applying the dialog.
    fn on_font_filter_event(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::EditorFont)) {
            return;
        }
        match event {
            InputEvent::Change => {
                let Some(dialog) = self.font_dialog.as_mut() else {
                    return;
                };
                dialog.filter = state.read(cx).value().to_string();
                let filter = dialog.filter.clone();
                dialog.rows =
                    fonts::build_font_rows(&dialog.installed, fonts::MONO_FALLBACKS, &filter);
                // Mere filtering never auto-selects a different family: the
                // highlight stays on the chosen family only while it remains
                // visible, otherwise it clears until Enter/click/arrows pick.
                dialog.selected_row = fonts::row_for_family(&dialog.rows, &dialog.family);
                dialog.sync_window();
                // Filtering can empty the list and disable FontList; keep
                // virtual focus on a control enabled in the current mode.
                let has_font_rows = fonts::first_font_row(&dialog.rows).is_some();
                let apply_enabled =
                    !dialog.custom || fonts::normalize_override_family(&dialog.family).is_some();
                dialog.focus = font_focus_clamped(
                    dialog.focus,
                    dialog.custom,
                    has_font_rows,
                    dialog.size,
                    apply_enabled,
                );
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                self.select_first_font_row(cx);
            }
            InputEvent::Focus => {
                // Clicking into the search field moves virtual focus there so
                // Tab continues from the field and the ring follows real focus.
                if let Some(dialog) = self.font_dialog.as_mut()
                    && dialog.custom
                {
                    dialog.focus = FontControl::Filter;
                    cx.notify();
                }
            }
            InputEvent::Blur => {}
        }
    }

    /// Chooses the first selectable font row in the current list (if any).
    fn select_first_font_row(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.font_dialog.as_mut() else {
            return;
        };
        let Some(index) = fonts::first_font_row(&dialog.rows) else {
            return;
        };
        let Some(name) = font_row_name(dialog.rows.get(index)) else {
            return;
        };
        dialog.family = name;
        dialog.selected_row = Some(index);
        dialog.custom_edited = true;
        dialog.sync_window();
        cx.notify();
    }

    /// Chooses a font row from a click or keyboard selection.
    fn select_font_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.font_dialog.as_mut() else {
            return;
        };
        let Some(name) = font_row_name(dialog.rows.get(index)) else {
            return;
        };
        dialog.family = name;
        dialog.selected_row = Some(index);
        dialog.custom_edited = true;
        dialog.focus = FontControl::FontList;
        dialog.sync_window();
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    /// Selects the Follow RustyFiles or Custom mode row. Until the user edits
    /// the custom typography, entering Custom reseeds it from the current
    /// follow values so a live look change is never shown stale.
    fn select_font_mode(&mut self, custom: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(focus) = self.update_font_mode(custom) else {
            return;
        };
        self.focus_font_control(focus, window, cx);
        cx.notify();
    }

    /// Updates the font dialog mode and returns the virtual focus to apply
    /// after the mode change (custom-only controls are cleared when leaving
    /// Custom mode).
    fn update_font_mode(&mut self, custom: bool) -> Option<FontControl> {
        let dialog = self.font_dialog.as_mut()?;
        if dialog.custom != custom {
            dialog.custom = custom;
            if custom && !dialog.custom_edited {
                let (family, size) = fonts::dialog_seed(
                    false,
                    &dialog.follow_family,
                    dialog.follow_px,
                    &dialog.family,
                    dialog.size,
                );
                dialog.family = family;
                dialog.size = size;
                dialog.rows = fonts::build_font_rows(
                    &dialog.installed,
                    fonts::MONO_FALLBACKS,
                    &dialog.filter,
                );
                dialog.selected_row = fonts::row_for_family(&dialog.rows, &dialog.family);
            }
            dialog.sync_window();
        }
        let has_font_rows = fonts::first_font_row(&dialog.rows).is_some();
        let apply_enabled =
            !dialog.custom || fonts::normalize_override_family(&dialog.family).is_some();
        dialog.focus = font_focus_clamped(
            dialog.focus,
            dialog.custom,
            has_font_rows,
            dialog.size,
            apply_enabled,
        );
        Some(dialog.focus)
    }

    /// Applies virtual focus in the Editor Font dialog: Filter focuses the
    /// search field, every other control keeps real focus on the dialog card.
    fn focus_font_control(
        &mut self,
        control: FontControl,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if control == FontControl::Filter
            && let Some(input) = self
                .font_dialog
                .as_ref()
                .filter(|dialog| dialog.custom)
                .map(|dialog| dialog.filter_input.clone())
        {
            input.update(cx, |state, cx| state.focus(window, cx));
            return;
        }
        window.focus(&self.dialog_focus, cx);
    }

    /// Moves the font dialog's virtual focus forward or backward via
    /// Tab/Shift+Tab, skipping disabled controls.
    fn font_focus_move(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::EditorFont)) {
            return;
        }
        let Some((custom, has_font_rows, size, apply_enabled, current)) =
            self.font_dialog.as_ref().map(|dialog| {
                (
                    dialog.custom,
                    fonts::first_font_row(&dialog.rows).is_some(),
                    dialog.size,
                    !dialog.custom || fonts::normalize_override_family(&dialog.family).is_some(),
                    dialog.focus,
                )
            })
        else {
            return;
        };
        let next = font_focus_step(current, forward, custom, has_font_rows, size, apply_enabled);
        if let Some(dialog) = self.font_dialog.as_mut() {
            dialog.focus = next;
        }
        self.focus_font_control(next, window, cx);
        cx.notify();
    }

    /// Space key-up on the font dialog card when the card (not the filter
    /// field) holds real focus: activates the virtually focused control. The
    /// key-up trigger keeps the Space character message out of the editor after
    /// an action such as Cancel/Apply returns focus there. The filter field
    /// keeps typing spaces because it owns real focus while active.
    fn activate_font_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::EditorFont)) {
            return;
        }
        let Some((control, enabled)) = self.font_dialog.as_ref().map(|dialog| {
            let has_font_rows = fonts::first_font_row(&dialog.rows).is_some();
            let apply_enabled =
                !dialog.custom || fonts::normalize_override_family(&dialog.family).is_some();
            (
                dialog.focus,
                font_control_enabled(
                    dialog.focus,
                    dialog.custom,
                    has_font_rows,
                    dialog.size,
                    apply_enabled,
                ),
            )
        }) else {
            return;
        };
        if !enabled {
            return;
        }
        match control {
            FontControl::Filter | FontControl::FontList => {
                self.focus_font_control(control, window, cx);
            }
            FontControl::SizeMinus => self.step_font_size(false, window, cx),
            FontControl::SizePlus => self.step_font_size(true, window, cx),
            FontControl::Cancel => self.cancel_dialog(window, cx),
            FontControl::Apply => self.apply_font_dialog(window, cx),
        }
    }

    /// Moves the custom font size one step within the dialog range.
    fn step_font_size(&mut self, increment: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.font_dialog.as_mut() else {
            return;
        };
        let next = if increment {
            dialog.size.saturating_add(1).min(fonts::DIALOG_MAX_SIZE)
        } else {
            dialog.size.saturating_sub(1).max(fonts::DIALOG_MIN_SIZE)
        };
        dialog.size = next;
        dialog.custom_edited = true;
        dialog.focus = if increment {
            FontControl::SizePlus
        } else {
            FontControl::SizeMinus
        };
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    /// Up/Down navigation inside the Editor Font dialog's custom font list.
    /// Only applies while the list itself has virtual focus.
    fn move_font_dialog_selection(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(dialog) = self.font_dialog.as_mut() else {
            return;
        };
        if !dialog.custom || dialog.focus != FontControl::FontList {
            return;
        }
        let Some(index) = fonts::next_font_row_selection(&dialog.rows, dialog.selected_row, down)
        else {
            return;
        };
        let Some(name) = font_row_name(dialog.rows.get(index)) else {
            return;
        };
        dialog.family = name;
        dialog.selected_row = Some(index);
        dialog.custom_edited = true;
        dialog.sync_window();
        cx.notify();
    }

    /// Applies the Editor Font dialog: saves the chosen override (or clears
    /// both overrides for Follow RustyFiles), refreshes the live typography and
    /// closes the dialog with focus back in the editor.
    fn apply_font_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.font_dialog.as_ref() else {
            self.close_dialog(window, cx);
            return;
        };
        let (editor_font, editor_font_size) =
            fonts::apply_choice(dialog.custom, &dialog.family, dialog.size);
        if dialog.custom && (editor_font.is_none() || editor_font_size.is_none()) {
            // Invalid custom values cannot be applied; keep the dialog open.
            return;
        }
        self.settings.editor_font = editor_font;
        self.settings.editor_font_size = editor_font_size;
        self.settings.save();
        self.recompute_appearance(window, cx);
        self.close_dialog(window, cx);
    }

    // ------------------------------------------------------------ basic helpers

    fn can_use_document_actions(&self) -> bool {
        self.dialog.is_none() && !self.picker_busy
    }

    fn refocus_editor(&self, window: &mut Window, cx: &mut App) {
        match self.tab(self.active) {
            // A loading placeholder renders no editor; keep keyboard focus on
            // the root so edit actions cannot reach the hidden engine.
            Some(tab) if tab.load.is_some() => {
                window.focus(&self.root_focus, cx);
            }
            Some(tab) => {
                tab.editor.update(cx, |state, cx| state.focus(window, cx));
            }
            None => {}
        }
    }

    fn sync_window_title(&mut self, window: &mut Window) {
        let modified = self.active_tab().is_some_and(|tab| tab.modified);
        let title = format!(
            "{}{} - {APP_NAME}",
            if modified { "*" } else { "" },
            self.active_display_name()
        );
        if title != self.last_window_title {
            window.set_window_title(&title);
            self.last_window_title = title;
        }
    }

    fn open_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(dialog, Dialog::EditorFont) {
            self.font_dialog = None;
        }
        self.open_menu = None;
        self.menu_highlight = None;
        self.dialog = Some(dialog);
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.dialog.take() {
            if matches!(dialog, Dialog::EditorFont) {
                // Drops the search field entity and its subscription.
                self.font_dialog = None;
            }
            if matches!(dialog, Dialog::StartupOpenError { .. }) {
                self.finish_window_close(window);
                return;
            }
            if matches!(dialog, Dialog::Recovered { .. }) {
                // "Not Now" / Escape keeps the snapshot and hides any error.
                self.recovery_offered_error = None;
            }
            if matches!(
                dialog,
                Dialog::RecoveryManager | Dialog::RecoveryDeleteConfirm { .. }
            ) {
                self.recovery_manager = None;
            }
            // Any dialog dismissed without completing a window-close plan
            // aborts that plan: drop the captured close snapshot and let the
            // live state reschedule a normal session save.
            self.abort_close_plan(cx);
            self.refocus_editor(window, cx);
            cx.notify();
            // A dialog that was open while a background load finished pauses
            // the open queue; resume it once the dialog is gone.
            self.continue_open_queue_after_load(window, cx);
            // Dismissing an open-error dialog lets any queued drop notice show
            // next. StartupOpenError returned above, so it never shows notices.
            self.flush_pending_notice(window, cx);
        }
    }

    fn cancel_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dialog(window, cx);
    }

    /// Opens a modal message dialog whose text is rendered from structured
    /// content in the current interface language.
    fn show_notice(&mut self, content: NoticeContent, window: &mut Window, cx: &mut Context<Self>) {
        self.open_dialog(Dialog::Message { content }, window, cx);
    }

    // ------------------------------------------------------------ recent files and drop

    /// Recomputes the cached File-menu recent rows, checking existence once per
    /// entry. Called when the File menu opens and whenever the list changes.
    fn refresh_recent_menu(&mut self) {
        self.recent_menu = Some(recent::menu_entries(
            &self.recent.paths,
            recent::RECENT_MENU_LIMIT,
            |path| path.is_file(),
        ));
    }

    /// Adds `path` to the persistent recent-files list (merge-on-write) or to
    /// the in-memory list when no config directory is available. Persistence
    /// is best effort; a write failure is ignored.
    fn record_recent(&mut self, path: &Path) {
        match Settings::recent_path() {
            Some(recent_path) => {
                self.recent.add(path, &recent_path);
            }
            None => {
                if let Some(updated) = recent::normalized_add(&self.recent.paths, path) {
                    self.recent.paths = updated;
                }
            }
        }
        self.refresh_recent_menu();
    }

    /// Clears the recent list immediately (no confirmation), writes the empty
    /// list atomically, closes the menu and returns focus to the editor. The
    /// write is best effort: the in-memory list is cleared even if the write
    /// fails, so `recent.json` may lag until the next successful write.
    fn clear_recent_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match Settings::recent_path() {
            Some(path) => {
                let _ = self.recent.clear(&path);
            }
            None => self.recent.paths.clear(),
        }
        self.refresh_recent_menu();
        self.open_menu = None;
        self.refocus_editor(window, cx);
        cx.notify();
    }

    /// Queues a structured notice dialog to show after the current open batch
    /// and any earlier dialog have finished.
    fn queue_notice(&mut self, content: NoticeContent) {
        self.pending_notices.push(content);
    }

    /// Shows the next queued notice when no modal dialog, picker, open batch,
    /// load or close is active. A StartupOpenError dialog closes the window
    /// without ever reaching this path.
    fn flush_pending_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing
            || self.dialog.is_some()
            || self.picker_busy
            || self.open_batch.is_some()
            || !self.open_queue.is_empty()
            || self.any_load_in_flight()
        {
            return;
        }
        if self.pending_notices.is_empty() {
            return;
        }
        let content = self.pending_notices.remove(0);
        self.open_dialog(Dialog::Message { content }, window, cx);
    }

    /// Whether a drag-and-drop can be accepted right now: no modal dialog,
    /// native picker, active open batch, background load or window close.
    fn can_accept_drop(&self) -> bool {
        self.can_use_document_actions()
            && self.open_batch.is_none()
            && self.open_queue.is_empty()
            && !self.any_load_in_flight()
            && !self.closing
    }

    /// Handles files and folders dropped onto the window. Files open through
    /// the normal open queue as tabs (never replacing unsaved documents);
    /// folders and files beyond the per-drop limit are skipped with localized
    /// notice dialogs. Drops are ignored while a dialog, picker or open batch
    /// is busy. Drop-only: no hover overlay is rendered.
    fn handle_dropped_paths(
        &mut self,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_accept_drop() {
            return;
        }
        // Documented limitations: each dropped path is stat-discriminated
        // individually without pre-truncating very large platform drop lists,
        // and recent-list writes happen per opened file rather than being
        // batched across the drop.
        let classified = workspace::classify_dropped_paths(paths, workspace::MAX_DROP_FILES);
        // Total distinct file paths actually dropped, including the excess
        // beyond the cap, for the "too many files" notice.
        let total_files = classified.files.len() + classified.excess;
        if classified.folders > 0 {
            self.queue_notice(NoticeContent::DropFolders {
                count: classified.folders,
            });
        }
        if classified.excess > 0 {
            self.queue_notice(NoticeContent::DropTooMany {
                total_files,
                max: workspace::MAX_DROP_FILES,
            });
        }
        if classified.files.is_empty() {
            // Only folders (or empty paths) were dropped: show the notice
            // immediately without creating any tab.
            self.flush_pending_notice(window, cx);
        } else {
            self.open_paths(&classified.files, false, window, cx);
        }
    }

    // ------------------------------------------------------------ file pickers

    fn begin_open_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker_busy || self.dialog.is_some() {
            return;
        }
        self.open_menu = None;
        self.picker_busy = true;
        let start_dir = self
            .tab(self.active)
            .and_then(|tab| tab.document.path.as_ref())
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .or_else(file_dialog::default_start_dir);
        let owner = file_dialog::owner_of(window);
        let title = i18n::text(self.language, Key::DialogOpenTitle).to_string();
        let text_filter = i18n::text(self.language, Key::FilterTextFiles).to_string();
        let all_files = i18n::text(self.language, Key::FilterAllFiles).to_string();
        let task = cx.background_spawn(async move {
            file_dialog::pick_open_file(owner, start_dir, &title, &text_filter, &all_files)
        });
        cx.spawn_in(window, async move |this, cx| {
            let picked = task.await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.picker_busy = false;
                    match picked {
                        Ok(Some(path)) => this.open_paths(&[path], false, window, cx),
                        Ok(None) => {
                            this.refocus_editor(window, cx);
                            cx.notify();
                        }
                        Err(_) => this.show_file_dialog_error(window, cx),
                    }
                    // A background load may have finished while the picker
                    // was open; resume its queue if nothing else pauses it.
                    this.continue_open_queue_after_load(window, cx);
                });
            });
        })
        .detach();
        cx.notify();
    }

    fn show_file_dialog_error(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_notice(NoticeContent::FileDialogError, window, cx);
    }

    fn begin_save_as(
        &mut self,
        tab_id: TabId,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker_busy || self.tab(tab_id).is_none_or(|tab| tab.load.is_some()) {
            return;
        }
        let untitled_name = format!("{}.txt", i18n::text(self.language, Key::Untitled));
        let (suggested_name, start_dir) =
            match self.tab(tab_id).and_then(|tab| tab.document.path.as_ref()) {
                Some(path) => {
                    let name = path.file_name().map_or_else(
                        || untitled_name.clone(),
                        |name| name.to_string_lossy().into_owned(),
                    );
                    (name, path.parent().map(Path::to_path_buf))
                }
                None => (untitled_name, file_dialog::default_start_dir()),
            };
        self.open_menu = None;
        self.dialog = None;
        self.picker_busy = true;

        let owner = file_dialog::owner_of(window);
        let title = i18n::text(self.language, Key::DialogSaveAsTitle).to_string();
        let all_files = i18n::text(self.language, Key::FilterAllFiles).to_string();
        let task = cx.background_spawn(async move {
            file_dialog::pick_save_file(owner, &suggested_name, start_dir, &title, &all_files)
        });
        cx.spawn_in(window, async move |this, cx| {
            let picked = task.await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.picker_busy = false;
                    match picked {
                        Ok(Some(path)) => {
                            this.save_to_chosen_path(tab_id, path, request, window, cx)
                        }
                        Ok(None) => {
                            // Cancelling Save As aborts a pending close plan.
                            this.abort_close_plan(cx);
                            this.refocus_editor(window, cx);
                            cx.notify();
                        }
                        Err(_) => {
                            this.abort_close_plan(cx);
                            this.show_file_dialog_error(window, cx);
                        }
                    }
                    // A background load may have finished while the picker
                    // was open; resume its queue if nothing else pauses it.
                    this.continue_open_queue_after_load(window, cx);
                });
            });
        })
        .detach();
        cx.notify();
    }

    // ------------------------------------------------------------ saving

    fn request_save(
        &mut self,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker_busy {
            return;
        }
        self.save_tab(
            self.active,
            SaveRequest {
                encoding_override: None,
                continuation,
            },
            window,
            cx,
        );
    }

    fn save_tab(
        &mut self,
        tab_id: TabId,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker_busy {
            return;
        }
        let Some((has_target, loading)) = self.tab(tab_id).map(|tab| {
            (
                tab.document.path.is_some() && tab.document.disk.is_some(),
                tab.load.is_some(),
            )
        }) else {
            return;
        };
        if loading {
            // A file still loading has no document to save yet.
            return;
        }
        if has_target {
            self.save_current_path(tab_id, request, window, cx);
        } else {
            self.begin_save_as(tab_id, request, window, cx);
        }
    }

    fn save_current_path(
        &mut self,
        tab_id: TabId,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((path, fingerprint)) = self
            .tab(tab_id)
            .and_then(|tab| Some((tab.document.path.clone()?, tab.document.disk.clone()?)))
        else {
            self.begin_save_as(tab_id, request, window, cx);
            return;
        };
        self.write_path(
            tab_id,
            path,
            SaveExpectation::Match(&fingerprint),
            request,
            window,
            cx,
        );
    }

    fn save_to_chosen_path(
        &mut self,
        tab_id: TabId,
        path: PathBuf,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab(tab_id).is_none() {
            return;
        }
        let absolute = std::path::absolute(&path).unwrap_or(path);
        if self.same_as_current_path(tab_id, &absolute)
            && self
                .tab(tab_id)
                .is_some_and(|tab| tab.document.disk.is_some())
        {
            // Saving over the file this document came from still goes through
            // the external-change check.
            self.save_current_path(tab_id, request, window, cx);
            return;
        }

        // The system Save As dialog already asked before choosing an existing
        // file. A brand-new path is protected against files appearing later.
        let expectation = if absolute.exists() {
            SaveExpectation::ConfirmedOverwrite
        } else {
            SaveExpectation::Absent
        };
        self.write_path(tab_id, absolute, expectation, request, window, cx);
    }

    fn same_as_current_path(&self, tab_id: TabId, candidate: &Path) -> bool {
        self.tab(tab_id)
            .and_then(|tab| tab.document.path.as_deref())
            .is_some_and(|current| same_file_path(current, candidate))
    }

    /// Whether `path` is the exact stored path of the tab's document. A
    /// retargeted link for any other path came from a Save As destination, so
    /// reloading it would replace the document.
    fn is_open_document_path(&self, tab_id: TabId, path: &Path) -> bool {
        self.tab(tab_id)
            .and_then(|tab| tab.document.path.as_deref())
            == Some(path)
    }

    fn write_path(
        &mut self,
        tab_id: TabId,
        path: PathBuf,
        expectation: SaveExpectation<'_>,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (current_encoding, line_ending, previous_path) = match self.tab(tab_id) {
            Some(tab) => (
                tab.document.encoding,
                tab.document.line_ending,
                tab.document.path.clone(),
            ),
            None => return,
        };
        let encoding = request.encoding_override.unwrap_or(current_encoding);
        let text = self.tab_text(tab_id, cx);
        let large_doc = is_large_doc_len(text.len());
        let saved_text = if large_doc {
            // Large documents do not keep a second saved copy; modified state
            // is tracked without exact comparison while `large_doc` is set.
            String::new()
        } else {
            normalize_newlines(&text).into_owned()
        };
        // The long-line wrap guard is re-evaluated on save because edits may
        // have created or removed a very long line since the last load.
        let wrap_forced_off = has_very_long_line(&text);
        match write_text_file(&path, &text, line_ending, encoding, expectation) {
            Ok(fingerprint) => {
                // Record a newly chosen Save As destination (or the first save
                // of an untitled document) in the recent list. A plain Save to
                // the same path does not touch recent.json.
                let path_changed = previous_path
                    .as_deref()
                    .is_none_or(|previous| !same_file_path(previous, &path));
                let recent_target = path_changed.then(|| path.clone());
                // The new encoding is recorded only after the bytes reached
                // disk; a failed conversion keeps the previous encoding.
                if let Some(tab) = self.tab_mut(tab_id) {
                    tab.document
                        .mark_saved(path, saved_text, encoding, fingerprint);
                    tab.modified = false;
                    tab.large_doc = large_doc;
                    tab.wrap_forced_off = wrap_forced_off;
                }
                self.sync_tab_soft_wrap(tab_id, window, cx);
                self.dialog = None;
                self.open_menu = None;
                self.clear_recovery_sync(tab_id);
                if let Some(recent_target) = recent_target {
                    self.record_recent(&recent_target);
                }
                if self.active == tab_id {
                    self.sync_window_title(window);
                }
                self.ensure_active_tab_visible(window);
                self.schedule_session_save(cx);
                self.run_pending_after_save(tab_id, request.continuation, window, cx);
            }
            Err(error) => self.handle_save_error(tab_id, path, error, request, window, cx),
        }
    }

    /// Continues whatever requested the save after the bytes were written.
    fn run_pending_after_save(
        &mut self,
        tab_id: TabId,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match continuation {
            Some(PendingAction::CloseStep(step)) if step.tab == tab_id => {
                self.remove_tab_with_cleanup(tab_id);
                self.advance_close_plan(step.remaining, step.close_window, window, cx);
            }
            Some(PendingAction::ReopenEncoding { tab }) if tab == tab_id => {
                self.begin_encoding_chooser(tab, EncodingMode::Reopen, window, cx);
            }
            Some(PendingAction::CloseStep(_))
            | Some(PendingAction::ReopenEncoding { .. })
            | None => {
                self.sync_window_title(window);
                self.refocus_editor(window, cx);
                cx.notify();
                self.continue_open_queue_after_load(window, cx);
            }
        }
    }

    fn handle_save_error(
        &mut self,
        tab_id: TabId,
        path: PathBuf,
        error: SaveError,
        request: SaveRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Unrepresentable text is refused before any disk access; show the
        // dedicated dialog (OK / Save as UTF-8) instead of a generic error.
        let error = match error {
            SaveError::Unrepresentable {
                encoding,
                count,
                samples,
                ..
            } => {
                self.open_dialog(
                    Dialog::Unrepresentable {
                        tab: tab_id,
                        encoding,
                        count,
                        samples,
                    },
                    window,
                    cx,
                );
                return;
            }
            other => other,
        };
        if let Some(kind) = error.conflict_kind() {
            if kind == ConflictKind::Retargeted && !self.is_open_document_path(tab_id, &path) {
                // The chosen Save As link changed while saving. Reloading it
                // would load that link's target into this document and discard
                // edits, so only report the error.
                let name = error_file_label(&path);
                self.show_notice(NoticeContent::SaveAsRetargeted { name }, window, cx);
                return;
            }
            self.open_dialog(
                Dialog::Conflict {
                    tab: tab_id,
                    path,
                    kind,
                    continuation: request.continuation,
                    encoding_override: request.encoding_override,
                },
                window,
                cx,
            );
        } else {
            self.show_notice(NoticeContent::SaveError(error), window, cx);
        }
    }

    /// Replaces an existing tab's document from a fresh load (reload or
    /// reopen with encoding). Resets modification, updates the large-document
    /// and long-line flags, clears recovery and applies the effective word
    /// wrap. Callers handle activation, title and focus.
    fn install_loaded_file_into_existing_tab(
        &mut self,
        tab_id: TabId,
        absolute: PathBuf,
        loaded: LoadedFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab(tab_id).is_none() {
            return;
        }
        let (document, text) = Self::document_from_loaded(absolute, loaded);
        self.clear_recovery_sync(tab_id);
        self.apply_loaded_to_tab(tab_id, document, &text, window, cx);
    }

    fn reload_tab_from_disk(
        &mut self,
        tab_id: TabId,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ReadFileError> {
        if self.tab(tab_id).is_none() {
            return Ok(());
        }
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let loaded = read_text_file(&absolute)?;
        self.install_loaded_file_into_existing_tab(tab_id, absolute, loaded, window, cx);
        if self.active == tab_id {
            self.sync_window_title(window);
        }
        Ok(())
    }

    fn conflict_overwrite(
        &mut self,
        tab_id: TabId,
        path: PathBuf,
        encoding_override: Option<TextEncoding>,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(&self.dialog, Some(Dialog::Conflict { tab, .. }) if *tab == tab_id) {
            return;
        }
        self.dialog = None;
        if self.tab(tab_id).is_none() {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        }
        self.write_path(
            tab_id,
            path,
            SaveExpectation::ConfirmedOverwrite,
            SaveRequest {
                encoding_override,
                continuation,
            },
            window,
            cx,
        );
    }

    fn conflict_reload(
        &mut self,
        tab_id: TabId,
        path: PathBuf,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(&self.dialog, Some(Dialog::Conflict { tab, .. }) if *tab == tab_id) {
            return;
        }
        self.dialog = None;
        match self.reload_tab_from_disk(tab_id, &path, window, cx) {
            Ok(()) => match continuation {
                Some(PendingAction::CloseStep(step)) if step.tab == tab_id => {
                    self.remove_tab_with_cleanup(tab_id);
                    self.advance_close_plan(step.remaining, step.close_window, window, cx);
                }
                Some(PendingAction::ReopenEncoding { tab }) if tab == tab_id => {
                    self.ensure_active_tab_visible(window);
                    self.sync_window_title(window);
                    self.begin_encoding_chooser(tab, EncodingMode::Reopen, window, cx);
                }
                _ => {
                    self.ensure_active_tab_visible(window);
                    self.sync_window_title(window);
                    self.refocus_editor(window, cx);
                    cx.notify();
                    self.continue_open_queue_after_load(window, cx);
                }
            },
            Err(ReadFileError::EncodingChoice { .. }) => {
                // The changed file is no longer plain UTF-8 or UTF-16 with a
                // BOM. Abort the save/reload continuation safely: the tab and
                // its edited content (and recovery snapshot) stay untouched,
                // and the chooser lets the user pick an encoding. Confirming
                // reloads through `reload_tab_with_encoding`; cancelling keeps
                // the current content.
                self.ensure_active_tab_visible(window);
                self.sync_window_title(window);
                self.begin_encoding_chooser(tab_id, EncodingMode::Reopen, window, cx);
            }
            Err(error) => {
                self.show_notice(NoticeContent::ReloadError(error), window, cx);
            }
        }
    }

    // ------------------------------------------------------------ encodings

    /// Opens the encoding chooser for `tab` in `mode`, starting at the tab's
    /// current encoding (or UTF-8 for saving when the current encoding is not
    /// offered as a save choice).
    fn begin_encoding_chooser(
        &mut self,
        tab: TabId,
        mode: EncodingMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self
            .tab(tab)
            .filter(|candidate| candidate.load.is_none())
            .map(|candidate| candidate.document.encoding)
        else {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        };
        let selected = match mode {
            EncodingMode::Save => save_mode_initial(current),
            EncodingMode::Reopen => {
                if TextEncoding::REOPEN_CHOICES.contains(&current) {
                    current
                } else {
                    TextEncoding::REOPEN_CHOICES[0]
                }
            }
        };
        self.open_dialog(
            Dialog::EncodingChooser {
                tab,
                mode,
                selected,
            },
            window,
            cx,
        );
    }

    fn select_chooser_encoding(&mut self, encoding: TextEncoding, cx: &mut Context<Self>) {
        if let Some(Dialog::EncodingChooser { selected, .. }) = self.dialog.as_mut() {
            *selected = encoding;
            cx.notify();
        }
    }

    fn encoding_chooser_confirm(
        &mut self,
        tab: TabId,
        mode: EncodingMode,
        selected: TextEncoding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match mode {
            EncodingMode::Reopen => {
                self.dialog = None;
                self.open_menu = None;
                self.reload_tab_with_encoding(tab, selected, window, cx);
                self.continue_open_queue_after_load(window, cx);
            }
            EncodingMode::Save => {
                let Some(current) = self.tab(tab).map(|candidate| candidate.document.encoding)
                else {
                    self.close_dialog(window, cx);
                    return;
                };
                if selected == current {
                    self.dialog = None;
                    self.open_menu = None;
                    self.save_tab(tab, SaveRequest::default(), window, cx);
                } else {
                    self.open_dialog(
                        Dialog::ConvertConfirm {
                            tab,
                            target: selected,
                            from_chooser: true,
                        },
                        window,
                        cx,
                    );
                }
            }
        }
    }

    fn convert_confirm_save(
        &mut self,
        tab: TabId,
        target: TextEncoding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(
            &self.dialog,
            Some(Dialog::ConvertConfirm {
                tab: current_tab,
                target: current_target,
                ..
            }) if *current_tab == tab && *current_target == target
        ) {
            return;
        }
        self.dialog = None;
        self.open_menu = None;
        self.save_tab(
            tab,
            SaveRequest {
                encoding_override: Some(target),
                continuation: None,
            },
            window,
            cx,
        );
    }

    fn convert_confirm_cancel(
        &mut self,
        tab: TabId,
        target: TextEncoding,
        from_chooser: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(
            &self.dialog,
            Some(Dialog::ConvertConfirm {
                tab: current_tab,
                target: current_target,
                ..
            }) if *current_tab == tab && *current_target == target
        ) {
            return;
        }
        if from_chooser {
            self.open_dialog(
                Dialog::EncodingChooser {
                    tab,
                    mode: EncodingMode::Save,
                    selected: target,
                },
                window,
                cx,
            );
        } else {
            self.close_dialog(window, cx);
        }
    }

    fn unrepresentable_save_as_utf8(
        &mut self,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tab(tab).is_none()
            || !matches!(
                self.dialog,
                Some(Dialog::Unrepresentable { tab: current, .. }) if current == tab
            )
        {
            return;
        }
        let Some(current) = self.tab(tab).map(|candidate| candidate.document.encoding) else {
            return;
        };
        match utf8_rescue_action(current) {
            Utf8Rescue::NormalSave => {
                // The document is already UTF-8; only the failed save attempt
                // had a different encoding override. Run the normal save flow.
                self.dialog = None;
                self.open_menu = None;
                self.save_tab(tab, SaveRequest::default(), window, cx);
            }
            Utf8Rescue::ConfirmConversion => {
                self.open_dialog(
                    Dialog::ConvertConfirm {
                        tab,
                        target: TextEncoding::Utf8,
                        from_chooser: false,
                    },
                    window,
                    cx,
                );
            }
        }
    }

    /// File -> Reopen with Encoding. A clean tab opens the chooser directly; a
    /// modified tab asks about unsaved changes first.
    fn request_reopen_with_encoding(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        self.open_menu = None;
        let tab = self.active;
        let Some((has_path, modified)) = self
            .tab(tab)
            .map(|candidate| (candidate.document.path.is_some(), candidate.modified))
        else {
            return;
        };
        if !has_path {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        }
        if modified {
            // Protect the text before the prompt is shown.
            let _ = self.flush_recovery_sync(tab, cx);
            self.open_dialog(
                Dialog::Unsaved {
                    next: UnsavedNext::ReopenEncoding { tab },
                },
                window,
                cx,
            );
        } else {
            self.begin_encoding_chooser(tab, EncodingMode::Reopen, window, cx);
        }
    }

    fn reload_tab_with_encoding(
        &mut self,
        tab_id: TabId,
        encoding: TextEncoding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.tab(tab_id).and_then(|tab| tab.document.path.clone()) else {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        };
        let absolute = std::path::absolute(&path).unwrap_or(path);
        match read_text_file_with_encoding(&absolute, encoding) {
            Ok(loaded) => {
                self.install_loaded_file_into_existing_tab(tab_id, absolute, loaded, window, cx);
                if self.active == tab_id {
                    self.sync_window_title(window);
                }
                self.ensure_active_tab_visible(window);
                self.refocus_editor(window, cx);
                cx.notify();
            }
            Err(error) => {
                self.show_notice(NoticeContent::ReadError(error), window, cx);
            }
        }
    }

    fn status_encoding_clicked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions()
            || self.active_tab().is_none_or(|tab| tab.load.is_some())
        {
            return;
        }
        let active = self.active;
        self.begin_encoding_chooser(active, EncodingMode::Save, window, cx);
    }

    // ------------------------------------------------------------ tab closing

    /// Removes the tab from the strip without touching its recovery state and
    /// chooses a valid neighbour when the removed tab was active. Returns the
    /// removed strip index.
    fn remove_tab_raw(&mut self, tab_id: TabId) -> Option<usize> {
        let index = self.tab_index(tab_id)?;
        // Removing a loading placeholder always cancels its background read;
        // the worker result is discarded when the completion task runs.
        if let Some(load) = self.tabs[index].load.take() {
            load.cancel.store(true, Ordering::Relaxed);
        }
        let was_active = self.active == tab_id;
        self.tabs.remove(index);
        self.tab_scroll_start = workspace::scroll_start_after_removal(self.tab_scroll_start, index);
        if was_active
            && !self.tabs.is_empty()
            && let Some(next_index) = workspace::next_active_after_close(index, self.tabs.len())
            && let Some(next_id) = self.tab_id_at(next_index)
        {
            self.active = next_id;
        }
        if self.tab(self.active).is_none()
            && let Some(first) = self.tabs.first()
        {
            self.active = first.id;
        }
        let max_start = self.tabs.len().saturating_sub(1);
        if self.tab_scroll_start > max_start {
            self.tab_scroll_start = max_start;
        }
        Some(index)
    }

    fn finish_close_tab(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab(tab_id).is_none() {
            return;
        }
        self.remove_tab_with_cleanup(tab_id);
        if self.tabs.is_empty() {
            // Closing the last tab directly (Ctrl+W) is not a window close
            // plan: drop any captured close snapshot so the process session
            // file is removed instead of resurrecting closed tabs.
            self.session_final = None;
            self.session_final_written = false;
            self.finish_window_close(window);
            return;
        }
        self.ensure_active_tab_visible(window);
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        self.schedule_session_save(cx);
        cx.notify();
    }

    /// Continues a close request after the current step's tab has been removed.
    /// Prompts for the next modified tab when one remains, otherwise finishes
    /// by closing the window (when requested or when no tabs remain) or by
    /// focusing the surviving tab.
    fn advance_close_plan(
        &mut self,
        mut remaining: Vec<TabId>,
        close_window: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        while let Some(next) = remaining.first().copied() {
            let rest = remaining[1..].to_vec();
            if self.tab(next).is_none() {
                remaining = rest;
                continue;
            }
            self.activate_tab(next, window, cx);
            // Protect every tab that is still awaiting a prompt, not only the
            // one the next dialog is about.
            let mut flush_ids = Vec::with_capacity(rest.len() + 1);
            flush_ids.push(next);
            flush_ids.extend(rest.iter().copied());
            self.flush_modified_tabs(&flush_ids, cx);
            self.open_dialog(
                Dialog::Unsaved {
                    next: UnsavedNext::Close(CloseStep {
                        tab: next,
                        remaining: rest,
                        close_window,
                    }),
                },
                window,
                cx,
            );
            return;
        }
        if close_window || self.tabs.is_empty() {
            if !close_window {
                // A tab-close sequence that emptied the strip is not a window
                // close plan; remove the process session instead of restoring
                // the closed tabs.
                self.session_final = None;
                self.session_final_written = false;
            }
            self.finish_window_close(window);
        } else {
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            self.refocus_editor(window, cx);
            self.schedule_session_save(cx);
            cx.notify();
            self.continue_open_queue_after_load(window, cx);
        }
    }

    fn finish_window_close(&mut self, window: &mut Window) {
        self.closing = true;
        self.cancel_all_loads();
        self.write_final_session();
        self.clear_all_recovery_sync();
        self.materials.shutdown();
        window.remove_window();
    }

    /// Closes one tab. A modified tab is prompted about first; a clean tab is
    /// removed immediately, closing the window when it was the last tab.
    fn close_tab(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        self.open_menu = None;
        let Some(modified) = self.tab(tab_id).map(|tab| tab.modified) else {
            return;
        };
        if modified {
            // Protect the text before the prompt is shown: RustyFiles or the
            // system may end the process while the dialog is open. Flush every
            // modified tab, not only the one being asked about.
            let modified_ids: Vec<TabId> = self
                .tabs
                .iter()
                .filter(|tab| tab.modified)
                .map(|tab| tab.id)
                .collect();
            self.flush_modified_tabs(&modified_ids, cx);
            self.activate_tab(tab_id, window, cx);
            self.open_dialog(
                Dialog::Unsaved {
                    next: UnsavedNext::Close(CloseStep {
                        tab: tab_id,
                        remaining: Vec::new(),
                        close_window: false,
                    }),
                },
                window,
                cx,
            );
        } else {
            self.finish_close_tab(tab_id, window, cx);
        }
    }

    /// Collects modified tabs in strip order and starts the unsaved-changes
    /// sequence. Returns `true` when the window has no unsaved documents and
    /// the caller may close it immediately.
    fn begin_window_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let modified_flags: Vec<bool> = self.tabs.iter().map(|tab| tab.modified).collect();
        let ids: Vec<TabId> = workspace::ClosePlan::new(&modified_flags)
            .filter_map(|index| self.tab_id_at(index))
            .collect();
        let Some((&first, rest)) = ids.split_first() else {
            // Loading placeholder tabs are unmodified, so a window with only
            // clean/loading tabs closes immediately; cancel their reads and
            // persist the close snapshot captured when the close began.
            self.closing = true;
            self.cancel_all_loads();
            self.write_final_session();
            self.clear_all_recovery_sync();
            self.materials.shutdown();
            return true;
        };
        let remaining = rest.to_vec();
        self.open_menu = None;
        self.activate_tab(first, window, cx);
        // Protect the text of every modified tab before the first prompt is
        // shown.
        self.flush_modified_tabs(&ids, cx);
        self.open_dialog(
            Dialog::Unsaved {
                next: UnsavedNext::Close(CloseStep {
                    tab: first,
                    remaining,
                    close_window: true,
                }),
            },
            window,
            cx,
        );
        false
    }

    /// File -> Exit and the Quit action: the same close logic as the window
    /// close request, but the window is removed directly when nothing needs
    /// prompting.
    fn request_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker_busy || self.dialog.is_some() {
            return;
        }
        if self.on_close_requested(window, cx) {
            window.remove_window();
        }
    }

    fn unsaved_save(&mut self, next: UnsavedNext, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(&self.dialog, Some(Dialog::Unsaved { next: current }) if *current == next) {
            return;
        }
        let tab_id = next.tab();
        let continuation = match next {
            UnsavedNext::Close(step) => PendingAction::CloseStep(step),
            UnsavedNext::ReopenEncoding { tab } => PendingAction::ReopenEncoding { tab },
        };
        self.dialog = None;
        self.open_menu = None;
        self.save_tab(
            tab_id,
            SaveRequest {
                encoding_override: None,
                continuation: Some(continuation),
            },
            window,
            cx,
        );
    }

    fn unsaved_discard(&mut self, next: UnsavedNext, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(&self.dialog, Some(Dialog::Unsaved { next: current }) if *current == next) {
            return;
        }
        match next {
            UnsavedNext::Close(step) => {
                self.dialog = None;
                self.remove_tab_with_cleanup(step.tab);
                self.advance_close_plan(step.remaining, step.close_window, window, cx);
            }
            UnsavedNext::ReopenEncoding { tab } => {
                self.dialog = None;
                self.open_menu = None;
                // Don't Save must not touch the document yet: the edits and the
                // recovery snapshot stay exactly as they are until a reopen
                // with a chosen encoding succeeds. Cancelling the chooser keeps
                // the content and recovery copy intact; `reload_tab_with_encoding`
                // replaces the text, marks the tab unmodified and clears recovery
                // only after the fresh read and decode succeed.
                self.begin_encoding_chooser(tab, EncodingMode::Reopen, window, cx);
            }
        }
    }

    // ------------------------------------------------------------ actions

    fn on_new_document(&mut self, _: &NewDocument, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.new_document(window, cx);
        }
    }

    fn on_open_document(&mut self, _: &OpenDocument, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.begin_open_dialog(window, cx);
        }
    }

    fn on_save_document(&mut self, _: &SaveDocument, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.request_save(None, window, cx);
        }
    }

    fn on_save_document_as(
        &mut self,
        _: &SaveDocumentAs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.can_use_document_actions() {
            let active = self.active;
            self.begin_save_as(active, SaveRequest::default(), window, cx);
        }
    }

    fn on_next_tab(&mut self, _: &NextTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.cycle_active_tab(true, window, cx);
        }
    }

    fn on_previous_tab(&mut self, _: &PreviousTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.cycle_active_tab(false, window, cx);
        }
    }

    fn on_close_tab(&mut self, _: &CloseTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            let active = self.active;
            self.close_tab(active, window, cx);
        }
    }

    fn on_quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.request_close_window(window, cx);
        }
    }

    fn dialog_confirm(&mut self, _: &DialogConfirm, window: &mut Window, cx: &mut Context<Self>) {
        match self.dialog.clone() {
            Some(Dialog::Unsaved { next }) => self.unsaved_save(next, window, cx),
            Some(Dialog::Conflict { .. }) => self.cancel_dialog(window, cx),
            Some(Dialog::Recovered { record }) => self.restore_recovered(record, window, cx),
            Some(Dialog::RecoveryManager) => self.confirm_recovery_manager(window, cx),
            Some(Dialog::RecoveryDeleteConfirm { .. }) => {
                self.cancel_recovery_delete_confirm(window, cx)
            }
            Some(Dialog::AmbiguousEncoding { .. }) => self.confirm_ambiguous_current(window, cx),
            Some(Dialog::EncodingChooser {
                tab,
                mode,
                selected,
            }) => self.encoding_chooser_confirm(tab, mode, selected, window, cx),
            Some(Dialog::ConvertConfirm { tab, target, .. }) => {
                self.convert_confirm_save(tab, target, window, cx)
            }
            Some(Dialog::ReplaceAll { tab, .. }) => self.replace_all_confirm(tab, window, cx),
            Some(Dialog::Unrepresentable { .. }) => self.close_dialog(window, cx),
            Some(Dialog::EditorFont) => {
                // While the search field is focused, Enter picks the first
                // visible result instead of applying the dialog.
                let filter_focused = self.font_dialog.as_ref().is_some_and(|dialog| {
                    dialog
                        .filter_input
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window)
                });
                if filter_focused {
                    self.select_first_font_row(cx);
                } else {
                    self.apply_font_dialog(window, cx);
                }
            }
            #[cfg(windows)]
            Some(Dialog::TextDefaults) => self.close_dialog(window, cx),
            Some(Dialog::StartupOpenError { .. } | Dialog::Message { .. } | Dialog::About) => {
                self.close_dialog(window, cx)
            }
            None => {}
        }
    }

    fn dialog_cancel(&mut self, _: &DialogCancel, window: &mut Window, cx: &mut Context<Self>) {
        match self.dialog.clone() {
            Some(Dialog::Recovered { .. }) => {
                // "Not Now" keeps the snapshot for the next start.
                self.close_dialog(window, cx);
            }
            Some(Dialog::RecoveryDeleteConfirm { .. }) => {
                // Escape cancels the delete confirmation first, returning to
                // the manager without closing it.
                self.cancel_recovery_delete_confirm(window, cx);
            }
            Some(Dialog::RecoveryManager) => self.close_dialog(window, cx),
            Some(Dialog::AmbiguousEncoding { .. }) => {
                self.cancel_ambiguous_encoding(window, cx);
            }
            Some(Dialog::ConvertConfirm {
                tab,
                target,
                from_chooser,
            }) => {
                self.convert_confirm_cancel(tab, target, from_chooser, window, cx);
            }
            Some(Dialog::ReplaceAll { tab, .. }) => {
                self.cancel_replace_all_dialog(tab, window, cx);
            }
            Some(Dialog::Unrepresentable { .. }) => self.close_dialog(window, cx),
            _ => self.cancel_dialog(window, cx),
        }
    }

    fn on_dialog_up(&mut self, _: &DialogUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_dialog_selection(false, cx);
    }

    fn on_dialog_down(&mut self, _: &DialogDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_dialog_selection(true, cx);
    }

    /// Tab in a modal dialog moves the virtual focus forward (Recovery
    /// Snapshots manager and Editor Font dialog). Other dialogs ignore Tab,
    /// preserving their existing behavior.
    fn on_dialog_focus_next(
        &mut self,
        _: &DialogFocusNext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog_focus_move(true, window, cx);
    }

    /// Shift+Tab in a modal dialog moves the virtual focus backward.
    fn on_dialog_focus_prev(
        &mut self,
        _: &DialogFocusPrev,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog_focus_move(false, window, cx);
    }

    fn dialog_focus_move(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        match self.dialog {
            Some(Dialog::RecoveryManager) => self.recovery_manager_focus_move(forward, window, cx),
            Some(Dialog::EditorFont) => self.font_focus_move(forward, window, cx),
            _ => {}
        }
    }

    fn on_dialog_delete(&mut self, _: &DialogDelete, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            return;
        }
        let Some(state) = self.recovery_manager.as_ref() else {
            return;
        };
        // Delete opens the confirmation only while the row list itself holds
        // virtual focus; on Restore/Delete/Refresh/Close it does nothing.
        if state.focus.is_some() {
            return;
        }
        let Some(index) = state.selected else {
            return;
        };
        self.open_recovery_delete_confirm(index, window, cx);
    }

    fn on_dialog_delete_confirm(
        &mut self,
        _: &DialogDeleteConfirm,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.dialog, Some(Dialog::RecoveryDeleteConfirm { .. })) {
            self.confirm_recovery_delete(window, cx);
        }
    }

    fn on_refresh_recovery_manager(
        &mut self,
        _: &RefreshRecoveryManager,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            self.refresh_recovery_manager(cx);
        }
    }

    /// Moves the highlighted choice in dialogs that carry a selectable list.
    /// Ambiguous-encoding dialogs start with no selection; Up/Down selects the
    /// last/first candidate, so keyboard users can open without a mouse.
    fn move_dialog_selection(&mut self, down: bool, cx: &mut Context<Self>) {
        if matches!(self.dialog, Some(Dialog::EditorFont)) {
            self.move_font_dialog_selection(down, cx);
            return;
        }
        if matches!(self.dialog, Some(Dialog::RecoveryManager)) {
            self.move_recovery_manager_selection(down, cx);
            return;
        }
        let Some(dialog) = self.dialog.as_mut() else {
            return;
        };
        match dialog {
            Dialog::AmbiguousEncoding {
                candidates,
                selected,
                ..
            } => {
                if candidates.is_empty() {
                    return;
                }
                let len = candidates.len();
                let index = match selected {
                    Some(current) => candidates
                        .iter()
                        .position(|candidate| candidate.encoding == *current)
                        .map_or(if down { 0 } else { len - 1 }, |index| {
                            if down {
                                (index + 1) % len
                            } else {
                                (index + len - 1) % len
                            }
                        }),
                    None => {
                        if down {
                            0
                        } else {
                            len - 1
                        }
                    }
                };
                *selected = Some(candidates[index].encoding);
            }
            Dialog::EncodingChooser { mode, selected, .. } => {
                let choices = mode.choices();
                if choices.is_empty() {
                    return;
                }
                let len = choices.len();
                let index = choices
                    .iter()
                    .position(|choice| choice == selected)
                    .unwrap_or(0);
                let next = if down {
                    (index + 1) % len
                } else {
                    (index + len - 1) % len
                };
                *selected = choices[next];
            }
            _ => return,
        }
        cx.notify();
    }

    // ------------------------------------------------------------ menus

    /// Opens (or switches to) a top-level menu, resets its scroll state and
    /// highlight, optionally highlights the first actionable row, and moves
    /// keyboard focus to the menu popup so typing cannot edit the document
    /// behind it.
    fn show_menu(
        &mut self,
        kind: MenuKind,
        first_highlighted: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if kind == MenuKind::File {
            // Existence of recent files is checked once when the File menu
            // opens, never per rendered frame.
            self.refresh_recent_menu();
        }
        self.open_menu = Some(kind);
        self.menu_scroll = ScrollHandle::new();
        let rows = self.menu_rows(kind);
        let highlight = if first_highlighted {
            next_menu_row(&rows, None, true)
        } else {
            None
        };
        self.menu_highlight = highlight;
        if let Some(index) = highlight {
            self.menu_scroll.scroll_to_item(index);
        }
        window.focus(&self.menu_focus, cx);
        cx.notify();
    }

    fn toggle_menu(&mut self, kind: MenuKind, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        match toggle_menu_kind(self.open_menu, kind) {
            Some(next) => self.show_menu(next, false, window, cx),
            None => self.dismiss_menu(window, cx),
        }
    }

    fn dismiss_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_menu.take().is_some() {
            self.menu_highlight = None;
            self.menu_scroll = ScrollHandle::new();
            if self.dialog.is_none() && !self.picker_busy {
                self.refocus_editor(window, cx);
            }
            cx.notify();
        }
    }

    /// F10: closes an open menu or opens the File menu with its first
    /// actionable row highlighted. Ignored while a dialog or file picker owns
    /// the interaction.
    fn on_toggle_menu_bar(
        &mut self,
        _: &ToggleMenuBar,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || self.picker_busy {
            return;
        }
        if self.open_menu.is_some() {
            self.dismiss_menu(window, cx);
            return;
        }
        self.show_menu(MenuKind::File, true, window, cx);
    }

    fn on_menu_up(&mut self, _: &MenuUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_menu_highlight(false, cx);
    }

    fn on_menu_down(&mut self, _: &MenuDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_menu_highlight(true, cx);
    }

    fn move_menu_highlight(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(kind) = self.open_menu else {
            return;
        };
        let rows = self.menu_rows(kind);
        let next = next_menu_row(&rows, self.menu_highlight, down);
        if let Some(index) = next {
            self.menu_highlight = Some(index);
            self.menu_scroll.scroll_to_item(index);
        } else {
            self.menu_highlight = None;
        }
        cx.notify();
    }

    fn on_menu_left(&mut self, _: &MenuLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_menu(false, window, cx);
    }

    fn on_menu_right(&mut self, _: &MenuRight, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_menu(true, window, cx);
    }

    fn switch_menu(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.open_menu else {
            return;
        };
        let next = adjacent_menu_kind(kind, forward);
        self.show_menu(next, true, window, cx);
    }

    fn on_menu_activate(&mut self, _: &MenuActivate, window: &mut Window, cx: &mut Context<Self>) {
        self.activate_menu_highlight(window, cx);
    }

    /// Activates the highlighted menu row, or the first actionable row when a
    /// mouse-opened menu has no highlight. Shared by Enter (key-down binding)
    /// and Space (the popup's key-up handler).
    fn activate_menu_highlight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.open_menu else {
            return;
        };
        let rows = self.menu_rows(kind);
        let Some(index) = menu_activation_index(&rows, self.menu_highlight) else {
            return;
        };
        let Some(action) = menu_row_action(&rows, index) else {
            return;
        };
        self.activate_menu(action, window, cx);
    }

    fn on_dismiss_menu(&mut self, _: &DismissMenu, window: &mut Window, cx: &mut Context<Self>) {
        match root_escape_target(
            self.dialog.is_some(),
            self.open_menu.is_some(),
            self.active_find_open(),
            self.session_notice.is_some(),
        ) {
            EscapeTarget::Dialog | EscapeTarget::None => {}
            EscapeTarget::Menu => self.dismiss_menu(window, cx),
            EscapeTarget::Find => {
                // Escape with the find panel open (editor, field or panel
                // control focused) closes the panel and returns focus to the
                // editor.
                let active = self.active;
                self.close_find_panel(active, window, cx);
            }
            EscapeTarget::Notice => {
                if self.session_notice.take().is_some() {
                    cx.notify();
                }
            }
        }
    }

    fn on_open_find(&mut self, _: &OpenFind, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.open_find_panel(false, window, cx);
        }
    }

    fn on_open_replace(&mut self, _: &OpenReplace, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.open_find_panel(true, window, cx);
        }
    }

    fn on_find_next(&mut self, _: &FindNext, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.find_next_or_open(true, window, cx);
        }
    }

    fn on_find_previous(&mut self, _: &FindPrevious, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.find_next_or_open(false, window, cx);
        }
    }

    fn on_find_focus_next(
        &mut self,
        _: &FindFocusNext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.can_use_document_actions() {
            let active = self.active;
            self.find_focus_move(active, true, window, cx);
        }
    }

    fn on_find_focus_previous(
        &mut self,
        _: &FindFocusPrevious,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.can_use_document_actions() {
            let active = self.active;
            self.find_focus_move(active, false, window, cx);
        }
    }

    fn on_find_activate(&mut self, _: &FindActivate, window: &mut Window, cx: &mut Context<Self>) {
        self.activate_find_focused(window, cx);
    }

    /// Activates the virtually focused find panel control while the panel's
    /// non-input focus sink owns focus. Shared by Enter (key-down binding) and
    /// Space (the sink's key-up handler).
    fn activate_find_focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() && self.find_focus.is_focused(window) {
            self.find_activate_focused(window, cx);
        }
    }

    fn on_find_toggle_up(&mut self, _: &FindToggleUp, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() && self.find_focus.is_focused(window) {
            self.find_toggle_focused(window, cx);
        }
    }

    fn on_find_toggle_down(
        &mut self,
        _: &FindToggleDown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.can_use_document_actions() && self.find_focus.is_focused(window) {
            self.find_toggle_focused(window, cx);
        }
    }

    /// Returns focus from a just-closed menu popup to the editor when the
    /// popup still owns focus (the action did not move it to a dialog, file
    /// picker, find field or editor) and no dialog or picker is active. Without
    /// this, actions that leave focus untouched would leave GPUI dispatching
    /// keys to the removed popup node.
    fn refocus_after_menu_activation(&self, window: &mut Window, cx: &mut Context<Self>) {
        if menu_activation_should_refocus_editor(
            self.menu_focus.is_focused(window),
            self.dialog.is_some(),
            self.picker_busy,
        ) {
            self.refocus_editor(window, cx);
        }
    }

    fn activate_menu(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            self.open_menu = None;
            self.menu_highlight = None;
            self.refocus_after_menu_activation(window, cx);
            cx.notify();
            return;
        }
        self.open_menu = None;
        self.menu_highlight = None;

        match action {
            MenuAction::FileNew => self.new_document(window, cx),
            MenuAction::FileOpen => self.begin_open_dialog(window, cx),
            MenuAction::OpenRecent(path) => {
                // The file may have disappeared since the menu was built;
                // the normal open pipeline shows a localized error dialog.
                self.open_paths(&[path], false, window, cx);
            }
            MenuAction::ClearRecent => self.clear_recent_files(window, cx),
            MenuAction::FileSave => self.request_save(None, window, cx),
            MenuAction::FileSaveAs => {
                let active = self.active;
                self.begin_save_as(active, SaveRequest::default(), window, cx);
            }
            MenuAction::FileSaveWithEncoding => {
                let active = self.active;
                self.begin_encoding_chooser(active, EncodingMode::Save, window, cx);
            }
            MenuAction::FileSaveAsUtf8 => {
                let tab = self.active;
                if let Some(current) = self.tab(tab).map(|candidate| candidate.document.encoding) {
                    if current == TextEncoding::Utf8 {
                        self.request_save(None, window, cx);
                    } else {
                        self.open_dialog(
                            Dialog::ConvertConfirm {
                                tab,
                                target: TextEncoding::Utf8,
                                from_chooser: false,
                            },
                            window,
                            cx,
                        );
                    }
                }
            }
            MenuAction::FileReopenWithEncoding => {
                self.request_reopen_with_encoding(window, cx);
            }
            MenuAction::OpenRecoverySnapshots => self.open_recovery_manager(window, cx),
            MenuAction::FileExit => self.request_close_window(window, cx),
            MenuAction::EditUndo => self.dispatch_editor_action(Box::new(Undo), window, cx),
            MenuAction::EditRedo => self.dispatch_editor_action(Box::new(Redo), window, cx),
            MenuAction::EditCut => self.dispatch_editor_action(Box::new(Cut), window, cx),
            MenuAction::EditCopy => self.dispatch_editor_action(Box::new(Copy), window, cx),
            MenuAction::EditPaste => self.dispatch_editor_action(Box::new(Paste), window, cx),
            MenuAction::EditSelectAll => {
                self.dispatch_editor_action(Box::new(SelectAll), window, cx);
            }
            MenuAction::EditFind => self.open_find_panel(false, window, cx),
            MenuAction::EditFindNext => self.find_next_or_open(true, window, cx),
            MenuAction::EditFindPrevious => self.find_next_or_open(false, window, cx),
            MenuAction::EditReplace => self.open_find_panel(true, window, cx),
            MenuAction::ToggleWordWrap => self.toggle_word_wrap(window, cx),
            MenuAction::ToggleLineNumbers => self.toggle_line_numbers(window, cx),
            MenuAction::AppearanceFollowRustyFiles => {
                self.set_appearance_option(AppearanceMode::FollowRustyFiles, None, window, cx)
            }
            MenuAction::AppearanceLocal(theme) => {
                self.set_appearance_option(AppearanceMode::Local, Some(theme), window, cx)
            }
            MenuAction::EditorFont => self.open_font_dialog(window, cx),
            MenuAction::ToggleRestoreSession => self.toggle_restore_session(window, cx),
            #[cfg(windows)]
            MenuAction::TextDefaults => self.open_dialog(Dialog::TextDefaults, window, cx),
            MenuAction::About => self.open_dialog(Dialog::About, window, cx),
        }
        self.refocus_after_menu_activation(window, cx);
        cx.notify();
    }

    #[cfg(windows)]
    fn change_text_defaults(&mut self, remove: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dialog(window, cx);
        self.picker_busy = true;
        let task = cx.background_spawn(async move {
            if crate::associations::isolated() {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            }
            crate::associations::change(remove)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.picker_busy = false;
                    let outcome = match result {
                        Err(_) if crate::associations::isolated() => Key::DefaultsIsolated,
                        Err(_) => Key::DefaultsError,
                        Ok(()) if remove => Key::DefaultsRemoved,
                        Ok(()) if !crate::associations::open_defaults() => Key::DefaultsManual,
                        Ok(()) => {
                            this.refocus_editor(window, cx);
                            return;
                        }
                    };
                    this.show_notice(NoticeContent::DefaultsOutcome(outcome), window, cx);
                });
            });
        })
        .detach();
    }

    fn dispatch_editor_action(
        &mut self,
        action: Box<dyn gpui::Action>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A loading placeholder has no visible editor; ignore edit actions so
        // nothing can be inserted into the hidden engine behind the panel.
        if self.active_tab().is_some_and(|tab| tab.load.is_some()) {
            return;
        }
        self.refocus_editor(window, cx);
        window.dispatch_action(action, cx);
    }

    fn toggle_word_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wrap = !self.settings.word_wrap;
        self.settings.word_wrap = wrap;
        self.settings.save();
        // Tabs whose document has a very long line keep wrapping off even
        // when Word Wrap is turned on (performance guard, see
        // `sync_tab_soft_wrap`); other tabs follow the global setting.
        self.sync_all_soft_wrap(window, cx);
        self.refocus_editor(window, cx);
    }

    /// Turns line numbers on or off for every tab. The gutter is drawn beside
    /// each tab's editor from its layout each frame, so only the persisted
    /// global setting changes; editor entities, text, cursor and undo history
    /// stay untouched.
    fn toggle_line_numbers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.line_numbers = !self.settings.line_numbers;
        self.settings.save();
        self.refocus_editor(window, cx);
    }

    fn menu_rows(&self, kind: MenuKind) -> Vec<MenuRow> {
        let l = self.language;
        let item = |label: &str, shortcut: Option<&str>, action: MenuAction| MenuRow::Item {
            label: label.to_string(),
            shortcut: shortcut.map(str::to_string),
            action,
            checkable: false,
            checked: false,
            disabled: false,
        };
        match kind {
            MenuKind::File => {
                let mut rows = vec![
                    item(
                        i18n::text(l, Key::ItemNew),
                        Some("Ctrl+N"),
                        MenuAction::FileNew,
                    ),
                    item(
                        i18n::text(l, Key::ItemOpen),
                        Some("Ctrl+O"),
                        MenuAction::FileOpen,
                    ),
                ];
                let recent_entries = self.recent_menu.as_deref().unwrap_or(&[]);
                if !recent_entries.is_empty() {
                    rows.push(MenuRow::Separator);
                    rows.push(MenuRow::Section(i18n::text(l, Key::RecentSection)));
                    let missing_suffix = i18n::text(l, Key::RecentMissing);
                    for entry in recent_entries {
                        rows.push(recent_menu_row(entry, missing_suffix));
                    }
                    rows.push(item(
                        i18n::text(l, Key::RecentClear),
                        None,
                        MenuAction::ClearRecent,
                    ));
                }
                rows.push(MenuRow::Separator);
                rows.push(item(
                    i18n::text(l, Key::ItemSave),
                    Some("Ctrl+S"),
                    MenuAction::FileSave,
                ));
                rows.push(item(
                    i18n::text(l, Key::ItemSaveAs),
                    Some("Ctrl+Shift+S"),
                    MenuAction::FileSaveAs,
                ));
                rows.push(item(
                    i18n::text(l, Key::ItemSaveWithEncoding),
                    None,
                    MenuAction::FileSaveWithEncoding,
                ));
                rows.push(item(
                    i18n::text(l, Key::ItemSaveAsUtf8),
                    None,
                    MenuAction::FileSaveAsUtf8,
                ));
                rows.push(item(
                    i18n::text(l, Key::ItemReopenWithEncoding),
                    None,
                    MenuAction::FileReopenWithEncoding,
                ));
                rows.push(MenuRow::Separator);
                rows.push(item(
                    i18n::text(l, Key::ItemRecoverySnapshots),
                    None,
                    MenuAction::OpenRecoverySnapshots,
                ));
                rows.push(item(
                    i18n::text(l, Key::ItemExit),
                    Some("Alt+F4"),
                    MenuAction::FileExit,
                ));
                rows
            }
            MenuKind::Edit => vec![
                item(
                    i18n::text(l, Key::ItemUndo),
                    Some("Ctrl+Z"),
                    MenuAction::EditUndo,
                ),
                item(
                    i18n::text(l, Key::ItemRedo),
                    Some("Ctrl+Y"),
                    MenuAction::EditRedo,
                ),
                MenuRow::Separator,
                item(
                    i18n::text(l, Key::ItemCut),
                    Some("Ctrl+X"),
                    MenuAction::EditCut,
                ),
                item(
                    i18n::text(l, Key::ItemCopy),
                    Some("Ctrl+C"),
                    MenuAction::EditCopy,
                ),
                item(
                    i18n::text(l, Key::ItemPaste),
                    Some("Ctrl+V"),
                    MenuAction::EditPaste,
                ),
                MenuRow::Separator,
                item(
                    i18n::text(l, Key::ItemSelectAll),
                    Some("Ctrl+A"),
                    MenuAction::EditSelectAll,
                ),
                MenuRow::Separator,
                item(
                    i18n::text(l, Key::ItemFind),
                    Some("Ctrl+F"),
                    MenuAction::EditFind,
                ),
                item(
                    i18n::text(l, Key::ItemFindNext),
                    Some("F3"),
                    MenuAction::EditFindNext,
                ),
                item(
                    i18n::text(l, Key::ItemFindPrevious),
                    Some("Shift+F3"),
                    MenuAction::EditFindPrevious,
                ),
                item(
                    i18n::text(l, Key::ItemReplace),
                    Some("Ctrl+H"),
                    MenuAction::EditReplace,
                ),
            ],
            MenuKind::View => vec![
                MenuRow::Item {
                    label: i18n::text(l, Key::ItemWordWrap).to_string(),
                    shortcut: None,
                    action: MenuAction::ToggleWordWrap,
                    checkable: true,
                    checked: self.settings.word_wrap,
                    disabled: false,
                },
                MenuRow::Item {
                    label: i18n::text(l, Key::ItemLineNumbers).to_string(),
                    shortcut: None,
                    action: MenuAction::ToggleLineNumbers,
                    checkable: true,
                    checked: self.settings.line_numbers,
                    disabled: false,
                },
            ],
            MenuKind::Settings => {
                let follow = self.settings.appearance == AppearanceMode::FollowRustyFiles;
                let local = self.settings.appearance == AppearanceMode::Local;
                let theme_item = |label: &str, theme: ThemeSetting| MenuRow::Item {
                    label: label.to_string(),
                    shortcut: None,
                    action: MenuAction::AppearanceLocal(theme),
                    checkable: true,
                    checked: local && self.settings.theme == theme,
                    disabled: false,
                };
                vec![
                    MenuRow::Section(i18n::text(l, Key::SettingsAppearance)),
                    MenuRow::Item {
                        label: i18n::text(l, Key::SettingsFollow).to_string(),
                        shortcut: None,
                        action: MenuAction::AppearanceFollowRustyFiles,
                        checkable: true,
                        checked: follow,
                        disabled: false,
                    },
                    MenuRow::Separator,
                    MenuRow::Section(i18n::text(l, Key::SettingsLocalTheme)),
                    theme_item(i18n::text(l, Key::ThemeSystem), ThemeSetting::System),
                    theme_item(i18n::text(l, Key::ThemeLight), ThemeSetting::Light),
                    theme_item(i18n::text(l, Key::ThemeDark), ThemeSetting::Dark),
                    theme_item(i18n::text(l, Key::ThemeBlack), ThemeSetting::Black),
                    MenuRow::Separator,
                    MenuRow::Section(i18n::text(l, Key::SettingsEditor)),
                    item(
                        i18n::text(l, Key::ItemEditorFont),
                        None,
                        MenuAction::EditorFont,
                    ),
                    MenuRow::Separator,
                    MenuRow::Item {
                        label: i18n::text(l, Key::SettingsRestoreSession).to_string(),
                        shortcut: None,
                        action: MenuAction::ToggleRestoreSession,
                        checkable: true,
                        checked: self.settings.restore_session,
                        disabled: false,
                    },
                    #[cfg(windows)]
                    item(
                        i18n::text(l, Key::TextDefaults),
                        None,
                        MenuAction::TextDefaults,
                    ),
                    item(i18n::text(l, Key::ItemAbout), None, MenuAction::About),
                ]
            }
        }
    }

    // ------------------------------------------------------------ window close

    /// Called for both the title-bar Close button and Alt+F4. Returns `true`
    /// when the window has no unsaved documents and may close immediately.
    pub fn on_close_requested(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if matches!(self.dialog, Some(Dialog::StartupOpenError { .. })) && !self.picker_busy {
            self.dialog = None;
        }
        if self.picker_busy || self.dialog.is_some() {
            return false;
        }
        // Capture the session to persist if this close succeeds (clean close of
        // N tabs leaves those N; a later Ctrl+W or cancel does not disturb it).
        self.session_final = if self.settings.restore_session {
            self.build_session_record(cx)
        } else {
            None
        };
        self.session_final_written = false;
        self.begin_window_close(window, cx)
    }
}

/// Starts the rustypad desktop application.
pub fn run() {
    #[cfg(windows)]
    if is_uninstall_invocation(std::env::args_os().skip(1)) {
        if crate::associations::change(true).is_err() {
            std::process::exit(1);
        }
        return;
    }
    let startup = parse_startup_args(std::env::args_os().skip(1));
    let settings = Settings::load();
    let exe_path = std::env::current_exe().ok();
    #[cfg(windows)]
    let profile = std::env::var_os("LOCALAPPDATA").filter(|_| !crate::associations::isolated());
    #[cfg(not(windows))]
    let profile: Option<std::ffi::OsString> = None;
    let look_path = look::startup_path(
        std::env::var_os("RUSTYFILES_LOOK").as_deref(),
        exe_path.as_deref(),
        profile.as_deref(),
    );
    let mut watcher = LookWatcher::new(look_path);
    let initial_look = watcher.load_initial();
    let recovery_dir = Settings::recovery_dir();
    // Recover leftover temp files from dead processes before offering a
    // snapshot, so a complete dead-owner temp is not lost.
    let recovery_cleanup_failed = recovery_dir.as_deref().is_some_and(|dir| {
        let report = recovery::cleanup_stale_temps(dir);
        report.failed > 0
    });
    // Best-effort cleanup of incomplete session temp files left by dead
    // processes; live and own-process files are never touched.
    if let Some(session_dir) = Settings::session_dir() {
        let _ = session::cleanup_stale_session_temps(
            &session_dir,
            std::process::id(),
            recovery::process_alive,
        );
    }

    application().with_assets(Assets).run(move |cx| {
        gpui_component::init(cx);
        let system_dark = theme::system_is_dark(cx.window_appearance());
        let system_accent = theme::current_system_accent();
        let appearance = theme::resolve_appearance(theme::ResolveInput {
            settings: &settings,
            startup_theme: startup.theme,
            startup_lang: startup.lang.as_deref(),
            look: initial_look.as_ref(),
            system_is_dark: system_dark,
            system_accent,
        });
        let fonts =
            theme::resolve_fonts(cx, Some(&appearance.font), settings.editor_font.as_deref());
        let language = i18n::resolve_language(
            appearance.language_request.as_deref(),
            i18n::system_language(),
        );
        let palette = Palette::new(&appearance, false, false);
        let editor_px = fonts::editor_px(settings.editor_font_size, appearance.text_percent);
        theme::apply_component_theme(cx, &palette, &fonts, editor_px);
        cx.bind_keys(bindings());

        let bounds = Bounds::centered(None, size(px(1100.0), px(740.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(760.0), px(500.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(APP_NAME.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            app_owns_titlebar_drag: true,
            ..Default::default()
        };

        let state = StartupState {
            startup: startup.clone(),
            settings: settings.clone(),
            fonts: fonts.clone(),
            appearance: appearance.clone(),
            language,
            watcher: watcher.clone(),
            recovery_dir: recovery_dir.clone(),
            recovery_cleanup_failed,
            system_accent,
        };
        cx.open_window(options, move |window, cx| {
            let editor_view = cx.new(|cx| Editor::new(window, cx, state));
            let weak = editor_view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |view, cx| view.on_close_requested(window, cx))
                    .unwrap_or(true)
            });
            editor_view
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_thresholds_follow_documented_boundaries() {
        assert_eq!(BACKGROUND_LOAD_THRESHOLD, 8 * 1024 * 1024);
        assert!(!should_background_load(0));
        assert!(!should_background_load(BACKGROUND_LOAD_THRESHOLD));
        assert!(should_background_load(BACKGROUND_LOAD_THRESHOLD + 1));
        assert!(should_background_load(MAX_FILE_SIZE));
        assert!(
            !should_background_load(MAX_FILE_SIZE + 1),
            "over-limit files use the synchronous refusal path"
        );

        assert_eq!(RECOVERY_BACKGROUND_THRESHOLD, 2 * 1024 * 1024);
        assert!(!recovery_write_is_background(0));
        assert!(!recovery_write_is_background(RECOVERY_BACKGROUND_THRESHOLD));
        assert!(recovery_write_is_background(
            RECOVERY_BACKGROUND_THRESHOLD + 1
        ));
    }

    #[test]
    fn tab_titles_use_file_names_or_translated_untitled_with_ordinals() {
        let path = Path::new(r"C:\Notes\список.txt");
        assert_eq!(tab_title(Language::En, Some(path), None), "список.txt");
        assert_eq!(tab_title(Language::Ru, Some(path), Some(2)), "список.txt");
        assert_eq!(tab_title(Language::En, None, None), "Untitled");
        assert_eq!(tab_title(Language::Ru, None, None), "Без имени");
        assert_eq!(tab_title(Language::En, None, Some(1)), "Untitled 1");
        assert_eq!(tab_title(Language::En, None, Some(2)), "Untitled 2");
        assert_eq!(tab_title(Language::Ru, None, Some(1)), "Без имени 1");
        assert_eq!(tab_title(Language::Ru, None, Some(2)), "Без имени 2");
    }

    #[test]
    fn untitled_ordinals_exist_only_for_several_untitled_tabs() {
        let file = Path::new(r"C:\Notes\a.txt");
        // No untitled tabs.
        let paths = [Some(file), Some(file)];
        assert_eq!(untitled_ordinal(&paths, 0), None);
        assert_eq!(untitled_ordinal(&paths, 1), None);
        // A single untitled tab stays unnumbered.
        let paths = [None, Some(file)];
        assert_eq!(untitled_ordinal(&paths, 0), None);
        assert_eq!(untitled_ordinal(&paths, 1), None);
        // Several untitled tabs are numbered in strip order; saved tabs get
        // no ordinal.
        let paths = [None, Some(file), None, None];
        assert_eq!(untitled_ordinal(&paths, 0), Some(1));
        assert_eq!(untitled_ordinal(&paths, 1), None);
        assert_eq!(untitled_ordinal(&paths, 2), Some(2));
        assert_eq!(untitled_ordinal(&paths, 3), Some(3));
        // Empty strip and out-of-range index.
        let empty: [Option<&Path>; 0] = [];
        assert_eq!(untitled_ordinal(&empty, 0), None);
        assert_eq!(untitled_ordinal(&paths, 9), None);
    }

    #[test]
    fn open_error_message_keeps_single_errors_and_labels_multiple_files() {
        let first = ReadFileError::NotFound(PathBuf::from(r"C:\Notes\one.txt"));
        let second = ReadFileError::Binary(PathBuf::from(r"C:\Notes\two.bin"));

        let single = open_error_message(Language::En, &[("one.txt".to_string(), first.clone())]);
        assert_eq!(single, i18n::read_error_message(Language::En, &first));

        let multiple = open_error_message(
            Language::En,
            &[
                ("one.txt".to_string(), first),
                ("two.bin".to_string(), second),
            ],
        );
        assert!(multiple.contains("one.txt: "));
        assert!(multiple.contains("two.bin: "));
        assert!(multiple.contains("could not be found"));
        assert!(multiple.contains("binary"));
        assert!(multiple.contains("\n\n"));
        assert_eq!(open_error_message(Language::En, &[]), "");
    }

    #[test]
    fn error_file_label_prefers_the_file_name() {
        assert_eq!(
            error_file_label(Path::new(r"C:\My Notes\план.txt")),
            "план.txt"
        );
        assert_eq!(error_file_label(Path::new(r"C:\")), r"C:\");
    }

    #[test]
    fn utf8_rescue_skips_confirmation_only_for_existing_utf8_documents() {
        assert_eq!(
            utf8_rescue_action(TextEncoding::Utf8),
            Utf8Rescue::NormalSave
        );
        for encoding in [
            TextEncoding::Utf8Bom,
            TextEncoding::Utf16LeBom,
            TextEncoding::Utf16BeBom,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be,
            TextEncoding::Windows1251,
            TextEncoding::Windows1252,
            TextEncoding::Cp866,
            TextEncoding::Koi8R,
        ] {
            assert_eq!(
                utf8_rescue_action(encoding),
                Utf8Rescue::ConfirmConversion,
                "{encoding:?}"
            );
        }
    }

    #[test]
    fn save_mode_choices_and_initial_selection_cover_encoding_rules() {
        assert_eq!(EncodingMode::Save.choices(), TextEncoding::SAVE_CHOICES);
        assert_eq!(EncodingMode::Reopen.choices(), TextEncoding::REOPEN_CHOICES);
        assert_eq!(save_mode_initial(TextEncoding::Utf8), TextEncoding::Utf8);
        assert_eq!(
            save_mode_initial(TextEncoding::Utf8Bom),
            TextEncoding::Utf8Bom
        );
        assert_eq!(
            save_mode_initial(TextEncoding::Utf16LeBom),
            TextEncoding::Utf16LeBom
        );
        assert_eq!(
            save_mode_initial(TextEncoding::Windows1251),
            TextEncoding::Windows1251
        );
        assert_eq!(
            save_mode_initial(TextEncoding::Utf16Le),
            TextEncoding::Utf8,
            "BOM-less UTF-16 is not a save choice and falls back to UTF-8"
        );
        assert_eq!(save_mode_initial(TextEncoding::Utf16Be), TextEncoding::Utf8);
        for encoding in TextEncoding::SAVE_CHOICES {
            assert_eq!(save_mode_initial(*encoding), *encoding);
        }
    }

    #[test]
    fn find_focus_order_matches_find_and_replace_modes() {
        assert_eq!(
            FIND_MODE_CONTROLS,
            [
                FindControl::Query,
                FindControl::MatchCase,
                FindControl::WholeWord,
                FindControl::Prev,
                FindControl::Next,
                FindControl::Close,
            ]
        );
        assert_eq!(
            REPLACE_MODE_CONTROLS,
            [
                FindControl::Query,
                FindControl::ReplaceField,
                FindControl::MatchCase,
                FindControl::WholeWord,
                FindControl::Prev,
                FindControl::Next,
                FindControl::ReplaceOne,
                FindControl::ReplaceAll,
                FindControl::Close,
            ]
        );
        assert_eq!(find_controls(false), &FIND_MODE_CONTROLS[..]);
        assert_eq!(find_controls(true), &REPLACE_MODE_CONTROLS[..]);
        assert_eq!(find_control_index(false, FindControl::Close), 5);
        assert_eq!(find_control_index(true, FindControl::Close), 8);
        assert_eq!(find_control_index(true, FindControl::ReplaceField), 1);
        // Replace-only controls are absent in find mode and fall back to 0.
        assert_eq!(find_control_index(false, FindControl::ReplaceField), 0);
        assert_eq!(find_control_index(false, FindControl::ReplaceOne), 0);
        assert_eq!(
            find_control_field(FindControl::Query),
            Some(FindField::Query)
        );
        assert_eq!(
            find_control_field(FindControl::ReplaceField),
            Some(FindField::Replace)
        );
        for control in [
            FindControl::MatchCase,
            FindControl::WholeWord,
            FindControl::Prev,
            FindControl::Next,
            FindControl::ReplaceOne,
            FindControl::ReplaceAll,
            FindControl::Close,
        ] {
            assert_eq!(find_control_field(control), None);
        }
    }

    #[test]
    fn find_focus_step_wraps_and_clamps() {
        assert_eq!(find_focus_step(0, 6, true), 1);
        assert_eq!(find_focus_step(5, 6, true), 0);
        assert_eq!(find_focus_step(0, 6, false), 5);
        assert_eq!(find_focus_step(5, 6, false), 4);
        assert_eq!(find_focus_step(9, 3, true), 0);
        assert_eq!(find_focus_step(9, 3, false), 1);
        assert_eq!(find_focus_step(0, 0, true), 0);
        assert_eq!(find_focus_step(3, 0, false), 0);
    }

    #[test]
    fn find_thresholds_match_documented_values() {
        assert_eq!(FIND_DEBOUNCE, Duration::from_millis(120));
        assert_eq!(FIND_SYNC_THRESHOLD, 2 * 1024 * 1024);
        assert_eq!(FIND_REVEAL_MARGIN_ROWS, 1);
    }

    #[test]
    fn find_control_enabled_rules_match_buttons_and_focus_skip() {
        let allowed = true;
        for control in [
            FindControl::Query,
            FindControl::ReplaceField,
            FindControl::MatchCase,
            FindControl::WholeWord,
            FindControl::Close,
        ] {
            assert!(find_control_enabled(control, true, true, 0, allowed));
            assert!(find_control_enabled(control, false, false, 5, allowed));
        }
        for control in [
            FindControl::Prev,
            FindControl::Next,
            FindControl::ReplaceOne,
            FindControl::ReplaceAll,
        ] {
            assert!(!find_control_enabled(control, true, false, 5, allowed));
            assert!(!find_control_enabled(control, false, true, 5, allowed));
            assert!(!find_control_enabled(control, false, false, 0, allowed));
            assert!(!find_control_enabled(control, false, false, 5, false));
            assert!(find_control_enabled(control, false, false, 5, allowed));
        }
    }

    #[test]
    fn next_enabled_control_wraps_and_skips_disabled_indices() {
        let order = [0usize, 1, 2, 3, 4, 5];
        // Find mode with Prev(3)/Next(4) disabled:
        // Query(0) -> MatchCase(1) -> WholeWord(2) -> Close(5) -> Query(0).
        let enabled = |index: usize| !matches!(index, 3 | 4);
        assert_eq!(next_enabled_control(&order, 0, true, enabled), 1);
        assert_eq!(next_enabled_control(&order, 2, true, enabled), 5);
        assert_eq!(next_enabled_control(&order, 5, true, enabled), 0);
        assert_eq!(next_enabled_control(&order, 0, false, enabled), 5);
        assert_eq!(next_enabled_control(&order, 5, false, enabled), 2);
        assert_eq!(next_enabled_control(&order, 2, false, enabled), 1);
        // Starting on a disabled index moves to the next enabled one.
        assert_eq!(next_enabled_control(&order, 3, true, enabled), 5);
        assert_eq!(next_enabled_control(&order, 3, false, enabled), 2);
        // Replace mode with ReplaceOne(6)/ReplaceAll(7) disabled skips from
        // Next(5) to Close(8) forward and back to Next(5) backward.
        let replace_order = [0usize, 1, 2, 3, 4, 5, 6, 7, 8];
        let replace_enabled = |index: usize| !matches!(index, 6 | 7);
        assert_eq!(
            next_enabled_control(&replace_order, 5, true, replace_enabled),
            8
        );
        assert_eq!(
            next_enabled_control(&replace_order, 8, false, replace_enabled),
            5
        );
        // Current not in order: scan from the beginning or the end.
        assert_eq!(next_enabled_control(&order, 99, true, enabled), 0);
        assert_eq!(next_enabled_control(&order, 99, false, enabled), 5);
        // Nothing enabled or empty order leaves current unchanged.
        assert_eq!(next_enabled_control(&order, 2, true, |_| false), 2);
        assert_eq!(next_enabled_control(&[], 4, true, |_| true), 4);
    }

    #[test]
    fn recent_menu_rows_mark_missing_entries_disabled_with_suffix_and_folder() {
        let existing = RecentEntry {
            path: PathBuf::from(r"C:\Docs\notes.txt"),
            label: "notes.txt".to_string(),
            detail: r"C:\Docs".to_string(),
            missing: false,
        };
        match recent_menu_row(&existing, "not found") {
            MenuRow::Item {
                label,
                shortcut,
                action,
                checkable,
                checked,
                disabled,
            } => {
                assert_eq!(label, "notes.txt");
                assert_eq!(shortcut.as_deref(), Some(r"C:\Docs"));
                assert_eq!(
                    action,
                    MenuAction::OpenRecent(PathBuf::from(r"C:\Docs\notes.txt"))
                );
                assert!(!disabled);
                assert!(!checkable);
                assert!(!checked);
            }
            _ => panic!("recent entries must be item rows"),
        }

        let missing = RecentEntry {
            path: PathBuf::from(r"C:\Docs\gone.txt"),
            label: "gone.txt".to_string(),
            detail: r"C:\Docs".to_string(),
            missing: true,
        };
        for (suffix, expected_label) in [
            ("not found", "gone.txt (not found)"),
            ("не найден", "gone.txt (не найден)"),
        ] {
            match recent_menu_row(&missing, suffix) {
                MenuRow::Item {
                    label,
                    shortcut,
                    action,
                    disabled,
                    ..
                } => {
                    assert_eq!(label, expected_label);
                    assert_eq!(shortcut.as_deref(), Some(r"C:\Docs"));
                    assert_eq!(
                        action,
                        MenuAction::OpenRecent(PathBuf::from(r"C:\Docs\gone.txt"))
                    );
                    assert!(disabled, "missing rows are disabled");
                }
                _ => panic!("recent entries must be item rows"),
            }
        }

        // An empty folder detail omits the trailing hint.
        let no_folder = RecentEntry {
            path: PathBuf::from("notes.txt"),
            label: "notes.txt".to_string(),
            detail: String::new(),
            missing: false,
        };
        match recent_menu_row(&no_folder, "not found") {
            MenuRow::Item { shortcut, .. } => assert_eq!(shortcut, None),
            _ => panic!("recent entries must be item rows"),
        }
    }

    #[test]
    fn long_missing_recent_labels_keep_the_full_suffix_within_the_row_budget() {
        let long_missing = RecentEntry {
            path: PathBuf::from(r"C:\Docs\gone-long-document-name-for-check.txt"),
            label: "gone-long-doc…name-for-check.txt".to_string(),
            detail: r"C:\Docs".to_string(),
            missing: true,
        };
        for suffix in ["not found", "не найден"] {
            let label = recent_menu_label(&long_missing, suffix);
            assert!(
                label.chars().count() <= 30,
                "label {label:?} must fit the row budget"
            );
            assert!(
                label.ends_with(&format!("({suffix})")),
                "suffix must stay intact in {label:?}"
            );
            assert!(
                label.contains('…'),
                "long name keeps its ellipsis: {label:?}"
            );
        }
        let present = RecentEntry {
            missing: false,
            ..long_missing
        };
        assert_eq!(
            recent_menu_label(&present, "not found"),
            "gone-long-doc…name-for-check.txt"
        );
    }

    #[test]
    fn too_large_open_errors_select_the_too_large_title() {
        let too_large = ReadFileError::TooLarge {
            path: PathBuf::from("big.bin"),
            size: MAX_FILE_SIZE + 1,
        };
        let text_too_large = ReadFileError::TextTooLarge {
            path: PathBuf::from("big.txt"),
            text_bytes: 1,
            limit: 1,
        };
        let not_found = ReadFileError::NotFound(PathBuf::from("missing.txt"));
        assert!(is_too_large_error(&too_large));
        assert!(is_too_large_error(&text_too_large));
        assert!(!is_too_large_error(&not_found));

        for language in [Language::En, Language::Ru] {
            let too_large_title = i18n::text(language, Key::ErrorTooLargeTitle);
            let open_title = i18n::text(language, Key::ErrorOpenTitle);
            assert_eq!(
                open_error_title(language, &[("big.bin".to_string(), too_large.clone())]),
                too_large_title
            );
            assert_eq!(
                open_error_title(
                    language,
                    &[
                        ("big.bin".to_string(), too_large.clone()),
                        ("big.txt".to_string(), text_too_large.clone()),
                    ]
                ),
                too_large_title
            );
            assert_eq!(
                open_error_title(
                    language,
                    &[
                        ("big.bin".to_string(), too_large.clone()),
                        ("missing.txt".to_string(), not_found.clone()),
                    ]
                ),
                open_title
            );
            assert_eq!(open_error_title(language, &[]), open_title);
        }
    }

    fn snapshot_record(pid: u32, stamp: u64, saved_at_ms: u64) -> RecoveryRecord {
        RecoveryRecord {
            version: recovery::RECOVERY_VERSION,
            pid,
            stamp,
            saved_at_ms,
            original_path: None,
            encoding: crate::encodings::TextEncoding::Utf8,
            line_ending: crate::file_io::LineEnding::Lf,
            text: "unsaved text".to_string(),
        }
    }

    #[test]
    fn recovery_manager_paging_window_follows_selection_and_clamps() {
        assert_eq!(recovery_window_start(0, None, 0, 5), 0);
        assert_eq!(recovery_window_start(0, Some(0), 12, 5), 0);
        assert_eq!(recovery_window_start(0, Some(4), 12, 5), 0);
        assert_eq!(recovery_window_start(0, Some(5), 12, 5), 1);
        assert_eq!(recovery_window_start(7, Some(6), 12, 5), 6);
        assert_eq!(recovery_window_start(6, Some(11), 12, 5), 7);
        assert_eq!(recovery_window_start(9, Some(2), 5, 5), 0);
        assert_eq!(recovery_window_start(4, None, 3, 5), 0);
        assert_eq!(recovery_window_start(0, Some(99), 12, 5), 7);
        assert_eq!(recovery_window_start(0, Some(0), 12, 0), 0);
        // Short windows keep the selected row inside the visible slice.
        assert_eq!(recovery_window_start(0, Some(4), 12, 2), 3);
    }

    #[test]
    fn recovery_manager_refresh_and_delete_selection_rules() {
        let dir = Path::new(r"C:\r");
        let records = || {
            vec![
                snapshot_record(10, 1, 500),
                snapshot_record(20, 2, 300),
                snapshot_record(30, 3, 100),
            ]
        };
        // All dead: selection matching works as before.
        let dead = recovery::manager_snapshots(records(), dir, 99, |_| false);
        assert_eq!(
            recovery_selection_after_refresh(&dead, Some((20, 2))),
            Some(1)
        );
        assert_eq!(
            recovery_selection_after_refresh(&dead, Some((77, 77))),
            Some(0)
        );
        assert_eq!(recovery_selection_after_refresh(&dead, None), Some(0));
        assert_eq!(recovery_selection_after_refresh(&[], Some((20, 2))), None);
        assert_eq!(recovery_selection_after_delete(&dead, 1), Some(1));
        assert_eq!(recovery_selection_after_delete(&dead, 99), Some(2));
        assert_eq!(recovery_selection_after_delete(&[], 0), None);

        // Live rows are never selected; the first dead row is the fallback.
        let mixed = recovery::manager_snapshots(records(), dir, 99, |pid| pid == 10);
        assert!(mixed[0].live && !mixed[1].live && !mixed[2].live);
        assert_eq!(recovery_selection_after_refresh(&mixed, None), Some(1));
        assert_eq!(
            recovery_selection_after_refresh(&mixed, Some((20, 2))),
            Some(1)
        );
        assert_eq!(
            recovery_selection_after_refresh(&mixed, Some((30, 3))),
            Some(2)
        );
        // Matching a row that is now live falls back to the first dead row.
        assert_eq!(
            recovery_selection_after_refresh(&mixed, Some((10, 1))),
            Some(1)
        );
        assert_eq!(recovery_selection_after_delete(&mixed, 0), Some(1));
        assert_eq!(recovery_selection_after_delete(&mixed, 2), Some(2));
        assert_eq!(recovery_selection_after_delete(&mixed, 99), Some(2));

        // All-live rows leave nothing selected.
        let all_live = recovery::manager_snapshots(records(), dir, 99, |_| true);
        assert_eq!(recovery_selection_after_refresh(&all_live, None), None);
        assert_eq!(recovery_selection_after_delete(&all_live, 0), None);
    }

    #[test]
    fn recovery_manager_keyboard_navigation_skips_live_rows_and_clamps() {
        let dir = Path::new(r"C:\r");
        let records = vec![
            snapshot_record(10, 1, 500),
            snapshot_record(20, 2, 400),
            snapshot_record(30, 3, 300),
            snapshot_record(40, 4, 200),
            snapshot_record(50, 5, 100),
        ];
        // Rows 0, 3, 4 are live; dead rows are 1 and 2.
        let mixed = recovery::manager_snapshots(records.clone(), dir, 99, |pid| {
            matches!(pid, 10 | 40 | 50)
        });
        assert!(mixed[0].live && !mixed[1].live && !mixed[2].live);
        assert!(mixed[3].live && mixed[4].live);
        // From no selection: first dead row going down, last dead row going up.
        assert_eq!(move_recovery_selection(&mixed, None, true), Some(1));
        assert_eq!(move_recovery_selection(&mixed, None, false), Some(2));
        // Move between dead rows and clamp at both ends.
        assert_eq!(move_recovery_selection(&mixed, Some(1), true), Some(2));
        assert_eq!(move_recovery_selection(&mixed, Some(2), true), Some(2));
        assert_eq!(move_recovery_selection(&mixed, Some(2), false), Some(1));
        assert_eq!(move_recovery_selection(&mixed, Some(1), false), Some(1));
        // Defensive: a live current index moves to the next/previous dead row.
        assert_eq!(move_recovery_selection(&mixed, Some(0), true), Some(1));
        assert_eq!(move_recovery_selection(&mixed, Some(3), false), Some(2));
        // No dead rows / empty list: selection stays empty.
        let all_live = recovery::manager_snapshots(records, dir, 99, |_| true);
        assert_eq!(move_recovery_selection(&all_live, None, true), None);
        assert_eq!(move_recovery_selection(&all_live, Some(0), false), None);
        assert_eq!(move_recovery_selection(&[], None, true), None);
    }

    #[test]
    fn session_notice_derives_localized_text_per_language() {
        let missing = SessionNotice {
            kind: SessionNoticeKind::Missing,
            names: vec!["notes.txt".to_string(), "todo.txt".to_string()],
        };
        assert_eq!(
            missing.text(Language::En),
            "Not reopened (not found): notes.txt, todo.txt"
        );
        assert_eq!(
            missing.text(Language::Ru),
            "Не открыты (не найдены): notes.txt, todo.txt"
        );
        let skipped = SessionNotice {
            kind: SessionNoticeKind::Skipped,
            names: vec!["legacy.txt".to_string()],
        };
        assert_eq!(skipped.text(Language::En), "Not restored: legacy.txt");
        assert_eq!(skipped.text(Language::Ru), "Не восстановлены: legacy.txt");
    }

    #[test]
    fn structured_notices_render_localized_titles_and_messages() {
        let path = PathBuf::from(r"C:\Notes\a.txt");
        let not_found = ReadFileError::NotFound(path.clone());
        let too_large_error = ReadFileError::TooLarge {
            path: PathBuf::from("big.bin"),
            size: MAX_FILE_SIZE + 1,
        };
        let cases = vec![
            (
                "single read error",
                NoticeContent::ReadErrors(vec![("a.txt".to_string(), not_found.clone())]),
            ),
            (
                "all too large",
                NoticeContent::ReadErrors(vec![("big.bin".to_string(), too_large_error.clone())]),
            ),
            (
                "mixed read errors",
                NoticeContent::ReadErrors(vec![
                    ("a.txt".to_string(), not_found.clone()),
                    ("big.bin".to_string(), too_large_error.clone()),
                ]),
            ),
            ("read error", NoticeContent::ReadError(not_found.clone())),
            (
                "reload error",
                NoticeContent::ReloadError(not_found.clone()),
            ),
            (
                "save error",
                NoticeContent::SaveError(SaveError::ReadOnly(path.clone())),
            ),
            (
                "save as retargeted",
                NoticeContent::SaveAsRetargeted {
                    name: "chosen.txt".to_string(),
                },
            ),
            ("file dialog error", NoticeContent::FileDialogError),
            ("drop folders", NoticeContent::DropFolders { count: 3 }),
            (
                "drop too many",
                NoticeContent::DropTooMany {
                    total_files: 24,
                    max: 20,
                },
            ),
            (
                "defaults removed",
                NoticeContent::DefaultsOutcome(Key::DefaultsRemoved),
            ),
            (
                "defaults error",
                NoticeContent::DefaultsOutcome(Key::DefaultsError),
            ),
            (
                "defaults manual",
                NoticeContent::DefaultsOutcome(Key::DefaultsManual),
            ),
            (
                "defaults isolated",
                NoticeContent::DefaultsOutcome(Key::DefaultsIsolated),
            ),
        ];
        // Every structured notice renders non-empty text in every supported
        // language.
        for &language in &Language::ALL {
            for (label, content) in &cases {
                assert!(
                    !notice_title(content, language).trim().is_empty(),
                    "{label} {language:?}: empty title"
                );
                assert!(
                    !notice_message(content, language).trim().is_empty(),
                    "{label} {language:?}: empty message"
                );
            }
        }

        // Representative translations differ from English and match the i18n
        // helpers for the same structured data.
        let translated = [Language::Ru, Language::DeDe, Language::ZhHans, Language::Ar];
        for language in [
            Language::En,
            Language::Ru,
            Language::DeDe,
            Language::ZhHans,
            Language::Ar,
        ] {
            let single = &cases[0].1;
            assert_eq!(
                notice_title(single, language),
                i18n::text(language, Key::ErrorOpenTitle)
            );
            assert_eq!(
                notice_message(single, language),
                i18n::read_error_message(language, &not_found)
            );

            let all_too_large = &cases[1].1;
            assert_eq!(
                notice_title(all_too_large, language),
                i18n::text(language, Key::ErrorTooLargeTitle)
            );
            assert!(notice_message(all_too_large, language).contains("big.bin"));

            let mixed = &cases[2].1;
            assert_eq!(
                notice_title(mixed, language),
                i18n::text(language, Key::ErrorOpenTitle)
            );
            let mixed_message = notice_message(mixed, language);
            assert!(mixed_message.contains("a.txt: ") && mixed_message.contains("big.bin: "));
            assert!(mixed_message.contains("\n\n"));

            assert_eq!(
                notice_title(&cases[3].1, language),
                i18n::text(language, Key::ErrorOpenTitle)
            );
            assert_eq!(
                notice_title(&NoticeContent::ReadError(too_large_error.clone()), language),
                i18n::text(language, Key::ErrorTooLargeTitle)
            );
            assert_eq!(
                notice_title(&cases[4].1, language),
                i18n::text(language, Key::ErrorReloadTitle)
            );
            assert_eq!(
                notice_title(
                    &NoticeContent::ReloadError(too_large_error.clone()),
                    language
                ),
                i18n::text(language, Key::ErrorTooLargeTitle)
            );
            assert_eq!(
                notice_message(&cases[4].1, language),
                i18n::read_error_message(language, &not_found)
            );

            assert_eq!(
                notice_title(&cases[5].1, language),
                i18n::text(language, Key::ErrorSaveTitle)
            );
            assert_eq!(
                notice_message(&cases[5].1, language),
                i18n::save_error_message(language, &SaveError::ReadOnly(path.clone()))
            );
            assert!(notice_message(&cases[5].1, language).contains("a.txt"));

            assert_eq!(
                notice_title(&cases[6].1, language),
                i18n::text(language, Key::ErrorSaveTitle)
            );
            assert_eq!(
                notice_message(&cases[6].1, language),
                i18n::save_as_retargeted_message(language, "chosen.txt")
            );

            assert_eq!(
                notice_title(&cases[7].1, language),
                i18n::text(language, Key::FileDialogErrorTitle)
            );
            assert_eq!(
                notice_message(&cases[7].1, language),
                i18n::text(language, Key::FileDialogErrorMessage)
            );

            assert_eq!(
                notice_title(&cases[8].1, language),
                i18n::text(language, Key::DropFoldersTitle)
            );
            let folders = notice_message(&cases[8].1, language);
            assert_eq!(folders, i18n::drop_folders_message(language, 3));
            assert!(folders.contains('3'));

            assert_eq!(
                notice_title(&cases[9].1, language),
                i18n::text(language, Key::DropTooManyTitle)
            );
            let too_many = notice_message(&cases[9].1, language);
            assert_eq!(too_many, i18n::drop_too_many_message(language, 24, 20));
            assert!(too_many.contains("24") && too_many.contains("20"));

            for (label, content) in &cases[10..] {
                assert_eq!(
                    notice_title(content, language),
                    i18n::text(language, Key::TextDefaults),
                    "{label}"
                );
                if let NoticeContent::DefaultsOutcome(key) = content {
                    assert_eq!(
                        notice_message(content, language),
                        i18n::text(language, *key)
                    );
                }
            }
        }
        for index in [0, 4, 5, 6, 7, 8, 9] {
            let (label, content) = (&cases[index].0, &cases[index].1);
            let en_title = notice_title(content, Language::En);
            let en_message = notice_message(content, Language::En);
            for language in translated {
                assert_ne!(
                    notice_title(content, language),
                    en_title,
                    "{label} {language:?}: title must be translated"
                );
                assert_ne!(
                    notice_message(content, language),
                    en_message,
                    "{label} {language:?}: message must be translated"
                );
            }
        }
        for (label, content) in &cases[10..] {
            let en_message = notice_message(content, Language::En);
            for language in translated {
                assert_ne!(
                    notice_message(content, language),
                    en_message,
                    "{label} {language:?}: message must be translated"
                );
            }
        }
    }

    #[test]
    fn structured_notice_content_renders_per_language_without_mutating_state() {
        // The dialog/notice keeps only structured data; switching the
        // interface language changes the rendered text but never the state.
        let notice = NoticeContent::DropFolders { count: 3 };
        let snapshot = notice.clone();
        let ru_first = (
            notice_title(&notice, Language::Ru).to_string(),
            notice_message(&notice, Language::Ru),
        );
        let de = (
            notice_title(&notice, Language::DeDe).to_string(),
            notice_message(&notice, Language::DeDe),
        );
        let zh = (
            notice_title(&notice, Language::ZhHans).to_string(),
            notice_message(&notice, Language::ZhHans),
        );
        let ar = (
            notice_title(&notice, Language::Ar).to_string(),
            notice_message(&notice, Language::Ar),
        );
        let ru_second = (
            notice_title(&notice, Language::Ru).to_string(),
            notice_message(&notice, Language::Ru),
        );
        assert_eq!(ru_first, ru_second);
        assert_ne!(ru_first, de);
        assert_ne!(ru_first, zh);
        assert_ne!(ru_first, ar);
        assert_ne!(de, zh);
        assert_eq!(notice, snapshot);
    }

    #[test]
    fn recovery_snapshot_names_use_file_name_or_localized_unsaved_label() {
        assert_eq!(
            recovery_snapshot_name(Language::En, Some(r"C:\Notes\список.txt")),
            "список.txt"
        );
        assert_eq!(
            recovery_snapshot_name(Language::En, None),
            "Unsaved document"
        );
        assert_eq!(
            recovery_snapshot_name(Language::Ru, None),
            "Несохранённый документ"
        );
    }

    fn test_menu_item(label: &str, action: MenuAction, disabled: bool) -> MenuRow {
        MenuRow::Item {
            label: label.to_string(),
            shortcut: None,
            action,
            checkable: false,
            checked: false,
            disabled,
        }
    }

    #[test]
    fn menu_row_navigation_skips_non_actionable_rows_and_wraps() {
        let rows = vec![
            MenuRow::Section("section"),
            test_menu_item("new", MenuAction::FileNew, false),
            MenuRow::Separator,
            test_menu_item("disabled", MenuAction::FileOpen, true),
            test_menu_item("save", MenuAction::FileSave, false),
            MenuRow::Separator,
        ];
        // From no highlight: forward starts at the first actionable row and
        // backward at the last one.
        assert_eq!(next_menu_row(&rows, None, true), Some(1));
        assert_eq!(next_menu_row(&rows, None, false), Some(4));
        // Forward skips separators and disabled rows, wrapping at the end.
        assert_eq!(next_menu_row(&rows, Some(1), true), Some(4));
        assert_eq!(next_menu_row(&rows, Some(4), true), Some(1));
        // Backward skips and wraps the same way.
        assert_eq!(next_menu_row(&rows, Some(4), false), Some(1));
        assert_eq!(next_menu_row(&rows, Some(1), false), Some(4));
        // Stale non-actionable current positions scan to a valid row.
        assert_eq!(next_menu_row(&rows, Some(2), true), Some(4));
        assert_eq!(next_menu_row(&rows, Some(2), false), Some(1));
        // A single actionable row keeps the highlight on itself.
        let single = vec![
            MenuRow::Separator,
            test_menu_item("only", MenuAction::About, false),
            MenuRow::Separator,
        ];
        assert_eq!(next_menu_row(&single, None, true), Some(1));
        assert_eq!(next_menu_row(&single, Some(1), true), Some(1));
        assert_eq!(next_menu_row(&single, Some(1), false), Some(1));
        // No actionable rows.
        let none = vec![
            MenuRow::Section("section"),
            test_menu_item("off", MenuAction::FileExit, true),
        ];
        assert_eq!(next_menu_row(&none, None, true), None);
        assert_eq!(next_menu_row(&none, Some(1), true), None);
        assert_eq!(next_menu_row(&[], None, true), None);
        // Activation re-checks the enabled state and ignores non-items.
        assert_eq!(menu_row_action(&rows, 1), Some(MenuAction::FileNew));
        assert_eq!(menu_row_action(&rows, 3), None);
        assert_eq!(menu_row_action(&rows, 2), None);
        assert_eq!(menu_row_action(&rows, 99), None);
        // Enter/Space on a mouse-opened menu (no highlight) activates the
        // first actionable row; highlighted non-actionable rows stay inert.
        assert_eq!(menu_activation_index(&rows, None), Some(1));
        assert_eq!(menu_activation_index(&rows, Some(1)), Some(1));
        assert_eq!(menu_activation_index(&rows, Some(4)), Some(4));
        assert_eq!(menu_activation_index(&rows, Some(0)), None);
        assert_eq!(menu_activation_index(&rows, Some(2)), None);
        assert_eq!(menu_activation_index(&rows, Some(3)), None);
        assert_eq!(menu_activation_index(&rows, Some(99)), None);
        assert_eq!(menu_activation_index(&none, None), None);
    }

    #[test]
    fn menu_activation_refocuses_only_without_dialog_or_picker() {
        assert!(menu_activation_should_refocus_editor(true, false, false));
        assert!(!menu_activation_should_refocus_editor(false, false, false));
        assert!(!menu_activation_should_refocus_editor(true, true, false));
        assert!(!menu_activation_should_refocus_editor(true, false, true));
        assert!(!menu_activation_should_refocus_editor(false, true, true));
    }

    #[test]
    fn menu_kind_cycle_and_toggle_wrap() {
        assert_eq!(adjacent_menu_kind(MenuKind::File, true), MenuKind::Edit);
        assert_eq!(adjacent_menu_kind(MenuKind::Edit, true), MenuKind::View);
        assert_eq!(adjacent_menu_kind(MenuKind::View, true), MenuKind::Settings);
        assert_eq!(adjacent_menu_kind(MenuKind::Settings, true), MenuKind::File);
        assert_eq!(
            adjacent_menu_kind(MenuKind::File, false),
            MenuKind::Settings
        );
        assert_eq!(
            adjacent_menu_kind(MenuKind::Settings, false),
            MenuKind::View
        );
        assert_eq!(toggle_menu_kind(None, MenuKind::View), Some(MenuKind::View));
        assert_eq!(toggle_menu_kind(Some(MenuKind::View), MenuKind::View), None);
        assert_eq!(
            toggle_menu_kind(Some(MenuKind::View), MenuKind::Edit),
            Some(MenuKind::Edit)
        );
    }

    #[test]
    fn recovery_focus_step_cycles_enabled_controls_and_clamps() {
        use RecoveryControl::*;
        assert_eq!(RECOVERY_CONTROLS, [Restore, Delete, Refresh, Close]);
        assert!(recovery_control_enabled(Refresh, false));
        assert!(recovery_control_enabled(Close, false));
        assert!(!recovery_control_enabled(Restore, false));
        assert!(!recovery_control_enabled(Delete, false));
        assert!(recovery_control_enabled(Restore, true));
        assert!(recovery_control_enabled(Delete, true));

        // With a dead selection the row list (None) is part of the cycle:
        // None -> Restore -> Delete -> Refresh -> Close -> None, both ways.
        assert_eq!(recovery_focus_step(None, true, true), Some(Restore));
        assert_eq!(recovery_focus_step(None, false, true), Some(Close));
        assert_eq!(recovery_focus_step(Some(Restore), true, true), Some(Delete));
        assert_eq!(recovery_focus_step(Some(Delete), true, true), Some(Refresh));
        assert_eq!(recovery_focus_step(Some(Refresh), true, true), Some(Close));
        assert_eq!(recovery_focus_step(Some(Close), true, true), None);
        assert_eq!(recovery_focus_step(Some(Close), false, true), Some(Refresh));
        assert_eq!(
            recovery_focus_step(Some(Refresh), false, true),
            Some(Delete)
        );
        assert_eq!(
            recovery_focus_step(Some(Delete), false, true),
            Some(Restore)
        );
        assert_eq!(recovery_focus_step(Some(Restore), false, true), None);
        // Without a dead selection the row list and Restore/Delete are
        // skipped; Refresh and Close cycle in both directions.
        assert_eq!(recovery_focus_step(None, true, false), Some(Refresh));
        assert_eq!(recovery_focus_step(None, false, false), Some(Close));
        assert_eq!(recovery_focus_step(Some(Refresh), true, false), Some(Close));
        assert_eq!(recovery_focus_step(Some(Close), true, false), Some(Refresh));
        assert_eq!(
            recovery_focus_step(Some(Refresh), false, false),
            Some(Close)
        );
        assert_eq!(
            recovery_focus_step(Some(Close), false, false),
            Some(Refresh)
        );
        // A disabled current control moves to the next/previous enabled one.
        assert_eq!(
            recovery_focus_step(Some(Restore), true, false),
            Some(Refresh)
        );
        assert_eq!(
            recovery_focus_step(Some(Restore), false, false),
            Some(Close)
        );
        assert_eq!(
            recovery_focus_step(Some(Delete), true, false),
            Some(Refresh)
        );
        assert_eq!(recovery_focus_step(Some(Delete), false, false), Some(Close));

        // Clamping clears Restore/Delete when the dead selection goes away.
        assert_eq!(recovery_focus_clamped(Some(Restore), true), Some(Restore));
        assert_eq!(recovery_focus_clamped(Some(Delete), true), Some(Delete));
        assert_eq!(recovery_focus_clamped(Some(Delete), false), None);
        assert_eq!(recovery_focus_clamped(Some(Restore), false), None);
        assert_eq!(recovery_focus_clamped(Some(Refresh), false), Some(Refresh));
        assert_eq!(recovery_focus_clamped(Some(Close), false), Some(Close));
        assert_eq!(recovery_focus_clamped(None, true), None);
    }

    #[test]
    fn recovery_manager_state_clamps_focus_after_selection_loss() {
        let dir = Path::new(r"C:\r");
        let dead =
            recovery::manager_snapshots(vec![snapshot_record(10, 1, 500)], dir, 99, |_| false);
        let mut state = RecoveryManagerState {
            entries: dead,
            selected: Some(0),
            error: None,
            stack_start: 0,
            focus: Some(RecoveryControl::Delete),
        };
        assert!(state.has_dead_selection());
        state.focus = recovery_focus_clamped(state.focus, state.has_dead_selection());
        assert_eq!(state.focus, Some(RecoveryControl::Delete));
        // Deleting the only dead row clears the selection and the focus.
        state.selected = None;
        assert!(!state.has_dead_selection());
        state.focus = recovery_focus_clamped(state.focus, state.has_dead_selection());
        assert_eq!(state.focus, None);
        // From the clamped row list, Tab re-enters the control cycle.
        state.focus = recovery_focus_step(state.focus, true, state.has_dead_selection());
        assert_eq!(state.focus, Some(RecoveryControl::Refresh));
        // Refresh/Close focus survives a lost selection.
        let live =
            recovery::manager_snapshots(vec![snapshot_record(10, 1, 500)], dir, 99, |_| true);
        let mut state = RecoveryManagerState {
            entries: live,
            selected: None,
            error: None,
            stack_start: 0,
            focus: Some(RecoveryControl::Refresh),
        };
        assert!(!state.has_dead_selection());
        state.focus = recovery_focus_clamped(state.focus, state.has_dead_selection());
        assert_eq!(state.focus, Some(RecoveryControl::Refresh));
    }

    #[test]
    fn font_focus_cycles_follow_mode_limits_and_empty_list() {
        use FontControl::*;
        assert_eq!(font_controls(false), &FONT_FOLLOW_CONTROLS[..]);
        assert_eq!(font_controls(true), &FONT_CUSTOM_CONTROLS[..]);
        let min = fonts::DIALOG_MIN_SIZE;
        let max = fonts::DIALOG_MAX_SIZE;
        let mid = min + 1;
        assert!(mid < max);

        // Follow mode cycles Cancel <-> Apply in both directions.
        assert_eq!(
            font_focus_step(Cancel, true, false, false, mid, true),
            Apply
        );
        assert_eq!(
            font_focus_step(Apply, true, false, false, mid, true),
            Cancel
        );
        assert_eq!(
            font_focus_step(Cancel, false, false, false, mid, true),
            Apply
        );

        // Custom mode order: Filter -> FontList -> SizeMinus -> SizePlus ->
        // Cancel -> Apply -> Filter, and the reverse backwards.
        let cycle = [
            (Filter, FontList),
            (FontList, SizeMinus),
            (SizeMinus, SizePlus),
            (SizePlus, Cancel),
            (Cancel, Apply),
            (Apply, Filter),
        ];
        for (from, to) in cycle {
            assert_eq!(
                font_focus_step(from, true, true, true, mid, true),
                to,
                "forward from {from:?}"
            );
            assert_eq!(
                font_focus_step(to, false, true, true, mid, true),
                from,
                "backward from {to:?}"
            );
        }

        // Size bounds disable the matching stepper.
        assert_eq!(
            font_focus_step(FontList, true, true, true, min, true),
            SizePlus
        );
        assert_eq!(
            font_focus_step(SizeMinus, true, true, true, max, true),
            Cancel
        );
        assert_eq!(
            font_focus_step(Cancel, false, true, true, max, true),
            SizeMinus
        );
        // Empty font list disables FontList.
        assert_eq!(
            font_focus_step(Filter, true, true, false, mid, true),
            SizeMinus
        );
        // Disabled Apply is skipped going forward and backward.
        assert_eq!(
            font_focus_step(Cancel, true, true, true, mid, false),
            Filter
        );
        assert_eq!(
            font_focus_step(Filter, false, true, true, mid, false),
            Cancel
        );

        // Mode switch clears a custom-only focus and keeps shared controls.
        assert_eq!(font_focus_clamped(Filter, false, true, mid, true), Cancel);
        assert_eq!(font_focus_clamped(FontList, false, true, mid, true), Cancel);
        assert_eq!(
            font_focus_clamped(SizeMinus, false, true, mid, true),
            Cancel
        );
        assert_eq!(font_focus_clamped(SizePlus, false, true, mid, true), Cancel);
        assert_eq!(font_focus_clamped(Apply, false, false, mid, true), Apply);
        assert_eq!(font_focus_clamped(Cancel, false, false, mid, true), Cancel);
        assert_eq!(font_focus_clamped(Filter, true, true, mid, true), Filter);
        // An empty filter result disables FontList but keeps Filter usable.
        assert_eq!(font_focus_clamped(FontList, true, false, mid, true), Cancel);
        assert_eq!(
            font_focus_clamped(FontList, true, true, mid, true),
            FontList
        );
        assert_eq!(font_focus_clamped(Filter, true, false, mid, true), Filter);
        assert_eq!(font_focus_clamped(Apply, true, true, mid, false), Cancel);
        assert_eq!(font_focus_clamped(SizePlus, true, true, max, true), Cancel);

        assert!(!font_control_enabled(Filter, false, true, mid, true));
        assert!(font_control_enabled(Filter, true, false, mid, true));
        assert!(!font_control_enabled(FontList, true, false, mid, true));
        assert!(font_control_enabled(FontList, true, true, mid, true));
        assert!(!font_control_enabled(SizeMinus, true, true, min, true));
        assert!(font_control_enabled(SizeMinus, true, true, min + 1, true));
        assert!(!font_control_enabled(SizePlus, true, true, max, true));
        assert!(font_control_enabled(SizePlus, true, true, max - 1, true));
        assert!(!font_control_enabled(Apply, true, true, mid, false));
        assert!(font_control_enabled(Apply, true, true, mid, true));
        assert!(font_control_enabled(Cancel, false, false, mid, false));
    }

    #[test]
    fn root_escape_precedence_prefers_dialog_then_menu_then_find_then_notice() {
        assert_eq!(
            root_escape_target(true, true, true, true),
            EscapeTarget::Dialog
        );
        assert_eq!(
            root_escape_target(false, true, true, true),
            EscapeTarget::Menu
        );
        assert_eq!(
            root_escape_target(false, false, true, true),
            EscapeTarget::Find
        );
        assert_eq!(
            root_escape_target(false, false, false, true),
            EscapeTarget::Notice
        );
        assert_eq!(
            root_escape_target(false, false, false, false),
            EscapeTarget::None
        );
        assert_eq!(
            root_escape_target(true, false, false, false),
            EscapeTarget::Dialog
        );
        assert_eq!(
            root_escape_target(false, true, false, false),
            EscapeTarget::Menu
        );
        assert_eq!(
            root_escape_target(false, false, true, false),
            EscapeTarget::Find
        );
    }
}
