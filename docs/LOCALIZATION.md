# Localization

The 0.1.2 development line localizes the interface into all 49 RustyFiles interface languages; 0.1.1
shipped English and Russian only. Document contents are never translated: only chrome, dialogs, notices,
status labels and error messages pass through `src/i18n.rs`.

## Supported languages

All 49 RustyFiles languages: English (`en`), Turkish (`tr`), and the 47 RustyFiles locale codes
(canonical codes with native names):

`en` English · `tr` Türkçe · `af` Afrikaans · `ar` العربية (RTL) · `be-BY` Беларуская · `bg` Български ·
`ca` Català · `cs-CZ` Čeština · `da` Dansk · `de-DE` Deutsch · `el` Ελληνικά · `en-GB` English (United
Kingdom) · `es-419` Español (Latinoamérica) · `es-ES` Español (España) · `fa-IR` فارسی (RTL) · `fi-FI`
Suomi · `fil-PH` Filipino · `fr-FR` Français · `he-IL` עברית (RTL) · `hi-IN` हिन्दी · `hr-HR` Hrvatski ·
`hu-HU` Magyar · `hy-AM` Հայերեն · `id-ID` Bahasa Indonesia · `it-IT` Italiano · `ja-JP` 日本語 · `ka`
ქართული · `km-KH` ខ្មែរ · `ko-KR` 한국어 · `lt-LT` Lietuvių · `lv-LV` Latviešu · `ms-MY` Bahasa Melayu ·
`nb-NO` Norsk bokmål · `nl-NL` Nederlands · `pl-PL` Polski · `pt-BR` Português (Brasil) · `pt-PT`
Português (Portugal) · `ro-RO` Română · `ru-RU` Русский · `sk-SK` Slovenčina · `sq-AL` Shqip · `sr-Cyrl`
Српски · `sv-SE` Svenska · `ta` தமிழ் · `th-TH` ไทย · `uk-UA` Українська · `vi` Tiếng Việt · `zh-Hans`
简体中文 · `zh-Hant` 繁體中文.

The 47 locale translations are **AI-assisted (machine-translated)** from rustypad's own English catalog
with a shared safety glossary, automated completeness/placeholder validation and sampling review. They
are **not** reviewed by native speakers; reports of awkward wording, ambiguities or typos are welcome.
English is the fallback for a missing, empty or unreadable key.

## How the language is chosen

Precedence: `look.json` `language` → `--lang <code|system>` → Windows UI language (or
`LC_ALL`/`LC_MESSAGES`/`LANG` off Windows) → English. RustyFiles writes a resolved code (`en`, `tr` or a
locale code, never `system`) and passes its preference as `--lang`, which may still be `system`. The
contract in RustyFiles `docs/addons/look.md`: "Follow it when supported, otherwise use English. The launch
argument can still say `system`."

- `look.json` `language` wins over `--lang` when supported. An empty or whitespace-only `language` value is
  ignored when `look.json` is parsed, so it falls through to `--lang` and then the system language. An
  unsupported non-empty `language` code resolves to English and does not fall back to `--lang`. A local
  theme override changes only theme, colours and material; typography and language still follow `look.json`
  when present (else `--lang`/system).
- An absent, empty or whitespace-only `--lang` value and `--lang system` follow the system language below;
  an unsupported non-empty `--lang` code resolves to English.
- System language on Windows: `GetUserDefaultUILanguage` → `LCIDToLocaleName`, mapped with RustyFiles'
  `rf-i18n` rules (`match_tag`):
  - primary `tr` → `tr`; primary `en` except exact `en-GB` → `en`; primary `ar`, `he`, `iw` or `fa` →
    English (system RTL tags stay English);
  - then an exact locale code (case-insensitive; exact `en-GB` resolves here);
  - then specials: `zh` with `-tw`/`-hk`/`-mo`/`-hant` → `zh-Hant`, else `zh-Hans`; `sr` → `sr-Cyrl`;
    `no`/`nb`/`nn` → `nb-NO`; `es-ES` → `es-ES`, other `es` → `es-419`; `pt-BR` → `pt-BR`, other `pt` →
    `pt-PT`; then the first locale with the same primary subtag, else `en`.
- Recognized explicit codes are only `en`, `tr`, the 47 locale codes above, and the legacy aliases
  `en-US` → `en`, `tr-TR` → `tr`, `ru` → `ru-RU`. `look.json` codes are trimmed, control-character checked
  and lowercased when parsed; `--lang` values are trimmed and ignored when empty or containing control
  characters. Matching is ASCII case-insensitive and accepts `_` for `-`. Any other non-empty code
  resolves to English.
- Off Windows, the system language reads `LC_ALL`, `LC_MESSAGES`, then `LANG` (each value stripped at `.`
  and `@`, with `_` converted to `-`). `C` and `POSIX` are skipped and the next variable is tried; this
  simple first-usable-variable rule is deliberate, and the Windows target is unaffected.

## Live switching

`look.json` is polled every 500 ms; a language change applies live without restarting or recreating the
editor. Document text, cursor position and undo history are preserved. Placeholders, status-bar labels,
tab titles, dialogs and notices are derived from the current language at render time, so they switch
immediately. Native Open/Save As dialogs take their title and filter labels when opened; an open dialog
cannot change language mid-dialog (close and reopen it).

## Catalog architecture

- One flat JSON file per language in `src/locales/<code>.json` (UTF-8, no BOM, 2-space indent, one
  `"Key": "value"` per line): 230 keys — fixed strings plus templates with `{placeholder}` tokens.
  `en.json` is the source catalog.
- Files are embedded at compile time with `include_str!` in `LOCALE_FILES` (`src/i18n.rs`), parsed lazily
  per language into a `Key::ALL`-ordered table; no new dependencies, build-script changes or files beside
  the executable. Missing, unregistered or broken data falls back to English and never panics.
- `Key` is generated by `define_keys!` from one list, so enum order, `Key::ALL`, names and JSON keys cannot
  drift. `fill`/`format_template` replaces placeholders in one pass; inserted values are never rescanned,
  unknown placeholders stay literal, and translations are never passed to `format!`.
- Placeholder rules: `{ident}` uses ASCII letters, digits and `_`, must match English's placeholder set per
  key, and names are never translated. Order may change for grammar. No stray braces. Only `\n` is allowed
  as a control character (no `\r` or tabs); bidi control characters (`U+061C`, `U+200E`, `U+200F`,
  `U+202A`–`U+202E`, `U+2066`–`U+2069`) are rejected, while ZWNJ (`U+200C`) stays allowed for Persian.
  Keep `\n\n` paragraph breaks.
- Special keys: `DecimalSeparator` is one non-alphanumeric character used by `format_megabytes` (`.`,
  `,`, `٫`); `Month01`..`Month12` are non-empty month names without placeholders; `SnapshotTime` uses
  `{month}`, `{day}`, `{year}`, `{hour}`, `{minute}` once each in a 24-hour arrangement; `EditorFontSample`
  keeps the English sample unchanged; `FormatFileSize` (`{number}`) and `LoadingProgress` (`{done}`,
  `{total}`) translate only the unit words; `EncodingNotRepresentableExample` (`{samples}`) follows
  `{label}`. Brand names (`rustypad`, `RustyFiles`, `Windows`), encoding names and filter patterns stay
  unchanged; the safety glossary keeps action terms consistent and preserves safety-message meaning.
  `ButtonDiscard` (the Recovered dialog's button that irreversibly deletes the recovery snapshot) uses
  the locale's `ButtonDelete` term wherever a literal discard translation could read as
  "Ignore"/"Cancel"/"Reject" (e.g. de `Löschen`, fr `Supprimer`, he `מחק`, ar `حذف`, uk `Видалити`,
  pl `Usuń`); the remaining locales keep a reviewed explicit discard/throw-away word (e.g. English
  `Discard`; the allowlist is pinned by the `discard_button_uses_explicit_destructive_wording` test),
  and never `ButtonCancel` or `ButtonNotNow`.
- Plurals use `One`/`Few`/`Other` (`ReplaceAll*`, `EncodingNotRepresentable*`, `SaveErrorUnrepresentable*`).
  English and most languages use `One` for exactly 1. Seven three-form languages (`ru-RU`, `uk-UA`,
  `be-BY`, `sr-Cyrl`, `hr-HR`, `lt-LT`, `lv-LV`) use the Slavic/Baltic rule: `One` for n%10 == 1 and
  n%100 != 11; `Few` for n%10 in 2–4 and n%100 not 12–14; else `Other`. Arabic uses `One` unless n%100 is
  3–10; French uses `One` below 2. `Few` keys use English's `Other` placeholder set; languages without a
  few form may set `Few` equal to `Other`.
- To fix a translation, edit the JSON and run `cargo test --locked i18n` (plus full `cargo test --locked`).
  Adding a language also needs a `Language` variant, code, native name, `Language::ALL` entry and
  `LOCALE_FILES` entry in `src/i18n.rs`, plus mapping tests.

## RTL and fonts

GPUI 0.3.0 shapes right-to-left glyph runs, so Arabic, Hebrew and Persian text reads correctly, but
rustypad does **not** mirror the layout: the crates.io GPUI build lacks the `set_layout_rtl` API in
RustyFiles' `rf-gpui` fork. Chrome and layout remain left-to-right; explicit `ar`, `he-IL` or `fa-IR`
renders RTL text inside LTR chrome, and mixed file paths may look unusual. System RTL language tags resolve
to English (host parity); `look.json` or `--lang` chooses RTL languages explicitly.

Text rendering relies on Windows DirectWrite and the Segoe UI Variable Text fallback chain for CJK, Arabic,
Indic, Khmer, Thai and other scripts. Per-script font stacks are not configured yet (GPUI exposes
`FontFallbacks`, unused as an escape hatch); report missing-glyph boxes if a script fails to render.

## Known limitations

- AI translations are not native-speaker certified; mistranslations or terminology inconsistencies may remain.
- At 125% text scaling, below-fold focus scrolling in the custom Editor Font dialog still needs polish.
- Longer translations (German, Russian, CJK) at 125% and the minimum window size are monitored by QA;
  report truncation or awkward wrapping.
- Native file dialogs keep the language they had when opened.
- Document text is never translated; encoding and brand names are kept as-is.

## Testing and provenance

Automated tests in `src/i18n.rs`: catalog completeness, placeholder parity and control/bidi-control
rejection (`registered_locale_files_are_complete_and_match_placeholders`), the bidi-control helper, key
catalog ordering, all 49 codes in order, `match_tag` mapping parity, non-Windows locale environment
parsing, English fallback for unregistered/broken tables and missing keys, single-pass template rendering,
plural selection, and exact English/Russian outputs. Representative-language GUI verification is performed
manually and reported in the release notes/owner report (there is no automated GUI language checklist
yet): long strings and 125% scaling (de-DE, fr-FR, es-419), RTL shaping (ar), CJK/Indic/Thai/Khmer fonts
(ja-JP, zh-Hans/zh-Hant, hi-IN, ta, th-TH, km-KH), menus, About, Find/Replace, Editor Font, encoding
chooser, conflict/recovery dialogs, native dialogs and live language switching.

The 47 translations were authored for rustypad by AI translation passes using rustypad's own English
catalog and safety glossary. No upstream RustyFiles locale tables were copied, so no extra third-party
translation attribution is needed; RustyFiles remains credited as the ecosystem host elsewhere in docs.
