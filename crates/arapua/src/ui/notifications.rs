//! Notificações: o ponto de não lida (só para notificação sem agente, que não tem marca para
//! colorir) e o popover com a lista.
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

/// Ponto de não lida: laranja com a contagem quando passa de uma.
pub fn ponto(
    palette: &Palette,
    chave: impl Into<SharedString>,
    nao_lidas: usize,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let chave = chave.into();
    let dica = match nao_lidas {
        1 => "1 notificação não lida".to_owned(),
        total => format!("{total} notificações não lidas"),
    };
    let texto = (nao_lidas > 1).then(|| SharedString::from(nao_lidas.to_string()));

    let mut ponto = div()
        .id(ElementId::Name(format!("nao-lida-{chave}").into()))
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::AGENT_BADGE_SIZE))
        .rounded(px(theme::AGENT_BADGE_SIZE / 2.0))
        .bg(rgb(palette.warning))
        .text_size(px(9.0))
        .text_color(rgb(palette.background))
        .cursor_pointer()
        .tooltip(tooltip::hint(dica, *palette))
        .on_click(on_click);

    if let Some(texto) = texto {
        ponto = ponto.child(texto);
    }

    ponto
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

    let backdrop = div()
        .id(ElementId::Name("notificacoes-backdrop".into()))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {})
        .on_click(move |_: &ClickEvent, window, cx| on_fechar(window, cx));

    let mut cartao = div()
        .id(ElementId::Name("notificacoes-cartao".into()))
        .absolute()
        .top(px(theme::TITLE_BAR_HEIGHT + 8.0))
        .left(px(left + 12.0))
        .flex()
        .flex_col()
        .gap_1()
        .w(px(320.0))
        .p_2()
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {})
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
            .id(ElementId::Name(format!("notificacao-{id}").into()))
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
            div()
                .id(ElementId::Name("notificacoes-marcar-lidas".into()))
                .flex()
                .items_center()
                .px_1()
                .py_1()
                .rounded(px(theme::RADIUS_SM))
                .text_xs()
                .text_color(rgb(palette.accent))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .child(SharedString::from(format!(
                    "marcar todas como lidas ({nao_lidas})"
                )))
                .on_click(on_marcar_lidas),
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
