//! Busca no terminal e abertura de hyperlinks OSC 8.

use super::*;

/// Estado da barra de busca do terminal.
#[derive(Debug, Clone)]
pub(super) struct BuscaTerminal {
    /// Texto procurado.
    pub(super) consulta: String,
    /// Total de matches encontrados.
    pub(super) total: usize,
    /// Índice do match selecionado (0 = mais novo), quando há um.
    pub(super) atual: Option<usize>,
}

impl Root {
    /// Abre a barra de busca no terminal focado (`Ctrl+Alt+S`).
    pub(super) fn abrir_busca(&mut self, cx: &mut Context<Self>) {
        if self.focused_tab().is_none() {
            return;
        }
        self.notificacoes_popover = None;
        self.busca = Some(BuscaTerminal {
            consulta: String::new(),
            total: 0,
            atual: None,
        });
        cx.notify();
    }

    /// Limpa os destaques de busca de todos os terminais abertos.
    ///
    /// A busca é da aba focada: ao trocar de painel o terminal antigo não pode continuar
    /// destacado às escuras, nem sobrar destaque quando a barra fecha.
    pub(super) fn limpar_busca_dos_terminais(&mut self) {
        for terminal in self.terminals.values_mut() {
            terminal.set_search("");
        }
    }

    /// Fecha a busca e limpa os destaques de todos os terminais.
    pub(super) fn fechar_busca(&mut self, cx: &mut Context<Self>) {
        self.limpar_busca_dos_terminais();
        self.busca = None;
        cx.notify();
    }

    /// Reaplica a consulta no terminal focado, selecionando o primeiro match.
    pub(super) fn aplicar_busca(&mut self, cx: &mut Context<Self>) {
        let Some(consulta) = self.busca.as_ref().map(|b| b.consulta.clone()) else {
            return;
        };
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };

        terminal.set_search(&consulta);
        let total = terminal.search_total();
        let mut atual = None;
        if !consulta.is_empty() && total > 0 && terminal.search_next(true) {
            atual = terminal.search_selected();
        }
        if let Some(busca) = &mut self.busca {
            busca.total = total;
            busca.atual = atual;
        }
        cx.notify();
    }

    /// Vai para o próximo match (ou o anterior).
    pub(super) fn navegar_busca(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };
        terminal.search_next(forward);
        let total = terminal.search_total();
        let atual = terminal.search_selected();
        if let Some(busca) = &mut self.busca {
            busca.total = total;
            busca.atual = atual;
        }
        cx.notify();
    }

    /// Teclado enquanto a busca está aberta: Esc fecha, ↵/⇧↵ navega, o resto edita a consulta.
    pub(super) fn busca_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        match keystroke.key.as_str() {
            "escape" => self.fechar_busca(cx),
            "enter" => self.navegar_busca(!keystroke.modifiers.shift, cx),
            "backspace" => {
                if let Some(busca) = &mut self.busca {
                    busca.consulta.pop();
                }
                self.aplicar_busca(cx);
            }
            _ => {
                if let Some(texto) = typed_char(keystroke) {
                    if let Some(busca) = &mut self.busca {
                        busca.consulta.push_str(&texto);
                    }
                    self.aplicar_busca(cx);
                }
            }
        }
    }

    /// Barra flutuante da busca, sobre o canto superior direito do workspace.
    pub(super) fn busca_bar_element(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let busca = self.busca.as_ref()?;
        let (antes, depois) = texto::dividir(&busca.consulta, usize::MAX);
        let contagem = match busca.atual {
            Some(indice) if busca.total > 0 => format!("{}/{}", indice + 1, busca.total),
            _ if busca.total == 0 && !busca.consulta.is_empty() => "sem matches".to_owned(),
            _ => String::new(),
        };
        // A barra pertence ao terminal focado: nasce no canto superior direito da área medida
        // daquele painel, não no canto da janela (com split, o painel pode estar em qualquer lugar).
        let (top, left) = self
            .focused_pane()
            .and_then(|pane| self.pane_bounds.borrow().get(&pane.get()).copied())
            .map(|bounds| {
                let pane_left = f32::from(bounds.origin.x);
                let pane_right = f32::from(bounds.origin.x + bounds.size.width);
                let top = f32::from(bounds.origin.y) + theme::TERMINAL_PADDING + 4.0;
                let left = (pane_right - theme::SEARCH_BAR_WIDTH - 8.0).max(pane_left + 8.0);
                (top, left)
            })
            .unwrap_or((
                theme::TITLE_BAR_HEIGHT + 8.0,
                (self.ui_width - theme::SEARCH_BAR_WIDTH - 16.0).max(8.0),
            ));

        let barra = div()
            .id("busca-terminal")
            .occlude()
            .absolute()
            .top(px(top))
            .left(px(left))
            .w(px(theme::SEARCH_BAR_WIDTH))
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .h(px(theme::CONTROL_HEIGHT))
            .px_3()
            .rounded(px(theme::RADIUS_SM))
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgb(palette.border))
            .text_sm()
            .text_color(rgb(palette.text))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .truncate()
                    .whitespace_nowrap()
                    .child(if busca.consulta.is_empty() {
                        "buscar…".to_owned()
                    } else {
                        format!("{antes}▏{depois}")
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(contagem),
            )
            .child(
                div()
                    .id("busca-fechar")
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    // 24 px de alvo (WCAG 2.5.8).
                    .size(px(theme::CONTROL_SM))
                    .rounded(px(theme::RADIUS_SM))
                    .cursor_pointer()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .hover(|style| {
                        style
                            .bg(rgb(palette.surface_hover))
                            .text_color(rgb(palette.text))
                    })
                    .child("esc")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.fechar_busca(cx))),
            );

        Some(barra.into_any_element())
    }
}

/// Esquema permitido para abrir um hyperlink com `xdg-open`.
#[must_use]
pub(super) fn uri_permitida(uri: &str) -> bool {
    let uri = uri.trim();
    let Some((esquema, _)) = uri.split_once(':') else {
        return false;
    };
    matches!(
        esquema.to_ascii_lowercase().as_str(),
        "http" | "https" | "mailto" | "file"
    )
}

/// Abre o hyperlink fora da thread de UI.
pub(super) fn abrir_uri(uri: &str) {
    if !uri_permitida(uri) {
        crate::log_warn!("hyperlink ignorado (esquema não permitido)");
        return;
    }
    let uri = uri.to_owned();
    std::thread::spawn(
        move || match std::process::Command::new("xdg-open").arg(&uri).status() {
            Ok(status) if status.success() => {}
            Ok(status) => crate::log_warn!("xdg-open terminou com {status}"),
            Err(erro) => crate::log_warn!("não deu para abrir hyperlink: {erro}"),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::uri_permitida;

    #[test]
    fn hyperlink_so_aceita_esquemas_seguros() {
        assert!(uri_permitida("https://example.com/x"));
        assert!(uri_permitida("HTTP://example.com"));
        assert!(uri_permitida("mailto:a@b.c"));
        assert!(uri_permitida("file:///tmp/x"));
        assert!(!uri_permitida("javascript:alert(1)"));
        assert!(!uri_permitida("data:text/html,x"));
        assert!(!uri_permitida("sem-esquema"));
    }
}
