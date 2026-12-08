//! Botão de rodar comando da barra de título (`03` §4.3).
//!
//! É o `▶ Run` da referência: um pill que abre a lista de comandos do repositório (rodar, parar,
//! adicionar). Sem nenhum script configurado, o mesmo botão vira "criar comando" e vai direto ao
//! modal — não faz sentido mostrar uma lista vazia.

use gpui::{
    App, ClickEvent, InteractiveElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// O que o botão mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunButtonState {
    /// Há scripts: rótulo do primário (ou "Run") e o atalho, se houver.
    Rodar {
        /// Nome do script primário.
        rotulo: String,
        /// Atalho mostrado à direita.
        atalho: Option<String>,
        /// Algum script está rodando (mostra o ponto verde).
        rodando: bool,
    },
    /// Nenhum script configurado.
    Criar,
}

/// Pill de rodar comando: esquerdo roda o primário, direito abre a lista.
///
/// `na_barra` é verdadeiro na barra de título: lá o mousedown precisa parar antes de chegar no
/// arrasto da janela.
pub fn run_button(
    palette: &Palette,
    state: RunButtonState,
    na_barra: bool,
    on_run: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_menu: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Stateful<gpui::Div> {
    let palette = *palette;
    let (rotulo, atalho, rodando) = match &state {
        RunButtonState::Rodar {
            rotulo,
            atalho,
            rodando,
        } => (rotulo.clone(), atalho.clone(), *rodando),
        RunButtonState::Criar => ("criar comando".to_owned(), None, false),
    };

    let mut botao = div()
        .id("run-button")
        .flex()
        .items_center()
        .gap(px(6.0))
        .h(px(theme::CONTROL_SIZE - 2.0))
        .px(px(10.0))
        .rounded(px(999.0))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface_hover))
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(rgb(palette.surface))
                .border_color(rgb(palette.text_muted))
        })
        .on_click(on_run)
        // Um handler por botão: o GPUI guarda um por `MouseButton`, então parar a propagação e
        // abrir a lista têm de ser a mesma closure (registrar dois `on_mouse_down(Right)` trocava
        // o primeiro pelo segundo e o menu nunca abria).
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            cx.stop_propagation();
            on_menu(event, window, cx);
        });

    // O clique esquerdo não pode virar arrasto da janela.
    if na_barra {
        botao = botao.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    }

    botao = botao.child(match state {
        RunButtonState::Criar => icon(IconName::Plus, theme::ICON_SIZE_SM, rgb(palette.accent)),
        _ => icon(IconName::Play, theme::ICON_SIZE_SM, rgb(palette.success)),
    });

    botao = botao.child(div().text_xs().text_color(rgb(palette.text)).child(rotulo));

    if let Some(atalho) = atalho {
        botao = botao.child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(atalho),
        );
    }

    if rodando {
        botao = botao.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded_full()
                .bg(rgb(palette.success)),
        );
    }

    botao
}
