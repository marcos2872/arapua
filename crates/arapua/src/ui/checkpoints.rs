//! Overlay de checkpoints da worktree: lista, salva, restaura e descarta snapshots.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        button::{Button, Tamanho, Variante},
        list::{self, EstadoDaLinha, Linha},
        modal::{self, Ancoragem},
    },
};

/// Um checkpoint pronto para desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Id curto.
    pub id: String,
    /// Commit do snapshot (curto).
    pub commit: String,
    /// Quando foi criado.
    pub quando: String,
}

/// O que o overlay pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Restaura o snapshot selecionado (o app confirma antes).
    Restaurar(usize),
    /// Descarta a ref do snapshot selecionado (o app confirma antes).
    Descartar(usize),
    /// Salva um snapshot novo agora.
    Salvar,
    /// Fecha o overlay.
    Fechar,
}

/// Desenha os checkpoints.
pub fn checkpoints(
    palette: &Palette,
    worktree: &str,
    itens: &[Item],
    selecao: usize,
    erro: Option<&str>,
    on_action: impl Fn(Acao, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let backdrop = {
        let on_action = on_action.clone();
        modal::backdrop("checkpoints-backdrop", move |_: &ClickEvent, window, cx| {
            on_action(Acao::Fechar, window, cx);
        })
    };

    let mut linhas: Vec<AnyElement> = Vec::new();
    if itens.is_empty() {
        linhas.push(
            div()
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_M))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("nenhum checkpoint nesta worktree")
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
        let linha = Linha::new(
            gpui::ElementId::NamedInteger(
                SharedString::new_static("checkpoint-linha"),
                indice as u64,
            ),
            item.quando.clone(),
        )
        .detalhe(format!("{} · {}", item.id, item.commit))
        .estado(estado)
        .detalhe_abaixo();
        linhas.push(
            list::row(&palette, linha, move |_: &ClickEvent, window, cx| {
                on_action(Acao::Restaurar(indice), window, cx)
            })
            .into_any_element(),
        );
    }

    let selecionado = !itens.is_empty();
    let btn = |id: &'static str,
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

    let cartao = modal::card(&palette, theme::ATTENTION_WIDTH, Ancoragem::Centro)
        .shadow_lg()
        .p(px(theme::SPACE_S))
        .gap(px(theme::SPACE_S))
        .child(modal::cabecalho(
            &palette,
            format!("checkpoints · {worktree}"),
            None,
            {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window, cx| on_action(Acao::Fechar, window, cx)
            },
        ))
        .children(erro.map(|erro| {
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(SharedString::from(erro.to_owned()))
        }))
        .child(
            div()
                .id("checkpoints-lista")
                .h(px(theme::ATTENTION_LIST_HEIGHT))
                .overflow_y_scroll()
                .child(div().flex().flex_col().gap(px(2.0)).children(linhas)),
        )
        .child(modal::rodape(
            &palette,
            Some("↑↓ escolhe · ↵ restaura · d descarta · n salva agora · Esc fecha"),
            vec![
                btn(
                    "checkpoint-salvar",
                    "salvar agora",
                    Variante::Secondary,
                    Acao::Salvar,
                    true,
                ),
                btn(
                    "checkpoint-descartar",
                    "descartar",
                    Variante::Danger,
                    Acao::Descartar(selecao),
                    selecionado,
                ),
                btn(
                    "checkpoint-restaurar",
                    "restaurar",
                    Variante::Primary,
                    Acao::Restaurar(selecao),
                    selecionado,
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
