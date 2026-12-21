//! Modal "Sobre": nome, versão, descrição e links do repositório.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::{
            button::{Button, Variante},
            modal::{self, Ancoragem},
            section,
        },
    },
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

    let mut card = modal::card(&palette, theme::CARD_WIDTH, Ancoragem::Centro)
        .gap(px(theme::SPACE_M))
        .p(px(theme::SPACE_L))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_none()
                        .w(px(2.0))
                        .h(px(16.0))
                        .rounded(px(theme::RADIUS_SM / 2.0))
                        .bg(rgb(palette.accent)),
                )
                .child(
                    div()
                        .text_color(rgb(palette.text))
                        .child(props.name.to_owned()),
                )
                .child(
                    div()
                        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                        .text_xs()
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
        card = card.child(section::separador(&palette));

        for (label, url) in props.links {
            card = card.child(link(&palette, label, url));
        }
    }

    modal::veu("about-backdrop").child(
        card.child(
            div().flex().flex_row().justify_end().child(
                Button::new(&palette, "about-close", "fechar", Variante::Primary)
                    .on_click(move |_: &ClickEvent, window, cx| on_close(window, cx))
                    .render(),
            ),
        ),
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
