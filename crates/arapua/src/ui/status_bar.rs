//! Barra de status: a linha fina embaixo da janela.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::theme;

/// Desenha a barra de status com a mensagem atual.
pub fn status_bar(message: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::STATUS_BAR_HEIGHT))
        .px_3()
        .flex_none()
        .text_xs()
        .text_color(rgb(theme::TEXT_MUTED))
        .border_t_1()
        .border_color(rgb(theme::BORDER))
        .child(message.into())
}
