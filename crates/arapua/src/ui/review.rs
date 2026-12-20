//! Overlay "Revisão": lista de arquivos alterados e diff do arquivo selecionado.
//!
//! Só desenho: o `Root` lê o git fora da thread de UI, executa stage/commit/descarte e mantém a
//! confirmação. Operações destrutivas nunca acontecem sem confirmação.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        button::{Button, Tamanho, Variante},
        field::{Campo, field},
        list::{self, EstadoDaLinha, Linha},
        modal::{self, Ancoragem},
    },
};

/// Um arquivo na coluna esquerda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arquivo {
    /// Caminho relativo.
    pub caminho: String,
    /// Rótulo curto (`staged`, `modificado`, `novo`…).
    pub rotulo: String,
    /// Tem alteração preparada.
    pub staged: bool,
    /// Tem alteração na árvore de trabalho.
    pub unstaged: bool,
    /// Não rastreado.
    pub nao_rastreado: bool,
}

/// O que a tela pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Seleciona um arquivo.
    Selecionar(usize),
    /// Prepara o arquivo selecionado (`git add`).
    Preparar(usize),
    /// Tira o arquivo selecionado do índice.
    Despreparar(usize),
    /// Descarta as alterações (o app pede confirmação antes).
    Descartar(usize),
    /// Entra na edição da mensagem de commit.
    EditarCommit,
    /// Faz o commit com a mensagem digitada.
    ConfirmarCommit,
    /// Recarrega a lista/diff.
    Atualizar,
    /// Abre a worktree no lazygit/gerenciador configurado.
    AbrirExterno,
    /// Fecha o overlay.
    Fechar,
}

/// Estado de desenho da revisão.
pub struct Props<'a> {
    /// Nome da worktree.
    pub worktree: &'a str,
    /// Arquivos alterados.
    pub arquivos: &'a [Arquivo],
    /// Índice selecionado.
    pub selecao: usize,
    /// Diff do arquivo selecionado (texto já pronto).
    pub diff: &'a str,
    /// Erro ao ler o diff, se houver.
    pub diff_erro: Option<&'a str>,
    /// Lista ou diff ainda carregando.
    pub carregando: bool,
    /// Erro de leitura/ação.
    pub erro: Option<&'a str>,
    /// Campo de mensagem de commit em edição.
    pub editando_commit: bool,
    /// Mensagem digitada.
    pub mensagem_commit: &'a str,
    /// Fase do cursor piscante.
    pub cursor: bool,
    /// Posição do cursor na mensagem (byte).
    pub caret: usize,
}

/// Desenha a revisão. Deve ser o último filho de um pai `relative`.
pub fn review(
    palette: &Palette,
    props: Props<'_>,
    on_action: impl Fn(Acao, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let backdrop = {
        let on_action = on_action.clone();
        modal::backdrop("revisao-backdrop", move |_: &ClickEvent, window, cx| {
            on_action(Acao::Fechar, window, cx);
        })
    };

    let selecionado = props.arquivos.get(props.selecao);
    let mut lista: Vec<AnyElement> = Vec::new();
    if props.arquivos.is_empty() && !props.carregando {
        lista.push(
            div()
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_M))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("nenhuma alteração na worktree")
                .into_any_element(),
        );
    }
    for (indice, arquivo) in props.arquivos.iter().enumerate() {
        let on_action = on_action.clone();
        let estado = if indice == props.selecao {
            EstadoDaLinha::Selecionada
        } else {
            EstadoDaLinha::Normal
        };
        let linha = Linha::new(
            ElementId::NamedInteger(SharedString::new_static("revisao-arquivo"), indice as u64),
            arquivo.caminho.clone(),
        )
        .detalhe(arquivo.rotulo.clone())
        .estado(estado)
        .detalhe_abaixo()
        .pequena();
        lista.push(
            list::row(&palette, linha, move |_: &ClickEvent, window, cx| {
                on_action(Acao::Selecionar(indice), window, cx)
            })
            .into_any_element(),
        );
    }

    let mut linhas_diff: Vec<AnyElement> = Vec::new();
    if props.carregando {
        linhas_diff.push(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("carregando…")
                .into_any_element(),
        );
    } else if let Some(erro) = props.diff_erro {
        linhas_diff.push(
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(SharedString::from(erro.to_owned()))
                .into_any_element(),
        );
    } else if props.diff.is_empty() {
        linhas_diff.push(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("selecione um arquivo")
                .into_any_element(),
        );
    } else {
        for linha in props.diff.lines().take(600) {
            let cor = if linha.starts_with('+') && !linha.starts_with("+++") {
                palette.success
            } else if linha.starts_with('-') && !linha.starts_with("---") {
                palette.danger
            } else if linha.starts_with("@@") {
                palette.accent
            } else if linha.starts_with("──") || linha.starts_with("diff --git") {
                palette.text_muted
            } else {
                palette.text
            };
            linhas_diff.push(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_xs()
                    .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                    .text_color(rgb(cor))
                    .child(SharedString::from(linha.to_owned()))
                    .into_any_element(),
            );
        }
    }

    let acao_btn = |id: &'static str,
                    rotulo: &'static str,
                    variante: Variante,
                    acao: Acao,
                    habilitado: bool| {
        let on_action = on_action.clone();
        Button::new(&palette, id, rotulo, variante)
            .size(Tamanho::Sm)
            .disabled(!habilitado)
            .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                on_action(acao, window, cx);
            })
            .render()
            .into_any_element()
    };

    let pode_preparar = selecionado.is_some_and(|a| a.unstaged || a.nao_rastreado);
    let pode_despreparar = selecionado.is_some_and(|a| a.staged);
    let pode_descartar = selecionado.is_some();
    let pode_commitar = !props.arquivos.is_empty() || !props.mensagem_commit.trim().is_empty();

    let campo_commit = if props.editando_commit {
        field(
            &palette,
            "revisao-commit-campo",
            Campo::new(props.mensagem_commit, "mensagem do commit")
                .caret(props.caret, props.cursor)
                .fundo(palette.background),
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::EditarCommit, window, cx)
            },
        )
        .into_any_element()
    } else {
        div()
            .flex_1()
            .min_w(px(0.0))
            .truncate()
            .whitespace_nowrap()
            .text_xs()
            .text_color(rgb(if props.mensagem_commit.is_empty() {
                palette.text_muted
            } else {
                palette.text
            }))
            .child(if props.mensagem_commit.is_empty() {
                "c para escrever a mensagem do commit".to_owned()
            } else {
                props.mensagem_commit.to_owned()
            })
            .into_any_element()
    };

    let cartao = modal::card(&palette, theme::REVIEW_WIDTH, Ancoragem::Centro)
        .shadow_lg()
        .p(px(theme::SPACE_S))
        .gap(px(theme::SPACE_S))
        .child(modal::cabecalho(
            &palette,
            format!("revisão · {}", props.worktree),
            None,
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::Fechar, window, cx)
            },
        ))
        .children(props.erro.map(|erro| {
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(SharedString::from(erro.to_owned()))
        }))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(theme::SPACE_S))
                .h(px(theme::REVIEW_DIFF_HEIGHT))
                .child(
                    div()
                        .id("revisao-lista")
                        .flex_none()
                        .w(px(theme::REVIEW_LIST_WIDTH))
                        .h_full()
                        .overflow_y_scroll()
                        .border_1()
                        .border_color(rgb(palette.border))
                        .rounded(px(theme::RADIUS_SM))
                        .child(div().flex().flex_col().gap(px(2.0)).children(lista)),
                )
                .child(
                    div()
                        .id("revisao-diff")
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .overflow_y_scroll()
                        .overflow_x_hidden()
                        .p(px(theme::SPACE_S))
                        .rounded(px(theme::RADIUS_SM))
                        .bg(rgb(palette.terminal_bg))
                        .child(div().flex().flex_col().children(linhas_diff)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_S))
                .child(campo_commit)
                .child(acao_btn(
                    "revisao-commit",
                    "commit",
                    Variante::Primary,
                    if props.editando_commit {
                        Acao::ConfirmarCommit
                    } else {
                        Acao::EditarCommit
                    },
                    pode_commitar,
                ))
                .child(acao_btn(
                    "revisao-preparar",
                    "preparar",
                    Variante::Secondary,
                    Acao::Preparar(props.selecao),
                    pode_preparar,
                ))
                .child(acao_btn(
                    "revisao-despreparar",
                    "despreparar",
                    Variante::Secondary,
                    Acao::Despreparar(props.selecao),
                    pode_despreparar,
                ))
                .child(acao_btn(
                    "revisao-descartar",
                    "descartar",
                    Variante::Danger,
                    Acao::Descartar(props.selecao),
                    pode_descartar,
                )),
        )
        .child(modal::rodape(
            &palette,
            Some("↑↓ arquivo · s prepara/desprepara · d descarta · c commit · r recarrega · g abre externo · Esc fecha"),
            vec![
                acao_btn(
                    "revisao-atualizar",
                    "atualizar",
                    Variante::Ghost,
                    Acao::Atualizar,
                    true,
                ),
                acao_btn(
                    "revisao-externo",
                    "abrir no lazygit",
                    Variante::Ghost,
                    Acao::AbrirExterno,
                    true,
                ),
            ],
        ));

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(backdrop)
        .child(cartao)
}
