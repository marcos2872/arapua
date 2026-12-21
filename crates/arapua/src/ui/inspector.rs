//! Inspetor: painel à direita com notificações ou o estado local do git (`02` §4).
//!
//! O painel de arquivos da spec não existe aqui (decisão da fase 7: lazygit e superfile cobrem).
//! Como o resto de `ui/`, isto é desenho: dados prontos e um enum de ação para o `Root`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        button::{Button, Tamanho, Variante},
        chip,
        spinner::spinner,
    },
};

/// Qual painel está aberto.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Painel {
    /// Notificações do processo.
    #[default]
    Notificacoes,
    /// Estado local do git.
    Git,
}

impl Painel {
    /// Rótulo do chip no cabeçalho.
    #[must_use]
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Notificacoes => "notificações",
            Self::Git => "git",
        }
    }
}

/// O que o inspetor pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    /// Troca de painel.
    Aba(Painel),
    /// Fecha o inspetor.
    Fechar,
    /// Filtra por "só este worktree".
    SoEsteWorktree(bool),
    /// Filtra por "só não lidas".
    SoNaoLidas(bool),
    /// Abre a superfície de uma notificação.
    Abrir(u64),
    /// Marca uma notificação como lida.
    MarcarLida(u64),
    /// Remove uma notificação do histórico.
    Remover(u64),
    /// Marca todas como lidas.
    MarcarTodas,
    /// Limpa os filtros das notificações.
    LimparFiltros,
    /// Relê o resumo do git.
    Atualizar,
}

/// Filtros do painel de notificações.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Filtro {
    /// Só o worktree selecionado.
    pub so_worktree: bool,
    /// Só não lidas.
    pub so_nao_lidas: bool,
}

/// Uma notificação pronta para desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificacaoLinha {
    /// Id (o que as ações carregam).
    pub id: u64,
    /// Título.
    pub titulo: String,
    /// Corpo.
    pub corpo: String,
    /// Hora relativa ("2 min").
    pub quando: String,
    /// Já lida.
    pub lida: bool,
}

/// Resumo do git, já formatado pelo app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitResumo {
    /// Branch (ou "HEAD destacado").
    pub branch: String,
    /// Commits à frente do upstream.
    pub ahead: u32,
    /// Commits atrás do upstream.
    pub behind: u32,
    /// Linhas somadas e removidas no índice.
    pub staged: (u32, u32),
    /// Linhas somadas e removidas na árvore de trabalho.
    pub unstaged: (u32, u32),
    /// Arquivos em conflito.
    pub conflitos: u16,
    /// Arquivos não rastreados.
    pub nao_rastreados: u16,
    /// Erro de leitura, quando houve.
    pub erro: Option<String>,
}

/// Estilo raiz do inspetor (compartilhado com a view em cache do `Root`).
pub fn estilo(palette: &Palette, width: f32) -> StyleRefinement {
    StyleRefinement::default()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .bg(rgb(palette.surface))
}

/// Desenha o inspetor. Deve ser o último filho de um `flex_row`.
#[allow(clippy::too_many_arguments)]
pub fn inspector(
    palette: &Palette,
    width: f32,
    painel: Painel,
    filtro: Filtro,
    notificacoes: &[NotificacaoLinha],
    git: Option<&GitResumo>,
    git_carregando: bool,
    on_action: impl Fn(InspectorAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let mut chips: Vec<AnyElement> = Vec::new();
    for aberto in [Painel::Notificacoes, Painel::Git] {
        let ativo = aberto == painel;
        let on_action = on_action.clone();
        chips.push(
            chip::filtro(
                &palette,
                ElementId::NamedInteger(
                    SharedString::new_static("inspetor-painel"),
                    match aberto {
                        Painel::Notificacoes => 0,
                        Painel::Git => 1,
                    },
                ),
                aberto.rotulo(),
                ativo,
                move |_: &ClickEvent, window, cx| {
                    on_action(InspectorAction::Aba(aberto), window, cx);
                },
            )
            .into_any_element(),
        );
    }

    let corpo: AnyElement = match painel {
        Painel::Notificacoes => {
            notificacoes_elemento(&palette, filtro, notificacoes, on_action.clone())
        }
        Painel::Git => git_elemento(&palette, git, git_carregando, on_action.clone()),
    };

    let mut raiz = div();
    *raiz.style() = estilo(&palette, width);
    raiz.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(theme::SPACE_S))
            .h(px(theme::TAB_STRIP_HEIGHT))
            .px(px(theme::SPACE_S))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .children(chips),
            )
            .child(
                Button::new(&palette, "inspetor-fechar", "×", Variante::Ghost)
                    .on_click({
                        let on_action = on_action.clone();
                        move |_, window, cx| on_action(InspectorAction::Fechar, window, cx)
                    })
                    .render()
                    .tooltip(crate::ui::tooltip::hint("fechar", palette)),
            ),
    )
    .child(div().h(px(1.0)).bg(rgb(palette.divider)))
    .child(corpo)
}

/// Lista de notificações com filtros.
fn notificacoes_elemento(
    palette: &Palette,
    filtro: Filtro,
    notificacoes: &[NotificacaoLinha],
    on_action: Rc<impl Fn(InspectorAction, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    let mut filtros: Vec<AnyElement> = Vec::new();
    for (id, rotulo, ativo, acao) in [
        (
            "inspetor-filtro-worktree",
            "este worktree",
            filtro.so_worktree,
            InspectorAction::SoEsteWorktree(!filtro.so_worktree),
        ),
        (
            "inspetor-filtro-nao-lidas",
            "não lidas",
            filtro.so_nao_lidas,
            InspectorAction::SoNaoLidas(!filtro.so_nao_lidas),
        ),
    ] {
        let on_action = on_action.clone();
        filtros.push(
            chip::filtro(
                palette,
                ElementId::Name(SharedString::new_static(id)),
                rotulo,
                ativo,
                move |_: &ClickEvent, window, cx| {
                    on_action(acao, window, cx);
                },
            )
            .into_any_element(),
        );
    }

    let nao_lidas = notificacoes.iter().filter(|linha| !linha.lida).count();
    let mut linhas: Vec<AnyElement> = Vec::new();

    if notificacoes.is_empty() {
        let filtrado = filtro.so_worktree || filtro.so_nao_lidas;
        let mut vazio = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(theme::SPACE_S))
            .px(px(theme::SPACE_S))
            .py(px(theme::SPACE_M))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text))
                    .child(if filtrado {
                        "Nenhuma notificação com estes filtros."
                    } else {
                        "Ainda não há notificações."
                    }),
            );

        if filtrado {
            let on_action = on_action.clone();
            vazio = vazio.child(
                Button::new(
                    palette,
                    "inspetor-limpar-filtros",
                    "Limpar filtros",
                    Variante::Ghost,
                )
                .on_click(move |_, window, cx| {
                    on_action(InspectorAction::LimparFiltros, window, cx)
                })
                .render(),
            );
        }

        linhas.push(vazio.into_any_element());
    }

    for linha in notificacoes {
        let on_action_marcar = on_action.clone();
        let on_action_abrir = on_action.clone();
        let on_action_remover = on_action.clone();
        let id = linha.id;

        linhas.push(
            div()
                .id(ElementId::NamedInteger(
                    SharedString::new_static("inspetor-notificacao"),
                    id,
                ))
                .group("notificacao-linha")
                .flex()
                .flex_col()
                .gap_1()
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_S))
                .rounded(px(theme::RADIUS_SM))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .on_click(move |_: &ClickEvent, window, cx| {
                    on_action_abrir(InspectorAction::Abrir(id), window, cx);
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(theme::SPACE_S))
                        .child(
                            div()
                                .flex_none()
                                .size(px(theme::DOT_SIZE))
                                .rounded_full()
                                .bg(rgb(if linha.lida {
                                    palette.border
                                } else {
                                    palette.warning
                                })),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_sm()
                                .text_color(rgb(palette.text))
                                .truncate()
                                .whitespace_nowrap()
                                .child(linha.titulo.clone()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(linha.quando.clone()),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .truncate()
                        .whitespace_nowrap()
                        .child(linha.corpo.clone()),
                )
                .child(
                    div()
                        .invisible()
                        .group_hover("notificacao-linha", |style| style.visible())
                        .flex()
                        .flex_row()
                        .gap(px(theme::SPACE_S))
                        .child(acao_texto(
                            palette,
                            ElementId::NamedInteger(
                                SharedString::new_static("notificacao-marcar"),
                                id,
                            ),
                            if linha.lida {
                                "não lida"
                            } else {
                                "marcar lida"
                            },
                            move |window, cx| {
                                on_action_marcar(InspectorAction::MarcarLida(id), window, cx);
                            },
                        ))
                        .child(acao_texto(
                            palette,
                            ElementId::NamedInteger(
                                SharedString::new_static("notificacao-remover"),
                                id,
                            ),
                            "remover",
                            move |window, cx| {
                                on_action_remover(InspectorAction::Remover(id), window, cx);
                            },
                        )),
                )
                .into_any_element(),
        );
    }

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .children([
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_S))
                .children(filtros)
                .into_any_element(),
            div()
                .id("inspetor-lista")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.0))
                .overflow_y_scroll()
                .gap(px(2.0))
                .px(px(4.0))
                .children(linhas)
                .into_any_element(),
            if nao_lidas > 0 {
                let on_action = on_action.clone();
                div()
                    .id("inspetor-marcar-todas")
                    .px(px(theme::SPACE_S))
                    .py(px(theme::SPACE_S))
                    .text_xs()
                    .text_color(rgb(palette.accent))
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| {
                        on_action(InspectorAction::MarcarTodas, window, cx);
                    })
                    .child(format!("marcar todas como lidas ({nao_lidas})"))
                    .into_any_element()
            } else {
                div().into_any_element()
            },
        ])
        .into_any_element()
}

/// Ações do resumo do git.
fn git_elemento(
    palette: &Palette,
    git: Option<&GitResumo>,
    carregando: bool,
    on_action: Rc<impl Fn(InspectorAction, &mut Window, &mut App) + 'static>,
) -> AnyElement {
    let Some(git) = git else {
        let mut linha = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(theme::SPACE_S))
            .p(px(theme::SPACE_M))
            .text_xs()
            .text_color(rgb(palette.text_muted));
        if carregando {
            linha = linha.child(spinner(
                ElementId::Name("inspetor-git-verificando".into()),
                theme::ICON_SIZE_SM,
                rgb(palette.text_muted),
            ));
        }
        return linha.child("verificando…").into_any_element();
    };

    let mut linhas: Vec<AnyElement> = vec![
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(theme::SPACE_S))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_sm()
                    .text_color(rgb(palette.text))
                    .truncate()
                    .whitespace_nowrap()
                    .child(git.branch.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(format!("↑{} ↓{}", git.ahead, git.behind)),
            )
            .into_any_element(),
    ];

    if let Some(erro) = &git.erro {
        linhas.push(
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(erro.clone())
                .into_any_element(),
        );
    } else {
        linhas.push(linha_delta(palette, "índice", git.staged));
        linhas.push(linha_delta(palette, "árvore", git.unstaged));

        if git.conflitos > 0 {
            linhas.push(
                div()
                    .text_xs()
                    .text_color(rgb(palette.danger))
                    .child(format!("{} conflito(s)", git.conflitos))
                    .into_any_element(),
            );
        }
        if git.nao_rastreados > 0 {
            let rotulo = if git.nao_rastreados == 1 {
                "1 arquivo não rastreado".to_owned()
            } else {
                format!("{} arquivos não rastreados", git.nao_rastreados)
            };
            linhas.push(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(rotulo)
                    .into_any_element(),
            );
        }
    }

    let on_action = on_action.clone();
    let atualizar = if carregando {
        div()
            .id("inspetor-git-atualizar")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(theme::SPACE_XS))
            .text_xs()
            .text_color(rgb(palette.text_muted))
            .child(spinner(
                ElementId::Name("inspetor-git-atualizar-spinner".into()),
                theme::ICON_SIZE_SM,
                rgb(palette.text_muted),
            ))
            .child("atualizando…")
    } else {
        div()
            .id("inspetor-git-atualizar")
            .text_xs()
            .text_color(rgb(palette.accent))
            .cursor_pointer()
            .on_click(move |_: &ClickEvent, window, cx| {
                on_action(InspectorAction::Atualizar, window, cx);
            })
            .child("atualizar")
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(px(theme::SPACE_S))
        .p(px(theme::SPACE_S))
        .children(linhas)
        .child(atualizar)
        .into_any_element()
}

/// Linha `+N −N` de um eixo do diff.
fn linha_delta(palette: &Palette, rotulo: &str, delta: (u32, u32)) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_S))
        .child(
            div()
                .flex_none()
                .w(px(48.0))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(rotulo.to_owned()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.success))
                .child(format!("+{}", delta.0)),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(format!("−{}", delta.1)),
        )
        .into_any_element()
}

/// Ação em texto pequeno dentro de uma linha.
fn acao_texto(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<gpui::SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    Button::new(&palette, id, rotulo, Variante::Ghost)
        .size(Tamanho::Sm)
        .on_click(move |_: &ClickEvent, window, cx| on_click(window, cx))
        .render()
}
