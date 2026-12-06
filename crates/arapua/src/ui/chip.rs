//! Chip de contexto: um ícone e um texto curto (worktree, branch, contador).

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use crate::{
    theme,
    ui::icon::{IconName, icon},
};

/// Chip discreto da barra de título.
pub fn chip(name: IconName, text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .text_color(rgb(theme::TEXT_MUTED))
        .child(icon(name, theme::ICON_SIZE_SM, rgb(theme::TEXT_MUTED)))
        .child(text.into())
}

/// Separador entre chips (`/` na barra de título).
pub fn separator() -> impl IntoElement {
    div()
        .px(px(2.0))
        .text_sm()
        .text_color(rgb(theme::BORDER))
        .child("/")
}
