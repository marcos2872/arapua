//! Modal de gerenciar scripts do repositório (`03` §4.3).
//!
//! Lista os comandos locais (`.arapua/scripts.json`) com editar/remover e o "adicionar". Quando um
//! item está em edição, o cartão mostra o mesmo formulário do modal de adicionar — um só componente
//! de campo, dois modos.

use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::IconName,
        kit::{
            button::{Button, Tamanho, Variante},
            list::{self, Linha},
            modal::{self, Ancoragem},
        },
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

    // A camada só fecha quando é a lista: no formulário, o Esc é do formulário.
    modal::veu("gerenciar-backdrop").child(
        modal::card(&palette, theme::CARD_WIDTH, Ancoragem::Centro)
            .gap(px(theme::SPACE_M))
            .p(px(theme::SPACE_M))
            .child(modal::cabecalho(
                &palette,
                titulo.to_owned(),
                Some((IconName::Play, palette.success)),
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window, cx| {
                        on_action(GerenciarAction::Fechar, window, cx);
                    }
                },
            ))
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
        linhas.push(list::vazio(&palette, vazio.to_owned()).into_any_element());
    }

    for item in itens {
        let editar = on_action.clone();
        let remover = on_action.clone();
        let id_editar = item.id.clone();
        let id_remover = item.id.clone();

        let titulo = Linha::new(
            crate::ui::id_de("gerenciar-script", &item.id),
            item.nome.clone(),
        )
        .detalhe(format!("{} · {}", item.tipo, item.id))
        .detalhe_abaixo();

        let linha = list::row(&palette, titulo, {
            let editar = editar.clone();
            let id = id_editar.clone();
            move |_: &ClickEvent, window, cx| {
                editar(GerenciarAction::Editar(id.clone()), window, cx);
            }
        });

        linhas.push(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_S))
                .border_b_1()
                .border_color(rgb(palette.divider))
                .child(linha.flex_1().min_w(px(0.0)))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_S))
                        .child(
                            Button::new(
                                &palette,
                                crate::ui::id_de("gerenciar-editar", &item.id),
                                "editar",
                                Variante::Ghost,
                            )
                            .size(Tamanho::Sm)
                            .on_click(move |_: &ClickEvent, window, cx| {
                                editar(GerenciarAction::Editar(id_editar.clone()), window, cx);
                            })
                            .render(),
                        )
                        .child(
                            Button::new(
                                &palette,
                                crate::ui::id_de("gerenciar-remover", &item.id),
                                "remover",
                                Variante::Ghost,
                            )
                            .size(Tamanho::Sm)
                            .on_click(move |_: &ClickEvent, window, cx| {
                                remover(GerenciarAction::Remover(id_remover.clone()), window, cx);
                            })
                            .render(),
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
            Button::new(
                &palette,
                "gerenciar-adicionar",
                "adicionar comando",
                Variante::Ghost,
            )
            .size(Tamanho::Sm)
            .leading(IconName::Plus)
            .on_click(move |_: &ClickEvent, window, cx| {
                adicionar(GerenciarAction::Adicionar, window, cx);
            })
            .render(),
        )
        .into_any_element()
}
