//! Barra de status: a linha fina embaixo da janela.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::theme::{self, Palette};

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
        .text_xs()
        .text_color(rgb(palette.text_muted))
        .border_t_1()
        .border_color(rgb(palette.border))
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
