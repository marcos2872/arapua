//! Sidebar de repositórios e worktrees.
//!
//! Recebe as seções já montadas (mesma regra do `tab_strip`): assim não conhece ids, estado nem
//! eventos, só desenha.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, StyleRefinement, Styled, Window, div, px, rgb,
};

use crate::theme::{self, Palette};
use crate::ui::{
    icon::{IconName, icon},
    kit::{
        button::{Button, Variante},
        section,
    },
};

/// Estilo raiz da sidebar. Usado também pela view em cache do `Root`, que precisa do mesmo
/// estilo para o layout bater quando reaproveita o quadro anterior.
pub fn estilo(palette: &Palette, width: f32) -> StyleRefinement {
    StyleRefinement::default()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .px_2()
        .py_2()
        .bg(rgb(palette.surface))
}

/// Sidebar com o cabeçalho (título + ação de adicionar) e o conteúdo.
pub fn sidebar(
    palette: &Palette,
    width: f32,
    mostrar_adicionar: bool,
    abrindo: bool,
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    sections: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    let mut raiz = div();
    *raiz.style() = estilo(palette, width);
    raiz.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_1()
            .pb_2()
            .child(
                div()
                    .px_1()
                    .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child("worktrees"),
            )
            .children(mostrar_adicionar.then(|| {
                crate::ui::kit::icon_button::icon_button_with_hint_loading(
                    palette,
                    "sidebar-add-repository",
                    crate::ui::icon::IconName::Plus,
                    if abrindo {
                        "abrir seletor de pasta…"
                    } else {
                        "adicionar repositório"
                    },
                    abrindo,
                    on_add,
                )
            })),
    )
    .child(
        div()
            // Rolável: com muitos projetos a lista passa da altura da janela e cortaria as
            // últimas linhas.
            .id(ElementId::Name("sidebar-body".into()))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scroll()
            .children(sections),
    )
}

/// Divisor entre dois projetos.
pub fn separator(palette: &Palette) -> impl IntoElement {
    section::separador(palette)
}

/// Título de seção (nome do repositório) com o contador de worktrees e as ações à direita.
///
/// O nome usa a cor de texto (não a fraca): o cabeçalho precisa pesar mais que as linhas, senão
/// com muitos projetos tudo vira a mesma lista cinza. O cabeçalho inteiro recolhe a seção.
pub fn section_header(
    palette: &Palette,
    // Id do projeto: o cabeçalho é o próprio botão de recolher, e botão precisa de id único.
    id: u64,
    title: impl Into<SharedString>,
    count: usize,
    collapsed: bool,
    actions: impl IntoIterator<Item = impl IntoElement>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(ElementId::NamedInteger(
            SharedString::new_static("section"),
            id,
        ))
        .group("section-header")
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .mx(px(theme::SPACE_XS))
        .px(px(theme::SPACE_XS))
        .pt_3()
        .pb_1()
        .rounded(px(theme::RADIUS_SM))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(
            if collapsed {
                IconName::ChevronRight
            } else {
                IconName::ChevronDown
            },
            theme::ICON_SIZE_SM,
            rgb(palette.text_muted),
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                // O nome do repositório pode ser longo: ele encolhe e corta com reticências,
                // para as ações da seção nunca saírem da área visível.
                .child(
                    div()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .truncate()
                        .text_sm()
                        .text_color(rgb(palette.text))
                        .child(title.into()),
                )
                .child(
                    div()
                        .flex_none()
                        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(count.to_string()),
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
        )
}

/// Rótulo de um grupo dentro do repositório (fixadas, arquivadas).
pub fn bucket_label(palette: &Palette, text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .px(px(theme::SPACE_S))
        .pt(px(theme::SPACE_XS))
        .child(section::rotulo(palette, text))
}

/// Estado sem repositórios, com a ação para começar.
pub fn empty_state(
    palette: &Palette,
    abrindo: bool,
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(theme::SPACE_S))
        .px(px(theme::SPACE_S))
        .py(px(theme::SPACE_M))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .child("Nenhum repositório aberto"),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("Adicione um repositório para começar."),
        )
        .child(
            Button::new(
                palette,
                "sidebar-add-first-repository",
                if abrindo {
                    "abrir seletor de pasta…"
                } else {
                    "adicionar repositório"
                },
                Variante::Primary,
            )
            .leading(IconName::Plus)
            .loading(abrindo)
            .on_click(on_add)
            .render(),
        )
}

/// Linhas de um projeto, indentadas sob o cabeçalho com uma guia vertical.
pub fn rows_group(
    palette: &Palette,
    rows: impl IntoIterator<Item = impl IntoElement>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .ml_1()
        .pl_2()
        .border_l_1()
        .border_color(rgb(palette.divider))
        .children(rows)
}

/// Linha de worktree (ou de pasta), com as ações da linha à direita.
///
/// `id` é o id do elemento: a mesma worktree aparece na seção `fixadas` e na do repositório, e
/// id repetido faz o clique cair sempre na primeira (`AGENTS.md`). Sem `detail` a linha fica com
/// uma linha só — é o caso da worktree cuja pasta tem o nome da branch.
pub fn row(
    palette: &Palette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
    selected: bool,
    actions: impl IntoIterator<Item = impl IntoElement>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let background = if selected {
        rgb(palette.accent_soft)
    } else {
        rgb(palette.surface)
    };

    div()
        .id(id.into())
        .group("worktree-row")
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .rounded(px(theme::RADIUS_SM))
        .border_l_2()
        .border_color(rgb(if selected {
            palette.accent
        } else {
            palette.surface
        }))
        .bg(background)
        .cursor_pointer()
        .hover(move |style| {
            if selected {
                style.bg(rgb(palette.accent_soft))
            } else {
                style.bg(rgb(palette.surface_hover))
            }
        })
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
                                .text_color(rgb(if selected {
                                    palette.accent
                                } else {
                                    palette.text
                                }))
                                .child(title.into()),
                        )
                        .children(detail.map(|detail| {
                            div()
                                .whitespace_nowrap()
                                .truncate()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(detail)
                        })),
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
