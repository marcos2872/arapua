//! Desenho do terminal, mouse e seleção: o que liga a grade à PTY e às coordenadas da tela.

use super::*;

impl Root {
    /// Leva o tamanho medido no layout para a PTY e para a tela de cada painel.
    ///
    /// Os dois precisam ter o mesmo tamanho: TUIs (pi, lazydocker, btop) desenham com
    /// posicionamento absoluto e qualquer divergência quebra as molduras.
    pub(super) fn apply_pending_sizes(&mut self) -> bool {
        let inicio = std::time::Instant::now();
        let abriu = self.redimensionar_paineis();
        self.t_resize = inicio.elapsed().as_secs_f32() * 1000.0;
        abriu
    }

    /// Corpo do `apply_pending_sizes`, separado para medir o custo inteiro.
    pub(super) fn redimensionar_paineis(&mut self) -> bool {
        if self.pane_bounds.borrow().is_empty() {
            return false;
        }

        let cell = self.cell;
        let cell_width_px = cell.width.round() as u32;
        let cell_height_px = cell.height.round() as u32;

        let sizes: Vec<(u64, (u16, u16))> = self
            .pane_bounds
            .borrow()
            .iter()
            .map(|(pane, bounds)| {
                (
                    *pane,
                    grid_size(
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                        cell,
                    ),
                )
            })
            .collect();

        // O tamanho mudou? Marca a hora; o reflow só acontece depois que ele assenta.
        let agora = std::time::Instant::now();
        if sizes != self.last_sizes {
            self.last_sizes = sizes.clone();
            self.sizes_changed_at = Some(agora);
        }

        // Divisor ainda em movimento: reflowar a cada passo trava o arrasto (medido: ~26 ms por
        // reflow com TUI cheia). Parou de mover — solto ou não — pode reflowar.
        let movendo = self
            .drag_moved_at
            .is_some_and(|quando| agora.duration_since(quando) < RESIZE_SETTLE);
        if movendo {
            return false;
        }

        // Janela (ou tecla de redimensionar) ainda em movimento: espera parar.
        if self
            .sizes_changed_at
            .is_some_and(|quando| agora.duration_since(quando) < RESIZE_SETTLE)
        {
            return false;
        }

        // Aba visível sem terminal sobe só agora, com o tamanho medido e assentado: nascer antes
        // da primeira medição usava 80×24 e fazia o `zmx` refluir a sessão a cada abertura.
        let selecionadas: Vec<TabId> = self
            .state
            .layout
            .panes()
            .into_iter()
            .filter_map(|pane| pane.selected)
            .collect();
        let mut mudou = false;
        for tab in selecionadas {
            if !self.terminals.contains_key(&tab.get())
                && !self.terminais_falhos.contains(&tab.get())
            {
                let _ = self.terminal_for(tab);
                mudou = true;
            }
        }

        for pane in self.state.layout.panes() {
            let Some((cols, rows)) = sizes
                .iter()
                .find(|(id, _)| *id == pane.id.get())
                .map(|(_, size)| *size)
            else {
                continue;
            };

            for tab in &pane.tabs {
                if let Some(terminal) = self.terminals.get_mut(&tab.id.get()) {
                    // Tamanho igual não faz nada (nem ioctl na PTY, nem SIGWINCH no shell).
                    if terminal.resize(cols, rows, cell_width_px, cell_height_px) {
                        crate::log_debug!(
                            "pty {}x{} (célula {cell_width_px}x{cell_height_px} px)",
                            cols,
                            rows
                        );
                    }
                }
            }
        }

        mudou
    }

    /// Modificadores do GPUI nos do ghostty (para reportar ao app).
    pub(super) fn mouse_mods(modifiers: gpui::Modifiers) -> ghostty_vt::key::Mods {
        let mut mods = ghostty_vt::key::Mods::empty();
        mods.set(ghostty_vt::key::Mods::SHIFT, modifiers.shift);
        mods.set(ghostty_vt::key::Mods::ALT, modifiers.alt);
        mods.set(ghostty_vt::key::Mods::CTRL, modifiers.control);
        mods
    }

    /// Repassa um evento de mouse ao app da aba, quando ele pede mouse (Shift fura: seleção local).
    pub(super) fn forward_mouse(
        &mut self,
        pane: PaneId,
        action: ghostty_vt::mouse::Action,
        button: Option<ghostty_vt::mouse::Button>,
        position: gpui::Point<gpui::Pixels>,
        mods: gpui::Modifiers,
    ) -> bool {
        let Some((linha, coluna)) = self.cell_at(pane, position) else {
            return false;
        };
        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return false;
        };

        let cell = (self.cell.width, self.cell.height);
        let Some(terminal) = self.terminal_for(tab) else {
            return false;
        };
        if !repassar_mouse(mods.shift, terminal.mouse_tracking()) {
            return false;
        }

        terminal.mouse(action, button, coluna, linha, Self::mouse_mods(mods), cell)
    }

    /// Célula (linha, coluna) sob uma posição do mouse, no painel dado.
    pub(super) fn cell_at(
        &self,
        pane: PaneId,
        position: gpui::Point<gpui::Pixels>,
    ) -> Option<(u16, u16)> {
        let bounds = *self.pane_bounds.borrow().get(&pane.get())?;
        let cell = self.cell;
        let x = f32::from(position.x - bounds.origin.x) - theme::TERMINAL_PADDING;
        let y = f32::from(position.y - bounds.origin.y) - theme::TERMINAL_PADDING;
        if x < 0.0 || y < 0.0 {
            return None;
        }
        Some((
            (y / cell.height.max(1.0)).floor() as u16,
            (x / cell.width.max(1.0)).floor() as u16,
        ))
    }

    /// Copia a seleção da aba focada.
    pub(super) fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some(texto) = self.selecao_texto() else {
            return;
        };

        cx.write_to_clipboard(gpui::ClipboardItem::new_string(texto));
    }

    /// Texto da seleção da aba focada. A seleção mora no `Terminal` (presa ao texto), então
    /// rolar ou redimensionar não copia o que está embaixo dela agora.
    pub(super) fn selecao_texto(&mut self) -> Option<String> {
        let tab = self.focused_tab()?;

        self.terminal_for(tab)?.selecao_texto()
    }

    /// Abandona a seleção da aba focada.
    pub(super) fn limpar_selecao(&mut self) {
        if let Some(tab) = self.focused_tab()
            && let Some(terminal) = self.terminal_for(tab)
        {
            terminal.limpar_selecao();
        }
    }

    pub(super) fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };

        // `paste` respeita o *bracketed paste* que o app pediu (sem isso, colar um trecho com
        // quebras de linha executa os comandos no shell).
        terminal.paste(&text);
        terminal.scroll_to_bottom();
        cx.notify();
    }

    /// Texto colado pronto para um campo de uma linha.
    ///
    /// Quebra de linha no meio viraria comando truncado e o `\t` quebraria o JSON do script: os dois
    /// viram espaço.
    #[must_use]
    pub(super) fn normalizar_colagem(texto: &str) -> Option<String> {
        let texto = texto.replace(['\n', '\r', '\t'], " ");
        let texto = texto.trim().to_owned();
        (!texto.is_empty()).then_some(texto)
    }

    /// Texto da área de transferência, quando é uma colagem (Ctrl+V) e o campo aceita.
    ///
    /// Os campos de texto do app são `String` + teclado: sem isto, `Ctrl+V` não faz nada e o nome
    /// do comando (que costuma vir copiado de outro lugar) teria de ser digitado à mão.
    pub(super) fn colagem(keystroke: &gpui::Keystroke, cx: &mut Context<Self>) -> Option<String> {
        let colando = keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && keystroke.key.eq_ignore_ascii_case("v");
        if !colando {
            return None;
        }

        let texto = cx.read_from_clipboard().and_then(|item| item.text())?;
        Self::normalizar_colagem(&texto)
    }

    /// Se o clique/arrasto deixou uma seleção de mais de uma célula.
    pub(super) fn has_selection(&mut self) -> bool {
        self.focused_tab()
            .and_then(|tab| self.terminal_for(tab))
            .is_some_and(terminal::Terminal::tem_selecao)
    }

    pub(super) fn pane_content(&mut self, pane: &Pane, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();

        let pane_id = pane.id;
        let focus = cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
            this.dispatch(Event::FocusPane(pane_id), cx);

            let botao = botao_de(event.button);
            if this.forward_mouse(
                pane_id,
                ghostty_vt::mouse::Action::Press,
                botao,
                event.position,
                event.modifiers,
            ) {
                this.limpar_selecao();
                return;
            }

            // Clique inicia uma nova seleção (arrastar amplia em on_mouse_move).
            if let (Some((linha, coluna)), Some(tab)) = (
                this.cell_at(pane_id, event.position),
                this.state.layout.pane(pane_id).and_then(|p| p.selected),
            ) && let Some(terminal) = this.terminal_for(tab)
            {
                // Ctrl+clique num hyperlink OSC 8 abre no navegador/gerenciador do sistema.
                if event.modifiers.control
                    && let Some(uri) = terminal.hyperlink_at(linha, coluna)
                {
                    super::busca::abrir_uri(&uri);
                    return;
                }
                terminal.selecionar_de(linha, coluna);
                cx.notify();
            }
        });
        let drag = cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
            if let Some(botao) = event.pressed_button.and_then(botao_de)
                && this.forward_mouse(
                    pane_id,
                    ghostty_vt::mouse::Action::Motion,
                    Some(botao),
                    event.position,
                    event.modifiers,
                )
            {
                return;
            }

            if event.pressed_button != Some(gpui::MouseButton::Left) {
                return;
            }
            // Sem seleção em andamento `selecionar_ate` não faz nada: não há arrasto a estender.
            if let (Some((linha, coluna)), Some(tab)) = (
                this.cell_at(pane_id, event.position),
                this.state.layout.pane(pane_id).and_then(|p| p.selected),
            ) && let Some(terminal) = this.terminal_for(tab)
            {
                terminal.selecionar_ate(linha, coluna);
                cx.notify();
            }
        });

        let fonte_terminal = self.settings.terminal_font_family().to_owned();
        let (content, mouse_do_app) = match pane.selected {
            Some(tab) if self.terminais_falhos.contains(&tab.get()) => (
                pane_message(&palette, "não foi possível abrir o terminal").into_any_element(),
                false,
            ),
            Some(tab) if self.terminals.contains_key(&tab.get()) => {
                let cell = self.cell;
                let font_size = self.font_size;
                let focused = self.state.focused == Some(pane.id);
                let blink_on = self.blink_on;
                let images = self.images.clone();
                let desenhos = self.desenhos.clone();
                let tab_id = tab.get();

                match self.terminal_for(tab) {
                    Some(terminal) => (
                        terminal_view(
                            &palette,
                            terminal.grid(),
                            font_size,
                            cell,
                            focused,
                            blink_on,
                            images,
                            desenhos,
                            tab_id,
                            &fonte_terminal,
                        )
                        .into_any_element(),
                        terminal.mouse_tracking(),
                    ),
                    None => (
                        pane_message(&palette, "não foi possível abrir o terminal")
                            .into_any_element(),
                        false,
                    ),
                }
            }
            // Ainda sem terminal: o primeiro quadro só mede o painel. A PTY sobe depois que o
            // tamanho assenta (`redimensionar_paineis`), sem o fallback 80×24 no `zmx`.
            Some(_) => (
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .bg(rgb(palette.terminal_bg))
                    .into_any_element(),
                false,
            ),
            None => (
                pane_message(&palette, "painel vazio").into_any_element(),
                false,
            ),
        };

        let bounds_map = self.pane_bounds.clone();
        let measured = pane_id.get();
        let mut pane = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .bg(rgb(palette.terminal_bg));
        // O app da aba pediu mouse (`?1000h`…)? Então o que está na grade é UI dele: ponteiro de
        // seta, e seleção de texto vira Shift. Sem mouse, a interação da grade é selecionar.
        if !mouse_do_app {
            pane = pane.cursor_text();
        }
        // Botão direito: menu de contexto no ponteiro (`02` §3.4). Shift fura, como fura o
        // arrasto e a roda — quem precisa do clique direito no app da aba tem essa válvula.
        let contexto = cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
            this.dispatch(Event::FocusPane(pane_id), cx);

            if event.modifiers.shift {
                let mods = gpui::Modifiers {
                    shift: false,
                    ..event.modifiers
                };
                if this.forward_mouse(
                    pane_id,
                    ghostty_vt::mouse::Action::Press,
                    Some(ghostty_vt::mouse::Button::Right),
                    event.position,
                    mods,
                ) {
                    return;
                }
            }

            this.abrir_menu_do_terminal(pane_id, event.position, window, cx);
        });

        pane.on_mouse_down(gpui::MouseButton::Left, focus)
            .on_mouse_down(gpui::MouseButton::Right, contexto)
            .on_mouse_move(drag)
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseUpEvent, _, cx| {
                    if this.forward_mouse(
                        pane_id,
                        ghostty_vt::mouse::Action::Release,
                        Some(ghostty_vt::mouse::Button::Left),
                        event.position,
                        event.modifiers,
                    ) {
                        cx.notify();
                    }
                }),
            )
            .child(content)
            .on_scroll_wheel(
                cx.listener(move |this, event: &gpui::ScrollWheelEvent, _, cx| {
                    let delta = match event.delta {
                        gpui::ScrollDelta::Pixels(pixels) => {
                            (f32::from(pixels.y) / this.cell.height.max(1.0)).round() as isize
                        }
                        gpui::ScrollDelta::Lines(lines) => lines.y as isize,
                    };

                    if delta == 0 {
                        return;
                    }

                    // Roda para cima mostra o passado: viewport desce? Não — sobe (delta negativo).
                    let Some(tab) = this
                        .state
                        .layout
                        .pane(pane_id)
                        .and_then(|pane| pane.selected)
                    else {
                        return;
                    };

                    let celula = this.cell;
                    let alvo = this.cell_at(pane_id, event.position);
                    let mods = Self::mouse_mods(event.modifiers);
                    let Some(terminal) = this.terminal_for(tab) else {
                        return;
                    };

                    // TUI com mouse ligado (btop, lazygit, pi) espera a roda como evento; sem
                    // mouse ligado — ou com Shift —, a roda percorre o histórico.
                    if repassar_mouse(event.modifiers.shift, terminal.mouse_tracking()) {
                        let Some((linha, coluna)) = alvo else {
                            return;
                        };
                        let botao = if delta > 0 {
                            Some(ghostty_vt::mouse::Button::Four)
                        } else {
                            Some(ghostty_vt::mouse::Button::Five)
                        };

                        for _ in 0..delta.abs().min(MAX_WHEEL_STEPS) {
                            terminal.mouse(
                                ghostty_vt::mouse::Action::Press,
                                botao,
                                coluna,
                                linha,
                                mods,
                                (celula.width, celula.height),
                            );
                        }
                    } else {
                        terminal.scroll(-delta * 3);
                    }

                    cx.notify();
                }),
            )
            .on_children_prepainted(move |bounds, _, _| {
                // O conteúdo do painel é o último filho pintado: a área dele é a grade.
                if let Some(bounds) = bounds.last() {
                    bounds_map.borrow_mut().insert(measured, *bounds);
                }
            })
            .into_any_element()
    }
}
