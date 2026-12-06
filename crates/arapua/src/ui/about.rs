//! Modal "Sobre": nome, versão, descrição e links do repositório.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::{
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// Conteúdo do "Sobre".
#[derive(Debug, Clone)]
pub struct AboutProps<'a> {
    /// Nome do app.
    pub name: &'a str,
    /// Versão exibida ao lado do nome.
    pub version: &'a str,
    /// Descrição curta.
    pub description: &'a str,
    /// Links como (rótulo, URL).
    pub links: Vec<(&'a str, String)>,
}

/// Desenha o modal. Deve ser o último filho de um pai `relative`.
pub fn about(
    palette: &Palette,
    props: AboutProps<'_>,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;

    let mut card = div()
        .flex()
        .flex_col()
        .gap_3()
        .w(px(theme::OVERLAY_CARD_WIDTH))
        .p_4()
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .gap_2()
                .child(
                    div()
                        .text_color(rgb(palette.text))
                        .child(props.name.to_owned()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(props.version.to_owned()),
                ),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(props.description.to_owned()),
        );

    if !props.links.is_empty() {
        card = card.child(div().h(px(1.0)).bg(rgb(palette.border)));

        for (label, url) in props.links {
            card = card.child(link(&palette, label, url));
        }
    }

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
            card.child(div().flex().flex_row().justify_end().child(text_button(
                &palette,
                "about-close",
                "Fechar",
                move |_: &ClickEvent, window, cx| on_close(window, cx),
            ))),
        )
}

/// Linha de link: abre no navegador do sistema.
fn link(palette: &Palette, label: &str, url: String) -> impl IntoElement {
    let palette = *palette;

    div()
        .id(ElementId::Name(format!("about-link-{label}").into()))
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .text_sm()
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .hover(move |style| style.text_color(rgb(palette.accent)))
        .on_click(move |_, _, cx: &mut App| cx.open_url(&url))
        .child(icon(
            IconName::ExternalLink,
            theme::ICON_SIZE_SM,
            rgb(palette.text_muted),
        ))
        .child(label.to_owned())
}

/// Botão de texto (o mesmo desenho do diálogo de confirmação).
fn text_button(
    palette: &Palette,
    key: &'static str,
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;

    div()
        .id(ElementId::Name(format!("about-{key}").into()))
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.0))
        .px_3()
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.accent))
        .text_color(rgb(palette.background))
        .text_sm()
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .on_click(on_click)
        .child(label)
}
