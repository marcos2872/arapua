//! Uma aba do strip.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme,
    ui::icon::{IconName, icon},
};

/// Aba com título e botão de fechar.
///
/// `key` identifica a aba para o `ElementId`; os callbacks carregam a ação de verdade.
pub fn tab(
    key: u64,
    title: impl Into<SharedString>,
    selected: bool,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let background = if selected {
        rgb(theme::SURFACE)
    } else {
        rgb(theme::BACKGROUND)
    };
    let text_color = if selected {
        rgb(theme::TEXT)
    } else {
        rgb(theme::TEXT_MUTED)
    };

    div()
        .id(ElementId::Name(format!("tab-{key}").into()))
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h_full()
        .px_3()
        .bg(background)
        .text_sm()
        .text_color(text_color)
        .border_t_1()
        .border_color(if selected {
            rgb(theme::ACCENT)
        } else {
            rgb(theme::BORDER)
        })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::SURFACE_HOVER)))
        .on_click(on_select)
        .child(title.into())
        .child(
            div()
                .id(ElementId::Name(format!("tab-close-{key}").into()))
                .flex()
                .items_center()
                .justify_center()
                .size(px(16.0))
                .rounded(px(theme::RADIUS_SM))
                .text_color(rgb(theme::TEXT_MUTED))
                .hover(|style| {
                    style
                        .bg(rgb(theme::SURFACE_HOVER))
                        .text_color(rgb(theme::TEXT))
                })
                .cursor_pointer()
                .child(icon(IconName::Close, 10.0, rgb(theme::TEXT_MUTED)))
                .on_click(on_close),
        )
}
