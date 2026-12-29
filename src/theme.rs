//! rustypad's visual system, driven by RustyFiles' `look.json`.
//!
//! Appearance priority (highest first):
//! 1. Explicit local theme override in rustypad's settings (`appearance = local`).
//! 2. RustyFiles' `look.json` when present and valid (the default: "Follow
//!    RustyFiles").
//! 3. `--theme` passed on the command line (only when no look file applies).
//! 4. Windows' light/dark setting and accent colour.
//! 5. Built-in safe defaults (RustyFiles' own light, dark and black palettes).
//!
//! Interface typography and language (any of the 49 RustyFiles interface
//! languages) always follow `look.json` when present, even in local-theme
//! mode: a `language` code in `look.json` wins over `--lang`, and `--lang` is
//! used when the look file has no language (otherwise the Windows UI language
//! applies). The local theme replaces only the palette and window material so
//! it never mixes RustyFiles' dark colours with a light surface or vice versa.

use std::sync::Arc;

use gpui::{App, Hsla, Rgba, SharedString, WindowAppearance, font};
use gpui_component::{Theme, ThemeMode};

use crate::cli::RequestedTheme;
use crate::fonts;
use crate::look::{GlassValues, LookColor, LookColors, LookFile, MaterialName, ThemeName};
use crate::settings::{AppearanceMode, Settings, ThemeSetting};

/// Default interface font family requested from Windows.
pub const DEFAULT_UI_FONT: &str = "Segoe UI Variable Text";
/// Fallback accent for light surfaces when Windows' accent cannot be read.
pub const DEFAULT_LIGHT_ACCENT: u32 = 0x005FB8;
/// Fallback accent for dark surfaces when Windows' accent cannot be read.
pub const DEFAULT_DARK_ACCENT: u32 = 0x60CDFF;

/// Resolves a local theme setting against Windows' light/dark state.
pub fn resolve_theme_setting(setting: ThemeSetting, system_dark: bool) -> ThemeName {
    match setting {
        ThemeSetting::System => {
            if system_dark {
                ThemeName::Dark
            } else {
                ThemeName::Light
            }
        }
        ThemeSetting::Light => ThemeName::Light,
        ThemeSetting::Dark => ThemeName::Dark,
        ThemeSetting::Black => ThemeName::Black,
    }
}

/// Whether a GPUI window appearance is dark.
pub fn system_is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// The 15 semantic colours with every value resolved to a concrete colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticColors {
    /// Window ground wash.
    pub window: LookColor,
    /// Sidebar fill.
    pub sidebar: LookColor,
    /// Content / editing surface wash.
    pub content: LookColor,
    /// Menus and dialogs.
    pub card: LookColor,
    /// Primary text.
    pub text: LookColor,
    /// Secondary text.
    pub text_secondary: LookColor,
    /// Tertiary text.
    pub text_tertiary: LookColor,
    /// Borders.
    pub border: LookColor,
    /// Dividers.
    pub divider: LookColor,
    /// Accent.
    pub accent: LookColor,
    /// Text on accent.
    pub accent_text: LookColor,
    /// Neutral hover.
    pub hover: LookColor,
    /// Pressed / selected neutral fill.
    pub pressed: LookColor,
    /// Text selection highlight.
    pub selection: LookColor,
    /// Danger / error colour.
    pub danger: LookColor,
}

impl SemanticColors {
    /// RustyFiles' built-in palette for `theme`, using `accent` when supplied
    /// (Windows' accent colour, or `None` for RustyFiles' default accent).
    pub fn builtin(theme: ThemeName, accent: Option<LookColor>) -> Self {
        let alpha = |rgb: u32, a: f32| LookColor::from_rgb(rgb).with_alpha(a);
        let opaque = LookColor::from_rgb;
        match theme {
            ThemeName::Light => Self {
                window: alpha(0xF3F3F3, 0.30),
                sidebar: alpha(0xFFFFFF, 0.0),
                content: alpha(0xFFFFFF, 0.50),
                card: opaque(0xF9F9F9),
                text: alpha(0x000000, 0.90),
                text_secondary: alpha(0x000000, 0.62),
                text_tertiary: alpha(0x000000, 0.45),
                border: alpha(0x000000, 0.07),
                divider: alpha(0x000000, 0.07),
                accent: accent.unwrap_or_else(|| opaque(DEFAULT_LIGHT_ACCENT)),
                accent_text: opaque(0xFFFFFF),
                hover: alpha(0x000000, 0.04),
                pressed: alpha(0x000000, 0.07),
                selection: alpha(0x000000, 0.06),
                danger: opaque(0xC42B1C),
            },
            ThemeName::Dark => Self {
                window: alpha(0x202020, 0.40),
                sidebar: alpha(0x000000, 0.0),
                content: alpha(0x141414, 0.45),
                card: opaque(0x2C2C2C),
                text: alpha(0xFFFFFF, 0.94),
                text_secondary: alpha(0xFFFFFF, 0.70),
                text_tertiary: alpha(0xFFFFFF, 0.46),
                border: alpha(0xFFFFFF, 0.08),
                divider: alpha(0xFFFFFF, 0.07),
                accent: accent.unwrap_or_else(|| opaque(DEFAULT_DARK_ACCENT)),
                accent_text: alpha(0x000000, 0.90),
                hover: alpha(0xFFFFFF, 0.06),
                pressed: alpha(0xFFFFFF, 0.10),
                selection: alpha(0xFFFFFF, 0.085),
                danger: opaque(0xFF99A4),
            },
            ThemeName::Black => Self {
                window: opaque(0x000000),
                sidebar: alpha(0x000000, 0.0),
                content: opaque(0x000000),
                card: opaque(0x0A0A0A),
                text: opaque(0xFFFFFF),
                text_secondary: alpha(0xFFFFFF, 0.72),
                text_tertiary: alpha(0xFFFFFF, 0.50),
                border: alpha(0xFFFFFF, 0.14),
                divider: alpha(0xFFFFFF, 0.12),
                accent: accent.unwrap_or_else(|| opaque(DEFAULT_DARK_ACCENT)),
                accent_text: alpha(0x000000, 0.90),
                hover: alpha(0xFFFFFF, 0.08),
                pressed: alpha(0xFFFFFF, 0.12),
                selection: alpha(0xFFFFFF, 0.11),
                danger: opaque(0xFF99A4),
            },
        }
    }

    /// Applies every valid `colors` entry from `look.json` over this palette.
    pub fn with_overrides(mut self, overrides: &LookColors) -> Self {
        macro_rules! apply {
            ($field:ident) => {
                if let Some(color) = overrides.$field {
                    self.$field = color;
                }
            };
        }
        apply!(window);
        apply!(sidebar);
        apply!(content);
        apply!(card);
        apply!(text);
        apply!(text_secondary);
        apply!(text_tertiary);
        apply!(border);
        apply!(divider);
        apply!(accent);
        apply!(accent_text);
        apply!(hover);
        apply!(pressed);
        apply!(selection);
        apply!(danger);
        self
    }
}

/// Where the resolved appearance came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppearanceOrigin {
    /// Followed RustyFiles' `look.json`.
    LookFile,
    /// Explicit local theme override from rustypad settings.
    LocalOverride,
    /// `--theme` with no look file in effect.
    CommandLine,
    /// Windows' system theme with no look file or local override.
    System,
}

/// The complete appearance in effect right now.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedAppearance {
    /// Concrete light/dark/black theme.
    pub theme: ThemeName,
    /// Resolved semantic palette.
    pub colors: SemanticColors,
    /// Requested interface font family (resolved against installed fonts later).
    pub font: String,
    /// Text size percentage (75 to 125).
    pub text_percent: u16,
    /// Requested window material after theme rules (Black always uses Solid).
    pub material: MaterialName,
    /// HyperGlass values when `material` is Glass.
    pub glass: GlassValues,
    /// Requested language (`None` follows the system; look file/CLI code otherwise).
    pub language_request: Option<String>,
    /// Which source won.
    pub origin: AppearanceOrigin,
}

impl ResolvedAppearance {
    /// Whether the theme is dark (Dark or Black).
    pub fn dark(&self) -> bool {
        self.theme.is_dark()
    }

    /// Whether this is the opaque Black theme.
    pub fn black(&self) -> bool {
        self.theme.is_black()
    }

    /// Interface scale factor derived from `text_percent`.
    pub fn scale(&self) -> f32 {
        f32::from(self.text_percent) / 100.0
    }
}

/// Inputs for resolving the appearance.
pub struct ResolveInput<'a> {
    /// Saved local settings.
    pub settings: &'a Settings,
    /// Command-line theme request.
    pub startup_theme: Option<RequestedTheme>,
    /// Command-line language request.
    pub startup_lang: Option<&'a str>,
    /// Validated look file, if one is available.
    pub look: Option<&'a LookFile>,
    /// Whether Windows is currently in dark mode.
    pub system_is_dark: bool,
    /// Windows accent colour, if it could be read.
    pub system_accent: Option<LookColor>,
}

/// Resolves the effective appearance using the documented priority.
pub fn resolve_appearance(input: ResolveInput<'_>) -> ResolvedAppearance {
    let system_theme = if input.system_is_dark {
        ThemeName::Dark
    } else {
        ThemeName::Light
    };
    let cli_lang = input.startup_lang.map(str::to_owned);
    let follow = input.settings.appearance == AppearanceMode::FollowRustyFiles;

    if follow && let Some(look) = input.look {
        let theme = look
            .theme
            .or_else(|| look.theme_setting.map(|c| c.resolve(input.system_is_dark)))
            .unwrap_or(system_theme);
        let mut colors =
            SemanticColors::builtin(theme, input.system_accent).with_overrides(&look.colors);
        if let Some(accent) = look.accent {
            colors.accent = accent;
        }
        let material = if theme.is_black() {
            MaterialName::Solid
        } else {
            look.material.unwrap_or(MaterialName::Solid)
        };
        let glass = if material == MaterialName::Glass {
            look.glass.unwrap_or_default()
        } else {
            GlassValues::default()
        };
        return ResolvedAppearance {
            theme,
            colors,
            font: look
                .font
                .clone()
                .unwrap_or_else(|| DEFAULT_UI_FONT.to_string()),
            text_percent: look.text_percent.unwrap_or(100),
            material,
            glass,
            language_request: look.language.clone().or(cli_lang),
            origin: AppearanceOrigin::LookFile,
        };
    }

    if !follow {
        // Explicit local theme: local palette and Solid material, while
        // typography, size and language still follow the look file when present.
        let theme = resolve_theme_setting(input.settings.theme, input.system_is_dark);
        let colors = SemanticColors::builtin(theme, input.system_accent);
        return ResolvedAppearance {
            theme,
            colors,
            font: input
                .look
                .and_then(|look| look.font.clone())
                .unwrap_or_else(|| DEFAULT_UI_FONT.to_string()),
            text_percent: input.look.and_then(|look| look.text_percent).unwrap_or(100),
            material: MaterialName::Solid,
            glass: GlassValues::default(),
            language_request: input
                .look
                .and_then(|look| look.language.clone())
                .or(cli_lang),
            origin: AppearanceOrigin::LocalOverride,
        };
    }

    // Follow RustyFiles, but standalone without a look file: system theme,
    // optionally overridden by --theme, and Solid material.
    let (theme, origin) = match input.startup_theme {
        Some(RequestedTheme::System) => (system_theme, AppearanceOrigin::CommandLine),
        Some(RequestedTheme::Light) => (ThemeName::Light, AppearanceOrigin::CommandLine),
        Some(RequestedTheme::Dark) => (ThemeName::Dark, AppearanceOrigin::CommandLine),
        Some(RequestedTheme::Black) => (ThemeName::Black, AppearanceOrigin::CommandLine),
        None => (system_theme, AppearanceOrigin::System),
    };
    ResolvedAppearance {
        theme,
        colors: SemanticColors::builtin(theme, input.system_accent),
        font: DEFAULT_UI_FONT.to_string(),
        text_percent: 100,
        material: MaterialName::Solid,
        glass: GlassValues::default(),
        language_request: cli_lang,
        origin,
    }
}

fn to_hsla(color: LookColor) -> Hsla {
    Rgba {
        r: f32::from(color.r) / 255.0,
        g: f32::from(color.g) / 255.0,
        b: f32::from(color.b) / 255.0,
        a: f32::from(color.a) / 255.0,
    }
    .into()
}

fn mix(a: LookColor, b: LookColor, t: f32) -> LookColor {
    let channel = |x: u8, y: u8| {
        (f32::from(x) * (1.0 - t) + f32::from(y) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    LookColor {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: a.a,
    }
}

fn ground_color(theme: ThemeName) -> LookColor {
    match theme {
        ThemeName::Light => LookColor::from_rgb(0xF3F3F3),
        ThemeName::Dark => LookColor::from_rgb(0x202020),
        ThemeName::Black => LookColor::from_rgb(0x000000),
    }
}

/// Alpha pairs `(window_bg, content_bg)` of rustypad's own washes over
/// HyperGlass, following RustyFiles' `glass_washes` exactly:
/// 50 is the veil the app shipped with, 0 is no veil, 100 is the Mica-strength
/// wash, and each side of 50 is a straight line.
pub fn glass_washes(dark: bool, surface: f32) -> (f32, f32) {
    let (w50, c50, w100, c100) = if dark {
        (0.18, 0.22, 0.40, 0.45)
    } else {
        (0.20, 0.35, 0.30, 0.50)
    };
    let v = if surface.is_finite() {
        surface.clamp(0.0, 100.0)
    } else {
        50.0
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    if v <= 50.0 {
        let t = v / 50.0;
        (lerp(0.0, w50, t), lerp(0.0, c50, t))
    } else {
        let t = (v - 50.0) / 50.0;
        (lerp(w50, w100, t), lerp(c50, c100, t))
    }
}

/// All resolved colours used by the interface renderer.
///
/// Raw semantic colours keep the alpha from `look.json`; `window_bg`,
/// `content_bg`, `sidebar_bg` and `card_bg` return the colour actually painted
/// for the current material: raw over DWM materials/HyperGlass, or composited
/// over the opaque ground for Solid and Black.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Whether the theme is dark (Dark or Black).
    pub dark: bool,
    /// Whether this is the opaque Black theme.
    pub black: bool,
    /// Whether a window material shows behind the UI.
    pub see_through: bool,
    /// Whether HyperGlass is drawn and showing.
    pub glass_shown: bool,
    /// HyperGlass `surface` value used for the washes.
    pub glass_surface: f32,
    /// Interface text size percentage / 100.
    pub scale: f32,
    /// Opaque ground colour for Solid and Black.
    pub ground: Hsla,
    ground_look: LookColor,
    window_look: LookColor,
    sidebar_look: LookColor,
    content_look: LookColor,
    card_look: LookColor,
    /// Primary text.
    pub text: Hsla,
    /// Secondary text.
    pub text_secondary: Hsla,
    /// Tertiary text.
    pub text_tertiary: Hsla,
    /// Borders.
    pub border: Hsla,
    /// Dividers.
    pub divider: Hsla,
    /// Accent colour.
    pub accent: Hsla,
    /// Text on accent.
    pub accent_text: Hsla,
    /// Accent hover fill.
    pub accent_hover: Hsla,
    /// Accent pressed fill.
    pub accent_pressed: Hsla,
    /// Soft accent tint.
    pub accent_soft: Hsla,
    /// Neutral hover fill.
    pub hover: Hsla,
    /// Pressed / selected neutral fill.
    pub pressed: Hsla,
    /// Selection highlight.
    pub selection: Hsla,
    /// Danger / error colour.
    pub danger: Hsla,
    /// Dialog backdrop dim.
    pub backdrop: Hsla,
    /// Scrollbar thumb.
    pub scrollbar_thumb: Hsla,
    /// Scrollbar thumb on hover.
    pub scrollbar_thumb_hover: Hsla,
    /// Caption close-button hover fill.
    pub close_hover: Hsla,
    /// Caption close-button pressed fill.
    pub close_pressed: Hsla,
    /// Glyph on the close-button hover fill.
    pub close_text: Hsla,
}

impl Palette {
    /// Builds the palette for a resolved appearance and current material state.
    pub fn new(
        appearance: &ResolvedAppearance,
        material_see_through: bool,
        glass_shown: bool,
    ) -> Self {
        let theme = appearance.theme;
        let colors = appearance.colors;
        let black = theme.is_black();
        let see_through = material_see_through && !black;
        let shown = glass_shown && see_through && appearance.material == MaterialName::Glass;
        let ground_look = ground_color(theme);

        let white = LookColor::from_rgb(0xFFFFFF);
        let black_color = LookColor::from_rgb(0x000000);
        let accent = colors.accent;
        let accent_hover_look = if accent.luminance() < 0.62 {
            mix(accent, white, 0.14)
        } else {
            mix(accent, black_color, 0.12)
        };
        let accent_pressed_look = mix(accent, black_color, 0.22);
        let danger = colors.danger;
        let close_text_look = if danger.luminance() > 0.58 {
            black_color
        } else {
            white
        };

        Self {
            dark: theme.is_dark(),
            black,
            see_through,
            glass_shown: shown,
            glass_surface: appearance.glass.surface.clamp(0.0, 100.0),
            scale: appearance.scale(),
            ground: to_hsla(ground_look),
            ground_look,
            window_look: colors.window,
            sidebar_look: colors.sidebar,
            content_look: colors.content,
            card_look: colors.card,
            text: to_hsla(colors.text),
            text_secondary: to_hsla(colors.text_secondary),
            text_tertiary: to_hsla(colors.text_tertiary),
            border: to_hsla(colors.border),
            divider: to_hsla(colors.divider),
            accent: to_hsla(accent),
            accent_text: to_hsla(colors.accent_text),
            accent_hover: to_hsla(accent_hover_look),
            accent_pressed: to_hsla(accent_pressed_look),
            accent_soft: to_hsla(accent.with_alpha(0.16)),
            hover: to_hsla(colors.hover),
            pressed: to_hsla(colors.pressed),
            selection: to_hsla(colors.selection),
            danger: to_hsla(danger),
            backdrop: to_hsla(black_color.with_alpha(if theme.is_dark() { 0.48 } else { 0.22 })),
            scrollbar_thumb: to_hsla(colors.text.with_alpha(0.32)),
            scrollbar_thumb_hover: to_hsla(colors.text.with_alpha(0.55)),
            close_hover: to_hsla(danger),
            close_pressed: to_hsla(mix(danger, black_color, 0.25)),
            close_text: to_hsla(close_text_look),
        }
    }

    fn wash(&self, raw: LookColor, window: bool) -> Hsla {
        if self.glass_shown {
            let (w, c) = glass_washes(self.dark, self.glass_surface);
            to_hsla(raw.with_alpha(if window { w } else { c }))
        } else if self.see_through {
            to_hsla(raw)
        } else {
            to_hsla(raw.composite_over(self.ground_look))
        }
    }

    fn solid_surface(&self, raw: LookColor) -> Hsla {
        if self.see_through {
            to_hsla(raw)
        } else {
            to_hsla(raw.composite_over(self.ground_look))
        }
    }

    /// Effective title-bar and status-bar background.
    pub fn window_bg(&self) -> Hsla {
        self.wash(self.window_look, true)
    }

    /// Effective editing surface background.
    pub fn content_bg(&self) -> Hsla {
        self.wash(self.content_look, false)
    }

    /// Effective sidebar background.
    pub fn sidebar_bg(&self) -> Hsla {
        self.solid_surface(self.sidebar_look)
    }

    /// Effective menu/dialog/card background.
    pub fn card_bg(&self) -> Hsla {
        self.solid_surface(self.card_look)
    }

    /// Whether the root should paint the opaque ground itself.
    pub fn needs_ground(&self) -> bool {
        !self.see_through
    }
}

/// Fonts resolved once (and again when `look.json` or an editor override
/// changes the active family).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonts {
    /// Interface family.
    pub ui: SharedString,
    /// Editor (document text) family.
    pub editor: SharedString,
}

fn installed(cx: &App, choices: &[&str]) -> Option<SharedString> {
    let system = cx.text_system();
    for name in choices {
        let id = system.resolve_font(&font(*name));
        if system
            .get_font_for_id(id)
            .is_some_and(|face| face.family.as_str().eq_ignore_ascii_case(name))
        {
            return Some((*name).into());
        }
    }
    None
}

/// Picks the interface and editor font families against the installed fonts.
///
/// The interface family follows `requested_ui` (RustyFiles' look font) when
/// installed, then the ecosystem UI fonts, falling back to GPUI's system UI
/// font. The editor family follows [`fonts::editor_font_choices`]: an explicit
/// override when given, otherwise the look font (the default "follow
/// RustyFiles" behavior), then the monospace fallback chain and finally GPUI's
/// system UI font.
pub fn resolve_fonts(cx: &App, requested_ui: Option<&str>, override_editor: Option<&str>) -> Fonts {
    let mut ui_choices: Vec<&str> = Vec::new();
    if let Some(name) = requested_ui.filter(|name| !name.trim().is_empty()) {
        ui_choices.push(name.trim());
    }
    if cfg!(windows) {
        ui_choices.extend(["Segoe UI Variable Text", "Segoe UI"]);
    } else {
        ui_choices.extend(["Inter", "SF Pro Text", "Segoe UI", "Noto Sans"]);
    }
    let ui = installed(cx, &ui_choices).unwrap_or_else(|| fonts::SYSTEM_UI_FONT.into());
    let editor_choices = fonts::editor_font_choices(requested_ui, override_editor, cfg!(windows));
    let editor_refs: Vec<&str> = editor_choices.iter().map(String::as_str).collect();
    let editor = installed(cx, &editor_refs).unwrap_or_else(|| fonts::SYSTEM_UI_FONT.into());
    Fonts { ui, editor }
}

/// Applies the active palette to gpui-component's text editor engine.
///
/// `editor_px` is the effective document text size in logical pixels (see
/// [`fonts::editor_px`]). Only the editing surface is used from
/// gpui-component; every pixel of chrome is drawn by rustypad itself from the
/// same [`Palette`].
pub fn apply_component_theme(cx: &mut App, palette: &Palette, fonts: &Fonts, editor_px: f32) {
    let mode = if palette.dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let scale = palette.scale;
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = fonts.ui.clone();
        theme.mono_font_family = fonts.editor.clone();
        theme.font_size = gpui::px(13. * scale);
        theme.mono_font_size = gpui::px(editor_px);
        theme.radius = gpui::px(6. * scale);
        theme.radius_lg = gpui::px(10. * scale);
        theme.focus_ring = false;

        theme.colors.background = palette.content_bg();
        theme.colors.foreground = palette.text;
        theme.colors.muted_foreground = palette.text_tertiary;
        theme.colors.border = palette.border;
        theme.colors.input = palette.border;
        theme.colors.caret = palette.accent;
        theme.colors.selection = palette.selection;
        theme.colors.primary = palette.accent;
        theme.colors.primary_foreground = palette.accent_text;
        theme.colors.secondary = palette.hover;
        theme.colors.secondary_foreground = palette.text;
        theme.colors.accent = palette.hover;
        theme.colors.accent_foreground = palette.text;
        theme.colors.danger = palette.danger;
        theme.colors.ring = palette.accent;
        theme.colors.popover = palette.card_bg();
        theme.colors.popover_foreground = palette.text;
        theme.colors.scrollbar = palette.content_bg();
        theme.colors.scrollbar_thumb = palette.scrollbar_thumb;
        theme.colors.scrollbar_thumb_hover = palette.scrollbar_thumb_hover;

        let mut highlight = (*theme.highlight_theme).clone();
        highlight.style.editor_background = Some(palette.content_bg());
        highlight.style.editor_foreground = Some(palette.text);
        highlight.style.editor_active_line = None;
        highlight.style.editor_gutter_background = Some(palette.content_bg());
        highlight.style.editor_invisible = Some(palette.text_tertiary);
        theme.highlight_theme = Arc::new(highlight);
    });
}

/// Windows' accent colour from the current user's DWM registry value, if
/// readable. This is a read-only lookup; rustypad never writes the registry.
#[cfg(windows)]
pub fn system_accent() -> Option<LookColor> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::PCWSTR;
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\DWM\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "AccentColor\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: both strings are NUL-terminated UTF-16 buffers that outlive the
    // call, and `data`/`size` describe a valid 4-byte output buffer of the type
    // requested with `RRF_RT_REG_DWORD`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut std::ffi::c_void),
            Some(&mut size),
        )
    };
    status.ok().ok()?;
    // DWM stores AccentColor as 0xAABBGGRR.
    Some(LookColor {
        r: (data & 0xFF) as u8,
        g: ((data >> 8) & 0xFF) as u8,
        b: ((data >> 16) & 0xFF) as u8,
        a: 255,
    })
}

/// Non-Windows builds have no DWM accent to follow.
#[cfg(not(windows))]
pub fn system_accent() -> Option<LookColor> {
    None
}

/// Reads the current Windows accent once for startup resolution.
pub fn current_system_accent() -> Option<LookColor> {
    system_accent()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look_with(json: &str) -> LookFile {
        crate::look::parse(json.as_bytes()).unwrap()
    }

    fn input<'a>(
        settings: &'a Settings,
        look: Option<&'a LookFile>,
        startup_theme: Option<RequestedTheme>,
        system_is_dark: bool,
    ) -> ResolveInput<'a> {
        ResolveInput {
            settings,
            startup_theme,
            startup_lang: None,
            look,
            system_is_dark,
            system_accent: None,
        }
    }

    #[test]
    fn system_theme_follows_window_appearance() {
        assert!(!system_is_dark(WindowAppearance::Light));
        assert!(system_is_dark(WindowAppearance::Dark));
        assert!(system_is_dark(WindowAppearance::VibrantDark));
        assert!(!system_is_dark(WindowAppearance::VibrantLight));
        assert_eq!(
            resolve_theme_setting(ThemeSetting::Dark, false),
            ThemeName::Dark
        );
        assert_eq!(
            resolve_theme_setting(ThemeSetting::Black, false),
            ThemeName::Black
        );
        assert_eq!(
            resolve_theme_setting(ThemeSetting::System, true),
            ThemeName::Dark
        );
        assert_eq!(
            resolve_theme_setting(ThemeSetting::System, false),
            ThemeName::Light
        );
    }

    #[test]
    fn builtin_palettes_match_rustyfiles_light_dark_and_black() {
        let light = SemanticColors::builtin(ThemeName::Light, None);
        assert_eq!(
            light.window,
            LookColor {
                r: 0xF3,
                g: 0xF3,
                b: 0xF3,
                a: 77
            }
        );
        assert_eq!(light.card, LookColor::from_rgb(0xF9F9F9));
        assert_eq!(light.danger, LookColor::from_rgb(0xC42B1C));
        assert_eq!(light.accent, LookColor::from_rgb(DEFAULT_LIGHT_ACCENT));

        let dark = SemanticColors::builtin(ThemeName::Dark, None);
        assert_eq!(
            dark.window,
            LookColor {
                r: 0x20,
                g: 0x20,
                b: 0x20,
                a: 102
            }
        );
        assert_eq!(
            dark.content,
            LookColor {
                r: 0x14,
                g: 0x14,
                b: 0x14,
                a: 115
            }
        );
        assert_eq!(dark.card, LookColor::from_rgb(0x2C2C2C));
        assert_eq!(dark.danger, LookColor::from_rgb(0xFF99A4));
        assert_eq!(dark.accent, LookColor::from_rgb(DEFAULT_DARK_ACCENT));

        let black = SemanticColors::builtin(ThemeName::Black, None);
        assert_eq!(black.window.a, 255);
        assert_eq!(black.window, LookColor::from_rgb(0x000000));
        assert_eq!(black.content, LookColor::from_rgb(0x000000));
        assert_eq!(black.card, LookColor::from_rgb(0x0A0A0A));
        assert_eq!(black.text, LookColor::from_rgb(0xFFFFFF));
        assert_ne!(black.card, dark.card);
    }

    #[test]
    fn look_file_wins_over_command_line_and_overrides_every_color() {
        let settings = Settings::default();
        let look = look_with(
            r##"{
                "version": 1, "theme": "light", "theme_setting": "system",
                "language": "ru", "accent": "#FF8000", "font": "Verdana",
                "text_percent": 125, "material": "mica_alt",
                "colors": { "window": "#FAF0E666", "text": "#101010", "card": "#ABCDEF",
                            "accent": "#00FF00", "danger": "#AA0000" }
            }"##,
        );
        let resolved = resolve_appearance(input(
            &settings,
            Some(&look),
            Some(RequestedTheme::Black),
            true,
        ));
        assert_eq!(resolved.origin, AppearanceOrigin::LookFile);
        assert_eq!(resolved.theme, ThemeName::Light);
        assert_eq!(resolved.material, MaterialName::MicaAlt);
        assert_eq!(resolved.font, "Verdana");
        assert_eq!(resolved.text_percent, 125);
        assert_eq!(resolved.language_request.as_deref(), Some("ru"));
        assert_eq!(
            resolved.colors.window,
            LookColor {
                r: 0xFA,
                g: 0xF0,
                b: 0xE6,
                a: 0x66
            }
        );
        assert_eq!(resolved.colors.card, LookColor::from_rgb(0xABCDEF));
        assert_eq!(
            resolved.colors.accent,
            LookColor::from_rgb(0xFF8000),
            "the resolved accent field wins over colors.accent"
        );
        assert_eq!(resolved.colors.danger, LookColor::from_rgb(0xAA0000));
        assert_eq!(
            resolved.colors.text_secondary,
            SemanticColors::builtin(ThemeName::Light, None).text_secondary
        );
    }

    #[test]
    fn old_local_theme_value_does_not_block_look_file_in_default_mode() {
        let settings = Settings::parse_json(br#"{"theme":"light"}"#);
        assert_eq!(settings.appearance, AppearanceMode::FollowRustyFiles);
        let look = look_with(r#"{"version":1,"theme":"dark","material":"mica"}"#);
        let resolved = resolve_appearance(input(&settings, Some(&look), None, false));
        assert_eq!(resolved.theme, ThemeName::Dark);
        assert_eq!(resolved.material, MaterialName::Mica);
        assert_eq!(resolved.origin, AppearanceOrigin::LookFile);
    }

    #[test]
    fn explicit_local_override_uses_local_palette_but_keeps_typography_and_language() {
        let settings = Settings {
            appearance: AppearanceMode::Local,
            theme: ThemeSetting::Black,
            ..Default::default()
        };
        let look = look_with(
            r#"{"version":1,"theme":"dark","language":"ru","font":"Verdana","text_percent":112,"material":"glass"}"#,
        );
        let resolved = resolve_appearance(input(&settings, Some(&look), None, false));
        assert_eq!(resolved.origin, AppearanceOrigin::LocalOverride);
        assert_eq!(resolved.theme, ThemeName::Black);
        assert_eq!(resolved.material, MaterialName::Solid);
        assert_eq!(resolved.font, "Verdana");
        assert_eq!(resolved.text_percent, 112);
        assert_eq!(resolved.language_request.as_deref(), Some("ru"));
        assert_eq!(resolved.colors.card, LookColor::from_rgb(0x0A0A0A));
    }

    #[test]
    fn standalone_follows_system_then_cli_theme() {
        let settings = Settings::default();
        let system = resolve_appearance(input(&settings, None, None, true));
        assert_eq!(system.theme, ThemeName::Dark);
        assert_eq!(system.material, MaterialName::Solid);
        assert_eq!(system.origin, AppearanceOrigin::System);
        assert_eq!(system.font, DEFAULT_UI_FONT);

        let cli = resolve_appearance(input(&settings, None, Some(RequestedTheme::Black), false));
        assert_eq!(cli.theme, ThemeName::Black);
        assert_eq!(cli.origin, AppearanceOrigin::CommandLine);
        let cli = resolve_appearance(input(&settings, None, Some(RequestedTheme::Light), true));
        assert_eq!(cli.theme, ThemeName::Light);
    }

    #[test]
    fn black_theme_never_requests_glass_or_materials() {
        let settings = Settings::default();
        let look = look_with(
            r#"{"version":1,"theme":"black","material":"glass","glass":{"frost":80,"surface":10}}"#,
        );
        let resolved = resolve_appearance(input(&settings, Some(&look), None, true));
        assert_eq!(resolved.theme, ThemeName::Black);
        assert_eq!(resolved.material, MaterialName::Solid);
        let palette = Palette::new(&resolved, true, true);
        assert!(!palette.see_through && !palette.glass_shown);
        assert_eq!(palette.window_bg(), to_hsla(LookColor::from_rgb(0)));
        assert_eq!(palette.content_bg(), to_hsla(LookColor::from_rgb(0)));
        assert!(palette.needs_ground());
    }

    #[test]
    fn glass_values_only_apply_with_glass_material() {
        let settings = Settings::default();
        let look = look_with(
            r#"{"version":1,"theme":"dark","material":"mica","glass":{"frost":80,"surface":10}}"#,
        );
        let resolved = resolve_appearance(input(&settings, Some(&look), None, true));
        assert_eq!(resolved.material, MaterialName::Mica);
        assert_eq!(resolved.glass, GlassValues::default());

        let look = look_with(
            r#"{"version":1,"theme":"dark","material":"glass","glass":{"frost":80,"surface":10}}"#,
        );
        let resolved = resolve_appearance(input(&settings, Some(&look), None, true));
        assert_eq!(resolved.material, MaterialName::Glass);
        assert_eq!(resolved.glass.frost, 80.0);
        assert_eq!(resolved.glass.surface, 10.0);
    }

    #[test]
    fn palette_composes_alpha_over_solid_ground_and_keeps_raw_over_materials() {
        let settings = Settings::default();
        let look = look_with(
            r##"{"version":1,"theme":"dark","material":"mica",
                 "colors":{"window":"#20202066","content":"#14141473","card":"#2C2C2C",
                           "text":"#FFFFFFF0","accent":"#29F7FF","accent_text":"#000000E6"}}"##,
        );
        let resolved = resolve_appearance(input(&settings, Some(&look), None, true));

        let material = Palette::new(&resolved, true, false);
        assert!(material.see_through);
        assert_eq!(
            material.window_bg(),
            to_hsla(LookColor {
                r: 0x20,
                g: 0x20,
                b: 0x20,
                a: 0x66
            })
        );
        assert_eq!(
            material.content_bg(),
            to_hsla(LookColor {
                r: 0x14,
                g: 0x14,
                b: 0x14,
                a: 0x73
            })
        );
        assert_eq!(material.card_bg(), to_hsla(LookColor::from_rgb(0x2C2C2C)));

        let solid = Palette::new(&resolved, false, false);
        let expected_window = LookColor {
            r: 0x20,
            g: 0x20,
            b: 0x20,
            a: 0x66,
        }
        .composite_over(LookColor::from_rgb(0x202020));
        let expected_content = LookColor {
            r: 0x14,
            g: 0x14,
            b: 0x14,
            a: 0x73,
        }
        .composite_over(LookColor::from_rgb(0x202020));
        assert_eq!(solid.window_bg(), to_hsla(expected_window));
        assert_eq!(solid.content_bg(), to_hsla(expected_content));
        assert_eq!(solid.window_bg().a, 1.0);
        assert_eq!(solid.content_bg().a, 1.0);
        assert!(solid.needs_ground());
        assert!(!material.needs_ground());
    }

    #[test]
    fn glass_washes_follow_surface_values() {
        assert_eq!(glass_washes(true, 0.0), (0.0, 0.0));
        assert!((glass_washes(true, 50.0).0 - 0.18).abs() < 1e-6);
        assert!((glass_washes(true, 50.0).1 - 0.22).abs() < 1e-6);
        assert!((glass_washes(true, 100.0).0 - 0.40).abs() < 1e-6);
        assert!((glass_washes(false, 50.0).0 - 0.20).abs() < 1e-6);
        assert!((glass_washes(false, 100.0).1 - 0.50).abs() < 1e-6);
        assert_eq!(glass_washes(true, 999.0), glass_washes(true, 100.0));
        assert_eq!(glass_washes(true, f32::NAN), glass_washes(true, 50.0));

        let settings = Settings::default();
        let look =
            look_with(r#"{"version":1,"theme":"dark","material":"glass","glass":{"surface":100}}"#);
        let resolved = resolve_appearance(input(&settings, Some(&look), None, true));
        let glass = Palette::new(&resolved, true, true);
        assert!(glass.glass_shown);
        let expected_window = resolved.colors.window.with_alpha(0.40);
        let expected_content = resolved.colors.content.with_alpha(0.45);
        assert_eq!(glass.window_bg(), to_hsla(expected_window));
        assert_eq!(glass.content_bg(), to_hsla(expected_content));
        // While glass is starting (not shown), the palette still looks like the
        // starting material rather than double-applying the glass washes.
        let starting = Palette::new(&resolved, true, false);
        assert_eq!(starting.content_bg(), to_hsla(resolved.colors.content));
    }

    #[test]
    fn derived_roles_are_readable_for_light_dark_and_black() {
        for theme in [ThemeName::Light, ThemeName::Dark, ThemeName::Black] {
            let resolved = ResolvedAppearance {
                theme,
                colors: SemanticColors::builtin(theme, None),
                font: DEFAULT_UI_FONT.to_string(),
                text_percent: 100,
                material: MaterialName::Solid,
                glass: GlassValues::default(),
                language_request: None,
                origin: AppearanceOrigin::System,
            };
            let p = Palette::new(&resolved, false, false);
            assert_ne!(p.accent, p.accent_hover);
            assert_ne!(p.accent_hover, p.accent_pressed);
            assert_ne!(p.close_hover, p.close_pressed);
            assert!(p.backdrop.a > 0.0 && p.backdrop.a < 1.0);
            assert!(p.card_bg().a == 1.0 && p.window_bg().a == 1.0 && p.content_bg().a == 1.0);
            if theme.is_dark() {
                assert!(
                    p.text.l > p.content_bg().l || p.text.a < 1.0,
                    "light text on dark ground"
                );
            } else {
                assert!(p.text.l < p.content_bg().l, "dark text on light ground");
            }
            assert_ne!(p.text, p.text_secondary);
        }
    }

    #[test]
    fn editor_family_follows_look_font_unless_overridden() {
        let follow = fonts::editor_font_choices(Some("Verdana"), None, true);
        assert_eq!(follow[0], "Verdana");
        let override_choices = fonts::editor_font_choices(Some("Verdana"), Some("Consolas"), true);
        assert_eq!(override_choices[0], "Consolas");
        let fallback = fonts::editor_font_choices(None, None, true);
        assert_eq!(fallback[0], "Cascadia Mono");
        assert_eq!(fallback.last().map(String::as_str), Some(".SystemUIFont"));
    }

    #[test]
    fn scaling_follows_text_percent() {
        let settings = Settings::default();
        for percent in [87u16, 93, 100, 112, 125] {
            let look = look_with(&format!(
                r#"{{"version":1,"theme":"dark","text_percent":{percent}}}"#
            ));
            let resolved = resolve_appearance(input(&settings, Some(&look), None, true));
            assert_eq!(resolved.text_percent, percent);
            assert!((resolved.scale() - percent as f32 / 100.0).abs() < 1e-6);
            let p = Palette::new(&resolved, false, false);
            assert!((p.scale - percent as f32 / 100.0).abs() < 1e-6);
        }
    }
}
