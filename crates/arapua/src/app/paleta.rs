//! Command palette: catálogo, filtro, execução e teclado.

use super::*;

impl Root {
    /// Abre a palette (com categoria fixa ou não).
    pub(super) fn abrir_paleta(
        &mut self,
        categoria: Option<core_state::paleta::Categoria>,
        cx: &mut Context<Self>,
    ) {
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Paleta {
            consulta: String::new(),
            selecao: 0,
            categoria,
        });
        cx.notify();
    }

    /// Abre o inspetor pedido; o mesmo atalho com ele aberto fecha.
    pub(super) fn alternar_inspetor(&mut self, painel: Painel, cx: &mut Context<Self>) {
        self.inspector = (self.inspector != Some(painel)).then_some(painel);
        self.settings.inspector = match self.inspector {
            None => InspectorPref::Nenhum,
            Some(Painel::Notificacoes) => InspectorPref::Notificacoes,
            Some(Painel::Git) => InspectorPref::Git,
        };
        if self.inspector == Some(Painel::Git) {
            self.resumo_due = Some(Instant::now());
        }
        self.save_settings();
        cx.notify();
    }

    /// Catálogo da palette com o contexto da tela já resolvido (item sem contexto fica
    /// desabilitado, nunca oculto — FR-040).
    pub(super) fn itens_da_paleta(&self) -> Vec<ItemDaPaleta> {
        use core_state::paleta::Categoria;

        let mut itens: Vec<ItemDaPaleta> = Vec::new();
        let trabalho = self.state.selected_worktree.is_some();
        let pane = self.state.focused;
        let paineis = self.state.layout.panes().len();
        let nao_lidas = self.state.notificacoes.nao_lidas(None);
        let atalho = |shortcut| Some(self.chord_label(shortcut));

        // Worktrees: um item por linha da sidebar.
        let numeradas = self.worktrees_visiveis();
        for repository in &self.state.repositories {
            for worktree in &repository.worktrees {
                let detalhe = worktree.branch.as_ref().map_or_else(
                    || repository.name.clone(),
                    |branch| format!("{} · {branch}", repository.name),
                );
                let numero = numeradas
                    .iter()
                    .position(|id| *id == worktree.id)
                    .filter(|indice| *indice < Shortcut::WORKTREE_SHORTCUTS.len())
                    .map(|indice| self.chord_label(Shortcut::WORKTREE_SHORTCUTS[indice]));
                itens.push(item(
                    format!("worktree-{}", worktree.id.get()),
                    format!("ir para {}", worktree.name),
                    Some(detalhe),
                    numero,
                    Categoria::Worktree,
                    self.state.selected_worktree != Some(worktree.id),
                    "já está na tela",
                    Acao::Evento(Event::SelectWorktree(worktree.id)),
                ));
            }
        }

        let tem_git = self
            .state
            .repositories
            .iter()
            .any(|repo| repo.kind == RepoKind::Git);
        let selecionada = self.state.selected_worktree;

        itens.push(item(
            "atualizar-worktrees",
            "atualizar worktrees",
            None,
            None,
            Categoria::Worktree,
            !self.state.repositories.is_empty(),
            "nenhum repositório aberto",
            Acao::Evento(Event::ReloadWorktrees),
        ));
        itens.push(item(
            "novo-worktree",
            "nova worktree…",
            None,
            None,
            Categoria::Worktree,
            tem_git,
            "nenhum repositório git",
            Acao::NovoWorktree,
        ));
        let linha_selecionada = selecionada.and_then(|id| self.state.worktree_location(id));
        let fixada = linha_selecionada.is_some_and(|(_, linha)| linha.pinned);
        let arquivada = linha_selecionada.is_some_and(|(_, linha)| linha.archived);
        let repo_selecionado = linha_selecionada.map(|(repo, _)| (repo.id, repo.name.clone()));
        itens.push(item(
            "fixar-worktree",
            if fixada {
                "desafixar worktree"
            } else {
                "fixar worktree"
            },
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, Acao::FixarWorktree),
        ));
        itens.push(item(
            "arquivar-worktree",
            if arquivada {
                "desarquivar worktree"
            } else {
                "arquivar worktree"
            },
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, |worktree| {
                Acao::ArquivarWorktree(worktree, !arquivada)
            }),
        ));
        itens.push(item(
            "copiar-caminho-worktree",
            "copiar caminho da worktree",
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, Acao::CopiarCaminhoWorktree),
        ));
        if let Some((repo, nome)) = &repo_selecionado {
            itens.push(item(
                "remover-repositorio",
                "remover repositório…",
                Some(nome.clone()),
                None,
                Categoria::Worktree,
                true,
                "",
                Acao::RemoverRepositorio(*repo),
            ));
        }
        itens.push(item(
            "apagar-worktree",
            "apagar worktree…",
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, Acao::ApagarWorktree),
        ));
        itens.push(item(
            "abrir-no-gerenciador",
            "abrir pasta no gerenciador",
            Some(
                self.settings
                    .file_manager
                    .clone()
                    .unwrap_or_else(|| "padrão do sistema".to_owned()),
            ),
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            if selecionada.is_some() {
                Acao::AbrirNoGerenciador
            } else {
                Acao::Nada
            },
        ));
        // Abas e painéis.
        itens.push(item(
            "nova-aba",
            "nova aba",
            None,
            atalho(Shortcut::NewTab),
            Categoria::Aba,
            pane.is_some(),
            "nenhum painel",
            pane.map_or(Acao::Nada, |pane| Acao::Evento(Event::NewTab(pane))),
        ));
        let aba_ativa = pane
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected);
        itens.push(item(
            "fechar-aba",
            "fechar aba",
            None,
            atalho(Shortcut::CloseTab),
            Categoria::Aba,
            aba_ativa.is_some(),
            "nenhuma aba",
            aba_ativa.map_or(Acao::Nada, |aba| Acao::Evento(Event::CloseTab(aba))),
        ));
        for (id, titulo, eixo, shortcut) in [
            (
                "dividir-direita",
                "dividir à direita",
                Axis::Horizontal,
                Shortcut::SplitRight,
            ),
            (
                "dividir-abaixo",
                "dividir abaixo",
                Axis::Vertical,
                Shortcut::SplitDown,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                pane.is_some(),
                "nenhum painel",
                pane.map_or(Acao::Nada, |pane| {
                    Acao::Evento(Event::SplitPane(pane, eixo))
                }),
            ));
        }
        for (id, titulo, direcao, shortcut) in [
            (
                "proximo-painel",
                "próximo painel",
                Direction::Next,
                Shortcut::NextPane,
            ),
            (
                "painel-anterior",
                "painel anterior",
                Direction::Previous,
                Shortcut::PreviousPane,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                paineis > 1,
                "um painel só",
                Acao::Evento(Event::CycleFocus(direcao)),
            ));
        }
        for (id, titulo, delta, shortcut) in [
            ("alargar", "alargar painel", 0.05_f32, Shortcut::GrowWidth),
            (
                "estreitar",
                "estreitar painel",
                -0.05_f32,
                Shortcut::ShrinkWidth,
            ),
            (
                "aumentar-altura",
                "aumentar altura",
                0.05_f32,
                Shortcut::GrowHeight,
            ),
            (
                "diminuir-altura",
                "diminuir altura",
                -0.05_f32,
                Shortcut::ShrinkHeight,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                paineis > 1,
                "um painel só",
                pane.map_or(Acao::Nada, |pane| {
                    Acao::Evento(Event::AdjustSplit { pane, delta })
                }),
            ));
        }
        itens.push(item(
            "mostrar-sidebar",
            if self.sidebar_visible {
                "ocultar sidebar"
            } else {
                "mostrar sidebar"
            },
            None,
            atalho(Shortcut::ToggleSidebar),
            Categoria::Painel,
            true,
            "",
            Acao::Sidebar,
        ));
        itens.push(item(
            "maximizar-painel",
            if self.pane_zoom.is_some() {
                "restaurar painel"
            } else {
                "maximizar painel"
            },
            None,
            atalho(Shortcut::TogglePaneZoom),
            Categoria::Painel,
            pane.is_some(),
            "nenhum painel",
            if pane.is_some() {
                Acao::ZoomPainel
            } else {
                Acao::Nada
            },
        ));
        itens.push(item(
            "modo-foco",
            if self.focus_mode {
                "sair do modo foco"
            } else {
                "modo foco"
            },
            None,
            atalho(Shortcut::ToggleFocusMode),
            Categoria::Painel,
            true,
            "",
            Acao::ModoFoco,
        ));

        // Notificações e inspetores.
        itens.push(item(
            "ir-para-nao-lida",
            "ir para a não lida",
            None,
            atalho(Shortcut::JumpToLatestUnread),
            Categoria::Notificacao,
            nao_lidas > 0,
            "nenhuma não lida",
            Acao::Evento(Event::IrParaNaoLida),
        ));
        itens.push(item(
            "marcar-notificacoes-lidas",
            "marcar notificações como lidas",
            None,
            None,
            Categoria::Notificacao,
            nao_lidas > 0,
            "nenhuma não lida",
            Acao::Evento(Event::MarcarNotificacoesLidas { worktree: None }),
        ));
        for (id, titulo, painel, shortcut) in [
            (
                "inspetor-notificacoes",
                "inspetor de notificações",
                Painel::Notificacoes,
                Shortcut::InspectorNotifications,
            ),
            (
                "inspetor-git",
                "inspetor de git",
                Painel::Git,
                Shortcut::InspectorGit,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Notificacao,
                true,
                "",
                Acao::Inspetor(painel),
            ));
        }

        // Scripts da worktree ativa.
        for efetivo in &self.state.scripts {
            let script = &efetivo.script;
            itens.push(item(
                format!("script-{}", script.id),
                rotulo_rodar(&script.nome),
                None,
                None,
                Categoria::Script,
                trabalho,
                "nenhuma worktree",
                Acao::RodarScript(script.id.clone()),
            ));
            let vivo = self.aba_do_script(&script.id);
            itens.push(item(
                format!("script-parar-{}", script.id),
                format!("parar {}", script.nome),
                None,
                None,
                Categoria::Script,
                vivo.is_some(),
                "não está rodando",
                vivo.map_or(Acao::Nada, Acao::PararScript),
            ));
        }
        itens.push(item(
            "adicionar-comando",
            "adicionar comando…",
            None,
            None,
            Categoria::Script,
            trabalho,
            "nenhuma worktree selecionada",
            Acao::AdicionarScript,
        ));
        itens.push(item(
            "gerenciar-scripts",
            "gerenciar scripts…",
            None,
            None,
            Categoria::Script,
            trabalho,
            "nenhuma worktree selecionada",
            Acao::GerenciarScripts,
        ));

        // Atenção, revisão, checkpoints, broadcast e presets de agente (Fase 9).
        let atencao_total = core_state::atencao::itens(&self.state).len();
        itens.push(item(
            "atencao",
            "atenção: quem espera você",
            Some(match atencao_total {
                0 => "nada esperando".to_owned(),
                1 => "1 esperando".to_owned(),
                total => format!("{total} esperando"),
            }),
            atalho(Shortcut::Attention),
            Categoria::Notificacao,
            true,
            "",
            Acao::Atencao,
        ));
        let git_worktree = selecionada
            .and_then(|id| self.state.worktree_location(id))
            .is_some_and(|(repo, _)| repo.kind == RepoKind::Git);
        itens.push(item(
            "revisao",
            "revisão da worktree",
            None,
            atalho(Shortcut::Review),
            Categoria::Worktree,
            git_worktree,
            "nenhuma worktree git selecionada",
            Acao::Revisao,
        ));
        itens.push(item(
            "checkpoints",
            "checkpoints da worktree",
            None,
            None,
            Categoria::Worktree,
            git_worktree,
            "nenhuma worktree git selecionada",
            Acao::Checkpoints,
        ));
        let alvos_ativos = self.alvos_broadcast(false).len();
        let alvos_todos = self.alvos_broadcast(true).len();
        itens.push(item(
            "broadcast-worktree",
            "broadcast para agentes da worktree…",
            Some(format!("{alvos_ativos} alvo(s)")),
            None,
            Categoria::Notificacao,
            alvos_ativos > 0,
            "nenhum agente vivo na worktree",
            Acao::Broadcast(false),
        ));
        itens.push(item(
            "broadcast-todos",
            "broadcast para todos os agentes…",
            Some(format!("{alvos_todos} alvo(s)")),
            None,
            Categoria::Notificacao,
            alvos_todos > 0,
            "nenhum agente vivo na janela",
            Acao::Broadcast(true),
        ));
        let presets = presets_de_agente();
        if presets.is_empty() {
            itens.push(item(
                "abrir-agente",
                "abrir agente",
                None,
                None,
                Categoria::Agente,
                false,
                "nenhum agente encontrado no PATH",
                Acao::Nada,
            ));
        } else {
            let escolhido = self.preset_de_agente_escolhido();
            for agente in presets {
                itens.push(item(
                    format!("agente-{agente}"),
                    format!("abrir agente: {agente}"),
                    (escolhido == Some(agente)).then(|| "padrão".to_owned()),
                    None,
                    Categoria::Agente,
                    pane.is_some(),
                    "nenhum painel",
                    Acao::AbrirAgente(agente),
                ));
            }
        }

        // Conversas dos agentes do projeto selecionado (retomada sob demanda).
        if let Some(raiz) = self.raiz_do_repo_selecionado() {
            let mut conversas: Vec<persistence::Conversa> = self
                .conversas
                .iter()
                .filter(|conversa| conversa.cwd.starts_with(&raiz))
                .cloned()
                .collect();
            conversas.sort_by_key(|conversa| std::cmp::Reverse(conversa.quando));
            conversas.truncate(30);
            for conversa in conversas {
                let comando = conversa.comando();
                let valida = !comando.is_empty()
                    && agente::retomada_argv(&conversa.agente, &comando).is_some();
                let worktree_ok = self.worktree_da_conversa(&conversa.cwd).is_some();
                let habilitada = valida && worktree_ok && pane.is_some();
                let motivo = if !valida {
                    "agente sem comando de retomada"
                } else if !worktree_ok {
                    "a worktree desta conversa não está aberta"
                } else {
                    "nenhum painel"
                };
                let relativo = conversa
                    .cwd
                    .strip_prefix(&raiz)
                    .ok()
                    .filter(|rel| !rel.as_os_str().is_empty())
                    .map_or_else(
                        || raiz.display().to_string(),
                        |rel| rel.display().to_string(),
                    );
                let quando = idade_em_texto(conversa.quando);
                itens.push(item(
                    format!("conversa-{}-{}", conversa.agente, conversa.id),
                    format!("retomar: {}", conversa.titulo),
                    Some(format!("{} · {} · {quando}", conversa.agente, relativo)),
                    None,
                    Categoria::Conversa,
                    habilitada,
                    motivo,
                    if habilitada {
                        Acao::AbrirConversa(conversa)
                    } else {
                        Acao::Nada
                    },
                ));
            }
        }
        itens.push(item(
            "atualizar-conversas",
            "atualizar conversas dos agentes",
            None,
            None,
            Categoria::Conversa,
            true,
            "",
            Acao::AtualizarConversas,
        ));

        // Configurações, uma por seção.
        for section in Section::ALL {
            itens.push(item(
                format!("settings-{}", section.label()),
                format!("configurações: {}", section.label()),
                None,
                atalho(Shortcut::OpenSettings),
                Categoria::Configuracao,
                true,
                "",
                Acao::Configuracao(section),
            ));
        }

        itens
    }

    /// Atalho em vigor, formatado para a lista.
    pub(super) fn chord_label(&self, shortcut: Shortcut) -> String {
        keymap::label(&self.settings.shortcuts, shortcut)
    }

    /// Catálogo e ordem da palette reaproveitados enquanto estado, atalhos, recência, consulta e
    /// categoria não mudam (a busca fuzzy e a ordenação só rodam quando algum deles muda).
    fn com_paleta<R>(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
        f: impl FnOnce(&[ItemDaPaleta], &[usize]) -> R,
    ) -> R {
        let estado = core_state::assinatura_ui(&self.state);
        let atalhos = self.settings.shortcuts.assinatura();
        let mut cache = self.paleta_calculada.borrow_mut();
        let velha = match cache.as_ref() {
            Some(c) => {
                c.estado != estado
                    || c.atalhos != atalhos
                    || c.recencia != self.recencia
                    || c.consulta != consulta
                    || c.categoria != categoria
            }
            None => true,
        };
        if velha {
            let itens = self.itens_da_paleta();
            let visiveis = core_state::paleta::ordenar(
                &itens
                    .iter()
                    .map(|item| item.item.clone())
                    .collect::<Vec<_>>(),
                consulta,
                &self.recencia,
            )
            .into_iter()
            .filter(|indice| {
                categoria.is_none_or(|categoria| itens[*indice].item.categoria == categoria)
            })
            .collect();
            *cache = Some(PaletaCalculada {
                estado,
                atalhos,
                recencia: self.recencia.clone(),
                consulta: consulta.to_owned(),
                categoria,
                itens,
                visiveis,
            });
        }
        let calculada = cache.as_ref().expect("cache preenchido acima");
        f(&calculada.itens, &calculada.visiveis)
    }

    /// Índices visíveis e quais estão habilitados (o teclado pula os desabilitados).
    pub(super) fn paleta_visiveis_e_habilitados(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
    ) -> (Vec<usize>, Vec<bool>) {
        self.com_paleta(consulta, categoria, |itens, visiveis| {
            let habilitados = visiveis
                .iter()
                .map(|indice| itens[*indice].item.habilitada)
                .collect();
            (visiveis.to_vec(), habilitados)
        })
    }

    /// Linhas prontas para desenhar (até [`theme::PALETTE_MAX_ITENS`]), com cache.
    pub(super) fn paleta_linhas(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
    ) -> Vec<LinhaDaPaleta> {
        self.com_paleta(consulta, categoria, |itens, visiveis| {
            visiveis
                .iter()
                .take(theme::PALETTE_MAX_ITENS)
                .map(|indice| {
                    let item = &itens[*indice].item;
                    LinhaDaPaleta {
                        titulo: item.titulo.clone(),
                        subtitulo: item.subtitulo.clone(),
                        atalho: item.atalho.clone(),
                        habilitada: item.habilitada,
                    }
                })
                .collect()
        })
    }

    /// Item escolhido pelo índice visível.
    fn paleta_escolhido(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
        indice_visivel: usize,
    ) -> Option<ItemDaPaleta> {
        self.com_paleta(consulta, categoria, |itens, visiveis| {
            visiveis
                .get(indice_visivel)
                .and_then(|indice| itens.get(*indice))
                .cloned()
        })
    }

    /// Executa o item escolhido na palette.
    pub(super) fn executar_paleta(&mut self, indice_visivel: usize, cx: &mut Context<Self>) {
        let Some(Overlay::Paleta {
            consulta,
            categoria,
            ..
        }) = self.overlay.clone()
        else {
            return;
        };

        let Some(escolhido) = self.paleta_escolhido(&consulta, categoria, indice_visivel) else {
            return;
        };
        if !escolhido.item.habilitada {
            return;
        }

        self.overlay = None;
        self.recencia.usar(&escolhido.item.id);
        self.recencia_due = Some(Instant::now() + RECENCIA_SAVE_DELAY);

        match escolhido.acao {
            Acao::Evento(evento) => self.dispatch(evento, cx),
            Acao::Configuracao(section) => {
                self.overlay = Some(Overlay::Settings {
                    section,
                    editing_path: false,
                    capturing: None,
                });
            }
            Acao::Sidebar => self.sidebar_visible = !self.sidebar_visible,
            Acao::ZoomPainel => self.alternar_zoom_painel(cx),
            Acao::ModoFoco => self.alternar_modo_foco(cx),
            Acao::Inspetor(painel) => self.alternar_inspetor(painel, cx),
            Acao::RodarScript(id) => self.rodar_script(&id, cx),
            Acao::PararScript(aba) => self.parar_script(aba, cx),
            Acao::NovoWorktree => {
                if let Some(repo) = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.kind == RepoKind::Git)
                    .map(|repo| repo.id)
                {
                    self.create_worktree(repo, cx);
                }
            }
            Acao::ApagarWorktree(worktree) => self.ask_delete(worktree, cx),
            Acao::FixarWorktree(worktree) => self.dispatch(Event::TogglePin(worktree), cx),
            Acao::ArquivarWorktree(worktree, archived) => {
                self.dispatch(Event::SetArchived { worktree, archived }, cx);
            }
            Acao::CopiarCaminhoWorktree(worktree) => {
                if let Some((_, linha)) = self.state.worktree_location(worktree) {
                    let caminho = linha.path.display().to_string();
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(caminho));
                }
            }
            Acao::RemoverRepositorio(repo) => self.ask_remove_repository(repo, cx),
            Acao::AdicionarScript => self.abrir_novo_script(cx),
            Acao::GerenciarScripts => self.abrir_gerenciador_de_scripts(EscopoDoModal::Repo, cx),
            Acao::AbrirNoGerenciador => self.abrir_no_gerenciador(cx),
            Acao::Atencao => self.abrir_atencao(cx),
            Acao::Revisao => self.abrir_revisao(cx),
            Acao::Checkpoints => self.abrir_checkpoints(cx),
            Acao::Broadcast(todos) => self.abrir_broadcast(todos, cx),
            Acao::AbrirAgente(agente) => self.abrir_agente(agente, cx),
            Acao::AbrirConversa(conversa) => self.abrir_conversa(conversa, cx),
            Acao::AtualizarConversas => self.atualizar_conversas(cx),
            Acao::Nada => {}
        }

        cx.notify();
    }

    /// Aba viva de um script, se ele já estiver rodando.
    pub(super) fn aba_do_script(&self, id: &str) -> Option<u64> {
        self.scripts_por_aba.iter().find_map(|(aba, script)| {
            (script.id == id && !self.scripts_encerrados.contains(aba)).then_some(*aba)
        })
    }
}

fn idade_em_texto(quando: i64) -> String {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(quando, |duracao| duracao.as_secs() as i64);
    let segundos = (agora - quando).max(0);
    if segundos < 60 {
        "agora".to_owned()
    } else if segundos < 3600 {
        format!("há {} min", segundos / 60)
    } else if segundos < 86_400 {
        format!("há {} h", segundos / 3600)
    } else {
        format!("há {} d", segundos / 86_400)
    }
}
