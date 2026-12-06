//! Barra de título (decoração do lado do cliente).
//!
//! Esquerda: menu, nome do app e o contexto do worktree/branch ativo. Direita: os controles da
//! janela. É a barra do `specs/001-arapua/02-interface-e-aparencia.md` §1.1, ainda sem as ações
//! do menu.

use gpui::{
    App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div, px, rgb,
};

use crate::{
    theme,
    ui::{
        chip::{chip, separator},
        icon::IconName,
        icon_button::icon_button,
    },
};

/// Conteúdo textual da barra.
#[derive(Debug, Clone)]
pub struct TitleBarProps {
    /// Nome do app.
    pub app_name: SharedString,
    /// Worktree ativo (esquerda do separador).
    pub worktree: SharedString,
    /// Branch do worktree ativo.
    pub branch: SharedString,
    /// Janela está maximizada (troca o ícone de maximizar).
    pub maximized: bool,
}

impl TitleBarProps {
    /// Constrói a barra com os valores do app e o contexto do worktree.
    pub fn new(app_name: &str, worktree: &str, branch: &str, maximized: bool) -> Self {
        Self {
            app_name: app_name.to_owned().into(),
            worktree: worktree.to_owned().into(),
            branch: branch.to_owned().into(),
            maximized,
        }
    }
}

/// Desenha a barra de título.
pub fn title_bar(
    props: TitleBarProps,
    on_menu_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let maximize_icon = if props.maximized {
        IconName::Restore
    } else {
        IconName::Maximize
    };

    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::TITLE_BAR_HEIGHT))
        .px_2()
        .gap_2()
        .flex_none()
        .bg(rgb(theme::SURFACE))
        .border_b_1()
        .border_color(rgb(theme::BORDER))
        .child(icon_button("title-bar-menu", IconName::Menu, on_menu_click))
        .child(
            div()
                .text_sm()
                .text_color(rgb(theme::TEXT))
                .child(props.app_name),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(chip(IconName::Worktree, props.worktree))
                .child(separator())
                .child(chip(IconName::Branch, props.branch)),
        )
        .child(div().flex_1())
        .child(icon_button(
            "title-bar-minimize",
            IconName::Minimize,
            |_, window, _| {
                window.minimize_window();
            },
        ))
        .child(icon_button(
            "title-bar-maximize",
            maximize_icon,
            |_, window, _| {
                window.zoom_window();
            },
        ))
        .child(icon_button(
            "title-bar-close",
            IconName::Close,
            |_, window, _| {
                window.remove_window();
            },
        ))
}
