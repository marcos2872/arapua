//! Dica (tooltip) dos botões: uma linha de texto sobre a superfície do tema.
//!
//! O GPUI pede uma `AnyView` para o `tooltip`, então a dica é uma view mínima criada no hover —
//! enquanto o mouse está fora, nada é alocado.

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px, rgb,
};

use crate::theme::{self, Palette};

/// View mínima só para servir de tooltip.
pub struct Hint {
    /// Texto mostrado.
    text: SharedString,
    /// Cores do tema no momento em que a dica foi criada.
    palette: Palette,
}

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py(px(theme::SPACE_XS))
            .rounded(px(theme::RADIUS_SM))
            .bg(rgb(self.palette.surface))
            .border_1()
            .border_color(rgb(self.palette.border))
            .text_xs()
            .text_color(rgb(self.palette.text_muted))
            .child(self.text.clone())
    }
}

/// Constrói a dica para `Estado Do Elemento::tooltip`.
pub fn hint(
    text: impl Into<SharedString>,
    palette: Palette,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();

    move |_, cx| {
        cx.new(|_| Hint {
            text: text.clone(),
            palette,
        })
        .into()
    }
}
