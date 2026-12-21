//! Campo de texto: valor, dica, cursor piscante e borda de foco.
//!
//! A edição (inserir, apagar, andar por caractere) é do `app::texto`; este componente só desenha
//! `antes | cursor | depois`. Quem digita é o `Root`, dono do campo em foco.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::theme::{self, Palette};

/// Um campo pronto para desenhar.
#[derive(Debug, Clone)]
pub struct Campo<'a> {
    /// Texto atual.
    pub valor: &'a str,
    /// Texto de dica quando vazio.
    pub dica: &'a str,
    /// Posição do cursor em bytes (`None` = campo desfocado).
    pub caret: Option<usize>,
    /// Fase do pisca (vem do `Root`, o mesmo relógio do terminal).
    pub cursor: bool,
    /// Fonte mono (caminho, comando).
    pub mono: bool,
    /// Largura fixa; `None` ocupa o espaço.
    pub largura: Option<f32>,
    /// Fundo da caixa (`None` = fundo da janela).
    pub fundo: Option<u32>,
    /// Entra na ordem de Tab (Configurações).
    pub focavel: bool,
}

impl<'a> Campo<'a> {
    /// Campo com texto e dica; desfocado e sem fonte mono.
    pub fn new(valor: &'a str, dica: &'a str) -> Self {
        Self {
            valor,
            dica,
            caret: None,
            cursor: false,
            mono: false,
            largura: None,
            fundo: None,
            focavel: false,
        }
    }

    /// Cursor visível na posição (em bytes).
    pub fn caret(mut self, caret: usize, cursor: bool) -> Self {
        self.caret = Some(caret);
        self.cursor = cursor;
        self
    }

    /// Fonte mono.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Largura fixa.
    pub fn largura(mut self, largura: f32) -> Self {
        self.largura = Some(largura);
        self
    }

    /// Fundo diferente do fundo da janela.
    pub fn fundo(mut self, fundo: u32) -> Self {
        self.fundo = Some(fundo);
        self
    }

    /// Entra na ordem de Tab e ganha borda de foco.
    pub fn focavel(mut self) -> Self {
        self.focavel = true;
        self
    }
}

/// Desenha o campo. Clique pede o foco ao dono.
pub fn field(
    palette: &Palette,
    id: impl Into<ElementId>,
    campo: Campo<'_>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let focado = campo.caret.is_some();

    let mut caixa = div()
        .id(id)
        .flex()
        .items_center()
        .h(px(theme::CONTROL_HEIGHT))
        .px(px(theme::SPACE_S))
        .overflow_hidden()
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(campo.fundo.unwrap_or(palette.background)))
        .border_1()
        .border_color(rgb(if focado {
            palette.accent
        } else {
            palette.border
        }))
        .text_sm()
        .text_color(rgb(if campo.valor.is_empty() {
            palette.text_muted
        } else {
            palette.text
        }))
        .cursor_text()
        .on_click(on_click);

    if campo.focavel {
        caixa = caixa
            .tab_index(0)
            .focus(move |style| style.border_color(rgb(palette.accent)));
    }

    if let Some(largura) = campo.largura {
        caixa = caixa.w(px(largura));
    } else {
        caixa = caixa.flex_1().min_w(px(0.0));
    }

    if campo.mono {
        caixa = caixa.font(gpui::font(theme::TERMINAL_FONT_FAMILY));
    }

    // Texto longo é cortado na borda; o cursor pode sair de vista, como num input nativo.
    let (antes, depois) = match campo.caret {
        Some(caret) => crate::app::texto::dividir(campo.valor, caret),
        None => (campo.valor, ""),
    };

    caixa
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .truncate()
                .child(if campo.valor.is_empty() {
                    campo.dica.to_owned()
                } else {
                    antes.to_owned()
                }),
        )
        .child(div().flex_none().w(px(1.0)).h(px(14.0)).ml(px(1.0)).bg(rgb(
            if focado && campo.cursor {
                palette.accent
            } else {
                palette.surface
            },
        )))
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .child(depois.to_owned()),
        )
}
