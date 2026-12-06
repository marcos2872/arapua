//! Janela principal e view raiz.
//!
//! Por enquanto entrega só o esqueleto de três regiões — sidebar, área de detalhe e barra de
//! status — para que as próximas fases (`specs/001-arapua/06-porte-e-stack.md` §6) tenham onde
//! encaixar sem reorganizar a árvore de views.

use gpui::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement, Render, Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};

use crate::theme;

/// View raiz da janela principal.
#[derive(Debug)]
pub struct Root;

impl Root {
    /// Cria a view raiz.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BACKGROUND))
            .text_color(rgb(theme::TEXT))
            .child(self.content())
            .child(self.status_bar())
    }
}

impl Root {
    fn content(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .flex_1()
            .min_h(px(0.))
            .child(self.sidebar())
            .child(self.detail())
    }

    fn sidebar(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(theme::SIDEBAR_WIDTH))
            .h_full()
            .gap_1()
            .px_3()
            .py_3()
            .bg(rgb(theme::SURFACE))
            .border_r_1()
            .border_color(rgb(theme::BORDER))
            .child(label("worktrees"))
            .child(
                div()
                    .mt_2()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("nenhuma worktree ainda"),
            )
    }

    fn detail(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .items_center()
            .justify_center()
            .gap_1()
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(theme::ACCENT))
                    .child("arapua"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("nenhum repositório aberto"),
            )
    }

    fn status_bar(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .px_3()
            .py_1()
            .border_t_1()
            .border_color(rgb(theme::BORDER))
            .text_xs()
            .text_color(rgb(theme::TEXT_MUTED))
            .child("em desenvolvimento")
    }
}

fn label(text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(rgb(theme::TEXT_MUTED))
        .child(text)
}

/// Abre a janela principal com a view raiz.
pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(640.), px(400.))),
            titlebar: Some(TitlebarOptions {
                title: Some("arapua".into()),
                ..Default::default()
            }),
            app_id: Some("arapua".to_owned()),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("arapua");
            cx.new(Root::new)
        },
    )
    .expect("falha ao abrir a janela principal");
}
