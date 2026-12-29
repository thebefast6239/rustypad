//! Main window state, menus, dialogs, and the file workflow.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{
    App, AppContext as _, Bounds, Context, Entity, FocusHandle, KeyBinding, Subscription,
    TitlebarOptions, Window, WindowBounds, WindowOptions, actions, prelude::*, px, size,
};
use gpui_component::input::{Copy, Cut, InputEvent, Paste, Redo, SelectAll, TextareaState, Undo};
use gpui_platform::application;

use crate::assets::Assets;
use crate::cli::{StartupOptions, parse_startup_args};
use crate::document::Document;
use crate::file_dialog;
use crate::file_io::{
    ConflictKind, ReadFileError, SaveError, SaveExpectation, normalize_newlines, read_text_file,
    same_file_path, write_text_file,
};
use crate::i18n::{self, Key, Language};
use crate::look::{self, LookColor, LookEvent, LookWatcher};
use crate::materials::{Materials, PollOutcome, hwnd_of};
use crate::recovery::{self, RecoveryRecord};
use crate::settings::{AppearanceMode, Settings, ThemeSetting};
use crate::theme::{self, Fonts, Palette, ResolvedAppearance};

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

actions!(
    rustypad,
    [
        NewDocument,
        OpenDocument,
        SaveDocument,
        SaveDocumentAs,
        Quit,
        DialogConfirm,
        DialogCancel,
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
        KeyBinding::new("escape", DismissMenu, Some(ROOT_CONTEXT)),
        KeyBinding::new("enter", DialogConfirm, Some(DIALOG_CONTEXT)),
        KeyBinding::new("escape", DialogCancel, Some(DIALOG_CONTEXT)),
        // The editor engine binds Ctrl+Z and Ctrl+Y on Windows; add the other
        // common redo chord without replacing any of its navigation keys.
        KeyBinding::new("ctrl-shift-z", Redo, Some("Input")),
    ]
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
enum PendingAction {
    New,
    OpenPath(PathBuf),
    CloseWindow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Dialog {
    Unsaved {
        action: PendingAction,
    },
    Conflict {
        path: PathBuf,
        kind: ConflictKind,
        continuation: Option<PendingAction>,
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

/// Session state for local recovery snapshots.
struct RecoveryState {
    dir: Option<PathBuf>,
    session_stamp: u64,
    session_path: Option<PathBuf>,
    pending_source: Option<RecoveryRecord>,
    dirty: bool,
    trailing_seq: u64,
    max_seq: u64,
    max_armed: bool,
    write_failed: bool,
    cleanup_failed: bool,
    stale_cleanup_failed: bool,
    offered_error: Option<RecoveryDialogError>,
}

impl RecoveryState {
    fn new(dir: Option<PathBuf>, stale_cleanup_failed: bool) -> Self {
        Self {
            dir,
            session_stamp: recovery::new_session_stamp(),
            session_path: None,
            pending_source: None,
            dirty: false,
            trailing_seq: 0,
            max_seq: 0,
            max_armed: false,
            write_failed: false,
            cleanup_failed: false,
            stale_cleanup_failed,
            offered_error: None,
        }
    }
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
    editor: Entity<TextareaState>,
    document: Document,
    modified: bool,
    dialog: Option<Dialog>,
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
    recovery: RecoveryState,
    root_focus: FocusHandle,
    dialog_focus: FocusHandle,
    last_window_title: String,
    subscriptions: Vec<Subscription>,
}

impl Editor {
    fn new(window: &mut Window, cx: &mut Context<Self>, state: StartupState) -> Self {
        let wrap = state.settings.word_wrap;
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .soft_wrap(wrap)
                .indent_with_tab(true)
        });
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
            editor: editor.clone(),
            document: Document::untitled(),
            modified: false,
            dialog: None,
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
            recovery: RecoveryState::new(state.recovery_dir, state.recovery_cleanup_failed),
            root_focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
            last_window_title: String::new(),
            subscriptions: Vec::new(),
        };

        // Text changes update the modified marker, native window title and the
        // local recovery snapshot.
        this.subscriptions.push(cx.subscribe_in(
            &editor,
            window,
            |this, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    let text = state.read(cx).value().to_string();
                    this.modified = this.document.is_modified(&text);
                    this.sync_window_title(window);
                    if this.modified {
                        this.schedule_recovery(cx);
                    } else {
                        this.clear_recovery_sync();
                    }
                    cx.notify();
                }
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
                InputEvent::PressEnter { .. } => {}
            },
        ));

        // Cursor and selection movements re-render the status bar position.
        this.subscriptions
            .push(cx.observe_in(&editor, window, |this, _, window, cx| {
                this.sync_window_title(window);
                cx.notify();
            }));

        // Follow Windows' light/dark setting where the resolved theme depends
        // on it (standalone System, local System, or a look file without a
        // concrete theme).
        this.subscriptions
            .push(cx.observe_window_appearance(window, |this, window, cx| {
                this.recompute_appearance(window, cx);
            }));

        let startup_path = this.startup.path.clone();
        if let Some(path) = startup_path {
            if let Err(error) = this.try_load_path(&path, window, cx) {
                let title = i18n::text(this.language, Key::ErrorOpenTitle).to_string();
                let message = i18n::read_error_message(this.language, &error);
                this.open_dialog(Dialog::StartupOpenError { title, message }, window, cx);
            }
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

    // ------------------------------------------------------------ recovery

    fn cancel_recovery_timers(&mut self) {
        self.recovery.trailing_seq = self.recovery.trailing_seq.wrapping_add(1);
        self.recovery.max_seq = self.recovery.max_seq.wrapping_add(1);
        self.recovery.max_armed = false;
    }

    /// Marks the recovery snapshot dirty and (re)arms the 900 ms trailing
    /// debounce plus a single 2 s maximum-interval watchdog while typing
    /// continues without a pause.
    fn schedule_recovery(&mut self, cx: &mut Context<Self>) {
        if self.recovery.dir.is_none() {
            return;
        }
        self.recovery.dirty = true;
        self.recovery.trailing_seq = self.recovery.trailing_seq.wrapping_add(1);
        let trailing_seq = self.recovery.trailing_seq;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RECOVERY_DEBOUNCE).await;
            let _ = this.update(cx, |this, cx| {
                if this.recovery.trailing_seq == trailing_seq
                    && this.modified
                    && this.recovery.dirty
                    && this.recovery.dir.is_some()
                {
                    this.write_recovery_now(cx);
                }
            });
        })
        .detach();
        if !self.recovery.max_armed {
            self.recovery.max_armed = true;
            self.recovery.max_seq = self.recovery.max_seq.wrapping_add(1);
            let max_seq = self.recovery.max_seq;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(RECOVERY_MAX_INTERVAL).await;
                let _ = this.update(cx, |this, cx| {
                    if this.recovery.max_seq == max_seq {
                        this.recovery.max_armed = false;
                        if this.modified && this.recovery.dirty && this.recovery.dir.is_some() {
                            this.write_recovery_now(cx);
                        }
                    }
                });
            })
            .detach();
        }
    }

    fn recovery_record(&self, text: String) -> Option<RecoveryRecord> {
        if text.is_empty() {
            return None;
        }
        Some(RecoveryRecord::new(
            self.recovery.session_stamp,
            self.document
                .path
                .as_ref()
                .map(|path| path.display().to_string()),
            self.document.encoding,
            self.document.line_ending,
            text,
        ))
    }

    fn recovery_flags(&self) -> (bool, bool) {
        (self.recovery.write_failed, self.recovery.cleanup_failed)
    }

    /// Writes the current snapshot atomically without forcing it to disk;
    /// used by the debounce timers.
    fn write_recovery_now(&mut self, cx: &mut Context<Self>) -> bool {
        self.write_recovery_snapshot(cx, false)
    }

    /// Writes the current snapshot atomically with `sync_all`; used before
    /// any unsaved-changes prompt is shown.
    fn write_recovery_now_synced(&mut self, cx: &mut Context<Self>) -> bool {
        self.write_recovery_snapshot(cx, true)
    }

    fn write_recovery_snapshot(&mut self, cx: &mut Context<Self>, synced: bool) -> bool {
        let before = self.recovery_flags();
        let written = self.write_recovery_inner(cx, synced);
        if self.recovery_flags() != before {
            cx.notify();
        }
        written
    }

    fn write_recovery_inner(&mut self, cx: &mut Context<Self>, synced: bool) -> bool {
        let Some(dir) = self.recovery.dir.clone() else {
            return true;
        };
        let text = self.current_text(cx);
        let Some(record) = self.recovery_record(text) else {
            self.clear_recovery_sync();
            return true;
        };
        let result = if synced {
            recovery::write_record_synced(&dir, &record)
        } else {
            recovery::write_record(&dir, &record)
        };
        match result {
            Ok(path) => {
                self.recovery.session_path = Some(path);
                self.recovery.dirty = false;
                self.recovery.write_failed = false;
                if let Some(source) = self.recovery.pending_source.clone() {
                    match recovery::remove_record_checked(&dir, &source) {
                        Ok(_) => {
                            self.recovery.pending_source = None;
                            self.recovery.cleanup_failed = false;
                        }
                        Err(_) => {
                            self.recovery.cleanup_failed = true;
                        }
                    }
                }
                true
            }
            Err(_) => {
                // Keep any previous known-good snapshot path untouched and
                // leave the document dirty so the next change or prompt
                // retries the write.
                self.recovery.dirty = true;
                self.recovery.write_failed = true;
                false
            }
        }
    }

    /// Cancels pending recovery timers and synchronously flushes the latest
    /// snapshot. Returns `true` when the document is unmodified or a current
    /// snapshot file exists. Called before every unsaved-changes prompt.
    fn flush_recovery_sync(&mut self, cx: &mut Context<Self>) -> bool {
        self.cancel_recovery_timers();
        if !self.modified {
            return true;
        }
        // Also rewrite when the recorded snapshot file disappeared or was
        // replaced while the document was idle, so a forced termination during
        // the prompt cannot leave no snapshot on disk.
        if self.recovery.dirty
            || self.recovery.write_failed
            || self
                .recovery
                .session_path
                .as_deref()
                .is_none_or(|path| !path.is_file())
        {
            self.write_recovery_now_synced(cx)
        } else {
            true
        }
    }

    /// Cancels pending timers and removes only this session's snapshot and
    /// any pending handoff source snapshot. Removal failures stay tracked in
    /// `session_path`/`pending_source` and set `cleanup_failed`, so they are
    /// retried instead of being silently forgotten. The startup
    /// `stale_cleanup_failed` flag is left intact until the next launch retries
    /// stale-temp cleanup. Other snapshots in the shared folder are never
    /// touched.
    fn clear_recovery_sync(&mut self) {
        self.cancel_recovery_timers();
        self.recovery.dirty = false;
        self.recovery.write_failed = false;
        let mut cleanup_failed = false;
        if let Some(path) = self.recovery.session_path.take()
            && recovery::remove_record(&path).is_err()
        {
            self.recovery.session_path = Some(path);
            cleanup_failed = true;
        }
        if let Some(source) = self.recovery.pending_source.clone() {
            match self.recovery.dir.as_deref() {
                Some(dir) => match recovery::remove_record_checked(dir, &source) {
                    Ok(_) => self.recovery.pending_source = None,
                    Err(_) => cleanup_failed = true,
                },
                None => cleanup_failed = true,
            }
        }
        self.recovery.cleanup_failed = cleanup_failed;
    }

    fn restore_recovered(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dir) = self.recovery.dir.clone() else {
            self.recovery.offered_error = Some(RecoveryDialogError::RestoreFailed);
            cx.notify();
            return;
        };
        let new_record = RecoveryRecord::new(
            self.recovery.session_stamp,
            None,
            record.encoding,
            record.line_ending,
            record.text.clone(),
        );
        let handoff = match recovery::handoff_restore(&dir, &record, &new_record) {
            Ok(handoff) => handoff,
            Err(_) => {
                self.recovery.offered_error = Some(RecoveryDialogError::RestoreFailed);
                cx.notify();
                return;
            }
        };
        self.cancel_recovery_timers();
        self.recovery.offered_error = None;
        self.recovery.session_path = Some(handoff.new_path);
        self.recovery.pending_source = if handoff.source_removed {
            None
        } else {
            Some(record.clone())
        };
        self.recovery.dirty = false;
        self.recovery.write_failed = false;
        // A benign missing/changed source needs no warning; an I/O cleanup
        // error is surfaced now and retried on the next snapshot write.
        self.recovery.cleanup_failed = handoff.source_cleanup_error;
        self.dialog = None;
        self.open_menu = None;
        self.document = Document {
            path: None,
            encoding: record.encoding,
            line_ending: record.line_ending,
            saved_text: String::new(),
            disk: None,
        };
        let non_empty = !record.text.is_empty();
        self.modified = non_empty;
        self.editor
            .update(cx, |state, cx| state.set_value(record.text, window, cx));
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        if self.modified {
            self.schedule_recovery(cx);
        }
        cx.notify();
    }

    fn discard_recovered(
        &mut self,
        record: RecoveryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let removed = match self.recovery.dir.as_deref() {
            Some(dir) => recovery::remove_record_checked(dir, &record),
            None => Ok(false),
        };
        match removed {
            Ok(_) => {
                self.recovery.offered_error = None;
                self.dialog = None;
                self.refocus_editor(window, cx);
                cx.notify();
            }
            Err(_) => {
                self.recovery.offered_error = Some(RecoveryDialogError::DiscardFailed);
                cx.notify();
            }
        }
    }

    // ------------------------------------------------------------ basic helpers

    fn can_use_document_actions(&self) -> bool {
        self.dialog.is_none() && !self.picker_busy
    }

    fn refocus_editor(&self, window: &mut Window, cx: &mut App) {
        self.editor.update(cx, |state, cx| state.focus(window, cx));
    }

    fn document_display_name(&self) -> String {
        self.document
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(
                || i18n::text(self.language, Key::Untitled).to_string(),
                |name| name.to_string_lossy().into_owned(),
            )
    }

    fn sync_window_title(&mut self, window: &mut Window) {
        let title = format!(
            "{}{} - {APP_NAME}",
            if self.modified { "*" } else { "" },
            self.document_display_name()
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
                self.request_action(PendingAction::CloseWindow, window, cx);
                return;
            }
            if matches!(dialog, Dialog::Recovered { .. }) {
                // "Not Now" / Escape keeps the snapshot and hides any error.
                self.recovery.offered_error = None;
            }
            self.refocus_editor(window, cx);
            cx.notify();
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

    fn try_load_path(
        &mut self,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ReadFileError> {
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let loaded = read_text_file(&absolute)?;
        let document = Document::from_loaded(absolute, loaded);
        let text = document.saved_text.clone();

        self.clear_recovery_sync();
        self.document = document;
        self.modified = false;
        self.dialog = None;
        self.open_menu = None;
        self.editor
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        cx.notify();
        Ok(())
    }

    fn reset_to_untitled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_recovery_sync();
        self.document = Document::untitled();
        self.modified = false;
        self.dialog = None;
        self.open_menu = None;
        self.editor
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.sync_window_title(window);
        self.refocus_editor(window, cx);
        cx.notify();
    }

    fn request_action(
        &mut self,
        action: PendingAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker_busy || self.dialog.is_some() {
            return;
        }
        self.open_menu = None;
        if self.modified {
            // Flush the latest text before the prompt is shown so even a
            // forced termination during the dialog cannot lose it.
            let _ = self.flush_recovery_sync(cx);
            self.open_dialog(Dialog::Unsaved { action }, window, cx);
        } else {
            self.perform_action(action, window, cx);
        }
    }

    fn perform_action(
        &mut self,
        action: PendingAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PendingAction::New => self.reset_to_untitled(window, cx),
            PendingAction::OpenPath(path) => {
                if let Err(error) = self.try_load_path(&path, window, cx) {
                    let title = i18n::text(self.language, Key::ErrorOpenTitle).to_string();
                    let message = i18n::read_error_message(self.language, &error);
                    self.show_error(&title, message, window, cx);
                }
            }
            PendingAction::CloseWindow => {
                self.clear_recovery_sync();
                self.materials.shutdown();
                window.remove_window();
            }
        }
    }

    fn current_text(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    // ------------------------------------------------------------ file pickers

    fn begin_open_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker_busy || self.dialog.is_some() {
            return;
        }
        self.open_menu = None;
        self.picker_busy = true;
        let start_dir = self
            .document
            .path
            .as_ref()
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
                        Ok(Some(path)) => {
                            this.request_action(PendingAction::OpenPath(path), window, cx);
                        }
                        Ok(None) => {
                            this.refocus_editor(window, cx);
                            cx.notify();
                        }
                        Err(_) => this.show_file_dialog_error(window, cx),
                    }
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
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker_busy {
            return;
        }
        self.open_menu = None;
        self.dialog = None;
        self.picker_busy = true;

        let untitled_name = format!("{}.txt", i18n::text(self.language, Key::Untitled));
        let (suggested_name, start_dir) = match &self.document.path {
            Some(path) => {
                let name = path.file_name().map_or_else(
                    || untitled_name.clone(),
                    |name| name.to_string_lossy().into_owned(),
                );
                (name, path.parent().map(Path::to_path_buf))
            }
            None => (untitled_name, file_dialog::default_start_dir()),
        };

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
                        Ok(Some(path)) => this.save_to_chosen_path(path, continuation, window, cx),
                        Ok(None) => {
                            this.refocus_editor(window, cx);
                            cx.notify();
                        }
                        Err(_) => this.show_file_dialog_error(window, cx),
                    }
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
        if self.document.path.is_some() && self.document.disk.is_some() {
            self.save_current_path(continuation, window, cx);
        } else {
            self.begin_save_as(continuation, window, cx);
        }
    }

    fn save_current_path(
        &mut self,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(path), Some(fingerprint)) =
            (self.document.path.clone(), self.document.disk.clone())
        else {
            self.begin_save_as(continuation, window, cx);
            return;
        };
        self.write_path(
            path,
            SaveExpectation::Match(&fingerprint),
            continuation,
            window,
            cx,
        );
    }

    fn save_to_chosen_path(
        &mut self,
        path: PathBuf,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let absolute = std::path::absolute(&path).unwrap_or(path);
        if self.same_as_current_path(&absolute) && self.document.disk.is_some() {
            // Saving over the file this document came from still goes through
            // the external-change check.
            self.save_current_path(continuation, window, cx);
            return;
        }

        // The system Save As dialog already asked before choosing an existing
        // file. A brand-new path is protected against files appearing later.
        let expectation = if absolute.exists() {
            SaveExpectation::ConfirmedOverwrite
        } else {
            SaveExpectation::Absent
        };
        self.write_path(absolute, expectation, continuation, window, cx);
    }

    fn same_as_current_path(&self, candidate: &Path) -> bool {
        let Some(current) = &self.document.path else {
            return false;
        };
        same_file_path(current, candidate)
    }

    /// Whether `path` is the exact stored path of the open document. A
    /// retargeted link for any other path came from a Save As destination, so
    /// reloading it would replace the current document.
    fn is_open_document_path(&self, path: &Path) -> bool {
        self.document.path.as_deref() == Some(path)
    }

    fn write_path(
        &mut self,
        path: PathBuf,
        expectation: SaveExpectation<'_>,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self.current_text(cx);
        let saved_text = normalize_newlines(&text).into_owned();
        let encoding = self.document.encoding;
        let line_ending = self.document.line_ending;

        match write_text_file(&path, &text, line_ending, encoding, expectation) {
            Ok(fingerprint) => {
                self.document
                    .mark_saved(path, saved_text, encoding, fingerprint);
                self.modified = false;
                self.dialog = None;
                self.open_menu = None;
                self.clear_recovery_sync();
                self.sync_window_title(window);
                match continuation {
                    Some(action) => self.perform_action(action, window, cx),
                    None => {
                        self.refocus_editor(window, cx);
                        cx.notify();
                    }
                }
            }
            Err(error) => self.handle_save_error(path, error, continuation, window, cx),
        }
    }

    fn handle_save_error(
        &mut self,
        path: PathBuf,
        error: SaveError,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(kind) = error.conflict_kind() {
            if kind == ConflictKind::Retargeted && !self.is_open_document_path(&path) {
                // The chosen Save As link changed while saving. Reloading it
                // would load that link's target into the current document and
                // discard edits, so only report the error.
                let title = i18n::text(self.language, Key::ErrorSaveTitle).to_string();
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                );
                let message = i18n::save_as_retargeted_message(self.language, &name);
                self.show_error(&title, message, window, cx);
                return;
            }
            self.open_dialog(
                Dialog::Conflict {
                    path,
                    kind,
                    continuation,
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

    // ------------------------------------------------------------ dialog choices

    fn unsaved_save(&mut self, action: PendingAction, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = None;
        if self.document.path.is_some() && self.document.disk.is_some() {
            self.save_current_path(Some(action), window, cx);
        } else {
            self.begin_save_as(Some(action), window, cx);
        }
    }

    fn unsaved_discard(
        &mut self,
        action: PendingAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog = None;
        self.clear_recovery_sync();
        self.perform_action(action, window, cx);
    }

    fn conflict_overwrite(
        &mut self,
        path: PathBuf,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog = None;
        self.write_path(
            path,
            SaveExpectation::ConfirmedOverwrite,
            continuation,
            window,
            cx,
        );
    }

    fn conflict_reload(
        &mut self,
        path: PathBuf,
        continuation: Option<PendingAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dialog = None;
        match self.try_load_path(&path, window, cx) {
            Ok(()) => {
                if let Some(action) = continuation {
                    self.perform_action(action, window, cx);
                }
            }
            Err(error) => {
                let title = i18n::text(self.language, Key::ErrorReloadTitle).to_string();
                let message = i18n::read_error_message(self.language, &error);
                self.show_error(&title, message, window, cx);
            }
        }
    }

    // ------------------------------------------------------------ actions

    fn on_new_document(&mut self, _: &NewDocument, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.request_action(PendingAction::New, window, cx);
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
            self.begin_save_as(None, window, cx);
        }
    }

    fn on_quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        if self.can_use_document_actions() {
            self.request_action(PendingAction::CloseWindow, window, cx);
        }
    }

    fn dialog_confirm(&mut self, _: &DialogConfirm, window: &mut Window, cx: &mut Context<Self>) {
        match self.dialog.clone() {
            Some(Dialog::Unsaved { action }) => self.unsaved_save(action, window, cx),
            Some(Dialog::Conflict { .. }) => self.cancel_dialog(window, cx),
            Some(Dialog::Recovered { record }) => self.restore_recovered(record, window, cx),
            #[cfg(windows)]
            Some(Dialog::TextDefaults) => self.close_dialog(window, cx),
            Some(Dialog::StartupOpenError { .. } | Dialog::Message { .. } | Dialog::About) => {
                self.close_dialog(window, cx)
            }
            None => {}
        }
    }

    fn dialog_cancel(&mut self, _: &DialogCancel, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.dialog, Some(Dialog::Recovered { .. })) {
            // "Not Now" keeps the snapshot for the next start.
            self.close_dialog(window, cx);
        } else {
            self.cancel_dialog(window, cx);
        }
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
            MenuAction::FileNew => self.request_action(PendingAction::New, window, cx),
            MenuAction::FileOpen => self.begin_open_dialog(window, cx),
            MenuAction::FileSave => self.request_save(None, window, cx),
            MenuAction::FileSaveAs => self.begin_save_as(None, window, cx),
            MenuAction::FileExit => self.request_action(PendingAction::CloseWindow, window, cx),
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
        self.refocus_editor(window, cx);
        window.dispatch_action(action, cx);
    }

    fn toggle_word_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wrap = !self.settings.word_wrap;
        self.settings.word_wrap = wrap;
        self.settings.save();
        self.editor
            .update(cx, |state, cx| state.set_soft_wrap(wrap, window, cx));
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

    /// Called for both the title-bar Close button and Alt+F4.
    pub fn on_close_requested(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if matches!(self.dialog, Some(Dialog::StartupOpenError { .. })) && !self.picker_busy {
            self.dialog = None;
        }
        if self.picker_busy || self.dialog.is_some() {
            return false;
        }
        if self.modified {
            // Protect the text before the prompt is shown: RustyFiles or the
            // system may end the process while the dialog is open.
            let _ = self.flush_recovery_sync(cx);
            self.open_dialog(
                Dialog::Unsaved {
                    action: PendingAction::CloseWindow,
                },
                window,
                cx,
            );
            return false;
        }
        self.clear_recovery_sync();
        self.materials.shutdown();
        true
    }
}

/// Starts the rustypad desktop application.
pub fn run() {
    #[cfg(windows)]
    if std::env::args_os()
        .skip(1)
        .eq([std::ffi::OsString::from("--uninstall")])
    {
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
