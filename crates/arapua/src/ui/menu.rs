//! Popovers de menu: o principal (barra de título) e os das linhas da sidebar.
//!
//! Todos são um cartão sobre uma camada transparente de tela cheia: clique fora fecha, como no
//! resto do app.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, ParentElement, SharedString,
    Stateful, Styled, Window, div, px, rgb,
};

use core_state::script::rotulo_rodar;

use crate::{
    keymap::{self, Shortcut, Shortcuts},
    theme::{self, Palette},
    ui::{
        icon::IconName,
        kit::{
            list::{self, EstadoDaLinha, Linha},
            modal::{self, Ancoragem},
        },
    },
};

/// O que o menu principal pede ao app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    /// Abre o "Sobre".
    About,
    /// Abre a tela de Configurações.
    Settings,
    /// Abre Configurações na seção de atalhos.
    Shortcuts,
    /// Mostra ou esconde a sidebar.
    ToggleSidebar,
    /// Abre a command palette.
    Palette,
    /// Abre o inspetor de notificações.
    Notificacoes,
    /// Abre a palette filtrada pelos agentes instalados.
    Agentes,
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

    let item_about = item(
        &palette,
        "about",
        IconName::Info,
        "Sobre",
        None,
        None,
        true,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::About, window, cx)
        },
    );

    let item_settings = item(
        &palette,
        "settings",
        IconName::Cog,
        "Configurações",
        // O atalho vem do mapa: pode ter sido trocado em Configurações.
        Some(keymap::label(shortcuts, Shortcut::OpenSettings).into()),
        None,
        true,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Settings, window, cx)
        },
    );

    let item_shortcuts = item(
        &palette,
        "shortcuts",
        IconName::Info,
        "atalhos",
        None,
        None,
        true,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Shortcuts, window, cx)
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
        true,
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
        true,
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
        true,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Notificacoes, window, cx)
        },
    );

    let item_agentes = item(
        &palette,
        "menu-agentes",
        IconName::Play,
        "abrir agente",
        None,
        None,
        true,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Agentes, window, cx)
        },
    );

    let itens: Vec<AnyElement> = vec![
        item_about.into_any_element(),
        item_settings.into_any_element(),
        item_shortcuts.into_any_element(),
        divider(&palette).into_any_element(),
        item_palette.into_any_element(),
        item_agentes.into_any_element(),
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
        true,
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
        true,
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
        true,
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
        true,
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

/// O que o card de contexto do terminal pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalAction {
    /// Copia a seleção da aba do painel.
    Copiar,
    /// Cola o clipboard no painel.
    Colar,
    /// Fecha o card sem escolher nada.
    Close,
}

/// Card de contexto do terminal, no ponteiro (`02` §3.4).
///
/// Item sem contexto fica desabilitado em vez de sumir: copiar sem seleção da aba e colar com o
/// clipboard vazio não fariam nada.
pub fn menu_do_terminal(
    palette: &Palette,
    shortcuts: &Shortcuts,
    left: f32,
    top: f32,
    pode_copiar: bool,
    pode_colar: bool,
    on_action: impl Fn(TerminalAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let item_copy = item(
        &palette,
        "terminal-copiar",
        IconName::Copy,
        "copiar",
        Some(keymap::label(shortcuts, Shortcut::CopySelection).into()),
        None,
        pode_copiar,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(TerminalAction::Copiar, window, cx)
        },
    );

    let item_paste = item(
        &palette,
        "terminal-colar",
        IconName::Clipboard,
        "colar",
        Some(keymap::label(shortcuts, Shortcut::PasteClipboard).into()),
        None,
        pode_colar,
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(TerminalAction::Colar, window, cx)
        },
    );

    backdrop("terminal-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(TerminalAction::Close, window, cx)
    })
    .child(card(
        &palette,
        left,
        top,
        [
            item_copy.into_any_element(),
            divider(&palette).into_any_element(),
            item_paste.into_any_element(),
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
                true,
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
            true,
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

/// Uma conta do `gh` na lista do menu de contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContaNoMenu {
    /// Login da conta.
    pub login: String,
    /// É a conta ativa do `gh` (a que um terminal sem escolha usa).
    pub ativa: bool,
    /// É a conta fixada neste repositório.
    pub escolhida: bool,
    /// O token desta conta está sendo lido para aplicá-la.
    pub carregando: bool,
}

/// O que o menu da conta do GitHub pede ao app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContaAction {
    /// Fixa o projeto nessa conta.
    Escolher(String),
    /// Volta a herdar a conta ativa do `gh`.
    UsarAtiva,
    /// Fecha o card sem escolher nada.
    Close,
}

/// Card da conta do GitHub do projeto, ancorado abaixo do chip da barra de título.
pub fn menu_de_contas(
    palette: &Palette,
    left: f32,
    top: f32,
    contas: &[ContaNoMenu],
    autor: Option<SharedString>,
    carregando_lista: bool,
    on_action: impl Fn(ContaAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let mut itens: Vec<AnyElement> = Vec::new();

    if contas.is_empty() {
        if carregando_lista {
            itens.push(item_carregando(
                &palette,
                "conta-carregando",
                "lendo contas do gh…",
                None,
            ));
        } else {
            itens.push(
                div()
                    .px(px(theme::SPACE_S))
                    .py(px(theme::SPACE_XS))
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child("nenhuma conta logada no gh")
                    .into_any_element(),
            );
        }
    } else if carregando_lista {
        itens.push(item_carregando(
            &palette,
            "conta-carregando",
            "atualizando contas do gh…",
            None,
        ));
    }

    for conta in contas {
        if conta.carregando {
            itens.push(item_carregando(
                &palette,
                crate::ui::id_de("conta", &conta.login),
                conta.login.clone(),
                Some("aplicando…".into()),
            ));
            continue;
        }

        let pista: Option<gpui::SharedString> = if conta.escolhida {
            Some("✓".into())
        } else if conta.ativa {
            Some("ativa do gh".into())
        } else {
            None
        };
        let login = conta.login.clone();

        itens.push(
            item(
                &palette,
                crate::ui::id_de("conta", &conta.login),
                IconName::GitHub,
                conta.login.clone(),
                pista,
                None,
                true,
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window, cx| {
                        on_action(ContaAction::Escolher(login.clone()), window, cx)
                    }
                },
            )
            .into_any_element(),
        );
    }

    if contas.iter().any(|conta| conta.escolhida) {
        itens.push(divider(&palette).into_any_element());
        itens.push(
            item(
                &palette,
                "conta-herdar",
                IconName::ChevronLeft,
                "seguir a conta ativa do gh",
                None,
                None,
                true,
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window, cx| on_action(ContaAction::UsarAtiva, window, cx)
                },
            )
            .into_any_element(),
        );
    }

    if !contas.is_empty() {
        // A env de um processo não muda por fora: quem já está aberto fica na conta antiga.
        itens.push(divider(&palette).into_any_element());
        itens.push(
            div()
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_XS))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("vale para abas novas")
                .into_any_element(),
        );
    }

    // O autor do commit é a identidade que vai por env (GIT_AUTHOR_*): dizer qual é evita a
    // surpresa de assinar um commit com outro nome.
    if let Some(autor) = autor {
        itens.push(
            div()
                .px(px(theme::SPACE_S))
                .pb(px(theme::SPACE_XS))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(format!("commits saem como {autor}"))
                .into_any_element(),
        );
    }

    backdrop("conta-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(ContaAction::Close, window, cx)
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
                    rotulo_rodar(&script.nome),
                    ScriptMenuAction::Rodar(script.id.clone()),
                ),
            };

            itens.push(
                item(
                    &palette,
                    crate::ui::id_de("script-menu", &script.id),
                    IconName::Play,
                    rotulo,
                    rodando.then(|| "rodando".into()),
                    Some(script.cor),
                    true,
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
            true,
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
            true,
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
    modal::backdrop(key, on_close)
}

/// Cartão do menu, posicionado em `left`/`top`.
fn card(
    palette: &Palette,
    left: f32,
    top: f32,
    itens: impl IntoIterator<Item = AnyElement>,
) -> Div {
    modal::card(palette, theme::MENU_WIDTH, Ancoragem::Ponto { left, top })
        .p(px(theme::SPACE_XS))
        .children(itens)
}

/// Linha separadora entre grupos de itens.
fn divider(palette: &Palette) -> Div {
    list::divisor(palette)
}

/// Linha de menu em carregamento: spinner no lugar do ícone, sem clique.
fn item_carregando(
    palette: &Palette,
    key: impl Into<ElementId>,
    label: impl Into<gpui::SharedString>,
    detalhe: Option<gpui::SharedString>,
) -> AnyElement {
    let mut linha = Linha::new(key, label)
        .estado(EstadoDaLinha::Desabilitada)
        .carregando(true)
        .altura(theme::CONTROL_HEIGHT);
    if let Some(detalhe) = detalhe {
        linha = linha.detalhe(detalhe);
    }
    list::row(palette, linha, |_, _, _| {}).into_any_element()
}

/// Uma linha do menu: ícone, rótulo e, opcionalmente, um atalho ou marca à direita.
///
/// Os parâmetros são os primitivos da linha na ordem em que aparecem na tela; um struct só daria
/// nomes a eles.
#[allow(clippy::too_many_arguments)]
fn item(
    palette: &Palette,
    key: impl Into<ElementId>,
    icon_name: IconName,
    label: impl Into<gpui::SharedString>,
    hint: Option<gpui::SharedString>,
    color: Option<u32>,
    habilitado: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    // A cor do item vence para pintar a ação destrutiva; sem ela, o texto do menu.
    let estado = match color {
        Some(cor) if cor == palette.danger && habilitado => EstadoDaLinha::Perigo,
        _ if !habilitado => EstadoDaLinha::Desabilitada,
        _ => EstadoDaLinha::Normal,
    };

    let mut linha = Linha::new(key, label)
        .icone(icon_name, color.unwrap_or(palette.text))
        .estado(estado)
        .altura(theme::CONTROL_HEIGHT);

    if let Some(hint) = hint {
        linha = linha.atalho(hint);
    }

    list::row(palette, linha, on_click)
}
