//! Overlay "Broadcast": escreve a mensagem, confirma os alvos e mostra o relatório por alvo.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        button::{Button, Tamanho, Variante},
        field::{Campo, field},
        modal::{self, Ancoragem},
    },
};

/// Etapa do fluxo de broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etapa {
    /// Digitando o texto.
    Editar,
    /// Confirmando alvos.
    Confirmar,
    /// Mostrando o que aconteceu em cada alvo.
    Relatorio,
}

/// Um resultado por alvo no relatório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultado {
    /// Nome do alvo (aba/agente).
    pub alvo: String,
    /// `true` quando o texto foi escrito na PTY.
    pub enviado: bool,
    /// Motivo em caso de falha.
    pub motivo: String,
}

/// O que o overlay pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Volta uma etapa (ou fecha quando em edição).
    Voltar,
    /// Avança para a confirmação.
    Confirmar,
    /// Executa o envio (na confirmação).
    Enviar,
    /// Fecha no relatório.
    Fechar,
}

/// Dados prontos para desenhar.
pub struct Props<'a> {
    /// Descrição do escopo (`worktree ativa` ou `todos os projetos`).
    pub escopo: &'a str,
    /// Texto digitado.
    pub texto: &'a str,
    /// Etapa atual.
    pub etapa: Etapa,
    /// Alvos que receberão o texto.
    pub alvos: &'a [String],
    /// Relatório por alvo.
    pub relatorio: &'a [Resultado],
    /// Fase do cursor piscante.
    pub cursor: bool,
    /// Posição do cursor no texto (byte).
    pub caret: usize,
}

/// Desenha o broadcast. Deve ser o último filho de um pai `relative`.
pub fn broadcast(
    palette: &Palette,
    props: Props<'_>,
    on_action: impl Fn(Acao, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let backdrop = {
        let on_action = on_action.clone();
        modal::backdrop("broadcast-backdrop", move |_: &ClickEvent, window, cx| {
            on_action(Acao::Fechar, window, cx);
        })
    };

    let corpo: AnyElement = match props.etapa {
        Etapa::Editar => field(
            &palette,
            "broadcast-campo",
            Campo::new(props.texto, "texto para os agentes")
                .caret(props.caret, props.cursor)
                .fundo(palette.background),
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::Confirmar, window, cx)
            },
        )
        .into_any_element(),
        Etapa::Confirmar => div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_S))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text))
                    .child("enviar para os agentes vivos:"),
            )
            .child(
                div()
                    .id("broadcast-alvos")
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .max_h(px(theme::ATTENTION_LIST_HEIGHT))
                    .overflow_y_scroll()
                    .children(props.alvos.iter().map(|alvo| {
                        div()
                            .px(px(theme::SPACE_S))
                            .py(px(theme::SPACE_XS))
                            .rounded(px(theme::RADIUS_SM))
                            .bg(rgb(palette.surface_hover))
                            .text_xs()
                            .text_color(rgb(palette.text))
                            .child(SharedString::from(alvo.clone()))
                            .into_any_element()
                    })),
            )
            .child(
                div()
                    .p(px(theme::SPACE_S))
                    .rounded(px(theme::RADIUS_SM))
                    .bg(rgb(palette.background))
                    .text_sm()
                    .text_color(rgb(palette.text))
                    .child(format!("“{}”", props.texto)),
            )
            .into_any_element(),
        Etapa::Relatorio => div()
            .id("broadcast-relatorio")
            .flex()
            .flex_col()
            .gap(px(2.0))
            .max_h(px(theme::ATTENTION_LIST_HEIGHT))
            .overflow_y_scroll()
            .children(props.relatorio.iter().map(|item| {
                let cor = if item.enviado {
                    palette.success
                } else {
                    palette.danger
                };
                let detalhe = if item.enviado {
                    "enviado".to_owned()
                } else if item.motivo.is_empty() {
                    "não enviado".to_owned()
                } else {
                    format!("falhou: {}", item.motivo)
                };
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .gap(px(theme::SPACE_S))
                    .px(px(theme::SPACE_S))
                    .py(px(theme::SPACE_XS))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .truncate()
                            .whitespace_nowrap()
                            .text_sm()
                            .text_color(rgb(palette.text))
                            .child(SharedString::from(item.alvo.clone())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(rgb(cor))
                            .child(SharedString::from(detalhe)),
                    )
                    .into_any_element()
            }))
            .into_any_element(),
    };

    let botoes: Vec<AnyElement> = match props.etapa {
        Etapa::Editar => vec![
            Button::new(&palette, "broadcast-voltar", "cancelar", Variante::Ghost)
                .size(Tamanho::Sm)
                .on_click({
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(Acao::Fechar, window, cx)
                    }
                })
                .render()
                .into_any_element(),
            Button::new(
                &palette,
                "broadcast-confirmar",
                "revisar",
                Variante::Primary,
            )
            .size(Tamanho::Sm)
            .disabled(props.texto.trim().is_empty())
            .on_click({
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(Acao::Confirmar, window, cx)
                }
            })
            .render()
            .into_any_element(),
        ],
        Etapa::Confirmar => vec![
            Button::new(&palette, "broadcast-voltar", "voltar", Variante::Ghost)
                .size(Tamanho::Sm)
                .on_click({
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(Acao::Voltar, window, cx)
                    }
                })
                .render()
                .into_any_element(),
            Button::new(&palette, "broadcast-enviar", "enviar", Variante::Primary)
                .size(Tamanho::Sm)
                .disabled(props.alvos.is_empty())
                .on_click({
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(Acao::Enviar, window, cx)
                    }
                })
                .render()
                .into_any_element(),
        ],
        Etapa::Relatorio => vec![
            Button::new(&palette, "broadcast-fechar", "fechar", Variante::Primary)
                .size(Tamanho::Sm)
                .on_click({
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(Acao::Fechar, window, cx)
                    }
                })
                .render()
                .into_any_element(),
        ],
    };

    let dica = match props.etapa {
        Etapa::Editar => "digite o texto · ↵ revisa · Esc fecha",
        Etapa::Confirmar => "↵ envia · Esc volta",
        Etapa::Relatorio => "Esc fecha",
    };

    let cartao = modal::card(&palette, theme::BROADCAST_WIDTH, Ancoragem::Centro)
        .shadow_lg()
        .p(px(theme::SPACE_S))
        .gap(px(theme::SPACE_S))
        .child(modal::cabecalho(
            &palette,
            format!("broadcast · {}", props.escopo),
            None,
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::Fechar, window, cx)
            },
        ))
        .child(corpo)
        .child(modal::rodape(&palette, Some(dica), botoes));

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
