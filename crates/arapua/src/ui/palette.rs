//! Command palette (`02` §5, `03` §9, FR-040).
//!
//! Só desenho: a consulta, a ordem e a recência vêm de `core_state::paleta`. O `Root` monta o
//! catálogo com o contexto da tela (item sem contexto aparece desabilitado, não oculto) e executa o
//! item escolhido.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::theme::{self, Palette};

/// Item pronto para desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linha {
    /// Texto principal.
    pub titulo: String,
    /// Texto secundário (motivo, quando desabilitado).
    pub subtitulo: Option<String>,
    /// Atalho mostrado à direita.
    pub atalho: Option<String>,
    /// Falso = cinza e sem clique.
    pub habilitada: bool,
}

/// O que a palette pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    /// Executa o item (índice no catálogo).
    Executar(usize),
    /// Fecha sem executar.
    Fechar,
}

/// Desenha a palette, centrada, sobre uma camada de tela cheia.
pub fn palette(
    palette: &Palette,
    consulta: &str,
    linhas: &[Linha],
    selecao: Option<usize>,
    cursor: bool,
    on_action: impl Fn(PaletteAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action = Rc::new(on_action);

    let campo = if consulta.is_empty() {
        div()
            .text_sm()
            .text_color(rgb(palette.text_muted))
            .child("o que você quer fazer?")
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_row()
            .items_center()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .text_sm()
            .text_color(rgb(palette.text))
            .child(
                div()
                    .flex_none()
                    .truncate()
                    .whitespace_nowrap()
                    .child(consulta.to_owned()),
            )
            .child(div().w(px(1.0)).h(px(14.0)).ml(px(1.0)).bg(rgb(if cursor {
                palette.accent
            } else {
                palette.surface
            })))
            .into_any_element()
    };

    let mut lista: Vec<AnyElement> = Vec::new();
    if linhas.is_empty() {
        lista.push(
            div()
                .px(px(theme::SPACE_M))
                .py(px(theme::SPACE_S))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("nada encontrado")
                .into_any_element(),
        );
    }

    for (indice, linha) in linhas.iter().enumerate() {
        lista.push(linha_da_palette(
            &palette,
            indice,
            linha,
            selecao == Some(indice),
            {
                let on_action = on_action.clone();
                move |_, window, cx| on_action(PaletteAction::Executar(indice), window, cx)
            },
        ));
    }

    backdrop("palette-backdrop", {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(PaletteAction::Fechar, window, cx)
    })
    .child(
        div()
            .occlude()
            .absolute()
            .top(px(theme::TITLE_BAR_HEIGHT + 48.0))
            .left_0()
            .w_full()
            .flex()
            .justify_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(theme::PALETTE_WIDTH))
                    .rounded(px(theme::RADIUS_SM))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .bg(rgb(palette.surface))
                    .shadow_lg()
                    .p(px(theme::SPACE_S))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .h(px(32.0))
                            .px(px(theme::SPACE_S))
                            .child(campo),
                    )
                    .child(div().h(px(1.0)).bg(rgb(palette.border)))
                    // Sem rolagem: a lista é cortada em [`theme::PALETTE_MAX_ITENS`] pelo app. Um
                    // contêiner de rolagem dentro de um cartão de altura automática colapsa.
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .pt(px(4.0))
                            .children(lista),
                    ),
            ),
    )
}

/// Uma linha do resultado.
fn linha_da_palette(
    palette: &Palette,
    indice: usize,
    linha: &Linha,
    selecionada: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let cor = if linha.habilitada {
        palette.text
    } else {
        palette.text_muted
    };

    let fundo = if selecionada && linha.habilitada {
        palette.surface_hover
    } else {
        palette.surface
    };

    let mut detalhes: Vec<AnyElement> = Vec::new();
    if let Some(subtitulo) = &linha.subtitulo {
        detalhes.push(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .truncate()
                .child(subtitulo.clone())
                .into_any_element(),
        );
    }

    let conteudo = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .overflow_hidden()
        .gap_1()
        .child(
            div()
                .text_sm()
                .text_color(rgb(cor))
                .truncate()
                .whitespace_nowrap()
                .child(linha.titulo.clone()),
        )
        .children(detalhes);

    let mut atalho: Vec<AnyElement> = Vec::new();
    if let Some(chord) = &linha.atalho {
        atalho.push(
            div()
                .flex_none()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(chord.clone())
                .into_any_element(),
        );
    }

    let linha_elemento = div()
        .id(ElementId::Name(format!("palette-linha-{indice}").into()))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_S))
        .px(px(theme::SPACE_S))
        .py(px(4.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(fundo))
        .child(conteudo)
        .children(atalho);

    if linha.habilitada {
        linha_elemento
            .cursor_pointer()
            .on_click(on_click)
            .into_any_element()
    } else {
        linha_elemento.into_any_element()
    }
}

/// Camada transparente de tela cheia: clique fora fecha.
fn backdrop(
    key: &'static str,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(ElementId::Name(key.into()))
        // `occlude` tira o mouse dos elementos de baixo: o clique não chega à PTY.
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(MouseButton::Left, |_, _, _| {})
        .on_click(on_close)
}
