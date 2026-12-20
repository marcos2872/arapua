//! Integrações: scripts, resumo de git, branches, inspetor, contas do GitHub e trabalhos.

use super::*;

impl Root {
    /// Marca as abas de script cujo processo terminou (o menu e a palette deixam de oferecer
    /// "parar"; rodar de novo cria outra aba).
    pub(super) fn refresh_scripts(&mut self, cx: &mut Context<Self>) {
        let encerrados: Vec<(u64, Option<i32>)> = self
            .scripts_por_aba
            .keys()
            .filter(|aba| !self.scripts_encerrados.contains(*aba))
            .filter_map(|aba| {
                self.terminals
                    .get_mut(aba)
                    .and_then(|terminal| terminal.encerrada())
                    .map(|codigo| (*aba, Some(codigo)))
            })
            .collect();

        let mut projetos_com_falha: Vec<PathBuf> = Vec::new();
        for (aba, codigo) in encerrados {
            self.scripts_encerrados.insert(aba);
            if codigo == Some(0) {
                continue;
            }
            if let Some(worktree) = self.worktree_da_aba(TabId::from_raw(aba))
                && let Some((repo, _)) = self.state.worktree_location(worktree)
            {
                projetos_com_falha.push(repo.path.clone());
            }
        }
        projetos_com_falha.sort();
        projetos_com_falha.dedup();
        for projeto in projetos_com_falha {
            self.disparar_agenda_falha(&projeto, cx);
        }
    }

    /// Roda um script: foca a aba existente ou cria uma nova (FR-024).
    pub(super) fn rodar_script(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(aba) = self.aba_do_script(id) {
            self.dispatch(Event::SelectTab(TabId::from_raw(aba)), cx);
            return;
        }

        self.dispatch(Event::RunScript(id.to_owned()), cx);
    }

    /// Mata o processo do script e fecha a aba.
    pub(super) fn parar_script(&mut self, aba: u64, cx: &mut Context<Self>) {
        if let Some(terminal) = self.terminals.get_mut(&aba) {
            terminal.kill();
        }
        self.scripts_por_aba.remove(&aba);
        self.dispatch(Event::CloseTab(TabId::from_raw(aba)), cx);
    }

    /// Seleciona a worktree recém-criada e roda o `setup` do repositório nela (se houver).
    pub(super) fn atender_setup_pendente(&mut self, cx: &mut Context<Self>) {
        let Some((path, prazo)) = self.setup_pendente.clone() else {
            return;
        };

        if Instant::now() > prazo {
            self.setup_pendente = None;
            return;
        }

        let Some(id) = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == path)
            .map(|worktree| worktree.id)
        else {
            return;
        };

        if self.state.selected_worktree != Some(id) {
            self.dispatch(Event::SelectWorktree(id), cx);
            return;
        }

        // A lista de scripts chega depois do `SelectWorktree` (é I/O). Sem scripts, o prazo
        // resolve; com scripts, o `setup` entra na primeira aba da worktree nova.
        if self.state.scripts.is_empty() {
            return;
        }

        self.setup_pendente = None;
        self.dispatch(Event::RunSetup(id), cx);
    }

    /// Depois que a worktree nova aparece, seleciona-a, abre o agente escolhido na primeira aba
    /// e deixa o prompt esperando o processo subir.
    pub(super) fn atender_tarefa_pendente(&mut self, cx: &mut Context<Self>) {
        let Some(tarefa) = self.tarefa_pendente.clone() else {
            return;
        };
        let Some(id) = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == tarefa.path)
            .map(|worktree| worktree.id)
        else {
            return;
        };
        if self.state.selected_worktree != Some(id) {
            self.dispatch(Event::SelectWorktree(id), cx);
            return;
        }
        let Some(pane) = self.focused_pane() else {
            return;
        };
        self.tarefa_pendente = None;
        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.focused_tab() else {
            return;
        };
        self.dispatch(
            Event::SetTabTitle {
                tab,
                title: tarefa.agente.to_owned(),
            },
            cx,
        );
        self.abrir_agente_na_aba(tab, tarefa.agente, tarefa.prompt, cx);
    }

    /// Sobe o agente como processo da PTY (com `zmx`, se disponível) e agenda o prompt.
    pub(super) fn abrir_agente_na_aba(
        &mut self,
        tab: TabId,
        agente: &'static str,
        prompt: String,
        cx: &mut Context<Self>,
    ) {
        let comando = vec![std::ffi::OsString::from(agente)];
        self.abrir_argv_na_aba(tab, comando, prompt, cx);
    }

    /// Sobe um processo já resolvido em argv (agente direto ou retomada de conversa).
    pub(super) fn abrir_argv_na_aba(
        &mut self,
        tab: TabId,
        argv: Vec<std::ffi::OsString>,
        prompt: String,
        cx: &mut Context<Self>,
    ) {
        let cwd = self.worktree_directory(tab);
        self.checkpoint_antes_de(tab);
        let prefixo = self.sessao_para(tab);
        let com_zmx = !prefixo.is_empty();
        let ambiente = self.ambiente_da_aba(tab);
        let envs: Vec<(&str, &str)> = ambiente
            .iter()
            .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
            .collect();
        let (cols, rows) = {
            let bounds = self.pane_bounds.borrow();
            tamanho_do_painel(&self.state, &bounds, self.cell, tab).unwrap_or((80, 24))
        };
        match terminal::Terminal::spawn_with(cols, rows, cwd.as_deref(), &prefixo, &envs, &argv) {
            Ok(mut terminal) => {
                let palette = *self.palette();
                terminal.set_colors(
                    palette.terminal_fg,
                    palette.terminal_bg,
                    palette == Palette::LIGHT,
                );
                terminal.set_palette(self.settings.terminal_theme);
                self.terminals.insert(tab.get(), terminal);
                if com_zmx {
                    self.com_zmx.insert(tab.get());
                }
                if !prompt.is_empty() {
                    self.prompt_pendente = Some(PromptPendente {
                        tab,
                        texto: prompt,
                        quando: Instant::now() + Duration::from_millis(600),
                    });
                }
            }
            Err(erro) => {
                self.state.last_error = Some(format!("agente não abriu: {erro}"));
            }
        }
        cx.notify();
    }

    /// Digita o prompt inicial quando o agente já teve tempo de subir.
    pub(super) fn atender_prompt_pendente(&mut self, cx: &mut Context<Self>) {
        let Some(pendente) = self.prompt_pendente.clone() else {
            return;
        };
        if Instant::now() < pendente.quando {
            return;
        }
        self.prompt_pendente = None;
        if self.aba(pendente.tab).is_some() {
            self.digitar(pendente.tab, &pendente.texto, cx);
        }
    }

    /// Relê o resumo do git do worktree selecionado, numa thread.
    pub(super) fn carregar_resumo(&mut self) {
        self.resumo_due = None;
        let Some(path) = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(_, worktree)| worktree.path.clone())
        else {
            self.resumo = None;
            return;
        };

        if self.resumo_thread.is_some() {
            // A leitura anterior ainda não voltou: pede de novo no próximo tick.
            self.resumo_due = Some(Instant::now() + RESUMO_TICK);
            return;
        }

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            tx.send(resumo_do_disco(&path)).ok();
        });
        self.resumo_thread = Some(rx);
    }

    /// Recolhe o resumo que a thread terminou de ler. `true` quando o estado mudou.
    pub(super) fn receber_resumo(&mut self) -> bool {
        let Some(rx) = &self.resumo_thread else {
            return false;
        };
        match rx.try_recv() {
            Ok(resumo) => {
                self.resumo_thread = None;
                self.resumo_manual = false;
                self.resumo = Some(resumo);
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.resumo_thread = None;
                self.resumo_manual = false;
                true
            }
        }
    }

    /// Relê a branch em checkout de cada worktree e atualiza a linha da sidebar (o chip da barra
    /// de título lê o mesmo campo).
    ///
    /// Existe porque a branch é a do disco: o `git checkout` roda no terminal, sem avisar. `.git/HEAD`
    /// é pequeno e não abre processo, mas ler o de todas as worktrees fora da thread de UI evita
    /// qualquer `fs` no quadro.
    pub(super) fn refresh_branches(&mut self, cx: &mut Context<Self>) {
        // Colhe o resultado da leitura em thread, se houver.
        if let Some(leitura) = &self.branches_leitura {
            match leitura.try_recv() {
                Ok(mudancas) => {
                    self.branches_leitura = None;
                    // Vira `Event` (e não escrita direta) para o `update` continuar sendo o dono do
                    // domínio; o `dispatch` só pede quadro quando algo mudou de fato.
                    for (worktree, branch) in mudancas {
                        self.dispatch(Event::WorktreeBranch { worktree, branch }, cx);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.branches_leitura = None,
            }
            return;
        }

        let agora = Instant::now();
        if self.branches_due.is_some_and(|quando| quando > agora) {
            return;
        }

        let alvos: Vec<(WorktreeId, PathBuf, Option<String>)> = self
            .state
            .repositories
            .iter()
            .filter(|repo| repo.kind == RepoKind::Git)
            .flat_map(|repo| repo.worktrees.iter())
            .map(|worktree| (worktree.id, worktree.path.clone(), worktree.branch.clone()))
            .collect();
        if alvos.is_empty() {
            return;
        }
        self.branches_due = Some(agora + BRANCH_TICK);

        let (envio, leitura) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mudancas: Vec<(WorktreeId, Option<String>)> = alvos
                .into_iter()
                .filter_map(|(worktree, path, branch)| {
                    let atual = git_repo::branch_at(&path)?;
                    (atual != branch).then_some((worktree, atual))
                })
                .collect();
            envio.send(mudancas).ok();
        });
        self.branches_leitura = Some(leitura);
    }

    /// Tick do inspetor: relê o resumo e grava a recência vencida.
    ///
    /// Devolve `true` quando o resumo (ou o carregamento dele) mudou, para o laço pedir um
    /// redesenho: é o que faz o spinner de "atualizando…" sair sozinho quando a thread termina.
    pub(super) fn refresh_inspetor(&mut self) -> bool {
        let agora = Instant::now();
        let recebeu = self.receber_resumo();
        let mut carregou = false;
        if self.resumo_due.is_some_and(|quando| quando <= agora)
            && self.inspector == Some(Painel::Git)
        {
            let antes = self.resumo_thread.is_some();
            self.carregar_resumo();
            carregou = self.resumo_thread.is_some() && !antes;
            self.resumo_due = Some(agora + RESUMO_TICK);
        }

        if self.recencia_due.is_some_and(|quando| quando <= agora) {
            self.recencia_due = None;
            self.run(Command::SaveRecencia);
        }

        recebeu || carregou
    }

    /// Repositório da worktree selecionada.
    pub(super) fn repo_selecionado(&self) -> Option<RepoId> {
        self.state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo.id)
    }

    /// Raiz do repositório da worktree selecionada.
    pub(super) fn raiz_do_repo_selecionado(&self) -> Option<PathBuf> {
        self.state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo.path.clone())
    }

    /// Repositório git em foco: é ele que tem conta do GitHub na barra de título.
    pub(super) fn git_em_foco(&self) -> Option<RepoId> {
        let id = self.repo_selecionado()?;
        self.state
            .repositories
            .iter()
            .find(|repo| repo.id == id && repo.kind == RepoKind::Git)
            .map(|repo| repo.id)
    }

    /// Sessão que a conta escolhida dá ao repositório (token e identidade).
    ///
    /// `None` quando o repositório não escolheu conta — e também quando escolheu uma que o `gh`
    /// não devolveu token (keyring travado, token revogado): aí a aba cai na conta ativa, e o
    /// log diz por quê em vez de trocar a conta em silêncio.
    pub(super) fn sessao_do_repo(&self, raiz: &Path) -> Option<&crate::github::Sessao> {
        let login = self.contas_por_repo.login(raiz)?;
        let sessao = self.sessoes_gh.get(login);

        if sessao.is_none() {
            crate::log_warn!(
                "a conta {login} de {} não tem token do gh: a aba nasce com a conta ativa",
                raiz.display()
            );
        }

        sessao
    }

    /// O que o chip mostra: a conta do projeto ou, sem escolha, a ativa do `gh`.
    pub(super) fn conta_do_chip(&self) -> Option<GithubChip> {
        let raiz = self.raiz_do_repo_selecionado()?;
        self.git_em_foco()?;

        let carregando = self.contas_thread.is_some() || self.escolha_pendente.is_some();
        match self.contas_por_repo.login(&raiz) {
            Some(login) => Some(GithubChip {
                login: login.to_owned().into(),
                escolhida: true,
                // A leitura pendente também não tem token: avisar aí mandaria rodar
                // `gh auth login` para quem já está logado.
                sem_token: self.contas_thread.is_none() && !self.sessoes_gh.contains_key(login),
                carregando,
            }),
            None => self
                .contas_gh
                .iter()
                .find(|conta| conta.ativa)
                .map(|conta| GithubChip {
                    login: conta.login.clone().into(),
                    escolhida: false,
                    sem_token: false,
                    carregando,
                }),
        }
    }

    /// Lê as contas do `gh` e o token delas numa thread: keyring e rede levam ~100 ms.
    ///
    /// `todas = false` traz token só das contas que algum repositório escolheu (o boot não abre
    /// keyring para conta que ninguém usa); `true` traz de todas, que é o que o card precisa listar.
    pub(super) fn carregar_contas_gh(&mut self, todas: bool) {
        if self.contas_thread.is_some() {
            return;
        }

        let desejados = (!todas).then(|| {
            let mut logins: Vec<String> = self.contas_por_repo.contas.values().cloned().collect();
            logins.sort();
            logins.dedup();
            logins
        });

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let leitura = crate::github::contas().map(|contas| {
                let sessoes = contas
                    .iter()
                    .filter(|conta| {
                        conta.ativa
                            || desejados
                                .as_ref()
                                .is_none_or(|logins| logins.contains(&conta.login))
                    })
                    .filter_map(|conta| {
                        Some((
                            conta.login.clone(),
                            crate::github::sessao(&conta.login).ok()?,
                        ))
                    })
                    .collect();
                (contas, sessoes)
            });
            tx.send(leitura).ok();
        });
        self.contas_thread = Some(rx);
    }

    /// Recolhe o que a thread das contas devolveu.
    pub(super) fn receber_contas_gh(&mut self, cx: &mut Context<Self>) {
        let Some(rx) = &self.contas_thread else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((contas, sessoes))) => {
                self.contas_thread = None;
                self.contas_gh = contas;
                self.sessoes_gh = sessoes;
                self.aplicar_escolha_pendente(cx);
                cx.notify();
            }
            // A escolha pendente morre com a leitura: guardada, ela seria aplicada por uma leitura
            // posterior (quem sabe em outro repositório, e fechando o card recém-aberto).
            Ok(Err(erro)) => {
                self.contas_thread = None;
                self.escolha_pendente = None;
                crate::log_warn!("contas do gh indisponíveis: {erro}");
                cx.notify();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.contas_thread = None;
                self.escolha_pendente = None;
                cx.notify();
            }
        }
    }

    /// Abre o card da conta do GitHub, ancorado abaixo do chip (canto direito da barra).
    pub(super) fn abrir_menu_de_contas(&mut self, cx: &mut Context<Self>) {
        if self.git_em_foco().is_none() {
            return;
        }

        // `gh auth login` pode ter acontecido desde o boot, e o card lista todas as contas: relê
        // tudo (com token) em segundo plano.
        self.carregar_contas_gh(true);
        self.overlay = Some(Overlay::ContaDoGitHub {
            left: (self.ui_width - theme::MENU_WIDTH - 8.0).max(8.0),
            top: theme::TITLE_BAR_HEIGHT + 4.0,
        });
        cx.notify();
    }

    /// Fixa (ou solta) a conta do projeto. As abas abertas mantêm a env com que nasceram.
    pub(super) fn on_conta_action(&mut self, action: ContaAction, cx: &mut Context<Self>) {
        match action {
            ContaAction::Escolher(login) => {
                // Sem token na mão, escolher gravaria uma conta que a próxima aba não consegue
                // usar (e ela nasceria com a ativa, em silêncio). A escolha espera a leitura —
                // anotada com o repositório do card, porque a worktree pode trocar até ela voltar.
                if !self.sessoes_gh.contains_key(&login) {
                    self.escolha_pendente =
                        self.raiz_do_repo_selecionado().map(|raiz| (raiz, login));
                    self.carregar_contas_gh(true);
                    cx.notify();
                    return;
                }
                self.fixar_conta(Some(&login));
            }
            ContaAction::UsarAtiva => self.fixar_conta(None),
            ContaAction::Close => {
                self.escolha_pendente = None;
                self.overlay = None;
                cx.notify();
                return;
            }
        }

        self.overlay = None;
        cx.notify();
    }

    /// Grava a conta do repositório em foco em `github.json` (o token nunca vai para o disco).
    pub(super) fn fixar_conta(&mut self, login: Option<&str>) {
        let Some(raiz) = self.raiz_do_repo_selecionado() else {
            return;
        };

        self.fixar_conta_em(&raiz, login);
    }

    /// Grava a conta do repositório dado em `github.json`.
    pub(super) fn fixar_conta_em(&mut self, raiz: &Path, login: Option<&str>) {
        self.contas_por_repo.definir(raiz, login);
        if let Err(erro) = self.contas_por_repo.salvar() {
            crate::log_warn!("github.json não pôde ser gravado: {erro}");
        }
        crate::log_info!(
            "conta do github de {}: {}",
            raiz.display(),
            login.unwrap_or("ativa do gh")
        );
    }

    /// Fecha a escolha que esperava o token: aplica se ele chegou, avisa se o `gh` recusou.
    pub(super) fn aplicar_escolha_pendente(&mut self, cx: &mut Context<Self>) {
        let Some((raiz, login)) = self.escolha_pendente.take() else {
            return;
        };

        if self.sessoes_gh.contains_key(&login) {
            self.fixar_conta_em(&raiz, Some(&login));
            self.overlay = None;
        } else {
            self.state.last_error = Some(format!(
                "o gh não devolveu token para {login} (rode `gh auth login`)"
            ));
        }

        cx.notify();
    }

    /// Há uma remoção de worktree rodando fora da thread de UI?
    pub(super) fn apagando_worktree(&self, id: WorktreeId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::ApagarWorktree { id: Some(alvo), .. } if *alvo == id)
        })
    }

    /// Há uma criação de worktree rodando fora da thread de UI?
    pub(super) fn criando_worktree(&self, repository: RepoId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::CriarWorktree { repository: alvo, .. } if *alvo == repository)
        })
    }

    /// As branches deste repositório estão sendo lidas para abrir o diálogo de worktree nova?
    pub(super) fn preparando_worktree(&self, repository: RepoId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::ListarBranches { repository: alvo, .. } if *alvo == repository)
        })
    }

    /// O diálogo aberto está executando a ação confirmada (não fecha nem redigita).
    pub(super) fn dialogo_em_andamento(&self) -> bool {
        match &self.overlay {
            Some(Overlay::Confirm(Dialog::DeleteWorktree { id, .. })) => {
                self.apagando_worktree(*id)
            }
            Some(Overlay::Confirm(Dialog::NewWorktree { repository, .. })) => {
                self.criando_worktree(*repository)
            }
            _ => false,
        }
    }

    /// Recolhe o que as threads de git terminaram e despacha o resultado na thread de UI.
    pub(super) fn atender_trabalhos(&mut self, cx: &mut Context<Self>) {
        let mut restantes = Vec::new();
        let mut concluidos = Vec::new();

        for trabalho in self.trabalhos.drain(..) {
            match drenar_trabalho(trabalho) {
                Drenagem::Pendente(trabalho) => restantes.push(trabalho),
                Drenagem::Concluido(concluido) => concluidos.push(concluido),
            }
        }

        self.trabalhos = restantes;
        for concluido in concluidos {
            self.concluir_trabalho(concluido, cx);
        }
    }

    pub(super) fn concluir_trabalho(
        &mut self,
        concluido: TrabalhoConcluido,
        cx: &mut Context<Self>,
    ) {
        match concluido {
            TrabalhoConcluido::ApagarWorktree {
                id,
                nome,
                resultado,
            } => match resultado {
                Ok(()) => {
                    self.status_sucesso = Some((
                        format!("worktree {nome} removida"),
                        Instant::now() + Duration::from_secs(4),
                    ));
                    if let Some(Overlay::Confirm(Dialog::DeleteWorktree { id: alvo, .. })) =
                        &self.overlay
                        && Some(*alvo) == id
                    {
                        self.overlay = None;
                    }
                    self.dispatch(Event::ReloadWorktrees, cx);
                }
                Err(mensagem) => {
                    if let Some(Overlay::Confirm(Dialog::DeleteWorktree { id: alvo, erro, .. })) =
                        &mut self.overlay
                        && Some(*alvo) == id
                    {
                        *erro = Some(mensagem.clone());
                    }
                    self.dispatch(Event::WorktreeDeleteFailed(mensagem), cx);
                }
            },
            TrabalhoConcluido::CriarWorktree {
                repository,
                branch,
                path,
                resultado,
            } => match resultado {
                Ok(()) => {
                    self.status_sucesso = Some((
                        format!("worktree {branch} criada"),
                        Instant::now() + Duration::from_secs(4),
                    ));
                    if let Some(Overlay::Confirm(Dialog::NewWorktree {
                        repository: alvo, ..
                    })) = &self.overlay
                        && *alvo == repository
                    {
                        self.overlay = None;
                    }
                    // O `setup` do repositório roda na primeira aba da worktree nova (`03` §4.1);
                    // só agora a worktree existe de fato, então o prazo começa aqui.
                    self.setup_pendente = Some((path, Instant::now() + SETUP_PRAZO));
                    self.dispatch(Event::ReloadWorktrees, cx);
                }
                Err(mensagem) => {
                    if self
                        .tarefa_pendente
                        .as_ref()
                        .is_some_and(|tarefa| tarefa.path == path)
                    {
                        self.tarefa_pendente = None;
                    }
                    if let Some(Overlay::Confirm(Dialog::NewWorktree {
                        repository: alvo,
                        erro,
                        ..
                    })) = &mut self.overlay
                        && *alvo == repository
                    {
                        *erro = Some(mensagem.clone());
                    }
                    self.dispatch(
                        Event::WorktreeCreateFailed {
                            repository,
                            message: mensagem,
                        },
                        cx,
                    );
                }
            },
            TrabalhoConcluido::CarregarWorktrees {
                repository,
                path,
                resultado,
            } => match resultado {
                Ok(entries) => {
                    self.dispatch(
                        Event::WorktreesLoaded {
                            repository,
                            entries,
                        },
                        cx,
                    );
                }
                Err(erro) => {
                    self.dispatch(
                        Event::WorktreesLoadFailed(format!(
                            "não deu para ler as worktrees de {}: {erro}",
                            path.display()
                        )),
                        cx,
                    );
                }
            },
            TrabalhoConcluido::ListarBranches { repository, bases } => {
                if self.dialogo_em_andamento()
                    || !self
                        .state
                        .repositories
                        .iter()
                        .any(|repo| repo.id == repository)
                {
                    return;
                }
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_nanos() as u64);
                self.caret = usize::MAX;
                self.confirm(Dialog::NewWorktree {
                    repository,
                    name: core_state::worktree_name(seed),
                    prompt: String::new(),
                    campo: CampoNovaWorktree::Nome,
                    agentes: presets_de_agente(),
                    agente: 0,
                    bases,
                    base: 0,
                    intocado: true,
                    erro: None,
                });
                cx.notify();
            }
        }
    }

    /// Linhas da seção `scripts` dos Ajustes: **só os globais** (`scripts.json` da config).
    pub(super) fn scripts_globais_da_tela(&self) -> Vec<crate::ui::settings::ScriptRow> {
        let palette = *self.palette();
        persistence::scripts::carregar_globais()
            .map(|lido| lido.scripts)
            .unwrap_or_default()
            .into_iter()
            .map(|script| crate::ui::settings::ScriptRow {
                id: script.id.clone(),
                nome: script.nome.clone(),
                tipo: script.tipo.nome(),
                escopo: core_state::Escopo::Global.nome(),
                cor: cor_do_tipo(script.tipo, &palette),
            })
            .collect()
    }
}
