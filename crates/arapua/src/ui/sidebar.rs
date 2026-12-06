//! Sidebar de repositórios e worktrees.
//!
//! Recebe as seções já montadas (mesma regra do `tab_strip`): assim não conhece ids, estado nem
//! eventos, só desenha.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::theme;

/// Sidebar com o cabeçalho (título + ação de adicionar) e o conteúdo.
pub fn sidebar(
    width: f32,
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    sections: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    let mut body = div().flex().flex_col().gap_2();

    for section in sections {
        body = body.child(section);
    }

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .px_2()
        .py_2()
        .bg(rgb(theme::SURFACE))
        .border_r_1()
        .border_color(rgb(theme::BORDER))
        .flex_none()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px_1()
                .pb_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child("worktrees"),
                )
                .child(crate::ui::icon_button::icon_button(
                    "sidebar-add-repository",
                    crate::ui::icon::IconName::Plus,
                    on_add,
                )),
        )
        .child(body)
}

/// Título de seção (nome do repositório) com as ações do repositório à direita.
pub fn section_header(
    title: impl Into<SharedString>,
    actions: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .px_1()
        .pt_2()
        // O nome do repositório pode ser longo: ele encolhe e corta com reticências,
        // para as ações da seção nunca saírem da área visível.
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .truncate()
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .child(title.into()),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .children(actions),
        )
}

/// Rótulo de um grupo dentro do repositório (fixadas, arquivadas).
pub fn bucket_label(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .px_2()
        .pt_1()
        .text_xs()
        .text_color(rgb(theme::TEXT_MUTED))
        .child(text.into())
}

/// Estado vazio da sidebar.
pub fn empty_state(message: impl Into<SharedString>) -> impl IntoElement {
    div()
        .px_1()
        .text_sm()
        .text_color(rgb(theme::TEXT_MUTED))
        .child(message.into())
}

/// Linha de worktree (ou de pasta), com as ações da linha à direita.
pub fn row(
    key: u64,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    selected: bool,
    actions: impl IntoIterator<Item = impl IntoElement>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let background = if selected {
        rgb(theme::SURFACE_HOVER)
    } else {
        rgb(theme::SURFACE)
    };

    div()
        .id(ElementId::Name(format!("worktree-row-{key}").into()))
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .rounded(px(theme::RADIUS_SM))
        .bg(background)
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::SURFACE_HOVER)))
        .on_click(on_click)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .gap_1()
                        .child(
                            div()
                                .whitespace_nowrap()
                                .truncate()
                                .text_sm()
                                .text_color(rgb(theme::TEXT))
                                .child(title.into()),
                        )
                        .child(
                            div()
                                .whitespace_nowrap()
                                .truncate()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(detail.into()),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .children(actions),
                ),
        )
}
