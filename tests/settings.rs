//! Integration tests for persisted settings (0.1.1 compatibility and 0.1.2
//! defaults) and the pure configuration-directory isolation rules.
//!
//! Every test uses explicit paths inside an isolated `TempDir` or pure helper
//! functions (`Settings::parse_json`, `Settings::load_from`,
//! `Settings::save_to`, `settings_path_in`, `recent_path_in`,
//! `recovery_dir_in`, `session_dir_in`, `override_from_env_value`). No test
//! mutates or depends on the process environment (`RUSTYPAD_CONFIG_DIR` and
//! friends), so tests can run in parallel without interfering with each other
//! or the real user profile.

mod common;

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use common::TempDir;
use rustypad::settings::{
    AppearanceMode, CONFIG_DIR_ENV, Settings, ThemeSetting, override_from_env_value,
    recent_path_in, recovery_dir_in, session_dir_in, settings_path_in,
};

/// New in 0.1.2: older settings files (and missing fields) get these defaults.
fn assert_012_defaults(settings: &Settings, context: &str) {
    assert!(
        settings.line_numbers,
        "{context}: existing files get line numbers ON"
    );
    assert_eq!(settings.editor_font, None, "{context}");
    assert_eq!(settings.editor_font_size, None, "{context}");
    assert!(
        settings.restore_session,
        "{context}: existing files keep session restore ON"
    );
}

#[test]
fn settings_011_json_gains_012_defaults_and_preserves_existing_fields() {
    // The exact 0.1.1 schema: only appearance, theme and word_wrap.
    let settings = Settings::parse_json(
        br#"{
            "appearance": "follow_rusty_files",
            "theme": "system",
            "word_wrap": true
        }"#,
    );
    assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
    assert_eq!(settings.theme, ThemeSetting::System);
    assert!(settings.word_wrap);
    assert_012_defaults(&settings, "0.1.1 file");

    // An extra version/host key is unknown to 0.1.1 and 0.1.2 and is ignored.
    let settings = Settings::parse_json(
        br#"{"version":1,"appearance":"follow_rusty_files","theme":"system","word_wrap":true}"#,
    );
    assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
    assert_eq!(settings.theme, ThemeSetting::System);
    assert!(settings.word_wrap);
    assert_012_defaults(&settings, "versioned 0.1.1 file");

    // Non-default 0.1.1 values survive; only the new fields take defaults.
    let settings =
        Settings::parse_json(br#"{"appearance":"local","theme":"black","word_wrap":false}"#);
    assert_eq!(settings.appearance, AppearanceMode::Local);
    assert_eq!(settings.theme, ThemeSetting::Black);
    assert!(!settings.word_wrap);
    assert_012_defaults(&settings, "modified 0.1.1 file");

    // Same migration through load_from on disk; loading never rewrites the file.
    let dir = TempDir::new("settings-011-load");
    let path = dir.join("settings.json");
    let original = br#"{"appearance":"local","theme":"dark","word_wrap":false}"#;
    fs::write(&path, original).unwrap();
    let loaded = Settings::load_from(&path);
    assert_eq!(
        loaded,
        Settings {
            appearance: AppearanceMode::Local,
            theme: ThemeSetting::Dark,
            word_wrap: false,
            ..Settings::default()
        }
    );
    assert_eq!(fs::read(&path).unwrap(), original.as_slice());
}

#[test]
fn legacy_theme_only_and_other_appearance_values_stay_safe() {
    for (json, expected_theme) in [
        (r#"{"theme":"dark","word_wrap":false}"#, ThemeSetting::Dark),
        (r#"{"theme":"light"}"#, ThemeSetting::Light),
        (r#"{"theme":"black"}"#, ThemeSetting::Black),
        (r#"{"theme":"system"}"#, ThemeSetting::System),
        (
            r#"{"theme":"  DaRk  ","word_wrap":false}"#,
            ThemeSetting::Dark,
        ),
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(
            settings.appearance,
            AppearanceMode::FollowRustyFiles,
            "{json}: a legacy theme value never blocks following RustyFiles"
        );
        assert_eq!(settings.theme, expected_theme, "{json}");
        assert_012_defaults(&settings, json);
    }
    let legacy = Settings::parse_json(br#"{"theme":"dark","word_wrap":false}"#);
    assert!(!legacy.word_wrap);
    assert!(Settings::parse_json(br#"{"theme":"light"}"#).word_wrap);

    // Explicit local appearance selects the built-in theme.
    for json in [
        r#"{"appearance":"local","theme":"dark"}"#,
        r#"{"appearance":" local ","theme":"dark"}"#,
        r#"{"appearance":"LOCAL","theme":"dark"}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(settings.appearance, AppearanceMode::Local, "{json}");
        assert_eq!(settings.theme, ThemeSetting::Dark, "{json}");
        assert!(settings.line_numbers, "{json}");
        assert_eq!(settings.editor_font, None, "{json}");
        assert_eq!(settings.editor_font_size, None, "{json}");
        assert!(settings.restore_session, "{json}");
    }

    // Unknown/typo/wrong-typed appearance and theme values fall back safely.
    for json in [
        r#"{"appearance":"follow_rusty_files"}"#,
        r#"{"appearance":"future-mode"}"#,
        r#"{"appearance":1}"#,
        r#"{"appearance":null}"#,
        r#"{"theme":"neon"}"#,
        r#"{"theme":5}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(
            settings.appearance,
            AppearanceMode::FollowRustyFiles,
            "{json}"
        );
        assert_eq!(settings.theme, ThemeSetting::System, "{json}");
        assert_012_defaults(&settings, json);
    }
    assert_eq!(
        Settings::parse_json(br#"{"appearance":"LOCAL","theme":"BLACK"}"#),
        Settings {
            appearance: AppearanceMode::Local,
            theme: ThemeSetting::Black,
            ..Settings::default()
        }
    );
    // Old 0.1.0-style legacy fields are still safe.
    assert_eq!(
        Settings::parse_json(br#"{"theme":"light","word_wrap":false}"#),
        Settings {
            theme: ThemeSetting::Light,
            word_wrap: false,
            ..Settings::default()
        }
    );
}

#[test]
fn wrong_typed_new_field_values_fall_back_to_safe_defaults() {
    let defaults = Settings::default();

    for json in [
        r#"{"line_numbers":"false"}"#,
        r#"{"line_numbers":0}"#,
        r#"{"line_numbers":1}"#,
        r#"{"line_numbers":null}"#,
        r#"{"line_numbers":[]}"#,
        r#"{"line_numbers":{}}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert!(settings.line_numbers, "line_numbers stays ON for {json}");
        assert_eq!(settings, defaults, "{json}");
    }

    for json in [
        r#"{"restore_session":1}"#,
        r#"{"restore_session":0}"#,
        r#"{"restore_session":"false"}"#,
        r#"{"restore_session":null}"#,
        r#"{"restore_session":[]}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert!(
            settings.restore_session,
            "restore_session stays ON for {json}"
        );
        assert_eq!(settings, defaults, "{json}");
    }

    for json in [
        r#"{"editor_font":5}"#,
        r#"{"editor_font":true}"#,
        r#"{"editor_font":null}"#,
        r#"{"editor_font":[]}"#,
        r#"{"editor_font":{}}"#,
        r#"{"editor_font":""}"#,
        r#"{"editor_font":"   "}"#,
        r#"{"editor_font":"bad\nfont"}"#,
        r#"{"editor_font":"bad\u0007font"}"#,
        r#"{"editor_font":"\tbad\tfont"}"#,
        r#"{"editor_font":".SystemUIFont"}"#,
        r#"{"editor_font":".systemuifont"}"#,
        r#"{"editor_font":"  .SystemUIFont  "}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(settings.editor_font, None, "{json}");
        assert_eq!(settings, defaults, "{json}");
    }
    let too_long = format!(r#"{{"editor_font":"{}"}}"#, "x".repeat(129));
    assert_eq!(Settings::parse_json(too_long.as_bytes()).editor_font, None);
    let max_len = format!(r#"{{"editor_font":"  {}  "}}"#, "x".repeat(128));
    assert_eq!(
        Settings::parse_json(max_len.as_bytes()).editor_font,
        Some("x".repeat(128))
    );
    let trimmed = Settings::parse_json(br#"{"editor_font":"  Cascadia Mono  "}"#);
    assert_eq!(trimmed.editor_font.as_deref(), Some("Cascadia Mono"));

    for json in [
        r#"{"editor_font_size":0}"#,
        r#"{"editor_font_size":8}"#,
        r#"{"editor_font_size":33}"#,
        r#"{"editor_font_size":48}"#,
        r#"{"editor_font_size":99999}"#,
        r#"{"editor_font_size":65536}"#,
        r#"{"editor_font_size":18446744073709551615}"#,
        r#"{"editor_font_size":-5}"#,
        r#"{"editor_font_size":15.5}"#,
        r#"{"editor_font_size":15.0}"#,
        r#"{"editor_font_size":"15"}"#,
        r#"{"editor_font_size":null}"#,
        r#"{"editor_font_size":true}"#,
        r#"{"editor_font_size":[]}"#,
        r#"{"editor_font_size":{}}"#,
    ] {
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(settings.editor_font_size, None, "{json}");
        assert_eq!(settings, defaults, "{json}");
    }
    for (value, expected) in [(9u16, 9u16), (15, 15), (32, 32)] {
        let json = format!(r#"{{"editor_font_size":{value}}}"#);
        let settings = Settings::parse_json(json.as_bytes());
        assert_eq!(settings.editor_font_size, Some(expected), "{json}");
        assert_eq!(settings.editor_font, None, "{json}");
        assert!(settings.line_numbers, "{json}");
        assert!(settings.restore_session, "{json}");
    }

    // Wrong values for new fields never discard valid values of other fields.
    let mixed = Settings::parse_json(
        br#"{"word_wrap":false,"line_numbers":"false","editor_font":5,"editor_font_size":"15","restore_session":1}"#,
    );
    assert_eq!(
        mixed,
        Settings {
            word_wrap: false,
            ..Settings::default()
        }
    );
    let mixed = Settings::parse_json(
        br#"{"editor_font":"Consolas","editor_font_size":8,"line_numbers":false}"#,
    );
    assert_eq!(mixed.editor_font.as_deref(), Some("Consolas"));
    assert_eq!(mixed.editor_font_size, None);
    assert!(!mixed.line_numbers);

    // The GPUI system sentinel is rejected while a valid size survives.
    let sentinel =
        Settings::parse_json(br#"{"editor_font":".SystemUIFont","editor_font_size":15}"#);
    assert_eq!(sentinel.editor_font, None);
    assert_eq!(sentinel.editor_font_size, Some(15));
}

#[test]
fn unknown_and_future_keys_are_ignored_without_breaking_valid_fields() {
    let dir = TempDir::new("settings-future");
    let path = dir.join("settings.json");
    fs::write(
        &path,
        br#"{
            "version": 1,
            "future": {"nested": [1, 2, 3]},
            "appearance": "local",
            "theme": "dark",
            "word_wrap": false,
            "line_numbers": false,
            "editor_font": "Consolas",
            "editor_font_size": 20,
            "restore_session": false,
            "language": "de-DE"
        }"#,
    )
    .unwrap();
    let expected = Settings {
        appearance: AppearanceMode::Local,
        theme: ThemeSetting::Dark,
        word_wrap: false,
        line_numbers: false,
        editor_font: Some("Consolas".to_string()),
        editor_font_size: Some(20),
        restore_session: false,
    };
    assert_eq!(Settings::load_from(&path), expected);

    // Only known keys are re-serialized; future keys never leak into the file.
    expected.save_to(&path).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let object = value.as_object().unwrap();
    for unknown in ["version", "future", "language"] {
        assert!(
            !object.contains_key(unknown),
            "{unknown} must not be persisted"
        );
    }
    assert_eq!(object.len(), 7, "only the seven settings keys are stored");

    // A file with only unknown keys is equivalent to defaults.
    assert_eq!(
        Settings::parse_json(br#"{"version":2,"whatever":true,"nested":{"a":1}}"#),
        Settings::default()
    );
}

#[test]
fn missing_corrupt_and_non_object_files_fall_back_to_defaults() {
    let dir = TempDir::new("settings-broken");
    let missing = dir.join("settings.json");
    assert_eq!(Settings::load_from(&missing), Settings::default());
    assert!(!missing.exists(), "loading a missing file creates nothing");

    let path = dir.join("broken.json");
    for payload in [
        b"{ not json".as_slice(),
        b"",
        br#"{"word_wrap":"#,
        b"\xFF\xFE\x00\x00",
        b"[]",
        b"\"text\"",
        b"42",
        b"true",
        b"null",
    ] {
        fs::write(&path, payload).unwrap();
        assert_eq!(
            Settings::load_from(&path),
            Settings::default(),
            "{payload:?}"
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            payload,
            "load_from never rewrites the file"
        );
    }

    // A partial valid file keeps the fields it has and defaults the rest.
    fs::write(&path, br#"{"word_wrap":false}"#).unwrap();
    assert_eq!(
        Settings::load_from(&path),
        Settings {
            word_wrap: false,
            ..Settings::default()
        }
    );

    // An unreadable path (a directory) falls back to defaults too.
    assert_eq!(Settings::load_from(dir.path()), Settings::default());
}

#[test]
fn settings_roundtrip_keeps_all_fields_and_saves_011_compatible_keys() {
    let dir = TempDir::new("settings-roundtrip");
    let path = dir.join("nested").join("settings.json");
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

    // The saved file is exactly the seven-key 0.1.2 schema. The three 0.1.1
    // keys keep their names and scalar types, so a 0.1.1 build's lenient
    // parser reads them and ignores the new keys. No document text (or any
    // other field) is stored.
    let bytes = fs::read(&path).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let object = value.as_object().unwrap();
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "appearance",
            "editor_font",
            "editor_font_size",
            "line_numbers",
            "restore_session",
            "theme",
            "word_wrap",
        ]
    );
    assert_eq!(object["appearance"].as_str(), Some("local"));
    assert_eq!(object["theme"].as_str(), Some("black"));
    assert_eq!(object["word_wrap"].as_bool(), Some(false));
    assert_eq!(object["line_numbers"].as_bool(), Some(false));
    assert_eq!(object["editor_font"].as_str(), Some("Cascadia Mono"));
    assert_eq!(object["editor_font_size"].as_u64(), Some(18));
    assert_eq!(object["restore_session"].as_bool(), Some(false));

    // Saving uses a sibling temporary file + rename and leaves no temp file.
    let sibling_names = |folder: &Path| -> Vec<String> {
        fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(sibling_names(path.parent().unwrap()), vec!["settings.json"]);

    // Defaults round-trip too, with explicit nulls for optional overrides.
    let default_path = dir.join("defaults.json");
    Settings::default().save_to(&default_path).unwrap();
    assert_eq!(Settings::load_from(&default_path), Settings::default());
    let default_value: serde_json::Value =
        serde_json::from_slice(&fs::read(&default_path).unwrap()).unwrap();
    assert!(default_value["editor_font"].is_null());
    assert!(default_value["editor_font_size"].is_null());
    assert_eq!(default_value["line_numbers"], true);
    assert_eq!(default_value["restore_session"], true);
    assert_eq!(default_value["word_wrap"], true);

    // Overwriting replaces the previous content and leaves no temporary file.
    let overwrite = Settings {
        theme: ThemeSetting::Light,
        ..Settings::default()
    };
    overwrite.save_to(&path).unwrap();
    assert_eq!(Settings::load_from(&path), overwrite);
    assert_eq!(sibling_names(path.parent().unwrap()), vec!["settings.json"]);
}

#[test]
fn save_to_reports_path_errors_without_panicking() {
    let error = Settings::default().save_to(Path::new("")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);

    let dir = TempDir::new("settings-blocked");
    let blocker = dir.join("blocker");
    fs::write(&blocker, "not a folder").unwrap();
    let error = Settings::default()
        .save_to(&blocker.join("settings.json"))
        .unwrap_err();
    assert!(!error.to_string().is_empty());
    assert_eq!(fs::read_to_string(&blocker).unwrap(), "not a folder");
}

#[cfg(windows)]
#[test]
fn isolation_helpers_honor_override_without_touching_real_dirs() {
    assert_eq!(CONFIG_DIR_ENV, "RUSTYPAD_CONFIG_DIR");
    let dir = TempDir::new("settings-paths");
    // These folders simulate RUSTYPAD_CONFIG_DIR and the real profile roots;
    // none of the pure rules below may create anything on disk.
    let override_dir = dir.join("override");
    let appdata = dir.join("app-data");
    let local_appdata = dir.join("local-app-data");

    // The override parameter wins over the profile folders for every helper.
    assert_eq!(
        settings_path_in(Some(&override_dir), Some(&appdata)),
        Some(override_dir.join("settings.json"))
    );
    assert_eq!(
        recent_path_in(Some(&override_dir), Some(&appdata)),
        Some(override_dir.join("recent.json"))
    );
    assert_eq!(
        recovery_dir_in(Some(&override_dir), Some(&local_appdata), Some(&appdata)),
        Some(override_dir.join("recovery"))
    );
    assert_eq!(
        session_dir_in(Some(&override_dir), Some(&local_appdata), Some(&appdata)),
        Some(override_dir.join("session"))
    );

    // Without an override the documented profile locations are used.
    assert_eq!(
        settings_path_in(None, Some(&appdata)),
        Some(appdata.join("rustypad").join("settings.json"))
    );
    assert_eq!(
        recent_path_in(None, Some(&appdata)),
        Some(appdata.join("rustypad").join("recent.json"))
    );
    assert_eq!(
        recovery_dir_in(None, Some(&local_appdata), Some(&appdata)),
        Some(local_appdata.join("rustypad").join("recovery"))
    );
    assert_eq!(
        recovery_dir_in(None, None, Some(&appdata)),
        Some(appdata.join("rustypad").join("recovery"))
    );
    assert_eq!(
        session_dir_in(None, Some(&local_appdata), Some(&appdata)),
        Some(local_appdata.join("rustypad").join("session"))
    );
    assert_eq!(
        session_dir_in(None, None, Some(&appdata)),
        Some(appdata.join("rustypad").join("session"))
    );
    assert_eq!(settings_path_in(None, None), None);
    assert_eq!(recent_path_in(None, None), None);
    assert_eq!(recovery_dir_in(None, None, None), None);
    assert_eq!(session_dir_in(None, None, None), None);

    // An empty override falls back instead of resolving beside the add-on.
    assert_eq!(
        settings_path_in(Some(Path::new("")), Some(&appdata)),
        settings_path_in(None, Some(&appdata))
    );
    assert_eq!(
        recent_path_in(Some(Path::new("")), Some(&appdata)),
        recent_path_in(None, Some(&appdata))
    );
    assert_eq!(
        recovery_dir_in(Some(Path::new("")), Some(&local_appdata), Some(&appdata)),
        recovery_dir_in(None, Some(&local_appdata), Some(&appdata))
    );
    assert_eq!(
        session_dir_in(Some(Path::new("")), Some(&local_appdata), Some(&appdata)),
        session_dir_in(None, Some(&local_appdata), Some(&appdata))
    );

    // Pure rules only compute paths: nothing was created in the isolated dirs.
    assert!(!override_dir.exists());
    assert!(!appdata.exists());
    assert!(!local_appdata.exists());

    // Pure env-value parsing never reads or mutates the process environment.
    assert_eq!(override_from_env_value(None), None);
    assert_eq!(override_from_env_value(Some(OsStr::new(""))), None);
    assert_eq!(
        override_from_env_value(Some(override_dir.as_os_str())),
        Some(override_dir.clone())
    );
}

#[cfg(not(windows))]
#[test]
fn isolation_helpers_honor_override_without_touching_real_dirs() {
    assert_eq!(CONFIG_DIR_ENV, "RUSTYPAD_CONFIG_DIR");
    let dir = TempDir::new("settings-paths");
    let override_dir = dir.join("override");
    let xdg_config = dir.join("xdg-config");
    let xdg_data = dir.join("xdg-data");
    let home = dir.join("home");

    assert_eq!(
        settings_path_in(Some(&override_dir), Some(&xdg_config), Some(&home)),
        Some(override_dir.join("settings.json"))
    );
    assert_eq!(
        recent_path_in(Some(&override_dir), Some(&xdg_config), Some(&home)),
        Some(override_dir.join("recent.json"))
    );
    assert_eq!(
        recovery_dir_in(Some(&override_dir), Some(&xdg_data), Some(&home)),
        Some(override_dir.join("recovery"))
    );
    assert_eq!(
        session_dir_in(Some(&override_dir), Some(&xdg_data), Some(&home)),
        Some(override_dir.join("session"))
    );

    assert_eq!(
        settings_path_in(None, Some(&xdg_config), Some(&home)),
        Some(xdg_config.join("rustypad").join("settings.json"))
    );
    assert_eq!(
        settings_path_in(None, None, Some(&home)),
        Some(home.join(".config").join("rustypad").join("settings.json"))
    );
    assert_eq!(
        recent_path_in(None, Some(&xdg_config), Some(&home)),
        Some(xdg_config.join("rustypad").join("recent.json"))
    );
    assert_eq!(
        recent_path_in(None, None, Some(&home)),
        Some(home.join(".config").join("rustypad").join("recent.json"))
    );
    assert_eq!(
        recovery_dir_in(None, Some(&xdg_data), Some(&home)),
        Some(xdg_data.join("rustypad").join("recovery"))
    );
    assert_eq!(
        recovery_dir_in(None, None, Some(&home)),
        Some(
            home.join(".local")
                .join("share")
                .join("rustypad")
                .join("recovery")
        )
    );
    assert_eq!(
        session_dir_in(None, Some(&xdg_data), Some(&home)),
        Some(xdg_data.join("rustypad").join("session"))
    );
    assert_eq!(
        session_dir_in(None, None, Some(&home)),
        Some(
            home.join(".local")
                .join("share")
                .join("rustypad")
                .join("session")
        )
    );
    assert_eq!(settings_path_in(None, None, None), None);
    assert_eq!(recent_path_in(None, None, None), None);
    assert_eq!(recovery_dir_in(None, None, None), None);
    assert_eq!(session_dir_in(None, None, None), None);

    assert_eq!(
        settings_path_in(Some(Path::new("")), Some(&xdg_config), Some(&home)),
        settings_path_in(None, Some(&xdg_config), Some(&home))
    );
    assert_eq!(
        recent_path_in(Some(Path::new("")), Some(&xdg_config), Some(&home)),
        recent_path_in(None, Some(&xdg_config), Some(&home))
    );
    assert_eq!(
        recovery_dir_in(Some(Path::new("")), Some(&xdg_data), Some(&home)),
        recovery_dir_in(None, Some(&xdg_data), Some(&home))
    );
    assert_eq!(
        session_dir_in(Some(Path::new("")), Some(&xdg_data), Some(&home)),
        session_dir_in(None, Some(&xdg_data), Some(&home))
    );

    assert!(!override_dir.exists());
    assert!(!xdg_config.exists());
    assert!(!xdg_data.exists());
    assert!(!home.exists());

    assert_eq!(override_from_env_value(None), None);
    assert_eq!(override_from_env_value(Some(OsStr::new(""))), None);
    assert_eq!(
        override_from_env_value(Some(override_dir.as_os_str())),
        Some(override_dir.clone())
    );
}
