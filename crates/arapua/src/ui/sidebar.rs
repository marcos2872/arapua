//! Sidebar de repositórios e worktrees.
//!
//! Por enquanto só o cabeçalho e o estado vazio; as seções (pinned, ativas, arquivadas) e a lista
//! virtualizada entram com o estado de verdade (`specs/001-arapua/02-interface-e-aparencia.md` §2).

use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::theme;

/// Desenha a sidebar.
pub fn sidebar() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(theme::SIDEBAR_WIDTH))
        .h_full()
        .gap_1()
        .px_3()
        .py_3()
        .bg(rgb(theme::SURFACE))
        .border_r_1()
        .border_color(rgb(theme::BORDER))
        .child(
            div()
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("worktrees"),
        )
        .child(
            div()
                .mt_2()
                .text_sm()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("nenhuma worktree ainda"),
        )
}
