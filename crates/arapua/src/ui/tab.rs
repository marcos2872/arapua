//! Uma aba do strip.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        tooltip,
    },
};

/// Estado visual da aba: o sublinhado âmbar só existe na selecionada do painel focado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDaAba {
    /// Aba comum do strip.
    Normal,
    /// Aba selecionada de um painel sem foco: superfície e texto principal, sem âmbar.
    Selecionada,
    /// Aba selecionada do painel focado: superfície, texto principal e sublinhado âmbar.
    SelecionadaComFoco,
}

/// Aba com título, marca de agente e botão de fechar.
///
/// `key` identifica a aba para o `ElementId`; `title` já vem montado (título + badge) porque a
/// marca de agente é do app, não do componente. Os callbacks carregam a ação de verdade.
pub fn tab(
    palette: &Palette,
    key: u64,
    title: impl IntoElement,
    close_hint: impl Into<SharedString>,
    estado: EstadoDaAba,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let selected = estado != EstadoDaAba::Normal;
    let focused = estado == EstadoDaAba::SelecionadaComFoco;
    let background = if selected {
        rgb(palette.surface)
    } else {
        rgb(palette.background)
    };
    let text_color = if selected {
        rgb(palette.text)
    } else {
        rgb(palette.text_muted)
    };

    let close = div()
        .id(ElementId::NamedInteger(
            SharedString::new_static("tab-close"),
            key,
        ))
        .flex()
        .items_center()
        .justify_center()
        // Alvo de 24 px (WCAG 2.5.8) com o ícone de 10 px desenhado dentro.
        .size(px(24.0))
        .rounded(px(theme::RADIUS_SM))
        .text_color(rgb(palette.text_muted))
        .hover(|style| {
            style
                .bg(rgb(palette.surface_hover))
                .text_color(rgb(palette.text))
        })
        .cursor_pointer()
        .child(icon(IconName::Close, 10.0, rgb(palette.text_muted)))
        .tooltip(tooltip::hint(close_hint, *palette))
        .on_click(on_close);
    let close = if selected {
        close
    } else {
        close
            .invisible()
            .group_hover("tab", |style| style.visible())
    };

    div()
        .id(ElementId::NamedInteger(
            SharedString::new_static("tab"),
            key,
        ))
        .group("tab")
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h_full()
        .px_3()
        .bg(background)
        .text_sm()
        .text_color(text_color)
        .border_b_2()
        .border_color(if focused {
            rgb(palette.accent)
        } else if selected {
            rgb(palette.surface)
        } else {
            rgb(palette.background)
        })
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(rgb(palette.surface_hover))
                .text_color(rgb(palette.text))
        })
        .on_click(on_select)
        .child(title)
        .child(close)
}
