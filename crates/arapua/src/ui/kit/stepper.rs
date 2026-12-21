//! `[−] valor [+]` com as pontas apagadas no limite.

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
    rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::button::{Button, Tamanho, Variante},
};

/// Valor com os dois botões; a ponta desabilitada não responde ao clique.
pub fn stepper(
    palette: &Palette,
    id: impl Into<SharedString>,
    valor: impl Into<SharedString>,
    no_minimo: bool,
    no_maximo: bool,
    on_menos: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_mais: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let id: SharedString = id.into();

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_S))
        .child(
            Button::new(
                &palette,
                ElementId::Name(format!("{id}-menos").into()),
                "−",
                Variante::Quiet,
            )
            .size(Tamanho::Square)
            .focavel()
            .disabled(no_minimo)
            .on_click(on_menos)
            .render(),
        )
        .child(
            div()
                .w(px(56.0))
                .text_sm()
                .text_color(rgb(palette.text))
                .child(valor.into()),
        )
        .child(
            Button::new(
                &palette,
                ElementId::Name(format!("{id}-mais").into()),
                "+",
                Variante::Quiet,
            )
            .size(Tamanho::Square)
            .focavel()
            .disabled(no_maximo)
            .on_click(on_mais)
            .render(),
        )
}
