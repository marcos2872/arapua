//! Título de seção, rótulo de campo e dica — os textos pequenos que toda tela repete.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::theme::{self, Palette};

/// Título de uma seção/coluna (texto principal, pequeno).
pub fn titulo(palette: &Palette, texto: impl Into<SharedString>) -> impl IntoElement {
    let palette = *palette;
    div()
        .text_sm()
        .text_color(rgb(palette.text))
        .child(texto.into())
}

/// Título com o trilho âmbar à esquerda: assinatura da identidade em overlays e seções.
pub fn titulo_marcado(palette: &Palette, texto: impl Into<SharedString>) -> gpui::Div {
    let palette = *palette;
    div()
        .flex()
        .items_center()
        .gap(px(theme::SPACE_S))
        .child(
            div()
                .flex_none()
                .w(px(2.0))
                .h(px(theme::SPACE_M))
                .rounded(px(theme::RADIUS_SM / 2.0))
                .bg(rgb(palette.accent)),
        )
        .child(titulo(&palette, texto))
}

/// Rótulo acima de um controle (cinza, bem pequeno).
pub fn rotulo(palette: &Palette, texto: impl Into<SharedString>) -> impl IntoElement {
    let palette = *palette;
    div()
        .text_xs()
        .text_color(rgb(palette.text_muted))
        .child(texto.into())
}

/// Dica abaixo de um controle.
pub fn dica(palette: &Palette, texto: impl Into<SharedString>) -> impl IntoElement {
    rotulo(palette, texto)
}

/// Linha separando grupos de uma coluna.
pub fn separador(palette: &Palette) -> impl IntoElement {
    let palette = *palette;
    div()
        .my(px(theme::SPACE_XS))
        .h(px(1.0))
        .bg(rgb(palette.divider))
}
