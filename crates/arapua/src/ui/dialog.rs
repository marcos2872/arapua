//! Diálogo modal de confirmação.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::theme::{self, Palette};

/// Conteúdo do diálogo.
#[derive(Debug, Clone)]
pub struct DialogProps {
    /// Título curto.
    pub title: SharedString,
    /// Texto explicando a consequência.
    pub message: SharedString,
    /// Rótulo do botão de confirmar.
    pub confirm_label: SharedString,
}

impl DialogProps {
    /// Diálogo com título, mensagem e rótulo do botão.
    pub fn new(title: &str, message: &str, confirm_label: &str) -> Self {
        Self {
            title: title.to_owned().into(),
            message: message.to_owned().into(),
            confirm_label: confirm_label.to_owned().into(),
        }
    }
}

/// Overlay com o cartão do diálogo. Deve ser o último filho de um pai `relative`.
pub fn dialog(
    palette: &Palette,
    props: DialogProps,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x0000_00B0))
        .child(
            div()
                .occlude()
                .flex()
                .flex_col()
                .gap_3()
                .w(px(380.0))
                .p_4()
                .rounded(px(theme::RADIUS_SM))
                .bg(rgb(palette.surface))
                .border_1()
                .border_color(rgb(palette.border))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text))
                        .child(props.title),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(props.message),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(text_button(palette, "cancel", "Cancelar", false, on_cancel))
                        .child(text_button(
                            palette,
                            "confirm",
                            props.confirm_label,
                            true,
                            on_confirm,
                        )),
                ),
        )
}

fn text_button(
    palette: &Palette,
    key: &'static str,
    label: impl Into<SharedString>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (background, text) = if primary {
        (rgb(palette.accent), rgb(palette.background))
    } else {
        (rgb(palette.surface_hover), rgb(palette.text))
    };

    div()
        .id(ElementId::Name(format!("dialog-{key}").into()))
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.0))
        .px_3()
        .rounded(px(theme::RADIUS_SM))
        .bg(background)
        .text_color(text)
        .text_sm()
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .on_click(on_click)
        .child(label.into())
}
