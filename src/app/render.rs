//! Rendering for the main window: title bar, editor, status bar, menus and dialogs.

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Context, FontWeight, IntoElement, MouseButton,
    ParentElement, Pixels, Render, SharedString, Stateful, Styled, Window, WindowControlArea, div,
    font, prelude::*, px, relative, rgb, svg,
};
use gpui_component::input::Textarea;

use crate::file_io::ConflictKind;
use crate::i18n::{self, Key};
use crate::theme::Palette;

use super::{
    APP_NAME, BASE_EDITOR_SIZE, BASE_UI_SIZE, ButtonKind, CAPTION_BUTTON_WIDTH, DIALOG_CONTEXT,
    Dialog, Editor, MenuKind, MenuRow, ROOT_CONTEXT, RecoveryDialogError, STATUSBAR_HEIGHT,
    TOPBAR_HEIGHT,
};

impl Editor {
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

        let title_text = self.document_display_name();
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
            .when(self.modified, |style| {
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

    fn render_statusbar(&self, p: Palette, cx: &App) -> AnyElement {
        let s = p.scale;
        let l = self.language;
        let path_label = self.document.path.as_ref().map_or_else(
            || i18n::text(l, Key::NewDocument).to_string(),
            |path| path.display().to_string(),
        );
        let position = self.editor.read(cx).cursor_position();
        let cursor_label = i18n::cursor_label(
            l,
            position.line as usize + 1,
            position.character as usize + 1,
        );
        let (state_label, state_color) = if self.modified {
            (i18n::text(l, Key::StateModified), p.accent)
        } else if self.document.path.is_some() {
            (i18n::text(l, Key::StateSaved), p.text_secondary)
        } else {
            (i18n::text(l, Key::StateClean), p.text_secondary)
        };
        let recovery_label = if self.modified && self.recovery.write_failed {
            Some(i18n::text(l, Key::RecoveryStatusFailed))
        } else if self.recovery.cleanup_failed || self.recovery.stale_cleanup_failed {
            Some(i18n::text(l, Key::RecoveryCleanupFailed))
        } else {
            None
        };
        let separator = || {
            div()
                .w(px(1.0))
                .h(px(12.0 * s))
                .bg(p.border)
                .flex_shrink_0()
        };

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
                    .whitespace_nowrap()
                    .child(self.document.encoding.label()),
            )
            .child(separator())
            .child(
                div()
                    .whitespace_nowrap()
                    .child(self.document.line_ending.label()),
            )
            .child(separator());
        if let Some(label) = recovery_label {
            bar = bar
                .child(div().whitespace_nowrap().text_color(p.danger).child(label))
                .child(separator());
        }
        bar.child(
            div()
                .whitespace_nowrap()
                .text_color(state_color)
                .when(self.modified, |style| style.font_weight(FontWeight::MEDIUM))
                .child(state_label),
        )
        .into_any_element()
    }

    fn render_editor(&self, p: Palette) -> AnyElement {
        let s = p.scale;
        div()
            .id("editor-host")
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .overflow_hidden()
            .bg(p.content_bg())
            .child(
                Textarea::new(&self.editor)
                    .appearance(false)
                    .bordered(false)
                    .size_full()
                    .font_family(self.fonts.mono.clone())
                    .text_size(px(BASE_EDITOR_SIZE * s))
                    .line_height(relative(1.55))
                    .px(px(8.0 * s))
                    .py(px(6.0 * s)),
            )
            .into_any_element()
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

    fn render_dialog(&self, dialog: Dialog, p: Palette, cx: &mut Context<Self>) -> AnyElement {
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
            Dialog::Unsaved { action } => {
                let name = self.document_display_name();
                let cancel = btn(
                    "dialog-unsaved-cancel",
                    Key::ButtonCancel,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.cancel_dialog(window, cx);
                }));
                let discard_action = action.clone();
                let discard = btn(
                    "dialog-unsaved-discard",
                    Key::ButtonDontSave,
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.unsaved_discard(discard_action.clone(), window, cx);
                }));
                let save = btn("dialog-unsaved-save", Key::ButtonSave, ButtonKind::Primary)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.unsaved_save(action.clone(), window, cx);
                    }));
                (
                    i18n::unsaved_title(l, &name),
                    i18n::unsaved_message(l, self.recovery.write_failed),
                    None,
                    dialog_buttons(vec![
                        cancel.into_any_element(),
                        discard.into_any_element(),
                        save.into_any_element(),
                    ]),
                )
            }
            Dialog::Conflict {
                path,
                kind,
                continuation,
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
                                overwrite_path.clone(),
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
                let error_note = self.recovery.offered_error.map(|error| match error {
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
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::dialog_confirm))
            .on_action(cx.listener(Self::dialog_cancel))
            .on_action(cx.listener(Self::on_dismiss_menu))
            .child(self.render_titlebar(window, p, &layout, cx))
            .child(self.render_editor(p))
            .child(self.render_statusbar(p, cx));

        let root = if let Some(kind) = self.open_menu {
            root.child(self.render_menu_overlay(kind, p, &layout, cx))
        } else {
            root
        };

        if let Some(dialog) = self.dialog.clone() {
            root.child(self.render_dialog(dialog, p, cx))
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
        .justify_end()
        .gap(px(8.0))
        .children(buttons)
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
