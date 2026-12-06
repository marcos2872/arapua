//! Chip de contexto: um ícone e um texto curto (worktree, branch, contador).

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::{
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// Chip discreto da barra de título.
pub fn chip(palette: &Palette, name: IconName, text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .text_color(rgb(palette.text_muted))
        .child(icon(name, theme::ICON_SIZE_SM, rgb(palette.text_muted)))
        .child(text.into())
}

/// Separador entre chips (`/` na barra de título).
pub fn separator(palette: &Palette) -> impl IntoElement {
    div()
        .px(px(2.0))
        .text_sm()
        .text_color(rgb(palette.border))
        .child("/")
}
