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
        .bg(rgb(palette.border))
}
