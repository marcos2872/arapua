//! Barra de status: a linha fina embaixo da janela.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::theme::{self, Palette};

/// Desenha a barra de status com a mensagem atual.
pub fn status_bar(palette: &Palette, message: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::STATUS_BAR_HEIGHT))
        .px_3()
        .flex_none()
        .text_xs()
        .text_color(rgb(palette.text_muted))
        .border_t_1()
        .border_color(rgb(palette.border))
        .child(message.into())
}
