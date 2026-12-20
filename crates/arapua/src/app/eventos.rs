//! Eventos: tradução do evento de domínio em comandos, teclado, atalhos e scripts.

use super::*;

impl Root {
    /// Executa um comando. Hoje é aqui que o I/O mora; quando os clients entrarem, cada `Command`
    /// vira uma chamada a um client injetável.
    pub(super) fn run(&mut self, command: Command) -> Vec<Event> {
        match command {
            Command::CreateWorktree {
                repository,
                root,
                branch,
                path,
                base,
            } => {
                // `git worktree add` dispara hooks e copia/metadata do repo: em worktree grande
                // passa de um quadro com folga, então sai da thread de UI e o diálogo mostra o
                // spinner até o resultado voltar pelo laço de 8 ms.
                let (tx, rx) = std::sync::mpsc::channel();
                let (root_thread, path_thread) = (root, path.clone());
                let (branch_thread, base_thread) = (branch.clone(), base);
                let copiar_locais = self.settings.copy_local_files;
                std::thread::spawn(move || {
                    if let Some(parent) = path_thread.parent() {
                        std::fs::create_dir_all(parent).ok();
                    }
                    let resultado = git_repo::create_worktree(
                        &root_thread,
                        &path_thread,
                        &branch_thread,
                        &base_thread,
                    )
                    .map_err(|error| error.to_string())
                    .map(|()| {
                        if copiar_locais {
                            let padroes = git_repo::padroes_locais(&root_thread);
                            if let Err(erro) = git_repo::copiar_arquivos_locais(
                                &root_thread,
                                &path_thread,
                                &padroes,
                            ) {
                                crate::log_warn!("arquivos locais não copiados: {erro}");
                            }
                        }
                    });
                    tx.send(resultado).ok();
                });
                self.trabalhos.push(Trabalho::CriarWorktree {
                    repository,
                    branch,
                    path,
                    rx,
                });
                Vec::new()
            }
            Command::SaveState => {
                self.request_save();
                Vec::new()
            }
            Command::LoadScripts { repository, raiz } => {
                let do_repo = persistence::scripts::carregar(&raiz);
                let globais = persistence::scripts::carregar_globais();

                if let Some(problema) = do_repo
                    .as_ref()
                    .and_then(|lido| lido.problema.clone())
                    .or_else(|| globais.as_ref().and_then(|lido| lido.problema.clone()))
                {
                    self.state.last_error = Some(format!("scripts: {problema}"));
                }

                let repo = do_repo.map(|lido| lido.scripts).unwrap_or_default();
                let globais = globais.map(|lido| lido.scripts).unwrap_or_default();

                vec![Event::ScriptsLoaded {
                    repository,
                    scripts: core_state::script::efetivos(&repo, &globais),
                }]
            }
            Command::SaveRecencia => {
                let recencia = self.recencia.clone();
                self.gravador.enviar(move || {
                    if let Err(erro) = persistence::recencia::salvar(&recencia) {
                        crate::log_warn!("recência não foi gravada: {erro}");
                    }
                });
                Vec::new()
            }
            Command::RunScript {
                tab,
                script,
                escopo,
            } => {
                if let Err(erro) = self.abrir_script(tab, &script, escopo) {
                    self.state.last_error = Some(format!("script não abriu: {erro}"));
                }
                Vec::new()
            }
            Command::RemoveWorktree { root, path, branch } => {
                // Apagar uma worktree grande (milhares de arquivos) leva segundos: na thread de UI
                // congelava a janela sem feedback. O trabalho roda fora e o diálogo segue aberto
                // com o botão em "Apagando…" até o resultado voltar.
                let id = self.worktree_por_caminho(&path);
                let nome = path
                    .file_name()
                    .and_then(|nome| nome.to_str())
                    .unwrap_or("worktree")
                    .to_owned();
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let resultado = git_repo::remove_worktree(&root, &path, branch.as_deref())
                        .map_err(|error| error.to_string());
                    tx.send(resultado).ok();
                });
                self.trabalhos
                    .push(Trabalho::ApagarWorktree { id, nome, rx });
                Vec::new()
            }
            Command::LoadWorktrees { repository, path } => {
                let kind = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.id == repository)
                    .map(|repo| repo.kind);

                // Pasta comum ganha uma worktree sintética (`01` §2.2) sem tocar no git.
                if kind == Some(RepoKind::Folder) {
                    return vec![Event::WorktreesLoaded {
                        repository,
                        entries: vec![WorktreeEntry {
                            name: core_state::Repository::name_from_path(&path),
                            path,
                            branch: None,
                            is_main: true,
                        }],
                    }];
                }

                // `git worktree list` pode travar em repo grande/FS de rede: roda fora da
                // thread de UI e o resultado volta pelo laço de 8 ms.
                let (tx, rx) = std::sync::mpsc::channel();
                let path_thread = path.clone();
                std::thread::spawn(move || {
                    let resultado = git_repo::worktrees(&path_thread)
                        .map(|lista| {
                            lista
                                .into_iter()
                                .map(|worktree| WorktreeEntry {
                                    name: worktree.name(),
                                    path: worktree.path,
                                    branch: worktree.branch,
                                    is_main: worktree.is_main,
                                })
                                .collect()
                        })
                        .map_err(|error| error.to_string());
                    tx.send(resultado).ok();
                });
                self.trabalhos.push(Trabalho::CarregarWorktrees {
                    repository,
                    path,
                    rx,
                });
                Vec::new()
            }
        }
    }

    /// Sobe a PTY de um script e a registra no mapa de scripts em execução.
    pub(super) fn abrir_script(
        &mut self,
        tab: TabId,
        script: &core_state::Script,
        escopo: core_state::Escopo,
    ) -> Result<(), String> {
        let cwd = self.worktree_directory(tab);
        self.checkpoint_antes_de(tab);
        let mut ambiente = self.ambiente_da_aba(tab);
        ambiente.push(("ARAPUA_SCRIPT_ID".to_owned(), script.id.clone()));
        ambiente.push((
            "ARAPUA_SCRIPT_KIND".to_owned(),
            script.tipo.nome().to_owned(),
        ));
        ambiente.push(("ARAPUA_SCRIPT_SCOPE".to_owned(), escopo.nome().to_owned()));
        ambiente.push(("ARAPUA_SCRIPT_NAME".to_owned(), script.nome.clone()));

        let envs: Vec<(&str, &str)> = ambiente
            .iter()
            .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
            .collect();

        let mut terminal =
            terminal::Terminal::spawn_comando(80, 24, cwd.as_deref(), &script.comando, &envs)
                .map_err(|erro| erro.to_string())?;

        let palette = *self.palette();
        terminal.set_colors(
            palette.terminal_fg,
            palette.terminal_bg,
            palette == Palette::LIGHT,
        );
        terminal.set_palette(self.settings.terminal_theme);
        self.terminals.insert(tab.get(), terminal);
        self.com_zmx.remove(&tab.get());
        self.scripts_por_aba.insert(tab.get(), script.clone());

        Ok(())
    }

    pub(super) fn dispatch_many(&mut self, events: Vec<Event>, cx: &mut Context<Self>) {
        for event in events {
            self.dispatch(event, cx);
        }
    }

    pub(super) fn focused_pane(&self) -> Option<core_state::PaneId> {
        self.state.focused
    }

    /// Teclas digitadas vão para o terminal da aba focada.
    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_activity = Some(std::time::Instant::now());
        if self.overlay.is_some() {
            self.overlay_key(&event.keystroke, cx);
            return;
        }

        // Busca aberta: o teclado edita a consulta e não vai para a PTY.
        if self.busca.is_some() {
            self.busca_key(&event.keystroke, cx);
            return;
        }

        // O popover de notificações é um cartão aberto pela marca da linha: `Esc` fecha como
        // qualquer outro card (ele não é `overlay`, então não passa pelo `overlay_key`).
        if self.notificacoes_popover.is_some() && event.keystroke.key == "escape" {
            self.notificacoes_popover = None;
            cx.notify();
            return;
        }

        let keystroke = &event.keystroke;

        // `Ctrl+F` abre a busca no terminal (o terminal não usa o keymap de `Ctrl+Alt+…`
        // porque buscar é uma ação de terminal como copiar/colar).
        if keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && !keystroke.modifiers.shift
            && keystroke.key.eq_ignore_ascii_case("f")
        {
            self.abrir_busca(cx);
            return;
        }

        // `Ctrl+1…9` salta para a worktree visível na posição (atalho de terminal, como Ctrl+F).
        if keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && !keystroke.modifiers.shift
            && let Some(numero) = keystroke.key.chars().next().and_then(|c| c.to_digit(10))
            && (1..=9).contains(&numero)
        {
            self.saltar_worktree(numero as usize, cx);
            return;
        }

        // Chord que é atalho do app não vaza para o shell: o keymap já despachou a ação.
        if keymap::resolve(keystroke, &self.settings.shortcuts).is_some() {
            return;
        }

        // Copiar/colar do terminal. O backend não reporta Shift, então aceitamos também Ctrl+C
        // quando há seleção (sem seleção, Ctrl+C continua indo para o shell como SIGINT).
        if keystroke.modifiers.control {
            match keystroke.key.as_str() {
                "c" if keystroke.modifiers.shift || self.has_selection() => {
                    self.copy_selection(cx);
                    return;
                }
                "v" if keystroke.modifiers.shift => {
                    self.paste_clipboard(cx);
                    return;
                }
                _ => {}
            }
        }

        let Some(tab) = self.focused_tab() else {
            return;
        };

        let chord = chord_of(&event.keystroke);
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };

        if terminal.key(&chord) {
            // Terminal nativo: digitar sempre traz a viewport para o fim.
            terminal.scroll_to_bottom();
            cx.notify();
        }
    }

    /// Edita um campo de texto de script (os dois modais usam o mesmo teclado e cursor).
    pub(super) fn editar_campo_de_script(
        campo: &mut String,
        caret: &mut usize,
        keystroke: &gpui::Keystroke,
        colado: Option<String>,
        digitado: Option<String>,
    ) -> bool {
        match keystroke.key.as_str() {
            "left" => {
                texto::recuar(campo, caret);
                true
            }
            "right" => {
                texto::avancar(campo, caret);
                true
            }
            "home" => {
                *caret = 0;
                true
            }
            "end" => {
                *caret = usize::MAX;
                true
            }
            "backspace" => {
                texto::apagar(campo, caret);
                true
            }
            _ => {
                let Some(entrada) = colado.or(digitado) else {
                    return false;
                };
                texto::inserir(campo, caret, &entrada);
                true
            }
        }
    }

    /// Trata uma tecla enquanto uma camada modal está aberta.
    /// Teclado do formulário dentro do gerenciador (Esc volta para a lista).
    pub(super) fn gerenciar_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form,
            voltar_as_settings,
        }) = self.overlay.clone()
        else {
            return;
        };
        let Some(mut atual) = form else {
            return;
        };

        let reabrir = |form: Option<FormDoScript>| Overlay::GerenciarScripts {
            escopo,
            itens: itens.clone(),
            form,
            voltar_as_settings,
        };

        match keystroke.key.as_str() {
            "escape" => {
                self.overlay = Some(reabrir(None));
                cx.notify();
            }
            "enter" => self.form_do_gerenciador(
                ScriptDialogAction::Salvar,
                escopo,
                itens,
                Some(atual),
                voltar_as_settings,
                cx,
            ),
            "tab" => {
                atual.campo = match atual.campo {
                    CampoDoScript::Nome => CampoDoScript::Comando,
                    CampoDoScript::Comando => CampoDoScript::Nome,
                };
                self.caret = usize::MAX;
                self.overlay = Some(reabrir(Some(atual)));
                cx.notify();
            }
            _ => {
                let colado = Self::colagem(keystroke, cx);
                let digitado = typed_char(keystroke);
                let campo = match atual.campo {
                    CampoDoScript::Nome => &mut atual.nome,
                    CampoDoScript::Comando => &mut atual.comando,
                };
                if Self::editar_campo_de_script(campo, &mut self.caret, keystroke, colado, digitado)
                {
                    self.overlay = Some(reabrir(Some(atual)));
                    cx.notify();
                }
            }
        }
    }

    /// Teclado do modal de adicionar comando: Tab troca de campo, ↵ salva, Esc fecha, o resto
    /// edita o campo com foco pelo mesmo caminho do gerenciador (cursor e colagem incluídos).
    pub(super) fn script_dialog_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) {
        match keystroke.key.as_str() {
            "escape" => {
                self.overlay = None;
                cx.notify();
            }
            "enter" => self.on_script_dialog_action(ScriptDialogAction::Salvar, cx),
            "tab" => {
                let proximo = match self.overlay.clone() {
                    Some(Overlay::NovoScript {
                        campo: CampoDoScript::Nome,
                        ..
                    }) => CampoDoScript::Comando,
                    _ => CampoDoScript::Nome,
                };
                self.on_script_dialog_action(ScriptDialogAction::Campo(proximo), cx);
            }
            _ => {
                let colado = Self::colagem(keystroke, cx);
                let digitado = typed_char(keystroke);
                if let Some(Overlay::NovoScript {
                    campo,
                    nome,
                    comando,
                    ..
                }) = &mut self.overlay
                {
                    let texto = match campo {
                        CampoDoScript::Nome => nome,
                        CampoDoScript::Comando => comando,
                    };
                    if Self::editar_campo_de_script(
                        texto,
                        &mut self.caret,
                        keystroke,
                        colado,
                        digitado,
                    ) {
                        cx.notify();
                    }
                }
            }
        }
    }

    /// Teclado da palette: ↑/↓ pulam item desabilitado, ↵ executa, Esc fecha, o resto edita a
    /// consulta (`02` §5).
    pub(super) fn paleta_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::Paleta {
            consulta,
            selecao,
            categoria,
        }) = self.overlay.clone()
        else {
            return;
        };

        let (visiveis, habilitados) = self.paleta_visiveis_e_habilitados(&consulta, categoria);
        let habilitado = |indice: usize| habilitados.get(indice).copied().unwrap_or(false);

        match keystroke.key.as_str() {
            "escape" => self.close_overlay(cx),
            "enter" => self.executar_paleta(selecao, cx),
            "up" | "down" | "pageup" | "pagedown" => {
                let passo: i64 = match keystroke.key.as_str() {
                    "up" => -1,
                    "down" => 1,
                    "pageup" => -5,
                    _ => 5,
                };
                let mut alvo = selecao as i64;
                // Avança até um item habilitado, sem dar a volta: o topo/fim é o limite.
                for _ in 0..visiveis.len().max(1) {
                    alvo = (alvo + passo).clamp(0, visiveis.len().saturating_sub(1) as i64);
                    if habilitado(alvo as usize) {
                        break;
                    }
                }
                if let Some(Overlay::Paleta { selecao, .. }) = &mut self.overlay {
                    *selecao = alvo as usize;
                }
                cx.notify();
            }
            "backspace" => {
                if let Some(Overlay::Paleta {
                    consulta, selecao, ..
                }) = &mut self.overlay
                {
                    consulta.pop();
                    *selecao = 0;
                }
                cx.notify();
            }
            _ => {
                if let Some(typed) = typed_char(keystroke) {
                    if let Some(Overlay::Paleta {
                        consulta, selecao, ..
                    }) = &mut self.overlay
                    {
                        consulta.push_str(&typed);
                        *selecao = 0;
                    }
                    cx.notify();
                }
            }
        }
    }

    pub(super) fn overlay_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        // Confirmação rodando: não fecha com Esc, não redigita e não dispara de novo.
        if self.dialogo_em_andamento() {
            return;
        }

        if matches!(self.overlay, Some(Overlay::Paleta { .. })) {
            self.paleta_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::Atencao { .. })) {
            self.atencao_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::Revisao)) {
            self.revisao_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::Checkpoints { .. })) {
            self.checkpoints_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::Broadcast { .. })) {
            self.broadcast_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::NovoScript { .. })) {
            self.script_dialog_key(keystroke, cx);
            return;
        }

        if let Some(Overlay::GerenciarScripts { form, .. }) = &self.overlay {
            let com_form = form.is_some();
            if !com_form {
                if keystroke.key == "escape" {
                    self.close_overlay(cx);
                }
                return;
            }

            self.gerenciar_key(keystroke, cx);
            return;
        }

        if let Some(Overlay::Settings { capturing, .. }) = &self.overlay
            && let Some(shortcut) = *capturing
        {
            self.capture_key(shortcut, keystroke, cx);
            return;
        }

        if self.agenda_editando {
            match keystroke.key.as_str() {
                "escape" => {
                    self.agenda_editando = false;
                    cx.notify();
                }
                "enter" => {
                    self.agenda_editando = false;
                    self.criar_agendamento(cx);
                }
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.agenda_draft, caret),
                        "right" => texto::avancar(&self.agenda_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.agenda_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.agenda_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        if self.editing_font {
            match keystroke.key.as_str() {
                "escape" => {
                    self.editing_font = false;
                    self.font_draft = self.settings.terminal_font.clone().unwrap_or_default();
                    cx.notify();
                }
                "enter" => {
                    self.editing_font = false;
                    self.commit_font();
                    cx.notify();
                }
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.font_draft, caret),
                        "right" => texto::avancar(&self.font_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.font_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.font_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        if self.editing_manager {
            match keystroke.key.as_str() {
                "escape" | "enter" => {
                    self.editing_manager = false;
                    if keystroke.key == "enter" {
                        self.commit_manager();
                    }
                    cx.notify();
                }
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.manager_draft, caret),
                        "right" => texto::avancar(&self.manager_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.manager_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.manager_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        if let Some(Overlay::Settings { editing_path, .. }) = &self.overlay {
            if !*editing_path {
                if keystroke.key == "escape" {
                    self.close_overlay(cx);
                }
                return;
            }

            match keystroke.key.as_str() {
                "escape" => {
                    if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
                        *editing_path = false;
                    }
                    cx.notify();
                }
                "enter" => self.commit_default_path(cx),
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.path_draft, caret),
                        "right" => texto::avancar(&self.path_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.path_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.path_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        if matches!(self.confirm_dialog(), Some(Dialog::NewWorktree { .. })) {
            self.nova_worktree_key(keystroke, cx);
            return;
        }

        match keystroke.key.as_str() {
            "escape" => match self.confirm_dialog() {
                Some(Dialog::DescartarAlteracao { .. }) => {
                    self.overlay = Some(Overlay::Revisao);
                    cx.notify();
                }
                Some(Dialog::RestaurarCheckpoint { .. })
                | Some(Dialog::DescartarCheckpoint { .. }) => {
                    self.overlay = None;
                    self.reabrir_checkpoints(cx);
                }
                _ => self.close_overlay(cx),
            },
            "enter" => match self.confirm_dialog() {
                Some(Dialog::NewWorktree { .. }) => self.confirm_new_worktree(cx),
                Some(Dialog::DeleteWorktree { id, .. }) => self.confirm_delete(id, cx),
                Some(Dialog::RemoveRepository { id, .. }) => self.confirm_remove_repository(id, cx),
                Some(Dialog::DescartarAlteracao { .. }) => self.confirmar_descarte_alteracao(cx),
                Some(Dialog::RestaurarCheckpoint { .. }) => self.confirmar_restaurar_checkpoint(cx),
                Some(Dialog::DescartarCheckpoint { .. }) => self.confirmar_descartar_checkpoint(cx),
                Some(Dialog::AcaoExterna { .. }) => self.confirmar_acao_externa(cx),
                None => {}
            },
            // Seta cima/baixo troca a base da worktree nova (o nome da branch vem do teclado).
            "up" | "down" => {
                let passo = if keystroke.key == "up" { -1 } else { 1 };
                if let Some(Dialog::NewWorktree {
                    bases, base, erro, ..
                }) = self.confirm_dialog_mut()
                    && !bases.is_empty()
                {
                    *base = (*base as i64 + passo).rem_euclid(bases.len() as i64) as usize;
                    *erro = None;
                    cx.notify();
                }
            }
            "left" | "right" | "home" | "end" | "backspace" => {
                let mut caret = self.caret;
                if let Some(Dialog::NewWorktree {
                    name,
                    intocado,
                    erro,
                    ..
                }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(name, &mut caret),
                        "right" => texto::avancar(name, &mut caret),
                        "home" => caret = 0,
                        "end" => caret = usize::MAX,
                        _ => {
                            texto::apagar(name, &mut caret);
                            *intocado = false;
                        }
                    }
                    cx.notify();
                }
                self.caret = caret;
            }
            _ => {
                let colado = Self::colagem(keystroke, cx).map(|texto| texto.replace(' ', "-"));
                let entrada = colado.or_else(|| typed_char(keystroke));
                let mut caret = self.caret;
                if let Some(entrada) = entrada
                    && let Some(Dialog::NewWorktree {
                        name,
                        intocado,
                        erro,
                        ..
                    }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    // A sugestão é um ponto de partida, não texto a emendar: a primeira tecla a
                    // troca inteira (senão `refactor-x` vira `refactor-xquiet-otter`).
                    if *intocado {
                        *intocado = false;
                        name.clear();
                        caret = 0;
                    }
                    texto::inserir(name, &mut caret, &entrada);
                    cx.notify();
                }
                self.caret = caret;
            }
        }
    }

    /// Teclado do diálogo de worktree nova: Tab alterna nome/prompt/agente; setas escolhem base
    /// ou agente conforme o campo; texto edita o campo ativo.
    pub(super) fn nova_worktree_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) {
        if self.dialogo_em_andamento() {
            return;
        }
        match keystroke.key.as_str() {
            "escape" => {
                self.close_dialog(cx);
                return;
            }
            "enter" => {
                self.confirm_new_worktree(cx);
                return;
            }
            "tab" => {
                if let Some(Dialog::NewWorktree { campo, .. }) = self.confirm_dialog_mut() {
                    *campo = match *campo {
                        CampoNovaWorktree::Nome => CampoNovaWorktree::Prompt,
                        CampoNovaWorktree::Prompt => CampoNovaWorktree::Agente,
                        CampoNovaWorktree::Agente => CampoNovaWorktree::Nome,
                    };
                }
                self.caret = usize::MAX;
                cx.notify();
                return;
            }
            _ => {}
        }

        match keystroke.key.as_str() {
            "up" | "down" => {
                let passo = if keystroke.key == "up" { -1 } else { 1 };
                if let Some(Dialog::NewWorktree {
                    campo,
                    bases,
                    base,
                    agentes,
                    agente,
                    erro,
                    ..
                }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    if *campo == CampoNovaWorktree::Agente && !agentes.is_empty() {
                        *agente =
                            (*agente as i64 + passo).rem_euclid(agentes.len() as i64) as usize;
                    } else if !bases.is_empty() {
                        *base = (*base as i64 + passo).rem_euclid(bases.len() as i64) as usize;
                    }
                    cx.notify();
                }
            }
            "left" | "right" | "home" | "end" | "backspace" => {
                let mut caret = self.caret;
                if let Some(Dialog::NewWorktree {
                    name,
                    prompt,
                    campo,
                    intocado,
                    erro,
                    ..
                }) = self.confirm_dialog_mut()
                    && *campo != CampoNovaWorktree::Agente
                {
                    *erro = None;
                    let alvo = match *campo {
                        CampoNovaWorktree::Nome => &mut *name,
                        CampoNovaWorktree::Prompt => &mut *prompt,
                        CampoNovaWorktree::Agente => unreachable!(),
                    };
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(alvo, &mut caret),
                        "right" => texto::avancar(alvo, &mut caret),
                        "home" => caret = 0,
                        "end" => caret = usize::MAX,
                        _ => {
                            texto::apagar(alvo, &mut caret);
                            if *campo == CampoNovaWorktree::Nome {
                                *intocado = false;
                            }
                        }
                    }
                    cx.notify();
                }
                self.caret = caret;
            }
            _ => {
                let Some(Dialog::NewWorktree { campo, .. }) = self.confirm_dialog() else {
                    return;
                };
                let colado = Self::colagem(keystroke, cx).map(|texto| {
                    if campo == CampoNovaWorktree::Nome {
                        texto.replace(' ', "-")
                    } else {
                        texto
                    }
                });
                let entrada = colado.or_else(|| typed_char(keystroke));
                let Some(entrada) = entrada else {
                    return;
                };
                let mut caret = self.caret;
                if let Some(Dialog::NewWorktree {
                    name,
                    prompt,
                    intocado,
                    erro,
                    ..
                }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    match campo {
                        CampoNovaWorktree::Nome => {
                            if *intocado {
                                *intocado = false;
                                name.clear();
                                caret = 0;
                            }
                            texto::inserir(name, &mut caret, &entrada);
                        }
                        CampoNovaWorktree::Prompt => {
                            texto::inserir(prompt, &mut caret, &entrada);
                        }
                        CampoNovaWorktree::Agente => return,
                    }
                    cx.notify();
                }
                self.caret = caret;
            }
        }
    }

    pub(super) fn focused_tab(&self) -> Option<TabId> {
        self.focused_pane()
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected)
    }

    pub(super) fn on_new_tab(&mut self, _: &NewTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::NewTab(pane), cx);
        }
    }

    pub(super) fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self
            .focused_pane()
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected_tab())
            .map(|tab| tab.id)
        {
            self.dispatch(Event::CloseTab(tab), cx);
        }
    }

    pub(super) fn on_split_right(
        &mut self,
        _: &SplitRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Horizontal), cx);
        }
    }

    pub(super) fn on_split_down(&mut self, _: &SplitDown, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Vertical), cx);
        }
    }

    pub(super) fn on_next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleTab(Direction::Next), cx);
    }

    pub(super) fn on_previous_tab(
        &mut self,
        _: &PreviousTab,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(Event::CycleTab(Direction::Previous), cx);
    }

    pub(super) fn on_next_pane(&mut self, _: &NextPane, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleFocus(Direction::Next), cx);
    }

    pub(super) fn on_previous_pane(
        &mut self,
        _: &PreviousPane,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(Event::CycleFocus(Direction::Previous), cx);
    }

    pub(super) fn on_next_worktree(
        &mut self,
        _: &NextWorktree,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ciclar_worktree(1, cx);
    }

    pub(super) fn on_previous_worktree(
        &mut self,
        _: &PreviousWorktree,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ciclar_worktree(-1, cx);
    }

    /// Worktrees visíveis na ordem da sidebar (pinned e ativas; repouso oculto fica fora).
    pub(super) fn worktrees_visiveis(&self) -> Vec<WorktreeId> {
        self.state
            .repositories
            .iter()
            .filter(|repo| !repo.collapsed)
            .flat_map(|repo| {
                repo.by_bucket(Bucket::Pinned)
                    .chain(repo.by_bucket(Bucket::Active))
            })
            .map(|worktree| worktree.id)
            .collect()
    }

    /// `Ctrl+1…9`: salta para a worktree visível de índice 1..9.
    pub(super) fn saltar_worktree(&mut self, numero: usize, cx: &mut Context<Self>) {
        if let Some(id) = self
            .worktrees_visiveis()
            .get(numero.saturating_sub(1))
            .copied()
        {
            self.dispatch(Event::SelectWorktree(id), cx);
        }
    }

    /// Percorre as worktrees não arquivadas na ordem da sidebar (`Ctrl+Alt+↑/↓`).
    pub(super) fn ciclar_worktree(&mut self, passo: isize, cx: &mut Context<Self>) {
        let ids: Vec<WorktreeId> = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter().filter(|worktree| !worktree.archived))
            .map(|worktree| worktree.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let atual = self
            .state
            .selected_worktree
            .and_then(|id| ids.iter().position(|outro| *outro == id));
        if let Some(indice) = indice_do_ciclo(atual, ids.len(), passo) {
            self.dispatch(Event::SelectWorktree(ids[indice]), cx);
        }
    }

    pub(super) fn on_jump_to_latest_unread(
        &mut self,
        _: &JumpToLatestUnread,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notificacoes_popover = None;
        self.dispatch(Event::IrParaNaoLida, cx);
    }

    pub(super) fn on_palette(
        &mut self,
        _: &PaletteAction_,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.abrir_paleta(None, cx);
    }

    pub(super) fn on_palette_worktree(
        &mut self,
        _: &PaletteWorktree,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.abrir_paleta(Some(core_state::paleta::Categoria::Worktree), cx);
    }

    pub(super) fn on_toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_visible = !self.sidebar_visible;
        cx.notify();
    }

    pub(super) fn on_inspector_notifications(
        &mut self,
        _: &InspectorNotifications,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_inspetor(Painel::Notificacoes, cx);
    }

    pub(super) fn on_inspector_git(
        &mut self,
        _: &InspectorGit,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_inspetor(Painel::Git, cx);
    }

    /// Comando que o botão `Run` representa: o primeiro `run` **do repositório**, senão o primeiro
    /// comando do repositório. Global não entra — o botão é do projeto, e um global não pode
    /// aparecer com o rótulo "criar comando" e executar outra coisa.
    pub(super) fn comando_do_botao(&self) -> Option<core_state::Efetivo> {
        let locais = || {
            self.state
                .scripts
                .iter()
                .filter(|efetivo| efetivo.escopo == core_state::Escopo::Repo)
        };

        let locais: Vec<core_state::Efetivo> = locais().cloned().collect();

        core_state::script::principal(&locais)
            .cloned()
            .or_else(|| locais.first().cloned())
    }

    /// Clique esquerdo no `Run`: roda o comando do botão. Sem nenhum comando do repositório, abre
    /// o modal de adicionar.
    pub(super) fn rodar_primario(&mut self, cx: &mut Context<Self>) {
        let Some(efetivo) = self.comando_do_botao() else {
            self.abrir_novo_script(cx);
            return;
        };

        self.rodar_script(&efetivo.script.id, cx);
    }

    /// Clique direito no `Run`: abre a lista de comandos abaixo do botão, carregada do repositório
    /// da worktree em foco (não do último projeto aberto).
    pub(super) fn abrir_menu_de_scripts(&mut self, cx: &mut Context<Self>) {
        // O estado é do repositório da worktree na tela; relê para o caso de o arquivo ter mudado
        // por fora desde a última seleção.
        self.recarregar_scripts(cx);

        if self.state.scripts.is_empty() {
            self.abrir_novo_script(cx);
            return;
        }

        self.pedido_menu_de_scripts = true;
        cx.notify();
    }

    /// Atende o pedido do botão `Run`: abre o cartão no canto direito, abaixo dele.
    pub(super) fn atender_pedido_de_scripts(&mut self) {
        if !self.pedido_menu_de_scripts {
            return;
        }

        self.pedido_menu_de_scripts = false;
        if self.state.scripts.is_empty() || self.overlay.is_some() {
            return;
        }

        self.overlay = Some(Overlay::MenuDeScripts {
            left: (self.ui_width - theme::MENU_WIDTH - 8.0).max(8.0),
            top: theme::TITLE_BAR_HEIGHT + 4.0,
        });
    }

    /// Abre o modal de adicionar comando (sempre do repositório: global só em Configurações).
    pub(super) fn abrir_novo_script(&mut self, cx: &mut Context<Self>) {
        self.caret = usize::MAX;
        self.overlay = Some(Overlay::NovoScript {
            nome: String::new(),
            comando: String::new(),
            tipo: core_state::TipoScript::Run,
            campo: CampoDoScript::Nome,
            erro: None,
        });
        cx.notify();
    }

    /// O que o card de comandos do botão `Run` pediu.
    pub(super) fn on_script_menu_action(
        &mut self,
        action: ScriptMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = window;
        let tinha_overlay = self.overlay.is_some();
        self.overlay = None;

        match action {
            ScriptMenuAction::Rodar(id) => self.rodar_script(&id, cx),
            ScriptMenuAction::Parar(aba) => self.parar_script(aba, cx),
            ScriptMenuAction::Adicionar => self.abrir_novo_script(cx),
            ScriptMenuAction::Gerenciar => {
                self.abrir_gerenciador_de_scripts(EscopoDoModal::Repo, cx)
            }
            ScriptMenuAction::Close => {
                if tinha_overlay {
                    cx.notify();
                }
            }
        }
    }

    /// Caminho do `scripts.json` de um escopo.
    pub(super) fn caminho_de_scripts(&self, escopo: EscopoDoModal) -> Option<PathBuf> {
        match escopo {
            EscopoDoModal::Repo => self
                .raiz_do_repo_selecionado()
                .map(|raiz| persistence::scripts::caminho_do_repo(&raiz)),
            EscopoDoModal::Global => persistence::scripts::caminho_global(),
        }
    }

    /// Scripts de um arquivo (do repositório ou o global).
    pub(super) fn scripts_do_escopo(&self, escopo: EscopoDoModal) -> Vec<core_state::Script> {
        match escopo {
            EscopoDoModal::Repo => self
                .raiz_do_repo_selecionado()
                .and_then(|raiz| persistence::scripts::carregar(&raiz))
                .map(|lido| lido.scripts),
            EscopoDoModal::Global => {
                persistence::scripts::carregar_globais().map(|lido| lido.scripts)
            }
        }
        .unwrap_or_default()
    }

    /// Abre o modal de gerenciar os comandos de um arquivo (o do repositório ou o global).
    pub(super) fn abrir_gerenciador_de_scripts(
        &mut self,
        escopo: EscopoDoModal,
        cx: &mut Context<Self>,
    ) {
        let itens = self.scripts_do_escopo(escopo);
        self.overlay = Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form: None,
            voltar_as_settings: false,
        });
        cx.notify();
    }

    /// Abre o gerenciador a partir de Configurações → scripts (fechar volta para lá).
    pub(super) fn abrir_gerenciador_global(&mut self, cx: &mut Context<Self>) {
        let itens = self.scripts_do_escopo(EscopoDoModal::Global);
        self.overlay = Some(Overlay::GerenciarScripts {
            escopo: EscopoDoModal::Global,
            itens,
            form: None,
            voltar_as_settings: true,
        });
        cx.notify();
    }

    /// O que o modal de gerenciar scripts pediu.
    pub(super) fn on_gerenciar_action(
        &mut self,
        action: crate::ui::script_manager::GerenciarAction,
        cx: &mut Context<Self>,
    ) {
        use crate::ui::script_manager::GerenciarAction;

        let Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form,
            voltar_as_settings,
        }) = self.overlay.clone()
        else {
            return;
        };

        match action {
            GerenciarAction::Fechar => {
                self.overlay = if voltar_as_settings {
                    Some(Overlay::Settings {
                        section: Section::Scripts,
                        editing_path: false,
                        capturing: None,
                    })
                } else {
                    None
                };
                cx.notify();
            }
            GerenciarAction::Adicionar => {
                self.caret = usize::MAX;
                self.overlay = Some(Overlay::GerenciarScripts {
                    escopo,
                    itens,
                    form: Some(FormDoScript {
                        id: None,
                        nome: String::new(),
                        comando: String::new(),
                        tipo: core_state::TipoScript::Run,
                        campo: CampoDoScript::Nome,
                        erro: None,
                    }),
                    voltar_as_settings,
                });
                cx.notify();
            }
            GerenciarAction::Editar(id) => {
                let encontrado = itens.iter().find(|item| item.id == id).cloned();
                if let Some(script) = encontrado {
                    self.caret = usize::MAX;
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(FormDoScript {
                            id: Some(script.id.clone()),
                            nome: script.nome.clone(),
                            comando: script.comando.clone(),
                            tipo: script.tipo,
                            campo: CampoDoScript::Nome,
                            erro: None,
                        }),
                        voltar_as_settings,
                    });
                }
                cx.notify();
            }
            GerenciarAction::Remover(id) => {
                if let Some(caminho) = self.caminho_de_scripts(escopo)
                    && let Err(erro) = persistence::scripts::remover(&caminho, &id)
                {
                    self.state.last_error = Some(format!("scripts: {erro}"));
                }
                self.recarregar_scripts(cx);
                let itens = self.scripts_do_escopo(escopo);
                self.overlay = Some(overlay_gerenciador(escopo, itens, None, voltar_as_settings));
                cx.notify();
            }
            GerenciarAction::Formulario(acao) => {
                self.form_do_gerenciador(acao, escopo, itens, form, voltar_as_settings, cx)
            }
        }
    }

    /// Ações dentro do formulário do gerenciador (o mesmo do modal de adicionar).
    pub(super) fn form_do_gerenciador(
        &mut self,
        acao: ScriptDialogAction,
        escopo: EscopoDoModal,
        itens: Vec<core_state::Script>,
        form: Option<FormDoScript>,
        voltar_as_settings: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(mut atual) = form else {
            return;
        };

        match acao {
            ScriptDialogAction::Campo(alvo) => {
                atual.campo = alvo;
                self.caret = usize::MAX;
            }
            ScriptDialogAction::Tipo(tipo) => atual.tipo = tipo,
            ScriptDialogAction::Cancelar => {
                self.overlay = Some(Overlay::GerenciarScripts {
                    escopo,
                    itens,
                    form: None,
                    voltar_as_settings,
                });
                cx.notify();
                return;
            }
            ScriptDialogAction::Salvar => {
                let Some(caminho) = self.caminho_de_scripts(escopo) else {
                    atual.erro = Some("sem diretório para gravar".to_owned());
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(atual),
                        voltar_as_settings,
                    });
                    cx.notify();
                    return;
                };

                let resultado = match &atual.id {
                    Some(id) => {
                        let mut script = core_state::Script {
                            id: id.clone(),
                            nome: atual.nome.clone(),
                            tipo: atual.tipo,
                            comando: atual.comando.clone(),
                        };
                        script
                            .validar()
                            .map_err(|motivo| motivo.to_string())
                            .and_then(|()| {
                                persistence::scripts::atualizar(&caminho, &script)
                                    .map(|_| ())
                                    .map_err(|erro| format!("não deu para gravar: {erro}"))
                            })
                    }
                    None => {
                        let usados: Vec<String> =
                            itens.iter().map(|script| script.id.clone()).collect();
                        core_state::script::novo(&atual.nome, &atual.comando, atual.tipo, &usados)
                            .map_err(|motivo| motivo.to_string())
                            .and_then(|script| {
                                persistence::scripts::adicionar(&caminho, &script)
                                    .map_err(|erro| format!("não deu para gravar: {erro}"))
                            })
                    }
                };

                if let Err(erro) = resultado {
                    atual.erro = Some(erro);
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(atual),
                        voltar_as_settings,
                    });
                    cx.notify();
                    return;
                }

                self.recarregar_scripts(cx);
                let itens = self.scripts_do_escopo(escopo);
                self.overlay = Some(overlay_gerenciador(escopo, itens, None, voltar_as_settings));
                cx.notify();
                return;
            }
        }

        self.overlay = Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form: Some(atual),
            voltar_as_settings,
        });
        cx.notify();
    }

    /// Relê os scripts efetivos da worktree ativa (depois de gravar/remover um comando).
    pub(super) fn recarregar_scripts(&mut self, cx: &mut Context<Self>) {
        if let (Some(repository), Some(raiz)) =
            (self.repo_selecionado(), self.raiz_do_repo_selecionado())
        {
            let eventos = self.run(Command::LoadScripts { repository, raiz });
            self.dispatch_many(eventos, cx);
        }
    }

    /// O que o modal de adicionar comando pediu.
    pub(super) fn on_script_dialog_action(
        &mut self,
        action: ScriptDialogAction,
        cx: &mut Context<Self>,
    ) {
        let Some(Overlay::NovoScript {
            nome,
            comando,
            tipo,
            campo,
            ..
        }) = self.overlay.clone()
        else {
            return;
        };

        match action {
            ScriptDialogAction::Campo(alvo) => {
                if let Some(Overlay::NovoScript { campo, .. }) = &mut self.overlay {
                    *campo = alvo;
                    // Campo novo: o cursor vai para o fim do texto dele.
                    self.caret = usize::MAX;
                }
            }
            ScriptDialogAction::Tipo(novo) => {
                if let Some(Overlay::NovoScript { tipo, .. }) = &mut self.overlay {
                    *tipo = novo;
                }
            }
            ScriptDialogAction::Cancelar => {
                self.overlay = None;
            }
            ScriptDialogAction::Salvar => {
                // Comando criado pelo botão é sempre do repositório (`03` §4.1): global só em
                // Configurações → scripts.
                let erro = self.gravar_script_novo(&nome, &comando, tipo, cx);
                if let Some(Overlay::NovoScript { erro: atual, .. }) = &mut self.overlay {
                    *atual = erro;
                } else if erro.is_none() {
                    self.overlay = None;
                }
            }
        }

        // Salvou: o modal fecha (o `gravar` já trocou o overlay para `None`).
        if matches!(action, ScriptDialogAction::Salvar)
            && let Some(Overlay::NovoScript { erro: None, .. }) = &self.overlay
        {
            self.overlay = None;
        }

        let _ = campo;
        cx.notify();
    }

    /// Valida e grava o comando novo no arquivo do escopo escolhido. Devolve o erro para o modal.
    pub(super) fn gravar_script_novo(
        &mut self,
        nome: &str,
        comando: &str,
        tipo: core_state::TipoScript,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let Some(caminho) = self.caminho_de_scripts(EscopoDoModal::Repo) else {
            return Some("nenhuma worktree selecionada".to_owned());
        };

        // Ids já usados no arquivo alvo: colisão ganha sufixo em vez de sobrescrever.
        let usados: Vec<String> = persistence::scripts::carregar_de(&caminho)
            .map(|lido| lido.scripts.into_iter().map(|script| script.id).collect())
            .unwrap_or_default();

        let script = match core_state::script::novo(nome, comando, tipo, &usados) {
            Ok(script) => script,
            Err(motivo) => return Some(motivo.to_string()),
        };

        if let Err(erro) = persistence::scripts::adicionar(&caminho, &script) {
            return Some(format!("não deu para gravar: {erro}"));
        }

        // Recarrega a lista efetiva (o arquivo pode ter mudado por fora também).
        if let (Some(repository), Some(raiz)) =
            (self.repo_selecionado(), self.raiz_do_repo_selecionado())
        {
            let eventos = self.run(Command::LoadScripts { repository, raiz });
            self.dispatch_many(eventos, cx);
        }

        self.overlay = None;
        cx.notify();
        None
    }

    /// Abre a worktree selecionada no gerenciador de arquivos configurado.
    pub(super) fn abrir_no_gerenciador(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(_, worktree)| worktree.path.clone())
        else {
            self.state.last_error = Some("nenhuma worktree selecionada".to_owned());
            cx.notify();
            return;
        };

        let Some(comando) = self.settings.file_manager.clone() else {
            // Padrão do sistema: processo separado, sem tty (não é TUI).
            self.state.last_error = None;
            std::thread::spawn(move || {
                if std::process::Command::new("xdg-open")
                    .arg(&path)
                    .spawn()
                    .is_err()
                {
                    crate::log_warn!("xdg-open não abriu {}", path.display());
                }
            });
            cx.notify();
            return;
        };

        // Comando próprio (superfile, yazi…): aba do app, com o caminho como argumento final.
        // A aspa fica no shell, não na interpolação: caminho com espaço continua um argumento.
        let linha = format!("{comando} \"$ARAPUA_WORKTREE_PATH\"");
        self.abrir_comando_em_aba("arquivos", &linha, cx);
    }

    /// Cria uma aba e sobe nela um comando de shell (gerenciador de arquivos, etc.).
    pub(super) fn abrir_comando_em_aba(
        &mut self,
        titulo: &str,
        comando: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.state.focused else {
            return;
        };

        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return;
        };
        self.dispatch(
            Event::SetTabTitle {
                tab,
                title: titulo.to_owned(),
            },
            cx,
        );

        let cwd = self.worktree_directory(tab);
        let ambiente = self.ambiente_da_aba(tab);
        let envs: Vec<(&str, &str)> = ambiente
            .iter()
            .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
            .collect();

        match terminal::Terminal::spawn_comando(80, 24, cwd.as_deref(), comando, &envs) {
            Ok(mut terminal) => {
                let palette = *self.palette();
                terminal.set_colors(
                    palette.terminal_fg,
                    palette.terminal_bg,
                    palette == Palette::LIGHT,
                );
                terminal.set_palette(self.settings.terminal_theme);
                self.terminals.insert(tab.get(), terminal);
                self.com_zmx.remove(&tab.get());
            }
            Err(erro) => {
                self.state.last_error = Some(format!("comando não abriu: {erro}"));
            }
        }

        cx.notify();
    }
}
