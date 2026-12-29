//! Interface localization.
//!
//! Every user-visible string lives here. English is the reliable fallback for
//! unknown language codes; Russian is provided as a first-class translation.
//! Document contents are never translated or passed through this module.

use std::path::Path;

use crate::encodings::{TextEncoding, format_sample};
use crate::file_io::{MAX_FILE_SIZE, MAX_FILE_SIZE_LABEL, ReadFileError, SaveError};

/// A supported interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English (also the fallback).
    En,
    /// Russian.
    Ru,
}

impl Language {
    /// Parses a language code (`ru`, `ru-RU`, `en`, `en-US`, ...). Returns
    /// `None` for codes this build does not translate, so callers fall back to
    /// English.
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code
            .trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::En),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }
}

/// The language Windows' interface is using, where it can be read.
pub fn system_language() -> Language {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::GetUserDefaultUILanguage;
        // SAFETY: `GetUserDefaultUILanguage` takes no arguments, touches no
        // caller-owned memory, and always returns a language identifier.
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        match lang_id & 0x03ff {
            0x19 => Language::Ru,
            _ => Language::En,
        }
    }
    #[cfg(not(windows))]
    {
        let locale = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .unwrap_or_default();
        Language::from_code(&locale).unwrap_or(Language::En)
    }
}

/// Resolves a requested language (`None` or `"system"` follows the system;
/// unknown codes fall back to English).
pub fn resolve_language(requested: Option<&str>, system: Language) -> Language {
    match requested.map(str::trim) {
        None => system,
        Some(code) if code.is_empty() || code.eq_ignore_ascii_case("system") => system,
        Some(code) => Language::from_code(code).unwrap_or(Language::En),
    }
}

/// Identifiers for fixed interface strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// File menu title.
    MenuFile,
    /// Edit menu title.
    MenuEdit,
    /// View menu title.
    MenuView,
    /// Settings menu title.
    MenuSettings,
    /// New document menu item.
    ItemNew,
    /// Open menu item.
    ItemOpen,
    /// Recent files section header in the File menu.
    RecentSection,
    /// Clear Recent Files menu item.
    RecentClear,
    /// Suffix shown on a recent-file row whose file no longer exists.
    RecentMissing,
    /// Save menu item.
    ItemSave,
    /// Save As menu item.
    ItemSaveAs,
    /// Save with Encoding menu item.
    ItemSaveWithEncoding,
    /// Save as UTF-8 menu item (also used as the save-as-UTF-8 button).
    ItemSaveAsUtf8,
    /// Reopen with Encoding menu item.
    ItemReopenWithEncoding,
    /// Exit menu item.
    ItemExit,
    /// Undo menu item.
    ItemUndo,
    /// Redo menu item.
    ItemRedo,
    /// Cut menu item.
    ItemCut,
    /// Copy menu item.
    ItemCopy,
    /// Paste menu item.
    ItemPaste,
    /// Select all menu item.
    ItemSelectAll,
    /// Find menu item.
    ItemFind,
    /// Find Next menu item.
    ItemFindNext,
    /// Find Previous menu item.
    ItemFindPrevious,
    /// Replace menu item.
    ItemReplace,
    /// Word wrap menu item.
    ItemWordWrap,
    /// Line numbers menu item.
    ItemLineNumbers,
    /// About menu item.
    ItemAbout,
    TextDefaults,
    DefaultsBody,
    DefaultsRemove,
    DefaultsSetup,
    DefaultsRemoved,
    DefaultsError,
    DefaultsManual,
    DefaultsIsolated,
    /// Appearance section header.
    SettingsAppearance,
    /// Follow RustyFiles appearance option.
    SettingsFollow,
    /// Local theme section header.
    SettingsLocalTheme,
    /// Editor settings section header.
    SettingsEditor,
    /// Restore last session toggle in the Settings menu.
    SettingsRestoreSession,
    /// Prefix of the startup notice when session files were not found.
    SessionMissingNotice,
    /// Prefix of the startup notice when session files could not be restored.
    SessionSkippedNotice,
    /// Editor Font menu item.
    ItemEditorFont,
    /// Editor Font dialog title.
    EditorFontTitle,
    /// Editor Font dialog scope note.
    EditorFontScopeNote,
    /// Editor Font dialog custom mode label.
    EditorFontCustom,
    /// Editor Font dialog family label.
    EditorFontFamily,
    /// Editor Font dialog search placeholder.
    EditorFontSearch,
    /// Font list recommended section header.
    EditorFontRecommended,
    /// Font list all-fonts section header.
    EditorFontAll,
    /// Font list no-matches message.
    EditorFontNoMatches,
    /// Editor Font dialog size label.
    EditorFontSize,
    /// Editor Font dialog preview label.
    EditorFontPreview,
    /// Editor Font dialog sample text.
    EditorFontSample,
    /// Apply button.
    ButtonApply,
    /// System theme.
    ThemeSystem,
    /// Light theme.
    ThemeLight,
    /// Dark theme.
    ThemeDark,
    /// Black theme.
    ThemeBlack,
    /// Untitled document name.
    Untitled,
    /// Status bar text for an unsaved document without a path.
    NewDocument,
    /// Status bar clean state.
    StateClean,
    /// Status bar modified state.
    StateModified,
    /// Status bar saved state.
    StateSaved,
    /// Cancel button.
    ButtonCancel,
    /// Don't Save button.
    ButtonDontSave,
    /// Save button.
    ButtonSave,
    /// Reload from Disk button.
    ButtonReload,
    /// Overwrite Anyway button.
    ButtonOverwriteAnyway,
    /// Save Again button.
    ButtonSaveAgain,
    /// Overwrite button.
    ButtonOverwrite,
    /// OK button.
    ButtonOk,
    /// Close button.
    ButtonClose,
    /// Restore button.
    ButtonRestore,
    /// Discard button.
    ButtonDiscard,
    /// Not Now button.
    ButtonNotNow,
    /// Open button (encoding chooser for an ambiguous file).
    ButtonOpen,
    /// Reopen button (encoding chooser for reopening from disk).
    ButtonReopen,
    /// About slogan.
    AboutSlogan,
    /// About body text.
    AboutBody,
    /// Recovery dialog title.
    RecoveryTitle,
    /// Recovery dialog message before the path note.
    RecoveryMessage,
    /// Recovery dialog path note (original file).
    RecoveryPath,
    /// Recovery dialog path note (unsaved document).
    RecoveryNoPath,
    /// Status bar warning when a recovery snapshot could not be written.
    RecoveryStatusFailed,
    /// Status bar warning when an old recovery snapshot could not be removed.
    RecoveryCleanupFailed,
    /// Recovery dialog error when a new snapshot could not be written.
    RecoveryRestoreFailed,
    /// Recovery dialog error when a snapshot could not be deleted.
    RecoveryDiscardFailed,
    /// Extra warning shown in the unsaved prompt when recovery failed.
    RecoveryCloseWarning,
    /// File menu item opening the Recovery Snapshots manager.
    ItemRecoverySnapshots,
    /// Recovery Snapshots manager dialog title.
    RecoveryManagerTitle,
    /// Intro text at the top of the Recovery Snapshots manager.
    RecoveryManagerIntro,
    /// Empty-state title of the Recovery Snapshots manager.
    RecoveryManagerEmptyTitle,
    /// Empty-state note of the Recovery Snapshots manager.
    RecoveryManagerEmptyNote,
    /// Inline error when the recovery snapshots folder cannot be read.
    RecoveryManagerLoadError,
    /// Refresh button in the Recovery Snapshots manager.
    RecoveryManagerRefresh,
    /// Name shown for a snapshot whose document was never saved to a file.
    RecoverySnapshotNoPath,
    /// Badge shown for a snapshot owned by a live rustypad process.
    RecoverySnapshotLive,
    /// Delete button label.
    ButtonDelete,
    /// Confirmation dialog title for deleting one recovery snapshot.
    RecoveryDeleteTitle,
    /// Couldn't open file title.
    ErrorOpenTitle,
    /// File exceeds the size limit title.
    ErrorTooLargeTitle,
    /// Notice title when dropped folders were skipped.
    DropFoldersTitle,
    /// Notice title when a drop contained more files than the limit.
    DropTooManyTitle,
    /// Couldn't save file title.
    ErrorSaveTitle,
    /// Couldn't reload file title.
    ErrorReloadTitle,
    /// File dialog failure title.
    FileDialogErrorTitle,
    /// File dialog failure message.
    FileDialogErrorMessage,
    /// Unsaved dialog body.
    UnsavedMessage,
    /// Modified externally conflict title.
    ConflictModifiedTitle,
    /// Deleted externally conflict title.
    ConflictDeletedTitle,
    /// Appeared conflict title.
    ConflictAppearedTitle,
    /// Retargeted symbolic link conflict title.
    ConflictRetargetedTitle,
    /// Native Open dialog title.
    DialogOpenTitle,
    /// Native Save As dialog title.
    DialogSaveAsTitle,
    /// Native Open dialog text-file filter label.
    FilterTextFiles,
    /// Native file dialog all-files filter label.
    FilterAllFiles,
    /// Encoding chooser dialog title.
    EncodingTitle,
    /// Note in the reopen encoding chooser.
    EncodingReopenNote,
    /// Note in the save encoding chooser.
    EncodingSaveNote,
    /// Current-encoding marker in the encoding chooser.
    EncodingCurrent,
    /// Preview caption for decoded candidate text.
    EncodingPreview,
    /// Preview placeholder for an empty first line.
    EncodingPreviewEmpty,
    /// Encoding hint: UTF-8.
    EncodingHintUtf8,
    /// Encoding hint: UTF-8 with BOM.
    EncodingHintUtf8Bom,
    /// Encoding hint: UTF-16 LE with BOM.
    EncodingHintUtf16Le,
    /// Encoding hint: UTF-16 BE with BOM.
    EncodingHintUtf16Be,
    /// Encoding hint: UTF-16 LE without BOM.
    EncodingHintUtf16LeNoBom,
    /// Encoding hint: UTF-16 BE without BOM.
    EncodingHintUtf16BeNoBom,
    /// Encoding hint: Windows-1251.
    EncodingHintWindows1251,
    /// Encoding hint: Windows-1252.
    EncodingHintWindows1252,
    /// Encoding hint: CP866.
    EncodingHintCp866,
    /// Encoding hint: KOI8-R.
    EncodingHintKoi8R,
    /// Ambiguous-encoding dialog title.
    EncodingAmbiguousTitle,
    /// Conversion confirmation dialog title.
    ConvertConfirmTitle,
    /// Status bar state while a file is opening in the background.
    StatusOpening,
    /// Progress text while a file of unknown size is being read.
    LoadingReading,
    /// Cancel button label while a background open is stopping.
    LoadingCancelling,
    /// Status bar notice when word wrap is forced off for a long line.
    StatusLongLineWrapOff,
    /// Find field placeholder.
    Find,
    /// Replace field placeholder.
    FindReplace,
    /// Replace All button.
    FindReplaceAll,
    /// Match case toggle label.
    FindMatchCase,
    /// Whole word toggle label.
    FindWholeWord,
    /// Find counter when nothing matches.
    FindNoMatches,
    /// Find counter while a background search is running.
    FindSearching,
    /// Replace All confirmation dialog title.
    ReplaceAllTitle,
    /// Accessible name for the main menu bar.
    A11yMenuBar,
    /// Accessible name for the document tab strip.
    A11yTabs,
    /// Accessible name for a tab's close button.
    A11yCloseTab,
    /// Accessible name for the new-tab button.
    A11yNewTab,
    /// Accessible name for scrolling the tab strip left.
    A11yScrollTabsLeft,
    /// Accessible name for scrolling the tab strip right.
    A11yScrollTabsRight,
    /// Accessible name for dismissing the session notice.
    A11yDismissNotice,
    /// Accessible name for the find panel's close button.
    A11yCloseFind,
    /// Generic accessible name for document text.
    A11yDocumentText,
    /// Accessible name for decreasing the editor font size.
    A11yDecreaseFontSize,
    /// Accessible name for increasing the editor font size.
    A11yIncreaseFontSize,
    /// Accessible description for the status-bar encoding button.
    A11yChangeEncoding,
}

impl Key {
    /// Every fixed key; used by tests to check both translations exist.
    pub const ALL: &'static [Key] = &[
        Key::MenuFile,
        Key::MenuEdit,
        Key::MenuView,
        Key::MenuSettings,
        Key::ItemNew,
        Key::ItemOpen,
        Key::RecentSection,
        Key::RecentClear,
        Key::RecentMissing,
        Key::ItemSave,
        Key::ItemSaveAs,
        Key::ItemSaveWithEncoding,
        Key::ItemSaveAsUtf8,
        Key::ItemReopenWithEncoding,
        Key::ItemExit,
        Key::ItemUndo,
        Key::ItemRedo,
        Key::ItemCut,
        Key::ItemCopy,
        Key::ItemPaste,
        Key::ItemSelectAll,
        Key::ItemFind,
        Key::ItemFindNext,
        Key::ItemFindPrevious,
        Key::ItemReplace,
        Key::ItemWordWrap,
        Key::ItemLineNumbers,
        Key::ItemAbout,
        Key::TextDefaults,
        Key::DefaultsBody,
        Key::DefaultsRemove,
        Key::DefaultsSetup,
        Key::DefaultsRemoved,
        Key::DefaultsError,
        Key::DefaultsManual,
        Key::DefaultsIsolated,
        Key::SettingsAppearance,
        Key::SettingsFollow,
        Key::SettingsLocalTheme,
        Key::SettingsEditor,
        Key::SettingsRestoreSession,
        Key::SessionMissingNotice,
        Key::SessionSkippedNotice,
        Key::ItemEditorFont,
        Key::EditorFontTitle,
        Key::EditorFontScopeNote,
        Key::EditorFontCustom,
        Key::EditorFontFamily,
        Key::EditorFontSearch,
        Key::EditorFontRecommended,
        Key::EditorFontAll,
        Key::EditorFontNoMatches,
        Key::EditorFontSize,
        Key::EditorFontPreview,
        Key::EditorFontSample,
        Key::ButtonApply,
        Key::ThemeSystem,
        Key::ThemeLight,
        Key::ThemeDark,
        Key::ThemeBlack,
        Key::Untitled,
        Key::NewDocument,
        Key::StateClean,
        Key::StateModified,
        Key::StateSaved,
        Key::ButtonCancel,
        Key::ButtonDontSave,
        Key::ButtonSave,
        Key::ButtonReload,
        Key::ButtonOverwriteAnyway,
        Key::ButtonSaveAgain,
        Key::ButtonOverwrite,
        Key::ButtonOk,
        Key::ButtonClose,
        Key::ButtonRestore,
        Key::ButtonDiscard,
        Key::ButtonNotNow,
        Key::ButtonOpen,
        Key::ButtonReopen,
        Key::AboutSlogan,
        Key::AboutBody,
        Key::RecoveryTitle,
        Key::RecoveryMessage,
        Key::RecoveryPath,
        Key::RecoveryNoPath,
        Key::RecoveryStatusFailed,
        Key::RecoveryCleanupFailed,
        Key::RecoveryRestoreFailed,
        Key::RecoveryDiscardFailed,
        Key::RecoveryCloseWarning,
        Key::ItemRecoverySnapshots,
        Key::RecoveryManagerTitle,
        Key::RecoveryManagerIntro,
        Key::RecoveryManagerEmptyTitle,
        Key::RecoveryManagerEmptyNote,
        Key::RecoveryManagerLoadError,
        Key::RecoveryManagerRefresh,
        Key::RecoverySnapshotNoPath,
        Key::RecoverySnapshotLive,
        Key::ButtonDelete,
        Key::RecoveryDeleteTitle,
        Key::ErrorOpenTitle,
        Key::ErrorTooLargeTitle,
        Key::DropFoldersTitle,
        Key::DropTooManyTitle,
        Key::ErrorSaveTitle,
        Key::ErrorReloadTitle,
        Key::FileDialogErrorTitle,
        Key::FileDialogErrorMessage,
        Key::UnsavedMessage,
        Key::ConflictModifiedTitle,
        Key::ConflictDeletedTitle,
        Key::ConflictAppearedTitle,
        Key::ConflictRetargetedTitle,
        Key::DialogOpenTitle,
        Key::DialogSaveAsTitle,
        Key::FilterTextFiles,
        Key::FilterAllFiles,
        Key::EncodingTitle,
        Key::EncodingReopenNote,
        Key::EncodingSaveNote,
        Key::EncodingCurrent,
        Key::EncodingPreview,
        Key::EncodingPreviewEmpty,
        Key::EncodingHintUtf8,
        Key::EncodingHintUtf8Bom,
        Key::EncodingHintUtf16Le,
        Key::EncodingHintUtf16Be,
        Key::EncodingHintUtf16LeNoBom,
        Key::EncodingHintUtf16BeNoBom,
        Key::EncodingHintWindows1251,
        Key::EncodingHintWindows1252,
        Key::EncodingHintCp866,
        Key::EncodingHintKoi8R,
        Key::EncodingAmbiguousTitle,
        Key::ConvertConfirmTitle,
        Key::StatusOpening,
        Key::LoadingReading,
        Key::LoadingCancelling,
        Key::StatusLongLineWrapOff,
        Key::Find,
        Key::FindReplace,
        Key::FindReplaceAll,
        Key::FindMatchCase,
        Key::FindWholeWord,
        Key::FindNoMatches,
        Key::FindSearching,
        Key::ReplaceAllTitle,
        Key::A11yMenuBar,
        Key::A11yTabs,
        Key::A11yCloseTab,
        Key::A11yNewTab,
        Key::A11yScrollTabsLeft,
        Key::A11yScrollTabsRight,
        Key::A11yDismissNotice,
        Key::A11yCloseFind,
        Key::A11yDocumentText,
        Key::A11yDecreaseFontSize,
        Key::A11yIncreaseFontSize,
        Key::A11yChangeEncoding,
    ];
}

/// Returns a fixed interface string in `language`.
pub fn text(language: Language, key: Key) -> &'static str {
    use Key::*;
    use Language::{En, Ru};
    match (language, key) {
        (En, MenuFile) => "File",
        (Ru, MenuFile) => "Файл",
        (En, MenuEdit) => "Edit",
        (Ru, MenuEdit) => "Правка",
        (En, MenuView) => "View",
        (Ru, MenuView) => "Вид",
        (En, MenuSettings) => "Settings",
        (Ru, MenuSettings) => "Настройки",
        (En, ItemNew) => "New",
        (Ru, ItemNew) => "Создать",
        (En, ItemOpen) => "Open…",
        (Ru, ItemOpen) => "Открыть…",
        (En, RecentSection) => "Recent files",
        (Ru, RecentSection) => "Недавние файлы",
        (En, RecentClear) => "Clear Recent Files",
        (Ru, RecentClear) => "Очистить список недавних",
        (En, RecentMissing) => "not found",
        (Ru, RecentMissing) => "не найден",
        (En, ItemSave) => "Save",
        (Ru, ItemSave) => "Сохранить",
        (En, ItemSaveAs) => "Save As…",
        (Ru, ItemSaveAs) => "Сохранить как…",
        (En, ItemSaveWithEncoding) => "Save with Encoding…",
        (Ru, ItemSaveWithEncoding) => "Сохранить в кодировке…",
        (En, ItemSaveAsUtf8) => "Save as UTF-8",
        (Ru, ItemSaveAsUtf8) => "Сохранить как UTF-8",
        (En, ItemReopenWithEncoding) => "Reopen with Encoding…",
        (Ru, ItemReopenWithEncoding) => "Открыть заново в кодировке…",
        (En, ItemExit) => "Exit",
        (Ru, ItemExit) => "Выход",
        (En, ItemUndo) => "Undo",
        (Ru, ItemUndo) => "Отменить",
        (En, ItemRedo) => "Redo",
        (Ru, ItemRedo) => "Повторить",
        (En, ItemCut) => "Cut",
        (Ru, ItemCut) => "Вырезать",
        (En, ItemCopy) => "Copy",
        (Ru, ItemCopy) => "Копировать",
        (En, ItemPaste) => "Paste",
        (Ru, ItemPaste) => "Вставить",
        (En, ItemSelectAll) => "Select All",
        (Ru, ItemSelectAll) => "Выделить всё",
        (En, ItemFind) => "Find…",
        (Ru, ItemFind) => "Найти…",
        (En, ItemFindNext) => "Find Next",
        (Ru, ItemFindNext) => "Найти далее",
        (En, ItemFindPrevious) => "Find Previous",
        (Ru, ItemFindPrevious) => "Найти ранее",
        (En, ItemReplace) => "Replace…",
        (Ru, ItemReplace) => "Заменить…",
        (En, ItemWordWrap) => "Word Wrap",
        (Ru, ItemWordWrap) => "Перенос по словам",
        (En, ItemLineNumbers) => "Line Numbers",
        (Ru, ItemLineNumbers) => "Номера строк",
        (En, ItemAbout) => "About rustypad",
        (Ru, ItemAbout) => "О программе rustypad",
        (En, TextDefaults) => ".txt files in Windows",
        (Ru, TextDefaults) => "Файлы .txt в Windows",
        (En, DefaultsBody) => {
            "Set up adds rustypad to your Windows apps for .txt files. In the window that opens, select .txt and confirm rustypad as the default. To remove the listing, choose another default first."
        }
        (Ru, DefaultsBody) => {
            "Кнопка «Настроить» добавит rustypad в список приложений Windows для файлов .txt. В открывшемся окне нажмите .txt и выберите rustypad по умолчанию. Перед удалением из списка выберите другой редактор."
        }
        (En, DefaultsSetup) => "Set up",
        (Ru, DefaultsSetup) => "Настроить",
        (En, DefaultsRemove) => "Remove listing",
        (Ru, DefaultsRemove) => "Убрать из списка",
        (En, DefaultsRemoved) => "This copy of rustypad is no longer registered for .txt files.",
        (Ru, DefaultsRemoved) => "Эта копия rustypad больше не зарегистрирована для файлов .txt.",
        (En, DefaultsError) => {
            "Couldn’t update the Windows app list. Check that the installation is current and another copy isn’t already registered."
        }
        (Ru, DefaultsError) => {
            "Не удалось обновить список приложений Windows. Проверьте, что запущена актуальная версия и другая копия rustypad ещё не зарегистрирована."
        }
        (En, DefaultsManual) => {
            "Windows Settings didn’t open. Go to Settings → Apps → Default apps and search for rustypad."
        }
        (Ru, DefaultsManual) => {
            "Не удалось открыть параметры Windows. Найдите rustypad в разделе «Приложения → Приложения по умолчанию»."
        }
        (En, DefaultsIsolated) => {
            "An isolated copy cannot change the Windows app list. Open the installed copy of rustypad."
        }
        (Ru, DefaultsIsolated) => {
            "Изолированная копия не меняет список приложений Windows. Откройте установленную копию rustypad."
        }
        (En, SettingsAppearance) => "Appearance",
        (Ru, SettingsAppearance) => "Оформление",
        (En, SettingsFollow) => "Follow RustyFiles",
        (Ru, SettingsFollow) => "Следовать за RustyFiles",
        (En, SettingsLocalTheme) => "Local theme",
        (Ru, SettingsLocalTheme) => "Локальная тема",
        (En, SettingsEditor) => "Editor",
        (Ru, SettingsEditor) => "Редактор",
        (En, SettingsRestoreSession) => "Restore last session",
        (Ru, SettingsRestoreSession) => "Восстанавливать последнюю сессию",
        (En, SessionMissingNotice) => "Not reopened (not found):",
        (Ru, SessionMissingNotice) => "Не открыты (не найдены):",
        (En, SessionSkippedNotice) => "Not restored:",
        (Ru, SessionSkippedNotice) => "Не восстановлены:",
        (En, ItemEditorFont) => "Editor Font…",
        (Ru, ItemEditorFont) => "Шрифт редактора…",
        (En, EditorFontTitle) => "Editor font",
        (Ru, EditorFontTitle) => "Шрифт редактора",
        (En, EditorFontScopeNote) => {
            "Affects document text only. Interface font and size still follow RustyFiles."
        }
        (Ru, EditorFontScopeNote) => {
            "Меняет только текст документов. Шрифт и размер интерфейса по-прежнему следуют за RustyFiles."
        }
        (En, EditorFontCustom) => "Custom",
        (Ru, EditorFontCustom) => "Свой шрифт",
        (En, EditorFontFamily) => "Font",
        (Ru, EditorFontFamily) => "Шрифт",
        (En, EditorFontSearch) => "Search installed fonts",
        (Ru, EditorFontSearch) => "Поиск установленных шрифтов",
        (En, EditorFontRecommended) => "Recommended for editing",
        (Ru, EditorFontRecommended) => "Рекомендуемые для текста",
        (En, EditorFontAll) => "All fonts",
        (Ru, EditorFontAll) => "Все шрифты",
        (En, EditorFontNoMatches) => "No fonts match your search.",
        (Ru, EditorFontNoMatches) => "Шрифты не найдены.",
        (En, EditorFontSize) => "Size",
        (Ru, EditorFontSize) => "Размер",
        (En, EditorFontPreview) => "Preview",
        (Ru, EditorFontPreview) => "Образец",
        (En, EditorFontSample) => "The quick brown fox. Съешь же ещё этих мягких булок. 0123456789",
        (Ru, EditorFontSample) => "The quick brown fox. Съешь же ещё этих мягких булок. 0123456789",
        (En, ButtonApply) => "Apply",
        (Ru, ButtonApply) => "Применить",
        (En, ThemeSystem) => "System",
        (Ru, ThemeSystem) => "Системная",
        (En, ThemeLight) => "Light",
        (Ru, ThemeLight) => "Светлая",
        (En, ThemeDark) => "Dark",
        (Ru, ThemeDark) => "Тёмная",
        (En, ThemeBlack) => "Black",
        (Ru, ThemeBlack) => "Чёрная",
        (En, Untitled) => "Untitled",
        (Ru, Untitled) => "Без имени",
        (En, NewDocument) => "New document",
        (Ru, NewDocument) => "Новый документ",
        (En, StateClean) => "Clean",
        (Ru, StateClean) => "Без изменений",
        (En, StateModified) => "Modified",
        (Ru, StateModified) => "Изменён",
        (En, StateSaved) => "Saved",
        (Ru, StateSaved) => "Сохранён",
        (En, ButtonCancel) => "Cancel",
        (Ru, ButtonCancel) => "Отмена",
        (En, ButtonDontSave) => "Don't Save",
        (Ru, ButtonDontSave) => "Не сохранять",
        (En, ButtonSave) => "Save",
        (Ru, ButtonSave) => "Сохранить",
        (En, ButtonReload) => "Reload from Disk",
        (Ru, ButtonReload) => "Загрузить с диска",
        (En, ButtonOverwriteAnyway) => "Overwrite Anyway",
        (Ru, ButtonOverwriteAnyway) => "Всё равно перезаписать",
        (En, ButtonSaveAgain) => "Save Again",
        (Ru, ButtonSaveAgain) => "Сохранить снова",
        (En, ButtonOverwrite) => "Overwrite",
        (Ru, ButtonOverwrite) => "Перезаписать",
        (En, ButtonOk) => "OK",
        (Ru, ButtonOk) => "ОК",
        (En, ButtonClose) => "Close",
        (Ru, ButtonClose) => "Закрыть",
        (En, ButtonRestore) => "Restore",
        (Ru, ButtonRestore) => "Восстановить",
        (En, ButtonDiscard) => "Discard",
        (Ru, ButtonDiscard) => "Удалить",
        (En, ButtonNotNow) => "Not Now",
        (Ru, ButtonNotNow) => "Не сейчас",
        (En, ButtonOpen) => "Open",
        (Ru, ButtonOpen) => "Открыть",
        (En, ButtonReopen) => "Reopen",
        (Ru, ButtonReopen) => "Открыть заново",
        (En, AboutSlogan) => "Lightweight. Native. Simple.",
        (Ru, AboutSlogan) => "Лёгкий. Нативный. Простой.",
        (En, AboutBody) => {
            "A focused plain-text editor for Windows, designed to fit into the RustyFiles desktop ecosystem.\n\nMIT License. No telemetry, no ads, and no account required. Your documents stay on your computer."
        }
        (Ru, AboutBody) => {
            "Лёгкий текстовый редактор для Windows, созданный для экосистемы RustyFiles.\n\nЛицензия MIT. Без телеметрии, рекламы и учётных записей. Ваши документы остаются на вашем компьютере."
        }
        (En, RecoveryTitle) => "Unsaved text recovered",
        (Ru, RecoveryTitle) => "Найден несохранённый текст",
        (En, RecoveryMessage) => {
            "rustypad closed before saving a document. Its text was kept locally and can be restored as a new document."
        }
        (Ru, RecoveryMessage) => {
            "rustypad завершился, не сохранив документ. Текст был сохранён локально и может быть восстановлен как новый документ."
        }
        (En, RecoveryPath) => "Original file:",
        (Ru, RecoveryPath) => "Исходный файл:",
        (En, RecoveryNoPath) => "The document had not been saved to a file yet.",
        (Ru, RecoveryNoPath) => "Документ ещё не был сохранён в файл.",
        (En, RecoveryStatusFailed) => "Recovery copy not saved",
        (Ru, RecoveryStatusFailed) => "Копия не сохранена",
        (En, RecoveryCleanupFailed) => "Old recovery copy not removed",
        (Ru, RecoveryCleanupFailed) => "Старая копия не удалена",
        (En, RecoveryRestoreFailed) => {
            "rustypad couldn't save a new recovery copy, so the recovered text was not loaded. Your text was not changed. Check free disk space and folder permissions, then choose Restore again."
        }
        (Ru, RecoveryRestoreFailed) => {
            "rustypad не смог сохранить новую резервную копию, поэтому восстановленный текст не загружен. Текст не изменён. Проверьте свободное место и права на папку и снова нажмите «Восстановить»."
        }
        (En, RecoveryDiscardFailed) => {
            "rustypad couldn't delete the recovery file. Check folder permissions and try again."
        }
        (Ru, RecoveryDiscardFailed) => {
            "rustypad не смог удалить файл восстановления. Проверьте права на папку и повторите."
        }
        (En, RecoveryCloseWarning) => {
            "Warning: the latest changes could not be copied to the local recovery folder. If rustypad closes or its process ends now, those changes may be lost."
        }
        (Ru, RecoveryCloseWarning) => {
            "Внимание: последние изменения не удалось записать в локальную папку восстановления. Если сейчас закрыть rustypad или завершить его процесс, эти изменения могут быть потеряны."
        }
        (En, ItemRecoverySnapshots) => "Recovery Snapshots…",
        (Ru, ItemRecoverySnapshots) => "Снимки восстановления…",
        (En, RecoveryManagerTitle) => "Recovery snapshots",
        (Ru, RecoveryManagerTitle) => "Снимки восстановления",
        (En, RecoveryManagerIntro) => {
            "Recovery copies of unsaved text kept locally by rustypad. Only valid snapshots are listed; nothing is deleted automatically."
        }
        (Ru, RecoveryManagerIntro) => {
            "Локальные копии несохранённого текста, сохранённые rustypad. Показаны только корректные снимки; автоматически ничего не удаляется."
        }
        (En, RecoveryManagerEmptyTitle) => "No recovery snapshots",
        (Ru, RecoveryManagerEmptyTitle) => "Снимков восстановления нет",
        (En, RecoveryManagerEmptyNote) => {
            "Recovery copies from other rustypad windows appear here, including snapshots from windows that are still open (marked live). Snapshots written by this window are not listed."
        }
        (Ru, RecoveryManagerEmptyNote) => {
            "Здесь появляются копии из других окон rustypad, в том числе снимки ещё открытых окон (с пометкой «Открыт в другом окне»). Снимки, созданные этим окном, в список не входят."
        }
        (En, RecoveryManagerLoadError) => {
            "Couldn't read the recovery snapshots folder. Try Refresh."
        }
        (Ru, RecoveryManagerLoadError) => {
            "Не удалось прочитать папку снимков восстановления. Нажмите «Обновить»."
        }
        (En, RecoveryManagerRefresh) => "Refresh",
        (Ru, RecoveryManagerRefresh) => "Обновить",
        (En, RecoverySnapshotNoPath) => "Unsaved document",
        (Ru, RecoverySnapshotNoPath) => "Несохранённый документ",
        (En, RecoverySnapshotLive) => "Open in another window",
        (Ru, RecoverySnapshotLive) => "Открыт в другом окне",
        (En, ButtonDelete) => "Delete",
        (Ru, ButtonDelete) => "Удалить",
        (En, RecoveryDeleteTitle) => "Delete recovery snapshot?",
        (Ru, RecoveryDeleteTitle) => "Удалить снимок восстановления?",
        (En, ErrorOpenTitle) => "Couldn't open file",
        (Ru, ErrorOpenTitle) => "Не удалось открыть файл",
        (En, ErrorTooLargeTitle) => "File is too large to open",
        (Ru, ErrorTooLargeTitle) => "Файл слишком большой",
        (En, DropFoldersTitle) => "Folders were skipped",
        (Ru, DropFoldersTitle) => "Папки пропущены",
        (En, DropTooManyTitle) => "Too many files at once",
        (Ru, DropTooManyTitle) => "Слишком много файлов",
        (En, ErrorSaveTitle) => "Couldn't save file",
        (Ru, ErrorSaveTitle) => "Не удалось сохранить файл",
        (En, ErrorReloadTitle) => "Couldn't reload file",
        (Ru, ErrorReloadTitle) => "Не удалось загрузить файл",
        (En, FileDialogErrorTitle) => "File dialog could not be opened",
        (Ru, FileDialogErrorTitle) => "Не удалось открыть диалог выбора файла",
        (En, FileDialogErrorMessage) => {
            "rustypad couldn't open the system file dialog. Nothing was opened or saved, and your document is unchanged. Try again."
        }
        (Ru, FileDialogErrorMessage) => {
            "rustypad не смог открыть системный диалог выбора файла. Ничего не было открыто или сохранено, документ не изменён. Попробуйте снова."
        }
        (En, UnsavedMessage) => "Your changes will be lost if you don't save them.",
        (Ru, UnsavedMessage) => "Если не сохранить изменения, они будут потеряны.",
        (En, ConflictModifiedTitle) => "File changed on disk",
        (Ru, ConflictModifiedTitle) => "Файл изменён на диске",
        (En, ConflictDeletedTitle) => "File no longer exists",
        (Ru, ConflictDeletedTitle) => "Файла больше нет",
        (En, ConflictAppearedTitle) => "File already exists",
        (Ru, ConflictAppearedTitle) => "Файл уже существует",
        (En, ConflictRetargetedTitle) => "Link points to a different file",
        (Ru, ConflictRetargetedTitle) => "Ссылка указывает на другой файл",
        (En, DialogOpenTitle) => "Open",
        (Ru, DialogOpenTitle) => "Открыть",
        (En, DialogSaveAsTitle) => "Save As",
        (Ru, DialogSaveAsTitle) => "Сохранить как",
        (En, FilterTextFiles) => {
            "Text files (*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml)"
        }
        (Ru, FilterTextFiles) => {
            "Текстовые файлы (*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml)"
        }
        (En, FilterAllFiles) => "All files (*.*)",
        (Ru, FilterAllFiles) => "Все файлы (*.*)",
        (En, EncodingTitle) => "Choose Encoding",
        (Ru, EncodingTitle) => "Выбор кодировки",
        (En, EncodingReopenNote) => "The file on disk is not changed.",
        (Ru, EncodingReopenNote) => "Файл на диске не изменится.",
        (En, EncodingSaveNote) => "The whole document will be saved in the chosen encoding.",
        (Ru, EncodingSaveNote) => "Документ будет полностью сохранён в выбранной кодировке.",
        (En, EncodingCurrent) => "Current",
        (Ru, EncodingCurrent) => "Текущая",
        (En, EncodingPreview) => "Preview",
        (Ru, EncodingPreview) => "Образец",
        (En, EncodingPreviewEmpty) => "Empty line",
        (Ru, EncodingPreviewEmpty) => "Пустая строка",
        (En, EncodingHintUtf8) => "Standard text encoding",
        (Ru, EncodingHintUtf8) => "Стандартная текстовая кодировка",
        (En, EncodingHintUtf8Bom) => "UTF-8 with byte order mark (older Windows apps)",
        (Ru, EncodingHintUtf8Bom) => "UTF-8 с меткой порядка байтов (старые программы Windows)",
        (En, EncodingHintUtf16Le) => "Unicode for Windows",
        (Ru, EncodingHintUtf16Le) => "Unicode для Windows",
        (En, EncodingHintUtf16Be) => "Unicode, big-endian",
        (Ru, EncodingHintUtf16Be) => "Unicode, старший байт впереди",
        (En, EncodingHintUtf16LeNoBom) => "UTF-16 little-endian without BOM",
        (Ru, EncodingHintUtf16LeNoBom) => "UTF-16, младший байт впереди, без BOM",
        (En, EncodingHintUtf16BeNoBom) => "UTF-16 big-endian without BOM",
        (Ru, EncodingHintUtf16BeNoBom) => "UTF-16, старший байт впереди, без BOM",
        (En, EncodingHintWindows1251) => "Cyrillic (legacy)",
        (Ru, EncodingHintWindows1251) => "Кириллица (устаревшая)",
        (En, EncodingHintWindows1252) => "Western European (legacy)",
        (Ru, EncodingHintWindows1252) => "Западноевропейская (устаревшая)",
        (En, EncodingHintCp866) => "DOS Cyrillic (legacy)",
        (Ru, EncodingHintCp866) => "Кириллица DOS (устаревшая)",
        (En, EncodingHintKoi8R) => "KOI8-R Cyrillic (legacy)",
        (Ru, EncodingHintKoi8R) => "Кириллица KOI8-R (устаревшая)",
        (En, EncodingAmbiguousTitle) => "Which encoding is this file in?",
        (Ru, EncodingAmbiguousTitle) => "В какой кодировке этот файл?",
        (En, ConvertConfirmTitle) => "Save in another encoding?",
        (Ru, ConvertConfirmTitle) => "Сохранить в другой кодировке?",
        (En, StatusOpening) => "Opening…",
        (Ru, StatusOpening) => "Открытие…",
        (En, LoadingReading) => "Reading the file…",
        (Ru, LoadingReading) => "Чтение файла…",
        (En, LoadingCancelling) => "Cancelling…",
        (Ru, LoadingCancelling) => "Отмена…",
        (En, StatusLongLineWrapOff) => "Line wrap is off for long lines",
        (Ru, StatusLongLineWrapOff) => "Перенос строк отключён для длинных строк",
        (En, Find) => "Find",
        (Ru, Find) => "Найти",
        (En, FindReplace) => "Replace",
        (Ru, FindReplace) => "Заменить",
        (En, FindReplaceAll) => "Replace All",
        (Ru, FindReplaceAll) => "Заменить все",
        (En, FindMatchCase) => "Match case",
        (Ru, FindMatchCase) => "Учитывать регистр",
        (En, FindWholeWord) => "Whole word",
        (Ru, FindWholeWord) => "Слова целиком",
        (En, FindNoMatches) => "No matches",
        (Ru, FindNoMatches) => "Не найдено",
        (En, FindSearching) => "Searching…",
        (Ru, FindSearching) => "Поиск…",
        (En, ReplaceAllTitle) => "Replace all matches?",
        (Ru, ReplaceAllTitle) => "Заменить все совпадения?",
        (En, A11yMenuBar) => "Main menu",
        (Ru, A11yMenuBar) => "Главное меню",
        (En, A11yTabs) => "Document tabs",
        (Ru, A11yTabs) => "Вкладки документов",
        (En, A11yCloseTab) => "Close tab",
        (Ru, A11yCloseTab) => "Закрыть вкладку",
        (En, A11yNewTab) => "New tab",
        (Ru, A11yNewTab) => "Новая вкладка",
        (En, A11yScrollTabsLeft) => "Scroll tabs left",
        (Ru, A11yScrollTabsLeft) => "Прокрутить вкладки влево",
        (En, A11yScrollTabsRight) => "Scroll tabs right",
        (Ru, A11yScrollTabsRight) => "Прокрутить вкладки вправо",
        (En, A11yDismissNotice) => "Dismiss notice",
        (Ru, A11yDismissNotice) => "Скрыть уведомление",
        (En, A11yCloseFind) => "Close find panel",
        (Ru, A11yCloseFind) => "Закрыть панель поиска",
        (En, A11yDocumentText) => "Document text",
        (Ru, A11yDocumentText) => "Текст документа",
        (En, A11yDecreaseFontSize) => "Decrease font size",
        (Ru, A11yDecreaseFontSize) => "Уменьшить размер шрифта",
        (En, A11yIncreaseFontSize) => "Increase font size",
        (Ru, A11yIncreaseFontSize) => "Увеличить размер шрифта",
        (En, A11yChangeEncoding) => "Change file encoding",
        (Ru, A11yChangeEncoding) => "Изменить кодировку файла",
    }
}

/// Formats a byte count as megabytes with one decimal place, trimming a
/// trailing `.0`, using the language's decimal separator (for example `32`,
/// `1.5` or `1,5`).
pub fn format_megabytes(language: Language, bytes: u64) -> String {
    let value = bytes as f64 / (1024.0 * 1024.0);
    let mut text = format!("{value:.1}");
    if text.ends_with(".0") {
        text.truncate(text.len() - 2);
    }
    match language {
        Language::En => text,
        Language::Ru => text.replace('.', ","),
    }
}

/// Formats a byte count as a localized megabyte string (for example
/// `32 MB` / `32 МБ`, `1.5 MB` / `1,5 МБ`).
pub fn format_file_size(language: Language, bytes: u64) -> String {
    let number = format_megabytes(language, bytes);
    match language {
        Language::En => format!("{number} MB"),
        Language::Ru => format!("{number} МБ"),
    }
}

/// Title shown while a file is opening in the background.
pub fn loading_title(language: Language, name: &str) -> String {
    match language {
        Language::En => format!("Opening “{name}”…"),
        Language::Ru => format!("Открытие файла «{name}»…"),
    }
}

/// Progress text shown while a file is opening in the background. `done` and
/// `total` are raw byte counts.
pub fn loading_progress(language: Language, done: u64, total: u64) -> String {
    match language {
        Language::En => format!(
            "{} of {} MB",
            format_megabytes(language, done),
            format_megabytes(language, total)
        ),
        Language::Ru => format!(
            "{} из {} МБ",
            format_megabytes(language, done),
            format_megabytes(language, total)
        ),
    }
}

/// Notice message shown after a drop when one or more folders were skipped.
pub fn drop_folders_message(language: Language, count: usize) -> String {
    match language {
        Language::En => format!(
            "Folders can't be opened in rustypad (skipped: {count}). Any dropped files were opened in tabs."
        ),
        Language::Ru => format!(
            "Папки в rustypad открыть нельзя (пропущено: {count}). Файлы из перетаскивания, если они были, открыты во вкладках."
        ),
    }
}

/// Notice message shown after a drop when more files were dropped than the
/// limit. `total_files` is the number of distinct files dropped (accepted plus
/// excess); `max` is the limit of files that were opened.
pub fn drop_too_many_message(language: Language, total_files: usize, max: usize) -> String {
    match language {
        Language::En => format!(
            "{total_files} files were dropped; the limit is {max}. The first {max} files were opened and the rest were skipped."
        ),
        Language::Ru => format!(
            "Перетащено файлов: {total_files}; предел — {max}. Открыты первые {max} файлов, остальные пропущены."
        ),
    }
}

/// Message explaining that a file exceeds [`MAX_FILE_SIZE`], showing both the
/// exact byte count and a human-readable size and limit.
pub fn too_large_message(language: Language, path: &Path, size: u64) -> String {
    let size_text = format_file_size(language, size);
    let limit = match language {
        Language::En => MAX_FILE_SIZE_LABEL.to_string(),
        Language::Ru => format_file_size(language, MAX_FILE_SIZE),
    };
    match language {
        Language::En => format!(
            "This file is too large to open safely.\n\n{}\n\nIts size is {size} bytes ({size_text}); the current limit is {limit}. The file was not loaded and was left untouched.",
            path.display()
        ),
        Language::Ru => format!(
            "Файл слишком большой, чтобы открыть его безопасно.\n\n{}\n\nЕго размер — {size} байт ({size_text}); текущий предел — {limit}. Файл не загружался и остался нетронутым.",
            path.display()
        ),
    }
}

/// Message explaining that a file's decoded text exceeds the text-size limit,
/// even though the raw file itself is within the file-size limit. Shows both
/// the exact decoded byte count and human-readable text size and limit.
pub fn text_too_large_message(
    language: Language,
    path: &Path,
    text_bytes: usize,
    limit: usize,
) -> String {
    let size_text = format_file_size(language, text_bytes as u64);
    let limit_text = format_file_size(language, limit as u64);
    match language {
        Language::En => format!(
            "This file's text is too large to open safely.\n\n{}\n\nThe file itself is within the size limit, but its decoded text is {text_bytes} bytes ({size_text}); the current text limit is {limit_text}. The file was not loaded and was left untouched.",
            path.display()
        ),
        Language::Ru => format!(
            "Текст этого файла слишком большой, чтобы открыть его безопасно.\n\n{}\n\nСам файл укладывается в предел размера, но его текст после декодирования занимает {text_bytes} байт ({size_text}); текущий предел текста — {limit_text}. Файл не загружался и остался нетронутым.",
            path.display()
        ),
    }
}

/// Unsaved-changes dialog title with the document name.
pub fn unsaved_title(language: Language, name: &str) -> String {
    match language {
        Language::En => format!("Save changes to \"{name}\"?"),
        Language::Ru => format!("Сохранить изменения в «{name}»?"),
    }
}

/// Modified-externally conflict message.
pub fn conflict_modified_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" was modified outside rustypad since you opened or last saved it.\n\nrustypad did not overwrite the newer version. Reload from Disk discards your edits here; Overwrite Anyway replaces the disk file with your version."
        ),
        Language::Ru => format!(
            "Файл «{name}» был изменён вне rustypad после открытия или последнего сохранения.\n\nrustypad не стал перезаписывать новую версию. «Загрузить с диска» отменит ваши правки здесь; «Всё равно перезаписать» заменит файл на диске вашей версией."
        ),
    }
}

/// Deleted-externally conflict message.
pub fn conflict_deleted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" was moved or deleted outside rustypad.\n\nChoose Save Again to recreate it at the same path, or Cancel to keep your document open without saving."
        ),
        Language::Ru => format!(
            "Файл «{name}» был перемещён или удалён вне rustypad.\n\nВыберите «Сохранить снова», чтобы создать его по тому же пути, или «Отмена», чтобы оставить документ открытым без сохранения."
        ),
    }
}

/// Appeared-at-path conflict message.
pub fn conflict_appeared_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" already exists at this location.\n\nrustypad did not overwrite it. Choose Overwrite to replace it, or Cancel to keep both files."
        ),
        Language::Ru => format!(
            "Файл «{name}» уже существует в этой папке.\n\nrustypad не стал его перезаписывать. Выберите «Перезаписать», чтобы заменить его, или «Отмена», чтобы сохранить оба файла."
        ),
    }
}

/// Retargeted-symbolic-link conflict message.
pub fn conflict_retargeted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" is a symbolic link whose target changed outside rustypad since you opened or last saved it.\n\nrustypad did not write to the new target. Reload from Disk loads the current link target and discards your edits here; Cancel keeps your document open so you can use Save As to save it to another file."
        ),
        Language::Ru => format!(
            "Файл «{name}» — это символическая ссылка, цель которой изменилась вне rustypad после открытия или последнего сохранения.\n\nrustypad не стал записывать данные в новую цель. «Загрузить с диска» загрузит текущую цель ссылки и отменит ваши правки здесь; «Отмена» оставит документ открытым, чтобы вы могли сохранить его в другой файл через «Сохранить как»."
        ),
    }
}

/// Save As error message when the chosen destination link was retargeted while
/// rustypad was preparing to save. Reloading that link would replace the
/// current document, so no reload action is offered.
pub fn save_as_retargeted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" is a symbolic link whose target changed while rustypad was preparing to save it.\n\nrustypad did not write anything to the new target, and your document is unchanged. The link may have been changed by another program. Choose Save As again to pick another destination."
        ),
        Language::Ru => format!(
            "Файл «{name}» — это символическая ссылка, цель которой изменилась, пока rustypad готовился к сохранению.\n\nrustypad ничего не записал в новую цель, документ не изменён. Возможно, ссылку изменила другая программа. Снова выберите «Сохранить как», чтобы указать другое место."
        ),
    }
}

/// Recovery dialog message.
pub fn recovery_message(language: Language, original_path: Option<&str>) -> String {
    let mut message = text(language, Key::RecoveryMessage).to_string();
    message.push_str("\n\n");
    match original_path {
        Some(path) => {
            message.push_str(text(language, Key::RecoveryPath));
            message.push(' ');
            message.push_str(path);
        }
        None => message.push_str(text(language, Key::RecoveryNoPath)),
    }
    message
}

/// Confirmation message before deleting one recovery snapshot. `name` is the
/// original file name (or the localized "Unsaved document") and `when` the
/// formatted saved time.
pub fn recovery_delete_message(language: Language, name: &str, when: &str) -> String {
    match language {
        Language::En => format!(
            "Delete the recovery copy of “{name}” from {when}?\n\nThis cannot be undone. The original file on disk is not changed."
        ),
        Language::Ru => format!(
            "Удалить копию восстановления «{name}» от {when}?\n\nЭто действие нельзя отменить. Исходный файл на диске не изменится."
        ),
    }
}

const ENGLISH_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const RUSSIAN_MONTHS: [&str; 12] = [
    "янв.",
    "февр.",
    "мар.",
    "апр.",
    "мая",
    "июня",
    "июля",
    "авг.",
    "сент.",
    "окт.",
    "нояб.",
    "дек.",
];

/// Formats a local date and time for a recovery snapshot, e.g.
/// `Dec 29, 2026, 14:05` (English) or `29 дек. 2026 г., 14:05` (Russian).
/// Out-of-range months clamp to January/December.
pub fn format_snapshot_time(
    language: Language,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
) -> String {
    let month_index = (month.clamp(1, 12) - 1) as usize;
    match language {
        Language::En => format!(
            "{} {day}, {year}, {hour:02}:{minute:02}",
            ENGLISH_MONTHS[month_index]
        ),
        Language::Ru => format!(
            "{day} {} {year} г., {hour:02}:{minute:02}",
            RUSSIAN_MONTHS[month_index]
        ),
    }
}

/// Fallback text when a snapshot timestamp cannot be converted.
const UNKNOWN_SNAPSHOT_TIME: &str = "—";

/// Formats a snapshot's `saved_at_ms` Unix timestamp as local date and time.
/// On Windows the conversion uses `FileTimeToSystemTime` followed by
/// `SystemTimeToTzSpecificLocalTime` (current time zone). Other platforms use
/// a pure UTC civil-time conversion. Impossible timestamps return `—`.
pub fn format_snapshot_time_ms(language: Language, saved_at_ms: u64) -> String {
    match local_snapshot_date_time(saved_at_ms) {
        Some((year, month, day, hour, minute)) => {
            format_snapshot_time(language, year, month, day, hour, minute)
        }
        None => UNKNOWN_SNAPSHOT_TIME.to_string(),
    }
}

/// Converts Unix milliseconds to local `(year, month, day, hour, minute)`.
#[cfg(windows)]
fn local_snapshot_date_time(saved_at_ms: u64) -> Option<(i32, u32, u32, u32, u32)> {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    // Windows FILETIME counts 100 ns intervals since 1601-01-01 UTC; the Unix
    // epoch is 116_444_736_000_000_000 such intervals later.
    const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;
    let ticks = saved_at_ms
        .checked_mul(10_000)
        .and_then(|millis| millis.checked_add(UNIX_EPOCH_FILETIME))?;
    let filetime = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    // SAFETY: `filetime` and `utc` are valid stack values owned by this
    // function; the API only reads the FILETIME, writes the SYSTEMTIME and
    // reports failure through its return value.
    unsafe { FileTimeToSystemTime(&filetime, &mut utc) }.ok()?;
    let mut local = SYSTEMTIME::default();
    // SAFETY: `None` passes a null TIME_ZONE_INFORMATION pointer, selecting
    // the current time zone; `utc` and `local` are valid stack values.
    unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut local) }.ok()?;
    Some((
        i32::from(local.wYear),
        u32::from(local.wMonth),
        u32::from(local.wDay),
        u32::from(local.wHour),
        u32::from(local.wMinute),
    ))
}

/// Converts Unix milliseconds to UTC `(year, month, day, hour, minute)` using
/// Howard Hinnant's civil-from-days algorithm. Used directly on non-Windows
/// platforms (documented UTC fallback) and unit-tested on every platform.
#[cfg(any(not(windows), test))]
fn utc_snapshot_date_time(saved_at_ms: u64) -> Option<(i32, u32, u32, u32, u32)> {
    // 9999-12-31T23:59:59Z, the largest year SYSTEMTIME represents.
    const MAX_UNIX_SECONDS: u64 = 253_402_300_799;
    let seconds = saved_at_ms / 1000;
    if seconds > MAX_UNIX_SECONDS {
        return None;
    }
    let days = (seconds / 86_400) as i64;
    let seconds_of_day = (seconds % 86_400) as u32;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    if !(0..=9999).contains(&year) {
        return None;
    }
    Some((
        year as i32,
        month as u32,
        day as u32,
        seconds_of_day / 3600,
        (seconds_of_day % 3600) / 60,
    ))
}

/// Converts Unix milliseconds to local `(year, month, day, hour, minute)`.
/// Non-Windows platforms have no OS time-zone conversion here, so they fall
/// back to deterministic UTC components.
#[cfg(not(windows))]
fn local_snapshot_date_time(saved_at_ms: u64) -> Option<(i32, u32, u32, u32, u32)> {
    utc_snapshot_date_time(saved_at_ms)
}

/// Unsaved-changes dialog message, with an extra warning when the latest
/// changes could not be copied to the local recovery folder.
pub fn unsaved_message(language: Language, recovery_failed: bool) -> String {
    let mut message = text(language, Key::UnsavedMessage).to_string();
    if recovery_failed {
        message.push_str("\n\n");
        message.push_str(text(language, Key::RecoveryCloseWarning));
    }
    message
}

/// Status bar cursor position.
pub fn cursor_label(language: Language, line: usize, column: usize) -> String {
    match language {
        Language::En => format!("Ln {line}, Col {column}"),
        Language::Ru => format!("Стр. {line}, стлб. {column}"),
    }
}

/// Find counter shown next to the query field: `3 of 12` / `3 из 12`.
pub fn find_counter(language: Language, current: usize, total: usize) -> String {
    match language {
        Language::En => format!("{current} of {total}"),
        Language::Ru => format!("{current} из {total}"),
    }
}

/// Replace All confirmation message. `count` is the number of matches and
/// `name` is the localized document name shown in the tab.
pub fn replace_all_message(language: Language, count: usize, name: &str) -> String {
    match language {
        Language::En => {
            let noun = if count == 1 { "match" } else { "matches" };
            format!("Replace {count} {noun} in “{name}”? You can undo this with Undo.")
        }
        Language::Ru => {
            let noun = match russian_plural_category(count) {
                1 => "совпадение",
                2 => "совпадения",
                _ => "совпадений",
            };
            format!(
                "Заменить {count} {noun} в документе «{name}»? Это можно отменить командой «Отменить»."
            )
        }
    }
}

/// Formats up to the first three names for a startup session notice; when more
/// names exist, `, …` follows the third one.
pub fn format_session_names(names: &[String]) -> String {
    const SHOWN: usize = 3;
    let listed = names
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > SHOWN {
        format!("{listed}, …")
    } else {
        listed
    }
}

/// Startup notice when session files could not be reopened because they were
/// not found (all skipped files were missing).
pub fn session_missing_notice(language: Language, names: &[String]) -> String {
    let prefix = text(language, Key::SessionMissingNotice);
    if names.is_empty() {
        return prefix.to_string();
    }
    format!("{prefix} {}", format_session_names(names))
}

/// Startup notice when session files were skipped for reasons other than a
/// missing file (for example an ambiguous legacy encoding or a read error).
pub fn session_skipped_notice(language: Language, names: &[String]) -> String {
    let prefix = text(language, Key::SessionSkippedNotice);
    if names.is_empty() {
        return prefix.to_string();
    }
    format!("{prefix} {}", format_session_names(names))
}

/// Summary of the effective editor font while following RustyFiles:
/// `Current: Segoe UI Variable Text, 15 px` / `Сейчас: Segoe UI Variable Text, 15 px`.
pub fn editor_font_summary(language: Language, family: &str, px: u32) -> String {
    match language {
        Language::En => format!("Current: {family}, {px} px"),
        Language::Ru => format!("Сейчас: {family}, {px} px"),
    }
}

/// Format for an editor font size value: `15 px` (same in both languages).
pub fn editor_font_px(px: u32) -> String {
    format!("{px} px")
}

/// Short localized description for an encoding in a chooser row.
pub fn encoding_hint(language: Language, encoding: TextEncoding) -> &'static str {
    use TextEncoding::*;
    let key = match encoding {
        Utf8 => Key::EncodingHintUtf8,
        Utf8Bom => Key::EncodingHintUtf8Bom,
        Utf16LeBom => Key::EncodingHintUtf16Le,
        Utf16BeBom => Key::EncodingHintUtf16Be,
        Utf16Le => Key::EncodingHintUtf16LeNoBom,
        Utf16Be => Key::EncodingHintUtf16BeNoBom,
        Windows1251 => Key::EncodingHintWindows1251,
        Windows1252 => Key::EncodingHintWindows1252,
        Cp866 => Key::EncodingHintCp866,
        Koi8R => Key::EncodingHintKoi8R,
    };
    text(language, key)
}

/// Prompt of the encoding chooser when reopening a file from disk.
pub fn encoding_prompt_reopen(language: Language, name: &str) -> String {
    match language {
        Language::En => format!("Reopen “{name}” from disk using:"),
        Language::Ru => format!("Заново открыть файл «{name}» с диска в кодировке:"),
    }
}

/// Prompt of the encoding chooser when saving a document.
pub fn encoding_prompt_save(language: Language, name: &str) -> String {
    match language {
        Language::En => format!("Save “{name}” using:"),
        Language::Ru => format!("Сохранить файл «{name}» в кодировке:"),
    }
}

/// Explanation for a file whose bytes fit legacy or BOM-less UTF-16 encodings.
pub fn encoding_ambiguous_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" is not plain UTF-8 text. Its bytes fit a legacy code page or BOM-less UTF-16, so rustypad did not guess. Pick the encoding whose preview looks readable. The file is not changed."
        ),
        Language::Ru => format!(
            "Файл «{name}» не является обычным текстом UTF-8. Его байты подходят под устаревшую кодировку или UTF-16 без BOM, поэтому rustypad не стал угадывать. Выберите кодировку, в которой образец читается. Файл не изменяется."
        ),
    }
}

/// Confirmation message before saving a document in a different encoding.
pub fn convert_confirm_message(
    language: Language,
    name: &str,
    current: TextEncoding,
    target: TextEncoding,
    existing_target: bool,
) -> String {
    let current = current.label();
    let target = target.label();
    match (language, existing_target) {
        (Language::En, true) => format!(
            "\"{name}\" is currently saved in {current}. The whole document will be saved in {target} instead. The existing file will be replaced; to keep a copy in the current encoding, choose Cancel and use Save As."
        ),
        (Language::En, false) => format!(
            "\"{name}\" will be saved in {target} instead of {current}. The whole document will be written in the new encoding. Choose Cancel to keep the current encoding."
        ),
        (Language::Ru, true) => format!(
            "Файл «{name}» сейчас сохранён в кодировке {current}. Весь документ будет сохранён в кодировке {target}. Существующий файл будет заменён; чтобы сохранить копию в текущей кодировке, нажмите «Отмена» и используйте «Сохранить как»."
        ),
        (Language::Ru, false) => format!(
            "Документ «{name}» будет сохранён в кодировке {target} вместо {current}. Весь текст будет записан в новой кодировке. Нажмите «Отмена», чтобы оставить текущую кодировку."
        ),
    }
}

/// Title shown when a save failed because the text does not fit the encoding.
pub fn encoding_not_representable_title(language: Language, encoding: TextEncoding) -> String {
    let label = encoding.label();
    match language {
        Language::En => format!("Couldn't save in {label}"),
        Language::Ru => format!("Не удалось сохранить в кодировке {label}"),
    }
}

/// Message shown when a save failed because the text does not fit the
/// encoding: total count and up to three distinct sample characters.
pub fn encoding_not_representable_message(
    language: Language,
    encoding: TextEncoding,
    count: usize,
    samples: &[char],
) -> String {
    let sample_list = samples
        .iter()
        .map(|&c| format_sample(c))
        .collect::<Vec<_>>()
        .join(", ");
    let label = encoding.label();
    match language {
        Language::En => {
            let noun = if count == 1 {
                "character"
            } else {
                "characters"
            };
            let example = if sample_list.is_empty() {
                String::new()
            } else {
                format!(", for example: {sample_list}")
            };
            format!(
                "The text contains {count} {noun} that cannot be saved in {label}{example}. Nothing was saved, and the file on disk is unchanged."
            )
        }
        Language::Ru => {
            let (noun, pronoun) = match russian_plural_category(count) {
                1 => ("символ", "который"),
                2 => ("символа", "которые"),
                _ => ("символов", "которые"),
            };
            let example = if sample_list.is_empty() {
                String::new()
            } else {
                format!(", например: {sample_list}")
            };
            format!(
                "В тексте есть {count} {noun}, {pronoun} нельзя сохранить в кодировке {label}{example}. Ничего не сохранено, файл на диске не изменён."
            )
        }
    }
}

/// Russian noun plural category: 1 = one, 2 = few (2–4), 0 = many.
fn russian_plural_category(count: usize) -> u8 {
    let mod10 = count % 10;
    let mod100 = count % 100;
    if mod10 == 1 && mod100 != 11 {
        1
    } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
        2
    } else {
        0
    }
}

/// Localized explanation for a file-open error.
pub fn read_error_message(language: Language, error: &ReadFileError) -> String {
    match language {
        Language::En => error.user_message(),
        Language::Ru => match error {
            ReadFileError::NotFound(path) => format!(
                "Файл не найден.\n\n{}\n\nВозможно, он был перемещён, переименован или удалён.",
                path.display()
            ),
            ReadFileError::PermissionDenied(path) => format!(
                "У rustypad нет разрешения открыть этот файл.\n\n{}\n\nПроверьте права на файл или выберите другой файл.",
                path.display()
            ),
            ReadFileError::IsDirectory(path) => {
                format!("Это папка, а не текстовый файл.\n\n{}", path.display())
            }
            ReadFileError::SymlinkLoop(path) => format!(
                "Этот путь — символическая ссылка, которая указывает сама на себя или образует цикл.\n\n{}\n\nrustypad не стал открывать файл и не трогал ни ссылку, ни её цели. Исправьте или удалите ссылку в Проводнике и попробуйте снова.",
                path.display()
            ),
            ReadFileError::TooLarge { path, size } => too_large_message(language, path, *size),
            ReadFileError::TextTooLarge {
                path,
                text_bytes,
                limit,
            } => text_too_large_message(language, path, *text_bytes, *limit),
            ReadFileError::Cancelled => {
                "Открытие файла отменено.\n\nФайл не загружался и остался нетронутым.".to_string()
            }
            ReadFileError::Binary(path) => format!(
                "Похоже, это двоичный файл, поэтому rustypad не стал его открывать.\n\n{}\n\nrustypad работает только с простым текстом и не рискует повредить двоичные данные.",
                path.display()
            ),
            ReadFileError::UnsupportedEncoding { path, encoding } => format!(
                "Файл использует кодировку {encoding}, которую rustypad пока не поддерживает.\n\n{}\n\nФайл не открывался и не преобразовывался. Сохраните его как UTF-8 в другой программе и попробуйте снова.",
                path.display()
            ),
            ReadFileError::InvalidUtf8(path) => format!(
                "Файл не является корректным UTF-8 и может использовать другую кодировку.\n\n{}\n\nrustypad не стал его открывать или преобразовывать, поэтому исходный файл не тронут.",
                path.display()
            ),
            ReadFileError::EncodingChoice { path, .. } => format!(
                "Файл не в UTF-8: он использует устаревшую кодировку или UTF-16 без BOM.\n\n{}\n\nВыберите кодировку, чтобы открыть его. Файл не изменялся.",
                path.display()
            ),
            ReadFileError::DecodeFailed { path, encoding } => format!(
                "Файл не удалось декодировать в выбранной кодировке ({}).\n\n{}\n\nФайл не изменялся. Выберите другую кодировку и попробуйте снова.",
                encoding.label(),
                path.display()
            ),
            ReadFileError::Io { path, message } => format!(
                "Не удалось прочитать файл.\n\n{}\n\n{message}",
                path.display()
            ),
        },
    }
}

/// Localized explanation for a save error.
pub fn save_error_message(language: Language, error: &SaveError) -> String {
    match language {
        Language::En => error.user_message(),
        Language::Ru => match error {
            SaveError::Conflict(crate::file_io::ConflictKind::ModifiedExternally) => {
                "Файл изменился на диске после открытия или последнего сохранения.\n\nrustypad остановился до перезаписи. Выберите «Всё равно перезаписать», чтобы заменить новую версию, «Загрузить с диска», чтобы отменить правки в этом окне, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::DeletedExternally) => {
                "Файл был перемещён или удалён вне rustypad.\n\nВыберите «Всё равно перезаписать», чтобы сохранить его снова по этому пути, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Appeared) => {
                "По этому пути уже существует файл.\n\nrustypad не стал его перезаписывать. Выберите «Всё равно перезаписать», чтобы заменить его, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Retargeted) => {
                "Символическая ссылка теперь указывает на другой файл, чем при открытии или последнем сохранении этого документа.\n\nrustypad не стал записывать данные в новую цель. «Загрузить с диска» загрузит текущую цель ссылки и отменит ваши правки здесь; «Отмена» оставит документ открытым, чтобы вы могли сохранить его в другой файл через «Сохранить как».".to_string()
            }
            SaveError::IsDirectory(path) => {
                format!("Это папка, а не файл.\n\n{}", path.display())
            }
            SaveError::ReadOnly(path) => format!(
                "Файл доступен только для чтения.\n\n{}\n\nrustypad не стал его изменять. Снимите атрибут «Только чтение» в Проводнике или используйте «Сохранить как», чтобы создать новый файл.",
                path.display()
            ),
            SaveError::PermissionDenied(path) => format!(
                "У rustypad нет разрешения сохранить этот файл.\n\n{}\n\nВозможно, файл открыт в другой программе или папка не разрешает запись. Исходный файл остался нетронутым.",
                path.display()
            ),
            SaveError::ParentMissing(path) => format!(
                "Папка для этого файла не существует.\n\n{}\n\nСначала создайте папку или выберите другое место.",
                path.display()
            ),
            SaveError::SymlinkLoop(path) => format!(
                "Этот путь — символическая ссылка, которая указывает сама на себя или образует цикл.\n\n{}\n\nrustypad не трогал ни ссылку, ни её цели. Исправьте или удалите ссылку в Проводнике и попробуйте снова.",
                path.display()
            ),
            SaveError::ReplaceRemoveFailed { path, temp } => format!(
                "Windows не смог удалить старый файл при его замене (ошибка 1175).\n\n{}\n\nОба файла сохранили свои имена. Новый текст сохранён во временном файле:\n{}\n\nИсходный файл не изменён. Проверьте папку и права на неё, затем попробуйте сохранить снова или используйте «Сохранить как», чтобы записать текст в другое место.",
                path.display(),
                temp.display()
            ),
            SaveError::ReplaceMoveFailed { path, temp } => format!(
                "Windows не смог переместить файл замены на место (ошибка 1176).\n\n{}\n\nНовый текст сохранён во временном файле:\n{}\n\nТак как резервная копия не запрашивалась, исходный файл по пути выше мог исчезнуть или остаться со старым текстом. Проверьте папку перед следующей попыткой или используйте «Сохранить как», чтобы записать текст в другой файл.",
                path.display(),
                temp.display()
            ),
            SaveError::ReplaceIncomplete { path, temp } => format!(
                "Windows не смог завершить замену файла (ошибка 1177).\n\n{}\n\nНовый текст сохранён во временном файле:\n{}\n\nWindows также переименовал исходный файл в этой же папке (новое имя неизвестно). Проверьте папку перед следующей попыткой или используйте «Сохранить как», чтобы записать текст в другой файл.",
                path.display(),
                temp.display()
            ),
            SaveError::Unrepresentable {
                encoding,
                count,
                samples,
                ..
            } => encoding_not_representable_message(language, *encoding, *count, samples),
            SaveError::Io { path, message } => format!(
                "Не удалось сохранить файл.\n\n{}\n\n{message}",
                path.display()
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_io::ConflictKind;

    #[test]
    fn every_fixed_key_has_text_in_both_languages() {
        for &key in Key::ALL {
            for language in [Language::En, Language::Ru] {
                assert!(
                    !text(language, key).trim().is_empty(),
                    "{language:?} is missing {key:?}"
                );
            }
        }
    }

    #[test]
    fn english_is_the_fallback_for_unknown_languages() {
        let system = Language::Ru;
        assert_eq!(resolve_language(Some("en"), system), Language::En);
        assert_eq!(resolve_language(Some("ru-RU"), system), Language::Ru);
        assert_eq!(resolve_language(Some("ru_RU"), system), Language::Ru);
        assert_eq!(resolve_language(Some("de"), system), Language::En);
        assert_eq!(resolve_language(Some("tr"), system), Language::En);
        assert_eq!(resolve_language(Some("system"), system), Language::Ru);
        assert_eq!(resolve_language(None, system), Language::Ru);
        assert_eq!(resolve_language(Some("  "), Language::En), Language::En);
        assert_eq!(Language::from_code("RU"), Some(Language::Ru));
        assert_eq!(Language::from_code("en-US"), Some(Language::En));
        assert_eq!(Language::from_code("de"), None);
    }

    #[test]
    fn russian_strings_are_actually_translated() {
        assert_eq!(text(Language::Ru, Key::MenuFile), "Файл");
        assert_ne!(
            text(Language::Ru, Key::SettingsFollow),
            text(Language::En, Key::SettingsFollow)
        );
        assert!(unsaved_title(Language::Ru, "a.txt").contains("a.txt"));
        assert!(cursor_label(Language::Ru, 3, 7).contains('3'));
        assert!(cursor_label(Language::En, 3, 7).contains("Ln 3"));
    }

    #[test]
    fn unsaved_message_adds_recovery_warning_only_when_needed() {
        for language in [Language::En, Language::Ru] {
            let plain = unsaved_message(language, false);
            assert_eq!(plain, text(language, Key::UnsavedMessage));
            let warned = unsaved_message(language, true);
            assert!(warned.starts_with(&plain));
            assert!(warned.ends_with(text(language, Key::RecoveryCloseWarning)));
            assert_ne!(warned, plain);
        }
        for key in [
            Key::RecoveryStatusFailed,
            Key::RecoveryCleanupFailed,
            Key::RecoveryRestoreFailed,
            Key::RecoveryDiscardFailed,
            Key::RecoveryCloseWarning,
        ] {
            assert_ne!(text(Language::En, key), text(Language::Ru, key));
        }
    }

    #[test]
    fn encoding_messages_are_localized_and_name_encodings_and_samples() {
        for language in [Language::En, Language::Ru] {
            for encoding in TextEncoding::ALL {
                assert!(!encoding_hint(language, *encoding).trim().is_empty());
                assert!(
                    !encoding_not_representable_title(language, *encoding)
                        .trim()
                        .is_empty()
                );
            }
            assert!(encoding_prompt_reopen(language, "a.txt").contains("a.txt"));
            assert!(encoding_prompt_save(language, "a.txt").contains("a.txt"));
            assert!(encoding_ambiguous_message(language, "a.txt").contains("a.txt"));
            let convert = convert_confirm_message(
                language,
                "a.txt",
                TextEncoding::Utf8,
                TextEncoding::Windows1251,
                true,
            );
            assert!(
                convert.contains("a.txt")
                    && convert.contains("UTF-8")
                    && convert.contains("Windows-1251")
            );
            let convert_new = convert_confirm_message(
                language,
                "Untitled",
                TextEncoding::Utf8,
                TextEncoding::Utf16LeBom,
                false,
            );
            assert!(convert_new.contains("UTF-16 LE"));
            let message = encoding_not_representable_message(
                language,
                TextEncoding::Windows1252,
                6,
                &['П', 'р', 'и'],
            );
            assert!(message.contains("6") && message.contains("Windows-1252"));
            assert!(message.contains('П') && message.contains('р'));
            let read_choice = ReadFileError::EncodingChoice {
                path: std::path::PathBuf::from("a.txt"),
                candidates: Vec::new(),
            };
            assert!(read_error_message(language, &read_choice).contains("a.txt"));
            let decode = ReadFileError::DecodeFailed {
                path: std::path::PathBuf::from("a.txt"),
                encoding: TextEncoding::Windows1251,
            };
            assert!(read_error_message(language, &decode).contains("Windows-1251"));
            let save = SaveError::Unrepresentable {
                path: std::path::PathBuf::from("a.txt"),
                encoding: TextEncoding::Windows1252,
                count: 2,
                samples: vec!['Ж'],
            };
            assert!(save_error_message(language, &save).contains("Windows-1252"));
            assert!(
                encoding_not_representable_message(language, TextEncoding::Windows1252, 1, &['Ж'])
                    .contains('Ж')
            );
        }
        let en_one =
            encoding_not_representable_message(Language::En, TextEncoding::Windows1252, 1, &['Ж']);
        assert!(en_one.contains("1 character that"));
        let en_many =
            encoding_not_representable_message(Language::En, TextEncoding::Windows1252, 5, &['Ж']);
        assert!(en_many.contains("5 characters that"));
        let ru_one =
            encoding_not_representable_message(Language::Ru, TextEncoding::Windows1252, 1, &['Ж']);
        assert!(ru_one.contains("1 символ, который"));
        let ru_few =
            encoding_not_representable_message(Language::Ru, TextEncoding::Windows1252, 2, &['Ж']);
        assert!(ru_few.contains("2 символа, которые"));
        let ru_many =
            encoding_not_representable_message(Language::Ru, TextEncoding::Windows1252, 5, &['Ж']);
        assert!(ru_many.contains("5 символов, которые"));
        let ru_eleven =
            encoding_not_representable_message(Language::Ru, TextEncoding::Windows1252, 11, &['Ж']);
        assert!(ru_eleven.contains("11 символов, которые"));
        let ru_twenty_one =
            encoding_not_representable_message(Language::Ru, TextEncoding::Windows1252, 21, &['Ж']);
        assert!(ru_twenty_one.contains("21 символ, который"));
        assert_ne!(
            encoding_not_representable_message(Language::En, TextEncoding::Cp866, 1, &['Ж']),
            encoding_not_representable_message(Language::Ru, TextEncoding::Cp866, 1, &['Ж'])
        );
    }

    #[test]
    fn loading_and_large_file_messages_are_localized() {
        for key in [
            Key::StatusOpening,
            Key::LoadingReading,
            Key::LoadingCancelling,
            Key::StatusLongLineWrapOff,
            Key::ErrorTooLargeTitle,
        ] {
            for language in [Language::En, Language::Ru] {
                assert!(
                    !text(language, key).trim().is_empty(),
                    "{language:?} is missing {key:?}"
                );
            }
            assert_ne!(text(Language::En, key), text(Language::Ru, key));
        }

        assert_eq!(format_megabytes(Language::En, 0), "0");
        assert_eq!(format_megabytes(Language::En, 1024 * 1024), "1");
        assert_eq!(format_megabytes(Language::En, 512 * 1024), "0.5");
        assert_eq!(format_megabytes(Language::Ru, 512 * 1024), "0,5");
        assert_eq!(format_megabytes(Language::En, 32 * 1024 * 1024), "32");
        assert_eq!(format_file_size(Language::En, 32 * 1024 * 1024), "32 MB");
        assert_eq!(format_file_size(Language::Ru, 32 * 1024 * 1024), "32 МБ");
        let thirty_two_and_half = 32 * 1024 * 1024 + 512 * 1024;
        assert_eq!(
            format_file_size(Language::En, thirty_two_and_half),
            "32.5 MB"
        );
        assert_eq!(
            format_file_size(Language::Ru, thirty_two_and_half),
            "32,5 МБ"
        );

        assert_eq!(
            loading_title(Language::En, "notes.txt"),
            "Opening “notes.txt”…"
        );
        assert_eq!(
            loading_title(Language::Ru, "notes.txt"),
            "Открытие файла «notes.txt»…"
        );
        assert_eq!(
            loading_progress(Language::En, 0, 32 * 1024 * 1024),
            "0 of 32 MB"
        );
        assert_eq!(
            loading_progress(Language::En, 16 * 1024 * 1024, 32 * 1024 * 1024),
            "16 of 32 MB"
        );
        assert_eq!(
            loading_progress(Language::Ru, thirty_two_and_half, 64 * 1024 * 1024),
            "32,5 из 64 МБ"
        );

        let path = std::path::PathBuf::from(r"C:\Notes\big.txt");
        let size = 33 * 1024 * 1024 + 512 * 1024;
        let en = too_large_message(Language::En, &path, size);
        assert!(en.contains("big.txt"));
        assert!(en.contains(&size.to_string()));
        assert!(en.contains("33.5 MB"));
        assert!(en.contains("32 MB"));
        assert!(en.contains("not loaded"));
        let ru = too_large_message(Language::Ru, &path, size);
        assert!(ru.contains("big.txt"));
        assert!(ru.contains("33,5 МБ"));
        assert!(ru.contains("32 МБ"));
        assert!(ru.contains("не загружался"));

        let error = ReadFileError::TooLarge {
            path: path.clone(),
            size,
        };
        assert_eq!(read_error_message(Language::En, &error), en);
        assert_eq!(read_error_message(Language::Ru, &error), ru);
        assert_eq!(error.user_message(), en);
        assert!(error.user_message().contains("32 MB"));

        let cancelled = ReadFileError::Cancelled;
        let en_cancelled = read_error_message(Language::En, &cancelled);
        let ru_cancelled = read_error_message(Language::Ru, &cancelled);
        assert!(en_cancelled.contains("cancelled"));
        assert!(ru_cancelled.contains("отменено"));
        assert_ne!(en_cancelled, ru_cancelled);

        let text_limit = 64 * 1024 * 1024;
        let text_bytes = 64 * 1024 * 1024 + 512 * 1024;
        let en = text_too_large_message(Language::En, &path, text_bytes, text_limit);
        assert!(en.contains("big.txt"));
        assert!(en.contains(&text_bytes.to_string()));
        assert!(en.contains("64.5 MB"));
        assert!(en.contains("64 MB"));
        assert!(en.contains("not loaded"));
        let ru = text_too_large_message(Language::Ru, &path, text_bytes, text_limit);
        assert!(ru.contains("big.txt"));
        assert!(ru.contains(&text_bytes.to_string()));
        assert!(ru.contains("64,5 МБ"));
        assert!(ru.contains("64 МБ"));
        assert!(ru.contains("не загружался"));
        let error = ReadFileError::TextTooLarge {
            path: path.clone(),
            text_bytes,
            limit: text_limit,
        };
        assert_eq!(read_error_message(Language::En, &error), en);
        assert_eq!(read_error_message(Language::Ru, &error), ru);
        assert_eq!(error.user_message(), en);
        assert!(error.user_message().contains("64 MB"));
        assert_ne!(en, ru);
    }

    #[test]
    fn localized_errors_keep_paths_and_avoid_document_text() {
        let path = std::path::PathBuf::from(r"C:\Notes\файл.txt");
        let read = ReadFileError::NotFound(path.clone());
        let en = read_error_message(Language::En, &read);
        let ru = read_error_message(Language::Ru, &read);
        assert!(en.contains("файл.txt") && ru.contains("файл.txt"));
        assert!(ru.contains("не найден"));
        let save = SaveError::Conflict(ConflictKind::ModifiedExternally);
        assert!(save_error_message(Language::Ru, &save).contains("изменился на диске"));
        let save = SaveError::ReadOnly(path.clone());
        assert!(save_error_message(Language::Ru, &save).contains("файл.txt"));
        let retargeted = SaveError::Conflict(ConflictKind::Retargeted);
        assert!(save_error_message(Language::En, &retargeted).contains("different file"));
        assert!(save_error_message(Language::Ru, &retargeted).contains("другой файл"));
        assert_ne!(
            conflict_retargeted_message(Language::En, "a.txt"),
            conflict_retargeted_message(Language::Ru, "a.txt")
        );
        let save_as_retargeted = save_as_retargeted_message(Language::En, "chosen-link.txt");
        assert!(save_as_retargeted.contains("chosen-link.txt"));
        assert!(save_as_retargeted.contains("did not write anything"));
        assert!(!save_as_retargeted.contains("opened"));
        assert_ne!(
            save_as_retargeted_message(Language::En, "a.txt"),
            save_as_retargeted_message(Language::Ru, "a.txt")
        );
        let read_loop = ReadFileError::SymlinkLoop(path.clone());
        assert!(read_error_message(Language::En, &read_loop).contains("symbolic link"));
        assert!(read_error_message(Language::Ru, &read_loop).contains("цикл"));
        assert_ne!(
            text(Language::En, Key::FileDialogErrorTitle),
            text(Language::Ru, Key::FileDialogErrorTitle)
        );
        assert!(text(Language::En, Key::FileDialogErrorMessage).contains("unchanged"));
        assert!(text(Language::Ru, Key::FileDialogErrorMessage).contains("не изменён"));
        let temp = std::path::PathBuf::from(r"C:\Notes\.файл.txt.rustypad-1-0.tmp");
        for error in [
            SaveError::SymlinkLoop(path.clone()),
            SaveError::ReplaceRemoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceMoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceIncomplete {
                path: path.clone(),
                temp: temp.clone(),
            },
        ] {
            for language in [Language::En, Language::Ru] {
                assert!(!save_error_message(language, &error).is_empty());
            }
        }
    }

    #[test]
    fn find_and_replace_strings_are_localized() {
        for key in [
            Key::ItemFind,
            Key::ItemFindNext,
            Key::ItemFindPrevious,
            Key::ItemReplace,
            Key::Find,
            Key::FindReplace,
            Key::FindReplaceAll,
            Key::FindMatchCase,
            Key::FindWholeWord,
            Key::FindNoMatches,
            Key::FindSearching,
            Key::ReplaceAllTitle,
        ] {
            assert!(!text(Language::En, key).trim().is_empty(), "{key:?}");
            assert!(!text(Language::Ru, key).trim().is_empty(), "{key:?}");
            assert_ne!(text(Language::En, key), text(Language::Ru, key), "{key:?}");
        }
        assert_eq!(find_counter(Language::En, 3, 12), "3 of 12");
        assert_eq!(find_counter(Language::Ru, 3, 12), "3 из 12");

        let en_one = replace_all_message(Language::En, 1, "notes.txt");
        assert_eq!(
            en_one,
            "Replace 1 match in “notes.txt”? You can undo this with Undo."
        );
        let en_many = replace_all_message(Language::En, 5, "notes.txt");
        assert!(en_many.contains("Replace 5 matches in “notes.txt”?"));
        assert!(en_many.contains("Undo"));

        let name = "заметки.txt";
        let ru_one = replace_all_message(Language::Ru, 1, name);
        assert!(ru_one.contains("Заменить 1 совпадение в документе «заметки.txt»?"));
        assert!(ru_one.contains("«Отменить»"));
        let ru_few = replace_all_message(Language::Ru, 2, name);
        assert!(ru_few.contains("Заменить 2 совпадения в документе «заметки.txt»?"));
        let ru_few_4 = replace_all_message(Language::Ru, 4, name);
        assert!(ru_few_4.contains("4 совпадения"));
        let ru_many = replace_all_message(Language::Ru, 5, name);
        assert!(ru_many.contains("Заменить 5 совпадений в документе «заметки.txt»?"));
        let ru_eleven = replace_all_message(Language::Ru, 11, name);
        assert!(ru_eleven.contains("11 совпадений"));
        let ru_twenty_one = replace_all_message(Language::Ru, 21, name);
        assert!(ru_twenty_one.contains("21 совпадение"));
        assert_ne!(ru_one, en_one);
    }

    #[test]
    fn editor_font_dialog_strings_are_localized() {
        for key in [
            Key::SettingsEditor,
            Key::ItemEditorFont,
            Key::EditorFontTitle,
            Key::EditorFontScopeNote,
            Key::EditorFontCustom,
            Key::EditorFontFamily,
            Key::EditorFontSearch,
            Key::EditorFontRecommended,
            Key::EditorFontAll,
            Key::EditorFontNoMatches,
            Key::EditorFontSize,
            Key::EditorFontPreview,
            Key::ButtonApply,
        ] {
            assert!(!text(Language::En, key).trim().is_empty(), "{key:?}");
            assert!(!text(Language::Ru, key).trim().is_empty(), "{key:?}");
            assert_ne!(text(Language::En, key), text(Language::Ru, key), "{key:?}");
        }
        assert_eq!(text(Language::En, Key::SettingsEditor), "Editor");
        assert_eq!(text(Language::Ru, Key::SettingsEditor), "Редактор");
        assert_eq!(text(Language::En, Key::ItemEditorFont), "Editor Font…");
        assert_eq!(text(Language::Ru, Key::ItemEditorFont), "Шрифт редактора…");
        assert_eq!(text(Language::En, Key::ButtonApply), "Apply");
        assert_eq!(text(Language::Ru, Key::ButtonApply), "Применить");

        let sample_en = text(Language::En, Key::EditorFontSample);
        let sample_ru = text(Language::Ru, Key::EditorFontSample);
        assert_eq!(
            sample_en, sample_ru,
            "sample text is the same in both languages"
        );
        assert!(sample_en.contains("The quick brown fox."));
        assert!(sample_en.contains("Съешь же ещё этих мягких булок."));
        assert!(sample_en.contains("0123456789"));

        assert_eq!(
            editor_font_summary(Language::En, "Consolas", 15),
            "Current: Consolas, 15 px"
        );
        assert_eq!(
            editor_font_summary(Language::Ru, "Consolas", 15),
            "Сейчас: Consolas, 15 px"
        );
        assert_eq!(editor_font_px(15), "15 px");
        assert_eq!(editor_font_px(9), "9 px");
    }

    #[test]
    fn session_restore_labels_and_notices_are_localized() {
        assert_eq!(
            text(Language::En, Key::SettingsRestoreSession),
            "Restore last session"
        );
        assert_eq!(
            text(Language::Ru, Key::SettingsRestoreSession),
            "Восстанавливать последнюю сессию"
        );
        let names = vec!["notes.txt".to_string(), "todo.txt".to_string()];
        assert_eq!(
            session_missing_notice(Language::En, &names),
            "Not reopened (not found): notes.txt, todo.txt"
        );
        assert_eq!(
            session_missing_notice(Language::Ru, &names),
            "Не открыты (не найдены): notes.txt, todo.txt"
        );
        assert_eq!(
            session_skipped_notice(Language::En, &names),
            "Not restored: notes.txt, todo.txt"
        );
        assert_eq!(
            session_skipped_notice(Language::Ru, &names),
            "Не восстановлены: notes.txt, todo.txt"
        );
        let many: Vec<String> = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"]
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        assert_eq!(format_session_names(&many), "a.txt, b.txt, c.txt, …");
        assert_eq!(
            session_missing_notice(Language::En, &many),
            "Not reopened (not found): a.txt, b.txt, c.txt, …"
        );
        assert_eq!(format_session_names(&names[..1]), "notes.txt");
        assert_eq!(format_session_names(&[]), "");
        assert_eq!(session_skipped_notice(Language::En, &[]), "Not restored:");
    }

    #[test]
    fn line_numbers_label_is_localized() {
        assert_eq!(text(Language::En, Key::ItemLineNumbers), "Line Numbers");
        assert_eq!(text(Language::Ru, Key::ItemLineNumbers), "Номера строк");
        assert_ne!(
            text(Language::En, Key::ItemLineNumbers),
            text(Language::Ru, Key::ItemLineNumbers)
        );
    }

    #[test]
    fn recent_and_drop_labels_are_localized_in_both_languages() {
        let pairs = [
            (Key::RecentSection, "Recent files", "Недавние файлы"),
            (
                Key::RecentClear,
                "Clear Recent Files",
                "Очистить список недавних",
            ),
            (Key::RecentMissing, "not found", "не найден"),
            (
                Key::DropFoldersTitle,
                "Folders were skipped",
                "Папки пропущены",
            ),
            (
                Key::DropTooManyTitle,
                "Too many files at once",
                "Слишком много файлов",
            ),
        ];
        for (key, english, russian) in pairs {
            assert_eq!(text(Language::En, key), english, "{key:?}");
            assert_eq!(text(Language::Ru, key), russian, "{key:?}");
            assert_ne!(text(Language::En, key), text(Language::Ru, key));
            assert!(Key::ALL.contains(&key), "{key:?} missing from Key::ALL");
        }
        assert_eq!(
            text(Language::En, Key::ErrorTooLargeTitle),
            "File is too large to open"
        );
        assert_eq!(
            text(Language::Ru, Key::ErrorTooLargeTitle),
            "Файл слишком большой"
        );
    }

    #[test]
    fn drop_notice_messages_are_localized_and_include_counts() {
        let en_folders = drop_folders_message(Language::En, 3);
        assert_eq!(
            en_folders,
            "Folders can't be opened in rustypad (skipped: 3). Any dropped files were opened in tabs."
        );
        let ru_folders = drop_folders_message(Language::Ru, 3);
        assert!(ru_folders.contains('3'));
        assert!(ru_folders.contains("если они были"));
        assert_ne!(ru_folders, en_folders);
        assert_ne!(drop_folders_message(Language::En, 1), en_folders);

        let en_many = drop_too_many_message(Language::En, 24, 20);
        assert_eq!(
            en_many,
            "24 files were dropped; the limit is 20. The first 20 files were opened and the rest were skipped."
        );
        let ru_many = drop_too_many_message(Language::Ru, 24, 20);
        assert!(ru_many.contains("24") && ru_many.contains("20"));
        assert_ne!(ru_many, en_many);
    }

    #[test]
    fn snapshot_time_formatting_matches_localized_examples() {
        assert_eq!(
            format_snapshot_time(Language::En, 2026, 12, 29, 14, 5),
            "Dec 29, 2026, 14:05"
        );
        assert_eq!(
            format_snapshot_time(Language::Ru, 2026, 12, 29, 14, 5),
            "29 дек. 2026 г., 14:05"
        );
        assert_eq!(
            format_snapshot_time(Language::En, 2026, 1, 1, 0, 0),
            "Jan 1, 2026, 00:00"
        );
        assert_eq!(
            format_snapshot_time(Language::Ru, 2026, 1, 1, 0, 0),
            "1 янв. 2026 г., 00:00"
        );
        assert_eq!(
            format_snapshot_time(Language::En, 2026, 5, 9, 12, 5),
            "May 9, 2026, 12:05"
        );
        assert_eq!(
            format_snapshot_time(Language::Ru, 2026, 5, 9, 12, 5),
            "9 мая 2026 г., 12:05"
        );
        assert_eq!(
            format_snapshot_time(Language::Ru, 2026, 6, 30, 23, 59),
            "30 июня 2026 г., 23:59"
        );
        assert_eq!(
            format_snapshot_time(Language::Ru, 2026, 7, 1, 9, 7),
            "1 июля 2026 г., 09:07"
        );
        let expected_en = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let expected_ru = [
            "янв.",
            "февр.",
            "мар.",
            "апр.",
            "мая",
            "июня",
            "июля",
            "авг.",
            "сент.",
            "окт.",
            "нояб.",
            "дек.",
        ];
        for index in 0..12 {
            let month = index as u32 + 1;
            let en = format_snapshot_time(Language::En, 2026, month, 15, 8, 4);
            assert_eq!(en, format!("{} 15, 2026, 08:04", expected_en[index]));
            let ru = format_snapshot_time(Language::Ru, 2026, month, 15, 8, 4);
            assert_eq!(ru, format!("15 {} 2026 г., 08:04", expected_ru[index]));
        }
        // Out-of-range months clamp to January/December instead of panicking.
        assert_eq!(
            format_snapshot_time(Language::En, 2026, 0, 1, 0, 0),
            "Jan 1, 2026, 00:00"
        );
        assert_eq!(
            format_snapshot_time(Language::En, 2026, 13, 1, 0, 0),
            "Dec 1, 2026, 00:00"
        );
    }

    #[test]
    fn snapshot_time_ms_conversion_is_safe_and_localized() {
        let en = format_snapshot_time_ms(Language::En, 1_767_000_000_000);
        assert_ne!(en, UNKNOWN_SNAPSHOT_TIME);
        assert!(en.contains(':'), "time present: {en}");
        assert!(en.contains(", 2025,"), "year present: {en}");
        let ru = format_snapshot_time_ms(Language::Ru, 1_767_000_000_000);
        assert!(ru.contains(" г., "), "{ru}");
        assert_ne!(en, ru);
        // Unix epoch and huge out-of-range values never panic.
        assert_ne!(
            format_snapshot_time_ms(Language::En, 0),
            UNKNOWN_SNAPSHOT_TIME
        );
        assert_eq!(
            format_snapshot_time_ms(Language::En, u64::MAX),
            UNKNOWN_SNAPSHOT_TIME
        );
        assert_eq!(
            format_snapshot_time_ms(Language::Ru, u64::MAX),
            UNKNOWN_SNAPSHOT_TIME
        );
        // The pure civil conversion matches known UTC instants on every
        // platform (and is the documented non-Windows fallback).
        assert_eq!(utc_snapshot_date_time(0), Some((1970, 1, 1, 0, 0)));
        assert_eq!(utc_snapshot_date_time(86_400_000), Some((1970, 1, 2, 0, 0)));
        assert_eq!(
            utc_snapshot_date_time(1_767_000_000_000),
            Some((2025, 12, 29, 9, 20))
        );
        assert_eq!(utc_snapshot_date_time(u64::MAX), None);
        #[cfg(not(windows))]
        {
            // The non-Windows fallback formats deterministic UTC time.
            assert_eq!(
                format_snapshot_time_ms(Language::En, 0),
                "Jan 1, 1970, 00:00"
            );
            assert_eq!(
                format_snapshot_time_ms(Language::En, 86_400_000),
                "Jan 2, 1970, 00:00"
            );
            assert_eq!(
                format_snapshot_time_ms(Language::En, 1_767_000_000_000),
                "Dec 29, 2025, 09:20"
            );
        }
    }

    #[test]
    fn recovery_manager_labels_and_delete_message_are_localized() {
        let pairs = [
            (
                Key::ItemRecoverySnapshots,
                "Recovery Snapshots…",
                "Снимки восстановления…",
            ),
            (
                Key::RecoveryManagerTitle,
                "Recovery snapshots",
                "Снимки восстановления",
            ),
            (
                Key::RecoveryManagerEmptyTitle,
                "No recovery snapshots",
                "Снимков восстановления нет",
            ),
            (Key::RecoveryManagerRefresh, "Refresh", "Обновить"),
            (
                Key::RecoverySnapshotNoPath,
                "Unsaved document",
                "Несохранённый документ",
            ),
            (
                Key::RecoverySnapshotLive,
                "Open in another window",
                "Открыт в другом окне",
            ),
            (Key::ButtonDelete, "Delete", "Удалить"),
            (
                Key::RecoveryDeleteTitle,
                "Delete recovery snapshot?",
                "Удалить снимок восстановления?",
            ),
        ];
        for (key, english, russian) in pairs {
            assert_eq!(text(Language::En, key), english, "{key:?}");
            assert_eq!(text(Language::Ru, key), russian, "{key:?}");
            assert!(Key::ALL.contains(&key), "{key:?} missing from Key::ALL");
        }
        for key in [
            Key::RecoveryManagerIntro,
            Key::RecoveryManagerEmptyNote,
            Key::RecoveryManagerLoadError,
        ] {
            assert!(!text(Language::En, key).trim().is_empty(), "{key:?}");
            assert!(!text(Language::Ru, key).trim().is_empty(), "{key:?}");
            assert_ne!(text(Language::En, key), text(Language::Ru, key), "{key:?}");
        }
        let empty_note_en = text(Language::En, Key::RecoveryManagerEmptyNote);
        assert!(empty_note_en.contains("other rustypad windows"));
        assert!(empty_note_en.contains("still open"));
        assert!(empty_note_en.contains("not listed"));
        let empty_note_ru = text(Language::Ru, Key::RecoveryManagerEmptyNote);
        assert!(empty_note_ru.contains("других окон"));
        assert!(empty_note_ru.contains("ещё открытых"));
        assert!(empty_note_ru.contains("не входят"));
        let en = recovery_delete_message(Language::En, "notes.txt", "Dec 29, 2026, 14:05");
        assert!(en.contains("notes.txt"));
        assert!(en.contains("Dec 29, 2026, 14:05"));
        assert!(en.contains("cannot be undone"));
        assert!(en.contains("disk is not changed"));
        let ru = recovery_delete_message(Language::Ru, "notes.txt", "29 дек. 2026 г., 14:05");
        assert!(ru.contains("notes.txt"));
        assert!(ru.contains("29 дек. 2026 г., 14:05"));
        assert!(ru.contains("нельзя отменить"));
        assert!(ru.contains("не изменится"));
        assert_ne!(en, ru);
    }

    #[test]
    fn accessibility_labels_are_localized_and_registered() {
        for key in [
            Key::A11yMenuBar,
            Key::A11yTabs,
            Key::A11yCloseTab,
            Key::A11yNewTab,
            Key::A11yScrollTabsLeft,
            Key::A11yScrollTabsRight,
            Key::A11yDismissNotice,
            Key::A11yCloseFind,
            Key::A11yDocumentText,
            Key::A11yDecreaseFontSize,
            Key::A11yIncreaseFontSize,
            Key::A11yChangeEncoding,
        ] {
            assert!(Key::ALL.contains(&key), "{key:?} missing from Key::ALL");
            let en = text(Language::En, key);
            let ru = text(Language::Ru, key);
            assert!(!en.trim().is_empty(), "{key:?} English empty");
            assert!(!ru.trim().is_empty(), "{key:?} Russian empty");
            assert_ne!(en, ru, "{key:?} must be translated");
        }
        assert_eq!(text(Language::En, Key::A11yMenuBar), "Main menu");
        assert_eq!(text(Language::Ru, Key::A11yMenuBar), "Главное меню");
        assert_eq!(text(Language::En, Key::A11yCloseTab), "Close tab");
        assert_eq!(text(Language::Ru, Key::A11yCloseTab), "Закрыть вкладку");
    }
}
