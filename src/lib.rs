//! rustypad - a lightweight, native plain-text editor and a community add-on
//! for the RustyFiles desktop ecosystem.
//!
//! The crate is split into small modules so that file safety, look resolution
//! and document behaviour can be tested without opening a window:
//!
//! - [`cli`] parses command-line arguments (including RustyFiles add-on flags).
//! - [`file_io`] reads and writes text files conservatively and atomically.
//! - [`document`] keeps document metadata and cursor helpers.
//! - [`find`] implements literal Unicode-aware find and replace planning.
//! - [`fonts`] resolves editor font families and sizes and the font picker rows.
//! - [`gutter`] computes the pure layout math for the line-number gutter.
//! - [`encodings`] detects, decodes and encodes UTF-8, UTF-16 and legacy Windows code pages.
//! - [`settings`] persists the few user preferences outside the add-on folder.
//! - [`look`] parses, resolves and watches RustyFiles' `look.json`.
//! - [`theme`] resolves appearance priority and maps palettes into GPUI.
//! - [`materials`] applies real Windows materials and HyperGlass (`rf-glass`).
//! - [`i18n`] holds every user-visible string for the 49 RustyFiles interface languages.
//! - [`recent`] keeps the recent-files list outside the add-on folder and builds menu rows.
//! - [`recovery`] keeps local snapshots of unsaved text against forced exits.
//! - [`session`] stores per-process open-file tab metadata (paths, cursor, scroll) for session restore.
//! - [`assets`] embeds the application icon and interface icons.
//! - [`workspace`] holds pure multi-tab open, close and navigation policy.
//! - [`app`] is the GPUI window, editor workflow, menus, dialogs, and rendering.

pub mod app;
pub mod assets;
#[cfg(windows)]
mod associations;
pub mod cli;
pub mod document;
pub mod encodings;
pub mod file_dialog;
pub mod file_io;
pub mod find;
pub mod fonts;
pub mod gutter;
pub mod i18n;
pub mod look;
pub mod materials;
pub mod recent;
pub mod recovery;
pub mod session;
pub mod settings;
pub mod theme;
pub mod workspace;

pub use app::run;
