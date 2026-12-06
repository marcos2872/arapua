//! Janela principal e view raiz.
//!
//! O `Root` guarda o `core_state::State`, despacha `Event` e desenha o resultado: a árvore de
//! painéis, o strip de abas e o conteúdo de cada aba. Nenhum I/O aqui — quando os clients entrarem,
//! o `update` devolve `Command`s que o `Root` encaminha.

use core_state::{
    Axis, Command, Direction, Event, Layout, Pane, RepoKind, State, TabId, WorktreeEntry, update,
};
use gpui::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, PathPromptOptions, Render, SharedString, Styled, TitlebarOptions,
    WeakEntity, Window, WindowBounds, WindowDecorations, WindowOptions, div, px, relative, rgb,
    size,
};

use crate::{
    actions::{
        CloseTab, NewTab, NextPane, NextTab, PreviousPane, PreviousTab, SplitDown, SplitRight,
    },
    assets::Assets,
    theme,
    ui::{
        icon::IconName,
        icon_button::icon_button,
        sidebar,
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
    /// Foco de teclado da janela (recebe as ações do `keymap`).
    focus: FocusHandle,
}

impl Root {
    /// Cria a view raiz com um painel e uma aba.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut root = Self {
            state: State::new(),
            sidebar_visible: true,
            context: demo_context(),
            focus: cx.focus_handle(),
        };

        for path in repositories_from_env() {
            let kind = classify(&path);
            root.dispatch(Event::OpenRepository { path, kind }, cx);
        }

        root
    }

    /// Aplica um evento, executa os comandos de I/O que ele devolve e aplica o resultado.
    fn dispatch(&mut self, event: Event, cx: &mut Context<Self>) {
        let mut pending = update(&mut self.state, event);

        while let Some(command) = pending.pop() {
            let follow_up = self.run(command);
            self.dispatch_many(follow_up, cx);
        }

        cx.notify();
    }

    /// Executa um comando. Hoje é aqui que o I/O mora; quando os clients entrarem, cada `Command`
    /// vira uma chamada a um client injetável.
    fn run(&mut self, command: Command) -> Vec<Event> {
        match command {
            Command::LoadWorktrees { repository, path } => {
                let entries: Vec<WorktreeEntry> = git_repo::worktrees(&path)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|worktree| WorktreeEntry {
                        name: worktree.name(),
                        branch: worktree.branch,
                        is_main: worktree.is_main,
                    })
                    .collect();

                vec![Event::WorktreesLoaded {
                    repository,
                    entries,
                }]
            }
        }
    }

    fn dispatch_many(&mut self, events: Vec<Event>, cx: &mut Context<Self>) {
        for event in events {
            self.dispatch(event, cx);
        }
    }

    fn focused_pane(&self) -> Option<core_state::PaneId> {
        self.state.focused
    }

    fn on_new_tab(&mut self, _: &NewTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::NewTab(pane), cx);
        }
    }

    fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self
            .focused_pane()
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected_tab())
            .map(|tab| tab.id)
        {
            self.dispatch(Event::CloseTab(tab), cx);
        }
    }

    fn on_split_right(&mut self, _: &SplitRight, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Horizontal), cx);
        }
    }

    fn on_split_down(&mut self, _: &SplitDown, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Vertical), cx);
        }
    }

    fn on_next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleTab(Direction::Next), cx);
    }

    fn on_previous_tab(&mut self, _: &PreviousTab, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleTab(Direction::Previous), cx);
    }

    fn on_next_pane(&mut self, _: &NextPane, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleFocus(Direction::Next), cx);
    }

    fn on_previous_pane(&mut self, _: &PreviousPane, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleFocus(Direction::Previous), cx);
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
            .track_focus(&self.focus)
            .key_context(crate::keymap::CONTEXT)
            .on_action(cx.listener(Self::on_new_tab))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_split_right))
            .on_action(cx.listener(Self::on_split_down))
            .on_action(cx.listener(Self::on_next_tab))
            .on_action(cx.listener(Self::on_previous_tab))
            .on_action(cx.listener(Self::on_next_pane))
            .on_action(cx.listener(Self::on_previous_pane))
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
            row = row.child(self.sidebar_element(cx));
        }

        row.child(self.layout_element(&self.state.layout, cx))
    }

    fn sidebar_element(&self, cx: &Context<Self>) -> AnyElement {
        let mut sections: Vec<AnyElement> = Vec::new();

        if self.state.repositories.is_empty() {
            sections.push(sidebar::empty_state("nenhuma worktree ainda").into_any_element());
        }

        for repository in &self.state.repositories {
            sections.push(sidebar::section_header(repository.name.clone()).into_any_element());

            for worktree in &repository.worktrees {
                let id = worktree.id;
                let selected = self.state.selected_worktree == Some(id);

                sections.push(
                    sidebar::row(
                        id.get(),
                        worktree.name.clone(),
                        worktree.detail(),
                        selected,
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.dispatch(Event::SelectWorktree(id), cx);
                        }),
                    )
                    .into_any_element(),
                );
            }
        }

        sidebar::sidebar(
            cx.listener(|this, _: &ClickEvent, window, cx| this.pick_repository(window, cx)),
            sections,
        )
        .into_any_element()
    }

    /// Abre o seletor de diretórios e adiciona o que for escolhido.
    fn pick_repository(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some("abrir repositório".into()),
        });

        cx.spawn_in(window, async move |this: WeakEntity<Root>, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                for path in paths {
                    let kind = classify(&path);
                    this.update_in(cx, |root, _, cx| {
                        root.dispatch(Event::OpenRepository { path, kind }, cx);
                    })
                    .ok();
                }
            }
        })
        .detach();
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
    crate::keymap::bind_defaults(cx);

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
            let root = cx.new(Root::new);
            window.focus(&root.read(cx).focus);
            root
        },
    )
    .expect("falha ao abrir a janela principal");
}

/// Classifica o caminho usando o git (I/O de leitura, rápido).
fn classify(path: &std::path::Path) -> RepoKind {
    match git_repo::classify(path) {
        git_repo::Kind::Git => RepoKind::Git,
        git_repo::Kind::Folder => RepoKind::Folder,
    }
}

/// Repositórios abertos no boot, separados por `:` em `ARAPUA_REPO` (atalho de desenvolvimento).
fn repositories_from_env() -> Vec<std::path::PathBuf> {
    std::env::var_os("ARAPUA_REPO")
        .map(|value| {
            std::env::split_paths(&value)
                .filter(|path| path.exists())
                .collect()
        })
        .unwrap_or_default()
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
