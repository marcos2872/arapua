//! Galeria do kit: todos os componentes numa tela, para screenshot e conferência.
//!
//! Abre com `ARAPUA_UI_DEMO_OVERLAY=kit`. Nada aqui é usado pelo app em produção — é a prova
//! visual de que as variantes existem e seguem o tema.

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, ParentElement, Styled, Window, div,
    px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::IconName,
        kit::{
            button::{Button, Tamanho, Variante},
            chip,
            field::{Campo, field},
            icon_button::icon_button,
            list::{self, EstadoDaLinha, Linha},
            modal::{self, Ancoragem},
            section, segmented, stepper,
        },
    },
};

/// Tela cheia com o kit inteiro.
pub fn gallery(palette: &Palette) -> AnyElement {
    let palette = *palette;

    let mut botoes: Vec<AnyElement> = Vec::new();
    for (rotulo, variante) in [
        ("primary", Variante::Primary),
        ("secondary", Variante::Secondary),
        ("quiet", Variante::Quiet),
        ("selected", Variante::Selected),
        ("danger", Variante::Danger),
        ("ghost", Variante::Ghost),
    ] {
        botoes.push(
            Button::new(
                &palette,
                ElementId::Name(format!("kit-{rotulo}").into()),
                rotulo,
                variante,
            )
            .on_click(sem_acao)
            .render()
            .into_any_element(),
        );
        botoes.push(
            Button::new(
                &palette,
                ElementId::Name(format!("kit-{rotulo}-off").into()),
                format!("{rotulo} off"),
                variante,
            )
            .disabled(true)
            .render()
            .into_any_element(),
        );
    }

    let mut linhas: Vec<AnyElement> = Vec::new();
    for (sufixo, estado) in [
        ("normal", EstadoDaLinha::Normal),
        ("focada", EstadoDaLinha::Focada),
        ("selecionada", EstadoDaLinha::Selecionada),
        ("desabilitada", EstadoDaLinha::Desabilitada),
        ("perigo", EstadoDaLinha::Perigo),
    ] {
        let linha = Linha::new(crate::ui::id_de("kit-linha", sufixo), sufixo)
            .detalhe("Ctrl+Alt+P")
            .icone(IconName::Worktree, palette.text_muted)
            .estado(estado);
        linhas.push(list::row(&palette, linha, sem_acao).into_any_element());
    }
    linhas.push(list::vazio(&palette, "nada por aqui").into_any_element());
    linhas.push(list::divisor(&palette).into_any_element());

    let coluna = |titulo: &str, itens: Vec<AnyElement>| {
        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_S))
            .flex_1()
            .min_w(px(0.0))
            .child(section::titulo(&palette, titulo.to_owned()))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(theme::SPACE_XS))
                    .children(itens),
            )
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(px(theme::SPACE_L))
        .p(px(theme::SPACE_L))
        .bg(rgb(palette.background))
        .child(section::titulo(&palette, "kit"))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(theme::SPACE_L))
                .child(coluna("botões", botoes))
                .child(coluna(
                    "ícones",
                    vec![
                        icon_button(&palette, "kit-icone", IconName::Plus, sem_acao)
                            .into_any_element(),
                        icon_button(&palette, "kit-icone-2", IconName::Cog, sem_acao)
                            .into_any_element(),
                    ],
                )),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(theme::SPACE_L))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_S))
                        .w(px(360.0))
                        .child(section::rotulo(&palette, "campos"))
                        .child(field(
                            &palette,
                            "kit-campo",
                            Campo::new("texto digitado", "dica").caret(6, true),
                            sem_acao,
                        ))
                        .child(field(
                            &palette,
                            "kit-campo-vazio",
                            Campo::new("", "o que você quer fazer?"),
                            sem_acao,
                        ))
                        .child(field(
                            &palette,
                            "kit-campo-mono",
                            Campo::new("cargo build --release", "")
                                .mono()
                                .fundo(palette.surface),
                            sem_acao,
                        )),
                )
                .child(coluna(
                    "chips",
                    vec![
                        chip::chip(&palette, IconName::Branch, "main").into_any_element(),
                        chip::selo(&palette, "run", palette.success).into_any_element(),
                        chip::filtro(&palette, "kit-filtro", "filtro", true, sem_acao)
                            .into_any_element(),
                        chip::filtro(&palette, "kit-filtro-off", "filtro", false, sem_acao)
                            .into_any_element(),
                    ],
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_S))
                        .w(px(260.0))
                        .child(section::rotulo(&palette, "lista"))
                        .child(div().flex().flex_col().children(linhas)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(theme::SPACE_L))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_S))
                        .child(section::rotulo(&palette, "escolha"))
                        .child(
                            segmented::segmented("kit-segment")
                                .child(segmented::opcao(
                                    &palette,
                                    "kit-seg-a",
                                    "escuro",
                                    true,
                                    sem_acao,
                                ))
                                .child(segmented::opcao(
                                    &palette,
                                    "kit-seg-b",
                                    "claro",
                                    false,
                                    sem_acao,
                                ))
                                .child(segmented::opcao_desabilitada(
                                    &palette,
                                    "kit-seg-c",
                                    "sistema",
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_S))
                        .child(section::rotulo(&palette, "passo"))
                        .child(stepper::stepper(
                            &palette,
                            "kit-passo",
                            "13",
                            true,
                            false,
                            sem_acao,
                            sem_acao,
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_S))
                .child(section::rotulo(&palette, "cartão"))
                .child(
                    modal::card(&palette, theme::CARD_WIDTH, Ancoragem::Centro)
                        .gap(px(theme::SPACE_M))
                        .p(px(theme::SPACE_M))
                        .child(modal::cabecalho(
                            &palette,
                            "título do cartão",
                            Some((IconName::Play, palette.success)),
                            sem_acao,
                        ))
                        .child(section::dica(&palette, "corpo do cartão"))
                        .child(modal::rodape(
                            &palette,
                            Some("Esc fecha"),
                            vec![
                                Button::new(
                                    &palette,
                                    "kit-rodape-a",
                                    "cancelar",
                                    Variante::Secondary,
                                )
                                .size(Tamanho::Sm)
                                .on_click(sem_acao)
                                .render()
                                .into_any_element(),
                                Button::new(&palette, "kit-rodape-b", "salvar", Variante::Primary)
                                    .size(Tamanho::Sm)
                                    .on_click(sem_acao)
                                    .render()
                                    .into_any_element(),
                            ],
                        )),
                ),
        )
        .into_any_element()
}

/// Callback vazio da galeria (nada aqui tem efeito).
fn sem_acao(_: &ClickEvent, _: &mut Window, _: &mut App) {}

/// Tipos usados só para o `Div` do retorno continuar nomeado.
#[allow(dead_code)]
type Coluna = Div;
