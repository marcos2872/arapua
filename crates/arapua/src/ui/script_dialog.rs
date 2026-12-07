//! Modal de comando: adicionar (`03` §4.1) e o formulário reaproveitado pelo gerenciador.
//!
//! Dois campos de texto (nome e comando), o tipo em chips e — ao adicionar — o escopo. Só desenho e
//! a navegação de campo: o `Root` valida, deriva o id e grava no `scripts.json` certo.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use core_state::script::TipoScript;

use crate::{
    theme::{self, Palette},
    ui::icon::{IconName, icon},
};

/// Ação do formulário, para quem monta a tela.
pub type Acao = Rc<dyn Fn(ScriptDialogAction, &mut Window, &mut App)>;

/// Campo de texto com o foco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Campo {
    /// Nome do comando (o id vem dele).
    #[default]
    Nome,
    /// Linha de shell.
    Comando,
}

/// Escopo escolhido no modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EscopoDoModal {
    /// `.arapua/scripts.json` do repositório.
    #[default]
    Repo,
    /// `$XDG_CONFIG_HOME/arapua/scripts.json`.
    Global,
}

/// O que o formulário pede ao app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptDialogAction {
    /// Foca um campo.
    Campo(Campo),
    /// Escolhe o tipo.
    Tipo(TipoScript),
    /// Salva (↵).
    Salvar,
    /// Fecha sem salvar.
    Cancelar,
}

/// Estado do formulário, pronto para desenhar.
#[derive(Debug, Clone, Copy)]
pub struct ScriptDialogProps<'a> {
    /// Texto do nome.
    pub nome: &'a str,
    /// Texto do comando.
    pub comando: &'a str,
    /// Tipo escolhido.
    pub tipo: TipoScript,
    /// Campo com foco.
    pub campo: Campo,
    /// Erro da última tentativa (campo vazio, arquivo ilegível).
    pub erro: Option<&'a str>,
    /// Rótulo do botão de confirmar ("adicionar" ou "salvar").
    pub confirmar: &'a str,
    /// O cursor do campo com foco está na fase visível da pisca.
    pub cursor: bool,
    /// Posição do cursor no campo com foco (byte).
    pub caret: usize,
}

/// Desenha o modal de adicionar comando.
pub fn script_dialog(
    palette: &Palette,
    props: ScriptDialogProps<'_>,
    on_action: Acao,
) -> impl IntoElement {
    let palette = *palette;

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgba(0x0000_00B0))
        .child(
            div()
                .occlude()
                .w(px(theme::OVERLAY_CARD_WIDTH))
                .p(px(theme::SPACE_M))
                .rounded(px(theme::RADIUS_SM))
                .border_1()
                .border_color(rgb(palette.border))
                .bg(rgb(palette.surface))
                .child(formulario(&palette, props, on_action)),
        )
}

/// O formulário em si; o gerenciador usa o mesmo dentro do cartão dele.
pub fn formulario(palette: &Palette, props: ScriptDialogProps<'_>, on_action: Acao) -> AnyElement {
    let palette = *palette;

    let mut tipos: Vec<AnyElement> = Vec::new();
    for tipo in [
        TipoScript::Run,
        TipoScript::Test,
        TipoScript::Lint,
        TipoScript::Format,
        TipoScript::Deploy,
        TipoScript::Custom,
    ] {
        tipos.push(chip(
            &palette,
            format!("script-tipo-{}", tipo.nome()),
            tipo.rotulo(),
            props.tipo == tipo,
            ScriptDialogAction::Tipo(tipo),
            &on_action,
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(theme::SPACE_M))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(theme::SPACE_S))
                .child(icon(
                    IconName::Play,
                    theme::ICON_SIZE_SM,
                    rgb(palette.success),
                ))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text))
                        .child("comando"),
                ),
        )
        .child(campo_de_texto(
            &palette,
            "script-nome",
            "nome",
            props.nome,
            "build, testes, deploy…",
            Campo::Nome,
            props.campo == Campo::Nome,
            props.cursor,
            (props.campo == Campo::Nome).then_some(props.caret),
            &on_action,
        ))
        .child(campo_de_texto(
            &palette,
            "script-comando",
            "comando",
            props.comando,
            "cargo build --release",
            Campo::Comando,
            props.campo == Campo::Comando,
            props.cursor,
            (props.campo == Campo::Comando).then_some(props.caret),
            &on_action,
        ))
        .child(grupo(&palette, "tipo", tipos))
        .children(props.erro.map(|erro| {
            div()
                .text_xs()
                .text_color(rgb(palette.danger))
                .child(erro.to_owned())
        }))
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("Tab troca de campo · ↵ salva · Esc fecha"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_S))
                        .child({
                            let on_action = on_action.clone();
                            div()
                                .id("script-cancelar")
                                .px(px(theme::SPACE_M))
                                .py(px(4.0))
                                .rounded(px(theme::RADIUS_SM))
                                .text_xs()
                                .text_color(rgb(palette.text))
                                .bg(rgb(palette.surface_hover))
                                .cursor_pointer()
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    on_action(ScriptDialogAction::Cancelar, window, cx);
                                })
                                .child("cancelar")
                        })
                        .child({
                            let confirmar = props.confirmar.to_owned();
                            let on_action = on_action.clone();
                            div()
                                .id("script-salvar")
                                .px(px(theme::SPACE_M))
                                .py(px(4.0))
                                .rounded(px(theme::RADIUS_SM))
                                .text_xs()
                                .text_color(rgb(palette.background))
                                .bg(rgb(palette.accent))
                                .cursor_pointer()
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    on_action(ScriptDialogAction::Salvar, window, cx);
                                })
                                .child(confirmar)
                        }),
                ),
        )
        .into_any_element()
}

/// Campo de texto clicável, com o foco desenhado na borda.
#[allow(clippy::too_many_arguments)]
fn campo_de_texto(
    palette: &Palette,
    chave: &str,
    rotulo: &str,
    texto: &str,
    dica: &str,
    alvo: Campo,
    focado: bool,
    cursor: bool,
    caret: Option<usize>,
    on_action: &Acao,
) -> AnyElement {
    let palette = *palette;
    let on_action = on_action.clone();

    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(rotulo.to_owned()),
        )
        .child(
            div()
                .id(ElementId::Name(format!("{chave}-caixa").into()))
                .flex()
                .items_center()
                .h(px(28.0))
                .px(px(theme::SPACE_S))
                .overflow_hidden()
                .rounded(px(theme::RADIUS_SM))
                .border_1()
                .border_color(rgb(if focado {
                    palette.accent
                } else {
                    palette.border
                }))
                .bg(rgb(palette.background))
                .cursor_text()
                .on_click(move |_: &ClickEvent, window, cx| {
                    on_action(ScriptDialogAction::Campo(alvo), window, cx);
                })
                // Texto longo rola para o lado em vez de vazar da caixa: comando colado costuma
                // ser bem maior que a largura do modal.
                .child({
                    let aceso = focado && cursor;
                    let (antes, depois) = caret.map_or((texto, ""), |caret| {
                        crate::app::texto::dividir(texto, caret)
                    });

                    div()
                        .flex()
                        .items_center()
                        .whitespace_nowrap()
                        .child(if texto.is_empty() {
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(dica.to_owned())
                                .into_any_element()
                        } else {
                            div()
                                .text_sm()
                                .text_color(rgb(palette.text))
                                .child(antes.to_owned())
                                .into_any_element()
                        })
                        .child(div().flex_none().w(px(1.0)).h(px(14.0)).bg(rgb(if aceso {
                            palette.accent
                        } else {
                            palette.surface
                        })))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(palette.text))
                                .child(depois.to_owned()),
                        )
                }),
        )
        .into_any_element()
}

/// Título pequeno em cima de uma fileira de chips.
fn grupo(palette: &Palette, rotulo: &str, chips: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(rotulo.to_owned()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .children(chips),
        )
        .into_any_element()
}

/// Chip de escolha (tipo ou escopo).
fn chip(
    palette: &Palette,
    chave: String,
    rotulo: &str,
    ativo: bool,
    acao: ScriptDialogAction,
    on_action: &Acao,
) -> AnyElement {
    let palette = *palette;
    let on_action = on_action.clone();

    div()
        .id(ElementId::Name(chave.into()))
        .px(px(theme::SPACE_S))
        .py(px(2.0))
        .rounded(px(theme::RADIUS_SM))
        .text_xs()
        .text_color(rgb(if ativo { palette.accent } else { palette.text }))
        .border_1()
        .border_color(rgb(if ativo {
            palette.accent
        } else {
            palette.border
        }))
        .cursor_pointer()
        .on_click(move |_: &ClickEvent, window, cx| {
            on_action(acao, window, cx);
        })
        .child(rotulo.to_owned())
        .into_any_element()
}
