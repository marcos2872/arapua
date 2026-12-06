//! Tela de Configurações: navegação das seções à direita e os controles à esquerda.
//!
//! Só desenha: o estado mora no `Settings` do `Root` e cada interação volta como [`SettingsAction`].

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    settings::{
        APP_FONT_SIZE_MAX, APP_FONT_SIZE_MIN, FONT_SIZE_MAX, FONT_SIZE_MIN, TerminalTheme,
        ThemePref,
    },
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// Callback único da tela: cada controle devolve a ação que quer disparar.
type Action = Rc<dyn Fn(SettingsAction, &mut Window, &mut App)>;

/// Seção mostrada na coluna da esquerda.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    /// Idioma e tema.
    #[default]
    Geral,
    /// Paleta, fonte e caminho do terminal.
    Terminal,
}

impl Section {
    /// Todas as seções, na ordem da navegação.
    pub const ALL: [Self; 2] = [Self::Geral, Self::Terminal];

    /// Rótulo na navegação.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Geral => "geral",
            Self::Terminal => "terminal",
        }
    }
}

/// O que a tela pede ao app.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingsAction {
    /// Volta para o workspace.
    Back,
    /// Troca a seção aberta.
    Section(Section),
    /// Escolhe o tema da interface.
    Theme(ThemePref),
    /// Escolhe a paleta do terminal.
    TerminalTheme(TerminalTheme),
    /// Soma `delta` ao tamanho da fonte do terminal.
    FontDelta(f32),
    /// Soma `delta` ao tamanho da fonte da interface.
    AppFontDelta(f32),
    /// Começa a editar o caminho padrão.
    FocusPath,
}

/// Estado da tela, pronto para desenhar.
#[derive(Debug, Clone)]
pub struct SettingsProps<'a> {
    /// Seção aberta.
    pub section: Section,
    /// Tema escolhido.
    pub theme: ThemePref,
    /// Paleta do terminal escolhida.
    pub terminal_theme: TerminalTheme,
    /// Tamanho da fonte do terminal.
    pub font_size: f32,
    /// Tamanho da fonte da interface.
    pub app_font_size: f32,
    /// Caminho padrão já em texto (vazio = home).
    pub default_path: &'a str,
    /// Se o campo do caminho está em edição.
    pub editing_path: bool,
}

/// Desenha a tela inteira (sem barra de título nem de status: quem monta é o `Root`).
pub fn settings_screen(
    palette: &Palette,
    props: SettingsProps<'_>,
    on_action: impl Fn(SettingsAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action: Action = Rc::new(on_action);

    let back = {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            on_action(SettingsAction::Back, window, cx)
        }
    };

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h(px(theme::TITLE_BAR_HEIGHT))
        .px_3()
        .flex_none()
        .border_b_1()
        .border_color(rgb(palette.border))
        .child(icon_button(
            &palette,
            "settings-back",
            IconName::ChevronLeft,
            back,
        ))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .child("configurações"),
        );

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .bg(rgb(palette.background))
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h(px(0.0))
                .child(content(&palette, &props, &on_action))
                .child(nav(&palette, props.section, &on_action)),
        )
}

/// Coluna da esquerda: a seção aberta.
fn content(palette: &Palette, props: &SettingsProps<'_>, on_action: &Action) -> impl IntoElement {
    let mut column = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .p_6()
        .gap_6();

    match props.section {
        Section::Geral => {
            column = column
                .child(section_title(palette, Section::Geral))
                .child(row(
                    palette,
                    "idioma",
                    "idioma",
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("em breve")
                        .into_any_element(),
                    None,
                ));

            let mut segment = segmented("tema");
            for pref in ThemePref::ALL {
                let selected = props.theme == pref;
                let on_action = on_action.clone();
                segment = segment.child(choice(
                    palette,
                    format!("tema-{}", pref.name()),
                    pref.label(),
                    selected,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::Theme(pref), window, cx)
                    },
                ));
            }

            column = column.child(row(
                palette,
                "tema",
                "tema",
                segment.into_any_element(),
                Some("escuro, claro ou seguindo o sistema"),
            ));

            let minus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AppFontDelta(-1.0), window, cx)
                }
            };
            let plus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AppFontDelta(1.0), window, cx)
                }
            };

            column = column.child(row(
                palette,
                "fonte-app",
                "fonte da interface",
                stepper(
                    palette,
                    "fonte-app",
                    &format!("{:.0} px", props.app_font_size),
                    props.app_font_size <= APP_FONT_SIZE_MIN,
                    props.app_font_size >= APP_FONT_SIZE_MAX,
                    minus,
                    plus,
                )
                .into_any_element(),
                Some("barra, sidebar e esta tela (o terminal tem a fonte dele)"),
            ));
        }
        Section::Terminal => {
            column = column
                .child(section_title(palette, Section::Terminal))
                .child(row(
                    palette,
                    "tema-terminal",
                    "tema do terminal",
                    {
                        let mut lista = div().flex().flex_col().gap_1();
                        for tema in TerminalTheme::ALL {
                            let selected = props.terminal_theme == tema;
                            let on_action = on_action.clone();
                            lista = lista.child(palette_preview(
                                palette,
                                tema,
                                selected,
                                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                    on_action(SettingsAction::TerminalTheme(tema), window, cx)
                                },
                            ));
                        }
                        lista.into_any_element()
                    },
                    Some("vale para o que já está na tela e para o que for desenhado depois"),
                ));

            let minus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FontDelta(-1.0), window, cx)
                }
            };
            let plus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FontDelta(1.0), window, cx)
                }
            };

            column = column.child(row(
                palette,
                "fonte",
                "fonte do terminal",
                stepper(
                    palette,
                    "fonte-terminal",
                    &format!("{:.0} px", props.font_size),
                    props.font_size <= FONT_SIZE_MIN,
                    props.font_size >= FONT_SIZE_MAX,
                    minus,
                    plus,
                )
                .into_any_element(),
                Some("vale para o terminal e para o Ctrl+= / Ctrl+-"),
            ));

            let focus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FocusPath, window, cx)
                }
            };

            column = column.child(row(
                palette,
                "caminho",
                "caminho padrão",
                field(palette, props.default_path, props.editing_path, focus).into_any_element(),
                Some("onde o shell abre quando não há worktree; Enter confirma, Esc sai"),
            ));
        }
    }

    column
}

/// Coluna da direita: escolha da seção.
fn nav(palette: &Palette, section: Section, on_action: &Action) -> impl IntoElement {
    let mut column = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(theme::SETTINGS_NAV_WIDTH))
        .p_2()
        .gap_1()
        .border_l_1()
        .border_color(rgb(palette.border));

    for item in Section::ALL {
        let selected = item == section;
        let on_action = on_action.clone();

        column = column.child(
            div()
                .id(ElementId::Name(
                    format!("settings-nav-{}", item.label()).into(),
                ))
                .flex()
                .items_center()
                .h(px(30.0))
                .px_2()
                .rounded(px(theme::RADIUS_SM))
                .text_sm()
                .cursor_pointer()
                .bg(rgb(if selected {
                    palette.surface_hover
                } else {
                    palette.background
                }))
                .text_color(rgb(if selected {
                    palette.accent
                } else {
                    palette.text_muted
                }))
                .hover(move |style| style.bg(rgb(palette.surface_hover)))
                .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::Section(item), window, cx)
                })
                .child(item.label()),
        );
    }

    // Largura fixa: o conteúdo é quem ocupa o resto, e as linhas vão até a divisória.
    div()
        .flex()
        .flex_row()
        .flex_none()
        .w(px(theme::SETTINGS_NAV_WIDTH))
        .child(column)
}

/// Título da seção aberta.
fn section_title(palette: &Palette, section: Section) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(section.label()),
        )
        .child(div().h(px(1.0)).bg(rgb(palette.border)))
}

/// Uma linha: rótulo à esquerda, controle à direita e dica embaixo.
fn row(
    palette: &Palette,
    key: &'static str,
    label: &'static str,
    control: impl IntoElement + 'static,
    hint: Option<&'static str>,
) -> impl IntoElement {
    let palette = *palette;

    let mut value = div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w(px(0.0))
        .child(control);

    if let Some(hint) = hint {
        value = value.child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(hint),
        );
    }

    div()
        .id(ElementId::Name(format!("settings-row-{key}").into()))
        .flex()
        .flex_row()
        .items_start()
        .gap_4()
        .py_2()
        .min_h(px(34.0))
        .border_b_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .flex_none()
                .w(px(200.0))
                .text_sm()
                .text_color(rgb(palette.text))
                .child(label),
        )
        .child(value)
}

/// Cartão de uma paleta: nome, as 16 cores e um trecho de diff sintético.
fn palette_preview(
    palette: &Palette,
    tema: TerminalTheme,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let cores = tema.colors();

    let mut amostras = div().flex().flex_row().items_center().gap_2();
    for (indice, cor) in cores.iter().enumerate() {
        // Chips das 8 cores normais e das 8 vivas, na ordem ANSI.
        let _ = indice;
        amostras = amostras.child(div().w(px(14.0)).h(px(10.0)).rounded(px(2.0)).bg(rgb(*cor)));
    }

    let texto = |cor: u32, trecho: &'static str| {
        div()
            .text_xs()
            .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
            .text_color(rgb(cor))
            .child(trecho)
    };

    div()
        .id(ElementId::Name(format!("paleta-{}", tema.name()).into()))
        .occlude()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .w(px(380.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.terminal_bg))
        .border_1()
        .border_color(rgb(if selected {
            palette.accent
        } else {
            palette.border
        }))
        .cursor_pointer()
        .hover(move |style| style.border_color(rgb(palette.text_muted)))
        .on_click(on_click)
        .child(
            div()
                .text_sm()
                .text_color(rgb(if selected {
                    palette.accent
                } else {
                    palette.text
                }))
                .child(tema.label()),
        )
        .child(amostras)
        .child(
            div()
                .flex()
                .flex_row()
                .gap_3()
                .child(texto(cores[10], "+ arquivo novo"))
                .child(texto(cores[9], "- linha removida"))
                .child(texto(palette.terminal_fg, "texto")),
        )
}

/// Grupo de escolha exclusiva (um botão por opção).
fn segmented(key: &'static str) -> Stateful<Div> {
    div()
        .id(ElementId::Name(format!("segment-{key}").into()))
        .flex()
        .flex_row()
        .gap_1()
}

/// Um botão do segmentado.
fn choice(
    palette: &Palette,
    key: impl Into<gpui::SharedString>,
    label: &'static str,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let key: gpui::SharedString = key.into();

    div()
        .id(ElementId::Name(format!("choice-{key}").into()))
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.0))
        .px_3()
        .rounded(px(theme::RADIUS_SM))
        .text_sm()
        .cursor_pointer()
        .bg(rgb(if selected {
            palette.accent
        } else {
            palette.surface
        }))
        .text_color(rgb(if selected {
            palette.background
        } else {
            palette.text_muted
        }))
        .border_1()
        .border_color(rgb(if selected {
            palette.accent
        } else {
            palette.border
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

/// Chave de id dos botões do stepper (`fonte-terminal` + `menos`).
fn key_more(key: &'static str, sufixo: &'static str) -> &'static str {
    match (key, sufixo) {
        ("fonte-terminal", "menos") => "font-terminal-menos",
        ("fonte-terminal", _) => "font-terminal-mais",
        ("fonte-app", "menos") => "font-app-menos",
        _ => "font-app-mais",
    }
}

/// `[−] valor [+]`, com as pontas desabilitadas no limite.
fn stepper(
    palette: &Palette,
    key: &'static str,
    value: &str,
    at_min: bool,
    at_max: bool,
    on_minus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_plus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(step_button(
            palette,
            key_more(key, "menos"),
            "−",
            at_min,
            on_minus,
        ))
        .child(
            div()
                .w(px(56.0))
                .text_sm()
                .text_color(rgb(palette.text))
                .child(value.to_owned()),
        )
        .child(step_button(
            palette,
            key_more(key, "mais"),
            "+",
            at_max,
            on_plus,
        ))
}

fn step_button(
    palette: Palette,
    key: &'static str,
    label: &'static str,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let button = div()
        .id(ElementId::Name(format!("settings-{key}").into()))
        .flex()
        .items_center()
        .justify_center()
        .size(px(26.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .text_sm()
        // O rótulo entra sempre: no limite o botão fica apagado, não vazio.
        .child(label);

    if disabled {
        return button.text_color(rgb(palette.text_muted)).cursor_default();
    }

    button
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
}

/// Campo de texto do caminho: mono, com borda de destaque quando em edição.
fn field(
    palette: &Palette,
    value: &str,
    editing: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let texto = if value.is_empty() {
        "vazio = home".to_owned()
    } else {
        value.to_owned()
    };
    let cor = palette.text;
    let borda = if editing {
        palette.accent
    } else {
        palette.border
    };

    div()
        .id(ElementId::Name("settings-path".into()))
        .flex()
        .items_center()
        .h(px(28.0))
        .px_2()
        .w(px(360.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(borda))
        .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
        .text_sm()
        .text_color(rgb(cor))
        .cursor_pointer()
        .on_click(on_click)
        .child(texto)
}

/// Botão de ícone da tela (voltar).
fn icon_button(
    palette: &Palette,
    key: &'static str,
    name: IconName,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;

    div()
        .id(ElementId::Name(format!("settings-{key}").into()))
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::CONTROL_SIZE))
        .rounded(px(theme::RADIUS_SM))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(name, theme::ICON_SIZE, rgb(palette.text)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secoes_tem_rotulo_e_ordem_estavel() {
        assert_eq!(Section::ALL.map(Section::label), ["geral", "terminal"]);
        assert_eq!(Section::default(), Section::Geral);
    }
}
