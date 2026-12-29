//! Integration tests for the 49-language interface and `look.json` language
//! following.
//!
//! The live `look.json` polling loop and the GPUI repaint are GUI-verified
//! separately; these tests pin the pure resolution and appearance behaviour
//! that drives `recompute_appearance` (a `language` change produces an unequal
//! `ResolvedAppearance`, which triggers the refresh of open dialogs, notices,
//! placeholders and the window title).

use std::ffi::OsString;
use std::path::PathBuf;

use rustypad::cli::parse_startup_args;
use rustypad::i18n::{self, Key, Language};
use rustypad::look::{self, LookFile, MaterialName, ThemeName};
use rustypad::settings::{AppearanceMode, Settings, ThemeSetting};
use rustypad::theme::{self, AppearanceOrigin, ResolvedAppearance};

fn look_from_json(json: &str) -> LookFile {
    look::parse(json.as_bytes()).expect("valid look JSON")
}

fn look_with_language(code: &str) -> LookFile {
    look_from_json(&format!(r#"{{"version":1,"language":"{code}"}}"#))
}

fn resolve(
    settings: &Settings,
    look: Option<&LookFile>,
    startup_lang: Option<&str>,
    system_dark: bool,
) -> ResolvedAppearance {
    theme::resolve_appearance(theme::ResolveInput {
        settings,
        startup_theme: None,
        startup_lang,
        look,
        system_is_dark: system_dark,
        system_accent: None,
    })
}

fn resolved_language(resolved: &ResolvedAppearance, system: Language) -> Language {
    i18n::resolve_language(resolved.language_request.as_deref(), system)
}

#[test]
fn every_language_code_in_look_resolves_to_that_language() {
    let settings = Settings::default();
    for language in Language::ALL {
        let code = language.code();
        let lower = code.to_ascii_lowercase();
        let look = look_with_language(code);
        assert_eq!(
            look.language.as_deref(),
            Some(lower.as_str()),
            "{code} must be stored lowercased"
        );
        let resolved = resolve(&settings, Some(&look), None, true);
        assert_eq!(resolved.origin, AppearanceOrigin::LookFile, "{code}");
        assert_eq!(
            resolved.language_request.as_deref(),
            Some(lower.as_str()),
            "{code}"
        );
        assert_eq!(
            resolved_language(&resolved, Language::En),
            language,
            "{code} with an English system language"
        );
        assert_eq!(
            resolved_language(&resolved, Language::Ru),
            language,
            "{code} with a Russian system language"
        );
    }
}

#[test]
fn mixed_case_look_language_codes_resolve_after_lowercasing() {
    let settings = Settings::default();
    let cases = [
        ("de-DE", Language::DeDe),
        ("DE-DE", Language::DeDe),
        ("de-de", Language::DeDe),
        ("zh-Hans", Language::ZhHans),
        ("ZH-HANS", Language::ZhHans),
        ("es-419", Language::Es419),
        ("ES-419", Language::Es419),
        ("sr-Cyrl", Language::SrCyrl),
        ("SR-CYRL", Language::SrCyrl),
        ("fil-PH", Language::FilPh),
        ("FIL-PH", Language::FilPh),
        ("en-GB", Language::EnGb),
        ("EN-gb", Language::EnGb),
        ("zh_Hans", Language::ZhHans),
    ];
    for (code, expected) in cases {
        let look = look_with_language(code);
        let resolved = resolve(&settings, Some(&look), None, false);
        assert_eq!(
            resolved_language(&resolved, Language::En),
            expected,
            "look language {code:?}"
        );
    }
}

#[test]
fn look_language_wins_over_command_line_and_local_theme() {
    let settings = Settings::default();
    let look = look_with_language("de-DE");
    let resolved = resolve(&settings, Some(&look), Some("fr-FR"), true);
    assert_eq!(resolved.origin, AppearanceOrigin::LookFile);
    assert_eq!(resolved.language_request.as_deref(), Some("de-de"));
    assert_eq!(resolved_language(&resolved, Language::Ru), Language::DeDe);

    // A local theme override changes only the palette/material and still
    // follows the look file's language and typography.
    let local = Settings {
        appearance: AppearanceMode::Local,
        theme: ThemeSetting::Black,
        ..Settings::default()
    };
    let look = look_from_json(
        r#"{"version":1,"theme":"dark","language":"de-DE","font":"Verdana","text_percent":112,"material":"glass"}"#,
    );
    let resolved = resolve(&local, Some(&look), Some("fr-FR"), false);
    assert_eq!(resolved.origin, AppearanceOrigin::LocalOverride);
    assert_eq!(resolved.theme, ThemeName::Black);
    assert_eq!(resolved.material, MaterialName::Solid);
    assert_eq!(resolved.font, "Verdana");
    assert_eq!(resolved.text_percent, 112);
    assert_eq!(resolved.language_request.as_deref(), Some("de-de"));
    assert_eq!(resolved_language(&resolved, Language::Ru), Language::DeDe);
}

#[test]
fn command_line_or_system_language_applies_without_look_language() {
    let settings = Settings::default();
    let look = look_from_json(r#"{"version":1,"theme":"dark"}"#);
    assert_eq!(look.language, None);
    let resolved = resolve(&settings, Some(&look), Some("fr-FR"), true);
    assert_eq!(resolved.origin, AppearanceOrigin::LookFile);
    assert_eq!(resolved.language_request.as_deref(), Some("fr-FR"));
    assert_eq!(resolved_language(&resolved, Language::DeDe), Language::FrFr);

    // No look file: --lang, or the system language when absent/`system`.
    let resolved = resolve(&settings, None, Some("fr-FR"), false);
    assert_eq!(resolved.origin, AppearanceOrigin::System);
    assert_eq!(resolved.language_request.as_deref(), Some("fr-FR"));
    assert_eq!(resolved_language(&resolved, Language::DeDe), Language::FrFr);

    let resolved = resolve(&settings, None, None, false);
    assert_eq!(resolved.language_request, None);
    assert_eq!(resolved_language(&resolved, Language::DeDe), Language::DeDe);

    let resolved = resolve(&settings, None, Some("system"), false);
    assert_eq!(resolved.language_request.as_deref(), Some("system"));
    assert_eq!(resolved_language(&resolved, Language::Tr), Language::Tr);

    let resolved = resolve(&settings, None, Some("ru"), true);
    assert_eq!(resolved_language(&resolved, Language::En), Language::Ru);
    assert_eq!(
        i18n::resolve_language(Some("ru"), Language::DeDe),
        Language::Ru
    );
}

#[test]
fn unsupported_look_language_codes_fall_back_to_english() {
    let settings = Settings::default();
    for code in ["xx-YY", "de", "fr", "tlh", "en-US-extra"] {
        let look = look_with_language(code);
        let resolved = resolve(&settings, Some(&look), None, false);
        assert_eq!(
            resolved_language(&resolved, Language::Ru),
            Language::En,
            "look language {code:?} must fall back to English"
        );
    }
}

#[test]
fn language_code_round_trips_aliases_and_unknown_codes() {
    for language in Language::ALL {
        let code = language.code();
        assert_eq!(Language::from_code(code), Some(language), "{code}");
        assert_eq!(
            Language::from_code(&code.to_ascii_lowercase()),
            Some(language),
            "{code} lowercased"
        );
        assert_eq!(
            Language::from_code(&code.to_ascii_uppercase()),
            Some(language),
            "{code} uppercased"
        );
        assert_eq!(
            Language::from_code(&format!("  {code}  ")),
            Some(language),
            "{code} padded"
        );
        let underscored = code.replace('-', "_");
        assert_eq!(
            Language::from_code(&underscored),
            Some(language),
            "{underscored}"
        );
    }
    assert_eq!(Language::from_code("en-US"), Some(Language::En));
    assert_eq!(Language::from_code("EN_us"), Some(Language::En));
    assert_eq!(Language::from_code("tr-TR"), Some(Language::Tr));
    assert_eq!(Language::from_code("ru"), Some(Language::Ru));
    assert_eq!(Language::from_code(" RU "), Some(Language::Ru));
    for unknown in ["", "   ", "de", "fr", "xx-YY", "iw-IL", "ar-SA", "system"] {
        assert_eq!(Language::from_code(unknown), None, "{unknown:?}");
    }
    // `resolve_language` keeps the legacy aliases and explicit RTL codes while
    // unknown codes fall back to English; `system`, empty and absent values
    // follow the supplied system language.
    assert_eq!(
        i18n::resolve_language(Some("ru"), Language::En),
        Language::Ru
    );
    assert_eq!(
        i18n::resolve_language(Some("en-US"), Language::En),
        Language::En
    );
    assert_eq!(
        i18n::resolve_language(Some("tr-TR"), Language::Ru),
        Language::Tr
    );
    assert_eq!(
        i18n::resolve_language(Some("ar"), Language::En),
        Language::Ar
    );
    assert_eq!(
        i18n::resolve_language(Some("he-IL"), Language::En),
        Language::HeIl
    );
    assert_eq!(
        i18n::resolve_language(Some("fa-IR"), Language::En),
        Language::FaIr
    );
    assert_eq!(
        i18n::resolve_language(Some("xx-YY"), Language::Ru),
        Language::En
    );
    assert_eq!(
        i18n::resolve_language(Some("system"), Language::Tr),
        Language::Tr
    );
    assert_eq!(i18n::resolve_language(Some(""), Language::Tr), Language::Tr);
    assert_eq!(i18n::resolve_language(None, Language::Tr), Language::Tr);
    assert_eq!(
        i18n::resolve_language(Some("   "), Language::Tr),
        Language::Tr
    );
}

#[test]
fn system_language_tag_matching_mirrors_host_rules() {
    let cases = [
        ("tr", Language::Tr),
        ("tr-TR", Language::Tr),
        ("en", Language::En),
        ("en-US", Language::En),
        ("en-AU", Language::En),
        ("en-GB", Language::EnGb),
        ("EN-gb", Language::EnGb),
        ("de", Language::DeDe),
        ("de-DE", Language::DeDe),
        ("de-AT", Language::DeDe),
        ("fr-CA", Language::FrFr),
        ("zh", Language::ZhHans),
        ("zh-CN", Language::ZhHans),
        ("zh-SG", Language::ZhHans),
        ("zh-Hans", Language::ZhHans),
        ("zh-TW", Language::ZhHant),
        ("zh-HK", Language::ZhHant),
        ("zh-MO", Language::ZhHant),
        ("zh-Hant", Language::ZhHant),
        ("sr", Language::SrCyrl),
        ("sr-RS", Language::SrCyrl),
        ("sr-Latn", Language::SrCyrl),
        ("nb", Language::NbNo),
        ("no-NO", Language::NbNo),
        ("es", Language::Es419),
        ("es-MX", Language::Es419),
        ("es-419", Language::Es419),
        ("es-ES", Language::EsEs),
        ("pt", Language::PtPt),
        ("pt-BR", Language::PtBr),
        ("pt-PT", Language::PtPt),
        ("ru", Language::Ru),
        ("ru-RU", Language::Ru),
        ("uk", Language::UkUa),
        // System RTL tags stay English for parity with the host; explicit
        // codes (below) can still select the RTL languages.
        ("ar", Language::En),
        ("ar-SA", Language::En),
        ("he", Language::En),
        ("he-IL", Language::En),
        ("fa", Language::En),
        ("fa-IR", Language::En),
        ("iw", Language::En),
        ("fil-PH", Language::FilPh),
        ("ja-JP", Language::JaJp),
        ("ko-KR", Language::KoKr),
        ("hi-IN", Language::HiIn),
        ("th-TH", Language::ThTh),
        ("vi", Language::Vi),
        ("xx-YY", Language::En),
        ("", Language::En),
        ("  DE-at ", Language::DeDe),
    ];
    for (tag, expected) in cases {
        assert_eq!(i18n::match_tag(tag), expected, "tag {tag:?}");
    }
    assert_eq!(Language::from_code("ar"), Some(Language::Ar));
    assert_eq!(Language::from_code("he-IL"), Some(Language::HeIl));
    assert_eq!(Language::from_code("fa-IR"), Some(Language::FaIr));
}

#[test]
fn language_change_makes_resolved_appearance_unequal_and_updates_sample_text() {
    let settings = Settings::default();
    let en_look = look_from_json(r#"{"version":1,"theme":"dark","language":"en"}"#);
    let de_look = look_from_json(r#"{"version":1,"theme":"dark","language":"de-DE"}"#);
    let en = resolve(&settings, Some(&en_look), None, true);
    let de = resolve(&settings, Some(&de_look), None, true);
    assert_ne!(
        en, de,
        "a language-only look change must produce an unequal appearance"
    );
    assert_eq!(en.theme, de.theme);
    assert_eq!(en.colors, de.colors);
    assert_eq!(resolved_language(&en, Language::Ru), Language::En);
    assert_eq!(resolved_language(&de, Language::Ru), Language::DeDe);

    let representative = [
        ("en", Language::En),
        ("ru-RU", Language::Ru),
        ("de-DE", Language::DeDe),
        ("zh-Hans", Language::ZhHans),
        ("ar", Language::Ar),
        ("tr", Language::Tr),
    ];
    let english_menu = i18n::text(Language::En, Key::MenuFile);
    for (code, expected) in representative {
        let look = look_with_language(code);
        let resolved = resolve(&settings, Some(&look), None, false);
        let language = resolved_language(&resolved, Language::En);
        assert_eq!(language, expected, "{code}");
        let menu = i18n::text(language, Key::MenuFile);
        assert!(!menu.trim().is_empty(), "{code}");
        if language != Language::En {
            assert_ne!(menu, english_menu, "{code} must not fall back to English");
        }
    }
    // Exact catalog samples for representative languages.
    assert_eq!(i18n::text(Language::Tr, Key::MenuFile), "Dosya");
    assert_eq!(i18n::text(Language::DeDe, Key::MenuFile), "Datei");
    assert_eq!(i18n::text(Language::Ru, Key::MenuFile), "Файл");
    assert_eq!(i18n::text(Language::ZhHans, Key::MenuFile), "文件");
    assert_eq!(i18n::text(Language::Ar, Key::MenuFile), "ملف");

    // A user-visible parameterized string follows the language too.
    let en_unsaved = i18n::unsaved_title(Language::En, "notes.txt");
    for language in [Language::Ru, Language::DeDe, Language::Ar] {
        let localized = i18n::unsaved_title(language, "notes.txt");
        assert!(localized.contains("notes.txt"), "{language:?}");
        assert_ne!(localized, en_unsaved, "{language:?}");
    }

    // Live look.json polling and the GPUI repaint are verified separately in
    // the GUI matrix; this assertion pins the appearance inequality that makes
    // `recompute_appearance` refresh open dialogs, notices, placeholders and
    // the window title.
    let re_resolved = resolve(&settings, Some(&de_look), None, true);
    assert_eq!(re_resolved, de);
    assert_ne!(en, de);
}

#[test]
fn command_line_language_codes_are_preserved_for_all_forms() {
    let parse = |args: &[&str]| parse_startup_args(args.iter().map(OsString::from));
    let options = parse(&["--lang", "de-DE"]);
    assert_eq!(options.lang.as_deref(), Some("de-DE"));
    assert!(options.paths.is_empty());
    let options = parse(&["--lang=zh-Hans"]);
    assert_eq!(options.lang.as_deref(), Some("zh-Hans"));
    let options = parse(&["--lang", "system"]);
    assert_eq!(options.lang.as_deref(), Some("system"));
    let options = parse(&["--lang", "sr-Cyrl", "notes.txt"]);
    assert_eq!(options.lang.as_deref(), Some("sr-Cyrl"));
    assert_eq!(options.paths, vec![PathBuf::from("notes.txt")]);
    let options = parse(&["--lang", "ru"]);
    assert_eq!(options.lang.as_deref(), Some("ru"));
    assert_eq!(
        i18n::resolve_language(options.lang.as_deref(), Language::En),
        Language::Ru
    );

    // Raw codes keep their meaning through resolution, including aliases.
    assert_eq!(
        i18n::resolve_language(Some("de-DE"), Language::En),
        Language::DeDe
    );
    assert_eq!(
        i18n::resolve_language(Some("zh-Hans"), Language::En),
        Language::ZhHans
    );
    assert_eq!(
        i18n::resolve_language(Some("system"), Language::Tr),
        Language::Tr
    );
    assert_eq!(
        i18n::resolve_language(Some("ru"), Language::En),
        Language::Ru
    );
}

#[test]
fn settings_compatibility_is_unaffected_by_localization() {
    let defaults = Settings::default();
    assert_eq!(defaults.appearance, AppearanceMode::FollowRustyFiles);
    assert_eq!(defaults.theme, ThemeSetting::System);
    assert!(defaults.word_wrap);
    assert!(defaults.line_numbers);
    assert_eq!(defaults.editor_font, None);
    assert_eq!(defaults.editor_font_size, None);
    assert!(defaults.restore_session);
    assert_eq!(Settings::parse_json(br#"{}"#), defaults);
    assert_eq!(
        Settings::parse_json(br#"{"word_wrap":false}"#),
        Settings {
            word_wrap: false,
            ..Settings::default()
        }
    );
    let parsed = Settings::parse_json(br#"{"line_numbers":false,"editor_font":null}"#);
    assert!(!parsed.line_numbers);
    assert_eq!(parsed.editor_font, None);
    // Language is never stored in settings; an unknown key is ignored.
    assert_eq!(Settings::parse_json(br#"{"language":"de-DE"}"#), defaults);

    let local = Settings::parse_json(br#"{"appearance":"local","theme":"dark"}"#);
    assert_eq!(local.appearance, AppearanceMode::Local);
    assert_eq!(local.theme, ThemeSetting::Dark);
    let look = look_with_language("tr");
    let resolved = resolve(&local, Some(&look), Some("de-DE"), false);
    assert_eq!(resolved_language(&resolved, Language::En), Language::Tr);
}
