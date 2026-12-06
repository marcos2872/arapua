//! Janela principal e view raiz.
//!
//! O `Root` compõe as três regiões (barra de título, corpo e barra de status) e guarda só o estado
//! de UI que já existe: se a sidebar está visível. Nenhum I/O aqui — quando o store entrar, ele
//! substitui esse estado local (`specs/001-arapua/06-porte-e-stack.md` §3).

use gpui::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement, Render, Styled,
    TitlebarOptions, Window, WindowBounds, WindowDecorations, WindowOptions, div, px, rgb, size,
};

use crate::{
    assets::Assets,
    theme,
    ui::{
        sidebar::sidebar,
        status_bar::status_bar,
        title_bar::{TitleBarProps, title_bar},
    },
};

/// View raiz da janela principal.
#[derive(Debug)]
pub struct Root {
    /// A sidebar está visível (alternada pelo botão de menu).
    sidebar_visible: bool,
}

impl Root {
    /// Cria a view raiz.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            sidebar_visible: true,
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let props = TitleBarProps::new("arapua", "main", "main", false);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BACKGROUND))
            .text_color(rgb(theme::TEXT))
            .child(title_bar(
                props,
                cx.listener(|this, _, _, cx| {
                    this.sidebar_visible = !this.sidebar_visible;
                    cx.notify();
                }),
            ))
            .child(self.content())
            .child(status_bar("em desenvolvimento"))
    }
}

impl Root {
    fn content(&self) -> impl IntoElement {
        let mut row = div().flex().flex_row().flex_1().min_h(px(0.0));

        if self.sidebar_visible {
            row = row.child(sidebar());
        }

        row.child(self.work_area())
    }

    fn work_area(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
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
}

/// Abre a janela principal com a view raiz.
pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1100.0), px(720.0)), cx);

    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(640.0), px(400.0))),
            window_decorations: Some(WindowDecorations::Client),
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

/// Assets usados pela aplicação (ícones SVG).
pub fn assets() -> Assets {
    Assets
}
