//! Botão de ícone (sem rótulo): barra de título, toolbar, cabeçalho de cartão.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::spinner::spinner,
        tooltip,
    },
};

/// Botão quadrado só com ícone: hover troca fundo e cor, clique dispara `on_click`.
pub fn icon_button(
    palette: &Palette,
    id: impl Into<ElementId>,
    name: IconName,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    icon_button_tinted(palette, id, name, rgb(palette.text_muted), on_click)
}

/// Igual ao `icon_button`, com a dica que aparece no hover.
pub fn icon_button_with_hint(
    palette: &Palette,
    id: impl Into<ElementId>,
    name: IconName,
    hint: impl Into<gpui::SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    icon_button(palette, id, name, on_click).tooltip(tooltip::hint(hint, *palette))
}

/// Igual ao `icon_button`, com dica e estado de carregamento: o ícone vira spinner e o clique
/// não dispara enquanto a ação está em andamento.
pub fn icon_button_with_hint_loading(
    palette: &Palette,
    id: impl Into<ElementId>,
    name: IconName,
    hint: impl Into<gpui::SharedString>,
    carregando: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let id = id.into();
    let spinner_id = ElementId::Name(format!("{id}-spinner").into());
    let cor = rgb(palette.text_muted);
    let mut botao = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::CONTROL_HEIGHT))
        .rounded(px(theme::RADIUS_SM))
        .text_color(cor)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

    botao = if carregando {
        botao
            .cursor_default()
            .child(spinner(spinner_id, theme::ICON_SIZE, cor))
    } else {
        botao
            .hover(|style| {
                style
                    .bg(rgb(palette.surface_hover))
                    .text_color(rgb(palette.text))
            })
            .cursor_pointer()
            .child(icon(name, theme::ICON_SIZE, cor))
            .on_click(on_click)
    };

    botao.tooltip(tooltip::hint(hint, palette))
}

/// Igual ao `icon_button`, com a cor do ícone explícita (estado ativo, por exemplo).
pub fn icon_button_tinted(
    palette: &Palette,
    id: impl Into<ElementId>,
    name: IconName,
    color: gpui::Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    icon_button_sized(palette, id, name, color, theme::CONTROL_HEIGHT, on_click)
}

/// Igual ao `icon_button`, com a caixa quadrada do tamanho pedido (`CONTROL_SM` nos cantos).
pub fn icon_button_sized(
    palette: &Palette,
    id: impl Into<ElementId>,
    name: IconName,
    color: gpui::Rgba,
    lado: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(lado))
        .rounded(px(theme::RADIUS_SM))
        .text_color(color)
        .hover(|style| {
            style
                .bg(rgb(palette.surface_hover))
                .text_color(rgb(palette.text))
        })
        .cursor_pointer()
        .child(icon(name, theme::ICON_SIZE, color))
        // O botão consome o mousedown para a barra de título não arrastar a janela ao clicar.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
}
