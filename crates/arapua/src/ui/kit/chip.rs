//! Chip: informação curta (ícone + texto), selo colorido e filtro ligado/desligado.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// Chip discreto: ícone pequeno e texto curto.
pub fn chip(palette: &Palette, nome: IconName, texto: impl Into<SharedString>) -> impl IntoElement {
    let palette = *palette;
    div()
        .flex()
        .items_center()
        .gap(px(theme::SPACE_XS))
        .min_w(px(0.0))
        .text_sm()
        .text_color(rgb(palette.text_muted))
        .child(icon(nome, theme::ICON_SIZE_SM, rgb(palette.text_muted)))
        .child(
            div()
                .min_w(px(0.0))
                .overflow_hidden()
                .truncate()
                .whitespace_nowrap()
                .child(texto.into()),
        )
}

/// Chip técnico (worktree, branch, caminho): mesma anatomia, em mono.
pub fn chip_tecnico(
    palette: &Palette,
    nome: IconName,
    texto: impl Into<SharedString>,
    destaque: bool,
) -> impl IntoElement {
    let palette = *palette;
    let cor_icone = if destaque {
        palette.accent
    } else {
        palette.text_muted
    };
    let cor_texto = if destaque {
        palette.text
    } else {
        palette.text_muted
    };
    div()
        .flex()
        .items_center()
        .gap(px(theme::SPACE_XS))
        .min_w(px(0.0))
        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
        .text_xs()
        .text_color(rgb(cor_texto))
        .child(icon(nome, theme::ICON_SIZE_SM, rgb(cor_icone)))
        .child(
            div()
                .min_w(px(0.0))
                .overflow_hidden()
                .truncate()
                .whitespace_nowrap()
                .child(texto.into()),
        )
}

/// Selo do tipo do comando (`rodar`, `testes`…): texto pequeno na cor pedida.
pub fn selo(_palette: &Palette, texto: impl Into<SharedString>, cor: u32) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(theme::SPACE_XS))
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(rgb(cor))
        .text_xs()
        .text_color(rgb(cor))
        .child(texto.into())
}

/// Divisor entre chips (`/` na barra de título).
pub fn separador(palette: &Palette) -> impl IntoElement {
    let palette = *palette;
    div()
        .flex_none()
        .px(px(theme::SPACE_XS))
        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
        .text_xs()
        .text_color(rgb(palette.border))
        .child("/")
}

/// Filtro ligado/desligado: fundo aceso e texto de destaque quando ativo.
pub fn filtro(
    palette: &Palette,
    id: impl Into<ElementId>,
    rotulo: impl Into<SharedString>,
    ativo: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<gpui::Div> {
    let palette = *palette;
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(theme::SPACE_S))
        // 24 px de altura: alvo mínimo do WCAG 2.5.8.
        .h(px(theme::CONTROL_SM))
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(rgb(if ativo {
            palette.accent
        } else {
            palette.surface
        }))
        .text_xs()
        .text_color(rgb(if ativo {
            palette.accent
        } else {
            palette.text_muted
        }))
        .bg(rgb(if ativo {
            palette.accent_soft
        } else {
            palette.surface
        }))
        .cursor_pointer()
        .hover(move |style| {
            if ativo {
                style.bg(rgb(palette.accent_soft))
            } else {
                style
                    .bg(rgb(palette.surface_hover))
                    .text_color(rgb(palette.text))
            }
        })
        .on_click(on_click)
        .child(rotulo.into())
}
