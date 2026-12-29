//! Main window state, menus, dialogs, and the file workflow.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::{
    App, AppContext as _, Bounds, Context, Entity, FocusHandle, KeyBinding, Subscription,
    TitlebarOptions, Window, WindowBounds, WindowOptions, actions, prelude::*, px, size,
};
use gpui_component::input::{Copy, Cut, InputEvent, Paste, Redo, SelectAll, TextareaState, Undo};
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
use crate::i18n::{self, Key, Language};
use crate::look::{self, LookColor, LookEvent, LookWatcher};
use crate::materials::{Materials, PollOutcome, hwnd_of};
use crate::recovery::{self, RecoveryRecord};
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

const TOPBAR_HEIGHT: f32 = 40.0;
const STATUSBAR_HEIGHT: f32 = 28.0;
const BASE_UI_SIZE: f32 = 12.5;
const BASE_EDITOR_SIZE: f32 = 15.0;
const CAPTION_BUTTON_WIDTH: f32 = 46.0;
const LOOK_POLL_INTERVAL: Duration = Duration::from_millis(500);
const RECOVERY_DEBOUNCE: Duration = Duration::from_millis(900);
const RECOVERY_MAX_INTERVAL: Duration = Duration::from_millis(2000);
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
        DismissMenu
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
        KeyBinding::new("escape", DismissMenu, Some(ROOT_CONTEXT)),
        KeyBinding::new("enter", DialogConfirm, Some(DIALOG_CONTEXT)),
        KeyBinding::new("escape", DialogCancel, Some(DIALOG_CONTEXT)),
        KeyBinding::new("up", DialogUp, Some(DIALOG_CONTEXT)),
        KeyBinding::new("down", DialogDown, Some(DIALOG_CONTEXT)),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuAction {
    FileNew,
    FileOpen,
    FileSave,
    FileSaveAs,
    FileSaveWithEncoding,
    FileSaveAsUtf8,
    FileReopenWithEncoding,
    FileExit,
    EditUndo,
    EditRedo,
    EditCut,
    EditCopy,
    EditPaste,
    EditSelectAll,
    ToggleWordWrap,
    AppearanceFollowRustyFiles,
    AppearanceLocal(ThemeSetting),
    #[cfg(windows)]
    TextDefaults,
    About,
}

enum MenuRow {
    Item {
        label: &'static str,
        shortcut: Option<&'static str>,
        action: MenuAction,
        checkable: bool,
        checked: bool,
    },
    Separator,
    Section(&'static str),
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
        title: String,
        message: String,
    },
    Message {
        title: String,
        message: String,
    },
    Recovered {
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

/// One open document tab. The editor entity stays alive (and preserves its
/// cursor, selection, scroll position and undo history) while the tab is
/// inactive; only the active tab is rendered.
struct Tab {
    id: TabId,
    editor: Entity<TextareaState>,
    document: Document,
    modified: bool,
    recovery: RecoveryState,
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
    recoverable: Option<RecoveryRecord>,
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
    picker_busy: bool,
    settings: Settings,
    startup: StartupOptions,
    appearance: ResolvedAppearance,
    fonts: Fonts,
    language: Language,
    system_accent: Option<LookColor>,
    materials: Materials,
    glass_poll_generation: Option<u32>,
    look: LookWatcher,
    recovery_dir: Option<PathBuf>,
    recovery_stale_cleanup_failed: bool,
    /// Snapshot files whose removal failed when their tab was closed. They are
    /// kept here so cleanup stays retried after the tab itself is gone.
    orphan_snapshot_paths: Vec<PathBuf>,
    /// Handoff source snapshots whose checked removal failed when their tab
    /// was closed. They are kept here so cleanup stays retried after the tab
    /// itself is gone.
    orphan_sources: Vec<RecoveryRecord>,
    recovery_offered_error: Option<RecoveryDialogError>,
    root_focus: FocusHandle,
    dialog_focus: FocusHandle,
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
            picker_busy: false,
            settings: state.settings,
            startup: state.startup,
            appearance: state.appearance,
            fonts: state.fonts,
            language: state.language,
            system_accent: state.system_accent,
            materials,
            glass_poll_generation: None,
            look: state.watcher,
            recovery_dir: state.recovery_dir,
            recovery_stale_cleanup_failed: state.recovery_cleanup_failed,
            orphan_snapshot_paths: Vec::new(),
            orphan_sources: Vec::new(),
            recovery_offered_error: None,
            root_focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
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

        let startup_paths = this.startup.paths.clone();
        if !startup_paths.is_empty() {
            this.open_paths(&startup_paths, true, window, cx);
        } else if let Some(record) = state.recoverable {
            this.open_dialog(Dialog::Recovered { record }, window, cx);
        } else {
            this.refocus_editor(window, cx);
        }

        this.sync_window_title(window);
        let palette = this.palette();
        theme::apply_component_theme(cx, &palette, &this.fonts);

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
    /// system state and command-line request. Does nothing when the result is
    /// identical, so unchanged `look.json` content never repaints the window.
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
        if next == self.appearance {
            return;
        }
        let font_changed = next.font != self.appearance.font;
        self.appearance = next;
        self.language = i18n::resolve_language(
            self.appearance.language_request.as_deref(),
            i18n::system_language(),
        );
        if font_changed {
            self.fonts = theme::resolve_fonts(cx, Some(&self.appearance.font));
        }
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
        let palette = self.palette();
        theme::apply_component_theme(cx, &palette, &self.fonts);
        self.sync_window_title(window);
        self.ensure_active_tab_visible(window);
        cx.notify();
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
                        theme::apply_component_theme(cx, &palette, &this.fonts);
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
        subscriptions.push(cx.observe_in(&editor, window, move |this, _, window, cx| {
            if this.active == id {
                this.sync_window_title(window);
            }
            cx.notify();
        }));
        self.tabs.push(Tab {
            id,
            editor,
            document: Document::untitled(),
            modified: false,
            recovery: RecoveryState::new(),
            load: None,
            large_doc: false,
            wrap_forced_off: false,
            soft_wrap: wrap,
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
        cx.notify();
    }

    fn tab_clicked(&mut self, tab_id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() || self.tab(tab_id).is_none() {
            return;
        }
        if self.active == tab_id {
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
                let (document, text) = Self::document_from_loaded(path, loaded);
                self.apply_loaded_to_tab(tab_id, document, &text, window, cx);
                if self.active == tab_id {
                    self.ensure_active_tab_visible(window);
                    self.sync_window_title(window);
                    self.refocus_editor(window, cx);
                }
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
        if batch.errors.is_empty() {
            self.refocus_editor(window, cx);
            cx.notify();
            return;
        }
        let title = i18n::text(self.language, Key::ErrorOpenTitle).to_string();
        let message = open_error_message(self.language, &batch.errors);
        if batch.startup && !batch.opened_any {
            self.open_dialog(Dialog::StartupOpenError { title, message }, window, cx);
        } else {
            self.open_dialog(Dialog::Message { title, message }, window, cx);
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

    fn restore_recovered(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.dialog, Some(Dialog::Recovered { .. })) {
            return;
        }
        let Some(dir) = self.recovery_dir.clone() else {
            self.recovery_offered_error = Some(RecoveryDialogError::RestoreFailed);
            cx.notify();
            return;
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
            self.recovery_offered_error = Some(RecoveryDialogError::RestoreFailed);
            cx.notify();
            return;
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
                self.recovery_offered_error = Some(RecoveryDialogError::RestoreFailed);
                cx.notify();
                return;
            }
        };
        self.cancel_recovery_timers(target);
        self.recovery_offered_error = None;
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
        self.dialog = None;
        self.open_menu = None;
        self.ensure_active_tab_visible(window);
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        if modified {
            self.schedule_recovery(target, cx);
        }
        cx.notify();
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
        self.open_menu = None;
        self.dialog = Some(dialog);
        window.focus(&self.dialog_focus, cx);
        cx.notify();
    }

    fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.dialog.take() {
            if matches!(dialog, Dialog::StartupOpenError { .. }) {
                self.finish_window_close(window);
                return;
            }
            if matches!(dialog, Dialog::Recovered { .. }) {
                // "Not Now" / Escape keeps the snapshot and hides any error.
                self.recovery_offered_error = None;
            }
            self.refocus_editor(window, cx);
            cx.notify();
            // A dialog that was open while a background load finished pauses
            // the open queue; resume it once the dialog is gone.
            self.continue_open_queue_after_load(window, cx);
        }
    }

    fn cancel_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dialog(window, cx);
    }

    fn show_error(
        &mut self,
        title: &str,
        message: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_dialog(
            Dialog::Message {
                title: title.to_string(),
                message,
            },
            window,
            cx,
        );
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
        let title = i18n::text(self.language, Key::FileDialogErrorTitle).to_string();
        let message = i18n::text(self.language, Key::FileDialogErrorMessage).to_string();
        self.show_error(&title, message, window, cx);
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
        let (current_encoding, line_ending) = match self.tab(tab_id) {
            Some(tab) => (tab.document.encoding, tab.document.line_ending),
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
                if self.active == tab_id {
                    self.sync_window_title(window);
                }
                self.ensure_active_tab_visible(window);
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
                let title = i18n::text(self.language, Key::ErrorSaveTitle).to_string();
                let name = error_file_label(&path);
                let message = i18n::save_as_retargeted_message(self.language, &name);
                self.show_error(&title, message, window, cx);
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
            let title = i18n::text(self.language, Key::ErrorSaveTitle).to_string();
            let message = i18n::save_error_message(self.language, &error);
            self.show_error(&title, message, window, cx);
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
                let title = i18n::text(self.language, Key::ErrorReloadTitle).to_string();
                let message = i18n::read_error_message(self.language, &error);
                self.show_error(&title, message, window, cx);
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
                let title = i18n::text(self.language, Key::ErrorOpenTitle).to_string();
                let message = i18n::read_error_message(self.language, &error);
                self.show_error(&title, message, window, cx);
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
            self.finish_window_close(window);
            return;
        }
        self.ensure_active_tab_visible(window);
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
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
            self.finish_window_close(window);
        } else {
            self.ensure_active_tab_visible(window);
            self.sync_window_title(window);
            self.refocus_editor(window, cx);
            cx.notify();
            self.continue_open_queue_after_load(window, cx);
        }
    }

    fn finish_window_close(&mut self, window: &mut Window) {
        self.closing = true;
        self.cancel_all_loads();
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
            // clean/loading tabs closes immediately; cancel their reads.
            self.closing = true;
            self.cancel_all_loads();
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
            Some(Dialog::AmbiguousEncoding { .. }) => self.confirm_ambiguous_current(window, cx),
            Some(Dialog::EncodingChooser {
                tab,
                mode,
                selected,
            }) => self.encoding_chooser_confirm(tab, mode, selected, window, cx),
            Some(Dialog::ConvertConfirm { tab, target, .. }) => {
                self.convert_confirm_save(tab, target, window, cx)
            }
            Some(Dialog::Unrepresentable { .. }) => self.close_dialog(window, cx),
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

    /// Moves the highlighted choice in dialogs that carry a selectable list.
    /// Ambiguous-encoding dialogs start with no selection; Up/Down selects the
    /// last/first candidate, so keyboard users can open without a mouse.
    fn move_dialog_selection(&mut self, down: bool, cx: &mut Context<Self>) {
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

    fn toggle_menu(&mut self, kind: MenuKind, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        if self.open_menu == Some(kind) {
            self.dismiss_menu(window, cx);
            return;
        }
        self.open_menu = Some(kind);
        // Move keyboard focus away from the text so typing cannot edit the
        // document behind an open menu.
        window.focus(&self.root_focus, cx);
        cx.notify();
    }

    fn dismiss_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_menu.take().is_some() {
            if self.dialog.is_none() && !self.picker_busy {
                self.refocus_editor(window, cx);
            }
            cx.notify();
        }
    }

    fn on_dismiss_menu(&mut self, _: &DismissMenu, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_none() {
            self.dismiss_menu(window, cx);
        }
    }

    fn activate_menu(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            self.open_menu = None;
            return;
        }
        self.open_menu = None;

        match action {
            MenuAction::FileNew => self.new_document(window, cx),
            MenuAction::FileOpen => self.begin_open_dialog(window, cx),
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
            MenuAction::FileExit => self.request_close_window(window, cx),
            MenuAction::EditUndo => self.dispatch_editor_action(Box::new(Undo), window, cx),
            MenuAction::EditRedo => self.dispatch_editor_action(Box::new(Redo), window, cx),
            MenuAction::EditCut => self.dispatch_editor_action(Box::new(Cut), window, cx),
            MenuAction::EditCopy => self.dispatch_editor_action(Box::new(Copy), window, cx),
            MenuAction::EditPaste => self.dispatch_editor_action(Box::new(Paste), window, cx),
            MenuAction::EditSelectAll => {
                self.dispatch_editor_action(Box::new(SelectAll), window, cx);
            }
            MenuAction::ToggleWordWrap => self.toggle_word_wrap(window, cx),
            MenuAction::AppearanceFollowRustyFiles => {
                self.set_appearance_option(AppearanceMode::FollowRustyFiles, None, window, cx)
            }
            MenuAction::AppearanceLocal(theme) => {
                self.set_appearance_option(AppearanceMode::Local, Some(theme), window, cx)
            }
            #[cfg(windows)]
            MenuAction::TextDefaults => self.open_dialog(Dialog::TextDefaults, window, cx),
            MenuAction::About => self.open_dialog(Dialog::About, window, cx),
        }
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
                    let message = match result {
                        Err(_) if crate::associations::isolated() => Key::DefaultsIsolated,
                        Err(_) => Key::DefaultsError,
                        Ok(()) if remove => Key::DefaultsRemoved,
                        Ok(()) if !crate::associations::open_defaults() => Key::DefaultsManual,
                        Ok(()) => {
                            this.refocus_editor(window, cx);
                            return;
                        }
                    };
                    this.open_dialog(
                        Dialog::Message {
                            title: i18n::text(this.language, Key::TextDefaults).to_owned(),
                            message: i18n::text(this.language, message).to_owned(),
                        },
                        window,
                        cx,
                    );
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

    fn menu_rows(&self, kind: MenuKind) -> Vec<MenuRow> {
        let l = self.language;
        let item = |label, shortcut, action| MenuRow::Item {
            label,
            shortcut,
            action,
            checkable: false,
            checked: false,
        };
        match kind {
            MenuKind::File => vec![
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
                MenuRow::Separator,
                item(
                    i18n::text(l, Key::ItemSave),
                    Some("Ctrl+S"),
                    MenuAction::FileSave,
                ),
                item(
                    i18n::text(l, Key::ItemSaveAs),
                    Some("Ctrl+Shift+S"),
                    MenuAction::FileSaveAs,
                ),
                item(
                    i18n::text(l, Key::ItemSaveWithEncoding),
                    None,
                    MenuAction::FileSaveWithEncoding,
                ),
                item(
                    i18n::text(l, Key::ItemSaveAsUtf8),
                    None,
                    MenuAction::FileSaveAsUtf8,
                ),
                item(
                    i18n::text(l, Key::ItemReopenWithEncoding),
                    None,
                    MenuAction::FileReopenWithEncoding,
                ),
                MenuRow::Separator,
                item(
                    i18n::text(l, Key::ItemExit),
                    Some("Alt+F4"),
                    MenuAction::FileExit,
                ),
            ],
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
            ],
            MenuKind::View => vec![MenuRow::Item {
                label: i18n::text(l, Key::ItemWordWrap),
                shortcut: None,
                action: MenuAction::ToggleWordWrap,
                checkable: true,
                checked: self.settings.word_wrap,
            }],
            MenuKind::Settings => {
                let follow = self.settings.appearance == AppearanceMode::FollowRustyFiles;
                let local = self.settings.appearance == AppearanceMode::Local;
                let theme_item = |label, theme: ThemeSetting| MenuRow::Item {
                    label,
                    shortcut: None,
                    action: MenuAction::AppearanceLocal(theme),
                    checkable: true,
                    checked: local && self.settings.theme == theme,
                };
                vec![
                    MenuRow::Section(i18n::text(l, Key::SettingsAppearance)),
                    MenuRow::Item {
                        label: i18n::text(l, Key::SettingsFollow),
                        shortcut: None,
                        action: MenuAction::AppearanceFollowRustyFiles,
                        checkable: true,
                        checked: follow,
                    },
                    MenuRow::Separator,
                    MenuRow::Section(i18n::text(l, Key::SettingsLocalTheme)),
                    theme_item(i18n::text(l, Key::ThemeSystem), ThemeSetting::System),
                    theme_item(i18n::text(l, Key::ThemeLight), ThemeSetting::Light),
                    theme_item(i18n::text(l, Key::ThemeDark), ThemeSetting::Dark),
                    theme_item(i18n::text(l, Key::ThemeBlack), ThemeSetting::Black),
                    MenuRow::Separator,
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
    let recoverable = recovery_dir.as_deref().and_then(recovery::find_recoverable);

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
        let fonts = theme::resolve_fonts(cx, Some(&appearance.font));
        let language = i18n::resolve_language(
            appearance.language_request.as_deref(),
            i18n::system_language(),
        );
        let palette = Palette::new(&appearance, false, false);
        theme::apply_component_theme(cx, &palette, &fonts);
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
            recoverable: recoverable.clone(),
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
}
