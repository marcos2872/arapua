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
        self.salvar_settings();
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
        for repository in &self.state.repositories {
            for worktree in &repository.worktrees {
                let detalhe = worktree.branch.as_ref().map_or_else(
                    || repository.name.clone(),
                    |branch| format!("{} · {branch}", repository.name),
                );
                itens.push(item(
                    format!("worktree-{}", worktree.id.get()),
                    format!("ir para {}", worktree.name),
                    Some(detalhe),
                    None,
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
            "novo worktree…",
            None,
            None,
            Categoria::Worktree,
            tem_git,
            "nenhum repositório git",
            Acao::NovoWorktree,
        ));
        itens.push(item(
            "arquivar-worktree",
            "arquivar worktree",
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, |worktree| {
                Acao::Evento(Event::SetArchived {
                    worktree,
                    archived: true,
                })
            }),
        ));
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
                Shortcut::GrowHeight,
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

    /// Índices dos itens visíveis para a consulta, na ordem de exibição.
    pub(super) fn paleta_visiveis(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
    ) -> Vec<usize> {
        let itens = self.itens_da_paleta();
        core_state::paleta::ordenar(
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
        .collect()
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

        let visiveis = self.paleta_visiveis(&consulta, categoria);
        let Some(indice) = visiveis.get(indice_visivel).copied() else {
            return;
        };
        let itens = self.itens_da_paleta();
        let Some(escolhido) = itens.get(indice).cloned() else {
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
            Acao::AbrirNoGerenciador => self.abrir_no_gerenciador(cx),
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
