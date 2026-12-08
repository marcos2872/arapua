//! Barra de título (decoração do lado do cliente).
//!
//! Esquerda: menu, nome do app e — **só com um worktree ativo** — o contexto de worktree/branch.
//! Direita: os controles da janela. É a barra do `specs/001-arapua/02-interface-e-aparencia.md`
//! §1.1, ainda sem as ações do menu.

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::IconName,
        kit::chip::{chip, separador},
        kit::icon_button::icon_button,
    },
};

/// Contexto do worktree ativo: o que aparece no meio da barra.
#[derive(Debug, Clone)]
pub struct WorktreeContext {
    /// Worktree ativo.
    pub worktree: SharedString,
    /// Branch do worktree ativo.
    pub branch: SharedString,
}

impl WorktreeContext {
    /// Contexto com worktree e branch.
    pub fn new(worktree: &str, branch: &str) -> Self {
        Self {
            worktree: worktree.to_owned().into(),
            branch: branch.to_owned().into(),
        }
    }
}

/// Conteúdo textual da barra.
pub struct TitleBarProps {
    /// Nome do app.
    pub app_name: SharedString,
    /// Worktree ativo, quando existe um.
    pub context: Option<WorktreeContext>,
    /// Janela está maximizada (troca o ícone de maximizar).
    pub maximized: bool,
    /// Ações à direita, antes dos controles da janela (o botão de rodar comando).
    pub actions: Option<AnyElement>,
}

impl std::fmt::Debug for TitleBarProps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TitleBarProps")
            .field("app_name", &self.app_name)
            .field("context", &self.context)
            .field("maximized", &self.maximized)
            .field("actions", &self.actions.is_some())
            .finish()
    }
}

impl TitleBarProps {
    /// Barra sem projeto aberto: só o nome do app.
    pub fn new(app_name: &str) -> Self {
        Self {
            app_name: app_name.to_owned().into(),
            context: None,
            maximized: false,
            actions: None,
        }
    }

    /// Mostra o contexto de worktree/branch na barra.
    pub fn with_context(mut self, context: WorktreeContext) -> Self {
        self.context = Some(context);
        self
    }
}

/// Desenha a barra de título.
pub fn title_bar(
    palette: &Palette,
    props: TitleBarProps,
    on_menu_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let maximize_icon = if props.maximized {
        IconName::Restore
    } else {
        IconName::Maximize
    };

    let mut bar = div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::TITLE_BAR_HEIGHT))
        .px_2()
        .gap_2()
        .flex_none()
        .bg(rgb(palette.surface))
        .border_b_1()
        .border_color(rgb(palette.border))
        // Arrastar a janela pela barra; os botões consomem o mousedown antes.
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
        .child(icon_button(
            palette,
            "title-bar-menu",
            IconName::Menu,
            on_menu_click,
        ))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .child(props.app_name),
        );

    if let Some(context) = props.context {
        bar = bar.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .child(chip(palette, IconName::Worktree, context.worktree))
                .child(separador(palette))
                .child(chip(palette, IconName::Branch, context.branch)),
        );
    }

    bar = bar.child(div().flex_1());

    if let Some(actions) = props.actions {
        bar = bar.child(actions);
    }

    bar.child(icon_button(
        palette,
        "title-bar-minimize",
        IconName::Minimize,
        |_, window, _| window.minimize_window(),
    ))
    .child(icon_button(
        palette,
        "title-bar-maximize",
        maximize_icon,
        |_, window, _| window.zoom_window(),
    ))
    .child(icon_button(
        palette,
        "title-bar-close",
        IconName::Close,
        |_, window, _| window.remove_window(),
    ))
}
