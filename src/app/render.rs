//! Rendering for the main window: title bar, tabs, editor, status bar, menus
//! and dialogs.

use std::sync::atomic::Ordering;

use gpui::{
    AnyElement, BoxShadow, ClickEvent, Context, FontWeight, IntoElement, MouseButton,
    ParentElement, Pixels, Render, SharedString, Stateful, Styled, Window, WindowControlArea, div,
    font, prelude::*, px, relative, rgb, svg,
};
use gpui_component::input::Textarea;

use crate::encodings;
use crate::file_io::ConflictKind;
use crate::i18n::{self, Key};
use crate::theme::Palette;
use crate::workspace;

use super::{
    APP_NAME, BASE_EDITOR_SIZE, BASE_UI_SIZE, ButtonKind, CAPTION_BUTTON_WIDTH, DIALOG_CONTEXT,
    Dialog, Editor, EncodingMode, MenuKind, MenuRow, ROOT_CONTEXT, RecoveryDialogError,
    STATUSBAR_HEIGHT, TOPBAR_HEIGHT, Tab, TabId, TabLoad, error_file_label,
};

const TABBAR_HEIGHT: f32 = 34.0;
const TAB_LABEL_SIZE: f32 = 12.5;
const TAB_MIN_WIDTH: f32 = 104.0;
const TAB_MAX_WIDTH: f32 = 220.0;
const TAB_CHROME_WIDTH: f32 = 62.0;
const TAB_NEW_BUTTON_WIDTH: f32 = 32.0;
const TAB_OVERFLOW_BUTTON_WIDTH: f32 = 28.0;

struct TabStripLayout {
    widths: Vec<f32>,
    overflow: bool,
    tab_viewport: f32,
    start: usize,
    end: usize,
}

impl Editor {
    // ------------------------------------------------------------ tab strip layout

    fn tab_widths(&self, window: &Window, p: &Palette) -> Vec<f32> {
        let s = p.scale;
        let font_size = px(TAB_LABEL_SIZE * s);
        self.tabs
            .iter()
            .map(|tab| {
                let label = self.tab_display_name(tab);
                let label_width = measure_text(
                    window,
                    &label,
                    &self.fonts.ui,
                    font_size,
                    FontWeight::MEDIUM,
                );
                (label_width + TAB_CHROME_WIDTH * s).clamp(TAB_MIN_WIDTH * s, TAB_MAX_WIDTH * s)
            })
            .collect()
    }

    fn tab_strip_layout(&self, window: &Window, p: &Palette) -> TabStripLayout {
        let s = p.scale;
        let widths = self.tab_widths(window, p);
        let total: f32 = widths.iter().sum();
        let viewport_width = f32::from(window.viewport_size().width);
        let base_available = (viewport_width - TAB_NEW_BUTTON_WIDTH * s).max(0.0);
        let overflow = total > base_available + 0.5;
        let tab_viewport = if overflow {
            (base_available - 2.0 * TAB_OVERFLOW_BUTTON_WIDTH * s).max(0.0)
        } else {
            base_available
        };
        let (start, end) = if overflow && !widths.is_empty() {
            let clamped_start = self.tab_scroll_start.min(widths.len() - 1);
            let range = workspace::visible_tab_window(clamped_start, &widths, tab_viewport);
            (range.start, range.end)
        } else {
            (0, widths.len())
        };
        TabStripLayout {
            widths,
            overflow,
            tab_viewport,
            start,
            end,
        }
    }

    /// Adjusts the tab strip scroll window so the active tab is visible. Called
    /// whenever the active tab changes (switch, new, open, close, cycle).
    pub(super) fn ensure_active_tab_visible(&mut self, window: &Window) {
        let Some(active_index) = self.tab_index(self.active) else {
            return;
        };
        let p = self.palette();
        let layout = self.tab_strip_layout(window, &p);
        let start = if layout.overflow {
            workspace::scroll_start_to_show(
                active_index,
                &layout.widths,
                layout.tab_viewport,
                layout.start,
            )
        } else {
            0
        };
        self.tab_scroll_start = start;
    }

    fn scroll_tabs(&mut self, delta: i32, window: &Window, cx: &mut Context<Self>) {
        if !self.can_use_document_actions() {
            return;
        }
        let p = self.palette();
        let layout = self.tab_strip_layout(window, &p);
        if !layout.overflow {
            return;
        }
        let next = if delta < 0 {
            if layout.start == 0 {
                return;
            }
            layout.start - 1
        } else {
            if layout.end >= self.tabs.len() {
                return;
            }
            (layout.start + 1).min(self.tabs.len().saturating_sub(1))
        };
        if next != self.tab_scroll_start {
            self.tab_scroll_start = next;
            cx.notify();
        }
    }

    // ------------------------------------------------------------ title bar

    fn title_layout(&self, window: &Window, p: &Palette) -> TitleLayout {
        let s = p.scale;
        let font_size = px(BASE_UI_SIZE * s);
        let brand_text = measure_text(
            window,
            APP_NAME,
            &self.fonts.ui,
            font_size,
            FontWeight::SEMIBOLD,
        );
        let brand_width = (11.0 + 20.0 + 6.0) * s + brand_text + 8.0 * s;
        let mut menu_widths = [0.0f32; 4];
        let mut menu_lefts = [0.0f32; 4];
        let mut x = brand_width;
        for (index, kind) in MenuKind::ALL.iter().enumerate() {
            let text = measure_text(
                window,
                kind.label(self.language),
                &self.fonts.ui,
                font_size,
                FontWeight::MEDIUM,
            );
            let width = (text + 28.0 * s).max(46.0 * s);
            menu_widths[index] = width;
            menu_lefts[index] = x;
            x += width;
        }
        TitleLayout {
            brand_width,
            menu_widths,
            menu_lefts,
        }
    }

    fn render_titlebar(
        &self,
        window: &Window,
        p: Palette,
        layout: &TitleLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let brand = div()
            .id("brand")
            .w(px(layout.brand_width))
            .h_full()
            .pl(px(11.0 * s))
            .pr(px(8.0 * s))
            .flex()
            .items_center()
            .gap(px(6.0 * s))
            .flex_shrink_0()
            .child(
                svg()
                    .path("icons/file.svg")
                    .size(px(20.0 * s))
                    .flex_shrink_0()
                    .text_color(p.accent),
            )
            .child(
                div()
                    .text_size(px(BASE_UI_SIZE * s))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(APP_NAME),
            );

        let mut left = div().flex().items_center().h_full().child(brand);
        for (index, kind) in MenuKind::ALL.iter().enumerate() {
            let kind = *kind;
            let is_open = self.open_menu == Some(kind);
            let mut button = div()
                .id(("menu-button", index))
                .w(px(layout.menu_widths[index]))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(BASE_UI_SIZE * s))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_open { p.text } else { p.text_secondary })
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.toggle_menu(kind, window, cx);
                }))
                .child(kind.label(self.language));
            if is_open {
                button = button.bg(p.pressed);
            } else {
                button = button
                    .hover(move |style| style.bg(p.hover).text_color(p.text))
                    .active(move |style| style.bg(p.pressed));
            }
            left = left.child(button);
        }

        let title_text = self.active_display_name();
        let active_modified = self.active_tab().is_some_and(|tab| tab.modified);
        let drag = div()
            .id("title-drag")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(7.0 * s))
            .window_control_area(WindowControlArea::Drag)
            .when(active_modified, |style| {
                style.child(
                    div()
                        .size(px(7.0 * s))
                        .rounded_full()
                        .bg(p.accent)
                        .flex_shrink_0(),
                )
            })
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(BASE_UI_SIZE * s))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text)
                    .child(title_text),
            );

        let caption_button =
            |id: &'static str, area: WindowControlArea, icon: &'static str, is_close: bool| {
                let mut button = div()
                    .id(id)
                    .w(px(CAPTION_BUTTON_WIDTH * s))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .window_control_area(area)
                    .text_color(p.text);
                if is_close {
                    button = button
                        .group("caption-close")
                        .hover(move |style| style.bg(p.close_hover).text_color(p.close_text))
                        .active(move |style| style.bg(p.close_pressed).text_color(p.close_text));
                } else {
                    button = button
                        .hover(move |style| style.bg(p.hover))
                        .active(move |style| style.bg(p.pressed));
                }
                let icon = svg().path(icon).size(px(12.0 * s)).text_color(p.text);
                let icon = if is_close {
                    icon.group_hover("caption-close", move |style| style.text_color(p.close_text))
                } else {
                    icon
                };
                button.child(icon)
            };

        let maximize_icon = if window.is_maximized() {
            "icons/win-restore.svg"
        } else {
            "icons/win-maximize.svg"
        };

        let captions = div()
            .flex()
            .items_center()
            .h_full()
            .flex_shrink_0()
            .child(caption_button(
                "caption-minimize",
                WindowControlArea::Min,
                "icons/win-minimize.svg",
                false,
            ))
            .child(caption_button(
                "caption-maximize",
                WindowControlArea::Max,
                maximize_icon,
                false,
            ))
            .child(caption_button(
                "caption-close",
                WindowControlArea::Close,
                "icons/win-close.svg",
                true,
            ));

        div()
            .id("titlebar")
            .w_full()
            .h(px(TOPBAR_HEIGHT * s))
            .flex()
            .items_center()
            .flex_shrink_0()
            .bg(p.window_bg())
            .border_b_1()
            .border_color(p.border)
            .child(left)
            .child(drag)
            .child(captions)
            .into_any_element()
    }

    // ------------------------------------------------------------ tab strip

    fn tab_scroll_button(
        id: &'static str,
        icon: &'static str,
        enabled: bool,
        delta: i32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let color = if enabled {
            p.text_secondary
        } else {
            p.text_tertiary
        };
        let mut button = div()
            .id(id)
            .w(px(TAB_OVERFLOW_BUTTON_WIDTH * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(svg().path(icon).size(px(12.0 * s)).text_color(color));
        if enabled {
            button = button
                .cursor_pointer()
                .hover(move |style| style.bg(p.hover))
                .active(move |style| style.bg(p.pressed))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.scroll_tabs(delta, window, cx);
                    }),
                );
        }
        button.into_any_element()
    }

    fn render_tab(
        id: TabId,
        active: bool,
        modified: bool,
        label: String,
        width: f32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let mut tab = div()
            .id(("tab", id.0))
            .group("tab")
            .relative()
            .w(px(width))
            .h_full()
            .flex()
            .items_center()
            .flex_shrink_0()
            .pl(px(12.0 * s))
            .pr(px(4.0 * s))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.tab_clicked(id, window, cx);
                }),
            );

        if active {
            tab = tab.bg(p.content_bg()).child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(2.0 * s))
                    .bg(p.accent),
            );
        } else {
            tab = tab
                .hover(move |style| style.bg(p.hover))
                .active(move |style| style.bg(p.pressed));
        }

        let mut label_el = div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(px(TAB_LABEL_SIZE * s))
            .child(label);
        if active {
            label_el = label_el.text_color(p.text).font_weight(FontWeight::MEDIUM);
        } else {
            label_el = label_el
                .text_color(p.text_secondary)
                .group_hover("tab", move |style| style.text_color(p.text));
        }

        let dot = div()
            .w(px(8.0 * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .mr(px(6.0 * s))
            .when(modified, |style| {
                style.child(div().size(px(6.0 * s)).rounded_full().bg(p.accent))
            });

        let close_icon_color = if active {
            p.text_secondary
        } else {
            p.text_tertiary
        };
        let close = div()
            .id(("tab-close", id.0))
            .group("tab-close")
            .w(px(28.0 * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .ml(px(4.0 * s))
            .cursor_pointer()
            .hover(move |style| style.bg(p.close_hover))
            .active(move |style| style.bg(p.close_pressed))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    if this.can_use_document_actions() {
                        this.close_tab(id, window, cx);
                    }
                }),
            )
            .child(
                svg()
                    .path("icons/win-close.svg")
                    .size(px(10.0 * s))
                    .text_color(close_icon_color)
                    .group_hover("tab-close", move |style| style.text_color(p.close_text)),
            );

        tab.child(dot)
            .child(label_el)
            .child(close)
            .into_any_element()
    }

    fn render_tab_strip(
        &mut self,
        window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let layout = self.tab_strip_layout(window, &p);
        if self.tab_scroll_start != layout.start {
            self.tab_scroll_start = layout.start;
        }

        let mut strip = div()
            .id("tab-strip")
            .w_full()
            .h(px(TABBAR_HEIGHT * s))
            .flex()
            .items_center()
            .flex_shrink_0()
            .bg(p.window_bg())
            .border_b_1()
            .border_color(p.border);

        if layout.overflow {
            strip = strip.child(Self::tab_scroll_button(
                "tabs-scroll-left",
                "icons/chevron-left.svg",
                layout.start > 0,
                -1,
                p,
                cx,
            ));
        }

        let mut tabs_row = div()
            .id("tab-viewport")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden();
        for index in layout.start..layout.end {
            let Some(tab) = self.tabs.get(index) else {
                continue;
            };
            let id = tab.id;
            let active = id == self.active;
            let modified = tab.modified;
            let label = self.tab_display_name(tab);
            let width = layout
                .widths
                .get(index)
                .copied()
                .unwrap_or(TAB_MIN_WIDTH * s);
            tabs_row = tabs_row.child(Self::render_tab(id, active, modified, label, width, p, cx));
        }
        strip = strip.child(tabs_row);

        if layout.overflow {
            strip = strip.child(Self::tab_scroll_button(
                "tabs-scroll-right",
                "icons/chevron-right.svg",
                layout.end < self.tabs.len(),
                1,
                p,
                cx,
            ));
        }

        let plus = div()
            .id("tabs-new-tab")
            .group("tab-new")
            .w(px(TAB_NEW_BUTTON_WIDTH * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .hover(move |style| style.bg(p.hover))
            .active(move |style| style.bg(p.pressed))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    if this.can_use_document_actions() {
                        this.new_document(window, cx);
                    }
                }),
            )
            .child(
                svg()
                    .path("icons/plus.svg")
                    .size(px(12.0 * s))
                    .text_color(p.text_secondary)
                    .group_hover("tab-new", move |style| style.text_color(p.text)),
            );
        strip = strip.child(plus);

        strip.into_any_element()
    }

    // ------------------------------------------------------------ status bar

    fn render_statusbar(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let active_tab = self.active_tab();
        let separator = || {
            div()
                .w(px(1.0))
                .h(px(12.0 * s))
                .bg(p.border)
                .flex_shrink_0()
        };

        // While a file is loading, show only its name, any workspace-wide
        // recovery cleanup warning, and the Opening… state; cursor, encoding
        // and line ending are unknown until it has loaded.
        if let Some(tab) = active_tab
            && let Some(load) = &tab.load
        {
            let mut bar = div()
                .id("statusbar")
                .w_full()
                .h(px(STATUSBAR_HEIGHT * s))
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(12.0 * s))
                .px(px(12.0 * s))
                .bg(p.window_bg())
                .border_t_1()
                .border_color(p.border)
                .text_size(px(11.5 * s))
                .text_color(p.text_secondary)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(error_file_label(&load.path)),
                );
            if self.recovery_cleanup_warning() {
                bar = bar
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_color(p.danger)
                            .child(i18n::text(l, Key::RecoveryCleanupFailed)),
                    )
                    .child(separator());
            }
            return bar
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_color(p.text_secondary)
                        .child(i18n::text(l, Key::StatusOpening)),
                )
                .into_any_element();
        }

        let path_label = active_tab.map_or_else(
            || i18n::text(l, Key::NewDocument).to_string(),
            |tab| {
                tab.document.path.as_ref().map_or_else(
                    || i18n::text(l, Key::NewDocument).to_string(),
                    |path| path.display().to_string(),
                )
            },
        );
        let modified = active_tab.is_some_and(|tab| tab.modified);
        let cursor_label = active_tab
            .map(|tab| {
                let position = tab.editor.read(cx).cursor_position();
                i18n::cursor_label(
                    l,
                    position.line as usize + 1,
                    position.character as usize + 1,
                )
            })
            .unwrap_or_default();
        let encoding_label = active_tab
            .map(|tab| tab.document.encoding.label())
            .unwrap_or_default();
        let line_ending_label = active_tab
            .map(|tab| tab.document.line_ending.label())
            .unwrap_or_default();
        let (state_label, state_color) = if modified {
            (i18n::text(l, Key::StateModified), p.accent)
        } else if active_tab.is_some_and(|tab| tab.document.path.is_some()) {
            (i18n::text(l, Key::StateSaved), p.text_secondary)
        } else {
            (i18n::text(l, Key::StateClean), p.text_secondary)
        };
        let recovery_label = if modified && active_tab.is_some_and(|tab| tab.recovery.write_failed)
        {
            Some(i18n::text(l, Key::RecoveryStatusFailed))
        } else if self.recovery_cleanup_warning() {
            Some(i18n::text(l, Key::RecoveryCleanupFailed))
        } else {
            None
        };
        // Visible notice when the long-line performance guard disabled word
        // wrap for this tab even though the global Word Wrap setting is on.
        let wrap_forced_off =
            active_tab.is_some_and(|tab| self.settings.word_wrap && tab.wrap_forced_off);

        let mut bar = div()
            .id("statusbar")
            .w_full()
            .h(px(STATUSBAR_HEIGHT * s))
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(12.0 * s))
            .px(px(12.0 * s))
            .bg(p.window_bg())
            .border_t_1()
            .border_color(p.border)
            .text_size(px(11.5 * s))
            .text_color(p.text_secondary)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(path_label),
            )
            .child(div().whitespace_nowrap().child(cursor_label))
            .child(separator())
            .child(
                div()
                    .id("status-encoding")
                    .h_full()
                    .px(px(6.0 * s))
                    .rounded(px(4.0 * s))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .text_color(p.text_secondary)
                    .hover(move |style| style.bg(p.hover).text_color(p.text))
                    .active(move |style| style.bg(p.pressed).text_color(p.text))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.status_encoding_clicked(window, cx);
                        }),
                    )
                    .child(encoding_label),
            )
            .child(separator())
            .child(div().whitespace_nowrap().child(line_ending_label))
            .child(separator());
        if let Some(label) = recovery_label {
            bar = bar
                .child(div().whitespace_nowrap().text_color(p.danger).child(label))
                .child(separator());
        }
        if wrap_forced_off {
            bar = bar
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_color(p.text_secondary)
                        .child(i18n::text(l, Key::StatusLongLineWrapOff)),
                )
                .child(separator());
        }
        bar.child(
            div()
                .whitespace_nowrap()
                .text_color(state_color)
                .when(modified, |style| style.font_weight(FontWeight::MEDIUM))
                .child(state_label),
        )
        .into_any_element()
    }

    /// Centered loading panel shown instead of the editor while a large file
    /// is read in the background: file name, localized title, progress bar and
    /// text (or the unknown-size reading label) and a Cancel button that turns
    /// into a disabled "Cancelling…" label until the worker stops.
    fn render_loading_panel(
        &self,
        tab: &Tab,
        load: &TabLoad,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let name = self.tab_display_name(tab);
        let done = load.progress.load(Ordering::Relaxed).min(load.total);
        let mut panel = div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0 * s))
            .px(px(24.0 * s))
            .child(
                div()
                    .max_w(relative(0.6))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(14.0 * s))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text)
                    .child(name.clone()),
            )
            .child(
                div()
                    .max_w(relative(0.8))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(12.5 * s))
                    .text_color(p.text_secondary)
                    .child(i18n::loading_title(l, &name)),
            );
        if load.total > 0 {
            let fraction = (done as f32 / load.total as f32).clamp(0.0, 1.0);
            panel = panel
                .child(
                    div()
                        .w(px(240.0 * s))
                        .h(px(4.0 * s))
                        .rounded_full()
                        .bg(p.divider)
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(px(240.0 * s * fraction))
                                .rounded_full()
                                .bg(p.accent),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5 * s))
                        .text_color(p.text_tertiary)
                        .child(i18n::loading_progress(l, done, load.total)),
                );
        } else {
            panel = panel.child(
                div()
                    .text_size(px(11.5 * s))
                    .text_color(p.text_tertiary)
                    .child(i18n::text(l, Key::LoadingReading)),
            );
        }
        let cancel = if load.cancelling {
            disabled_button("loading-cancel", i18n::text(l, Key::LoadingCancelling), p)
        } else {
            styled_button(
                "loading-cancel",
                i18n::text(l, Key::ButtonCancel),
                ButtonKind::Secondary,
                p,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.cancel_active_load(cx);
            }))
            .into_any_element()
        };
        panel.child(cancel).into_any_element()
    }

    fn render_editor(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let s = p.scale;
        let mut host = div()
            .id("editor-host")
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .overflow_hidden()
            .bg(p.content_bg());
        if let Some(tab) = self.active_tab() {
            if let Some(load) = &tab.load {
                host = host.child(self.render_loading_panel(tab, load, p, cx));
            } else {
                host = host.child(
                    Textarea::new(&tab.editor)
                        .appearance(false)
                        .bordered(false)
                        .size_full()
                        .font_family(self.fonts.mono.clone())
                        .text_size(px(BASE_EDITOR_SIZE * s))
                        .line_height(relative(1.55))
                        .px(px(8.0 * s))
                        .py(px(6.0 * s)),
                );
            }
        }
        host.into_any_element()
    }

    fn render_menu_overlay(
        &self,
        kind: MenuKind,
        p: Palette,
        layout: &TitleLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let dismiss = div()
            .id("menu-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx)),
            );

        let mut popup = div()
            .id("menu-popup")
            .absolute()
            .top(px((TOPBAR_HEIGHT - 2.0) * s))
            .left(px(layout.menu_lefts[kind.index()]))
            .w(px(260.0 * s))
            .occlude()
            .bg(p.card_bg())
            .border_1()
            .border_color(p.border)
            .rounded(px(8.0 * s))
            .shadow(vec![BoxShadow {
                color: gpui::rgba(0x00000059).into(),
                offset: gpui::point(px(0.0), px(4.0 * s)),
                blur_radius: px(16.0 * s),
                spread_radius: px(0.0),
                inset: false,
            }])
            .py(px(4.0 * s))
            .flex()
            .flex_col()
            .text_size(px(BASE_UI_SIZE * s))
            .text_color(p.text);

        for (index, row) in self.menu_rows(kind).into_iter().enumerate() {
            match row {
                MenuRow::Separator => {
                    popup = popup.child(
                        div()
                            .id(("menu-separator", index))
                            .mx(px(8.0 * s))
                            .my(px(4.0 * s))
                            .h(px(1.0))
                            .bg(p.divider),
                    );
                }
                MenuRow::Section(label) => {
                    popup = popup.child(
                        div()
                            .id(("menu-section", index))
                            .px(px(12.0 * s))
                            .pt(px(6.0 * s))
                            .pb(px(3.0 * s))
                            .text_size(px(10.5 * s))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_tertiary)
                            .child(label),
                    );
                }
                MenuRow::Item {
                    label,
                    shortcut,
                    action,
                    checkable,
                    checked,
                } => {
                    let mut item = div()
                        .id(("menu-item", index))
                        .h(px(30.0 * s))
                        .mx(px(4.0 * s))
                        .px(px(8.0 * s))
                        .rounded(px(5.0 * s))
                        .flex()
                        .items_center()
                        .gap(px(6.0 * s))
                        .cursor_pointer()
                        .hover(move |style| style.bg(p.hover))
                        .active(move |style| style.bg(p.pressed))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.activate_menu(action, window, cx);
                        }));
                    if checkable {
                        item = item.child(div().w(px(16.0 * s)).flex().justify_center().when(
                            checked,
                            |style| {
                                style.child(
                                    svg()
                                        .path("icons/check.svg")
                                        .size(px(13.0 * s))
                                        .text_color(p.accent),
                                )
                            },
                        ));
                    }
                    item = item.child(div().flex_1().whitespace_nowrap().child(label));
                    if let Some(shortcut) = shortcut {
                        item = item.child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(11.5 * s))
                                .text_color(p.text_tertiary)
                                .child(shortcut),
                        );
                    }
                    popup = popup.child(item);
                }
            }
        }

        div()
            .id("menu-overlay")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(dismiss)
            .child(popup)
            .into_any_element()
    }

    /// Renders the active modal dialog. Encoding dialogs have their own
    /// selectable-list layout; the remaining dialogs share the standard card.
    fn render_dialog(
        &self,
        dialog: Dialog,
        window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match &dialog {
            Dialog::AmbiguousEncoding { .. }
            | Dialog::EncodingChooser { .. }
            | Dialog::ConvertConfirm { .. }
            | Dialog::Unrepresentable { .. } => self.render_encoding_dialog(dialog, window, p, cx),
            _ => self.render_standard_dialog(dialog, p, cx),
        }
    }

    fn render_standard_dialog(
        &self,
        dialog: Dialog,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let btn = |id: &'static str, key: Key, kind: ButtonKind| {
            styled_button(id, i18n::text(l, key), kind, p)
        };
        let (title, message, error_note, buttons): (
            String,
            String,
            Option<&'static str>,
            AnyElement,
        ) = match dialog {
            Dialog::Unsaved { next } => {
                let tab = next.tab();
                let name = self
                    .tab(tab)
                    .map(|candidate| self.tab_display_name(candidate))
                    .unwrap_or_else(|| i18n::text(l, Key::Untitled).to_string());
                let recovery_failed = self
                    .tab(tab)
                    .is_some_and(|candidate| candidate.recovery.write_failed);
                let cancel = btn(
                    "dialog-unsaved-cancel",
                    Key::ButtonCancel,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.cancel_dialog(window, cx);
                }));
                let discard_next = next.clone();
                let discard = btn(
                    "dialog-unsaved-discard",
                    Key::ButtonDontSave,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.unsaved_discard(discard_next.clone(), window, cx);
                }));
                let save = btn("dialog-unsaved-save", Key::ButtonSave, ButtonKind::Primary)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.unsaved_save(next.clone(), window, cx);
                    }));
                (
                    i18n::unsaved_title(l, &name),
                    i18n::unsaved_message(l, recovery_failed),
                    None,
                    dialog_buttons(vec![
                        cancel.into_any_element(),
                        discard.into_any_element(),
                        save.into_any_element(),
                    ]),
                )
            }
            Dialog::Conflict {
                tab,
                path,
                kind,
                continuation,
                encoding_override,
            } => {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                );
                let cancel = btn(
                    "dialog-conflict-cancel",
                    Key::ButtonCancel,
                    ButtonKind::Primary,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.cancel_dialog(window, cx);
                }));
                let mut button_list: Vec<AnyElement> = vec![cancel.into_any_element()];

                if matches!(
                    kind,
                    ConflictKind::ModifiedExternally | ConflictKind::Retargeted
                ) {
                    let reload_path = path.clone();
                    let reload_continuation = continuation.clone();
                    let reload = btn(
                        "dialog-conflict-reload",
                        Key::ButtonReload,
                        ButtonKind::Secondary,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.conflict_reload(
                                tab,
                                reload_path.clone(),
                                reload_continuation.clone(),
                                window,
                                cx,
                            );
                        },
                    ));
                    button_list.push(reload.into_any_element());
                }

                let (title, message, overwrite_key) = match kind {
                    ConflictKind::ModifiedExternally => (
                        i18n::text(l, Key::ConflictModifiedTitle).to_string(),
                        i18n::conflict_modified_message(l, &name),
                        Some(Key::ButtonOverwriteAnyway),
                    ),
                    ConflictKind::DeletedExternally => (
                        i18n::text(l, Key::ConflictDeletedTitle).to_string(),
                        i18n::conflict_deleted_message(l, &name),
                        Some(Key::ButtonSaveAgain),
                    ),
                    ConflictKind::Appeared => (
                        i18n::text(l, Key::ConflictAppearedTitle).to_string(),
                        i18n::conflict_appeared_message(l, &name),
                        Some(Key::ButtonOverwrite),
                    ),
                    ConflictKind::Retargeted => (
                        i18n::text(l, Key::ConflictRetargetedTitle).to_string(),
                        i18n::conflict_retargeted_message(l, &name),
                        None,
                    ),
                };

                if let Some(overwrite_key) = overwrite_key {
                    let overwrite_path = path.clone();
                    let overwrite_continuation = continuation.clone();
                    let overwrite = btn(
                        "dialog-conflict-overwrite",
                        overwrite_key,
                        ButtonKind::Secondary,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.conflict_overwrite(
                                tab,
                                overwrite_path.clone(),
                                encoding_override,
                                overwrite_continuation.clone(),
                                window,
                                cx,
                            );
                        },
                    ));
                    button_list.push(overwrite.into_any_element());
                }
                (title, message, None, dialog_buttons(button_list))
            }
            // These variants are dispatched to render_encoding_dialog above.
            Dialog::AmbiguousEncoding { .. }
            | Dialog::EncodingChooser { .. }
            | Dialog::ConvertConfirm { .. }
            | Dialog::Unrepresentable { .. } => {
                return div().into_any_element();
            }
            Dialog::StartupOpenError { title, message } | Dialog::Message { title, message } => {
                let ok = btn("dialog-error-ok", Key::ButtonOk, ButtonKind::Primary).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_dialog(window, cx);
                    }),
                );
                (
                    title,
                    message,
                    None,
                    dialog_buttons(vec![ok.into_any_element()]),
                )
            }
            Dialog::Recovered { record } => {
                let not_now = btn(
                    "dialog-recovered-later",
                    Key::ButtonNotNow,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_dialog(window, cx);
                }));
                let record_for_discard = record.clone();
                let discard = btn(
                    "dialog-recovered-discard",
                    Key::ButtonDiscard,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.discard_recovered(record_for_discard.clone(), window, cx);
                }));
                let record_for_restore = record.clone();
                let restore = btn(
                    "dialog-recovered-restore",
                    Key::ButtonRestore,
                    ButtonKind::Primary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.restore_recovered(record_for_restore.clone(), window, cx);
                }));
                let error_note = self.recovery_offered_error.map(|error| match error {
                    RecoveryDialogError::RestoreFailed => i18n::text(l, Key::RecoveryRestoreFailed),
                    RecoveryDialogError::DiscardFailed => i18n::text(l, Key::RecoveryDiscardFailed),
                });
                (
                    i18n::text(l, Key::RecoveryTitle).to_string(),
                    i18n::recovery_message(l, record.original_path.as_deref()),
                    error_note,
                    dialog_buttons(vec![
                        not_now.into_any_element(),
                        discard.into_any_element(),
                        restore.into_any_element(),
                    ]),
                )
            }
            #[cfg(windows)]
            Dialog::TextDefaults => {
                let cancel = btn("defaults-cancel", Key::ButtonCancel, ButtonKind::Secondary)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_dialog(window, cx)
                    }));
                let remove = btn(
                    "defaults-remove",
                    Key::DefaultsRemove,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.change_text_defaults(true, window, cx)
                }));
                let setup = btn("defaults-setup", Key::DefaultsSetup, ButtonKind::Primary)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.change_text_defaults(false, window, cx)
                    }));
                (
                    i18n::text(l, Key::TextDefaults).to_owned(),
                    i18n::text(l, Key::DefaultsBody).to_owned(),
                    None,
                    dialog_buttons(vec![
                        cancel.into_any_element(),
                        remove.into_any_element(),
                        setup.into_any_element(),
                    ]),
                )
            }
            Dialog::About => {
                let close = btn("dialog-about-close", Key::ButtonClose, ButtonKind::Primary)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_dialog(window, cx);
                    }));
                (
                    format!("{APP_NAME} {}", env!("CARGO_PKG_VERSION")),
                    i18n::text(l, Key::AboutBody).to_string(),
                    None,
                    dialog_buttons(vec![close.into_any_element()]),
                )
            }
        };

        let is_about = matches!(self.dialog, Some(Dialog::About));
        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .occlude()
            .w(px((if is_about { 440.0 } else { 520.0 }) * s))
            .bg(p.card_bg())
            .border_1()
            .border_color(p.border)
            .rounded(px(12.0 * s))
            .shadow(vec![BoxShadow {
                color: gpui::rgba(0x00000080).into(),
                offset: gpui::point(px(0.0), px(8.0 * s)),
                blur_radius: px(28.0 * s),
                spread_radius: px(0.0),
                inset: false,
            }])
            .p(px(22.0 * s))
            .flex()
            .flex_col()
            .gap(px(12.0 * s))
            .text_color(p.text)
            .child(
                div()
                    .text_size(px(16.0 * s))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .when(is_about, |style| {
                style.child(
                    div()
                        .text_size(px(BASE_UI_SIZE * s))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.accent)
                        .child(i18n::text(l, Key::AboutSlogan)),
                )
            })
            .child(
                div()
                    .w_full()
                    .text_size(px(BASE_UI_SIZE * s))
                    .line_height(relative(1.5))
                    .text_color(p.text_secondary)
                    .child(message),
            );
        if let Some(note) = error_note {
            card = card.child(
                div()
                    .w_full()
                    .text_size(px(BASE_UI_SIZE * s))
                    .line_height(relative(1.5))
                    .text_color(p.danger)
                    .child(note),
            );
        }
        let card = card.child(div().h(px(2.0))).child(buttons);

        div()
            .id("dialog-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(p.backdrop)
            .flex()
            .items_center()
            .justify_center()
            .child(card)
            .into_any_element()
    }

    /// Modal dialogs that carry an encoding choice or an unrepresentable-text
    /// report: candidate previews, the encoding chooser and conversion
    /// confirmation. Uses the same card shell, scaled by the semantic palette.
    fn render_encoding_dialog(
        &self,
        dialog: Dialog,
        window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let (title, message, note, extra, buttons, width, scrollable): (
            String,
            String,
            Option<String>,
            Option<AnyElement>,
            AnyElement,
            f32,
            bool,
        ) = match dialog {
            Dialog::AmbiguousEncoding {
                path,
                candidates,
                selected,
            } => {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                );
                let mut list = div()
                    .id("ambiguous-candidate-list")
                    .flex()
                    .flex_col()
                    .gap(px(8.0 * s))
                    .min_h_0()
                    .overflow_y_scroll();
                for (index, candidate) in candidates.iter().enumerate() {
                    let is_selected = selected == Some(candidate.encoding);
                    let encoding = candidate.encoding;
                    let preview = encodings::preview_line(&candidate.preview);
                    let preview_text = if preview.is_empty() {
                        i18n::text(l, Key::EncodingPreviewEmpty).to_string()
                    } else {
                        preview
                    };
                    let mut block = div()
                        .id(("ambiguous-candidate", index))
                        .flex()
                        .flex_col()
                        .gap(px(4.0 * s))
                        .p(px(6.0 * s))
                        .rounded(px(6.0 * s))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.select_ambiguous_encoding(encoding, cx);
                        }));
                    if is_selected {
                        block = block.bg(p.hover);
                    } else {
                        block = block.hover(move |style| style.bg(p.hover));
                    }
                    let row = div()
                        .h(px(32.0 * s))
                        .flex()
                        .items_center()
                        .gap(px(8.0 * s))
                        .child(radio_indicator(is_selected, p))
                        .child(
                            div()
                                .text_size(px(12.5 * s))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(encoding.label()),
                        );
                    let preview_box = div()
                        .ml(px(26.0 * s))
                        .px(px(8.0 * s))
                        .py(px(4.0 * s))
                        .rounded(px(4.0 * s))
                        .bg(p.content_bg())
                        .border_1()
                        .border_color(p.border)
                        .text_size(px(11.5 * s))
                        .text_color(p.text_secondary)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(preview_text);
                    block = block.child(row).child(preview_box);
                    list = list.child(block);
                }
                let cancel = styled_button(
                    "dialog-ambiguous-cancel",
                    i18n::text(l, Key::ButtonCancel),
                    ButtonKind::Secondary,
                    p,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.cancel_ambiguous_encoding(window, cx);
                }));
                let open = if selected.is_some() {
                    styled_button(
                        "dialog-ambiguous-open",
                        i18n::text(l, Key::ButtonOpen),
                        ButtonKind::Primary,
                        p,
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.confirm_ambiguous_current(window, cx);
                    }))
                    .into_any_element()
                } else {
                    disabled_button("dialog-ambiguous-open", i18n::text(l, Key::ButtonOpen), p)
                };
                (
                    i18n::text(l, Key::EncodingAmbiguousTitle).to_string(),
                    i18n::encoding_ambiguous_message(l, &name),
                    None,
                    Some(list.into_any_element()),
                    dialog_buttons(vec![cancel.into_any_element(), open]),
                    560.0,
                    true,
                )
            }
            Dialog::EncodingChooser {
                tab,
                mode,
                selected,
            } => {
                let name = self
                    .tab(tab)
                    .map(|candidate| self.tab_display_name(candidate))
                    .unwrap_or_else(|| i18n::text(l, Key::Untitled).to_string());
                let current = self.tab(tab).map(|candidate| candidate.document.encoding);
                let choices = mode.choices();
                let mut list = div()
                    .id("encoding-choice-list")
                    .flex()
                    .flex_col()
                    .gap(px(2.0 * s))
                    .min_h_0()
                    .overflow_y_scroll();
                for (index, encoding) in choices.iter().copied().enumerate() {
                    let is_selected = encoding == selected;
                    let is_current = current == Some(encoding);
                    let mut row = div()
                        .id(("encoding-choice", index))
                        .h(px(32.0 * s))
                        .px(px(6.0 * s))
                        .rounded(px(5.0 * s))
                        .flex()
                        .items_center()
                        .gap(px(8.0 * s))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.select_chooser_encoding(encoding, cx);
                        }));
                    if is_selected {
                        row = row.bg(p.hover);
                    } else {
                        row = row.hover(move |style| style.bg(p.hover));
                    }
                    row = row
                        .child(radio_indicator(is_selected, p))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(12.5 * s))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(encoding.label()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(px(11.5 * s))
                                .text_color(p.text_tertiary)
                                .child(i18n::encoding_hint(l, encoding)),
                        );
                    if is_current {
                        row = row.child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(11.5 * s))
                                .text_color(p.text_secondary)
                                .child(i18n::text(l, Key::EncodingCurrent)),
                        );
                    }
                    list = list.child(row);
                }
                let prompt = match mode {
                    EncodingMode::Reopen => i18n::encoding_prompt_reopen(l, &name),
                    EncodingMode::Save => i18n::encoding_prompt_save(l, &name),
                };
                let note = match mode {
                    EncodingMode::Reopen => i18n::text(l, Key::EncodingReopenNote),
                    EncodingMode::Save => i18n::text(l, Key::EncodingSaveNote),
                };
                let cancel = styled_button(
                    "dialog-encoding-cancel",
                    i18n::text(l, Key::ButtonCancel),
                    ButtonKind::Secondary,
                    p,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_dialog(window, cx);
                }));
                let confirm_label = match mode {
                    EncodingMode::Reopen => i18n::text(l, Key::ButtonReopen),
                    EncodingMode::Save => i18n::text(l, Key::ButtonSave),
                };
                let confirm = styled_button(
                    "dialog-encoding-confirm",
                    confirm_label,
                    ButtonKind::Primary,
                    p,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.encoding_chooser_confirm(tab, mode, selected, window, cx);
                }));
                (
                    i18n::text(l, Key::EncodingTitle).to_string(),
                    prompt,
                    Some(note.to_string()),
                    Some(list.into_any_element()),
                    dialog_buttons(vec![cancel.into_any_element(), confirm.into_any_element()]),
                    460.0,
                    true,
                )
            }
            Dialog::ConvertConfirm {
                tab,
                target,
                from_chooser,
            } => {
                let (name, current, has_path) = self
                    .tab(tab)
                    .map(|candidate| {
                        (
                            self.tab_display_name(candidate),
                            candidate.document.encoding,
                            candidate.document.path.is_some(),
                        )
                    })
                    .unwrap_or_else(|| (i18n::text(l, Key::Untitled).to_string(), target, false));
                let cancel = styled_button(
                    "dialog-convert-cancel",
                    i18n::text(l, Key::ButtonCancel),
                    ButtonKind::Secondary,
                    p,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.convert_confirm_cancel(tab, target, from_chooser, window, cx);
                }));
                let save = styled_button(
                    "dialog-convert-save",
                    i18n::text(l, Key::ButtonSave),
                    ButtonKind::Primary,
                    p,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.convert_confirm_save(tab, target, window, cx);
                }));
                (
                    i18n::text(l, Key::ConvertConfirmTitle).to_string(),
                    i18n::convert_confirm_message(l, &name, current, target, has_path),
                    None,
                    None,
                    dialog_buttons(vec![cancel.into_any_element(), save.into_any_element()]),
                    520.0,
                    false,
                )
            }
            Dialog::Unrepresentable {
                tab,
                encoding,
                count,
                samples,
            } => {
                let save_utf8 = styled_button(
                    "dialog-unrepr-utf8",
                    i18n::text(l, Key::ItemSaveAsUtf8),
                    ButtonKind::Secondary,
                    p,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.unrepresentable_save_as_utf8(tab, window, cx);
                }));
                let ok = styled_button(
                    "dialog-unrepr-ok",
                    i18n::text(l, Key::ButtonOk),
                    ButtonKind::Primary,
                    p,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_dialog(window, cx);
                }));
                (
                    i18n::encoding_not_representable_title(l, encoding),
                    i18n::encoding_not_representable_message(l, encoding, count, &samples),
                    None,
                    None,
                    dialog_buttons(vec![save_utf8.into_any_element(), ok.into_any_element()]),
                    520.0,
                    false,
                )
            }
            _ => return div().into_any_element(),
        };

        let viewport_height = f32::from(window.viewport_size().height);
        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .occlude()
            .w(px(width * s))
            .when(scrollable, |style| {
                style
                    .max_h(px((viewport_height - 48.0 * s).max(180.0 * s)))
                    .overflow_hidden()
            })
            .bg(p.card_bg())
            .border_1()
            .border_color(p.border)
            .rounded(px(12.0 * s))
            .shadow(vec![BoxShadow {
                color: gpui::rgba(0x00000080).into(),
                offset: gpui::point(px(0.0), px(8.0 * s)),
                blur_radius: px(28.0 * s),
                spread_radius: px(0.0),
                inset: false,
            }])
            .p(px(22.0 * s))
            .flex()
            .flex_col()
            .gap(px(12.0 * s))
            .text_color(p.text)
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(16.0 * s))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .text_size(px(BASE_UI_SIZE * s))
                    .line_height(relative(1.5))
                    .text_color(p.text_secondary)
                    .child(message),
            );
        if let Some(note) = note {
            card = card.child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .text_size(px(11.5 * s))
                    .line_height(relative(1.4))
                    .text_color(p.text_tertiary)
                    .child(note),
            );
        }
        if let Some(extra) = extra {
            card = card.child(extra);
        }
        let card = card
            .child(div().flex_shrink_0().h(px(2.0 * s)))
            .child(buttons);

        div()
            .id("dialog-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(p.backdrop)
            .flex()
            .items_center()
            .justify_center()
            .child(card)
            .into_any_element()
    }
}

struct TitleLayout {
    brand_width: f32,
    menu_widths: [f32; 4],
    menu_lefts: [f32; 4],
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let layout = self.title_layout(window, &p);
        let s = p.scale;

        let root = div()
            .id("rustypad-root")
            .key_context(ROOT_CONTEXT)
            .track_focus(&self.root_focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .when(p.needs_ground(), |style| style.bg(p.ground))
            .text_color(p.text)
            .font_family(self.fonts.ui.clone())
            .text_size(px(13.0 * s))
            .on_action(cx.listener(Self::on_new_document))
            .on_action(cx.listener(Self::on_open_document))
            .on_action(cx.listener(Self::on_save_document))
            .on_action(cx.listener(Self::on_save_document_as))
            .on_action(cx.listener(Self::on_next_tab))
            .on_action(cx.listener(Self::on_previous_tab))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::dialog_confirm))
            .on_action(cx.listener(Self::dialog_cancel))
            .on_action(cx.listener(Self::on_dialog_up))
            .on_action(cx.listener(Self::on_dialog_down))
            .on_action(cx.listener(Self::on_dismiss_menu))
            .child(self.render_titlebar(window, p, &layout, cx))
            .child(self.render_tab_strip(window, p, cx))
            .child(self.render_editor(p, cx))
            .child(self.render_statusbar(p, cx));

        let root = if let Some(kind) = self.open_menu {
            root.child(self.render_menu_overlay(kind, p, &layout, cx))
        } else {
            root
        };

        if let Some(dialog) = self.dialog.clone() {
            root.child(self.render_dialog(dialog, window, p, cx))
        } else {
            root
        }
    }
}

fn measure_text(
    window: &Window,
    text: &str,
    family: &SharedString,
    size: Pixels,
    weight: FontWeight,
) -> f32 {
    let mut text_font = font(family.as_ref());
    text_font.weight = weight;
    let run = gpui::TextRun {
        len: text.len(),
        font: text_font,
        color: rgb(0x000000).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let layout = window.text_system().layout_line(text, size, &[run], None);
    f32::from(layout.width)
}

fn dialog_buttons(buttons: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .flex_shrink_0()
        .justify_end()
        .gap(px(8.0))
        .children(buttons)
        .into_any_element()
}

/// Radio indicator for selectable dialog rows: 16×s ring with an 8×s accent
/// dot when selected.
fn radio_indicator(selected: bool, p: Palette) -> AnyElement {
    let s = p.scale;
    div()
        .size(px(16.0 * s))
        .rounded_full()
        .border_1()
        .border_color(if selected { p.accent } else { p.border })
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .when(selected, |style| {
            style.child(div().size(px(8.0 * s)).rounded_full().bg(p.accent))
        })
        .into_any_element()
}

/// Disabled primary button: neutral shell, tertiary text, no hover or click.
fn disabled_button(id: &'static str, label: impl Into<SharedString>, p: Palette) -> AnyElement {
    let s = p.scale;
    div()
        .id(id)
        .h(px(32.0 * s))
        .px(px(14.0 * s))
        .rounded(px(6.0 * s))
        .border_1()
        .border_color(p.border)
        .bg(p.hover)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .text_size(px(BASE_UI_SIZE * s))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_tertiary)
        .child(label.into())
        .into_any_element()
}

fn styled_button(
    id: &'static str,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    p: Palette,
) -> Stateful<gpui::Div> {
    let s = p.scale;
    let base = div()
        .id(id)
        .h(px(32.0 * s))
        .px(px(14.0 * s))
        .rounded(px(6.0 * s))
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .text_size(px(BASE_UI_SIZE * s))
        .font_weight(FontWeight::MEDIUM)
        .child(label.into());
    match kind {
        ButtonKind::Primary => base
            .bg(p.accent)
            .border_color(p.accent)
            .text_color(p.accent_text)
            .hover(move |style| style.bg(p.accent_hover).border_color(p.accent_hover))
            .active(move |style| style.bg(p.accent_pressed).border_color(p.accent_pressed)),
        ButtonKind::Secondary => base
            .bg(p.hover)
            .border_color(p.border)
            .text_color(p.text)
            .hover(move |style| style.bg(p.pressed))
            .active(move |style| style.bg(p.pressed)),
    }
}
