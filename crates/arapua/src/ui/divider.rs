//! Divisor arrastável entre painéis: linha de 1 px em repouso, faixa com alça no hover.
//!
//! A área de hit continua maior que a linha (padrão de agarrar do sistema); no hover ela acende
//! com três pontos para dizer que aquele espaço redimensiona.

use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, Stateful, Styled, Window, div, px, rgb,
};

use crate::theme::{self, Palette};

/// `vertical` = divisor entre colunas (linha vertical, pontos em coluna).
pub fn divisor(
    palette: &Palette,
    id: impl Into<ElementId>,
    grupo: impl Into<SharedString>,
    vertical: bool,
    on_mouse_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let grupo: SharedString = grupo.into();

    let linha = if vertical {
        div()
            .flex_none()
            .w(px(1.0))
            .h_full()
            .bg(rgb(palette.divider))
            .into_any_element()
    } else {
        div()
            .flex_none()
            .h(px(1.0))
            .w_full()
            .bg(rgb(palette.divider))
            .into_any_element()
    };

    let ponto = || {
        div()
            .size(px(theme::DIVIDER_DOT_SIZE))
            .rounded_full()
            .bg(rgb(palette.accent))
    };
    let alca = if vertical {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(theme::DIVIDER_DOT_GAP))
            .child(ponto())
            .child(ponto())
            .child(ponto())
    } else {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(theme::DIVIDER_DOT_GAP))
            .child(ponto())
            .child(ponto())
            .child(ponto())
    };

    let mut raiz = div()
        .id(id.into())
        .group(grupo.clone())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .hover(move |style| style.bg(rgb(palette.accent_soft)))
        .on_mouse_down(MouseButton::Left, on_mouse_down);

    raiz = if vertical {
        raiz.w(px(theme::DIVIDER)).h_full().cursor_col_resize()
    } else {
        raiz.h(px(theme::DIVIDER)).w_full().cursor_row_resize()
    };

    raiz.child(linha).child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .invisible()
                    .group_hover(grupo, |style| style.visible())
                    .child(alca),
            ),
    )
}
