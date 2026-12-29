//! RustyFiles' `look.json`: the look an add-on follows.
//!
//! RustyFiles writes this file beside the add-ons' folders and replaces it
//! whole whenever the user changes the theme, palette, accent, interface font,
//! text size, language, window material or HyperGlass values. Its contract is
//! documented in `docs/addons.md` of the RustyFiles repository (audited at
//! commit `d8a815dac73a374ae00fd76a747cae0e1d870ca8`).
//!
//! Unknown fields are ignored, invalid individual values fall back to the
//! defaults, and an unreadable or malformed file is never fatal: the watcher
//! keeps the last successfully applied look.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The layout this program understands.
pub const LOOK_VERSION: u32 = 1;
/// File name written by RustyFiles.
pub const LOOK_FILE_NAME: &str = "look.json";

/// One `#RRGGBB` or `#RRGGBBAA` colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookColor {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel (255 is opaque).
    pub a: u8,
}

impl LookColor {
    /// An opaque colour from a `0x00RRGGBB` value.
    pub const fn from_rgb(rgb: u32) -> Self {
        Self {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
            a: 255,
        }
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA`.
    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.trim().strip_prefix('#')?;
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
        match hex.len() {
            6 => Some(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: 255,
            }),
            8 => Some(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: byte(6)?,
            }),
            _ => None,
        }
    }

    /// The same colour with another alpha (0.0 to 1.0).
    pub fn with_alpha(self, alpha: f32) -> Self {
        Self {
            a: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    /// The alpha channel as 0.0 to 1.0.
    pub fn alpha(self) -> f32 {
        f32::from(self.a) / 255.0
    }

    /// Composes this colour over an opaque ground, returning an opaque colour.
    pub fn composite_over(self, ground: LookColor) -> Self {
        let a = u32::from(self.a);
        let blend = |top: u8, bottom: u8| {
            ((u32::from(top) * a + u32::from(bottom) * (255 - a) + 127) / 255) as u8
        };
        Self {
            r: blend(self.r, ground.r),
            g: blend(self.g, ground.g),
            b: blend(self.b, ground.b),
            a: 255,
        }
    }

    /// Relative perceived brightness, 0.0 (black) to 1.0 (white).
    pub fn luminance(self) -> f32 {
        (0.2126 * f32::from(self.r) + 0.7152 * f32::from(self.g) + 0.0722 * f32::from(self.b))
            / 255.0
    }

    /// Formats as `#RRGGBB` when opaque and `#RRGGBBAA` otherwise.
    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }
}

/// The theme on screen (`theme` in `look.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeName {
    /// Light appearance.
    Light,
    /// Dark appearance.
    Dark,
    /// Pure black, opaque theme without materials.
    Black,
}

impl ThemeName {
    /// Lowercase name used by the look file.
    pub fn code(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Black => "black",
        }
    }

    /// Parses a theme name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }

    /// Whether light text is expected on this theme.
    pub fn is_dark(self) -> bool {
        !matches!(self, Self::Light)
    }

    /// Whether this is the opaque Black theme.
    pub fn is_black(self) -> bool {
        matches!(self, Self::Black)
    }
}

/// The user's theme choice (`theme_setting` in `look.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookThemeChoice {
    /// Follow Windows light/dark.
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
    /// Black.
    Black,
}

impl LookThemeChoice {
    /// Parses a `theme_setting` value.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }

    /// Resolves a concrete theme; `system_dark` is Windows' light/dark state.
    pub fn resolve(self, system_dark: bool) -> ThemeName {
        match self {
            Self::System => {
                if system_dark {
                    ThemeName::Dark
                } else {
                    ThemeName::Light
                }
            }
            Self::Light => ThemeName::Light,
            Self::Dark => ThemeName::Dark,
            Self::Black => ThemeName::Black,
        }
    }
}

/// The window material named by `look.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialName {
    /// Plain opaque window ground.
    Solid,
    /// Windows 11 Mica.
    Mica,
    /// Windows 11 Mica Alt (tabbed backdrop).
    MicaAlt,
    /// Windows 11 Acrylic.
    Acrylic,
    /// RustyFiles' HyperGlass (through `rf-glass`).
    Glass,
}

impl MaterialName {
    /// Lowercase name used by the look file.
    pub fn code(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Mica => "mica",
            Self::MicaAlt => "mica_alt",
            Self::Acrylic => "acrylic",
            Self::Glass => "glass",
        }
    }

    /// Parses a material name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "solid" => Some(Self::Solid),
            "mica" => Some(Self::Mica),
            "mica_alt" => Some(Self::MicaAlt),
            "acrylic" => Some(Self::Acrylic),
            "glass" => Some(Self::Glass),
            _ => None,
        }
    }
}

/// HyperGlass' five values, each 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassValues {
    /// Blur amount.
    pub frost: f32,
    /// Theme tint over the picture.
    pub tint: f32,
    /// Edge refraction.
    pub refraction: f32,
    /// Saturation boost.
    pub saturation: f32,
    /// Strength of the application's own surface wash.
    pub surface: f32,
}

impl Default for GlassValues {
    fn default() -> Self {
        Self {
            frost: 52.0,
            tint: 50.0,
            refraction: 67.0,
            saturation: 62.0,
            surface: 50.0,
        }
    }
}

impl GlassValues {
    /// Clamps every value to 0..=100; a non-finite value becomes its default.
    pub fn sanitized(self) -> Self {
        let default = Self::default();
        let clamp = |value: f32, fallback: f32| {
            if value.is_finite() {
                value.clamp(0.0, 100.0)
            } else {
                fallback
            }
        };
        Self {
            frost: clamp(self.frost, default.frost),
            tint: clamp(self.tint, default.tint),
            refraction: clamp(self.refraction, default.refraction),
            saturation: clamp(self.saturation, default.saturation),
            surface: clamp(self.surface, default.surface),
        }
    }

    /// The four values `rf-glass` renders with.
    pub fn look(self) -> Self {
        let value = self.sanitized();
        Self {
            surface: value.surface,
            ..value
        }
    }
}

/// The sixteen semantic colours of the `colors` object. Missing or invalid
/// entries stay `None` so the theme's own palette fills them in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LookColors {
    /// Window ground wash.
    pub window: Option<LookColor>,
    /// Sidebar fill.
    pub sidebar: Option<LookColor>,
    /// Content / editing surface wash.
    pub content: Option<LookColor>,
    /// Menus, dialogs, cards.
    pub card: Option<LookColor>,
    /// Primary text.
    pub text: Option<LookColor>,
    /// Secondary text.
    pub text_secondary: Option<LookColor>,
    /// Tertiary / muted text.
    pub text_tertiary: Option<LookColor>,
    /// Borders.
    pub border: Option<LookColor>,
    /// Menu and content dividers.
    pub divider: Option<LookColor>,
    /// Accent colour.
    pub accent: Option<LookColor>,
    /// Text on the accent.
    pub accent_text: Option<LookColor>,
    /// Neutral hover fill.
    pub hover: Option<LookColor>,
    /// Pressed / selected neutral fill.
    pub pressed: Option<LookColor>,
    /// Text selection highlight.
    pub selection: Option<LookColor>,
    /// Error / destructive colour.
    pub danger: Option<LookColor>,
}

impl LookColors {
    /// The raw colours in a fixed semantic order, for tests and validation.
    pub fn all(&self) -> [Option<LookColor>; 15] {
        [
            self.window,
            self.sidebar,
            self.content,
            self.card,
            self.text,
            self.text_secondary,
            self.text_tertiary,
            self.border,
            self.divider,
            self.accent,
            self.accent_text,
            self.hover,
            self.pressed,
            self.selection,
            self.danger,
        ]
    }
}

/// A parsed `look.json` of version 1.
#[derive(Clone, Debug, PartialEq)]
pub struct LookFile {
    /// File layout version (always 1 for accepted files).
    pub version: u32,
    /// Theme actually on screen.
    pub theme: Option<ThemeName>,
    /// Theme the user chose (`system`, `light`, `dark`, `black`).
    pub theme_setting: Option<LookThemeChoice>,
    /// Interface language code, never `system` in a file written by RustyFiles.
    /// Stored ASCII-lowercased (any of the 49 `i18n::Language` codes);
    /// unsupported codes resolve to English.
    pub language: Option<String>,
    /// Resolved accent colour.
    pub accent: Option<LookColor>,
    /// Interface font family.
    pub font: Option<String>,
    /// Text size percentage (75 to 125; RustyFiles offers 87, 93, 100, 112, 125).
    pub text_percent: Option<u16>,
    /// Window material.
    pub material: Option<MaterialName>,
    /// HyperGlass values; present only with `material: "glass"`.
    pub glass: Option<GlassValues>,
    /// Semantic palette entries.
    pub colors: LookColors,
}

impl Default for LookFile {
    fn default() -> Self {
        Self {
            version: LOOK_VERSION,
            theme: None,
            theme_setting: None,
            language: None,
            accent: None,
            font: None,
            text_percent: None,
            material: None,
            glass: None,
            colors: LookColors::default(),
        }
    }
}

/// Why a look file was not accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookError {
    /// Not valid JSON.
    Json(String),
    /// Root value is not an object.
    NotObject,
    /// `version` is not an integer.
    InvalidVersion,
    /// A newer or unknown layout version.
    UnsupportedVersion(u64),
}

impl std::fmt::Display for LookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(message) => write!(f, "not valid JSON: {message}"),
            Self::NotObject => write!(f, "the root value is not an object"),
            Self::InvalidVersion => write!(f, "version is not an integer"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported look.json version {version}")
            }
        }
    }
}

impl std::error::Error for LookError {}

fn object_color(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<LookColor> {
    object
        .get(key)
        .and_then(|value| value.as_str())
        .and_then(LookColor::parse)
}

fn parse_percent(value: &serde_json::Value) -> Option<f32> {
    let number = value.as_f64()?;
    if number.is_finite() {
        Some(number.clamp(0.0, 100.0) as f32)
    } else {
        None
    }
}

fn parse_glass(value: &serde_json::Value) -> Option<GlassValues> {
    let object = value.as_object()?;
    let defaults = GlassValues::default();
    let number =
        |key: &str, fallback: f32| object.get(key).and_then(parse_percent).unwrap_or(fallback);
    Some(GlassValues {
        frost: number("frost", defaults.frost),
        tint: number("tint", defaults.tint),
        refraction: number("refraction", defaults.refraction),
        saturation: number("saturation", defaults.saturation),
        surface: number("surface", defaults.surface),
    })
}

/// Parses `look.json` bytes. Unknown fields and invalid individual values are
/// ignored; only a malformed document, wrong root type, bad version field or
/// unsupported layout version rejects the file.
pub fn parse(bytes: &[u8]) -> Result<LookFile, LookError> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|error| LookError::Json(error.to_string()))?;
    let object = value.as_object().ok_or(LookError::NotObject)?;

    let version = match object.get("version") {
        Some(value) => {
            let Some(number) = value.as_u64() else {
                return Err(LookError::InvalidVersion);
            };
            if number != u64::from(LOOK_VERSION) {
                return Err(LookError::UnsupportedVersion(number));
            }
            LOOK_VERSION
        }
        None => LOOK_VERSION,
    };

    let theme = object
        .get("theme")
        .and_then(|v| v.as_str())
        .and_then(ThemeName::parse);
    let theme_setting = object
        .get("theme_setting")
        .and_then(|v| v.as_str())
        .and_then(LookThemeChoice::parse);
    let language = object
        .get("language")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|code| !code.is_empty() && !code.chars().any(char::is_control))
        .map(str::to_ascii_lowercase);
    let accent = object
        .get("accent")
        .and_then(|v| v.as_str())
        .and_then(LookColor::parse);
    let font = object
        .get("font")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.chars().any(char::is_control))
        .map(str::to_owned);
    let text_percent = object
        .get("text_percent")
        .and_then(|v| v.as_f64())
        .filter(|n| n.is_finite())
        .map(|n| n.round().clamp(75.0, 125.0) as u16);
    let material = object
        .get("material")
        .and_then(|v| v.as_str())
        .and_then(MaterialName::parse);
    let glass = object.get("glass").and_then(parse_glass);

    let colors = object
        .get("colors")
        .and_then(|v| v.as_object())
        .map(|c| LookColors {
            window: object_color(c, "window"),
            sidebar: object_color(c, "sidebar"),
            content: object_color(c, "content"),
            card: object_color(c, "card"),
            text: object_color(c, "text"),
            text_secondary: object_color(c, "text_secondary"),
            text_tertiary: object_color(c, "text_tertiary"),
            border: object_color(c, "border"),
            divider: object_color(c, "divider"),
            accent: object_color(c, "accent"),
            accent_text: object_color(c, "accent_text"),
            hover: object_color(c, "hover"),
            pressed: object_color(c, "pressed"),
            selection: object_color(c, "selection"),
            danger: object_color(c, "danger"),
        })
        .unwrap_or_default();

    Ok(LookFile {
        version,
        theme,
        theme_setting,
        language,
        accent,
        font,
        text_percent,
        material,
        glass: glass.filter(|_| material == Some(MaterialName::Glass)),
        colors,
    })
}

/// Where `look.json` is: `RUSTYFILES_LOOK` when RustyFiles started the add-on,
/// otherwise two folders above the program's folder
/// (`<add-ons folder>\<id>\<version>\` -> `<add-ons folder>\look.json`).
pub fn resolve_path(env_look: Option<&OsStr>, exe_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(value) = env_look.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(value));
    }
    let exe_dir = exe_path?.parent()?;
    Some(exe_dir.parent()?.parent()?.join(LOOK_FILE_NAME))
}

/// Standalone copies can follow an installed RustyFiles too. Keep explicit
/// launch paths and the host's own layout (including portable copies) first.
pub(crate) fn startup_path(
    env_look: Option<&OsStr>,
    exe: Option<&Path>,
    local_app_data: Option<&OsStr>,
) -> Option<PathBuf> {
    let standard = resolve_path(env_look, exe);
    if env_look.is_some_and(|path| !path.is_empty())
        || exe
            .and_then(Path::parent)
            .and_then(Path::parent)
            .is_some_and(|dir| {
                dir.file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("rustypad"))
                    && dir.join("installed.json").is_file()
            })
    {
        return standard;
    }
    local_app_data
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("rustyfiles-addons").join(LOOK_FILE_NAME))
        .or(standard)
}

/// Result of one watcher poll.
#[derive(Clone, Debug, PartialEq)]
pub enum LookEvent {
    /// The file content changed and parsed into this look.
    Updated(LookFile),
}

/// Polling watcher for `look.json`.
///
/// RustyFiles replaces the file whole (write temp file, rename over), so the
/// watcher reads the path again instead of holding a handle to the old file.
/// It keeps the last valid look through deletion, temporary sharing errors,
/// empty or malformed content, and future versions.
#[derive(Clone, Debug, Default)]
pub struct LookWatcher {
    path: Option<PathBuf>,
    last_seen_bytes: Option<Vec<u8>>,
    last_good: Option<LookFile>,
}

impl LookWatcher {
    /// Creates a watcher for `path`.
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            last_seen_bytes: None,
            last_good: None,
        }
    }

    /// The watched path.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The last successfully parsed look.
    pub fn last_good(&self) -> Option<&LookFile> {
        self.last_good.as_ref()
    }

    /// Reads the file immediately; returns the look if the file is present and
    /// valid. Errors are deliberately silent and leave the watcher empty.
    pub fn load_initial(&mut self) -> Option<LookFile> {
        let path = self.path.as_ref()?;
        let bytes = std::fs::read(path).ok()?;
        self.last_seen_bytes = Some(bytes.clone());
        match parse(&bytes) {
            Ok(look) => {
                self.last_good = Some(look.clone());
                Some(look)
            }
            Err(_) => None,
        }
    }

    /// Re-reads the file and reports a valid look only when it changed.
    ///
    /// A missing, locked, empty, malformed, or future-version file is ignored
    /// and the last applied look stays in effect. The check compares the small
    /// file's bytes, so an atomic rename is always noticed even when the size
    /// and timestamp happen to match.
    pub fn poll(&mut self) -> Option<LookEvent> {
        let path = self.path.as_ref()?;
        let Ok(bytes) = std::fs::read(path) else {
            // Deleted or temporarily locked: keep the last applied look.
            return None;
        };
        if self.last_seen_bytes.as_deref() == Some(bytes.as_slice()) {
            return None;
        }
        self.last_seen_bytes = Some(bytes.clone());
        match parse(&bytes) {
            Ok(look) => {
                if self.last_good.as_ref() == Some(&look) {
                    None
                } else {
                    self.last_good = Some(look.clone());
                    Some(LookEvent::Updated(look))
                }
            }
            // Corrupt/empty text or an unknown layout: keep the previous look.
            Err(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustypad-look-test-{}-{label}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const FULL: &str = r##"{
        "version": 1,
        "theme": "dark",
        "theme_setting": "system",
        "language": "en",
        "accent": "#29F7FF",
        "font": "Segoe UI Variable Text",
        "text_percent": 112,
        "material": "glass",
        "glass": { "frost": 50, "tint": 40, "refraction": 54, "saturation": 63, "surface": 49 },
        "future_field": { "anything": [1, 2, 3] },
        "colors": {
            "window": "#20202066",
            "sidebar": "#00000000",
            "content": "#14141473",
            "card": "#2C2C2C",
            "text": "#FFFFFFF0",
            "text_secondary": "#FFFFFFB3",
            "text_tertiary": "#FFFFFF75",
            "border": "#FFFFFF14",
            "divider": "#FFFFFF12",
            "accent": "#29F7FF",
            "accent_text": "#000000E6",
            "hover": "#FFFFFF0F",
            "pressed": "#FFFFFF1A",
            "selection": "#FFFFFF16",
            "danger": "#FF99A4",
            "unknown_color": "#123456"
        }
    }"##;

    #[test]
    fn full_look_file_is_parsed_with_every_color_and_alpha() {
        let look = parse(FULL.as_bytes()).unwrap();
        assert_eq!(look.version, 1);
        assert_eq!(look.theme, Some(ThemeName::Dark));
        assert_eq!(look.theme_setting, Some(LookThemeChoice::System));
        assert_eq!(look.language.as_deref(), Some("en"));
        assert_eq!(look.accent, Some(LookColor::from_rgb(0x29F7FF)));
        assert_eq!(look.font.as_deref(), Some("Segoe UI Variable Text"));
        assert_eq!(look.text_percent, Some(112));
        assert_eq!(look.material, Some(MaterialName::Glass));
        assert_eq!(
            look.glass,
            Some(GlassValues {
                frost: 50.0,
                tint: 40.0,
                refraction: 54.0,
                saturation: 63.0,
                surface: 49.0
            })
        );
        let colors = look.colors;
        assert_eq!(
            colors.window,
            Some(LookColor {
                r: 0x20,
                g: 0x20,
                b: 0x20,
                a: 0x66
            })
        );
        assert_eq!(
            colors.content,
            Some(LookColor {
                r: 0x14,
                g: 0x14,
                b: 0x14,
                a: 0x73
            })
        );
        assert_eq!(
            colors.card,
            Some(LookColor {
                r: 0x2C,
                g: 0x2C,
                b: 0x2C,
                a: 0xFF
            })
        );
        assert_eq!(colors.sidebar.unwrap().a, 0);
        assert_eq!(colors.text.unwrap().a, 0xF0);
        assert_eq!(colors.danger, Some(LookColor::from_rgb(0xFF99A4)));
        assert_eq!(colors.all().iter().filter(|c| c.is_some()).count(), 15);
    }

    #[test]
    fn hex_colors_accept_six_or_eight_digits_only() {
        assert_eq!(
            LookColor::parse("#29f7ff"),
            Some(LookColor::from_rgb(0x29F7FF))
        );
        assert_eq!(
            LookColor::parse("#01020304"),
            Some(LookColor {
                r: 1,
                g: 2,
                b: 3,
                a: 4
            })
        );
        assert_eq!(LookColor::parse("29F7FF"), None);
        assert_eq!(LookColor::parse("#12345"), None);
        assert_eq!(LookColor::parse("#1234567"), None);
        assert_eq!(LookColor::parse("#GGGGGG"), None);
        assert_eq!(LookColor::parse(""), None);
        assert_eq!(LookColor::from_rgb(0x010203).to_hex(), "#010203");
        assert_eq!(
            LookColor {
                r: 1,
                g: 2,
                b: 3,
                a: 0x80
            }
            .to_hex(),
            "#01020380"
        );
    }

    #[test]
    fn alpha_composition_matches_source_over_opaque_ground() {
        let half_white = LookColor {
            r: 255,
            g: 255,
            b: 255,
            a: 128,
        };
        let black = LookColor::from_rgb(0x000000);
        let out = half_white.composite_over(black);
        assert_eq!(out.a, 255);
        assert!((127..=129).contains(&out.r));
        assert_eq!(
            LookColor::from_rgb(0x112233).composite_over(black).to_hex(),
            "#112233"
        );
        assert_eq!(half_white.with_alpha(0.0).a, 0);
        assert_eq!(half_white.with_alpha(2.0).a, 255);
        assert!((half_white.alpha() - 0.502).abs() < 0.01);
    }

    #[test]
    fn unknown_values_and_missing_optional_fields_fall_back() {
        let look = parse(
            br##"{
                "version": 1,
                "theme": "neon",
                "theme_setting": "automatic",
                "language": "   ",
                "accent": "not-a-color",
                "font": "Bad\tFont",
                "text_percent": 500,
                "material": "plasma",
                "glass": { "frost": 999, "tint": "x", "refraction": -5 },
                "colors": { "text": "#12345", "window": 7, "hover": "#01020380" }
            }"##,
        )
        .unwrap();
        assert_eq!(look.theme, None);
        assert_eq!(look.theme_setting, None);
        assert_eq!(look.language, None);
        assert_eq!(look.accent, None);
        assert_eq!(look.font, None);
        assert_eq!(
            look.text_percent,
            Some(125),
            "out-of-range text size is clamped"
        );
        assert_eq!(look.material, None);
        assert_eq!(look.glass, None, "glass only belongs to material glass");
        assert_eq!(look.colors.text, None);
        assert_eq!(look.colors.window, None);
        assert_eq!(
            look.colors.hover,
            Some(LookColor {
                r: 1,
                g: 2,
                b: 3,
                a: 0x80
            })
        );
        assert_eq!(look.colors.accent, None);
    }

    #[test]
    fn glass_values_clamp_and_default_independently() {
        let look = parse(
            br##"{"version":1,"material":"glass","glass":{"frost":999,"tint":"x","refraction":-5,"surface":0}}"##,
        )
        .unwrap();
        let g = look.glass.unwrap();
        assert_eq!(
            (g.frost, g.tint, g.refraction, g.saturation, g.surface),
            (100.0, 50.0, 0.0, 62.0, 0.0)
        );
        let look = parse(br##"{"version":1,"material":"glass","glass":null}"##).unwrap();
        assert_eq!(look.glass, None);
        assert_eq!(GlassValues::default().sanitized(), GlassValues::default());
    }

    #[test]
    fn malformed_empty_and_future_versions_are_rejected_without_panicking() {
        assert!(matches!(parse(b""), Err(LookError::Json(_))));
        assert!(matches!(parse(b"{ not json"), Err(LookError::Json(_))));
        assert!(matches!(parse(b"[]"), Err(LookError::NotObject)));
        assert!(matches!(
            parse(br#"{"version":"1"}"#),
            Err(LookError::InvalidVersion)
        ));
        assert_eq!(
            parse(br#"{"version":2,"theme":"dark"}"#),
            Err(LookError::UnsupportedVersion(2))
        );
        let minimal = parse(br#"{"version":1,"unknown":true}"#).unwrap();
        assert_eq!(minimal.theme, None);
        assert_eq!(minimal.colors, LookColors::default());
        // A missing version is read as the current layout.
        assert!(parse(br#"{"theme":"light"}"#).is_ok());
    }

    #[test]
    fn look_path_prefers_the_environment_and_otherwise_uses_two_folders_above() {
        let exe = Path::new(r"C:\Addons\rustypad\0.1.0\rustypad.exe");
        assert_eq!(
            resolve_path(None, Some(exe)),
            Some(PathBuf::from(r"C:\Addons\look.json"))
        );
        assert_eq!(
            resolve_path(Some(OsStr::new(r"D:\Custom\look.json")), Some(exe)),
            Some(PathBuf::from(r"D:\Custom\look.json"))
        );
        assert_eq!(
            resolve_path(Some(OsStr::new("")), Some(exe)),
            Some(PathBuf::from(r"C:\Addons\look.json"))
        );
        assert_eq!(resolve_path(None, None), None);
        assert_eq!(resolve_path(None, Some(Path::new("rustypad.exe"))), None);
    }

    #[test]
    fn standalone_follows_installed_look_without_crossing_profile_boundaries() {
        let dir = temp_dir("standalone");
        let exe = dir.join("rustypad").join("current").join("rustypad.exe");
        let profile = dir.join("profile");
        let local = Some(profile.as_os_str());
        assert_eq!(
            startup_path(None, Some(&exe), local),
            Some(profile.join("rustyfiles-addons").join("look.json"))
        );
        assert_eq!(
            startup_path(None, Some(&exe), None),
            Some(dir.join("look.json"))
        );
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(dir.join("rustypad").join("installed.json"), "{}").unwrap();
        assert_eq!(
            startup_path(None, Some(&exe), local),
            Some(dir.join("look.json"))
        );
        let custom = dir.join("custom.json");
        assert_eq!(
            startup_path(Some(custom.as_os_str()), Some(&exe), local),
            Some(custom)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn watcher_applies_replacements_and_keeps_last_good_through_failures() {
        let dir = temp_dir("watch");
        let path = dir.join("look.json");
        std::fs::write(&path, FULL).unwrap();

        let mut watcher = LookWatcher::new(Some(path.clone()));
        let first = watcher.load_initial().unwrap();
        assert_eq!(first.theme, Some(ThemeName::Dark));
        assert_eq!(watcher.poll(), None, "unchanged bytes do nothing");

        // Atomic replacement with a new accent.
        let replaced = FULL.replace("#29F7FF", "#FF8000");
        std::fs::write(dir.join("look.json.tmp"), &replaced).unwrap();
        std::fs::rename(dir.join("look.json.tmp"), &path).unwrap();
        let event = watcher.poll().unwrap();
        let LookEvent::Updated(second) = event;
        assert_eq!(second.accent, Some(LookColor::from_rgb(0xFF8000)));

        // Corrupt JSON keeps the last applied look.
        std::fs::write(&path, b"{ broken").unwrap();
        assert_eq!(watcher.poll(), None);
        assert_eq!(watcher.last_good(), Some(&second));

        // Empty file keeps it too.
        std::fs::write(&path, b"").unwrap();
        assert_eq!(watcher.poll(), None);
        assert_eq!(watcher.last_good(), Some(&second));

        // Deletion and re-creation with a new language.
        std::fs::remove_file(&path).unwrap();
        assert_eq!(watcher.poll(), None);
        assert_eq!(watcher.last_good(), Some(&second));
        std::fs::write(&path, replaced.replace("\"en\"", "\"ru\"")).unwrap();
        let LookEvent::Updated(third) = watcher.poll().unwrap();
        assert_eq!(third.language.as_deref(), Some("ru"));

        // A future layout is ignored; the previous look stays.
        std::fs::write(&path, br#"{"version":9,"theme":"light"}"#).unwrap();
        assert_eq!(watcher.poll(), None);
        assert_eq!(watcher.last_good(), Some(&third));

        // A missing file at startup yields no look rather than an error.
        let mut missing = LookWatcher::new(Some(dir.join("absent.json")));
        assert_eq!(missing.load_initial(), None);
        assert_eq!(missing.poll(), None);
        let mut none = LookWatcher::new(None);
        assert_eq!(none.load_initial(), None);
        assert_eq!(none.poll(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
