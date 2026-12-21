//! Barra de título (decoração do lado do cliente).
//!
//! Esquerda: menu, nome do app e — **só com um worktree ativo** — o contexto de worktree/branch.
//! Direita: os controles da janela. É a barra do `specs/001-arapua/02-interface-e-aparencia.md`
//! §1.1, ainda sem as ações do menu.

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::chip::{chip_tecnico, separador},
        kit::icon_button::icon_button_with_hint,
        kit::spinner::spinner,
        tooltip,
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
    /// Conta do GitHub do projeto (só com repositório em foco).
    pub github: Option<GithubChip>,
    /// Ações à direita, antes dos controles da janela (o botão de rodar comando).
    pub actions: Option<AnyElement>,
}

impl std::fmt::Debug for TitleBarProps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TitleBarProps")
            .field("app_name", &self.app_name)
            .field("context", &self.context)
            .field("maximized", &self.maximized)
            .field("github", &self.github)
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
            github: None,
            actions: None,
        }
    }

    /// Mostra o contexto de worktree/branch na barra.
    pub fn with_context(mut self, context: WorktreeContext) -> Self {
        self.context = Some(context);
        self
    }
}

/// Conta do GitHub do projeto, na barra de título.
#[derive(Debug, Clone)]
pub struct GithubChip {
    /// Login da conta.
    pub login: SharedString,
    /// Foi escolhida para este repositório; `false` é a conta ativa do `gh` (herdada).
    pub escolhida: bool,
    /// Escolhida, mas o `gh` não devolveu o token: as abas nascem com a conta ativa.
    pub sem_token: bool,
    /// O `gh` está sendo consultado (contas ou token de uma escolha pendente).
    pub carregando: bool,
}

/// Desenha a barra de título.
pub fn title_bar(
    palette: &Palette,
    props: TitleBarProps,
    on_menu_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_github_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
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
        .border_color(rgb(palette.divider))
        // Arrastar a janela pela barra; os botões consomem o mousedown antes.
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
        .child(icon_button_with_hint(
            palette,
            "title-bar-menu",
            IconName::Menu,
            "menu principal",
            on_menu_click,
        ))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .child(props.app_name.clone()),
        );

    if let Some(context) = props.context {
        let contexto = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden();
        // Chips longos encolhem com reticências em vez de empurrar o Run e os controles da janela.
        // Na worktree principal o nome do projeto já está à esquerda: repeti-lo só ocupa a
        // barra com a mesma palavra duas vezes.
        let contexto = if context.worktree == props.app_name {
            contexto
        } else {
            contexto
                .child(chip_limitado(chip_tecnico(
                    palette,
                    IconName::Worktree,
                    context.worktree,
                    false,
                )))
                .child(separador(palette))
        };
        bar = bar.child(contexto.child(chip_limitado(chip_tecnico(
            palette,
            IconName::Branch,
            context.branch,
            true,
        ))));
    } else {
        bar = bar.child(div().flex_1());
    }

    if let Some(github) = props.github {
        bar = bar.child(github_chip(palette, github, on_github_click));
    }

    if let Some(actions) = props.actions {
        bar = bar.child(actions);
    }

    bar.child(icon_button_with_hint(
        palette,
        "title-bar-minimize",
        IconName::Minimize,
        "minimizar janela",
        |_, window, _| window.minimize_window(),
    ))
    .child(icon_button_with_hint(
        palette,
        "title-bar-maximize",
        maximize_icon,
        if props.maximized {
            "restaurar janela"
        } else {
            "maximizar janela"
        },
        |_, window, _| window.zoom_window(),
    ))
    .child(icon_button_with_hint(
        palette,
        "title-bar-close",
        IconName::Close,
        "fechar janela",
        |_, window, _| window.remove_window(),
    ))
}

/// Chip do contexto com largura máxima e reticências (a barra não empurra os controles).
fn chip_limitado(el: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_1()
        .min_w(px(0.0))
        .max_w(px(theme::TITLE_CHIP_MAX_WIDTH))
        .overflow_hidden()
        .child(el)
}

/// Chip clicável da conta do GitHub (abre a escolha da conta do projeto).
fn github_chip(
    palette: &Palette,
    github: GithubChip,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    // Herdada já é legível: sem escolha do projeto, a conta ativa do `gh` aparece normal. Só a
    // escolhida ganha o texto pleno — e a escolhida sem token fica em tom de aviso, porque as
    // abas não vão usá-la.
    let cor = match (github.escolhida, github.sem_token) {
        (true, false) => palette.text,
        _ => palette.text_muted,
    };
    let dica = if github.carregando {
        "lendo contas do gh…"
    } else if github.sem_token {
        "escolhida, mas o gh não devolveu o token · rode `gh auth login`"
    } else if github.escolhida {
        "conta deste projeto · clique para trocar"
    } else {
        "conta ativa do gh · clique para escolher a do projeto"
    };
    let icone: AnyElement = if github.carregando {
        spinner(
            gpui::ElementId::Name("title-bar-github-spinner".into()),
            theme::ICON_SIZE_SM,
            rgb(cor),
        )
        .into_any_element()
    } else {
        icon(IconName::GitHub, theme::ICON_SIZE_SM, rgb(cor)).into_any_element()
    };

    div()
        .id("title-bar-github")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(theme::SPACE_XS))
        .px(px(theme::SPACE_XS))
        .rounded(px(theme::RADIUS_SM))
        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
        .text_xs()
        .text_color(rgb(cor))
        .max_w(px(theme::TITLE_CHIP_MAX_WIDTH))
        .cursor_pointer()
        .hover(|estilo| estilo.bg(rgb(palette.surface_hover)))
        .child(icone)
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .whitespace_nowrap()
                .child(github.login),
        )
        .tooltip(tooltip::hint(dica, palette))
        // Consome o mousedown: sem isso o clique no chip arrasta a janela.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
}
