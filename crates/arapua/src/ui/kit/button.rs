//! Botão com rótulo: a única fonte do desenho de botão do app.
//!
//! Antes deste arquivo o mesmo botão existia em cinco medidas (24, 26, 28, 30) e dois jeitos de
//! hover (`opacity`, troca de fundo). Aqui a variante decide as cores e o tamanho decide a caixa.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::spinner::spinner,
    },
};

/// Papel do botão na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variante {
    /// Ação principal (fundo de destaque).
    Primary,
    /// Ação secundária (fundo sob o mouse).
    Secondary,
    /// Controle quieto com borda (stepper, atalho).
    Quiet,
    /// Opção escolhida num grupo.
    Selected,
    /// Ação destrutiva.
    Danger,
    /// Ação em texto, sem caixa.
    Ghost,
}

/// Caixa do botão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tamanho {
    /// 24 px de altura.
    Sm,
    /// 28 px de altura.
    Md,
    /// 28×28, só ícone ou só sinal.
    Square,
}

/// Cores resolvidas de um botão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cores {
    /// Fundo.
    pub fundo: u32,
    /// Texto e ícone.
    pub texto: u32,
    /// Borda.
    pub borda: u32,
    /// `true` quando o hover escurece em vez de trocar o fundo.
    pub escurece: bool,
}

/// Cores da variante num estado.
pub fn cores(palette: &Palette, variante: Variante, desabilitado: bool) -> Cores {
    if desabilitado {
        return Cores {
            fundo: palette.surface,
            texto: palette.text_muted,
            borda: palette.border,
            escurece: false,
        };
    }

    match variante {
        Variante::Primary => Cores {
            fundo: palette.accent,
            texto: palette.background,
            borda: palette.accent,
            escurece: true,
        },
        Variante::Selected => Cores {
            fundo: palette.accent_soft,
            texto: palette.accent,
            borda: palette.accent,
            escurece: true,
        },
        Variante::Danger => Cores {
            fundo: palette.danger,
            texto: palette.background,
            borda: palette.danger,
            escurece: true,
        },
        Variante::Secondary => Cores {
            fundo: palette.surface,
            texto: palette.text,
            borda: palette.border,
            escurece: false,
        },
        Variante::Quiet => Cores {
            fundo: palette.surface,
            texto: palette.text,
            borda: palette.border,
            escurece: false,
        },
        Variante::Ghost => Cores {
            fundo: palette.surface,
            texto: palette.text_muted,
            borda: palette.surface,
            escurece: false,
        },
    }
}

/// Ação de clique guardada no botão até o desenho.
type Clique = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Botão montado por construtor e desenhado no [`Button::render`].
pub struct Button {
    palette: Palette,
    id: ElementId,
    label: SharedString,
    variante: Variante,
    tamanho: Tamanho,
    leading: Option<IconName>,
    desabilitado: bool,
    carregando: bool,
    on_click: Option<Clique>,
    focavel: bool,
    focado: bool,
}

impl std::fmt::Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("variante", &self.variante)
            .field("tamanho", &self.tamanho)
            .field("desabilitado", &self.desabilitado)
            .finish()
    }
}

impl Button {
    /// Botão com rótulo; sem `on_click` ele nasce desabilitado de clique.
    pub fn new(
        palette: &Palette,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        variante: Variante,
    ) -> Self {
        Self {
            palette: *palette,
            id: id.into(),
            label: label.into(),
            variante,
            tamanho: Tamanho::Md,
            leading: None,
            desabilitado: false,
            carregando: false,
            on_click: None,
            focavel: false,
            focado: false,
        }
    }

    /// Entra na ordem de Tab (Configurações) e ganha borda de foco.
    pub fn focavel(mut self) -> Self {
        self.focavel = true;
        self
    }

    /// Foco de teclado desenhado pelo dono (diálogo): borda mais forte e 2 px.
    pub fn focado(mut self, focado: bool) -> Self {
        self.focado = focado;
        self
    }

    /// Ação do clique esquerdo.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// Ícone antes do rótulo.
    pub fn leading(mut self, name: IconName) -> Self {
        self.leading = Some(name);
        self
    }

    /// Caixa do botão.
    pub fn size(mut self, tamanho: Tamanho) -> Self {
        self.tamanho = tamanho;
        self
    }

    /// Apagado e sem clique.
    pub fn disabled(mut self, desabilitado: bool) -> Self {
        self.desabilitado = desabilitado;
        self
    }

    /// Ação em andamento: mostra o spinner no lugar do ícone e bloqueia o clique (o rótulo fica
    /// com quem chamou, ex.: `Apagando…`).
    pub fn loading(mut self, carregando: bool) -> Self {
        self.carregando = carregando;
        self
    }

    /// Desenha.
    pub fn render(self) -> Stateful<Div> {
        let palette = self.palette;
        let cores = cores(&palette, self.variante, self.desabilitado);
        let cor = rgb(cores.texto);
        let spinner_id = ElementId::Name(format!("{}-spinner", self.id).into());

        let altura = match self.tamanho {
            Tamanho::Sm => theme::CONTROL_SM,
            Tamanho::Md | Tamanho::Square => theme::CONTROL_HEIGHT,
        };

        let mut botao = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(theme::SPACE_XS))
            .h(px(altura))
            .rounded(px(theme::RADIUS_SM))
            .bg(rgb(cores.fundo))
            .text_color(cor)
            .border_1()
            .border_color(rgb(cores.borda))
            .text_sm();

        botao = match self.tamanho {
            Tamanho::Square => botao.w(px(altura)),
            Tamanho::Sm | Tamanho::Md => botao.px(px(if self.tamanho == Tamanho::Sm {
                theme::SPACE_S
            } else {
                theme::SPACE_M
            })),
        };

        if self.desabilitado || self.carregando {
            botao = botao.cursor_default();
        } else {
            botao = botao.cursor_pointer().hover(move |style| {
                if cores.escurece {
                    style.opacity(0.9)
                } else {
                    style
                        .bg(rgb(palette.surface_hover))
                        .text_color(rgb(palette.text))
                }
            });

            if let Some(on_click) = self.on_click {
                botao = botao.on_click(on_click);
            }
        }

        if self.carregando {
            botao = botao.child(spinner(spinner_id, theme::ICON_SIZE_SM, cor));
        } else if let Some(leading) = self.leading {
            botao = botao.child(icon(leading, theme::ICON_SIZE_SM, cor));
        }

        // O rótulo entra sempre: no `Square` ele é o próprio sinal (`−`, `+`, `×`).
        if !self.label.is_empty() {
            botao = botao.child(self.label.clone());
        }

        if self.focado && !self.desabilitado {
            botao = botao.border_2().border_color(rgb(palette.text));
        }

        if self.focavel && !self.desabilitado && !self.carregando {
            botao = botao
                .tab_index(0)
                .focus(move |style| style.border_color(rgb(palette.text)));
        }

        botao
    }
}

#[cfg(test)]
mod tests {
    use super::Variante;
    use crate::theme::Palette;

    #[test]
    fn cada_variante_tem_fundo_e_texto_proprios() {
        let palette = Palette::DARK;
        let variantes = [
            Variante::Primary,
            Variante::Secondary,
            Variante::Quiet,
            Variante::Selected,
            Variante::Danger,
            Variante::Ghost,
        ];

        for variante in variantes {
            let normais = super::cores(&palette, variante, false);
            assert_ne!(normais.fundo, normais.texto, "{variante:?} sem contraste");
            let apagadas = super::cores(&palette, variante, true);
            assert_eq!(apagadas.texto, palette.text_muted, "{variante:?} ligado");
        }
    }

    #[test]
    fn destaque_usa_o_ambar_do_tema_nos_dois_temas() {
        for palette in [Palette::DARK, Palette::LIGHT] {
            let primario = super::cores(&palette, Variante::Primary, false);
            assert_eq!(primario.fundo, palette.accent);
            assert_eq!(primario.texto, palette.background);
            let selecionado = super::cores(&palette, Variante::Selected, false);
            assert_eq!(selecionado.fundo, palette.accent_soft);
            assert_eq!(selecionado.texto, palette.accent);
        }
    }

    #[test]
    fn so_as_variantes_de_destaque_escurecem_no_hover() {
        let palette = Palette::DARK;
        for variante in [Variante::Quiet, Variante::Ghost, Variante::Secondary] {
            assert!(
                !super::cores(&palette, variante, false).escurece,
                "{variante:?}"
            );
        }
        for variante in [Variante::Primary, Variante::Selected, Variante::Danger] {
            assert!(
                super::cores(&palette, variante, false).escurece,
                "{variante:?}"
            );
        }
    }
}
