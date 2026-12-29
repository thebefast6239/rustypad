//! Startup argument parsing.
//!
//! rustypad accepts any number of document paths. It also understands the
//! arguments RustyFiles passes to add-ons (`--theme <name>` and
//! `--lang <code>`) and ignores unknown flags quietly, as the RustyFiles
//! add-on contract requires.
//!
//! # Handling ambiguous arguments
//!
//! RustyFiles may pass more flags in later versions. An unknown long flag
//! written as `--name value` tentatively consumes the following non-flag word
//! so its value cannot be mistaken for a document path. An unknown short flag
//! or a flag written as `--name=value` consumes nothing. Use `--open <path>`
//! or a literal `--` before the path when the meaning is ambiguous.

use std::ffi::OsString;
use std::path::PathBuf;

/// Theme requested on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestedTheme {
    /// Follow the operating system.
    System,
    /// Use the light palette.
    Light,
    /// Use the dark palette.
    Dark,
    /// Use the opaque Black theme.
    Black,
}

impl RequestedTheme {
    /// Parses a `--theme` value (case-insensitive).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }
}

/// Options collected from the process arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupOptions {
    /// Document paths to open, in the order they were given. Duplicates are
    /// preserved here; the window opens each distinct file once.
    pub paths: Vec<PathBuf>,
    /// A theme requested on the command line. `None` means "no request".
    pub theme: Option<RequestedTheme>,
    /// The language code passed by RustyFiles or the user (`en`, `ru`,
    /// `system`, ...).
    pub lang: Option<String>,
}

/// Whether the arguments are exactly the single `--uninstall` flag.
///
/// Uninstall must run only for that exact invocation before any startup work;
/// an extra argument, a different flag or an empty list is not an uninstall.
pub fn is_uninstall_invocation<I>(args: I) -> bool
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    matches!(
        (args.next(), args.next()),
        (Some(arg), None) if arg == "--uninstall"
    )
}

fn is_flag(arg: &OsString) -> bool {
    let text = arg.to_string_lossy();
    text.starts_with('-') && text != "-"
}

/// Parses arguments that do not include the executable name.
///
/// - `--theme <system|light|dark|black>` (or `--theme=...`) sets the requested
///   theme. Unknown values are ignored.
/// - `--lang <code>` (or `--lang=...`) records the language code.
/// - `--open <path>` (or `--open=...`) appends a document path. It may be
///   repeated.
/// - Unknown flags are ignored quietly; a long `--flag value` consumes the
///   following non-flag word as the flag's value.
/// - Positional arguments are document paths, appended in order. A literal
///   `--` ends flag parsing, so all remaining arguments (including files whose
///   names start with `-`) are opened as paths.
/// - Empty arguments are skipped.
pub fn parse_startup_args<I>(args: I) -> StartupOptions
where
    I: IntoIterator<Item = OsString>,
{
    let mut options = StartupOptions::default();
    let mut args = args.into_iter().peekable();
    let mut flags_ended = false;

    while let Some(arg) = args.next() {
        if flags_ended {
            push_path(&mut options, arg);
            continue;
        }

        if arg == "--" {
            flags_ended = true;
            continue;
        }

        // Split `--flag=value` without allocating for the common flag case.
        let text = arg.to_string_lossy().into_owned();
        let (name, inline_value) = match text.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (text.as_str(), None),
        };

        match name {
            "--theme" => {
                if let Some(value) = option_value(inline_value, &mut args)
                    && let Some(theme) = RequestedTheme::parse(&value)
                {
                    options.theme = Some(theme);
                }
                continue;
            }
            "--lang" => {
                if let Some(value) = option_value(inline_value, &mut args) {
                    let code = value.trim();
                    if !code.is_empty() && !code.chars().any(char::is_control) {
                        options.lang = Some(code.to_string());
                    }
                }
                continue;
            }
            "--open" => {
                if let Some(value) = option_value(inline_value, &mut args) {
                    let value = value.trim();
                    if !value.is_empty() {
                        options.paths.push(PathBuf::from(value));
                    }
                }
                continue;
            }
            _ => {}
        }

        if is_flag(&arg) {
            // Unknown flags are ignored quietly. A long flag written without
            // `=` tentatively consumes the following non-flag word so a future
            // RustyFiles flag such as `--font-scale 120` cannot be mistaken for
            // a document path.
            let long_without_value =
                text.starts_with("--") && !text.contains('=') && text.len() > 2;
            if long_without_value
                && let Some(next) = args.peek()
                && !is_flag(next)
            {
                args.next();
            }
            continue;
        }

        push_path(&mut options, arg);
    }

    options
}

/// Returns the value of a known option from `--name=value` or the next
/// argument. A flag-like next argument is not consumed as a value.
fn option_value<I>(inline: Option<String>, args: &mut std::iter::Peekable<I>) -> Option<String>
where
    I: Iterator<Item = OsString>,
{
    if let Some(value) = inline {
        return Some(value);
    }
    match args.peek() {
        Some(next) if !is_flag(next) => args
            .next()
            .map(|value| value.to_string_lossy().into_owned()),
        _ => None,
    }
}

fn push_path(options: &mut StartupOptions, arg: OsString) {
    if !arg.is_empty() {
        options.paths.push(PathBuf::from(arg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> StartupOptions {
        parse_startup_args(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_gives_an_untitled_start() {
        assert_eq!(parse(&[]), StartupOptions::default());
        assert!(parse(&[]).paths.is_empty());
    }

    #[test]
    fn a_plain_path_is_taken_as_the_document() {
        let options = parse(&["notes.txt"]);
        assert_eq!(options.paths, vec![PathBuf::from("notes.txt")]);
        assert_eq!(options.theme, None);
        assert_eq!(options.lang, None);
    }

    #[test]
    fn rustyfiles_theme_and_language_flags_are_understood() {
        let options = parse(&["--theme", "dark", "--lang", "ru-RU"]);
        assert!(options.paths.is_empty());
        assert_eq!(options.theme, Some(RequestedTheme::Dark));
        assert_eq!(options.lang.as_deref(), Some("ru-RU"));

        let options = parse(&[
            "--theme",
            "black",
            "--lang",
            "en",
            "C:\\My Notes\\Привет.txt",
        ]);
        assert_eq!(options.theme, Some(RequestedTheme::Black));
        assert_eq!(options.lang.as_deref(), Some("en"));
        assert_eq!(
            options.paths,
            vec![PathBuf::from("C:\\My Notes\\Привет.txt")]
        );
    }

    #[test]
    fn every_theme_name_is_recognised_case_insensitively() {
        for (text, expected) in [
            ("system", RequestedTheme::System),
            ("Light", RequestedTheme::Light),
            ("DARK", RequestedTheme::Dark),
            ("Black", RequestedTheme::Black),
        ] {
            assert_eq!(parse(&["--theme", text]).theme, Some(expected));
        }
        assert_eq!(parse(&["--theme=dark"]).theme, Some(RequestedTheme::Dark));
        assert_eq!(parse(&["--lang=system"]).lang.as_deref(), Some("system"));
    }

    #[test]
    fn unknown_flags_are_ignored_and_do_not_become_paths() {
        let options = parse(&[
            "--future-flag",
            "value",
            "--other=1",
            "--theme",
            "neon",
            "--lang",
            "ru",
            "real.txt",
        ]);
        assert_eq!(options.paths, vec![PathBuf::from("real.txt")]);
        assert_eq!(
            options.theme, None,
            "an unknown theme value must not override settings"
        );
        assert_eq!(options.lang.as_deref(), Some("ru"));
    }

    #[test]
    fn a_missing_value_never_eats_the_next_flag() {
        let options = parse(&["--theme", "--lang", "ru", "--open", "--", "notes.txt"]);
        assert_eq!(options.theme, None);
        assert_eq!(options.lang.as_deref(), Some("ru"));
        assert_eq!(options.paths, vec![PathBuf::from("notes.txt")]);

        let options = parse(&["--lang", "-x", "real.txt"]);
        assert_eq!(options.lang, None);
        assert_eq!(options.paths, vec![PathBuf::from("real.txt")]);

        let options = parse(&["--theme", "dark", "--theme", "neon"]);
        assert_eq!(
            options.theme,
            Some(RequestedTheme::Dark),
            "an invalid later value keeps the earlier valid one"
        );
    }

    #[test]
    fn a_double_dash_allows_a_file_name_that_starts_with_a_dash() {
        let options = parse(&["--theme", "dark", "--", "--notes.txt"]);
        assert_eq!(options.paths, vec![PathBuf::from("--notes.txt")]);
        assert_eq!(options.theme, Some(RequestedTheme::Dark));

        let options = parse(&["--", "-odd-name.txt", "second.txt"]);
        assert_eq!(
            options.paths,
            vec![PathBuf::from("-odd-name.txt"), PathBuf::from("second.txt")]
        );
    }

    #[test]
    fn double_dash_collects_every_remaining_argument_including_dashes() {
        let options = parse(&[
            "--theme",
            "light",
            "--",
            "-a.txt",
            "--not-a-flag",
            "C:\\My Notes\\b.txt",
            "",
        ]);
        assert_eq!(
            options.paths,
            vec![
                PathBuf::from("-a.txt"),
                PathBuf::from("--not-a-flag"),
                PathBuf::from("C:\\My Notes\\b.txt"),
            ]
        );
        assert_eq!(options.theme, Some(RequestedTheme::Light));
    }

    #[test]
    fn open_spelling_handles_spaces_unicode_and_relative_paths() {
        let options = parse(&["--theme", "light", "--open", r"B:\Мои файлы\заметки.txt"]);
        assert_eq!(
            options.paths,
            vec![PathBuf::from(r"B:\Мои файлы\заметки.txt")]
        );
        assert_eq!(options.theme, Some(RequestedTheme::Light));

        let options = parse(&["--open=relative notes.txt"]);
        assert_eq!(options.paths, vec![PathBuf::from("relative notes.txt")]);
    }

    #[test]
    fn multiple_positional_paths_are_kept_in_order() {
        let options = parse(&["first.txt", "second.txt", "third.txt"]);
        assert_eq!(
            options.paths,
            vec![
                PathBuf::from("first.txt"),
                PathBuf::from("second.txt"),
                PathBuf::from("third.txt"),
            ]
        );
    }

    #[test]
    fn repeated_open_flags_append_paths() {
        let options = parse(&[
            "--open",
            "first.txt",
            "--open=second notes.txt",
            "--open",
            r"C:\Мои файлы\третий.txt",
        ]);
        assert_eq!(
            options.paths,
            vec![
                PathBuf::from("first.txt"),
                PathBuf::from("second notes.txt"),
                PathBuf::from(r"C:\Мои файлы\третий.txt"),
            ]
        );
    }

    #[test]
    fn positional_and_open_flags_mix_in_argument_order() {
        let options = parse(&[
            "first.txt",
            "--open",
            "second.txt",
            "--theme",
            "dark",
            "third.txt",
            "--open=fourth.txt",
        ]);
        assert_eq!(
            options.paths,
            vec![
                PathBuf::from("first.txt"),
                PathBuf::from("second.txt"),
                PathBuf::from("third.txt"),
                PathBuf::from("fourth.txt"),
            ]
        );
        assert_eq!(options.theme, Some(RequestedTheme::Dark));
    }

    #[test]
    fn unknown_flag_value_is_not_treated_as_a_path() {
        let options = parse(&["--future-flag", "value", "--open", "real.txt"]);
        assert_eq!(options.paths, vec![PathBuf::from("real.txt")]);

        let options = parse(&["--font-scale", "120", "a.txt", "--other", "x", "b.txt"]);
        assert_eq!(
            options.paths,
            vec![PathBuf::from("a.txt"), PathBuf::from("b.txt")]
        );
    }

    #[test]
    fn duplicate_paths_are_preserved() {
        let options = parse(&["same.txt", "--open", "same.txt", "same.txt"]);
        assert_eq!(
            options.paths,
            vec![
                PathBuf::from("same.txt"),
                PathBuf::from("same.txt"),
                PathBuf::from("same.txt"),
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn positional_and_double_dash_arguments_preserve_non_unicode_os_strings() {
        use std::os::windows::ffi::OsStringExt;

        let raw = OsString::from_wide(&[0x0061, 0xD800, 0x0062]);
        let expected = PathBuf::from(raw.clone());

        let options = parse_startup_args(vec![raw.clone()]);
        assert_eq!(options.paths, vec![expected.clone()]);

        let options = parse_startup_args(vec![OsString::from("--"), raw]);
        assert_eq!(options.paths, vec![expected]);
    }

    #[test]
    fn flags_missing_a_value_are_ignored() {
        assert_eq!(parse(&["--theme"]), StartupOptions::default());
        assert_eq!(parse(&["--lang"]), StartupOptions::default());
        assert_eq!(parse(&["--open"]), StartupOptions::default());
        assert_eq!(parse(&["--theme="]), StartupOptions::default());
        assert_eq!(parse(&["--open="]), StartupOptions::default());
        assert_eq!(parse(&["--open", "   "]), StartupOptions::default());
        assert_eq!(parse(&[""]), StartupOptions::default());
        assert_eq!(parse(&["", "", "--open", ""]), StartupOptions::default());
    }

    #[test]
    fn a_single_dash_is_treated_as_a_file_name_not_a_flag() {
        let options = parse(&["-"]);
        assert_eq!(options.paths, vec![PathBuf::from("-")]);
        let options = parse(&["--", "-"]);
        assert_eq!(options.paths, vec![PathBuf::from("-")]);
    }

    #[test]
    fn uninstall_is_recognised_only_as_the_exact_single_argument() {
        let check = |args: &[&str]| is_uninstall_invocation(args.iter().map(OsString::from));
        assert!(check(&["--uninstall"]));
        assert!(!check(&["--uninstall", "notes.txt"]));
        assert!(!check(&["notes.txt", "--uninstall"]));
        assert!(!check(&["--uninstall", "--open", "a.txt"]));
        assert!(!check(&["--open"]));
        assert!(!check(&["--uninstall=true"]));
        assert!(!check(&[]));
        assert!(!check(&["--UNINSTALL"]));
    }
}
