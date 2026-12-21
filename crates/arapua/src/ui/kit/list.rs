//! Linha de lista, lista rolável e estado vazio.
//!
//! Dez telas desenhavam a mesma linha clicável com hover, ícone, subtítulo e atalho. Aqui o estado
//! (`normal`, `focada`, `selecionada`, `desabilitada`, `perigo`) decide a cor e o clique.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::spinner::spinner,
    },
};

/// Estado de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDaLinha {
    /// Texto normal, hover troca o fundo.
    Normal,
    /// Em foco pelo teclado (fundo do hover, sem clique próprio).
    Focada,
    /// Escolhida (fundo de destaque).
    Selecionada,
    /// Apagada e sem clique.
    Desabilitada,
    /// Ação destrutiva (texto em vermelho).
    Perigo,
}

/// Uma linha pronta para desenhar.
#[derive(Debug, Clone)]
pub struct Linha {
    /// Id do elemento — único, com o dono embutido quando a linha se repete.
    pub id: ElementId,
    /// Texto principal.
    pub titulo: SharedString,
    /// Texto secundário (motivo, contagem).
    pub detalhe: Option<SharedString>,
    /// Atalho à direita.
    pub atalho: Option<SharedString>,
    /// Ícone à esquerda e a cor dele.
    pub icone: Option<(IconName, u32)>,
    /// A linha está esperando algo: o ícone vira spinner e o clique não dispara.
    pub carregando: bool,
    /// Estado.
    pub estado: EstadoDaLinha,
    /// Altura da linha.
    pub altura: f32,
    /// Texto pequeno (listas compactas) em vez do corpo padrão.
    pub pequena: bool,
    /// Detalhe embaixo do título em vez de à direita.
    pub detalhe_abaixo: bool,
}

impl Linha {
    /// Linha normal com título.
    pub fn new(id: impl Into<ElementId>, titulo: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            titulo: titulo.into(),
            detalhe: None,
            atalho: None,
            icone: None,
            carregando: false,
            estado: EstadoDaLinha::Normal,
            altura: theme::LIST_ROW_HEIGHT,
            pequena: false,
            detalhe_abaixo: false,
        }
    }

    /// Texto secundário.
    pub fn detalhe(mut self, detalhe: impl Into<SharedString>) -> Self {
        self.detalhe = Some(detalhe.into());
        self
    }

    /// Atalho à direita.
    pub fn atalho(mut self, atalho: impl Into<SharedString>) -> Self {
        self.atalho = Some(atalho.into());
        self
    }

    /// Ícone à esquerda.
    pub fn icone(mut self, nome: IconName, cor: u32) -> Self {
        self.icone = Some((nome, cor));
        self
    }

    /// Carregando: o ícone vira spinner e o clique não dispara.
    pub fn carregando(mut self, carregando: bool) -> Self {
        self.carregando = carregando;
        self
    }

    /// Estado.
    pub fn estado(mut self, estado: EstadoDaLinha) -> Self {
        self.estado = estado;
        self
    }

    /// Altura da linha.
    pub fn altura(mut self, altura: f32) -> Self {
        self.altura = altura;
        self
    }

    /// Texto pequeno (lista compacta).
    pub fn pequena(mut self) -> Self {
        self.pequena = true;
        self
    }

    /// Detalhe embaixo do título (a linha cresce para caber as duas linhas).
    pub fn detalhe_abaixo(mut self) -> Self {
        self.detalhe_abaixo = true;
        self.altura = theme::LIST_ROW_HEIGHT + 8.0;
        self
    }
}

/// Cor do texto conforme o estado.
pub fn cor_do_texto(palette: &Palette, estado: EstadoDaLinha) -> u32 {
    match estado {
        EstadoDaLinha::Desabilitada => palette.text_muted,
        EstadoDaLinha::Selecionada => palette.accent,
        EstadoDaLinha::Perigo => palette.danger,
        EstadoDaLinha::Normal | EstadoDaLinha::Focada => palette.text,
    }
}

/// Cor do texto secundário (subtítulo, atalho).
pub fn cor_secundaria(palette: &Palette, estado: EstadoDaLinha) -> u32 {
    match estado {
        EstadoDaLinha::Selecionada => palette.accent,
        _ => palette.text_muted,
    }
}

/// Fundo fixo do estado (`None` = transparente, só o hover pinta).
pub fn fundo_do_estado(palette: &Palette, estado: EstadoDaLinha) -> Option<u32> {
    match estado {
        EstadoDaLinha::Selecionada => Some(palette.accent_soft),
        EstadoDaLinha::Focada => Some(palette.surface_hover),
        EstadoDaLinha::Normal | EstadoDaLinha::Desabilitada | EstadoDaLinha::Perigo => None,
    }
}

/// Uma linha de lista.
pub fn row(
    palette: &Palette,
    linha: Linha,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let cor = cor_do_texto(&palette, linha.estado);
    let cor_secundaria = cor_secundaria(&palette, linha.estado);
    let spinner_id = ElementId::NamedChild(
        Box::new(linha.id.clone()),
        SharedString::new_static("spinner"),
    );

    let mut elemento = div()
        .id(linha.id.clone())
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::SPACE_S))
        .px(px(theme::SPACE_S))
        .rounded(px(theme::RADIUS_SM))
        .text_color(rgb(cor));

    // A linha de duas linhas cresce com o texto (app_font_size): altura mínima, não fixa.
    elemento = if linha.detalhe_abaixo {
        elemento.min_h(px(linha.altura))
    } else {
        elemento.h(px(linha.altura))
    };

    elemento = if linha.pequena {
        elemento.text_xs()
    } else {
        elemento.text_sm()
    };

    if let Some(fundo) = fundo_do_estado(&palette, linha.estado) {
        elemento = elemento.bg(rgb(fundo));
    }

    if linha.estado != EstadoDaLinha::Desabilitada && !linha.carregando {
        elemento = elemento
            .cursor_pointer()
            .hover(move |style| match linha.estado {
                EstadoDaLinha::Selecionada => style.opacity(0.92),
                _ => style
                    .bg(rgb(palette.surface_hover))
                    .text_color(rgb(palette.text)),
            })
            .on_click(on_click);
        if linha.estado == EstadoDaLinha::Selecionada {
            elemento = elemento.border_l_2().border_color(rgb(palette.accent));
        }
    } else {
        elemento = elemento.cursor_default();
    }

    if linha.carregando {
        elemento = elemento.child(spinner(
            spinner_id,
            theme::ICON_SIZE,
            rgb(palette.text_muted),
        ));
    } else if let Some((nome, cor_do_icone)) = linha.icone {
        elemento = elemento.child(icon(nome, theme::ICON_SIZE, rgb(cor_do_icone)));
    }

    let mut centro = div().flex().flex_col().flex_1().min_w(px(0.0)).child(
        div()
            .truncate()
            .whitespace_nowrap()
            .child(linha.titulo.clone()),
    );

    if linha.detalhe_abaixo
        && let Some(detalhe) = linha.detalhe.clone()
    {
        centro = centro.child(
            div()
                .text_xs()
                .text_color(rgb(cor_secundaria))
                .truncate()
                .whitespace_nowrap()
                .child(detalhe),
        );
    }

    elemento = elemento.child(centro);

    if !linha.detalhe_abaixo
        && let Some(detalhe) = linha.detalhe
    {
        elemento = elemento.child(
            div()
                .flex_none()
                .text_xs()
                .text_color(rgb(cor_secundaria))
                .child(detalhe),
        );
    }

    if let Some(atalho) = linha.atalho {
        elemento = elemento.child(
            div()
                .flex_none()
                .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                .text_xs()
                .text_color(rgb(cor_secundaria))
                .child(atalho.clone()),
        );
    }

    elemento
}

/// Coluna rolável de linhas.
pub fn lista(id: impl Into<ElementId>, altura_max: Option<f32>) -> Stateful<Div> {
    let lista = div().id(id).flex().flex_col().overflow_y_scroll();

    match altura_max {
        Some(altura) => lista.max_h(px(altura)),
        None => lista.flex_1().min_h(px(0.0)),
    }
}

/// Texto de "nada aqui" (lista vazia, seção sem itens).
pub fn vazio(palette: &Palette, texto: impl Into<SharedString>) -> impl IntoElement {
    let palette = *palette;
    div()
        .px(px(theme::SPACE_S))
        .py(px(theme::SPACE_M))
        .text_xs()
        .text_color(rgb(palette.text_muted))
        .child(texto.into())
}

/// Linha vertical separando grupos dentro de uma lista/menu.
pub fn divisor(palette: &Palette) -> Div {
    div()
        .my(px(theme::SPACE_XS))
        .h(px(1.0))
        .bg(rgb(palette.divider))
}

#[cfg(test)]
mod tests {
    use super::{EstadoDaLinha, Linha, cor_do_texto, fundo_do_estado};
    use crate::theme::{self, Palette};

    #[test]
    fn estado_decide_cor_e_fundo() {
        let palette = Palette::DARK;

        assert_eq!(
            cor_do_texto(&palette, EstadoDaLinha::Desabilitada),
            palette.text_muted
        );
        assert_eq!(
            cor_do_texto(&palette, EstadoDaLinha::Perigo),
            palette.danger
        );
        assert_eq!(
            cor_do_texto(&palette, EstadoDaLinha::Selecionada),
            palette.accent
        );
        assert_eq!(
            fundo_do_estado(&palette, EstadoDaLinha::Selecionada),
            Some(palette.accent_soft)
        );
        assert_eq!(fundo_do_estado(&palette, EstadoDaLinha::Normal), None);
    }

    #[test]
    fn linha_padrao_tem_altura_de_lista_e_texto_normal() {
        let linha = Linha::new("x", "título");
        assert_eq!(linha.altura, theme::LIST_ROW_HEIGHT);
        assert!(!linha.pequena);
        assert!(!linha.detalhe_abaixo);
        assert_eq!(linha.estado, EstadoDaLinha::Normal);
    }
}
