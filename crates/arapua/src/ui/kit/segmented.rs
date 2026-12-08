//! Grupo de escolha exclusiva: uma fileira de botões `Quiet`, o escolhido em destaque.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, SharedString, Stateful, Styled, Window,
    div, px,
};

use crate::{
    theme::{self, Palette},
    ui::kit::button::{Button, Tamanho, Variante},
};

/// Fileira que agrupa as opções.
pub fn segmented(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).flex().flex_row().gap(px(theme::SPACE_XS))
}

/// Uma opção do grupo: `Selected` quando escolhida, `Quiet` quando não, apagada quando indisponível.
pub fn opcao(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<SharedString>,
    selecionado: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let variante = if selecionado {
        Variante::Selected
    } else {
        Variante::Quiet
    };

    Button::new(palette, id, rotulo, variante)
        .size(Tamanho::Sm)
        .on_click(on_click)
        .render()
}

/// Uma opção indisponível (sem clique, apagada).
pub fn opcao_desabilitada(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<SharedString>,
) -> Stateful<Div> {
    Button::new(palette, id, rotulo, Variante::Quiet)
        .size(Tamanho::Sm)
        .disabled(true)
        .render()
}
