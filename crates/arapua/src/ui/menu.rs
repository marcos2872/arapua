//! Popovers de menu: o principal (barra de título) e os das linhas da sidebar.
//!
//! Todos são um cartão sobre uma camada transparente de tela cheia: clique fora fecha, como no
//! resto do app.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    keymap::{self, Shortcut, Shortcuts},
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// O que o menu principal pede ao app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    /// Abre o "Sobre".
    About,
    /// Abre a tela de Configurações.
    Settings,
    /// Mostra ou esconde a sidebar.
    ToggleSidebar,
    /// Abre a command palette.
    Palette,
    /// Abre o inspetor de notificações.
    Notificacoes,
    /// Fecha o menu sem escolher nada.
    Close,
}

/// O que o card de comandos do botão `Run` pede ao app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptMenuAction {
    /// Roda o script (id).
    Rodar(String),
    /// Para o script que roda na aba (id da aba).
    Parar(u64),
    /// Abre o modal de adicionar comando.
    Adicionar,
    /// Abre o modal de gerenciar os scripts do repositório.
    Gerenciar,
    /// Fecha o card sem escolher nada.
    Close,
}

/// Um script no card do botão `Run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptNoMenu {
    /// Id do script.
    pub id: String,
    /// Nome exibido.
    pub nome: String,
    /// Cor do tipo (do tema).
    pub cor: u32,
    /// Aba em que ele roda, quando está rodando.
    pub aba: Option<u64>,
    /// `true` quando veio do `scripts.json` global.
    pub global: bool,
}

/// O que o card de opções de uma linha pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinhaAction {
    /// Fixa ou solta a worktree do topo.
    Fixar,
    /// Arquiva ou desarquiva a worktree.
    Arquivar,
    /// Copia o caminho da worktree.
    CopiarCaminho,
    /// Abre a confirmação de apagar.
    Apagar,
    /// Fecha o card sem escolher nada.
    Close,
}

/// O que o card de opções de um repositório pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoAction {
    /// Abre o diálogo de worktree nova.
    NovaWorktree,
    /// Abre a confirmação de tirar o repositório do app.
    Remover,
    /// Fecha o card sem escolher nada.
    Close,
}

/// Desenha o menu. Deve ser o último filho de um pai `relative`.
pub fn menu(
    palette: &Palette,
    sidebar_visible: bool,
    shortcuts: &Shortcuts,
    on_action: impl Fn(MenuAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let item_about = item(&palette, "about", IconName::Info, "Sobre", None, None, {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(MenuAction::About, window, cx)
    });

    let item_settings = item(
        &palette,
        "settings",
        IconName::Cog,
        "Configurações",
        // O atalho vem do mapa: pode ter sido trocado em Configurações.
        Some(keymap::label(shortcuts, Shortcut::OpenSettings).into()),
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Settings, window, cx)
        },
    );

    let sidebar_label = if sidebar_visible {
        "ocultar sidebar"
    } else {
        "mostrar sidebar"
    };
    let item_sidebar = item(
        &palette,
        "sidebar",
        IconName::Worktree,
        sidebar_label,
        sidebar_visible.then(|| "✓".into()),
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::ToggleSidebar, window, cx)
        },
    );

    let item_palette = item(
        &palette,
        "menu-palette",
        IconName::Menu,
        "paleta de comandos",
        Some(keymap::label(shortcuts, Shortcut::Palette).into()),
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Palette, window, cx)
        },
    );

    let item_notificacoes = item(
        &palette,
        "menu-notificacoes",
        IconName::Info,
        "notificações",
        Some(keymap::label(shortcuts, Shortcut::InspectorNotifications).into()),
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Notificacoes, window, cx)
        },
    );

    let itens: Vec<AnyElement> = vec![
        item_about.into_any_element(),
        item_settings.into_any_element(),
        divider(&palette).into_any_element(),
        item_palette.into_any_element(),
        item_notificacoes.into_any_element(),
        divider(&palette).into_any_element(),
        item_sidebar.into_any_element(),
    ];

    backdrop("menu-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(MenuAction::Close, window, cx)
    })
    .child(card(&palette, 8.0, theme::TITLE_BAR_HEIGHT + 4.0, itens))
}

/// Card com as opções de uma worktree, ancorado na altura do clique (`02` §2.3).
pub fn menu_da_linha(
    palette: &Palette,
    left: f32,
    top: f32,
    pinned: bool,
    archived: bool,
    on_action: impl Fn(LinhaAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let item_pin = item(
        &palette,
        "linha-fixar",
        IconName::Pin,
        if pinned { "desafixar" } else { "fixar" },
        None,
        pinned.then_some(palette.accent),
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(LinhaAction::Fixar, window, cx)
        },
    );

    let item_archive = item(
        &palette,
        "linha-arquivar",
        if archived {
            IconName::Restore
        } else {
            IconName::Archive
        },
        if archived { "desarquivar" } else { "arquivar" },
        None,
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(LinhaAction::Arquivar, window, cx)
        },
    );

    let item_copy = item(
        &palette,
        "linha-copiar",
        IconName::Copy,
        "copiar caminho",
        None,
        None,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(LinhaAction::CopiarCaminho, window, cx)
        },
    );

    let item_delete = item(
        &palette,
        "linha-apagar",
        IconName::Trash,
        "apagar",
        None,
        Some(palette.danger),
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(LinhaAction::Apagar, window, cx)
        },
    );

    backdrop("linha-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(LinhaAction::Close, window, cx)
    })
    .child(card(
        &palette,
        left,
        top,
        [
            item_pin.into_any_element(),
            item_archive.into_any_element(),
            item_copy.into_any_element(),
            divider(&palette).into_any_element(),
            item_delete.into_any_element(),
        ],
    ))
}

/// Card com as opções de um repositório, ancorado na altura do clique (`02` §2.2).
pub fn menu_do_repo(
    palette: &Palette,
    left: f32,
    top: f32,
    git: bool,
    on_action: impl Fn(RepoAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let mut itens: Vec<AnyElement> = Vec::new();

    if git {
        itens.push(
            item(
                &palette,
                "repo-nova",
                IconName::Plus,
                "nova worktree",
                None,
                None,
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window, cx| {
                        on_action(RepoAction::NovaWorktree, window, cx)
                    }
                },
            )
            .into_any_element(),
        );
        itens.push(divider(&palette).into_any_element());
    }

    itens.push(
        item(
            &palette,
            "repo-remover",
            IconName::Trash,
            "remover repositório",
            None,
            Some(palette.danger),
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(RepoAction::Remover, window, cx)
            },
        )
        .into_any_element(),
    );

    backdrop("repo-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(RepoAction::Close, window, cx)
    })
    .child(card(&palette, left, top, itens))
}

/// Card do botão `Run`, ancorado abaixo dele (canto direito da barra de título).
///
/// Sem os scripts do repositório ele não aparece — nesse caso o botão abre o modal de adicionar.
pub fn menu_de_scripts(
    palette: &Palette,
    left: f32,
    top: f32,
    scripts: &[ScriptNoMenu],
    on_action: impl Fn(ScriptMenuAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let mut itens: Vec<AnyElement> = Vec::new();

    // Local e global em seções separadas (`03` §4.3): o mesmo id pode existir nos dois arquivos e
    // o local vence — mostrando os dois, dá para ver de onde vem cada um.
    for global in [false, true] {
        let da_secao: Vec<&ScriptNoMenu> = scripts
            .iter()
            .filter(|script| script.global == global)
            .collect();
        if da_secao.is_empty() {
            continue;
        }

        if !itens.is_empty() {
            itens.push(divider(&palette).into_any_element());
        }
        itens.push(
            div()
                .px(px(8.0))
                .py(px(2.0))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(if global {
                    "globais"
                } else {
                    "deste repositório"
                })
                .into_any_element(),
        );

        for script in da_secao {
            let rodando = script.aba.is_some();
            let (rotulo, acao) = match script.aba {
                Some(aba) => (
                    format!("parar {}", script.nome),
                    ScriptMenuAction::Parar(aba),
                ),
                None => (
                    format!("rodar {}", script.nome),
                    ScriptMenuAction::Rodar(script.id.clone()),
                ),
            };

            itens.push(
                item(
                    &palette,
                    format!("script-menu-{}", script.id),
                    IconName::Play,
                    rotulo,
                    rodando.then(|| "rodando".into()),
                    Some(script.cor),
                    {
                        let on_action = on_action.clone();
                        move |_: &ClickEvent, window, cx| on_action(acao.clone(), window, cx)
                    },
                )
                .into_any_element(),
            );
        }
    }

    itens.push(divider(&palette).into_any_element());
    itens.push(
        item(
            &palette,
            "script-menu-adicionar",
            IconName::Plus,
            "adicionar comando…",
            None,
            None,
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(ScriptMenuAction::Adicionar, window, cx)
            },
        )
        .into_any_element(),
    );
    itens.push(
        item(
            &palette,
            "script-menu-gerenciar",
            IconName::Cog,
            "gerenciar scripts…",
            None,
            None,
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(ScriptMenuAction::Gerenciar, window, cx)
            },
        )
        .into_any_element(),
    );

    backdrop("scripts-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(ScriptMenuAction::Close, window, cx)
    })
    .child(card(&palette, left, top, itens))
}

/// Camada transparente de tela cheia: clique fora fecha o cartão.
fn backdrop(
    key: &'static str,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(ElementId::Name(key.into()))
        // `occlude` tira o mouse dos elementos de baixo: sem isso o clique no mesmo botão que
        // abriu o card chega nele por baixo do backdrop, fecha e reabre no mesmo clique.
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(MouseButton::Left, |_, _, _| {})
        .on_click(on_close)
}

/// Cartão do menu, posicionado em `left`/`top`.
fn card(
    palette: &Palette,
    left: f32,
    top: f32,
    itens: impl IntoIterator<Item = AnyElement>,
) -> Div {
    div()
        // `occlude` impede que o clique no cartão chegue ao backdrop (que fecharia o menu):
        // sem isso o item abre a ação e o backdrop fecha em seguida.
        .occlude()
        .absolute()
        .top(px(top))
        .left(px(left))
        .flex()
        .flex_col()
        .w(px(theme::MENU_WIDTH))
        .p(px(4.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .children(itens)
}

/// Linha separadora entre grupos de itens.
fn divider(palette: &Palette) -> Div {
    div().my(px(4.0)).h(px(1.0)).bg(rgb(palette.border))
}

/// Uma linha do menu: ícone, rótulo e, opcionalmente, um atalho ou marca à direita.
fn item(
    palette: &Palette,
    key: impl Into<gpui::SharedString>,
    icon_name: IconName,
    label: impl Into<gpui::SharedString>,
    hint: Option<gpui::SharedString>,
    color: Option<u32>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    // A cor do item vence para pintar a ação destrutiva; sem ela, o texto do menu.
    let cor = color.map_or_else(|| rgb(palette.text), rgb);

    let key = key.into();
    let label = label.into();
    let mut row = div()
        .id(ElementId::Name(key))
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h(px(30.0))
        .px_2()
        .rounded(px(theme::RADIUS_SM))
        .text_sm()
        .text_color(cor)
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(icon_name, theme::ICON_SIZE, cor))
        .child(label);

    if let Some(hint) = hint {
        row = row.child(div().flex_1()).child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(hint),
        );
    }

    row
}
