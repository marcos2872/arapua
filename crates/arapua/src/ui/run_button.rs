//! Botão de rodar comando da barra de título (`03` §4.3).
//!
//! É o `▶ Run` da referência: um pill que abre a lista de comandos do repositório (rodar, parar,
//! adicionar). Sem nenhum script configurado, o mesmo botão vira "criar comando" e vai direto ao
//! modal — não faz sentido mostrar uma lista vazia.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, InteractiveElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        tooltip,
    },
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

/// Pill de rodar comando: o corpo roda o primário, a seta à direita (e o botão direito) abrem a
/// lista de comandos.
///
/// `na_barra` é verdadeiro na barra de título: lá o mousedown precisa parar antes de chegar no
/// arrasto da janela.
pub fn run_button(
    palette: &Palette,
    state: RunButtonState,
    na_barra: bool,
    on_run: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_menu: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<gpui::Div> {
    let palette = *palette;
    let tem_menu = matches!(state, RunButtonState::Rodar { .. });
    let (rotulo, atalho, rodando, dica) = match &state {
        RunButtonState::Rodar {
            rotulo,
            atalho,
            rodando,
        } => (
            rotulo.clone(),
            atalho.clone(),
            *rodando,
            format!("rodar {rotulo}"),
        ),
        RunButtonState::Criar => (
            "criar comando".to_owned(),
            None,
            false,
            "criar comando".to_owned(),
        ),
    };
    let on_menu = Rc::new(on_menu);

    let mut botao = div()
        .id("run-button")
        .flex()
        .items_center()
        .h(px(theme::CONTROL_SIZE - 2.0))
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .overflow_hidden();

    if tem_menu {
        let abrir = on_menu.clone();
        botao = botao.on_mouse_down(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            abrir(window, cx);
        });
    }

    let mut primario = div()
        .id("run-button-primary")
        .flex()
        .items_center()
        .gap(px(theme::SPACE_XS))
        .h_full()
        .pl(px(theme::SPACE_S))
        .pr(px(if tem_menu {
            theme::SPACE_XS
        } else {
            theme::SPACE_S
        }))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(palette.surface_hover)))
        .tooltip(tooltip::hint(dica, palette))
        .on_click(on_run);

    // O clique esquerdo não pode virar arrasto da janela.
    if na_barra {
        primario = primario.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    }

    primario = primario.child(match &state {
        RunButtonState::Criar => icon(IconName::Plus, theme::ICON_SIZE_SM, rgb(palette.accent)),
        _ => icon(IconName::Play, theme::ICON_SIZE_SM, rgb(palette.text_muted)),
    });
    primario = primario.child(div().text_xs().text_color(rgb(palette.text)).child(rotulo));

    if let Some(atalho) = atalho {
        primario = primario.child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(atalho),
        );
    }

    if rodando {
        primario = primario.child(
            div()
                .size(px(theme::DOT_SIZE))
                .rounded_full()
                .bg(rgb(palette.success)),
        );
    }

    botao = botao.child(primario);

    if tem_menu {
        let abrir = on_menu;
        let mut seta = div()
            .id("run-button-menu")
            .flex()
            .items_center()
            .justify_center()
            .h_full()
            // Alvo de 24 px (WCAG 2.5.8) para abrir a lista.
            .w(px(theme::CONTROL_SM))
            .border_l_1()
            .border_color(rgb(palette.border))
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(palette.surface_hover)))
            .tooltip(tooltip::hint("comandos do repositório", palette))
            .on_click(move |_: &ClickEvent, window, cx| abrir(window, cx))
            .child(icon(
                IconName::ChevronDown,
                theme::ICON_SIZE_SM,
                rgb(palette.text_muted),
            ));
        if na_barra {
            seta = seta.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        }
        botao = botao.child(seta);
    }

    botao
}
