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
    opcao_interna(palette, id, rotulo, selecionado, on_click, false)
}

/// Opção que entra na ordem de Tab (tela de Configurações).
pub fn opcao_focavel(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<SharedString>,
    selecionado: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    opcao_interna(palette, id, rotulo, selecionado, on_click, true)
}

fn opcao_interna(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<SharedString>,
    selecionado: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    focavel: bool,
) -> Stateful<Div> {
    let variante = if selecionado {
        Variante::Selected
    } else {
        Variante::Quiet
    };

    let mut botao = Button::new(palette, id, rotulo, variante)
        .size(Tamanho::Sm)
        .on_click(on_click);
    if focavel {
        botao = botao.focavel();
    }
    botao.render()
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
