//! WCAG contrast pins for rustypad's built-in default palettes.
//!
//! Scope: only the deterministic built-in Light, Dark and Black palettes with
//! rustypad's default accent (`SemanticColors::builtin(theme, None)`) painted
//! as opaque Solid surfaces (the Solid ground behind window/content/card).
//! Custom `look.json` colors, the Windows system accent and DWM/HyperGlass
//! see-through surfaces come from the user/host or depend on what is behind the
//! window and can lower (or raise) contrast; they are intentionally excluded
//! here. The built-in palette mirrors RustyFiles' own palette; the documented
//! muted-tertiary exceptions below are kept for that fidelity and are not
//! changed by 0.1.2.
//!
//! These are pure palette tests: no GPUI window and no process environment.

use gpui::{Hsla, Rgba};
use rustypad::look::{GlassValues, LookColor, MaterialName, ThemeName};
use rustypad::theme::{
    AppearanceOrigin, DEFAULT_DARK_ACCENT, DEFAULT_LIGHT_ACCENT, DEFAULT_UI_FONT, Palette,
    ResolvedAppearance, SemanticColors,
};

/// WCAG 2.x AA minimum for normal-size text.
const AA_NORMAL_TEXT: f64 = 4.5;
/// WCAG 2.x AA minimum for non-text UI components / focus indicators.
const AA_NON_TEXT: f64 = 3.0;
/// Tolerance for pinned contrast values (a palette change trips these).
const PIN_TOLERANCE: f64 = 0.02;

fn builtin_colors(theme: ThemeName) -> SemanticColors {
    SemanticColors::builtin(theme, None)
}

fn solid_palette(theme: ThemeName) -> Palette {
    let resolved = ResolvedAppearance {
        theme,
        colors: builtin_colors(theme),
        font: DEFAULT_UI_FONT.to_string(),
        text_percent: 100,
        material: MaterialName::Solid,
        glass: GlassValues::default(),
        language_request: None,
        origin: AppearanceOrigin::System,
    };
    let palette = Palette::new(&resolved, false, false);
    assert!(
        !palette.see_through,
        "{theme:?} Solid palette must not be see-through"
    );
    assert!(
        !palette.glass_shown,
        "{theme:?} Solid palette must not show glass"
    );
    assert!(palette.needs_ground());
    palette
}

/// Converts an opaque `Palette` background back to the `LookColor` the
/// renderer paints, using GPUI's own HSL-to-RGB conversion and rounding to the
/// 8-bit channels the compositing helper works in.
fn opaque_look_color(color: Hsla, label: &str) -> LookColor {
    assert_eq!(color.a, 1.0, "{label} must be opaque in a Solid palette");
    let rgba: Rgba = color.into();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    LookColor {
        r: channel(rgba.r),
        g: channel(rgba.g),
        b: channel(rgba.b),
        a: 255,
    }
}

struct Surfaces {
    window: LookColor,
    content: LookColor,
    card: LookColor,
}

fn solid_surfaces(theme: ThemeName) -> Surfaces {
    let palette = solid_palette(theme);
    Surfaces {
        window: opaque_look_color(palette.window_bg(), "window_bg"),
        content: opaque_look_color(palette.content_bg(), "content_bg"),
        card: opaque_look_color(palette.card_bg(), "card_bg"),
    }
}

fn relative_luminance(color: LookColor) -> f64 {
    assert_eq!(color.a, 255, "relative luminance expects an opaque color");
    let linear = |channel: u8| {
        let c = f64::from(channel) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// WCAG contrast ratio for `foreground` (possibly translucent) composited over
/// an opaque `surface` with the same integer source-over rule as
/// `LookColor::composite_over`.
fn contrast_ratio(foreground: LookColor, surface: LookColor) -> f64 {
    assert_eq!(surface.a, 255, "surface must be opaque before compositing");
    let foreground = foreground.composite_over(surface);
    assert_eq!(foreground.a, 255);
    let foreground_luminance = relative_luminance(foreground);
    let surface_luminance = relative_luminance(surface);
    let (lighter, darker) = if foreground_luminance >= surface_luminance {
        (foreground_luminance, surface_luminance)
    } else {
        (surface_luminance, foreground_luminance)
    };
    (lighter + 0.05) / (darker + 0.05)
}

fn assert_ratio_at_least(theme: &str, pair: &str, ratio: f64, minimum: f64) {
    assert!(
        ratio >= minimum,
        "{theme}: {pair} is {ratio:.3}:1, below the required {minimum:.1}:1"
    );
}

fn assert_pinned(theme: &str, pair: &str, ratio: f64, expected: f64) {
    assert!(
        (ratio - expected).abs() <= PIN_TOLERANCE,
        "{theme}: {pair} is {ratio:.4}:1, expected {expected:.2} +/- {PIN_TOLERANCE}"
    );
}

#[test]
fn builtin_default_accents_and_solid_surfaces_are_pinned() {
    assert_eq!(
        builtin_colors(ThemeName::Light).accent,
        LookColor::from_rgb(DEFAULT_LIGHT_ACCENT)
    );
    for theme in [ThemeName::Dark, ThemeName::Black] {
        assert_eq!(
            builtin_colors(theme).accent,
            LookColor::from_rgb(DEFAULT_DARK_ACCENT),
            "{theme:?} default accent"
        );
    }

    let light = solid_surfaces(ThemeName::Light);
    assert_eq!(light.window, LookColor::from_rgb(0xF3F3F3));
    assert_eq!(light.content, LookColor::from_rgb(0xF9F9F9));
    assert_eq!(light.card, LookColor::from_rgb(0xF9F9F9));

    let dark = solid_surfaces(ThemeName::Dark);
    assert_eq!(dark.window, LookColor::from_rgb(0x202020));
    assert_eq!(dark.content, LookColor::from_rgb(0x1B1B1B));
    assert_eq!(dark.card, LookColor::from_rgb(0x2C2C2C));

    let black = solid_surfaces(ThemeName::Black);
    assert_eq!(black.window, LookColor::from_rgb(0x000000));
    assert_eq!(black.content, LookColor::from_rgb(0x000000));
    assert_eq!(black.card, LookColor::from_rgb(0x0A0A0A));
}

#[test]
fn default_solid_palettes_meet_required_contrast_thresholds() {
    for (theme, name) in [
        (ThemeName::Light, "Light"),
        (ThemeName::Dark, "Dark"),
        (ThemeName::Black, "Black"),
    ] {
        let colors = builtin_colors(theme);
        let surfaces = solid_surfaces(theme);
        for (surface_name, surface) in [
            ("window", surfaces.window),
            ("content", surfaces.content),
            ("card", surfaces.card),
        ] {
            for (role, color) in [
                ("text", colors.text),
                ("text_secondary", colors.text_secondary),
            ] {
                let ratio = contrast_ratio(color, surface);
                assert_ratio_at_least(
                    name,
                    &format!("{role} over {surface_name}"),
                    ratio,
                    AA_NORMAL_TEXT,
                );
            }
        }

        let ratio = contrast_ratio(colors.accent_text, colors.accent);
        assert_ratio_at_least(name, "accent_text over accent", ratio, AA_NORMAL_TEXT);

        for (surface_name, surface) in [("content", surfaces.content), ("card", surfaces.card)] {
            let ratio = contrast_ratio(colors.danger, surface);
            assert_ratio_at_least(
                name,
                &format!("danger over {surface_name}"),
                ratio,
                AA_NORMAL_TEXT,
            );
            let ratio = contrast_ratio(colors.accent, surface);
            assert_ratio_at_least(
                name,
                &format!("accent over {surface_name}"),
                ratio,
                AA_NON_TEXT,
            );
        }
    }
}

#[test]
fn black_theme_passes_all_normal_text_pairs() {
    let colors = builtin_colors(ThemeName::Black);
    let surfaces = solid_surfaces(ThemeName::Black);
    assert_eq!(surfaces.window, LookColor::from_rgb(0x000000));
    assert_eq!(surfaces.content, LookColor::from_rgb(0x000000));
    assert_eq!(surfaces.card, LookColor::from_rgb(0x0A0A0A));

    for (surface_name, surface) in [
        ("window", surfaces.window),
        ("content", surfaces.content),
        ("card", surfaces.card),
    ] {
        for (role, color) in [
            ("text", colors.text),
            ("text_secondary", colors.text_secondary),
            ("text_tertiary", colors.text_tertiary),
        ] {
            let ratio = contrast_ratio(color, surface);
            assert_ratio_at_least(
                "Black",
                &format!("{role} over {surface_name}"),
                ratio,
                AA_NORMAL_TEXT,
            );
        }
    }
    let ratio = contrast_ratio(colors.accent_text, colors.accent);
    assert_ratio_at_least("Black", "accent_text over accent", ratio, AA_NORMAL_TEXT);
    for (surface_name, surface) in [("content", surfaces.content), ("card", surfaces.card)] {
        let ratio = contrast_ratio(colors.danger, surface);
        assert_ratio_at_least(
            "Black",
            &format!("danger over {surface_name}"),
            ratio,
            AA_NORMAL_TEXT,
        );
        let ratio = contrast_ratio(colors.accent, surface);
        assert_ratio_at_least(
            "Black",
            &format!("accent over {surface_name}"),
            ratio,
            AA_NON_TEXT,
        );
    }
}

#[test]
fn default_palette_contrast_values_are_pinned() {
    // (theme, name, foreground role, surface role, expected WCAG ratio)
    // Computed with sRGB relative luminance and source-over alpha compositing
    // against the default built-in Solid palette. A drift larger than
    // PIN_TOLERANCE means the built-in palette no longer matches the
    // documented RustyFiles values.
    const CASES: &[(ThemeName, &str, &str, &str, f64)] = &[
        (ThemeName::Light, "Light", "text", "window", 16.00),
        (ThemeName::Light, "Light", "text", "content", 16.87),
        (ThemeName::Light, "Light", "text", "card", 16.87),
        (ThemeName::Light, "Light", "text_secondary", "window", 6.03),
        (ThemeName::Light, "Light", "text_secondary", "content", 6.07),
        (ThemeName::Light, "Light", "text_secondary", "card", 6.07),
        (ThemeName::Light, "Light", "text_tertiary", "window", 3.33),
        (ThemeName::Light, "Light", "text_tertiary", "content", 3.32),
        (ThemeName::Light, "Light", "text_tertiary", "card", 3.32),
        (ThemeName::Light, "Light", "accent_text", "accent", 6.31),
        (ThemeName::Light, "Light", "danger", "content", 5.38),
        (ThemeName::Light, "Light", "danger", "card", 5.38),
        (ThemeName::Light, "Light", "accent", "content", 5.99),
        (ThemeName::Light, "Light", "accent", "card", 5.99),
        (ThemeName::Dark, "Dark", "text", "window", 14.55),
        (ThemeName::Dark, "Dark", "text", "content", 15.39),
        (ThemeName::Dark, "Dark", "text", "card", 12.59),
        (ThemeName::Dark, "Dark", "text_secondary", "window", 8.67),
        (ThemeName::Dark, "Dark", "text_secondary", "content", 8.97),
        (ThemeName::Dark, "Dark", "text_secondary", "card", 7.68),
        (ThemeName::Dark, "Dark", "text_tertiary", "window", 4.48),
        (ThemeName::Dark, "Dark", "text_tertiary", "content", 4.61),
        (ThemeName::Dark, "Dark", "text_tertiary", "card", 4.21),
        (ThemeName::Dark, "Dark", "accent_text", "accent", 10.37),
        (ThemeName::Dark, "Dark", "danger", "content", 8.48),
        (ThemeName::Dark, "Dark", "danger", "card", 6.88),
        (ThemeName::Dark, "Dark", "accent", "content", 9.58),
        (ThemeName::Dark, "Dark", "accent", "card", 7.76),
        (ThemeName::Black, "Black", "text", "window", 21.00),
        (ThemeName::Black, "Black", "text", "content", 21.00),
        (ThemeName::Black, "Black", "text", "card", 19.80),
        (ThemeName::Black, "Black", "text_secondary", "window", 10.59),
        (
            ThemeName::Black,
            "Black",
            "text_secondary",
            "content",
            10.59,
        ),
        (ThemeName::Black, "Black", "text_secondary", "card", 10.31),
        (ThemeName::Black, "Black", "text_tertiary", "window", 5.32),
        (ThemeName::Black, "Black", "text_tertiary", "content", 5.32),
        (ThemeName::Black, "Black", "text_tertiary", "card", 5.37),
        (ThemeName::Black, "Black", "accent_text", "accent", 10.37),
        (ThemeName::Black, "Black", "danger", "content", 10.34),
        (ThemeName::Black, "Black", "danger", "card", 9.75),
        (ThemeName::Black, "Black", "accent", "content", 11.67),
        (ThemeName::Black, "Black", "accent", "card", 11.01),
    ];

    for &(theme, name, foreground_role, surface_role, expected) in CASES {
        let colors = builtin_colors(theme);
        let surfaces = solid_surfaces(theme);
        let foreground = match foreground_role {
            "text" => colors.text,
            "text_secondary" => colors.text_secondary,
            "text_tertiary" => colors.text_tertiary,
            "accent_text" => colors.accent_text,
            "danger" => colors.danger,
            "accent" => colors.accent,
            other => panic!("unknown foreground role {other}"),
        };
        let background = match surface_role {
            "window" => surfaces.window,
            "content" => surfaces.content,
            "card" => surfaces.card,
            "accent" => colors.accent,
            other => panic!("unknown surface role {other}"),
        };
        let ratio = contrast_ratio(foreground, background);
        assert_pinned(
            name,
            &format!("{foreground_role} over {surface_role}"),
            ratio,
            expected,
        );
    }
}

#[test]
fn documented_tertiary_text_exceptions_stay_below_aa() {
    // RustyFiles' built-in palette uses muted tertiary text (45% black on
    // Light, 46% white on Dark, 50% white on Black). Keeping that palette
    // verbatim for RustyFiles fidelity means Light tertiary text is below the
    // 4.5:1 AA threshold on every Solid surface (~3.32-3.33:1; the plan names
    // 3.32:1 over content/card), and Dark tertiary text is below it on card
    // (~4.21:1, the documented value) and on the window (~4.48:1); Dark
    // tertiary over content passes (~4.61:1). These are pinned as documented
    // palette-fidelity exceptions instead of hiding them or changing the
    // palette.
    let light = builtin_colors(ThemeName::Light);
    let light_surfaces = solid_surfaces(ThemeName::Light);
    let light_content = contrast_ratio(light.text_tertiary, light_surfaces.content);
    let light_card = contrast_ratio(light.text_tertiary, light_surfaces.card);
    let light_window = contrast_ratio(light.text_tertiary, light_surfaces.window);
    assert!(
        light_content < AA_NORMAL_TEXT,
        "Light text_tertiary over content must stay below AA: {light_content:.3}"
    );
    assert!(
        light_card < AA_NORMAL_TEXT,
        "Light text_tertiary over card must stay below AA: {light_card:.3}"
    );
    assert!(
        light_window < AA_NORMAL_TEXT,
        "Light text_tertiary over window must stay below AA: {light_window:.3}"
    );
    assert_pinned("Light", "text_tertiary over content", light_content, 3.32);
    assert_pinned("Light", "text_tertiary over card", light_card, 3.32);
    assert_pinned("Light", "text_tertiary over window", light_window, 3.33);

    let dark = builtin_colors(ThemeName::Dark);
    let dark_surfaces = solid_surfaces(ThemeName::Dark);
    let dark_content = contrast_ratio(dark.text_tertiary, dark_surfaces.content);
    let dark_card = contrast_ratio(dark.text_tertiary, dark_surfaces.card);
    let dark_window = contrast_ratio(dark.text_tertiary, dark_surfaces.window);
    assert!(
        dark_card < AA_NORMAL_TEXT,
        "Dark text_tertiary over card must stay below AA: {dark_card:.3}"
    );
    assert!(
        dark_window < AA_NORMAL_TEXT,
        "Dark text_tertiary over window must stay below AA: {dark_window:.3}"
    );
    assert!(
        dark_content >= AA_NORMAL_TEXT,
        "Dark text_tertiary over content must stay at or above AA: {dark_content:.3}"
    );
    assert_pinned("Dark", "text_tertiary over content", dark_content, 4.61);
    assert_pinned("Dark", "text_tertiary over card", dark_card, 4.21);
    assert_pinned("Dark", "text_tertiary over window", dark_window, 4.48);
}
