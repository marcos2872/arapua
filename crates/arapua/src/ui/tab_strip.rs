//! Strip de abas de um painel.

use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::theme::{self, Palette};

/// Faixa de abas com as ações do painel à direita.
///
/// Recebe as abas já montadas (cada uma com os seus callbacks) e os botões de ação, para não
/// conhecer ids, estado nem o que é uma aba de verdade.
pub fn tab_strip(
    palette: &Palette,
    tabs: impl IntoIterator<Item = impl IntoElement>,
    actions: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    let mut strip = div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(theme::TAB_STRIP_HEIGHT))
        .flex_none()
        .bg(rgb(palette.background))
        .border_b_1()
        .border_color(rgb(palette.divider));

    for tab in tabs {
        strip = strip.child(tab);
    }

    let mut actions_row = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .px_1()
        .flex_1()
        .justify_end();

    for action in actions {
        actions_row = actions_row.child(action);
    }

    strip.child(actions_row)
}
