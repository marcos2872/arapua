//! Diálogo modal de confirmação.

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::theme::{self, Palette};

/// Conteúdo do diálogo.
pub struct DialogProps {
    /// Título curto.
    pub title: SharedString,
    /// Texto explicando a consequência.
    pub message: SharedString,
    /// Rótulo do botão de confirmar.
    pub confirm_label: SharedString,
    /// Corpo extra (lista de escolha), desenhado entre a mensagem e os botões.
    pub body: Option<AnyElement>,
}

impl DialogProps {
    /// Diálogo com título, mensagem e rótulo do botão.
    pub fn new(title: &str, message: &str, confirm_label: &str) -> Self {
        Self {
            title: title.to_owned().into(),
            message: message.to_owned().into(),
            confirm_label: confirm_label.to_owned().into(),
            body: None,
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
                .children(props.body)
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

/// Coluna rolável para agrupar linhas de escolha ([`opcao`]) no corpo do diálogo.
pub fn lista(palette: &Palette, key: &'static str) -> Stateful<Div> {
    div()
        .id(ElementId::Name(format!("dialog-lista-{key}").into()))
        .flex()
        .flex_col()
        .max_h(px(theme::DIALOG_LIST_HEIGHT))
        .overflow_y_scroll()
        .border_1()
        .border_color(rgb(palette.border))
        .rounded(px(theme::RADIUS_SM))
}

/// Uma linha de escolha única: a selecionada fica com o fundo de destaque.
pub fn opcao(
    palette: &Palette,
    key: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let key: SharedString = key.into();
    let label: SharedString = label.into();

    div()
        .id(ElementId::Name(format!("dialog-opcao-{key}").into()))
        .flex()
        .items_center()
        .h(px(24.0))
        .px_2()
        .flex_none()
        .text_xs()
        .truncate()
        .whitespace_nowrap()
        .cursor_pointer()
        .bg(rgb(if selected {
            palette.accent
        } else {
            palette.surface
        }))
        .text_color(rgb(if selected {
            palette.background
        } else {
            palette.text
        }))
        .hover(move |style| {
            if selected {
                style.opacity(0.9)
            } else {
                style.bg(rgb(palette.surface_hover))
            }
        })
        .on_click(on_click)
        .child(label)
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
