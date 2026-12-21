//! Notificações: o ponto agregado de não lidas da worktree (com agente ou sem agente) e o
//! popover com a lista.
//!
//! O popover é um cartão ancorado à esquerda com camada transparente atrás — mesmo desenho do menu
//! (`ui::menu`): clicar fora fecha. `specs/001-arapua/02-interface-e-aparencia.md` §2.3.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::{
            button::{Button, Tamanho, Variante},
            modal::{self, Ancoragem},
        },
        tooltip,
    },
};

/// Uma linha do popover, com o texto já pronto (o app resolve a hora relativa).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Id da notificação.
    pub id: u64,
    /// Agente que notificou (a marca aparece antes do título).
    pub agente: Option<String>,
    /// Título.
    pub titulo: String,
    /// Corpo (vazio quando não há).
    pub corpo: String,
    /// Hora relativa (`2 min`).
    pub quando: String,
    /// Já foi lida.
    pub lida: bool,
}

/// Ponto agregado de não lidas: laranja com a contagem quando passa de uma.
pub fn ponto(
    palette: &Palette,
    id: impl Into<ElementId>,
    nao_lidas: usize,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let dica = match nao_lidas {
        1 => "1 notificação não lida".to_owned(),
        total => format!("{total} notificações não lidas"),
    };
    let texto = (nao_lidas > 1).then(|| SharedString::from(nao_lidas.to_string()));

    // Alvo de 24 px (WCAG 2.5.8); o círculo colorido continua com 14 px por dentro.
    let mut circulo = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::AGENT_BADGE_SIZE))
        .rounded(px(theme::AGENT_BADGE_SIZE / 2.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.warning))
        .text_size(px(theme::MICRO_TEXT))
        .text_color(rgb(palette.warning));

    if let Some(texto) = texto {
        circulo = circulo.child(texto);
    }

    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::CONTROL_SM))
        .rounded_full()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .tooltip(tooltip::hint(dica, *palette))
        .on_click(on_click)
        .child(circulo)
}

/// Cartão com as notificações de uma worktree. Deve ser o último filho de um pai `relative`.
pub fn popover(
    palette: &Palette,
    left: f32,
    itens: &[Item],
    nao_lidas: usize,
    on_abrir: impl Fn(u64, &mut Window, &mut App) + 'static,
    on_marcar_lidas: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_fechar: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_abrir = Rc::new(on_abrir);
    let on_fechar = Rc::new(on_fechar);

    let backdrop = modal::backdrop(
        "notificacoes-backdrop",
        move |_: &ClickEvent, window, cx| {
            on_fechar(window, cx);
        },
    );

    let mut cartao = modal::card(
        &palette,
        320.0,
        Ancoragem::Inferior {
            left: left + 12.0,
            bottom: theme::STATUS_BAR_HEIGHT + 8.0,
        },
    )
    .gap(px(theme::SPACE_XS))
    .p(px(theme::SPACE_S))
    .child(
        div()
            .px_1()
            .pb_1()
            .text_xs()
            .text_color(rgb(palette.text_muted))
            .child(SharedString::from(match nao_lidas {
                0 => "notificações".to_owned(),
                1 => "notificações · 1 não lida".to_owned(),
                total => format!("notificações · {total} não lidas"),
            })),
    );

    if itens.is_empty() {
        cartao = cartao.child(
            div()
                .px_1()
                .py_1()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("nada por aqui"),
        );
    }

    for item in itens {
        let id = item.id;
        let on_abrir = on_abrir.clone();
        let cor = if item.lida {
            palette.text_muted
        } else {
            palette.text
        };

        let marca = item
            .agente
            .as_deref()
            .and_then(IconName::do_agente)
            .map(|icone| icon(icone, 12.0, rgb(palette.text_muted)).into_any_element());

        let mut linha = div()
            .id(ElementId::NamedInteger(
                SharedString::new_static("notificacao"),
                id,
            ))
            .flex()
            .flex_col()
            .gap_1()
            .px_1()
            .py_1()
            .rounded(px(theme::RADIUS_SM))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(palette.surface_hover)))
            .on_click(move |_: &ClickEvent, window, cx| on_abrir.clone()(id, window, cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .children(marca)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .whitespace_nowrap()
                            .truncate()
                            .text_sm()
                            .text_color(rgb(cor))
                            .child(SharedString::from(item.titulo.clone())),
                    ),
            );

        let detalhe = [item.corpo.clone(), item.quando.clone()]
            .into_iter()
            .filter(|parte| !parte.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");

        if !detalhe.is_empty() {
            linha = linha.child(
                div()
                    .whitespace_nowrap()
                    .truncate()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(SharedString::from(detalhe)),
            );
        }

        cartao = cartao.child(linha);
    }

    if nao_lidas > 0 {
        cartao = cartao.child(
            Button::new(
                &palette,
                "notificacoes-marcar-lidas",
                format!("marcar todas como lidas ({nao_lidas})"),
                Variante::Ghost,
            )
            .size(Tamanho::Sm)
            .on_click(on_marcar_lidas)
            .render(),
        );
    }

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(backdrop)
        .child(cartao)
}
