//! Janela principal e view raiz.
//!
//! O `Root` guarda o `core_state::State`, despacha `Event` e desenha o resultado: a árvore de
//! painéis, o strip de abas e o conteúdo de cada aba. Nenhum I/O aqui — quando os clients entrarem,
//! o `update` devolve `Command`s que o `Root` encaminha.

use core_state::{Axis, Event, Layout, Pane, State, TabId, update};
use gpui::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Styled, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowOptions, div, px, relative, rgb, size,
};

use crate::{
    assets::Assets,
    theme,
    ui::{
        icon::IconName,
        icon_button::icon_button,
        sidebar::sidebar,
        status_bar::status_bar,
        tab::tab,
        tab_strip::tab_strip,
        title_bar::{TitleBarProps, WorktreeContext, title_bar},
    },
};

/// View raiz da janela principal.
#[derive(Debug)]
pub struct Root {
    /// Estado do app.
    state: State,
    /// A sidebar está visível (alternada pelo botão de menu).
    sidebar_visible: bool,
    /// Contexto de worktree/branch a exibir na barra de título.
    context: Option<WorktreeContext>,
}

impl Root {
    /// Cria a view raiz com um painel e uma aba.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            state: State::new(),
            sidebar_visible: true,
            context: demo_context(),
        }
    }

    fn dispatch(&mut self, event: Event, cx: &mut Context<Self>) {
        let _commands = update(&mut self.state, event);
        cx.notify();
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Sem projeto aberto a barra mostra só o nome do app; o contexto de worktree/branch
        // só entra quando existe um worktree ativo.
        let mut props = TitleBarProps::new("arapua");
        if let Some(context) = self.context.clone() {
            props = props.with_context(context);
        }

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
            .child(self.content(cx))
            .child(status_bar(self.status_line()))
    }
}

impl Root {
    fn status_line(&self) -> SharedString {
        let panes = self.state.layout.panes().len();
        format!("em desenvolvimento · {panes} painel(is)").into()
    }

    fn content(&self, cx: &Context<Self>) -> impl IntoElement {
        let mut row = div().flex().flex_row().flex_1().min_h(px(0.0));

        if self.sidebar_visible {
            row = row.child(sidebar());
        }

        row.child(self.layout_element(&self.state.layout, cx))
    }

    /// Desenha a árvore de layout: split vira linha/coluna com as razões, folha vira painel.
    fn layout_element(&self, layout: &Layout, cx: &Context<Self>) -> AnyElement {
        match layout {
            Layout::Pane(pane) => self.pane_element(pane, cx),
            Layout::Split(split) => {
                let first = self.layout_element(&split.first, cx);
                let second = self.layout_element(&split.second, cx);
                let ratio = split.ratio.clamp(0.1, 0.9);

                let container = div().flex().flex_1().min_w(px(0.0)).min_h(px(0.0));

                let container = if split.axis == Axis::Horizontal {
                    container.flex_row()
                } else {
                    container.flex_col()
                };

                container
                    .child(
                        div()
                            .flex()
                            .flex_basis(relative(ratio))
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(first),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_basis(relative(1.0 - ratio))
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(second),
                    )
                    .into_any_element()
            }
        }
    }

    fn pane_element(&self, pane: &Pane, cx: &Context<Self>) -> AnyElement {
        let focused = self.state.focused == Some(pane.id);
        let pane_id = pane.id;

        let mut tabs = Vec::new();
        for item in &pane.tabs {
            let id: TabId = item.id;
            tabs.push(tab(
                id.get(),
                item.title.clone(),
                pane.selected == Some(id),
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dispatch(Event::SelectTab(id), cx);
                }),
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dispatch(Event::CloseTab(id), cx);
                }),
            ));
        }

        let actions = vec![
            icon_button(
                "pane-new-tab",
                IconName::Plus,
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::NewTab(pane_id), cx);
                }),
            ),
            icon_button(
                "pane-split-right",
                IconName::SplitRight,
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::SplitPane(pane_id, Axis::Horizontal), cx);
                }),
            ),
            icon_button(
                "pane-split-down",
                IconName::SplitDown,
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::SplitPane(pane_id, Axis::Vertical), cx);
                }),
            ),
        ];

        let border = if focused {
            rgb(theme::ACCENT)
        } else {
            rgb(theme::BORDER)
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .border_1()
            .border_color(border)
            .child(tab_strip(tabs, actions))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(match pane.selected_tab() {
                        Some(tab) => format!("{} · terminal em breve", tab.title),
                        None => "painel vazio".to_owned(),
                    })
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.dispatch(Event::FocusPane(pane_id), cx);
                        }),
                    ),
            )
            .into_any_element()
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

/// Contexto de mentira para desenhar a barra com worktree/branch antes da integração com o git:
/// `ARAPUA_UI_DEMO=1 make dev`.
fn demo_context() -> Option<WorktreeContext> {
    std::env::var_os("ARAPUA_UI_DEMO").map(|_| WorktreeContext::new("main", "main"))
}

/// Assets usados pela aplicação (ícones SVG).
pub fn assets() -> Assets {
    Assets
}
