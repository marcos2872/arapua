//! Sessão e laço: leitura das PTYs, presença de agente, hibernação, caminhos e terminal por aba.

use super::*;

impl Root {
    /// Atualiza a média do tempo de quadro (mostrada na barra de status e na aba `dev`).
    ///
    /// O app só desenha quando algo muda, então pausas longas (idle) não entram na média: elas
    /// não dizem nada sobre o custo de um quadro.
    pub(super) fn measure_frame(&mut self) {
        let agora = std::time::Instant::now();
        // Os tempos por etapa são lidos e zerados a cada quadro, inclusive nos rápidos.
        let prepaint =
            crate::ui::terminal_view::medida::tirar(&crate::ui::terminal_view::medida::PREPAINT_NS);
        let paint =
            crate::ui::terminal_view::medida::tirar(&crate::ui::terminal_view::medida::PAINT_NS);

        let Some(anterior) = self.last_frame.replace(agora) else {
            return;
        };

        let ms = agora.duration_since(anterior).as_secs_f32() * 1000.0;

        // Só quadro de uso conta: sem atividade recente o intervalo é espera, não desenho.
        let em_uso = self
            .last_activity
            .is_some_and(|quando| agora.duration_since(quando) < ACTIVITY_WINDOW);
        if !em_uso || ms > 100.0 {
            return;
        }
        self.frame_ms = if self.frame_ms == 0.0 {
            ms
        } else {
            self.frame_ms.mul_add(0.85, ms * 0.15)
        };

        // Acima de 16,7 ms já se perdeu o 60 Hz: fica no registro com a quebra por etapa, que é
        // o que aponta o gargalo. Uma linha por segundo no máximo, senão vira ruído.
        const LIMITE_MS: f32 = 16.7;
        let pode_registrar = self
            .last_slow_log
            .is_none_or(|ultimo| agora.duration_since(ultimo) >= Duration::from_millis(1000));

        // Medição sem screenshot: `ARAPUA_PROFILE` manda um `MEDIDA` por quadro no stderr, com a
        // quebra por etapa (intervalo, árvore, prepaint, texto, pump, resize — todos em ms). O
        // valor é o **mínimo** de ms para o quadro ser impresso: `0` imprime todos (é o que o
        // `tools/desempenho/quadro.sh` usa); sem número, o padrão é 5 (só o que passou do quadro).
        if let Some(valor) = std::env::var_os("ARAPUA_PROFILE") {
            let minimo = valor
                .to_str()
                .and_then(|texto| texto.parse::<f32>().ok())
                .unwrap_or(5.0);
            if ms > minimo {
                eprintln!(
                    "MEDIDA {ms:.2} {:.2} {prepaint:.2} {paint:.2} {:.2} {:.2}",
                    self.t_render, self.t_pump, self.t_resize
                );
            }
        }

        if ms > LIMITE_MS && pode_registrar {
            self.last_slow_log = Some(agora);
            crate::log_debug!(
                "quadro lento: {ms:.1} ms · árvore {:.1} · prepaint {prepaint:.1} · texto {paint:.1} · pump {:.1} · resize {:.1} ({} painel(is))",
                self.t_render,
                self.t_pump,
                self.t_resize,
                self.state.layout.panes().len()
            );
        }
    }

    /// Linhas do registro que o filtro atual deixa passar.
    pub(super) fn logs_snapshot(&self) -> Vec<log::Entry> {
        log::entries(self.log_filter)
    }

    /// Quadros por segundo derivados do tempo de quadro médio.
    pub(super) fn fps(&self) -> f32 {
        if self.frame_ms <= 0.0 {
            0.0
        } else {
            1000.0 / self.frame_ms
        }
    }

    /// Paleta em uso: escolha do usuário, com `sistema` seguindo a aparência da janela.
    pub(super) fn palette(&self) -> &'static Palette {
        match (self.settings.theme, self.appearance) {
            (ThemePref::Dark, _) => &Palette::DARK,
            (ThemePref::Light, _) => &Palette::LIGHT,
            (ThemePref::System, WindowAppearance::Light | WindowAppearance::VibrantLight) => {
                &Palette::LIGHT
            }
            (ThemePref::System, _) => &Palette::DARK,
        }
    }

    /// Grava as preferências fora da thread de UI; erro vira aviso na barra de status (nunca panic).
    pub(super) fn save_settings(&mut self) {
        if !self.config_gravavel {
            let erros = self.gravador.envio_erro();
            erros
                .send("a configuração atual está ilegível; nada foi gravado por cima".to_owned())
                .ok();
            crate::log_warn!("configuração ilegível: gravação bloqueada");
            return;
        }

        let settings = self.settings.clone();
        let erros = self.gravador.envio_erro();
        self.gravador.enviar(move || match settings.save() {
            Ok(()) => crate::log_info!("configuração salva"),
            Err(error) => {
                crate::log_error!("falha ao salvar a configuração: {error}");
                erros
                    .send(format!("não deu para salvar a configuração: {error}"))
                    .ok();
            }
        });
    }

    /// Troca a fase da pisca do cursor e pede um quadro quando ela vira.
    pub(super) fn refresh_blink(&mut self, cx: &mut Context<Self>) {
        let blink_on = (self.blink_start.elapsed().as_millis() / u128::from(BLINK_INTERVAL_MS))
            .is_multiple_of(2);

        if blink_on != self.blink_on {
            self.blink_on = blink_on;
            // Cursor do terminal pisca só no workspace; campo de texto aberto (modal, paleta,
            // Ajustes) pisca no `Root`.
            if !self.terminals.is_empty() {
                self.avisar_workspace(cx);
            }
            if self.campo_de_texto_aberto() {
                cx.notify();
            }
        }
    }

    /// Há um campo de texto com foco (o cursor dele pisca junto do terminal).
    pub(super) fn campo_de_texto_aberto(&self) -> bool {
        self.editing_manager
            || self.editing_font
            || self.agenda_editando
            || matches!(
                self.overlay,
                Some(Overlay::Paleta { .. })
                    | Some(Overlay::NovoScript { .. })
                    | Some(Overlay::GerenciarScripts { form: Some(_), .. })
                    | Some(Overlay::Settings {
                        editing_path: true,
                        ..
                    })
            )
            || matches!(self.overlay, Some(Overlay::Revisao))
                && self
                    .revisao
                    .as_ref()
                    .is_some_and(|sessao| sessao.editando_commit)
            || matches!(
                self.overlay,
                Some(Overlay::Broadcast {
                    etapa: EtapaBroadcast::Editar,
                    ..
                })
            )
    }

    /// Atualiza o rótulo de ocioso da barra de status (sem redesenhar à toa).
    pub(super) fn refresh_idle(&mut self, cx: &mut Context<Self>) {
        if !self.settings.show_fps {
            return;
        }

        let ocioso = !self
            .last_activity
            .is_some_and(|quando| quando.elapsed() < ACTIVITY_WINDOW);
        if ocioso != self.idle {
            self.idle = ocioso;
            cx.notify();
        }
    }

    /// Redesenha a aba `dev` quando o registro ganha linha (e rola até o fim).
    pub(super) fn refresh_logs(&mut self, cx: &mut Context<Self>) {
        let versao = log::version();
        if versao == self.log_version {
            return;
        }
        self.log_version = versao;

        if matches!(
            self.overlay,
            Some(Overlay::Settings {
                section: Section::Dev,
                ..
            })
        ) {
            // Acompanha o fim da lista: é o `tail -f` que se espera de um registro.
            self.log_scroll
                .scroll_to_item(0, gpui::ScrollStrategy::Bottom);
            cx.notify();
        }
    }

    /// Consome a saída das PTYs; devolve `true` se alguma tela mudou.
    /// Leva para o clipboard do sistema o que os apps escreveram via OSC 52.
    pub(super) fn publish_clipboard(&mut self, cx: &mut Context<Self>) {
        let textos: Vec<String> = self
            .terminals
            .values_mut()
            .filter_map(|terminal| terminal.take_clipboard())
            .collect();
        for texto in textos {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(texto));
        }
    }

    pub(super) fn pump_terminals(&mut self, cx: &mut Context<Self>) -> bool {
        let inicio = std::time::Instant::now();
        let mut eventos = Vec::new();
        let mut mudaram = Vec::new();
        for (tab, terminal) in &mut self.terminals {
            if terminal.pump() {
                mudaram.push(*tab);
            }
            eventos.extend(
                terminal
                    .take_eventos()
                    .into_iter()
                    .map(|evento| (*tab, evento)),
            );
        }
        self.t_pump = inicio.elapsed().as_secs_f32() * 1000.0;

        // Todas as abas são drenadas (a oculta precisa do estado dela), mas só a saída de uma aba
        // à vista redesenha: aba oculta compilando repintava a janela 125 vezes por segundo sem
        // nada mudar na tela.
        let visivel = !mudaram.is_empty()
            && self
                .state
                .layout
                .panes()
                .iter()
                .filter_map(|pane| pane.selected)
                .any(|selecionada| mudaram.contains(&selecionada.get()));

        // Saída de PTY é uso: é o que faz TUI (btop, pi) animar.
        if visivel {
            self.last_activity = Some(std::time::Instant::now());
        }

        for (tab, evento) in eventos {
            self.sinal(TabId::from_raw(tab), evento, cx);
        }

        visivel
    }

    /// Traduz o que o scanner viu num `Event` — o mesmo caminho para aba viva e aba dormente.
    pub(super) fn sinal(&mut self, tab: TabId, evento: sessions::Evento, cx: &mut Context<Self>) {
        let agora = Instant::now();

        match evento {
            sessions::Evento::Titulo(titulo) => {
                self.dispatch(Event::SetTabTitle { tab, title: titulo }, cx);
            }
            sessions::Evento::Diretorio(caminho) => {
                self.dispatch(Event::DiretorioDaAba { tab, caminho }, cx);
            }
            sessions::Evento::Sino => {
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::Notificar {
                        tab,
                        titulo: "terminal apitou".to_owned(),
                        corpo: String::new(),
                        fonte: Fonte::Sino,
                        silenciar,
                        agora,
                    },
                    cx,
                );
            }
            sessions::Evento::Notificacao(texto) => {
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::Osc9 {
                        tab,
                        texto,
                        silenciar,
                        agora,
                    },
                    cx,
                );
            }
            sessions::Evento::Presenca(corpo) => {
                let Some(sinal) = agente::interpretar_3008(&corpo) else {
                    return;
                };

                match sinal {
                    Sinal::Notificacao {
                        agente,
                        titulo,
                        corpo,
                    } => {
                        if !self.settings.rich_agent_notifications {
                            return;
                        }
                        let silenciar = self.silenciar(tab);
                        self.dispatch(
                            Event::NotificacaoRica {
                                tab,
                                agente,
                                titulo,
                                corpo,
                                silenciar,
                                agora,
                            },
                            cx,
                        );
                    }
                    Sinal::Presenca {
                        agente,
                        evento,
                        pid,
                        fim,
                        retomar,
                    } => {
                        let silenciar = self.silenciar(tab);
                        self.dispatch(
                            Event::PresencaDeAgente {
                                tab,
                                agente,
                                evento,
                                pid,
                                fim,
                                retomar,
                                silenciar,
                                agora,
                            },
                            cx,
                        );
                    }
                }
            }
            sessions::Evento::Status(corpo) => {
                let Some(status) = agente::interpretar_7501(&corpo) else {
                    return;
                };
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::StatusDePrograma {
                        tab,
                        status,
                        silenciar,
                    },
                    cx,
                );
            }
            sessions::Evento::FimDeComando(_) => {
                self.dispatch(Event::AvisoDeComando { tab }, cx);
            }
        }
    }

    /// A notificação desta superfície deve ficar calada? (FR-033)
    pub(super) fn silenciar(&self, tab: TabId) -> bool {
        if !self.settings.in_app_notifications {
            return true;
        }

        self.settings.mute_notifications_for_active_surface && self.superficie_ativa(tab)
    }

    /// A superfície está focada, visível e o app está na frente (sem camada modal por cima).
    ///
    /// O foco da janela conta: com o app atrás de outro programa ninguém está olhando a aba, e
    /// silenciar ali era perder a notificação justo do caso "terminou enquanto eu lia outra coisa".
    pub(super) fn superficie_ativa(&self, tab: TabId) -> bool {
        self.janela_ativa && self.overlay.is_none() && self.focused_tab() == Some(tab)
    }

    /// Libera as notificações seguradas que terminaram de esperar o notify rico.
    pub(super) fn liberar_notificacoes(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self
            .state
            .notificacoes
            .proximo_vencimento()
            .is_some_and(|vence| vence <= agora)
        {
            // A superfície pode ter entrado na tela durante a espera: o que venceu para ela não
            // vira notificação (FR-033).
            let silenciada = self.focused_tab().filter(|tab| self.silenciar(*tab));
            self.dispatch(Event::LiberarPendentes { agora, silenciada }, cx);
        }
    }

    /// Sweep de liveness: no boot numa thread (FR-030), depois a cada [`LIVENESS_TICK`].
    pub(super) fn varrer_agentes(&mut self, cx: &mut Context<Self>) {
        // O que a thread devolveu entra aqui, no laço de 8 ms.
        if let Some(varredura) = &self.varredura {
            match varredura.try_recv() {
                Ok((vivos, perguntados)) => {
                    self.varredura = None;
                    self.dispatch(Event::AgentesVivos { vivos, perguntados }, cx);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.varredura = None,
            }
            return;
        }

        let agora = Instant::now();
        let primeira = self.ultima_varredura.is_none();
        if !primeira
            && self
                .ultima_varredura
                .is_some_and(|quando| agora.duration_since(quando) < LIVENESS_TICK)
        {
            return;
        }
        let pids = self.pids_de_agentes();
        // Sem pid não há o que verificar: a rodada não é consumida, tenta de novo no próximo quadro
        // (senão um badge restaurado ficaria 30 s na tela depois do boot).
        if pids.is_empty() || self.varredura.is_some() {
            return;
        }
        self.ultima_varredura = Some(agora);

        // O `stat` de `/proc` sai da thread de UI em qualquer rodada (boot e periódica); o
        // resultado entra pelo tick de 8 ms.
        let (envio, recepcao) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // A resposta volta com a pergunta: agente que reportou um pid novo durante a
            // leitura não pode ser dado como morto (`agente::varrer`).
            let vivos = vivos_entre(&pids);
            envio.send((vivos, pids)).ok();
        });
        self.varredura = Some(recepcao);
    }

    /// Todos os pids de agente conhecidos (ativos e guardados).
    pub(super) fn pids_de_agentes(&self) -> Vec<u32> {
        let mut pids: Vec<u32> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.panes().into_iter().flat_map(|pane| pane.tabs.iter()))
            .flat_map(|tab| tab.agents.iter())
            .flat_map(|agente| agente.pids.iter().copied())
            .collect();
        pids.sort_unstable();
        pids.dedup();
        pids
    }

    /// Três agentes e duas não lidas de mentira (screenshot sem agente real).
    pub(super) fn semear_demo_de_agentes(&mut self, cx: &mut Context<Self>) {
        let Some(worktree) = self.state.selected_worktree else {
            return;
        };
        let Some(pane) = self.state.layout.panes().first().map(|pane| pane.id) else {
            return;
        };

        // Sem aba na tela não há onde pendurar o badge: abre uma.
        if self
            .state
            .layout
            .pane(pane)
            .and_then(|pane| pane.selected)
            .is_none()
        {
            self.dispatch(Event::NewTab(pane), cx);
        }

        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return;
        };
        let _ = worktree;

        let agora = Instant::now();
        // Trabalhando (azul), aguardando (amarelo) e concluído (verde); o erro só nasce de sinal
        // real e já tem teste de cor.
        for (id, estado) in [
            ("claude-code", Presenca::Trabalhando),
            ("codex", Presenca::Aguardando),
            ("pi", Presenca::Concluido),
        ] {
            self.dispatch(
                Event::PresencaDeAgente {
                    tab,
                    agente: id.to_owned(),
                    evento: match estado {
                        Presenca::Trabalhando => agente::EventoPresenca::Busy,
                        Presenca::Aguardando => agente::EventoPresenca::AwaitingInput,
                        Presenca::Concluido => agente::EventoPresenca::Done,
                        _ => agente::EventoPresenca::Error,
                    },
                    pid: None,
                    fim: false,
                    retomar: None,
                    silenciar: false,
                    agora,
                },
                cx,
            );
        }

        for (agente, corpo) in [
            ("pi", "arrumei o teste do parser"),
            ("claude-code", "3 testes quebrados"),
        ] {
            self.dispatch(
                Event::NotificacaoRica {
                    tab,
                    agente: agente.to_owned(),
                    titulo: String::new(),
                    corpo: corpo.to_owned(),
                    silenciar: false,
                    agora,
                },
                cx,
            );
        }

        self.notificacoes_popover = Some(worktree);
    }

    /// Atualiza o contexto da barra de título com a worktree selecionada.
    pub(super) fn refresh_context(&mut self) {
        let Some(selected) = self.state.selected_worktree else {
            self.context = None;
            return;
        };

        let Some((repo, worktree)) = self.state.worktree_location(selected) else {
            self.context = None;
            return;
        };

        let branch = if repo.kind == RepoKind::Folder {
            "pasta".to_owned()
        } else {
            worktree.detail()
        };

        self.context = Some(WorktreeContext::new(&worktree.name, &branch));
    }

    /// Diretório de trabalho do terminal: o da worktree dona da aba (ou o padrão).
    pub(super) fn worktree_directory(&self, tab: TabId) -> Option<std::path::PathBuf> {
        let Some(worktree) = self.worktree_da_aba(tab) else {
            return self.settings.default_path.clone();
        };
        let (_, worktree) = self.state.worktree_location(worktree)?;
        Some(worktree.path.clone())
    }

    /// A aba, em qualquer layout (a que está na tela ou a de outra worktree).
    pub(super) fn aba(&self, tab: TabId) -> Option<&Tab> {
        std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(core_state::Layout::panes)
            .flat_map(|pane| &pane.tabs)
            .find(|aba| aba.id == tab)
    }

    /// Diretório em que a aba deve reabrir: o último `OSC 7` quando ele ainda existe, senão o da
    /// worktree.
    pub(super) fn diretorio_da_aba(&self, tab: TabId) -> Option<std::path::PathBuf> {
        let da_aba = self
            .aba(tab)
            .and_then(|aba| aba.cwd.as_deref())
            .map(std::path::PathBuf::from)
            .filter(|caminho| caminho.is_dir());

        da_aba.or_else(|| self.worktree_directory(tab))
    }

    /// Argv que retoma o agente desta aba, quando ele foi reportado e a retomada está ligada.
    ///
    /// O comando vem do `state.json`, então é validado de novo aqui (`core_state::agente`: binário
    /// do próprio agente, allowlist, sem metacaractere): um arquivo editado à mão não escolhe o que
    /// roda no boot. Ele vira argv — nenhum shell interpreta nada.
    pub(super) fn retomada_da_aba(&self, tab: TabId) -> Option<Vec<std::ffi::OsString>> {
        if !self.settings.resume_sessions {
            return None;
        }
        let retomada = self.aba(tab)?.retomada.as_ref()?;
        let argv = agente::retomada_argv(&retomada.agente, &retomada.comando);

        if argv.is_none() {
            crate::log_warn!(
                "retomada descartada para a aba {}: comando inválido",
                tab.get()
            );
        }

        argv.map(|argv| argv.into_iter().map(std::ffi::OsString::from).collect())
    }

    /// Terminal da aba, criando na primeira vez — no diretório da worktree selecionada.
    ///
    /// `None` quando a PTY não sobe: a falha vai para a barra de status em vez de derrubar o app.
    pub(super) fn terminal_for(&mut self, tab: TabId) -> Option<&mut terminal::Terminal> {
        if self.terminais_falhos.contains(&tab.get()) {
            return None;
        }
        if !self.terminals.contains_key(&tab.get()) {
            // Acordar: o leitor passivo só sai depois de o novo cliente entrar; o `zmx` aceita
            // mais de um cliente e o que o agente escrever na troca não se perde.
            let watcher = self.watchers.remove(&tab.get());
            if watcher.is_some() {
                crate::log_info!(
                    "aba {} insistiu em ser desenhada: reatando sessão",
                    tab.get()
                );
            }
            self.tabs_vistas.insert(tab.get(), Instant::now());
            // O diretório do shell vale mais que a raiz da worktree: é onde a pessoa estava
            // quando a máquina caiu (`OSC 7`). Só quando ele ainda existe.
            let cwd = self.diretorio_da_aba(tab);
            let prefixo = self.sessao_para(tab);
            let com_zmx = !prefixo.is_empty();
            let ambiente = self.ambiente_da_aba(tab);
            let envs: Vec<(&str, &str)> = ambiente
                .iter()
                .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
                .collect();
            // O tamanho real já é conhecido quando o painel foi medido: nascer em 80×24 faria a
            // sessão refluir para 80 colunas no reattach, e quem não repinta ao `SIGWINCH`
            // (TUI que só imprime histórico, como o pi) ficaria com a tela cortada.
            let (cols, rows) = {
                let bounds = self.pane_bounds.borrow();
                tamanho_do_painel(&self.state, &bounds, self.cell, tab).unwrap_or((80, 24))
            };
            // O `zmx` só usa o argv na criação da sessão: se ela está viva, o comando é ignorado
            // e nada roda duas vezes. Sem shell: o agente é o processo da PTY.
            let retomada = self.retomada_da_aba(tab).unwrap_or_default();
            match terminal::Terminal::spawn_with(
                cols,
                rows,
                cwd.as_deref(),
                &prefixo,
                &envs,
                &retomada,
            ) {
                Ok(mut terminal) => {
                    // O emulador reporta estas cores ao OSC 10/11: é o que faz o app escolher o
                    // próprio tema (claro/escuro) em vez de assumir um terminal sem cor.
                    let palette = *self.palette();
                    terminal.set_colors(
                        palette.terminal_fg,
                        palette.terminal_bg,
                        palette == Palette::LIGHT,
                    );
                    terminal.set_palette(self.settings.terminal_theme);
                    crate::log_info!(
                        "terminal aberto em {}{}",
                        cwd.as_ref()
                            .map_or_else(|| "casa".to_owned(), |dir| dir.display().to_string()),
                        if prefixo.is_empty() {
                            String::new()
                        } else {
                            format!(" (sessão {})", sessions::nome(tab.get()))
                        }
                    );
                    self.terminals.insert(tab.get(), terminal);
                    if com_zmx {
                        self.com_zmx.insert(tab.get());
                    } else {
                        self.com_zmx.remove(&tab.get());
                    }
                    drop(watcher);
                }
                Err(error) => {
                    if let Some(watcher) = watcher {
                        self.watchers.insert(tab.get(), watcher);
                    }
                    self.terminais_falhos.insert(tab.get());
                    self.state.last_error = Some(format!("falha ao abrir o terminal: {error}"));
                    return None;
                }
            }
        }

        self.terminals.get_mut(&tab.get())
    }

    /// Hiberna as abas que ficaram ocultas tempo suficiente (FR-005).
    ///
    /// Hibernar = largar o renderizador e manter um leitor passivo: o shell continua no daemon,
    /// e título/sino continuam chegando.
    pub(super) fn hibernate_if_due(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self
            .hibernate_check
            .is_some_and(|ultima| agora.duration_since(ultima) < HIBERNATE_TICK)
        {
            return;
        }
        self.hibernate_check = Some(agora);

        // Toda aba desenhada agora zera o relógio dela.
        for tab in self.tabs_desenhadas() {
            self.tabs_vistas.insert(tab, agora);
        }

        for tab in self.candidatas_a_hibernar(agora) {
            self.hibernar(tab, cx);
        }
    }

    /// Abas do layout ativo que estão na tela (a selecionada de cada painel).
    pub(super) fn tabs_desenhadas(&self) -> Vec<u64> {
        self.state
            .layout
            .panes()
            .iter()
            .filter_map(|pane| pane.selected)
            .map(|tab| tab.get())
            .collect()
    }

    /// Abas com sessão viva, ocultas além do limite, de worktree que não está entre as recentes.
    pub(super) fn candidatas_a_hibernar(&self, agora: Instant) -> Vec<u64> {
        let grupos: Vec<(Option<WorktreeId>, Vec<u64>)> = std::iter::once((
            self.state.selected_worktree,
            self.state.layout.tabs_ids().map(|tab| tab.get()).collect(),
        ))
        .chain(self.state.layouts.iter().map(|(worktree, layout)| {
            (
                Some(*worktree),
                layout.tabs_ids().map(|tab| tab.get()).collect(),
            )
        }))
        .collect();

        candidatas(
            agora,
            hibernate_after(),
            &self.tabs_desenhadas(),
            &terminais_hibernaveis(self.terminals.keys().copied(), &self.com_zmx),
            &self.tabs_vistas,
            &self.worktrees_recentes,
            &grupos,
        )
    }

    /// Leitores passivos das abas que o app restaurou mas não está desenhando.
    ///
    /// É o que faz o título de uma aba oculta mudar: a sessão ficou viva no daemon da execução
    /// anterior e o app só precisa escutá-la (`05` §2.3).
    pub(super) fn abrir_watchers_ocultos(&mut self, vivas: &[String]) {
        let desenhadas = self.tabs_desenhadas();
        let ocultas: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| tab.get())
            .filter(|tab| {
                !desenhadas.contains(tab)
                    && !self.terminals.contains_key(tab)
                    && !self.watchers.contains_key(tab)
            })
            .collect();

        let mut abertos = 0;
        for tab in ocultas {
            if !vivas.contains(&sessions::nome(tab)) {
                continue;
            }

            if let Some(watcher) = sessions::Watcher::abrir(tab) {
                self.watchers.insert(tab, watcher);
                abertos += 1;
            }
        }

        if abertos > 0 {
            crate::log_info!("{abertos} aba(s) oculta(s) acompanhando a sessão");
        }
    }

    /// Larga o renderizador e passa a ler a sessão de fora.
    pub(super) fn hibernar(&mut self, tab: u64, cx: &mut Context<Self>) {
        if !sessions_disponiveis() {
            // Sem daemon, hibernar mataria o shell: a aba fica viva e só não persiste.
            return;
        }

        if !self.terminals.contains_key(&tab) || !self.com_zmx.contains(&tab) {
            return;
        }

        // O leitor passivo entra antes de o renderizador sair: o `zmx` aceita mais de um cliente,
        // então o que o agente escrever durante a troca ainda é visto.
        let watcher = sessions::Watcher::abrir(tab);
        if let Some(terminal) = self.terminals.remove(&tab) {
            drop(terminal);
        }
        match watcher {
            Some(watcher) => {
                crate::log_info!("aba {tab} hibernou (sessão viva, sem renderizador)");
                self.watchers.insert(tab, watcher);
            }
            None => crate::log_warn!("aba {tab} hibernou sem sessão para acompanhar"),
        }

        cx.notify();
    }

    /// Título, sino, presença e notificação das abas hibernadas — o mesmo caminho da aba viva.
    pub(super) fn drain_watchers(&mut self, cx: &mut Context<Self>) -> bool {
        let mut eventos = Vec::new();
        let mut caidos = Vec::new();

        for (tab, watcher) in &self.watchers {
            loop {
                match watcher.eventos().try_recv() {
                    Ok(evento) => eventos.push((*tab, evento)),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    // A thread do leitor terminou (socket morto): a entrada sai do mapa, senão a
                    // aba fica presa num watcher que não lê mais nada.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        caidos.push(*tab);
                        break;
                    }
                }
            }
        }

        for tab in caidos {
            self.watchers.remove(&tab);
        }

        let leu = !eventos.is_empty();
        for (tab, evento) in eventos {
            self.sinal(TabId::from_raw(tab), evento, cx);
        }

        leu
    }

    /// Prefixo de argv que prende a aba numa sessão persistente, quando dá.
    ///
    /// Sem `zmx` (ou com o caminho do socket fora do limite) a aba abre normalmente e só não
    /// persiste — degradação avisada uma vez, não a cada aba (`05` §2.1).
    pub(super) fn sessao_para(&mut self, tab: TabId) -> Vec<std::ffi::OsString> {
        if !sessions_disponiveis() {
            avisar_sem_sessao(self);
            return Vec::new();
        }

        if sessions::socket(tab.get()).is_none() {
            crate::log_warn!(
                "caminho de socket longo demais: a aba {} não persiste",
                tab.get()
            );
            return Vec::new();
        }

        sessions::args_attach(tab.get()).unwrap_or_default()
    }

    /// Derruba o shell das abas que não existem mais (senão ficam vivas para sempre).
    pub(super) fn forget_closed_terminals(&mut self) {
        // Todas as abas de todos os layouts: as de worktree não selecionada continuam vivas (com
        // leitor passivo), então não podem ser confundidas com aba fechada.
        let live: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| tab.get())
            .collect();

        let fechadas: Vec<u64> = self
            .terminals
            .keys()
            .chain(self.watchers.keys())
            .filter(|id| !live.contains(id))
            .copied()
            .collect();

        if fechadas.is_empty() {
            return;
        }

        self.atlas_sujo = true;
        self.terminals.retain(|id, _| live.contains(id));
        self.terminais_falhos.retain(|id| live.contains(id));
        // Watcher de aba fechada para de ler antes de qualquer kill (`05` §2.3, item 8).
        self.watchers.retain(|id, _| live.contains(id));

        // Mapa de aba fechada não serve para nada: sem esta poda, `tabs_vistas` (relógio da
        // hibernação) e os mapas de script cresciam com toda aba já fechada da sessão.
        self.tabs_vistas.retain(|id, _| live.contains(id));
        self.com_zmx.retain(|id| live.contains(id));
        self.scripts_por_aba.retain(|id, _| live.contains(id));
        self.scripts_encerrados.retain(|id| live.contains(id));
        let panes: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(core_state::Layout::panes)
            .map(|pane| pane.id.get())
            .collect();
        self.pane_bounds
            .borrow_mut()
            .retain(|pane, _| panes.contains(pane));

        for id in fechadas {
            crate::log_info!("terminal de aba fechada encerrado");
            // A sessão no daemon sobreviveria à aba: fechar a aba a encerra junto. Fora da thread
            // de UI porque `zmx kill` é processo externo (teto de 5 s) e isto roda a cada evento.
            if sessions_disponiveis() {
                std::thread::spawn(move || {
                    if let Err(erro) = sessions::matar(id) {
                        crate::log_warn!("sessão da aba {id} não pôde ser encerrada: {erro}");
                    }
                });
            }
        }
    }

    /// Move o divisor do split do painel focado.
    ///
    /// O eixo vem do próprio split (foi dividido ao lado → largura; abaixo → altura), então o
    /// mesmo par de teclas serve para os dois casos — é o que a pessoa espera ao dividir.
    pub(super) fn resize_focused(&mut self, delta: f32, axis: Axis, cx: &mut Context<Self>) {
        let Some(pane) = self.focused_pane() else {
            return;
        };

        match self.state.layout.split_of_pane(pane) {
            Some((_, split_axis)) if split_axis == axis => {
                self.dispatch(Event::AdjustSplit { pane, delta }, cx);
            }
            _ => {}
        }
    }

    /// Zoom da fonte do terminal (Ctrl+= / Ctrl+-), gravado na configuração.
    pub(super) fn zoom(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.settings.set_font_size(self.font_size + delta);
        self.font_size = self.settings.font_size;
        self.save_settings();
        cx.notify();
    }
}
