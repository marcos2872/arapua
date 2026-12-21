//! Camada modal: véu, cartão, cabeçalho e rodapé.
//!
//! Todo overlay do app era montado à mão (`absolute top_0 left_0 size_full` + cartão com borda),
//! com o `backdrop` duplicado em `menu.rs` e `palette.rs`. Aqui o véu e o cartão existem uma vez.

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::button::{Button, Variante},
        tooltip,
    },
};

/// Camada transparente que fecha ao clique de fora e come o mousedown dos elementos de baixo.
///
/// O `occlude` é o que impede o clique no botão que abriu o cartão de chegar nele por baixo do véu
/// (fechando e reabrindo no mesmo clique).
pub fn backdrop<F>(id: impl Into<ElementId>, on_close: F) -> Stateful<Div>
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    div()
        .id(id)
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(MouseButton::Left, |_, _, _| {})
        .on_click(on_close)
}

/// Véu escuro que só cobre a tela (diálogo que não fecha no clique de fora).
pub fn veu(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(theme::OVERLAY_SCRIM))
        .on_mouse_down(MouseButton::Left, |_, _, _| {})
}

/// Onde o cartão ancora.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ancoragem {
    /// Dentro do pai, centralizado.
    Centro,
    /// Flutuando num ponto fixo (menus e popovers).
    Ponto {
        /// Distância da esquerda.
        left: f32,
        /// Distância do topo.
        top: f32,
    },
    /// Colado embaixo, para o cartão crescer para cima sem cobrir o prompt da aba.
    Inferior {
        /// Distância da esquerda.
        left: f32,
        /// Distância da base.
        bottom: f32,
    },
}

/// Cartão da camada: fundo, borda, raio e o `occlude` que protege o clique.
pub fn card(palette: &Palette, largura: f32, ancoragem: Ancoragem) -> Div {
    let cartao = div()
        .occlude()
        .flex()
        .flex_col()
        .w(px(largura))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border));

    match ancoragem {
        Ancoragem::Centro => cartao,
        Ancoragem::Ponto { left, top } => cartao.absolute().top(px(top)).left(px(left)),
        Ancoragem::Inferior { left, bottom } => cartao.absolute().bottom(px(bottom)).left(px(left)),
    }
}

/// Cabeçalho do cartão: ícone opcional, título à esquerda e fechar à direita.
pub fn cabecalho(
    palette: &Palette,
    titulo: impl Into<gpui::SharedString>,
    icone: Option<(IconName, u32)>,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let mut esquerda = div().flex().items_center().gap(px(theme::SPACE_S)).child(
        div()
            .text_sm()
            .text_color(rgb(palette.text))
            .child(titulo.into()),
    );

    if let Some((nome, cor)) = icone {
        esquerda = div()
            .flex()
            .items_center()
            .gap(px(theme::SPACE_S))
            .child(icon(nome, theme::ICON_SIZE_SM, rgb(cor)))
            .child(esquerda);
    }

    div()
        .flex()
        .justify_between()
        .items_center()
        .child(esquerda)
        .child(
            Button::new(&palette, "modal-fechar", "×", Variante::Ghost)
                .on_click(on_close)
                .render()
                .tooltip(tooltip::hint("fechar", palette)),
        )
}

/// Rodapé: dica à esquerda, ações à direita.
pub fn rodape(palette: &Palette, dica: Option<&str>, acoes: Vec<AnyElement>) -> impl IntoElement {
    let palette = *palette;

    div()
        .flex()
        .justify_between()
        .items_center()
        .gap(px(theme::SPACE_S))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .whitespace_nowrap()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(dica.unwrap_or_default().to_owned()),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(theme::SPACE_S))
                .children(acoes),
        )
}
