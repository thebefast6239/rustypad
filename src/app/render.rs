//! Rendering for the main window: title bar, tabs, editor, status bar, menus
//! and dialogs.

use std::sync::atomic::Ordering;

use gpui::{
    AccessibleAction, AnyElement, App, Bounds, BoxShadow, ClickEvent, Context, Entity,
    Focusable as _, FontWeight, Hsla, IntoElement, KeyDownEvent, KeyUpEvent, MouseButton,
    ParentElement, Pixels, Render, Role, SharedString, Stateful, Styled, TextAlign, TextRun,
    Toggled, Window, WindowControlArea, canvas, div, font, point, prelude::*, px, relative, rgb,
    svg,
};
use gpui_component::input::{Input, RopeExt as _, Textarea, TextareaState};

use crate::encodings;
use crate::file_io::ConflictKind;
use crate::fonts::{self, FontListRow};
use crate::gutter;
use crate::i18n::{self, Key};
use crate::theme::Palette;
use crate::workspace;

use super::{
    APP_NAME, BASE_UI_SIZE, ButtonKind, CAPTION_BUTTON_WIDTH, DIALOG_CONTEXT, Dialog, Editor,
    EncodingMode, FIND_CONTEXT, FIND_CONTROLS_CONTEXT, FONT_LIST_VISIBLE_ROWS, FindControl,
    FontControl, MENU_CONTEXT, MenuKind, MenuRow, RECOVERY_MANAGER_VISIBLE_ROWS, ROOT_CONTEXT,
    RecoveryControl, RecoveryDialogError, STATUSBAR_HEIGHT, TOPBAR_HEIGHT, Tab, TabId, TabLoad,
    error_file_label, find_control_enabled, find_control_index, font_control_enabled,
    notice_message, notice_title, recovery_snapshot_name, recovery_window_start,
};

const TABBAR_HEIGHT: f32 = 34.0;
const TAB_LABEL_SIZE: f32 = 12.5;
const TAB_MIN_WIDTH: f32 = 104.0;
const TAB_MAX_WIDTH: f32 = 220.0;
const TAB_CHROME_WIDTH: f32 = 62.0;
const TAB_NEW_BUTTON_WIDTH: f32 = 32.0;
const TAB_OVERFLOW_BUTTON_WIDTH: f32 = 28.0;
const FIND_ROW1_HEIGHT: f32 = 36.0;
const FIND_ROW2_HEIGHT: f32 = 32.0;

struct TabStripLayout {
    widths: Vec<f32>,
    overflow: bool,
    tab_viewport: f32,
    start: usize,
    end: usize,
}

/// Per-tab render inputs for one visible tab in the strip.
struct TabRenderSpec {
    id: TabId,
    active: bool,
    modified: bool,
    label: String,
    width: f32,
    position: usize,
    size: usize,
    close_label: &'static str,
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

        let mut menu_bar = div()
            .id("menubar")
            .role(Role::MenuBar)
            .aria_label(i18n::text(self.language, Key::A11yMenuBar))
            .flex()
            .items_center()
            .h_full();
        for (index, kind) in MenuKind::ALL.iter().enumerate() {
            let kind = *kind;
            let is_open = self.open_menu == Some(kind);
            let mut button = div()
                .id(("menu-button", index))
                .role(Role::MenuItem)
                .aria_label(kind.label(self.language))
                .aria_expanded(is_open)
                .w(px(layout.menu_widths[index]))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(BASE_UI_SIZE * s))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_open { p.text } else { p.text_secondary })
                .when(kind == MenuKind::File, |style| {
                    style.aria_keyshortcuts("F10")
                })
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
            menu_bar = menu_bar.child(button);
        }
        let left = div()
            .flex()
            .items_center()
            .h_full()
            .child(brand)
            .child(menu_bar);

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
        label: &'static str,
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
            .role(Role::Button)
            .aria_label(label)
            .w(px(TAB_OVERFLOW_BUTTON_WIDTH * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(svg().path(icon).size(px(12.0 * s)).text_color(color));
        if enabled {
            let weak = cx.entity().downgrade();
            button = button
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let _ = weak.update(cx, |this, cx| this.scroll_tabs(delta, window, cx));
                })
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

    fn render_tab(spec: TabRenderSpec, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let TabRenderSpec {
            id,
            active,
            modified,
            label,
            width,
            position,
            size,
            close_label,
        } = spec;
        let s = p.scale;
        let tab_label = label.clone();
        let weak = cx.entity().downgrade();
        let mut tab = div()
            .id(("tab", id.0))
            .group("tab")
            .relative()
            .role(Role::Tab)
            .aria_label(tab_label.clone())
            .aria_selected(active)
            .aria_position_in_set(position)
            .aria_size_of_set(size)
            .w(px(width))
            .h_full()
            .flex()
            .items_center()
            .flex_shrink_0()
            .pl(px(12.0 * s))
            .pr(px(4.0 * s))
            .cursor_pointer()
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.tab_clicked(id, window, cx));
            })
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
        let close_weak = cx.entity().downgrade();
        let close = div()
            .id(("tab-close", id.0))
            .group("tab-close")
            .role(Role::Button)
            .aria_label(close_label)
            .aria_description(tab_label)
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
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                let _ = close_weak.update(cx, |this, cx| {
                    if this.can_use_document_actions() {
                        this.close_tab(id, window, cx);
                    }
                });
            })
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
        let l = self.language;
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
                i18n::text(l, Key::A11yScrollTabsLeft),
                layout.start > 0,
                -1,
                p,
                cx,
            ));
        }

        let mut tabs_row = div()
            .id("tab-viewport")
            .role(Role::TabList)
            .aria_label(i18n::text(l, Key::A11yTabs))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden();
        let tab_count = self.tabs.len();
        let close_label = i18n::text(l, Key::A11yCloseTab);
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
            tabs_row = tabs_row.child(Self::render_tab(
                TabRenderSpec {
                    id,
                    active,
                    modified,
                    label,
                    width,
                    position: index + 1,
                    size: tab_count,
                    close_label,
                },
                p,
                cx,
            ));
        }
        strip = strip.child(tabs_row);

        if layout.overflow {
            strip = strip.child(Self::tab_scroll_button(
                "tabs-scroll-right",
                "icons/chevron-right.svg",
                i18n::text(l, Key::A11yScrollTabsRight),
                layout.end < self.tabs.len(),
                1,
                p,
                cx,
            ));
        }

        let new_tab_weak = cx.entity().downgrade();
        let plus = div()
            .id("tabs-new-tab")
            .group("tab-new")
            .role(Role::Button)
            .aria_label(i18n::text(l, Key::A11yNewTab))
            .w(px(TAB_NEW_BUTTON_WIDTH * s))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .hover(move |style| style.bg(p.hover))
            .active(move |style| style.bg(p.pressed))
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                let _ = new_tab_weak.update(cx, |this, cx| {
                    if this.can_use_document_actions() {
                        this.new_document(window, cx);
                    }
                });
            })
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

    // ------------------------------------------------------------ session notice

    /// Dismissible notice strip shown below the tab strip when some session
    /// files could not be reopened at startup. It never steals focus and is
    /// deliberately not a Tab stop: keyboard users dismiss it with Escape
    /// (root escape precedence clears the notice first when nothing above it is
    /// open), while the close button exposes a Button role, label and an
    /// AccessKit Click action (its `on_click` listener also serves synthetic
    /// mouse clicks and keeps pointer dismissal working).
    fn render_session_notice(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let s = p.scale;
        let Some(notice) = self.session_notice.as_ref() else {
            return div().into_any_element();
        };
        let text = notice.text(self.language);
        let notice_label = text.clone();
        div()
            .id("session-notice")
            .role(Role::Status)
            .aria_label(notice_label)
            .w_full()
            .h(px(32.0 * s))
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(8.0 * s))
            .px(px(12.0 * s))
            .bg(p.hover)
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(12.0 * s))
                    .text_color(p.text_secondary)
                    .child(text),
            )
            .child(
                div()
                    .id("session-notice-close")
                    .group("session-notice-close")
                    .role(Role::Button)
                    .aria_label(i18n::text(self.language, Key::A11yDismissNotice))
                    .size(px(24.0 * s))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .rounded(px(4.0 * s))
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.close_hover))
                    .active(move |style| style.bg(p.close_pressed))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        cx.stop_propagation();
                        this.session_notice = None;
                        cx.notify();
                    }))
                    .child(
                        svg()
                            .path("icons/win-close.svg")
                            .size(px(10.0 * s))
                            .text_color(p.text_tertiary)
                            .group_hover("session-notice-close", move |style| {
                                style.text_color(p.close_text)
                            }),
                    ),
            )
            .into_any_element()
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

        let status_weak = cx.entity().downgrade();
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
                    .role(Role::Button)
                    .aria_label(encoding_label)
                    .aria_description(i18n::text(l, Key::A11yChangeEncoding))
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
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let _ = status_weak.update(cx, |this, cx| {
                            this.status_encoding_clicked(window, cx);
                        });
                    })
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
            let progress_text = i18n::loading_progress(l, done, load.total);
            panel = panel
                .child(
                    div()
                        .id("loading-progress")
                        .role(Role::ProgressIndicator)
                        .aria_label(i18n::loading_title(l, &name))
                        .aria_numeric_value(done as f64)
                        .aria_min_numeric_value(0.0)
                        .aria_max_numeric_value(load.total as f64)
                        .aria_numeric_value_step(1.0)
                        .aria_value(progress_text.clone())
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
                        .child(progress_text),
                );
        } else {
            panel = panel.child(
                div()
                    .id("loading-reading")
                    .role(Role::Status)
                    .aria_label(i18n::text(l, Key::LoadingReading))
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

    fn render_editor(&self, window: &Window, p: Palette, cx: &mut Context<Self>) -> AnyElement {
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
                let editor_px =
                    fonts::editor_px(self.settings.editor_font_size, self.appearance.text_percent);
                // Accessibility label is the tab's display name only; document
                // text never appears in labels.
                let tab_label = self.tab_display_name(tab);
                let textarea = Textarea::new(&tab.editor)
                    .appearance(false)
                    .bordered(false)
                    .aria_label(tab_label)
                    .accessibility_id("editor.text")
                    .font_family(self.fonts.editor.clone())
                    .text_size(px(editor_px))
                    .line_height(relative(1.55))
                    .px(px(8.0 * s))
                    .py(px(6.0 * s));
                if self.settings.line_numbers {
                    // The number column is sized from the logical line count:
                    // 10×s inset + digits × advance("0") + 8×s gap, min 36×s.
                    // Its background is the host's single content background,
                    // and the 1 px divider marks the text boundary.
                    let line_count = tab.editor.read(cx).text().lines_len();
                    let digits = gutter::digit_count(line_count);
                    let digit_advance = measure_text(
                        window,
                        "0",
                        &self.fonts.editor,
                        px(editor_px),
                        FontWeight::NORMAL,
                    );
                    let gutter_width = gutter::gutter_width(s, digits, digit_advance);
                    let painter = GutterPainter {
                        editor: tab.editor.clone(),
                        family: self.fonts.editor.clone(),
                        font_size: px(editor_px),
                        scale: s,
                        normal_color: p.text_tertiary,
                        active_color: p.text_secondary,
                    };
                    host = host
                        .flex()
                        .flex_row()
                        .items_stretch()
                        .child(
                            div()
                                .id("line-numbers-gutter")
                                .relative()
                                .flex()
                                .flex_shrink_0()
                                .h_full()
                                .w(px(gutter_width))
                                .overflow_hidden()
                                .child(
                                    canvas(
                                        |_bounds, _window, _cx| {},
                                        move |bounds, (), window, cx| {
                                            painter.paint(bounds, window, cx)
                                        },
                                    )
                                    .size_full(),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .right_0()
                                        .bottom_0()
                                        .w(px(1.0))
                                        .bg(p.divider),
                                ),
                        )
                        .child(textarea.flex_1().min_w_0().h_full());
                } else {
                    host = host.child(textarea.size_full());
                }
            }
        }
        host.into_any_element()
    }

    // ------------------------------------------------------------ find panel

    /// Docked find/replace strip shown between the tab strip and the editor
    /// while the active tab's panel is open. Row 1 holds the query field,
    /// counter, options and navigation/close buttons; row 2 (replace mode
    /// only) holds the replacement field and Replace/Replace All buttons.
    fn render_find_panel(&self, window: &Window, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let tab_id = self.active;
        let Some(find) = self.active_tab().and_then(|tab| tab.find.as_ref()) else {
            return div().into_any_element();
        };
        if !find.open {
            return div().into_any_element();
        }
        let query_text_empty = find.query_text.is_empty();
        let searching = find.searching;
        let total = find.matches.total;
        let current = find.current;
        let replace_mode = find.replace_mode;
        let options = find.options;
        let focus_index = find.focus_index;
        let query_entity = find.query.clone();
        let replacement_entity = find.replacement.clone();
        let panel_focused = self.find_focus.is_focused(window)
            || query_entity.read(cx).focus_handle(cx).is_focused(window)
            || replacement_entity
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);
        let actions_allowed = self.can_use_document_actions();
        let control_enabled = |control: FindControl| {
            find_control_enabled(control, query_text_empty, searching, total, actions_allowed)
        };
        let ring = |control: FindControl| {
            panel_focused
                && focus_index == find_control_index(replace_mode, control)
                && control_enabled(control)
        };
        let prev_enabled = control_enabled(FindControl::Prev);
        let next_enabled = control_enabled(FindControl::Next);
        let replace_enabled = control_enabled(FindControl::ReplaceOne);
        let replace_all_enabled = control_enabled(FindControl::ReplaceAll);
        let counter_text = if query_text_empty {
            String::new()
        } else if searching {
            i18n::text(l, Key::FindSearching).to_string()
        } else if total == 0 {
            i18n::text(l, Key::FindNoMatches).to_string()
        } else {
            let number = current.map_or(1, |index| index + 1).min(total);
            i18n::find_counter(l, number, total)
        };
        let field_family = self.fonts.editor.clone();
        let editor_px =
            fonts::editor_px(self.settings.editor_font_size, self.appearance.text_percent);
        let field_size = px(editor_px.clamp(12.0 * s, 16.0 * s));
        let query_input = Input::new(&query_entity)
            .appearance(true)
            .bordered(true)
            .cleanable(false)
            .aria_label(i18n::text(l, Key::Find))
            .accessibility_id("find.query")
            .h(px(28.0 * s))
            .px(px(8.0 * s))
            .py(px(0.0))
            .rounded(px(5.0 * s))
            .bg(p.content_bg())
            .border_color(p.border)
            .text_color(p.text)
            .font_family(field_family.clone())
            .text_size(field_size);

        // Options and navigation stay in one group. When the row cannot hold
        // the query, counter and every control on a single line (long
        // localized labels at 125% in a narrow window), the group wraps below
        // the query as a unit and wraps internally only if it is still too
        // wide for the row.
        let find_options = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(6.0 * s))
            .min_w_0()
            .child(find_toggle_button(
                "find-toggle-case",
                i18n::text(l, Key::FindMatchCase),
                options.case_sensitive,
                ring(FindControl::MatchCase),
                p,
                cx,
                move |this, window, cx| {
                    if !this.can_use_document_actions() {
                        return;
                    }
                    this.focus_find_control(tab_id, FindControl::MatchCase, window, cx);
                    this.toggle_find_option(tab_id, FindControl::MatchCase, window, cx);
                },
            ))
            .child(find_toggle_button(
                "find-toggle-word",
                i18n::text(l, Key::FindWholeWord),
                options.whole_word,
                ring(FindControl::WholeWord),
                p,
                cx,
                move |this, window, cx| {
                    if !this.can_use_document_actions() {
                        return;
                    }
                    this.focus_find_control(tab_id, FindControl::WholeWord, window, cx);
                    this.toggle_find_option(tab_id, FindControl::WholeWord, window, cx);
                },
            ))
            .child(find_icon_button(
                "find-prev",
                "icons/chevron-up.svg",
                i18n::text(l, Key::ItemFindPrevious),
                FindIconStyle {
                    enabled: prev_enabled,
                    close: false,
                    ring: ring(FindControl::Prev),
                },
                p,
                cx,
                move |this, window, cx| {
                    if !this.can_use_document_actions() {
                        return;
                    }
                    this.focus_find_control(tab_id, FindControl::Prev, window, cx);
                    this.find_navigate(tab_id, false, window, cx);
                },
            ))
            .child(find_icon_button(
                "find-next",
                "icons/chevron-down.svg",
                i18n::text(l, Key::ItemFindNext),
                FindIconStyle {
                    enabled: next_enabled,
                    close: false,
                    ring: ring(FindControl::Next),
                },
                p,
                cx,
                move |this, window, cx| {
                    if !this.can_use_document_actions() {
                        return;
                    }
                    this.focus_find_control(tab_id, FindControl::Next, window, cx);
                    this.find_navigate(tab_id, true, window, cx);
                },
            ))
            .child(find_icon_button(
                "find-close",
                "icons/win-close.svg",
                i18n::text(l, Key::A11yCloseFind),
                FindIconStyle {
                    enabled: true,
                    close: true,
                    ring: ring(FindControl::Close),
                },
                p,
                cx,
                move |this, window, cx| {
                    if this.can_use_document_actions() {
                        this.close_find_panel(tab_id, window, cx);
                    }
                },
            ));

        let row1 = div()
            .min_h(px(FIND_ROW1_HEIGHT * s))
            .w_full()
            .px(px(12.0 * s))
            .py(px(4.0 * s))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(6.0 * s))
            .child(
                div()
                    .flex_1()
                    .min_w(px(120.0 * s))
                    .max_w(px(320.0 * s))
                    .child(query_input),
            )
            .child(
                // The counter is a Status node while it has text. GPUI 0.3.0
                // has no aria_live, so changes are not live-announced.
                div()
                    .id("find-counter")
                    .flex_shrink_0()
                    .min_w(px(86.0 * s))
                    .text_size(px(11.5 * s))
                    .text_color(p.text_secondary)
                    .whitespace_nowrap()
                    .when(!counter_text.is_empty(), |style| {
                        style.role(Role::Status).aria_label(counter_text.clone())
                    })
                    .child(counter_text),
            )
            .child(find_options);

        let mut panel = div()
            .id("find-panel")
            .key_context(FIND_CONTEXT)
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(p.card_bg())
            .border_b_1()
            .border_color(p.border)
            // Virtual-focus sink: it owns the FIND_CONTROLS_CONTEXT key context
            // and tracks `find_focus`, but is deliberately not an ancestor of
            // the input fields, so Enter/Space keep their typing behavior.
            // Space activates on key-up, not key-down: key-down activation can
            // refocus the editor (e.g. Close, Replace All) before Windows
            // translates the same key into WM_CHAR, inserting U+0020. Waiting
            // for key-up lets the non-text sink receive and discard WM_CHAR
            // first, and key repeat cannot activate more than once.
            .child(
                div()
                    .id("find-controls-focus")
                    .key_context(FIND_CONTROLS_CONTEXT)
                    .track_focus(&self.find_focus)
                    .on_key_up(cx.listener(|this, event: &KeyUpEvent, window, cx| {
                        if event.keystroke.modifiers.modified()
                            || event.keystroke.key != "space"
                            || !this.find_focus.is_focused(window)
                        {
                            return;
                        }
                        cx.stop_propagation();
                        this.activate_find_focused(window, cx);
                    }))
                    .w(px(0.0))
                    .h(px(0.0))
                    .flex_shrink_0(),
            )
            .child(row1);

        if replace_mode {
            let replacement_input = Input::new(&replacement_entity)
                .appearance(true)
                .bordered(true)
                .cleanable(false)
                .aria_label(i18n::text(l, Key::FindReplace))
                .accessibility_id("find.replace")
                .h(px(28.0 * s))
                .px(px(8.0 * s))
                .py(px(0.0))
                .rounded(px(5.0 * s))
                .bg(p.content_bg())
                .border_color(p.border)
                .text_color(p.text)
                .font_family(field_family)
                .text_size(field_size);
            let replace_actions = div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(6.0 * s))
                .min_w_0()
                .child(find_small_button(
                    "find-replace",
                    i18n::text(l, Key::FindReplace),
                    replace_enabled,
                    ring(FindControl::ReplaceOne),
                    p,
                    cx,
                    move |this, window, cx| {
                        if !this.can_use_document_actions() {
                            return;
                        }
                        this.focus_find_control(tab_id, FindControl::ReplaceOne, window, cx);
                        this.find_replace_one(window, cx);
                    },
                ))
                .child(find_small_button(
                    "find-replace-all",
                    i18n::text(l, Key::FindReplaceAll),
                    replace_all_enabled,
                    ring(FindControl::ReplaceAll),
                    p,
                    cx,
                    move |this, window, cx| {
                        if !this.can_use_document_actions() {
                            return;
                        }
                        this.focus_find_control(tab_id, FindControl::ReplaceAll, window, cx);
                        this.open_replace_all_dialog(window, cx);
                    },
                ));
            let row2 = div()
                .min_h(px(FIND_ROW2_HEIGHT * s))
                .w_full()
                .px(px(12.0 * s))
                .py(px(2.0 * s))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(6.0 * s))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(120.0 * s))
                        .max_w(px(320.0 * s))
                        .child(replacement_input),
                )
                .child(replace_actions);
            panel = panel.child(row2);
        }

        panel.into_any_element()
    }

    fn render_menu_overlay(
        &self,
        kind: MenuKind,
        p: Palette,
        layout: &TitleLayout,
        window: &Window,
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

        // The File menu is wider to fit recent-file names and their trailing
        // folder hints; the other menus keep the standard width.
        let menu_width = if kind == MenuKind::File { 320.0 } else { 260.0 };
        // Keep the popup inside the window: a File menu with five recent rows
        // can be taller than a 760×500 window at 125%. The popup scrolls
        // vertically instead of extending off-screen, while its rows keep
        // their natural height (`flex_shrink_0` below).
        let popup_top = (TOPBAR_HEIGHT - 2.0) * s;
        let viewport_height = f32::from(window.viewport_size().height);
        let max_height = (viewport_height - popup_top - 8.0 * s).max(120.0 * s);
        let mut popup = div()
            .id("menu-popup")
            .key_context(MENU_CONTEXT)
            .track_focus(&self.menu_focus)
            // Space activates the highlighted row on key-up, not key-down:
            // activating on key-down moves focus back to the editor before
            // Windows translates the same key into WM_CHAR, which inserts a
            // literal space into the document. On key-up the Space character
            // message has already been discarded while the non-text popup held
            // focus, key repeat produces only one key-up, and an already
            // dismissed menu fails the focus/open-menu checks.
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, window, cx| {
                if event.keystroke.modifiers.modified()
                    || event.keystroke.key != "space"
                    || this.open_menu.is_none()
                    || !this.menu_focus.is_focused(window)
                {
                    return;
                }
                cx.stop_propagation();
                this.activate_menu_highlight(window, cx);
            }))
            .track_scroll(&self.menu_scroll)
            .role(Role::Menu)
            .aria_label(kind.label(self.language))
            .absolute()
            .top(px(popup_top))
            .left(px(layout.menu_lefts[kind.index()]))
            .w(px(menu_width * s))
            .max_h(px(max_height))
            .overflow_y_scroll()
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
                            .flex_shrink_0()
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
                            .flex_shrink_0()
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
                    disabled,
                } => {
                    let highlighted = !disabled && self.menu_highlight == Some(index);
                    let mut item = div()
                        .id(("menu-item", index))
                        .relative()
                        .role(Role::MenuItem)
                        .aria_label(label.clone())
                        .aria_selected(highlighted)
                        .flex_shrink_0()
                        .h(px(30.0 * s))
                        .mx(px(4.0 * s))
                        .px(px(8.0 * s))
                        .rounded(px(5.0 * s))
                        .flex()
                        .items_center()
                        .gap(px(6.0 * s));
                    if checkable {
                        item = item.aria_toggled(if checked {
                            Toggled::True
                        } else {
                            Toggled::False
                        });
                    }
                    if highlighted {
                        // Keyboard highlight: hover background plus a 2 px
                        // accent bar, and report it as the popup's active
                        // descendant (the popup owns focused role Menu + id).
                        item = item.aria_active_descendant().bg(p.hover).child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w(px(2.0 * s))
                                .bg(p.accent),
                        );
                    }
                    if disabled {
                        // Missing recent entries (and any future disabled row):
                        // tertiary text, no hover, pressed, click or a11y
                        // action handlers.
                        item = item.text_color(p.text_tertiary);
                    } else {
                        item = item
                            .cursor_pointer()
                            .hover(move |style| style.bg(p.hover))
                            .active(move |style| style.bg(p.pressed))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.activate_menu(action.clone(), window, cx);
                            }));
                    }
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
                    item = item.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(label),
                    );
                    if let Some(shortcut) = shortcut {
                        // Trailing text carries both keyboard shortcuts and
                        // recent-file folder hints. It never grows past 96×s
                        // so a long folder hint cannot squeeze the file name;
                        // any excess is end-ellipsized.
                        item = item.child(
                            div()
                                .flex_shrink_0()
                                .max_w(px(96.0 * s))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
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
    /// selectable-list layout, the Editor Font dialog has interactive
    /// controls, and the remaining dialogs share the standard card.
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
            Dialog::EditorFont => self.render_font_dialog(window, p, cx),
            Dialog::RecoveryManager => self.render_recovery_manager_dialog(window, p, cx),
            Dialog::RecoveryDeleteConfirm { .. } => {
                self.render_recovery_delete_dialog(dialog, p, cx)
            }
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
            // These variants have their own renderers above.
            Dialog::AmbiguousEncoding { .. }
            | Dialog::EncodingChooser { .. }
            | Dialog::ConvertConfirm { .. }
            | Dialog::Unrepresentable { .. }
            | Dialog::RecoveryManager
            | Dialog::RecoveryDeleteConfirm { .. }
            | Dialog::EditorFont => {
                return div().into_any_element();
            }
            Dialog::StartupOpenError { content } | Dialog::Message { content } => {
                let ok = btn("dialog-error-ok", Key::ButtonOk, ButtonKind::Primary).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_dialog(window, cx);
                    }),
                );
                (
                    notice_title(&content, l).to_string(),
                    notice_message(&content, l),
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
            Dialog::ReplaceAll { tab, count, .. } => {
                let name = self
                    .tab(tab)
                    .map(|candidate| self.tab_display_name(candidate))
                    .unwrap_or_else(|| i18n::text(l, Key::Untitled).to_string());
                let cancel = btn(
                    "dialog-replace-all-cancel",
                    Key::ButtonCancel,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.cancel_replace_all_dialog(tab, window, cx);
                }));
                let confirm = btn(
                    "dialog-replace-all-confirm",
                    Key::FindReplaceAll,
                    ButtonKind::Primary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.replace_all_confirm(tab, window, cx);
                }));
                (
                    i18n::text(l, Key::ReplaceAllTitle).to_string(),
                    i18n::replace_all_message(l, count, &name),
                    None,
                    dialog_buttons(vec![cancel.into_any_element(), confirm.into_any_element()]),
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
        let description = match error_note {
            Some(note) => format!("{message}\n{note}"),
            None => message.clone(),
        };
        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .role(Role::Dialog)
            .aria_label(title.clone())
            .aria_description(description)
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

    /// Modal Recovery Snapshots manager: intro, valid snapshot rows in a fixed
    /// paging window, inline error message and Refresh/Close footer. Live-owner
    /// rows show a badge and have Restore/Delete disabled.
    fn render_recovery_manager_dialog(
        &self,
        window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let Some(state) = self.recovery_manager.as_ref() else {
            return div().into_any_element();
        };
        // With no entries and an error, the inline error replaces the
        // empty-state title/note (Refresh and Close stay available).
        let show_empty_state = state.entries.is_empty() && state.error.is_none();
        let show_list = !state.entries.is_empty() || show_empty_state;
        let viewport_height = f32::from(window.viewport_size().height);
        // Reserve room for the title, intro, optional error line, footer and
        // padding; on short windows the list shrinks and the paging window
        // follows it so the selected row stays visible.
        let chrome_units = if state.error.is_some() { 224.0 } else { 186.0 };
        let max_list_units = ((viewport_height / s) - 56.0 - chrome_units).max(60.0);
        let rows_units = if state.entries.is_empty() {
            140.0
        } else if state.entries.len() >= RECOVERY_MANAGER_VISIBLE_ROWS {
            300.0
        } else {
            state.entries.len() as f32 * 60.0
        };
        let list_units = rows_units.min(max_list_units).max(60.0);
        let visible_rows =
            ((list_units / 60.0).floor() as usize).clamp(1, RECOVERY_MANAGER_VISIBLE_ROWS);
        let start = recovery_window_start(
            state.stack_start,
            state.selected,
            state.entries.len(),
            visible_rows,
        );
        let dialog_active = self.dialog_focus.is_focused(window);
        let title = i18n::text(l, Key::RecoveryManagerTitle);
        let intro = i18n::text(l, Key::RecoveryManagerIntro);
        let description = match state.error {
            Some(error_key) => format!("{intro}\n{}", i18n::text(l, error_key)),
            None => intro.to_string(),
        };

        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .role(Role::Dialog)
            .aria_label(title)
            .aria_description(description)
            // Space activates the focused manager control on key-up only while
            // the card itself holds real focus, no modifiers are pressed and
            // the manager is still the open dialog. Activating on key-up keeps
            // the action (which may refocus the editor or open another dialog)
            // after Windows delivers the Space WM_CHAR, which the non-text card
            // discards, so no U+0020 leaks into the editor. It is not bound
            // globally so text fields in other dialogs keep typing spaces.
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, window, cx| {
                if event.keystroke.modifiers.modified()
                    || event.keystroke.key != "space"
                    || !this.dialog_focus.is_focused(window)
                    || !matches!(this.dialog, Some(Dialog::RecoveryManager))
                {
                    return;
                }
                cx.stop_propagation();
                this.activate_recovery_focus(window, cx);
            }))
            .occlude()
            .w(px(600.0 * s))
            .max_h(px((viewport_height - 56.0 * s).max(240.0 * s)))
            .overflow_hidden()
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
                    .text_size(px(12.0 * s))
                    .line_height(relative(1.5))
                    .text_color(p.text_secondary)
                    .child(intro),
            );
        if let Some(error_key) = state.error {
            card = card.child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .text_size(px(12.0 * s))
                    .line_height(relative(1.5))
                    .text_color(p.danger)
                    .child(i18n::text(l, error_key)),
            );
        }

        let mut list = div()
            .id("recovery-manager-list")
            .role(Role::ListBox)
            .aria_label(title)
            .w_full()
            .h(px(list_units * s))
            .flex()
            .flex_col()
            .flex_shrink_0()
            .overflow_hidden()
            .bg(p.content_bg())
            .border_1()
            .border_color(p.border)
            .rounded(px(8.0 * s));

        if show_empty_state {
            list = list.child(
                div()
                    .w_full()
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0 * s))
                    .px(px(16.0 * s))
                    .child(
                        div()
                            .text_size(px(12.5 * s))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .child(i18n::text(l, Key::RecoveryManagerEmptyTitle)),
                    )
                    .child(
                        div()
                            .text_size(px(11.5 * s))
                            .line_height(relative(1.4))
                            .text_color(p.text_tertiary)
                            .text_center()
                            .child(i18n::text(l, Key::RecoveryManagerEmptyNote)),
                    ),
            );
        } else if !state.entries.is_empty() {
            let end = (start + visible_rows).min(state.entries.len());
            for index in start..end {
                let entry = &state.entries[index];
                let selected = state.selected == Some(index);
                let live = entry.live;
                let name = recovery_snapshot_name(l, entry.record.original_path.as_deref());
                let path_text = entry.record.original_path.clone().unwrap_or_default();
                let when = i18n::format_snapshot_time_ms(l, entry.record.saved_at_ms);
                let row_label = if live {
                    format!(
                        "{name}, {when}, {}",
                        i18n::text(l, Key::RecoverySnapshotLive)
                    )
                } else {
                    format!("{name}, {when}")
                };
                let button_description = row_label.clone();
                let mut row = div()
                    .id(("recovery-row", index as u64))
                    .relative()
                    .role(Role::ListBoxOption)
                    .aria_label(row_label)
                    .aria_selected(selected)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(state.entries.len())
                    .w_full()
                    .min_h(px(58.0 * s))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(10.0 * s))
                    .px(px(12.0 * s))
                    .py(px(6.0 * s))
                    .border_b_1()
                    .border_color(p.divider);
                if !live {
                    // Only dead-owner rows are selectable; live rows stay
                    // passive without pointer cursor or click handlers.
                    row = row.cursor_pointer().on_click(cx.listener(
                        move |this, _: &ClickEvent, _window, cx| {
                            cx.stop_propagation();
                            this.select_recovery_entry(index, cx);
                        },
                    ));
                }
                if selected {
                    row = row.bg(p.hover).child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(px(2.0 * s))
                            .bg(p.accent),
                    );
                } else if !live {
                    row = row.hover(move |style| style.bg(p.hover));
                }
                let mut line1 = div()
                    .flex()
                    .items_center()
                    .gap(px(6.0 * s))
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(12.5 * s))
                            .line_height(relative(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .child(name),
                    );
                if live {
                    line1 = line1.child(
                        div()
                            .flex_shrink_0()
                            .px(px(5.0 * s))
                            .py(px(1.0 * s))
                            .rounded(px(4.0 * s))
                            .border_1()
                            .border_color(p.border)
                            .bg(p.hover)
                            .whitespace_nowrap()
                            .text_size(px(10.5 * s))
                            .text_color(p.text_secondary)
                            .child(i18n::text(l, Key::RecoverySnapshotLive)),
                    );
                }
                let mut left = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.0 * s))
                    .child(line1);
                if !path_text.is_empty() {
                    left = left.child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(11.5 * s))
                            .line_height(relative(1.25))
                            .text_color(p.text_tertiary)
                            .child(path_text),
                    );
                }
                left = left.child(
                    div()
                        .w_full()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(11.5 * s))
                        .line_height(relative(1.25))
                        .text_color(p.text_secondary)
                        .child(when),
                );

                let restore_ring = selected
                    && dialog_active
                    && state.focus == Some(RecoveryControl::Restore)
                    && !live;
                let restore = small_dialog_button(
                    ("recovery-restore", index as u64),
                    i18n::text(l, Key::ButtonRestore),
                    !live,
                    p,
                )
                .aria_description(button_description.clone());
                let restore = if live {
                    restore
                } else {
                    restore
                        .when(restore_ring, |style| {
                            style.shadow(focus_ring_shadows(p, s, p.content_bg()))
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.restore_manager_entry(index, window, cx);
                        }))
                };
                let delete_ring = selected
                    && dialog_active
                    && state.focus == Some(RecoveryControl::Delete)
                    && !live;
                let delete = small_dialog_button(
                    ("recovery-delete", index as u64),
                    i18n::text(l, Key::ButtonDelete),
                    !live,
                    p,
                )
                .aria_description(button_description);
                let delete = if live {
                    delete
                } else {
                    delete
                        .when(delete_ring, |style| {
                            style.shadow(focus_ring_shadows(p, s, p.content_bg()))
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.open_recovery_delete_confirm(index, window, cx);
                        }))
                };
                row = row.child(left).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0 * s))
                        .flex_shrink_0()
                        .child(restore)
                        .child(delete),
                );
                list = list.child(row);
            }
        }
        if show_list {
            card = card.child(list);
        }

        let refresh_focused = dialog_active && state.focus == Some(RecoveryControl::Refresh);
        let refresh = styled_button(
            "recovery-manager-refresh",
            i18n::text(l, Key::RecoveryManagerRefresh),
            ButtonKind::Secondary,
            p,
        )
        .when(refresh_focused, |style| {
            style.shadow(focus_ring_shadows(p, s, p.card_bg()))
        })
        .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
            cx.stop_propagation();
            this.refresh_recovery_manager(cx);
        }));
        let close_focused = dialog_active && state.focus == Some(RecoveryControl::Close);
        let close = styled_button(
            "recovery-manager-close",
            i18n::text(l, Key::ButtonClose),
            ButtonKind::Primary,
            p,
        )
        .when(close_focused, |style| {
            style.shadow(focus_ring_shadows(p, s, p.card_bg()))
        })
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.close_dialog(window, cx);
        }));
        card = card.child(
            div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0 * s))
                .child(refresh)
                .child(close),
        );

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

    /// Confirmation card for deleting one recovery snapshot: Cancel is the
    /// primary/safe default (Enter/Escape); Delete is the explicit danger
    /// action (button click or Alt+D).
    fn render_recovery_delete_dialog(
        &self,
        dialog: Dialog,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let Dialog::RecoveryDeleteConfirm { record } = dialog else {
            return div().into_any_element();
        };
        // Name and saved time are localized at render time so the confirmation
        // follows the current interface language.
        let name = recovery_snapshot_name(l, record.original_path.as_deref());
        let when = i18n::format_snapshot_time_ms(l, record.saved_at_ms);
        let title = i18n::text(l, Key::RecoveryDeleteTitle);
        let message = i18n::recovery_delete_message(l, &name, &when);
        let cancel = styled_button(
            "dialog-recovery-delete-cancel",
            i18n::text(l, Key::ButtonCancel),
            ButtonKind::Primary,
            p,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.cancel_recovery_delete_confirm(window, cx);
        }));
        let delete = danger_button(
            "dialog-recovery-delete-confirm",
            i18n::text(l, Key::ButtonDelete),
            p,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.confirm_recovery_delete(window, cx);
        }));
        let card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .role(Role::Dialog)
            .aria_label(title)
            .aria_description(message.clone())
            .occlude()
            .w(px(440.0 * s))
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
            .child(
                div()
                    .w_full()
                    .text_size(px(BASE_UI_SIZE * s))
                    .line_height(relative(1.5))
                    .text_color(p.text_secondary)
                    .child(message),
            )
            .child(div().h(px(2.0 * s)))
            .child(dialog_buttons(vec![
                cancel.into_any_element(),
                delete.into_any_element(),
            ]));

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
                        .role(Role::RadioButton)
                        .aria_label(encoding.label())
                        .aria_toggled(if is_selected {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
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
                        .role(Role::RadioButton)
                        .aria_label(encoding.label())
                        .aria_description(i18n::encoding_hint(l, encoding))
                        .aria_toggled(if is_selected {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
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
        let description = match &note {
            Some(note) => format!("{message}\n{note}"),
            None => message.clone(),
        };
        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .role(Role::Dialog)
            .aria_label(title.clone())
            .aria_description(description)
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

    /// Modal Editor Font dialog: follow/custom mode, searchable installed-font
    /// list with a fixed six-row window, size stepper, live sample preview and
    /// Cancel/Apply footer. Edits stay in `self.font_dialog` until Apply, so
    /// Cancel discards them without touching settings or open documents.
    fn render_font_dialog(
        &self,
        window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let Some(dialog) = self.font_dialog.as_ref() else {
            return div().into_any_element();
        };
        let dialog_active = self.dialog_focus.is_focused(window);
        let filter_focused = dialog
            .filter_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let custom = dialog.custom;
        let focus = dialog.focus;
        let has_font_rows = fonts::first_font_row(&dialog.rows).is_some();
        let apply_enabled = !custom || fonts::normalize_override_family(&dialog.family).is_some();
        let control_ring = |control: FontControl| -> bool {
            dialog_active
                && focus == control
                && font_control_enabled(control, custom, has_font_rows, dialog.size, apply_enabled)
        };
        let list_ring = dialog_active && focus == FontControl::FontList && has_font_rows;
        let filter_ring = custom && focus == FontControl::Filter && filter_focused;
        let follow_summary = i18n::editor_font_summary(
            l,
            &dialog.follow_family,
            dialog.follow_px.round().max(0.0) as u32,
        );

        let follow_row = div()
            .id("font-mode-follow")
            .role(Role::RadioButton)
            .aria_label(i18n::text(l, Key::SettingsFollow))
            .aria_toggled(if !dialog.custom {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_description(follow_summary.clone())
            .h(px(32.0 * s))
            .px(px(8.0 * s))
            .rounded(px(6.0 * s))
            .flex()
            .items_center()
            .gap(px(8.0 * s))
            .cursor_pointer()
            .when(!dialog.custom, |style| style.bg(p.hover))
            .hover(move |style| style.bg(p.hover))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.select_font_mode(false, window, cx);
            }))
            .child(radio_indicator(!dialog.custom, p))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .child(
                        div()
                            .text_size(px(12.5 * s))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .child(i18n::text(l, Key::SettingsFollow)),
                    )
                    .child(
                        div()
                            .text_size(px(11.0 * s))
                            .text_color(p.text_secondary)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(follow_summary),
                    ),
            );

        let custom_row = div()
            .id("font-mode-custom")
            .role(Role::RadioButton)
            .aria_label(i18n::text(l, Key::EditorFontCustom))
            .aria_toggled(if dialog.custom {
                Toggled::True
            } else {
                Toggled::False
            })
            .h(px(32.0 * s))
            .px(px(8.0 * s))
            .rounded(px(6.0 * s))
            .flex()
            .items_center()
            .gap(px(8.0 * s))
            .cursor_pointer()
            .when(dialog.custom, |style| style.bg(p.hover))
            .hover(move |style| style.bg(p.hover))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.select_font_mode(true, window, cx);
            }))
            .child(radio_indicator(dialog.custom, p))
            .child(
                div()
                    .text_size(px(12.5 * s))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text)
                    .child(i18n::text(l, Key::EditorFontCustom)),
            );

        let preview_family = if dialog.custom {
            dialog.family.clone()
        } else {
            dialog.follow_family.clone()
        };
        let preview_px = if dialog.custom {
            f32::from(dialog.size)
        } else {
            dialog.follow_px
        };
        let preview = div()
            .w_full()
            .min_h(px(76.0 * s))
            .max_h(px(132.0 * s))
            .overflow_hidden()
            .px(px(14.0 * s))
            .py(px(12.0 * s))
            .bg(p.content_bg())
            .border_1()
            .border_color(p.border)
            .rounded(px(6.0 * s))
            .child(
                div()
                    .font_family(SharedString::from(preview_family))
                    .text_size(px(preview_px))
                    .line_height(relative(1.55))
                    .text_color(p.text)
                    .child(i18n::text(l, Key::EditorFontSample)),
            );

        let mut custom_section: Option<AnyElement> = None;
        if dialog.custom {
            let filter_input = Input::new(&dialog.filter_input)
                .appearance(true)
                .bordered(true)
                .cleanable(false)
                .aria_label(i18n::text(l, Key::EditorFontSearch))
                .accessibility_id("font.filter")
                .w_full()
                .h(px(30.0 * s))
                .px(px(8.0 * s))
                .py(px(0.0))
                .rounded(px(5.0 * s))
                .bg(p.content_bg())
                .border_color(if filter_ring { p.accent } else { p.border })
                .text_color(p.text)
                .text_size(px(BASE_UI_SIZE * s));

            let mut list = div()
                .id("font-list")
                .role(Role::ListBox)
                .aria_label(i18n::text(l, Key::EditorFontFamily))
                .w_full()
                .h(px(176.0 * s))
                .flex()
                .flex_col()
                .py(px(2.0 * s))
                .bg(p.content_bg())
                .border_1()
                .border_color(if list_ring { p.accent } else { p.border })
                .rounded(px(6.0 * s))
                .overflow_hidden();
            if !has_font_rows {
                list = list
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0 * s))
                    .text_color(p.text_secondary)
                    .child(i18n::text(l, Key::EditorFontNoMatches));
            } else {
                let start = dialog.scroll_start.min(dialog.rows.len());
                let end = (start + FONT_LIST_VISIBLE_ROWS).min(dialog.rows.len());
                let current_family_row = fonts::row_for_family(&dialog.rows, &dialog.family);
                for (index, row) in dialog.rows.iter().enumerate().take(end).skip(start) {
                    match row {
                        FontListRow::RecommendedHeader | FontListRow::AllFontsHeader => {
                            let key = if matches!(row, FontListRow::RecommendedHeader) {
                                Key::EditorFontRecommended
                            } else {
                                Key::EditorFontAll
                            };
                            list = list.child(
                                div()
                                    .h(px(24.0 * s))
                                    .px(px(10.0 * s))
                                    .flex()
                                    .items_center()
                                    .text_size(px(10.5 * s))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_tertiary)
                                    .child(i18n::text(l, key)),
                            );
                        }
                        FontListRow::Font(name) => {
                            // The check mark shows the chosen family; the
                            // hover highlight reflects only `selected_row`
                            // (filter typing never highlights a different
                            // family until Enter/click/arrows commit it).
                            let is_current = current_family_row == Some(index);
                            let is_highlighted = dialog.selected_row == Some(index);
                            let row_name = name.clone();
                            let mut font_row = div()
                                .id(("font-row", index))
                                .role(Role::ListBoxOption)
                                .aria_label(name.clone())
                                .aria_selected(is_current)
                                .w_full()
                                .h(px(28.0 * s))
                                .px(px(10.0 * s))
                                .flex()
                                .items_center()
                                .gap(px(6.0 * s))
                                .cursor_pointer()
                                .when(is_highlighted, |style| style.bg(p.hover))
                                .hover(move |style| style.bg(p.hover))
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    this.select_font_row(index, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(12.0 * s))
                                        .text_color(p.text)
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .child(row_name),
                                );
                            if is_current {
                                font_row = font_row.child(
                                    svg()
                                        .path("icons/check.svg")
                                        .size(px(13.0 * s))
                                        .text_color(p.accent),
                                );
                            }
                            list = list.child(font_row);
                        }
                    }
                }
            }

            let minus = font_step_button(
                FontStepSpec {
                    id: "font-size-minus",
                    glyph: "−",
                    aria_label: i18n::text(l, Key::A11yDecreaseFontSize),
                    enabled: dialog.size > fonts::DIALOG_MIN_SIZE,
                    focused: control_ring(FontControl::SizeMinus),
                },
                p,
                cx,
                |this, window, cx| this.step_font_size(false, window, cx),
            );
            let plus = font_step_button(
                FontStepSpec {
                    id: "font-size-plus",
                    glyph: "+",
                    aria_label: i18n::text(l, Key::A11yIncreaseFontSize),
                    enabled: dialog.size < fonts::DIALOG_MAX_SIZE,
                    focused: control_ring(FontControl::SizePlus),
                },
                p,
                cx,
                |this, window, cx| this.step_font_size(true, window, cx),
            );
            let size_row = div()
                .flex()
                .items_center()
                .gap(px(8.0 * s))
                .child(minus)
                .child(
                    div()
                        .w(px(72.0 * s))
                        .flex()
                        .justify_center()
                        .text_size(px(12.5 * s))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text)
                        .child(i18n::editor_font_px(u32::from(dialog.size))),
                )
                .child(plus);

            custom_section = Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0 * s))
                    .child(font_dialog_label(
                        i18n::text(l, Key::EditorFontFamily),
                        s,
                        p,
                    ))
                    .child(filter_input)
                    .child(list)
                    .child(font_dialog_label(i18n::text(l, Key::EditorFontSize), s, p))
                    .child(size_row)
                    .into_any_element(),
            );
        }

        let cancel = styled_button(
            "font-dialog-cancel",
            i18n::text(l, Key::ButtonCancel),
            ButtonKind::Secondary,
            p,
        )
        .when(control_ring(FontControl::Cancel), |style| {
            style.shadow(focus_ring_shadows(p, s, p.card_bg()))
        })
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.cancel_dialog(window, cx);
        }));
        let apply_ring = control_ring(FontControl::Apply);
        let apply = if !apply_enabled {
            disabled_button("font-dialog-apply", i18n::text(l, Key::ButtonApply), p)
        } else {
            styled_button(
                "font-dialog-apply",
                i18n::text(l, Key::ButtonApply),
                ButtonKind::Primary,
                p,
            )
            .when(apply_ring, |style| {
                style.shadow(focus_ring_shadows(p, s, p.card_bg()))
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.apply_font_dialog(window, cx);
            }))
            .into_any_element()
        };

        let viewport_height = f32::from(window.viewport_size().height);
        let mut card = div()
            .id("dialog-card")
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.dialog_focus)
            .role(Role::Dialog)
            .aria_label(i18n::text(l, Key::EditorFontTitle))
            .aria_description(i18n::text(l, Key::EditorFontScopeNote))
            // Left/Right change the font mode on key-down only while the card
            // itself holds focus (the filter field keeps its own typing and
            // arrow behavior when it owns focus). Tab/Shift+Tab are key
            // bindings on DIALOG_CONTEXT; single-line input propagates Tab, so
            // they reach the dialog even while the filter field is focused.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() || !this.dialog_focus.is_focused(window) {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "left" => {
                        cx.stop_propagation();
                        this.select_font_mode(false, window, cx);
                    }
                    "right" => {
                        cx.stop_propagation();
                        this.select_font_mode(true, window, cx);
                    }
                    _ => {}
                }
            }))
            // Space activates the virtually focused control on key-up, not
            // key-down: Cancel/Apply return focus to the editor, so a key-down
            // activation would let the following Space WM_CHAR land there as
            // U+0020. While the non-text card holds focus the character is
            // discarded; the key-up handler also re-checks that this dialog is
            // still open, so a release after Escape/dismissal is ignored.
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, window, cx| {
                if event.keystroke.modifiers.modified()
                    || event.keystroke.key != "space"
                    || !this.dialog_focus.is_focused(window)
                    || !matches!(this.dialog, Some(Dialog::EditorFont))
                {
                    return;
                }
                cx.stop_propagation();
                this.activate_font_focused(window, cx);
            }))
            .occlude()
            .w(px(560.0 * s))
            .max_h(px((viewport_height - 48.0 * s).max(180.0 * s)))
            .overflow_y_scroll()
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
            .gap(px(10.0 * s))
            .text_color(p.text)
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(16.0 * s))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(i18n::text(l, Key::EditorFontTitle)),
            )
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .text_size(px(12.5 * s))
                    .line_height(relative(1.4))
                    .text_color(p.text_secondary)
                    .child(i18n::text(l, Key::EditorFontScopeNote)),
            )
            .child(follow_row)
            .child(custom_row);
        if let Some(section) = custom_section {
            card = card.child(section);
        }
        card = card
            .child(font_dialog_label(
                i18n::text(l, Key::EditorFontPreview),
                s,
                p,
            ))
            .child(preview)
            .child(div().flex_shrink_0().h(px(2.0 * s)))
            .child(dialog_buttons(vec![cancel.into_any_element(), apply]));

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

/// Small section label used inside the Editor Font dialog.
fn font_dialog_label(label: &'static str, s: f32, p: Palette) -> AnyElement {
    div()
        .text_size(px(12.0 * s))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_secondary)
        .child(label)
        .into_any_element()
}

/// Render inputs for one Editor Font size stepper button.
struct FontStepSpec {
    id: &'static str,
    glyph: &'static str,
    aria_label: &'static str,
    enabled: bool,
    focused: bool,
}

/// 28×s stepper button used by the Editor Font dialog's size control.
fn font_step_button(
    spec: FontStepSpec,
    p: Palette,
    cx: &mut Context<Editor>,
    on_click: impl Fn(&mut Editor, &mut Window, &mut Context<Editor>) + 'static,
) -> AnyElement {
    let FontStepSpec {
        id,
        glyph,
        aria_label,
        enabled,
        focused,
    } = spec;
    let s = p.scale;
    let mut button = div()
        .id(id)
        .role(Role::Button)
        .aria_label(aria_label)
        .size(px(28.0 * s))
        .rounded(px(5.0 * s))
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .text_size(px(14.0 * s))
        .font_weight(FontWeight::MEDIUM)
        .child(glyph);
    if enabled {
        button = button
            .when(focused, |style| {
                style.shadow(focus_ring_shadows(p, s, p.card_bg()))
            })
            .bg(p.hover)
            .text_color(p.text)
            .cursor_pointer()
            .hover(move |style| style.bg(p.pressed))
            .active(move |style| style.bg(p.pressed))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
            }));
    } else {
        button = button.bg(p.hover).text_color(p.text_tertiary);
    }
    button.into_any_element()
}

/// Paints the visible line numbers from the active editor's current layout.
///
/// Numbers are drawn beside `TextareaState` from its public layout data rather
/// than by switching to the engine's code-editor mode, which cannot disable
/// its code-editor editing behavior (Enter auto-indent, visual-line Home/End;
/// see the M5.1 architecture note). The canvas paints after the editor's
/// prepaint has refreshed the state for this frame, so numbers follow scroll,
/// soft wrap, scaling and active-line changes without a frame of lag.
struct GutterPainter {
    editor: Entity<TextareaState>,
    family: SharedString,
    font_size: Pixels,
    scale: f32,
    normal_color: Hsla,
    active_color: Hsla,
}

impl GutterPainter {
    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some((labels, line_height, line_height_f64, origin_y, scroll_y)) = ({
            let state = self.editor.read(cx);
            let Some(line_height) = state.line_height() else {
                return;
            };
            let Some(text_bounds) = state.text_bounds() else {
                return;
            };
            let line_height_f64 = f64::from(f32::from(line_height));
            let scroll_y = state.scroll_y_f64();
            let display_map = state.display_map();
            let visible_rows = gutter::visible_row_span(
                scroll_y,
                line_height_f64,
                f64::from(f32::from(text_bounds.size.height)),
                display_map.display_row_count(),
                1,
            );
            if visible_rows.is_empty() {
                return;
            }
            let cursor_line = state.text().offset_to_point(state.cursor()).row;
            let labels = gutter::row_labels(
                visible_rows,
                |row| display_map.display_row_to_buffer_line(row),
                |line| {
                    display_map
                        .buffer_line_to_display_row_range(line)
                        .map(|range| range.start)
                },
                cursor_line,
            );
            Some((
                labels,
                line_height,
                line_height_f64,
                text_bounds.origin.y,
                scroll_y,
            ))
        }) else {
            return;
        };
        let gutter_width = f32::from(bounds.size.width);
        for label in labels {
            let active = label.active;
            let text: SharedString = label.line_number.to_string().into();
            let mut text_font = font(self.family.as_ref());
            text_font.weight = if active {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            };
            let run = TextRun {
                len: text.len(),
                font: text_font,
                color: if active {
                    self.active_color
                } else {
                    self.normal_color
                },
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = window
                .text_system()
                .shape_line(text, self.font_size, &[run], None);
            let x = bounds.origin.x
                + px(gutter::label_offset_x(
                    gutter_width,
                    self.scale,
                    f32::from(shaped.width),
                ));
            let y = origin_y + px((label.display_row as f64 * line_height_f64 + scroll_y) as f32);
            if y + line_height <= bounds.origin.y || y >= bounds.origin.y + bounds.size.height {
                continue;
            }
            let _ = shaped.paint(point(x, y), line_height, TextAlign::Left, None, window, cx);
        }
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
            .on_action(cx.listener(Self::on_dialog_delete))
            .on_action(cx.listener(Self::on_dialog_delete_confirm))
            .on_action(cx.listener(Self::on_dialog_focus_next))
            .on_action(cx.listener(Self::on_dialog_focus_prev))
            .on_action(cx.listener(Self::on_refresh_recovery_manager))
            .on_action(cx.listener(Self::on_toggle_menu_bar))
            .on_action(cx.listener(Self::on_menu_up))
            .on_action(cx.listener(Self::on_menu_down))
            .on_action(cx.listener(Self::on_menu_left))
            .on_action(cx.listener(Self::on_menu_right))
            .on_action(cx.listener(Self::on_menu_activate))
            .on_action(cx.listener(Self::on_open_find))
            .on_action(cx.listener(Self::on_open_replace))
            .on_action(cx.listener(Self::on_find_next))
            .on_action(cx.listener(Self::on_find_previous))
            .on_action(cx.listener(Self::on_find_focus_next))
            .on_action(cx.listener(Self::on_find_focus_previous))
            .on_action(cx.listener(Self::on_find_activate))
            .on_action(cx.listener(Self::on_find_toggle_up))
            .on_action(cx.listener(Self::on_find_toggle_down))
            .on_action(cx.listener(Self::on_dismiss_menu))
            // Drop-only file drop target (no hover overlay: GPUI's Windows OLE
            // hover/exit events are not live-verified). Dropped paths are
            // classified in `handle_dropped_paths`; folders are skipped with a
            // notice and files open through the normal tab queue.
            .on_drop::<gpui::ExternalPaths>(cx.listener(
                |this, paths: &gpui::ExternalPaths, window, cx| {
                    this.handle_dropped_paths(paths.paths(), window, cx);
                },
            ))
            .child(self.render_titlebar(window, p, &layout, cx))
            .child(self.render_tab_strip(window, p, cx));
        let find_panel_open =
            self.active_find_open() && self.active_tab().is_some_and(|tab| tab.load.is_none());
        let mut root = root;
        if self.session_notice.is_some() {
            root = root.child(self.render_session_notice(p, cx));
        }
        if find_panel_open {
            root = root.child(self.render_find_panel(window, p, cx));
        }
        let root = root
            .child(self.render_editor(window, p, cx))
            .child(self.render_statusbar(p, cx));

        let root = if let Some(kind) = self.open_menu {
            root.child(self.render_menu_overlay(kind, p, &layout, window, cx))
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

/// Two-layer focus indicator drawn just outside a virtually focused dialog
/// control without changing layout: a 2×s accent ring separated from the
/// control by a 2×s gap in `surface` (the dialog or list colour behind it).
///
/// GPUI paints drop shadows in array order behind the element background
/// (`Window::paint_drop_shadows`), so the wider accent shadow is listed first
/// and the surface-coloured shadow second: the second shadow covers the accent
/// inside the control and in the 2×s gap. This keeps the ring visible on both
/// translucent secondary fills (which previously let the accent shadow fill
/// the whole button) and opaque accent primary fills (where a same-colour ring
/// alone merged into the button). `surface` must be the colour actually
/// painted beneath the control so the gap reads as a clean cut-out.
fn focus_ring_shadows(p: Palette, s: f32, surface: Hsla) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: p.accent,
            offset: gpui::point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(4.0 * s),
            inset: false,
        },
        BoxShadow {
            color: surface,
            offset: gpui::point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0 * s),
            inset: false,
        },
    ]
}

/// Disabled primary button: neutral shell, tertiary text, no hover or click.
fn disabled_button(id: &'static str, label: impl Into<SharedString>, p: Palette) -> AnyElement {
    let s = p.scale;
    let label: SharedString = label.into();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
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
        .child(label)
        .into_any_element()
}

/// 28×s checkbox toggle with a 16×s check box for the find panel. The accent
/// focus border is drawn while the control has virtual focus.
fn find_toggle_button(
    id: &'static str,
    label: &'static str,
    active: bool,
    ring: bool,
    p: Palette,
    cx: &mut Context<Editor>,
    on_click: impl Fn(&mut Editor, &mut Window, &mut Context<Editor>) + 'static,
) -> AnyElement {
    let s = p.scale;
    let aria_label = label;
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(aria_label)
        .aria_toggled(if active {
            Toggled::True
        } else {
            Toggled::False
        })
        .min_h(px(28.0 * s))
        .px(px(6.0 * s))
        .py(px(3.0 * s))
        .rounded(px(5.0 * s))
        .border_1()
        .border_color(if ring { p.accent } else { p.card_bg() })
        .flex()
        .items_center()
        .gap(px(6.0 * s))
        .flex_shrink(1.0)
        .min_w_0()
        .cursor_pointer()
        .hover(move |style| style.bg(p.hover))
        .active(move |style| style.bg(p.pressed))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            on_click(this, window, cx);
        }))
        .child(
            div()
                .size(px(16.0 * s))
                .rounded(px(4.0 * s))
                .border_1()
                .border_color(if active { p.accent } else { p.border })
                .bg(if active { p.accent } else { p.content_bg() })
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .when(active, |style| {
                    style.child(
                        svg()
                            .path("icons/check.svg")
                            .size(px(11.0 * s))
                            .text_color(p.accent_text),
                    )
                }),
        )
        .child(
            div()
                .min_w_0()
                .text_size(px(12.0 * s))
                .text_color(p.text)
                .child(label),
        )
        .into_any_element()
}

/// Visual state of a find panel icon button.
#[derive(Clone, Copy)]
struct FindIconStyle {
    enabled: bool,
    close: bool,
    ring: bool,
}

/// 28×s icon button for the find panel: previous/next match or close.
fn find_icon_button(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    style: FindIconStyle,
    p: Palette,
    cx: &mut Context<Editor>,
    on_click: impl Fn(&mut Editor, &mut Window, &mut Context<Editor>) + 'static,
) -> AnyElement {
    let s = p.scale;
    let icon_color = if style.enabled {
        p.text_secondary
    } else {
        p.text_tertiary
    };
    let close = style.close;
    // Disabled buttons keep the tertiary icon colour and get no hover styling.
    let icon_element = if style.enabled {
        svg()
            .path(icon)
            .size(px(12.0 * s))
            .text_color(icon_color)
            .group_hover(id, move |style_ref| {
                style_ref.text_color(if close { p.close_text } else { p.text })
            })
            .into_any_element()
    } else {
        svg()
            .path(icon)
            .size(px(12.0 * s))
            .text_color(icon_color)
            .into_any_element()
    };
    let mut button = div()
        .id(id)
        .group(id)
        .role(Role::Button)
        .aria_label(label)
        .size(px(28.0 * s))
        .rounded(px(5.0 * s))
        .border_1()
        .border_color(if style.ring { p.accent } else { p.card_bg() })
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon_element);
    if style.enabled {
        button = button.cursor_pointer().on_click(cx.listener(
            move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
            },
        ));
        button = if style.close {
            button
                .hover(move |style| style.bg(p.close_hover))
                .active(move |style| style.bg(p.close_pressed))
        } else {
            button
                .hover(move |style| style.bg(p.hover))
                .active(move |style| style.bg(p.pressed))
        };
    }
    button.into_any_element()
}

/// Small 28×s secondary button used for Replace and Replace All.
fn find_small_button(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    ring: bool,
    p: Palette,
    cx: &mut Context<Editor>,
    on_click: impl Fn(&mut Editor, &mut Window, &mut Context<Editor>) + 'static,
) -> AnyElement {
    let s = p.scale;
    let mut button = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .min_h(px(28.0 * s))
        .px(px(10.0 * s))
        .py(px(3.0 * s))
        .rounded(px(5.0 * s))
        .border_1()
        .border_color(if ring { p.accent } else { p.border })
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink(1.0)
        .min_w_0()
        .text_size(px(12.0 * s))
        .font_weight(FontWeight::MEDIUM)
        .text_align(TextAlign::Center)
        .child(label);
    if enabled {
        button = button
            .bg(p.hover)
            .text_color(p.text)
            .cursor_pointer()
            .hover(move |style| style.bg(p.pressed))
            .active(move |style| style.bg(p.pressed))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
            }));
    } else {
        button = button.bg(p.hover).text_color(p.text_tertiary);
    }
    button.into_any_element()
}

/// 28×s small neutral button used inside dialog rows (Restore / Delete).
/// Disabled buttons keep the neutral shell and tertiary text with no hover.
fn small_dialog_button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
    p: Palette,
) -> Stateful<gpui::Div> {
    let s = p.scale;
    let label: SharedString = label.into();
    let base = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .h(px(28.0 * s))
        .px(px(10.0 * s))
        .rounded(px(5.0 * s))
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(12.0 * s))
        .font_weight(FontWeight::MEDIUM)
        .child(label);
    if enabled {
        base.bg(p.hover)
            .text_color(p.text)
            .cursor_pointer()
            .hover(move |style| style.bg(p.pressed))
            .active(move |style| style.bg(p.pressed))
    } else {
        base.bg(p.hover).text_color(p.text_tertiary)
    }
}

/// 32×s danger button for the final snapshot deletion confirmation.
fn danger_button(
    id: &'static str,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<gpui::Div> {
    let s = p.scale;
    let label: SharedString = label.into();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .h(px(32.0 * s))
        .px(px(14.0 * s))
        .rounded(px(6.0 * s))
        .border_1()
        .border_color(p.danger)
        .bg(p.danger)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .text_size(px(BASE_UI_SIZE * s))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.close_text)
        .hover(move |style| style.bg(p.close_pressed).border_color(p.close_pressed))
        .active(move |style| style.bg(p.close_pressed).border_color(p.close_pressed))
        .child(label)
}

fn styled_button(
    id: &'static str,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    p: Palette,
) -> Stateful<gpui::Div> {
    let s = p.scale;
    let label: SharedString = label.into();
    let base = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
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
        .child(label);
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
