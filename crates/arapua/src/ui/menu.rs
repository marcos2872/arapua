//! Popover do menu principal, aberto pelo botão hambúrguer da barra de título.
//!
//! É um cartão ancorado no canto superior esquerdo, com uma camada transparente de tela cheia
//! atrás: clique fora fecha, como no resto do app.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    keymap::{Shortcut, Shortcuts},
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// O que o menu pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    /// Abre o "Sobre".
    About,
    /// Abre a tela de Configurações.
    Settings,
    /// Mostra ou esconde a sidebar.
    ToggleSidebar,
    /// Fecha o menu sem escolher nada.
    Close,
}

/// Desenha o menu. Deve ser o último filho de um pai `relative`.
pub fn menu(
    palette: &Palette,
    sidebar_visible: bool,
    shortcuts: &Shortcuts,
    on_action: impl Fn(MenuAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    use std::rc::Rc;

    let palette = *palette;
    let on_action = Rc::new(on_action);
    let backdrop = div()
        .id(ElementId::Name("menu-backdrop".into()))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {})
        .on_click({
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Close, window, cx)
        });

    let item_about = item(&palette, "menu-about", IconName::Info, "Sobre", None, {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window, cx| on_action(MenuAction::About, window, cx)
    });

    let item_settings = item(
        &palette,
        "menu-settings",
        IconName::Cog,
        "Configurações",
        // O atalho vem do mapa: pode ter sido trocado em Configurações.
        Some(shortcuts.chord(Shortcut::OpenSettings)),
        {
            let on_action = on_action.clone();
            move |_: &ClickEvent, window, cx| on_action(MenuAction::Settings, window, cx)
        },
    );

    let sidebar_label = if sidebar_visible {
        "ocultar sidebar"
    } else {
        "mostrar sidebar"
    };
    let item_sidebar = item(
        &palette,
        "menu-sidebar",
        IconName::Worktree,
        sidebar_label,
        sidebar_visible.then_some("✓"),
        move |_: &ClickEvent, window, cx| on_action(MenuAction::ToggleSidebar, window, cx),
    );

    backdrop.child(
        div()
            // `occlude` impede que o clique no cartão chegue ao backdrop (que fecha o menu):
            // sem isso o item abre o "Sobre" e o backdrop fecha em seguida.
            .occlude()
            .absolute()
            .top(px(theme::TITLE_BAR_HEIGHT + 4.0))
            .left(px(8.0))
            .flex()
            .flex_col()
            .w(px(theme::MENU_WIDTH))
            .p(px(4.0))
            .rounded(px(theme::RADIUS_SM))
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgb(palette.border))
            .child(item_about)
            .child(item_settings)
            .child(div().my(px(4.0)).h(px(1.0)).bg(rgb(palette.border)))
            .child(item_sidebar),
    )
}

/// Uma linha do menu: ícone, rótulo e, opcionalmente, um atalho ou marca à direita.
fn item(
    palette: &Palette,
    key: &'static str,
    icon_name: IconName,
    label: &'static str,
    hint: Option<&str>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mut row = div()
        .id(ElementId::Name(format!("menu-item-{key}").into()))
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h(px(30.0))
        .px_2()
        .rounded(px(theme::RADIUS_SM))
        .text_sm()
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(icon_name, theme::ICON_SIZE, rgb(palette.text_muted)))
        .child(label);

    if let Some(hint) = hint {
        row = row.child(div().flex_1()).child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(hint.to_owned()),
        );
    }

    row
}
