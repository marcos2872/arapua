//! Uma aba do strip.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        tooltip,
    },
};

/// Aba com título e botão de fechar.
///
/// `key` identifica a aba para o `ElementId`; os callbacks carregam a ação de verdade.
pub fn tab(
    palette: &Palette,
    key: u64,
    title: impl Into<SharedString>,
    close_hint: impl Into<SharedString>,
    selected: bool,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let background = if selected {
        rgb(palette.surface)
    } else {
        rgb(palette.background)
    };
    let text_color = if selected {
        rgb(palette.text)
    } else {
        rgb(palette.text_muted)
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
            rgb(palette.accent)
        } else {
            rgb(palette.border)
        })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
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
                .text_color(rgb(palette.text_muted))
                .hover(|style| {
                    style
                        .bg(rgb(palette.surface_hover))
                        .text_color(rgb(palette.text))
                })
                .cursor_pointer()
                .child(icon(IconName::Close, 10.0, rgb(palette.text_muted)))
                .tooltip(tooltip::hint(close_hint, *palette))
                .on_click(on_close),
        )
}
