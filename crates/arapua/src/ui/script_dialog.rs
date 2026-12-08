//! Modal de comando: adicionar (`03` §4.1) e o formulário reaproveitado pelo gerenciador.
//!
//! Dois campos de texto (nome e comando), o tipo em chips e — ao adicionar — o escopo. Só desenho e
//! a navegação de campo: o `Root` valida, deriva o id e grava no `scripts.json` certo.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, Styled, Window, div, px,
    rgb,
};

use core_state::script::TipoScript;

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::{
            button::{Button, Tamanho, Variante},
            chip::filtro,
            field::{Campo as CampoDoKit, field},
            modal::{self, Ancoragem},
            section,
        },
    },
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

    modal::veu("script-backdrop").child(
        modal::card(&palette, theme::CARD_WIDTH, Ancoragem::Centro)
            .p(px(theme::SPACE_M))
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
        let on_action = on_action.clone();
        tipos.push(
            filtro(
                &palette,
                ElementId::Name(format!("script-tipo-{}", tipo.nome()).into()),
                tipo.rotulo(),
                props.tipo == tipo,
                move |_: &ClickEvent, window, cx| {
                    on_action(ScriptDialogAction::Tipo(tipo), window, cx);
                },
            )
            .into_any_element(),
        );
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
                .child(section::titulo(&palette, "comando")),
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
        .child(modal::rodape(
            &palette,
            Some("Tab troca de campo · ↵ salva · Esc fecha"),
            vec![
                Button::new(&palette, "script-cancelar", "cancelar", Variante::Secondary)
                    .size(Tamanho::Sm)
                    .on_click({
                        let on_action = on_action.clone();
                        move |_: &ClickEvent, window, cx| {
                            on_action(ScriptDialogAction::Cancelar, window, cx);
                        }
                    })
                    .render()
                    .into_any_element(),
                Button::new(
                    &palette,
                    "script-salvar",
                    props.confirmar.to_owned(),
                    Variante::Primary,
                )
                .size(Tamanho::Sm)
                .on_click({
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window, cx| {
                        on_action(ScriptDialogAction::Salvar, window, cx);
                    }
                })
                .render()
                .into_any_element(),
            ],
        ))
        .into_any_element()
}

/// Campo de texto do formulário, com rótulo e foco.
#[allow(clippy::too_many_arguments)]
fn campo_de_texto(
    palette: &Palette,
    chave: &str,
    rotulo: &str,
    texto: &str,
    dica: &str,
    alvo: Campo,
    _focado: bool,
    cursor: bool,
    caret: Option<usize>,
    on_action: &Acao,
) -> AnyElement {
    let palette = *palette;
    let on_action = on_action.clone();

    let mut campo = CampoDoKit::new(texto, dica).fundo(palette.background);
    if let Some(caret) = caret {
        campo = campo.caret(caret, cursor);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(theme::SPACE_XS))
        .child(section::rotulo(&palette, rotulo.to_owned()))
        .child(field(
            &palette,
            ElementId::Name(format!("{chave}-caixa").into()),
            campo,
            move |_: &ClickEvent, window, cx| {
                on_action(ScriptDialogAction::Campo(alvo), window, cx);
            },
        ))
        .into_any_element()
}

/// Título pequeno em cima de uma fileira de chips.
fn grupo(palette: &Palette, rotulo: &str, chips: Vec<AnyElement>) -> AnyElement {
    let palette = *palette;
    div()
        .flex()
        .flex_col()
        .gap(px(theme::SPACE_XS))
        .child(section::rotulo(&palette, rotulo.to_owned()))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(theme::SPACE_XS))
                .children(chips),
        )
        .into_any_element()
}
