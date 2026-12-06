//! Botão de ícone (sem rótulo), usado na barra de título e nas toolbars.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme,
    ui::icon::{IconName, icon},
};

/// Botão quadrado só com ícone: hover troca fundo e cor, clique dispara `on_click`.
pub fn icon_button(
    id: impl Into<ElementId>,
    name: IconName,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::CONTROL_SIZE))
        .rounded(px(theme::RADIUS_SM))
        .text_color(rgb(theme::TEXT_MUTED))
        .hover(|style| {
            style
                .bg(rgb(theme::SURFACE_HOVER))
                .text_color(rgb(theme::TEXT))
        })
        .cursor_pointer()
        .child(icon(name, theme::ICON_SIZE, rgb(theme::TEXT_MUTED)))
        // O botão consome o mousedown para a barra de título não arrastar a janela ao clicar.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
}
