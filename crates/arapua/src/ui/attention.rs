//! Overlay "Atenção": a fila única de quem espera o usuário (agentes e superfícies).
//!
//! Só desenho: linhas prontas e ações para o `Root`. Fechar é Esc/clique fora, saltar é Enter/clique.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::IconName,
        kit::{
            button::{Button, Tamanho, Variante},
            list::{self, EstadoDaLinha, Linha},
            modal::{self, Ancoragem},
        },
    },
};

/// Uma linha já resolvida pelo app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Título principal.
    pub titulo: String,
    /// Detalhe (worktree, agente, tempo).
    pub detalhe: String,
    /// Agente dono, quando houver (para a marca).
    pub agente: Option<String>,
}

/// O que o overlay pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Vai para o item e marca como lido.
    Saltar(usize),
    /// Marca o item como lido sem sair.
    MarcarLido(usize),
    /// Fecha o overlay.
    Fechar,
}

/// Desenha o overlay. Deve ser o último filho de um pai `relative`.
pub fn attention(
    palette: &Palette,
    itens: &[Item],
    selecao: usize,
    on_action: impl Fn(Acao, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let mut linhas: Vec<AnyElement> = Vec::new();
    if itens.is_empty() {
        linhas.push(
            div()
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_M))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("nada esperando você")
                .into_any_element(),
        );
    }

    for (indice, item) in itens.iter().enumerate() {
        let on_action = on_action.clone();
        let estado = if indice == selecao {
            EstadoDaLinha::Selecionada
        } else {
            EstadoDaLinha::Normal
        };
        let icone = item
            .agente
            .as_deref()
            .and_then(IconName::do_agente)
            .unwrap_or(IconName::Info);
        let linha = Linha::new(
            gpui::ElementId::NamedInteger(SharedString::new_static("atencao-linha"), indice as u64),
            item.titulo.clone(),
        )
        .detalhe(item.detalhe.clone())
        .icone(icone, palette.text_muted)
        .estado(estado)
        .detalhe_abaixo();
        linhas.push(
            list::row(&palette, linha, move |_: &ClickEvent, window, cx| {
                on_action(Acao::Saltar(indice), window, cx)
            })
            .into_any_element(),
        );
    }

    let marcar = {
        let on_action = on_action.clone();
        let habilitado = !itens.is_empty();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            if habilitado {
                on_action(Acao::MarcarLido(selecao), window, cx);
            }
        }
    };
    let fechar = {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            on_action(Acao::Fechar, window, cx);
        }
    };
    let backdrop = {
        let on_action = on_action.clone();
        modal::backdrop("atencao-backdrop", move |_: &ClickEvent, window, cx| {
            on_action(Acao::Fechar, window, cx);
        })
    };

    let cartao = modal::card(&palette, theme::ATTENTION_WIDTH, Ancoragem::Centro)
        .shadow_lg()
        .p(px(theme::SPACE_S))
        .gap(px(theme::SPACE_S))
        .child(modal::cabecalho(
            &palette,
            format!("atenção · {} esperando", itens.len()),
            Some((IconName::Info, palette.accent)),
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::Fechar, window, cx)
            },
        ))
        .child(
            div()
                .id("atencao-lista")
                .h(px(theme::ATTENTION_LIST_HEIGHT))
                .overflow_y_scroll()
                .child(div().flex().flex_col().gap(px(2.0)).children(linhas)),
        )
        .child(modal::rodape(
            &palette,
            Some("↑↓ navega · ↵ salta e marca lido · m marca lido · Esc fecha"),
            vec![
                Button::new(
                    &palette,
                    "atencao-marcar",
                    "marcar lido",
                    Variante::Secondary,
                )
                .size(Tamanho::Sm)
                .disabled(itens.is_empty())
                .on_click(marcar)
                .render()
                .into_any_element(),
                Button::new(&palette, "atencao-fechar", "fechar", Variante::Ghost)
                    .size(Tamanho::Sm)
                    .on_click(fechar)
                    .render()
                    .into_any_element(),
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
