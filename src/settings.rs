//! Persistent editor settings stored as JSON in the user's profile.
//!
//! rustypad never stores document contents here. Only presentation preferences
//! (appearance mode, local theme, word wrap, line numbers, the optional editor
//! font/size override and the session-restore toggle) are kept. Appearance
//! defaults to following RustyFiles' `look.json`; a local theme and editor
//! typography overrides are explicit choices the user makes from the Settings
//! menu.
//!
//! Settings live in `%APPDATA%\rustypad\settings.json` on Windows, outside the
//! versioned add-on folder so updates and removals never touch them. An earlier
//! 0.1.0 build stored the file in `%APPDATA%\RustyPad\settings.json`; it is
//! read once as a fallback and left untouched. `RUSTYPAD_CONFIG_DIR` redirects
//! settings (and the recent-files list, recovery snapshots and session files)
//! to an isolated folder for tests.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::fonts;

/// Environment variable that overrides the settings directory (for tests).
pub const CONFIG_DIR_ENV: &str = "RUSTYPAD_CONFIG_DIR";

/// Theme preference selected by the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeSetting {
    /// Follow the Windows light/dark setting.
    #[default]
    System,
    /// Always use the light palette.
    Light,
    /// Always use the dark palette.
    Dark,
    /// Always use the opaque Black theme.
    Black,
}

impl ThemeSetting {
    /// Parses a case-insensitive theme name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }
}

/// Where the appearance comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppearanceMode {
    /// Follow RustyFiles' `look.json` when present, system when standalone.
    #[default]
    FollowRustyFiles,
    /// Use rustypad's own built-in theme instead of RustyFiles' theme.
    Local,
}

/// User preferences that survive restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Follow RustyFiles' look, or use the local theme override.
    pub appearance: AppearanceMode,
    /// Local theme override, used only when `appearance` is `Local`.
    pub theme: ThemeSetting,
    /// Soft-wrap long lines in the editor.
    pub word_wrap: bool,
    /// Show line numbers in the editor gutter (defaults on for existing files).
    pub line_numbers: bool,
    /// Explicit editor font family override; `None` follows RustyFiles' look font.
    pub editor_font: Option<String>,
    /// Explicit editor font size in logical pixels (9..=32); `None` follows
    /// `text_percent`. Out-of-range persisted values normalize to `None`.
    pub editor_font_size: Option<u16>,
    /// Reopen the saved-path tabs of the last dead rustypad process on startup.
    pub restore_session: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::FollowRustyFiles,
            theme: ThemeSetting::System,
            word_wrap: true,
            line_numbers: true,
            editor_font: None,
            editor_font_size: None,
            restore_session: true,
        }
    }
}

impl Settings {
    /// Reads settings from `path`. A missing, unreadable, or malformed file
    /// falls back to defaults field by field. A legacy 0.1.0 file (`theme`,
    /// `word_wrap` only) keeps its word wrap and local theme value but does
    /// not switch appearance away from Follow RustyFiles: an old System/Light/
    /// Dark choice must never block synchronization with RustyFiles.
    pub fn load_from(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        Self::parse_json(&bytes)
    }

    /// Parses settings JSON leniently.
    pub fn parse_json(bytes: &[u8]) -> Self {
        let mut settings = Self::default();
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
            return settings;
        };
        let Some(object) = value.as_object() else {
            return settings;
        };
        if let Some(word_wrap) = object.get("word_wrap").and_then(|v| v.as_bool()) {
            settings.word_wrap = word_wrap;
        }
        if let Some(line_numbers) = object.get("line_numbers").and_then(|v| v.as_bool()) {
            settings.line_numbers = line_numbers;
        }
        if let Some(editor_font) = object
            .get("editor_font")
            .and_then(|v| v.as_str())
            .and_then(fonts::normalize_override_family)
        {
            settings.editor_font = Some(editor_font);
        }
        if let Some(size) = object
            .get("editor_font_size")
            .and_then(|v| v.as_u64())
            .and_then(|size| u16::try_from(size).ok())
        {
            settings.editor_font_size = fonts::normalize_override_size(size);
        }
        if let Some(restore_session) = object.get("restore_session").and_then(|v| v.as_bool()) {
            settings.restore_session = restore_session;
        }
        if let Some(theme) = object
            .get("theme")
            .and_then(|v| v.as_str())
            .and_then(ThemeSetting::parse)
        {
            settings.theme = theme;
        }
        if let Some(appearance) = object.get("appearance").and_then(|v| v.as_str()) {
            settings.appearance = match appearance.trim().to_ascii_lowercase().as_str() {
                "local" => AppearanceMode::Local,
                // "follow_rustyfiles", unknown future values and typos all
                // stay on the safe default of following RustyFiles.
                _ => AppearanceMode::FollowRustyFiles,
            };
        }
        settings
    }

    /// Writes settings to `path` atomically through a sibling temporary file.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let Some(parent) = path.parent() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "settings path has no folder",
            ));
        };
        fs::create_dir_all(parent)?;
        let json = serde_json::to_vec_pretty(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let temp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&temp, json)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }

    /// The override directory from `RUSTYPAD_CONFIG_DIR`, if set.
    pub fn config_override() -> Option<PathBuf> {
        std::env::var_os(CONFIG_DIR_ENV)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }

    /// Default settings path: `%APPDATA%\rustypad\settings.json` on Windows;
    /// `$XDG_CONFIG_HOME/rustypad/settings.json` or
    /// `~/.config/rustypad/settings.json` elsewhere. `RUSTYPAD_CONFIG_DIR`
    /// redirects it to `<dir>\settings.json`.
    pub fn default_path() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            settings_path_in(override_dir.as_deref(), appdata.as_deref())
        }
        #[cfg(not(windows))]
        {
            let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            settings_path_in(override_dir.as_deref(), xdg.as_deref(), home.as_deref())
        }
    }

    /// Path of the recent-files list (`recent.json`). It sits beside
    /// `settings.json` (including under `RUSTYPAD_CONFIG_DIR`), never inside
    /// the versioned add-on folder.
    pub fn recent_path() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            recent_path_in(override_dir.as_deref(), appdata.as_deref())
        }
        #[cfg(not(windows))]
        {
            let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            recent_path_in(override_dir.as_deref(), xdg.as_deref(), home.as_deref())
        }
    }

    /// Path of the 0.1.0 settings file, read only as a fallback.
    pub fn legacy_path() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            let appdata = std::env::var_os("APPDATA").filter(|v| !v.is_empty())?;
            Some(
                PathBuf::from(appdata)
                    .join("RustyPad")
                    .join("settings.json"),
            )
        }
        #[cfg(not(windows))]
        {
            // The non-Windows path did not change; there is no separate legacy file.
            None
        }
    }

    /// Loads settings from the default location (with legacy fallback), or
    /// returns defaults. An explicit `RUSTYPAD_CONFIG_DIR` never reads the
    /// user's real profile.
    pub fn load() -> Self {
        if let Some(dir) = Self::config_override() {
            return Self::load_from(&dir.join("settings.json"));
        }
        let Some(path) = Self::default_path() else {
            return Self::default();
        };
        if path.exists() {
            return Self::load_from(&path);
        }
        if let Some(legacy) = Self::legacy_path()
            && legacy != path
            && legacy.exists()
        {
            return Self::load_from(&legacy);
        }
        Self::default()
    }

    /// Persists settings to the default location; failures are non-fatal.
    pub fn save(&self) {
        if let Some(path) = Self::default_path() {
            let _ = self.save_to(&path);
        }
    }

    /// Directory for per-process session metadata files. It sits beside the
    /// recovery folder (or under `%LOCALAPPDATA%\rustypad\session`, falling
    /// back to `%APPDATA%\rustypad\session`), never inside the versioned
    /// add-on folder. `RUSTYPAD_CONFIG_DIR` redirects it to `<dir>\session`.
    pub fn session_dir() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            session_dir_in(
                override_dir.as_deref(),
                local.as_deref(),
                appdata.as_deref(),
            )
        }
        #[cfg(not(windows))]
        {
            let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            session_dir_in(override_dir.as_deref(), data.as_deref(), home.as_deref())
        }
    }

    /// Directory for unsaved-document recovery snapshots. It sits beside the
    /// settings (or under `%LOCALAPPDATA%\rustypad\recovery`), never inside the
    /// versioned add-on folder.
    pub fn recovery_dir() -> Option<PathBuf> {
        let override_dir = Self::config_override();
        #[cfg(windows)]
        {
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
            recovery_dir_in(
                override_dir.as_deref(),
                local.as_deref(),
                appdata.as_deref(),
            )
        }
        #[cfg(not(windows))]
        {
            let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
            let home = std::env::var_os("HOME").map(PathBuf::from);
            recovery_dir_in(override_dir.as_deref(), data.as_deref(), home.as_deref())
        }
    }
}

/// Pure Windows path rule for settings.
#[cfg(windows)]
pub fn settings_path_in(override_dir: Option<&Path>, appdata: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("settings.json"));
    }
    let appdata = appdata.filter(|dir| !dir.as_os_str().is_empty())?;
    Some(appdata.join("rustypad").join("settings.json"))
}

/// Pure non-Windows path rule for settings.
#[cfg(not(windows))]
pub fn settings_path_in(
    override_dir: Option<&Path>,
    xdg_config_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("settings.json"));
    }
    let base = if let Some(dir) = xdg_config_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".config")
    };
    Some(base.join("rustypad").join("settings.json"))
}

/// Pure Windows path rule for the recent-files list beside settings.
#[cfg(windows)]
pub fn recent_path_in(override_dir: Option<&Path>, appdata: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recent.json"));
    }
    let appdata = appdata.filter(|dir| !dir.as_os_str().is_empty())?;
    Some(appdata.join("rustypad").join("recent.json"))
}

/// Pure non-Windows path rule for the recent-files list beside settings.
#[cfg(not(windows))]
pub fn recent_path_in(
    override_dir: Option<&Path>,
    xdg_config_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recent.json"));
    }
    let base = if let Some(dir) = xdg_config_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".config")
    };
    Some(base.join("rustypad").join("recent.json"))
}

/// Pure Windows recovery directory rule.
#[cfg(windows)]
pub fn recovery_dir_in(
    override_dir: Option<&Path>,
    local_appdata: Option<&Path>,
    appdata: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recovery"));
    }
    let base = local_appdata
        .filter(|dir| !dir.as_os_str().is_empty())
        .or_else(|| appdata.filter(|dir| !dir.as_os_str().is_empty()))?;
    Some(base.join("rustypad").join("recovery"))
}

/// Pure non-Windows recovery directory rule.
#[cfg(not(windows))]
pub fn recovery_dir_in(
    override_dir: Option<&Path>,
    xdg_data_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("recovery"));
    }
    let base = if let Some(dir) = xdg_data_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".local")
            .join("share")
    };
    Some(base.join("rustypad").join("recovery"))
}

/// Pure Windows session directory rule.
#[cfg(windows)]
pub fn session_dir_in(
    override_dir: Option<&Path>,
    local_appdata: Option<&Path>,
    appdata: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("session"));
    }
    let base = local_appdata
        .filter(|dir| !dir.as_os_str().is_empty())
        .or_else(|| appdata.filter(|dir| !dir.as_os_str().is_empty()))?;
    Some(base.join("rustypad").join("session"))
}

/// Pure non-Windows session directory rule.
#[cfg(not(windows))]
pub fn session_dir_in(
    override_dir: Option<&Path>,
    xdg_data_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir.filter(|dir| !dir.as_os_str().is_empty()) {
        return Some(dir.join("session"));
    }
    let base = if let Some(dir) = xdg_data_home.filter(|dir| !dir.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        home.filter(|dir| !dir.as_os_str().is_empty())?
            .join(".local")
            .join("share")
    };
    Some(base.join("rustypad").join("session"))
}

/// Reads `CONFIG_DIR_ENV` from a supplied environment value (used by tests and
/// callers holding an alternative environment).
pub fn override_from_env_value(value: Option<&OsStr>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustypad-settings-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_follow_rustyfiles_and_wrap_lines() {
        let settings = Settings::default();
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::System);
        assert!(settings.word_wrap);
        assert!(settings.line_numbers);
        assert_eq!(settings.editor_font, None);
        assert_eq!(settings.editor_font_size, None);
        assert!(settings.restore_session);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("settings.json");
        let settings = Settings {
            appearance: AppearanceMode::Local,
            theme: ThemeSetting::Black,
            word_wrap: false,
            line_numbers: false,
            editor_font: Some("Cascadia Mono".to_string()),
            editor_font_size: Some(18),
            restore_session: false,
        };
        settings.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path), settings);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"appearance\": \"local\""));
        assert!(text.contains("\"theme\": \"black\""));
        assert!(text.contains("\"line_numbers\": false"));
        assert!(text.contains("\"editor_font\": \"Cascadia Mono\""));
        assert!(text.contains("\"editor_font_size\": 18"));
        assert!(text.contains("\"restore_session\": false"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_session_defaults_on_and_parses_leniently() {
        assert!(Settings::default().restore_session);
        let legacy = Settings::parse_json(
            br#"{"appearance":"follow_rusty_files","theme":"system","word_wrap":true,"line_numbers":true}"#,
        );
        assert!(
            legacy.restore_session,
            "existing settings keep session restore on"
        );
        assert!(!Settings::parse_json(br#"{"restore_session":false}"#).restore_session);
        assert!(Settings::parse_json(br#"{"restore_session":true}"#).restore_session);
        // Wrong types and unknown future values keep the safe default.
        for json in [
            br#"{"restore_session":"false"}"#.as_slice(),
            br#"{"restore_session":0}"#,
            br#"{"restore_session":null}"#,
        ] {
            assert!(Settings::parse_json(json).restore_session, "{json:?}");
        }

        let dir = temp_dir("restore-session-roundtrip");
        let path = dir.join("settings.json");
        let off = Settings {
            restore_session: false,
            ..Settings::default()
        };
        off.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path), off);
        let default = Settings::default();
        default.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path), default);
        assert!(Settings::load_from(&path).restore_session);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn version_011_settings_migrate_to_new_defaults() {
        let settings = Settings::parse_json(
            br#"{"appearance":"follow_rusty_files","theme":"system","word_wrap":true}"#,
        );
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::System);
        assert!(settings.word_wrap);
        assert!(
            settings.line_numbers,
            "existing settings get line numbers ON"
        );
        assert_eq!(settings.editor_font, None);
        assert_eq!(settings.editor_font_size, None);
    }

    #[test]
    fn editor_font_overrides_parse_and_invalid_values_fall_back() {
        let settings = Settings::parse_json(
            br#"{"line_numbers":false,"editor_font":"  Cascadia Mono  ","editor_font_size":20}"#,
        );
        assert!(!settings.line_numbers);
        assert_eq!(settings.editor_font.as_deref(), Some("Cascadia Mono"));
        assert_eq!(settings.editor_font_size, Some(20));

        let defaults = Settings::default();
        for json in [
            br#"{"line_numbers":"no","editor_font":null,"editor_font_size":null}"#.as_slice(),
            br#"{"line_numbers":1,"editor_font":"   ","editor_font_size":"20"}"#,
            br#"{"editor_font":"","editor_font_size":-5}"#,
            br#"{"editor_font":"bad\nfont","editor_font_size":0}"#,
            br#"{"editor_font":"bad\u0007font","editor_font_size":7}"#,
            br#"{"editor_font":"\tbad\tfont","editor_font_size":99999}"#,
            br#"{"editor_font_size":33}"#,
            br#"{"editor_font_size":48}"#,
        ] {
            let parsed = Settings::parse_json(json);
            assert_eq!(parsed.line_numbers, defaults.line_numbers, "{json:?}");
            assert_eq!(parsed.editor_font, None, "{json:?}");
            assert_eq!(parsed.editor_font_size, None, "{json:?}");
        }

        // The GPUI sentinel is never accepted as a persisted override, while
        // a valid size in the same file is kept.
        for sentinel in [".SystemUIFont", ".systemuifont", "  .SystemUIFont  "] {
            let json = format!(r#"{{"editor_font":"{sentinel}","editor_font_size":15}}"#);
            let parsed = Settings::parse_json(json.as_bytes());
            assert_eq!(parsed.editor_font, None, "{sentinel:?}");
            assert_eq!(parsed.editor_font_size, Some(15), "{sentinel:?}");
        }

        let long = format!(r#"{{"editor_font":"{}"}}"#, "x".repeat(129));
        assert_eq!(Settings::parse_json(long.as_bytes()).editor_font, None);

        let edge = Settings::parse_json(br#"{"editor_font_size":9,"editor_font":"x"}"#);
        assert_eq!(edge.editor_font_size, Some(9));
        let edge = Settings::parse_json(br#"{"editor_font_size":32,"editor_font":"x"}"#);
        assert_eq!(edge.editor_font_size, Some(32));

        // Previously valid 8 px and 33..=48 px overrides now fall back to
        // following the look typography.
        for old in [8u16, 33, 40, 48] {
            let json = format!(r#"{{"editor_font_size":{old}}}"#);
            assert_eq!(Settings::parse_json(json.as_bytes()).editor_font_size, None);
        }
    }

    #[test]
    fn editor_font_overrides_survive_save_and_load() {
        let dir = temp_dir("font-overrides");
        let path = dir.join("settings.json");
        let settings = Settings {
            editor_font: Some("Consolas".to_string()),
            editor_font_size: Some(22),
            ..Settings::default()
        };
        settings.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path);
        assert_eq!(loaded.editor_font.as_deref(), Some("Consolas"));
        assert_eq!(loaded.editor_font_size, Some(22));
        assert!(loaded.line_numbers);

        let reset = Settings::default();
        reset.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path);
        assert_eq!(loaded.editor_font, None);
        assert_eq!(loaded.editor_font_size, None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_legacy_theme_value_never_blocks_following_rustyfiles() {
        let settings = Settings::parse_json(br#"{"theme":"dark","word_wrap":false}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::Dark);
        assert!(!settings.word_wrap);
        let settings = Settings::parse_json(br#"{"theme":"light"}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert_eq!(settings.theme, ThemeSetting::Light);
        assert!(settings.word_wrap);
    }

    #[test]
    fn unknown_fields_and_broken_files_fall_back_safely() {
        assert_eq!(Settings::parse_json(b"{ not json"), Settings::default());
        assert_eq!(Settings::parse_json(b""), Settings::default());
        assert_eq!(Settings::parse_json(b"[]"), Settings::default());
        let settings = Settings::parse_json(
            br#"{"appearance":"future-mode","theme":"neon","word_wrap":"yes","extra":1}"#,
        );
        assert_eq!(settings, Settings::default());
        let settings =
            Settings::parse_json(br#"{"appearance":"follow_rustyfiles","word_wrap":false}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        assert!(!settings.word_wrap);
        let settings = Settings::parse_json(br#"{"appearance":"local","theme":"black"}"#);
        assert_eq!(settings.appearance, AppearanceMode::Local);
        assert_eq!(settings.theme, ThemeSetting::Black);
        assert!(settings.word_wrap);
    }

    #[test]
    fn missing_and_corrupt_paths_fall_back_to_defaults() {
        let dir = temp_dir("broken");
        let path = dir.join("settings.json");
        assert_eq!(Settings::load_from(&path), Settings::default());
        fs::write(&path, b"{ not json").unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
        fs::write(&path, br#"{"word_wrap":false}"#).unwrap();
        let partial = Settings::load_from(&path);
        assert!(!partial.word_wrap);
        assert_eq!(partial.appearance, AppearanceMode::FollowRustyFiles);
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn settings_and_recovery_paths_stay_outside_addon_folders() {
        let override_dir = Path::new(r"C:\Tests\cfg");
        let appdata = Path::new(r"C:\Users\me\AppData\Roaming");
        let local = Path::new(r"C:\Users\me\AppData\Local");
        assert_eq!(
            settings_path_in(Some(override_dir), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\settings.json"))
        );
        assert_eq!(
            settings_path_in(None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\settings.json"
            ))
        );
        assert_eq!(settings_path_in(None, None), None);
        assert_eq!(
            recovery_dir_in(Some(override_dir), Some(local), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\recovery"))
        );
        assert_eq!(
            recovery_dir_in(None, Some(local), Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Local\rustypad\recovery"
            ))
        );
        assert_eq!(
            recovery_dir_in(None, None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\recovery"
            ))
        );
        assert_eq!(
            session_dir_in(Some(override_dir), Some(local), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\session"))
        );
        assert_eq!(
            session_dir_in(None, Some(local), Some(appdata)),
            Some(PathBuf::from(r"C:\Users\me\AppData\Local\rustypad\session"))
        );
        assert_eq!(
            session_dir_in(None, None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\session"
            ))
        );
        assert_eq!(session_dir_in(None, None, None), None);
        assert_eq!(
            session_dir_in(Some(Path::new("")), Some(local), None),
            session_dir_in(None, Some(local), None)
        );
        // The live session folder sits beside the recovery folder.
        match (Settings::session_dir(), Settings::recovery_dir()) {
            (Some(session), Some(recovery)) => {
                assert_eq!(session.file_name(), Some(OsStr::new("session")));
                assert_eq!(session.parent(), recovery.parent());
            }
            (None, None) => {}
            (session, recovery) => {
                panic!("session dir {session:?} and recovery dir {recovery:?} disagree")
            }
        }
        assert_eq!(
            override_from_env_value(Some(OsStr::new("  "))),
            Some(PathBuf::from("  "))
        );
        assert_eq!(override_from_env_value(Some(OsStr::new(""))), None);
    }

    #[cfg(windows)]
    #[test]
    fn recent_path_lives_beside_settings_and_respects_override() {
        let override_dir = Path::new(r"C:\Tests\cfg");
        let appdata = Path::new(r"C:\Users\me\AppData\Roaming");
        assert_eq!(
            recent_path_in(Some(override_dir), Some(appdata)),
            Some(PathBuf::from(r"C:\Tests\cfg\recent.json"))
        );
        assert_eq!(
            recent_path_in(None, Some(appdata)),
            Some(PathBuf::from(
                r"C:\Users\me\AppData\Roaming\rustypad\recent.json"
            ))
        );
        assert_eq!(recent_path_in(None, None), None);
        assert_eq!(
            recent_path_in(Some(Path::new("")), Some(appdata)),
            recent_path_in(None, Some(appdata))
        );
        // The live helper shares the directory of the default settings path.
        match (Settings::default_path(), Settings::recent_path()) {
            (Some(settings), Some(recent)) => {
                assert_eq!(recent.file_name(), Some(OsStr::new("recent.json")));
                assert_eq!(recent.parent(), settings.parent());
            }
            (None, None) => {}
            (settings, recent) => {
                panic!("settings path {settings:?} and recent path {recent:?} disagree")
            }
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn recent_path_non_windows_lives_beside_settings_and_respects_override() {
        let override_dir = Path::new("/tests/cfg");
        let xdg = Path::new("/home/me/.config");
        let home = Path::new("/home/me");
        assert_eq!(
            recent_path_in(Some(override_dir), Some(xdg), Some(home)),
            Some(PathBuf::from("/tests/cfg/recent.json"))
        );
        assert_eq!(
            recent_path_in(None, Some(xdg), Some(home)),
            Some(PathBuf::from("/home/me/.config/rustypad/recent.json"))
        );
        assert_eq!(
            recent_path_in(None, None, Some(home)),
            Some(PathBuf::from("/home/me/.config/rustypad/recent.json"))
        );
        assert_eq!(recent_path_in(None, None, None), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn session_dir_non_windows_lives_beside_recovery_and_respects_override() {
        let override_dir = Path::new("/tests/cfg");
        let xdg = Path::new("/home/me/.local/share");
        let home = Path::new("/home/me");
        assert_eq!(
            session_dir_in(Some(override_dir), Some(xdg), Some(home)),
            Some(PathBuf::from("/tests/cfg/session"))
        );
        assert_eq!(
            session_dir_in(None, Some(xdg), Some(home)),
            Some(PathBuf::from("/home/me/.local/share/rustypad/session"))
        );
        assert_eq!(
            session_dir_in(None, None, Some(home)),
            Some(PathBuf::from("/home/me/.local/share/rustypad/session"))
        );
        assert_eq!(session_dir_in(None, None, None), None);
    }
}
