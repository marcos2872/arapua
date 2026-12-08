//! Modal de gerenciar scripts do repositório (`03` §4.3).
//!
//! Lista os comandos locais (`.arapua/scripts.json`) com editar/remover e o "adicionar". Quando um
//! item está em edição, o cartão mostra o mesmo formulário do modal de adicionar — um só componente
//! de campo, dois modos.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        script_dialog::{ScriptDialogAction, ScriptDialogProps, formulario},
    },
};

/// Callback das ações do gerenciador (o `Root` reage).
pub type AcaoDoGerenciador = Rc<dyn Fn(GerenciarAction, &mut Window, &mut App)>;

/// Uma linha da lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDoGerenciador {
    /// Id do script.
    pub id: String,
    /// Nome exibido.
    pub nome: String,
    /// Rótulo do tipo (`rodar`, `testes`…).
    pub tipo: &'static str,
    /// Cor do tipo.
    pub cor: u32,
}

/// O que o gerenciador pede ao app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GerenciarAction {
    /// Abre o formulário de um script existente.
    Editar(String),
    /// Remove o script do arquivo.
    Remover(String),
    /// Abre o formulário vazio.
    Adicionar,
    /// Fecha o gerenciador.
    Fechar,
    /// Ação do formulário aberto.
    Formulario(ScriptDialogAction),
}

/// Desenha o gerenciador (lista ou formulário).
pub fn script_manager(
    palette: &Palette,
    titulo: &str,
    vazio: &str,
    itens: &[ItemDoGerenciador],
    form: Option<ScriptDialogProps<'_>>,
    on_action: impl Fn(GerenciarAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action: AcaoDoGerenciador = Rc::new(on_action);

    let corpo: AnyElement = match form {
        Some(props) => {
            let on_action = on_action.clone();
            formulario(
                &palette,
                props,
                Rc::new(move |action, window, cx| {
                    on_action(GerenciarAction::Formulario(action), window, cx);
                }),
            )
        }
        None => lista(&palette, vazio, itens, &on_action),
    };

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        // A camada só fecha quando é a lista: no formulário, o Esc é do formulário.
        .bg(gpui::rgba(0x0000_00B0))
        .child(
            div()
                .occlude()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_M))
                .w(px(theme::OVERLAY_CARD_WIDTH))
                .p(px(theme::SPACE_M))
                .rounded(px(theme::RADIUS_SM))
                .border_1()
                .border_color(rgb(palette.border))
                .bg(rgb(palette.surface))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .items_center()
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
                                        .child(titulo.to_owned()),
                                ),
                        )
                        .child({
                            let on_action = on_action.clone();
                            div()
                                .id("gerenciar-fechar")
                                .text_sm()
                                .text_color(rgb(palette.text_muted))
                                .cursor_pointer()
                                .hover(|style| style.text_color(rgb(palette.text)))
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    on_action(GerenciarAction::Fechar, window, cx);
                                })
                                .child("×")
                        }),
                )
                .child(corpo),
        )
}

/// Lista dos comandos locais com as ações de cada linha.
fn lista(
    palette: &Palette,
    vazio: &str,
    itens: &[ItemDoGerenciador],
    on_action: &AcaoDoGerenciador,
) -> AnyElement {
    let palette = *palette;
    let mut linhas: Vec<AnyElement> = Vec::new();

    if itens.is_empty() {
        linhas.push(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(vazio.to_owned())
                .into_any_element(),
        );
    }

    for item in itens {
        let editar = on_action.clone();
        let remover = on_action.clone();
        let id_editar = item.id.clone();
        let id_remover = item.id.clone();

        linhas.push(
            div()
                .id(ElementId::Name(format!("gerenciar-{}", item.id).into()))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_S))
                .py(px(theme::SPACE_S))
                .border_b_1()
                .border_color(rgb(palette.border))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(item.cor))
                                .truncate()
                                .whitespace_nowrap()
                                .child(item.nome.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(format!("{} · {}", item.tipo, item.id)),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_S))
                        .child(
                            div()
                                .id(ElementId::Name(
                                    format!("gerenciar-editar-{}", item.id).into(),
                                ))
                                .text_xs()
                                .text_color(rgb(palette.accent))
                                .cursor_pointer()
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    editar(GerenciarAction::Editar(id_editar.clone()), window, cx);
                                })
                                .child("editar"),
                        )
                        .child(
                            div()
                                .id(ElementId::Name(
                                    format!("gerenciar-remover-{}", item.id).into(),
                                ))
                                .text_xs()
                                .text_color(rgb(palette.danger))
                                .cursor_pointer()
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    remover(
                                        GerenciarAction::Remover(id_remover.clone()),
                                        window,
                                        cx,
                                    );
                                })
                                .child("remover"),
                        ),
                )
                .into_any_element(),
        );
    }

    let adicionar = on_action.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(theme::SPACE_S))
        .child(div().flex().flex_col().children(linhas))
        .child(
            div()
                .id("gerenciar-adicionar")
                .flex()
                .items_center()
                .gap(px(theme::SPACE_S))
                .text_xs()
                .text_color(rgb(palette.accent))
                .cursor_pointer()
                .on_click(move |_: &ClickEvent, window, cx| {
                    adicionar(GerenciarAction::Adicionar, window, cx);
                })
                .child(icon(
                    IconName::Plus,
                    theme::ICON_SIZE_SM,
                    rgb(palette.accent),
                ))
                .child("adicionar comando"),
        )
        .into_any_element()
}
