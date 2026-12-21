//! Diálogo modal de confirmação.

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, ParentElement, SharedString,
    Stateful, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::kit::{
        button::{Button, Variante},
        list::{self, EstadoDaLinha, Linha},
        modal::{self, Ancoragem},
        section,
    },
};

/// Conteúdo do diálogo.
pub struct DialogProps {
    /// Título curto.
    pub title: SharedString,
    /// Texto explicando a consequência.
    pub message: SharedString,
    /// Rótulo do botão de confirmar.
    pub confirm_label: SharedString,
    /// Papel da confirmação: ações destrutivas usam a variante de perigo.
    pub confirmacao: Variante,
    /// Corpo extra (lista de escolha), desenhado entre a mensagem e os botões.
    pub body: Option<AnyElement>,
    /// A confirmação está executando a ação: o botão vira spinner e cancelar fica bloqueado.
    pub confirm_loading: bool,
    /// Erro da última tentativa, mostrado antes dos botões.
    pub error: Option<SharedString>,
    /// Foco de teclado: `Some(false)` = cancelar, `Some(true)` = confirmar; `None` = sem foco.
    pub foco: Option<bool>,
    /// Dica curta do rodapé (teclado).
    pub dica: Option<SharedString>,
}

impl DialogProps {
    /// Diálogo com título, mensagem e rótulo do botão.
    pub fn new(title: &str, message: &str, confirm_label: &str) -> Self {
        Self {
            title: title.to_owned().into(),
            message: message.to_owned().into(),
            confirm_label: confirm_label.to_owned().into(),
            confirmacao: Variante::Primary,
            body: None,
            confirm_loading: false,
            error: None,
            foco: None,
            dica: None,
        }
    }
}

/// Overlay com o cartão do diálogo. Deve ser o último filho de um pai `relative`.
pub fn dialog(
    palette: &Palette,
    props: DialogProps,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;

    modal::veu("dialog-backdrop").child(
        modal::card(&palette, theme::CARD_WIDTH, Ancoragem::Centro)
            .gap(px(theme::SPACE_M))
            .p(px(theme::SPACE_L))
            .child(section::titulo_marcado(&palette, props.title))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_muted))
                    .child(props.message),
            )
            .children(props.body)
            .children(
                props
                    .error
                    .map(|erro| div().text_sm().text_color(rgb(palette.danger)).child(erro)),
            )
            .child(modal::rodape(
                &palette,
                props.dica.as_deref().map(|v| &**v),
                vec![
                    Button::new(&palette, "dialog-cancel", "cancelar", Variante::Secondary)
                        .disabled(props.confirm_loading)
                        .focado(props.foco == Some(false))
                        .on_click(on_cancel)
                        .render()
                        .into_any_element(),
                    Button::new(
                        &palette,
                        "dialog-confirm",
                        props.confirm_label,
                        props.confirmacao,
                    )
                    .loading(props.confirm_loading)
                    .focado(props.foco == Some(true))
                    .on_click(on_confirm)
                    .render()
                    .into_any_element(),
                ],
            )),
    )
}

/// Coluna rolável para agrupar linhas de escolha ([`opcao`]) no corpo do diálogo.
pub fn lista_com_altura(palette: &Palette, key: &'static str, altura: f32) -> Stateful<Div> {
    list::lista(
        ElementId::Name(format!("dialog-lista-{key}").into()),
        Some(altura),
    )
    .border_1()
    .border_color(rgb(palette.divider))
    .rounded(px(theme::RADIUS_SM))
}

/// Uma linha de escolha única: a selecionada fica com o fundo de destaque.
pub fn opcao(
    palette: &Palette,
    key: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let key: SharedString = key.into();
    let label: SharedString = label.into();

    let estado = if selected {
        EstadoDaLinha::Selecionada
    } else {
        EstadoDaLinha::Normal
    };

    list::row(
        palette,
        Linha::new(crate::ui::id_de("dialog-opcao", &key), label)
            .estado(estado)
            .altura(theme::CONTROL_SM)
            .pequena(),
        on_click,
    )
}
