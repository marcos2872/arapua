//! Ações da UI: atalhos de layout, mouse, restauração/gravação de estado.

use super::*;

macro_rules! salto_de_worktree {
    ($nome:ident, $acao:ty, $numero:literal) => {
        pub(super) fn $nome(&mut self, _: &$acao, _: &mut Window, cx: &mut Context<Self>) {
            self.saltar_worktree($numero, cx);
        }
    };
}

impl Root {
    pub(super) fn on_search(&mut self, _: &Search, _: &mut Window, cx: &mut Context<Self>) {
        self.abrir_busca(cx);
    }

    salto_de_worktree!(on_worktree_1, Worktree1, 1);
    salto_de_worktree!(on_worktree_2, Worktree2, 2);
    salto_de_worktree!(on_worktree_3, Worktree3, 3);
    salto_de_worktree!(on_worktree_4, Worktree4, 4);
    salto_de_worktree!(on_worktree_5, Worktree5, 5);
    salto_de_worktree!(on_worktree_6, Worktree6, 6);
    salto_de_worktree!(on_worktree_7, Worktree7, 7);
    salto_de_worktree!(on_worktree_8, Worktree8, 8);
    salto_de_worktree!(on_worktree_9, Worktree9, 9);

    pub(super) fn on_open_settings(
        &mut self,
        _: &OpenSettings,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_settings(cx);
    }

    pub(super) fn on_copy_selection(
        &mut self,
        _: &CopySelection,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.copy_selection(cx);
    }

    pub(super) fn on_paste_clipboard(
        &mut self,
        _: &PasteClipboard,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.paste_clipboard(cx);
    }

    pub(super) fn on_zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.zoom(1.0, cx);
    }

    pub(super) fn on_toggle_pane_zoom(
        &mut self,
        _: &TogglePaneZoom,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_zoom_painel(cx);
    }

    pub(super) fn on_toggle_focus_mode(
        &mut self,
        _: &ToggleFocusMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_modo_foco(cx);
    }

    pub(super) fn alternar_zoom_painel(&mut self, cx: &mut Context<Self>) {
        if self.pane_zoom.is_some() {
            self.pane_zoom = None;
        } else if let Some(pane) = self.focused_pane() {
            self.pane_zoom = Some(pane);
        }
        cx.notify();
    }

    pub(super) fn alternar_modo_foco(&mut self, cx: &mut Context<Self>) {
        self.focus_mode = !self.focus_mode;
        cx.notify();
    }

    pub(super) fn on_zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.zoom(-1.0, cx);
    }

    pub(super) fn on_grow_width(&mut self, _: &GrowWidth, _: &mut Window, cx: &mut Context<Self>) {
        self.resize_focused(0.05, Axis::Horizontal, cx);
    }

    pub(super) fn on_shrink_width(
        &mut self,
        _: &ShrinkWidth,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.resize_focused(-0.05, Axis::Horizontal, cx);
    }

    pub(super) fn on_grow_height(
        &mut self,
        _: &GrowHeight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.resize_focused(0.05, Axis::Vertical, cx);
    }

    pub(super) fn on_shrink_height(
        &mut self,
        _: &ShrinkHeight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.resize_focused(-0.05, Axis::Vertical, cx);
    }

    /// Arrasta o divisor: converte o movimento do mouse em variação de razão.
    pub(super) fn on_mouse_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_activity = Some(std::time::Instant::now());

        // Arrasto do divisor do inspetor: ele está à direita, então arrastar para a esquerda
        // aumenta a largura.
        if let Some(last) = self.inspector_drag {
            let delta = f32::from(event.position.x - last);
            self.inspector_drag = Some(event.position.x);
            self.inspector_width = (self.inspector_width - delta)
                .clamp(theme::INSPECTOR_MIN_WIDTH, theme::INSPECTOR_MAX_WIDTH);
            cx.notify();
            return;
        }

        // Arrasto do divisor da sidebar.
        if let Some(last) = self.sidebar_drag {
            let delta = f32::from(event.position.x - last);
            self.sidebar_drag = Some(event.position.x);
            self.sidebar_width = (self.sidebar_width + delta)
                .clamp(theme::SIDEBAR_MIN_WIDTH, theme::SIDEBAR_MAX_WIDTH);
            cx.notify();
            return;
        }

        let Some((pane, axis, last)) = self.dragging else {
            return;
        };

        let bounds = window.bounds().size;
        let (delta_px, total) = match axis {
            Axis::Horizontal => (
                f32::from(event.position.x - last.x),
                f32::from(bounds.width),
            ),
            Axis::Vertical => (
                f32::from(event.position.y - last.y),
                f32::from(bounds.height),
            ),
        };

        self.dragging = Some((pane, axis, event.position));
        self.drag_moved_at = Some(std::time::Instant::now());

        if total <= 0.0 {
            return;
        }

        self.dispatch(
            Event::AdjustSplit {
                pane,
                delta: delta_px / total,
            },
            cx,
        );
    }

    pub(super) fn on_mouse_up(
        &mut self,
        _: &gpui::MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dragging.take().is_some() {
            // Soltou o divisor: o tamanho já parou de mudar, então o reflow pode ir agora.
            self.drag_moved_at = None;
            self.sizes_changed_at = Some(std::time::Instant::now() - RESIZE_SETTLE);
            cx.notify();
        }
        if self.sidebar_drag.take().is_some() {
            // Uma gravação por pixel arrastado seria I/O à toa: espera a mão parar.
            self.sidebar_save_due = Some(Instant::now() + SIDEBAR_SAVE_DELAY);
            cx.notify();
        }
        if self.inspector_drag.take().is_some() {
            self.inspector_save_due = Some(Instant::now() + SIDEBAR_SAVE_DELAY);
            cx.notify();
        }
    }

    /// Aplica um evento, executa os comandos de I/O que ele devolve e aplica o resultado.
    pub(super) fn dispatch(&mut self, event: Event, cx: &mut Context<Self>) {
        // Só pede quadro se algo visível mudou: evento absorvido (worktree já selecionada,
        // presença repetida) não redesenha a janela inteira.
        let visivel_antes = core_state::assinatura_ui(&self.state);
        let tab_antes = self.focused_tab();
        let trabalhos_antes = self.trabalhos.len();
        let scripts_antes = self.scripts_por_aba.len();
        let popover_antes = self.notificacoes_popover;
        let demo_antes = self.demo_card;
        let overlay_antes = self.overlay.is_some();
        let recentes_antes = self.worktrees_recentes.clone();

        self.last_activity = Some(std::time::Instant::now());

        if let Event::SelectWorktree(id) = event {
            self.worktrees_recentes.retain(|recente| *recente != id);
            self.worktrees_recentes.insert(0, id);
            self.worktrees_recentes.truncate(WORKTREES_VIVAS);
        }
        if matches!(event, Event::Restore(_)) {
            // Layout restaurado pode trazer pid de processo que já morreu: confere no próximo
            // tick em vez de esperar os 30 s do sweep periódico.
            self.ultima_varredura = None;
        }
        let muda_alvo = matches!(
            event,
            Event::SelectTab(_) | Event::SelectWorktree(_) | Event::CloseTab(_)
        );
        let evento_muda_uso = matches!(
            &event,
            Event::NewTab(_)
                | Event::CloseTab(_)
                | Event::SelectTab(_)
                | Event::SplitPane(..)
                | Event::SelectWorktree(_)
        );
        let retomada_antes = tab_antes
            .and_then(|tab| self.aba(tab))
            .and_then(|aba| aba.retomada.clone());
        let agentes_antes = tab_antes
            .and_then(|tab| self.aba(tab))
            .map(|aba| aba.agents.clone());
        let erro_antes = self.state.last_error.clone();
        let mut pending = update(&mut self.state, event);
        self.avisar_novas_notificacoes();
        self.atualizar_tray(cx);
        if self
            .pane_zoom
            .is_some_and(|pane| self.state.layout.pane(pane).is_none())
        {
            self.pane_zoom = None;
        }
        if muda_alvo && self.busca.is_some() {
            self.busca = None;
            self.limpar_busca_dos_terminais();
        } else if self.busca.is_some() && self.focused_tab() != tab_antes {
            // Troca de painel com a busca aberta: a barra vai junto para o terminal focado e
            // os destaques acompanham — sem deixar o painel anterior marcado.
            self.limpar_busca_dos_terminais();
            if self.focused_tab().is_some() {
                self.aplicar_busca(cx);
            } else {
                self.fechar_busca(cx);
            }
        }

        while let Some(command) = pending.pop() {
            let follow_up = self.run(command);
            self.dispatch_many(follow_up, cx);
        }

        // Todo erro do estado vira linha no registro, sem precisar logar em cada `Err`.
        if let Some(erro) = &self.state.last_error
            && Some(erro) != erro_antes.as_ref()
        {
            crate::log_error!("{erro}");
        }

        self.restore_pending_layouts(cx);
        self.save_routes_if_changed();
        self.forget_closed_terminals();
        self.refresh_context();
        // Worktree que saiu (apagada, repositório removido) leva o popover junto: o cartão não
        // pode ficar apontando para uma linha que não está mais na sidebar.
        if let Some(worktree) = self.notificacoes_popover
            && self.state.worktree_location(worktree).is_none()
        {
            self.notificacoes_popover = None;
        }
        self.abrir_card_de_demo();

        let aba_mudou = self.focused_tab() != tab_antes;
        let retomada_depois = self
            .focused_tab()
            .and_then(|tab| self.aba(tab))
            .and_then(|aba| aba.retomada.clone());
        let agentes_depois = self
            .focused_tab()
            .and_then(|tab| self.aba(tab))
            .map(|aba| aba.agents.clone());
        let agente_mudou = retomada_depois != retomada_antes || agentes_depois != agentes_antes;
        let mut uso_mudou = false;
        if evento_muda_uso || aba_mudou || agente_mudou {
            uso_mudou = self.uso_ativo.take().is_some();
            self.uso_rx = None;
            self.uso_alvo_pendente = None;
            self.uso_due = None;
        }

        let mudou = core_state::assinatura_ui(&self.state) != visivel_antes
            || uso_mudou
            || self.trabalhos.len() != trabalhos_antes
            || self.scripts_por_aba.len() != scripts_antes
            || self.notificacoes_popover != popover_antes
            || self.demo_card != demo_antes
            || self.overlay.is_some() != overlay_antes
            || self.worktrees_recentes != recentes_antes;
        if mudou {
            cx.notify();
        }
    }

    /// Abre o card de opções da demo (`ARAPUA_UI_DEMO_OVERLAY=linha|repo|card-terminal`) quando o
    /// git respondeu: antes disso não existe id de worktree para ancorar o card.
    pub(super) fn abrir_card_de_demo(&mut self) {
        let Some(card) = self.demo_card else {
            return;
        };
        let Some(repo) = self
            .state
            .repositories
            .iter()
            .find(|repo| !repo.worktrees.is_empty())
        else {
            return;
        };

        self.demo_card = None;
        self.overlay = match card {
            "repo" => Some(Overlay::MenuDoRepo {
                repository: repo.id,
                top: 120.0,
            }),
            "card-terminal" => self.focused_pane().map(|pane| Overlay::MenuDoTerminal {
                pane,
                left: self.sidebar_width + 320.0,
                top: 160.0,
                pode_colar: true,
                // A demo mostra o item habilitado; no uso real quem decide é a seleção da aba.
                pode_copiar: true,
            }),
            _ => repo.worktrees.first().map(|worktree| Overlay::MenuDaLinha {
                worktree: worktree.id,
                top: 120.0,
            }),
        };
    }

    /// Aplica os layouts gravados cujas worktrees já apareceram no boot e seleciona a que estava
    /// ativa.
    ///
    /// O id da worktree só existe depois da resposta do git, então a restauração não pode ser
    /// síncrona com `Root::new`.
    pub(super) fn restore_pending_layouts(&mut self, cx: &mut Context<Self>) {
        let Some(mut restauracao) = self.restauracao.take() else {
            return;
        };

        let mut pendentes = BTreeMap::new();
        for (caminho, gravado) in std::mem::take(&mut restauracao.worktrees) {
            match self.worktree_por_caminho(&caminho) {
                Some(worktree) => self.dispatch(
                    Event::Restore(Restauracao {
                        worktree: Some(worktree),
                        layout: gravado.layout,
                        foco: gravado.focused,
                    }),
                    cx,
                ),
                None => {
                    pendentes.insert(caminho, gravado);
                }
            }
        }
        restauracao.worktrees = pendentes;

        // A seleção só é consumida quando a worktree aparece: consumida antes, um repositório que
        // carrega depois do primeiro perderia a worktree que estava na tela.
        if let Some(caminho) = restauracao.selected_worktree.clone()
            && let Some(worktree) = self.worktree_por_caminho(&caminho)
        {
            restauracao.selected_worktree = None;
            self.dispatch(Event::SelectWorktree(worktree), cx);
        }

        if !restauracao.worktrees.is_empty() || restauracao.selected_worktree.is_some() {
            self.restauracao = Some(restauracao);
        }
    }

    /// Fecha a restauração do boot: o que sobrou de pending não vai voltar (a worktree não está no
    /// disco) e as sessões da execução anterior precisam ser reatadas ou encerradas.
    ///
    /// Antes isto morava dentro de [`Root::restore_pending_layouts`], e uma única worktree apagada
    /// por fora deixava a lista de pendentes para sempre: `zmx` cheio de sessões órfãs e nenhum
    /// leitor passivo nas abas ocultas.
    pub(super) fn concluir_restauracao(&mut self) {
        if let Some(restauracao) = self.restauracao.take()
            && !restauracao.worktrees.is_empty()
        {
            crate::log_warn!(
                "{} layout(s) de worktree que não está mais no disco foram descartados",
                restauracao.worktrees.len()
            );
        }

        self.renovar_sessoes();
    }

    /// Reata as sessões da execução anterior e encerra as órfãs, fora da thread de UI.
    ///
    /// `zmx ls`/`kill` são processo externo com teto de 5 s cada: na thread de UI, um daemon
    /// travado segurava o boot com a janela em branco.
    pub(super) fn renovar_sessoes(&mut self) {
        let vivas: Vec<String> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| sessions::nome(tab.get()))
            .collect();

        let (envio, recepcao) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if !sessions::disponivel() {
                return;
            }
            let Ok(nomes) = sessions::nomes() else {
                return;
            };

            for nome in &nomes {
                if !nome.starts_with("app-") || vivas.contains(nome) {
                    continue;
                }

                match sessions::client::matar(nome) {
                    Ok(()) => crate::log_info!("sessão órfã encerrada: {nome}"),
                    Err(erro) => {
                        crate::log_warn!("sessão órfã {nome} não pôde ser encerrada: {erro}");
                    }
                }
            }

            envio.send(nomes).ok();
        });
        self.sessoes_vivas = Some(recepcao);
    }

    /// Abre o leitor passivo das abas ocultas cuja sessão continuou viva no daemon.
    pub(super) fn atender_sessoes_novas(&mut self) {
        let Some(recepcao) = &self.sessoes_vivas else {
            return;
        };

        // Sem `zmx` (ou com o daemon se recusando) a thread sai sem mandar nada: aí o canal
        // desconecta e não há mais o que esperar.
        let nomes = match recepcao.try_recv() {
            Ok(nomes) => nomes,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.sessoes_vivas = None;
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
        };

        self.sessoes_vivas = None;
        self.abrir_watchers_ocultos(&nomes);
    }

    /// Id da worktree pelo caminho do diretório de trabalho.
    pub(super) fn worktree_por_caminho(&self, caminho: &Path) -> Option<WorktreeId> {
        self.state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == caminho)
            .map(|worktree| worktree.id)
    }

    /// `routes.json` acompanha a lista de repositórios abertos.
    pub(super) fn save_routes_if_changed(&mut self) {
        let atuais = caminhos_dos_repositorios(&self.state);
        if atuais == self.routes_saved {
            return;
        }

        self.routes_saved = atuais;
        self.salvar_rotas();
    }

    /// Grava `routes.json`: a lista de repositórios e o conjunto que estava descolapsado (conjunto
    /// dos abertos e não dos colapsados, que cresceria com repositório fechado; ausente = tudo
    /// colapsado, que é o padrão).
    pub(super) fn salvar_rotas(&mut self) {
        let expanded = repositorios_abertos(&self.state);
        self.expanded_saved = expanded.clone();
        let rotas = Rotas {
            local: caminhos_dos_repositorios(&self.state),
            expanded,
        };
        self.gravador.enviar(move || {
            if let Err(erro) = rotas.salvar() {
                crate::log_warn!("repositórios não puderam ser gravados: {erro}");
            }
        });
    }

    /// Marca o layout como sujo e agenda a gravação (debounce com teto).
    pub(super) fn request_save(&mut self) {
        let agora = Instant::now();
        if !self.pending_save {
            self.save_requested_at = Some(agora);
        }

        self.save_due = Some(proxima_gravacao(
            agora,
            self.save_requested_at.unwrap_or(agora),
        ));
        self.pending_save = true;
    }

    /// Grava a largura arrastada da sidebar e o colapso lembrado quando o debounce vence.
    pub(super) fn save_sidebar_if_due(&mut self) {
        let Some(vence) = self.sidebar_save_due else {
            return;
        };

        if Instant::now() < vence {
            return;
        }

        self.sidebar_save_due = None;
        self.save_sidebar_width();
        if repositorios_abertos(&self.state) != self.expanded_saved {
            self.salvar_rotas();
        }
    }

    /// Grava a largura arrastada do inspetor quando o debounce vence.
    pub(super) fn save_inspector_width_if_due(&mut self) {
        let Some(vence) = self.inspector_save_due else {
            return;
        };

        if Instant::now() < vence {
            return;
        }

        self.inspector_save_due = None;
        self.save_inspector_width();
    }

    /// Grava a largura do inspetor se ela mudou desde a última gravação.
    pub(super) fn save_inspector_width(&mut self) {
        if (self.settings.inspector_width - self.inspector_width).abs() < f32::EPSILON {
            return;
        }

        self.settings.set_inspector_width(self.inspector_width);
        self.save_settings();
    }

    /// Grava a largura da sidebar se ela mudou desde a última gravação.
    pub(super) fn save_sidebar_width(&mut self) {
        if self.settings.sidebar_width == self.sidebar_width {
            return;
        }

        self.settings.set_sidebar_width(self.sidebar_width);
        self.save_settings();
    }

    pub(super) fn save_state_if_due(&mut self) {
        if !self.estado_gravavel || !self.pending_save {
            return;
        }

        let agora = Instant::now();
        let vence = self.save_due.unwrap_or(agora);
        let limite = self
            .save_requested_at
            .map(|pedido| pedido + SAVE_MAX_DELAY)
            .unwrap_or(vence);

        if agora < vence && agora < limite {
            return;
        }

        self.pending_save = false;
        self.save_due = None;
        self.save_requested_at = None;

        let estado = self.snapshot_estado();
        self.gravador.enviar(move || match estado.salvar() {
            Ok(()) => crate::log_debug!("estado gravado"),
            Err(erro) => crate::log_warn!("estado não pôde ser gravado: {erro}"),
        });
    }

    /// Leva para a barra de status os erros de gravação que o thread escritor devolveu.
    pub(super) fn drenar_erros_de_gravacao(&mut self, cx: &mut Context<Self>) {
        let erros = self.gravador.drenar_erros();
        if erros.is_empty() {
            return;
        }
        self.state.last_error = erros.last().cloned();
        cx.notify();
    }

    /// O que vai para o `state.json` agora: layouts por worktree, foco e a worktree ativa.
    pub(super) fn snapshot_estado(&self) -> Estado {
        let mut estado = Estado {
            boot_id: boot_do_sistema(),
            ..Estado::default()
        };
        // Layouts gravados de worktrees que ainda não apareceram no boot não podem ser perdidos
        // por uma gravação intermediária: eles entram e o estado atual sobrescreve os que conhece.
        let mut worktrees = self
            .restauracao
            .as_ref()
            .map(|restauracao| restauracao.worktrees.clone())
            .unwrap_or_default();

        match self.state.selected_worktree.and_then(|id| {
            self.state
                .worktree_location(id)
                .map(|(_, worktree)| worktree.path.clone())
        }) {
            Some(caminho) => {
                worktrees.insert(
                    caminho.clone(),
                    Gravado {
                        layout: self.state.layout.clone(),
                        focused: self.state.focused,
                    },
                );
                estado.selected_worktree = Some(caminho);
            }
            None => {
                estado.root = Some(Gravado {
                    layout: self.state.layout.clone(),
                    focused: self.state.focused,
                });
            }
        }

        for (id, layout) in &self.state.layouts {
            if Some(*id) == self.state.selected_worktree {
                continue;
            }
            let Some((_, worktree)) = self.state.worktree_location(*id) else {
                continue;
            };
            worktrees.insert(
                worktree.path.clone(),
                Gravado {
                    layout: layout.clone(),
                    focused: None,
                },
            );
        }

        estado.worktrees = worktrees;

        // Agente de mentira não vira badge fantasma no próximo boot.
        if self.demo_agentes {
            for gravado in estado.worktrees.values_mut() {
                gravado.layout.limpar_agentes();
            }
            if let Some(raiz) = &mut estado.root {
                raiz.layout.limpar_agentes();
            }
        }

        estado
    }
}
