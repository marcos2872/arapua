//! Barra de status: a linha fina embaixo da janela.

use gpui::{
    App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::button::{Button, Tamanho, Variante},
};

/// Desenha a barra de status com a mensagem atual e, à direita, a medição de quadro.
pub fn status_bar(
    palette: &Palette,
    message: impl Into<SharedString>,
    usage: Option<(String, u32)>,
    frame: Option<(String, u32)>,
) -> impl IntoElement {
    let palette = *palette;

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .h(px(theme::STATUS_BAR_HEIGHT))
        .px_3()
        .flex_none()
        .bg(rgb(palette.surface))
        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
        .text_xs()
        .text_color(rgb(palette.text_muted))
        .border_t_1()
        .border_color(rgb(palette.divider))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .whitespace_nowrap()
                .child(message.into()),
        )
        .children(usage.map(|(texto, cor)| {
            div()
                .flex_none()
                .text_color(rgb(cor))
                .child(SharedString::from(texto))
        }))
        .children(frame.map(|(texto, cor)| {
            div()
                .flex_none()
                .text_color(rgb(cor))
                .child(SharedString::from(texto))
        }))
}

/// Faixa de erro global, com o texto inteiro e ações para copiar e dispensar.
pub fn error_banner(
    palette: &Palette,
    message: impl Into<SharedString>,
    on_copy: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_S))
        .px(px(theme::SPACE_M))
        .py(px(theme::SPACE_XS))
        .flex_none()
        .bg(rgb(palette.surface))
        .border_l_2()
        .border_color(rgb(palette.danger))
        .child(
            div()
                .flex_none()
                .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                .text_xs()
                .text_color(rgb(palette.danger))
                .child("erro"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .text_xs()
                .text_color(rgb(palette.text))
                .child(message.into()),
        )
        .child(
            Button::new(&palette, "erro-copiar", "copiar", Variante::Ghost)
                .size(Tamanho::Sm)
                .on_click(on_copy)
                .render(),
        )
        .child(
            Button::new(&palette, "erro-fechar", "fechar", Variante::Ghost)
                .size(Tamanho::Sm)
                .on_click(on_close)
                .render(),
        )
}
