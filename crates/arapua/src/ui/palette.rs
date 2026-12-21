//! Command palette (`02` §5, `03` §9, FR-040).
//!
//! Só desenho: a consulta, a ordem e a recência vêm de `core_state::paleta`. O `Root` monta o
//! catálogo com o contexto da tela (item sem contexto aparece desabilitado, não oculto) e executa o
//! item escolhido.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement, Styled, Window,
    div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        field::{Campo, field},
        list::{self, EstadoDaLinha, Linha as KitLinha},
        modal::{self, Ancoragem},
    },
};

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

    let campo = field(
        &palette,
        "palette-campo",
        Campo::new(consulta, "o que você quer fazer?")
            .caret(consulta.len(), cursor)
            .fundo(palette.background),
        {
            let on_action = on_action.clone();
            move |_, window, cx| on_action(PaletteAction::Fechar, window, cx)
        },
    )
    .into_any_element();

    let mut lista: Vec<AnyElement> = Vec::new();
    if linhas.is_empty() {
        lista.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XS))
                .px(px(theme::SPACE_S))
                .py(px(theme::SPACE_M))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text))
                        .child("Nenhum comando encontrado"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("Tente outro termo ou apague a busca para ver os comandos."),
                )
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

    modal::backdrop("palette-backdrop", {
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
                modal::card(&palette, theme::PALETTE_WIDTH, Ancoragem::Centro)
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
                    .child(div().h(px(1.0)).bg(rgb(palette.divider)))
                    // Sem rolagem: a lista é cortada em [`theme::PALETTE_MAX_ITENS`] pelo app. Um
                    // contêiner de rolagem dentro de um cartão de altura automática colapsa.
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .pt(px(4.0))
                            .children(lista),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .pt(px(theme::SPACE_XS))
                            .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .child("↑↓ navega · ↵ executa · Esc fecha"),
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
    let estado = if !linha.habilitada {
        EstadoDaLinha::Desabilitada
    } else if selecionada {
        EstadoDaLinha::Selecionada
    } else {
        EstadoDaLinha::Normal
    };

    let mut item = KitLinha::new(
        gpui::ElementId::NamedInteger(
            gpui::SharedString::new_static("palette-linha"),
            indice as u64,
        ),
        linha.titulo.clone(),
    )
    .estado(estado)
    .detalhe_abaixo()
    .altura(theme::LIST_ROW_HEIGHT + 8.0);

    if let Some(subtitulo) = &linha.subtitulo {
        item = item.detalhe(subtitulo.clone());
    }

    if let Some(atalho) = &linha.atalho {
        item = item.atalho(atalho.clone());
    }

    list::row(palette, item, on_click).into_any_element()
}
