//! Controle externo: o `Root` atende o socket (CLI e deeplinks) e traduz o pedido em evento.
//!
//! `specs/001-arapua/fase-5-plano.md` §4.3: a tradução `control::Acao` → `core_state::Event`
//! mora aqui e em nenhum outro lugar. `crates/control` não conhece o domínio nem o GPUI.

use super::{Dialog, Overlay, Root, agenda, classify};
use crate::ui::settings::Section;
use core_state::{Axis, Direction, Event, Layout, PaneId, RepoKind, TabId, WorktreeId};
use gpui::Context;
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

impl Root {
    /// Drena o socket de controle e responde cada pedido (chamado pelo laço de 8 ms).
    pub(super) fn atender_controle(&mut self, cx: &mut Context<Self>) {
        let Some(servidor) = &self.control else {
            return;
        };

        let pedidos: Vec<control::Pendente> = std::iter::from_fn(|| servidor.receber()).collect();

        for pendente in pedidos {
            pendente.responder_com(|pedido| self.executar(pedido, cx));
        }
    }

    /// Despacha o deeplink que veio no ambiente do boot (navegador com o app fechado).
    pub(super) fn despachar_pendente(&mut self, cx: &mut Context<Self>) {
        let Some(url) = self.pending_deeplink.take() else {
            return;
        };

        match control::deeplink::parse(&url) {
            Ok(acao) => {
                if let control::Resposta::Erro(erro) = self.executar(
                    control::Pedido::Acao {
                        acao,
                        origem: control::Origem::Deeplink,
                    },
                    cx,
                ) {
                    crate::log_warn!("deeplink {url}: {erro}");
                }
            }
            Err(erro) => crate::log_warn!("deeplink ignorado: {erro}"),
        }
    }

    fn executar(&mut self, pedido: control::Pedido, cx: &mut Context<Self>) -> control::Resposta {
        match pedido {
            control::Pedido::Consulta(consulta) => self.consultar(&consulta),
            control::Pedido::Acao { acao, origem } => {
                match control::decidir(self.settings.automated_action_policy, origem, &acao) {
                    control::Permissao::Executa => self.aplicar(acao, cx),
                    control::Permissao::Confirma => self.confirmar(acao, cx),
                }
            }
        }
    }

    /// Ação sensível que a política mandou perguntar (`03` §10.3).
    fn confirmar(&mut self, acao: control::Acao, cx: &mut Context<Self>) -> control::Resposta {
        if let control::Acao::ApagarWorktree(caminho) = &acao {
            let Some(id) = self.worktree_por_caminho(caminho) else {
                return control::Resposta::Erro(format!(
                    "worktree desconhecida: {}",
                    caminho.display()
                ));
            };

            // O diálogo responde por fora: o pedido termina aqui, como um ACK adiado sem
            // watchdog.
            self.ask_delete(id, cx);
            return control::Resposta::ok();
        }

        let resumo = resumo_da_acao(&acao);
        self.confirm(Dialog::AcaoExterna { acao, resumo });
        cx.notify();
        control::Resposta::ok()
    }

    /// Aplica uma ação externa depois que o usuário confirmou no diálogo.
    pub(super) fn confirmar_acao_externa(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::AcaoExterna { acao, .. }) = self.confirm_dialog() else {
            return;
        };

        self.overlay = None;
        if let Err(erro) = self.aplicar_acao(acao, cx) {
            self.state.last_error = Some(format!("ação externa não aplicada: {erro}"));
        }
        cx.notify();
    }

    fn aplicar(&mut self, acao: control::Acao, cx: &mut Context<Self>) -> control::Resposta {
        match self.aplicar_acao(acao, cx) {
            Ok(id) => control::Resposta::Ok { id },
            Err(erro) => control::Resposta::Erro(erro),
        }
    }

    fn aplicar_acao(
        &mut self,
        acao: control::Acao,
        cx: &mut Context<Self>,
    ) -> Result<Option<u64>, String> {
        let resultado: Option<u64> = match acao {
            control::Acao::AbrirJanela { worktree } => {
                self.selecionar_worktree(worktree.as_deref(), cx)?;
                self.ativar_janela(cx);
                None
            }
            control::Acao::NovaAba {
                worktree,
                alvo,
                titulo,
                entrada,
                fundo,
            } => {
                let painel = self.painel_alvo(alvo, worktree.as_deref(), cx)?;
                let antes = (
                    self.state.focused,
                    self.state
                        .layout
                        .pane(painel)
                        .and_then(|pane| pane.selected),
                );

                self.dispatch(Event::NewTab(painel), cx);
                let aba = self
                    .state
                    .layout
                    .pane(painel)
                    .and_then(|pane| pane.selected);

                if let (Some(aba), Some(titulo)) = (aba, titulo) {
                    self.dispatch(
                        Event::SetTabTitle {
                            tab: aba,
                            title: titulo,
                        },
                        cx,
                    );
                }
                if let (Some(aba), Some(entrada)) = (aba, entrada) {
                    self.digitar(aba, &entrada, cx);
                }
                if fundo {
                    if let Some(painel_antes) = antes.0 {
                        self.dispatch(Event::FocusPane(painel_antes), cx);
                    }
                    if let Some(aba_antes) = antes.1 {
                        self.dispatch(Event::SelectTab(aba_antes), cx);
                    }
                }

                aba.map(TabId::get)
            }
            control::Acao::FocarAba(aba) => {
                let aba = self.aba_existente(aba)?;
                self.selecionar_dona(aba, cx);
                self.dispatch(Event::SelectTab(aba), cx);
                None
            }
            control::Acao::FecharAba(aba) => {
                let aba = self.aba_existente(aba)?;
                self.dispatch(Event::CloseTab(aba), cx);
                None
            }
            control::Acao::RenomearAba { aba, titulo } => {
                let aba = self.aba_existente(aba)?;
                self.dispatch(
                    Event::SetTabTitle {
                        tab: aba,
                        title: titulo,
                    },
                    cx,
                );
                None
            }
            control::Acao::Difundir { texto, todos } => {
                self.executar_broadcast_externo(&texto, todos, cx)?;
                None
            }
            control::Acao::EnviarTexto { aba, texto } => {
                let aba = self.aba_existente(aba)?;
                self.selecionar_dona(aba, cx);
                self.digitar(aba, &texto, cx);
                None
            }
            control::Acao::DividirPainel {
                painel,
                eixo,
                entrada,
            } => {
                let painel = self.painel_alvo(painel, None, cx)?;
                self.dispatch(Event::SplitPane(painel, eixo_do_split(eixo)), cx);

                let nova = self
                    .state
                    .focused
                    .and_then(|painel| self.state.layout.pane(painel))
                    .and_then(|pane| pane.selected);
                if let (Some(aba), Some(entrada)) = (nova, entrada) {
                    self.digitar(aba, &entrada, cx);
                }

                nova.map(TabId::get)
            }
            control::Acao::FocarPainel { painel } => {
                let painel = self.painel_alvo(painel, None, cx)?;
                self.dispatch(Event::FocusPane(painel), cx);
                None
            }
            control::Acao::FecharPainel { painel } => {
                let painel = self.painel_alvo(painel, None, cx)?;
                if let Some(aba) = self
                    .state
                    .layout
                    .pane(painel)
                    .and_then(|pane| pane.selected)
                {
                    self.dispatch(Event::CloseTab(aba), cx);
                }
                None
            }
            control::Acao::CiclarFoco { proximo } => {
                self.dispatch(
                    Event::CycleFocus(if proximo {
                        Direction::Next
                    } else {
                        Direction::Previous
                    }),
                    cx,
                );
                None
            }
            control::Acao::SelecionarWorktree(caminho) => {
                self.selecionar_worktree(Some(&caminho), cx)?;
                None
            }
            control::Acao::ArquivarWorktree { caminho, arquivada } => {
                let id = self.worktree_ou_erro(&caminho)?;
                self.dispatch(
                    Event::SetArchived {
                        worktree: id,
                        archived: arquivada,
                    },
                    cx,
                );
                None
            }
            control::Acao::DefinirFixo { caminho, fixa } => {
                let id = self.worktree_ou_erro(&caminho)?;
                let atual = self
                    .state
                    .worktree_location(id)
                    .is_some_and(|(_, worktree)| worktree.pinned);
                if atual != fixa {
                    self.dispatch(Event::TogglePin(id), cx);
                }
                None
            }
            control::Acao::ApagarWorktree(caminho) => {
                let id = self.worktree_ou_erro(&caminho)?;
                self.dispatch(Event::DeleteWorktree(id), cx);
                None
            }
            control::Acao::AbrirConfiguracoes { secao } => {
                self.abrir_configuracoes(secao.as_deref(), cx);
                None
            }
            control::Acao::AbrirRepositorio { caminho } => {
                if !caminho.is_dir() {
                    return Err(format!("pasta não existe: {}", caminho.display()));
                }
                let kind = classify(&caminho);
                self.dispatch(
                    Event::OpenRepository {
                        path: caminho,
                        kind,
                    },
                    cx,
                );
                None
            }
            control::Acao::RemoverRepositorio { caminho } => {
                let Some(repo) = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.path == caminho)
                    .map(|repo| repo.id)
                else {
                    return Err(format!("repositório desconhecido: {}", caminho.display()));
                };
                self.dispatch(Event::RemoveRepository(repo), cx);
                None
            }
            control::Acao::Agendar {
                worktree,
                nome,
                script,
                prompt,
                atraso_segundos,
                apos_falha,
            } => {
                return self.agendar_externo(
                    agenda::NovoAgendamento {
                        worktree,
                        nome,
                        script,
                        prompt,
                        atraso_segundos,
                        apos_falha,
                    },
                    cx,
                );
            }
            control::Acao::CancelarAgendamento { id } => {
                return self.cancelar_agendamento_externo(&id, cx);
            }
            control::Acao::CriarWorktree {
                repositorio,
                branch,
                base,
                prompt,
            } => {
                let repo = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| {
                        repo.path == repositorio
                            || repo.worktrees.iter().any(|wt| wt.path == repositorio)
                    })
                    .map(|repo| repo.id)
                    .ok_or_else(|| {
                        format!("repositório desconhecido: {}", repositorio.display())
                    })?;
                let branch = branch.trim().to_owned();
                if branch.is_empty() {
                    return Err("a branch precisa de um nome".to_owned());
                }
                let base = base.unwrap_or_else(|| "HEAD".to_owned());
                let tarefa = prompt
                    .map(|prompt| prompt.trim().to_owned())
                    .filter(|prompt| !prompt.is_empty())
                    .map(|prompt| (self.preset_de_agente_escolhido(), prompt))
                    .and_then(|(agente, prompt)| agente.map(|agente| (agente, prompt)));
                self.create_worktree_named(repo, branch, base, tarefa, cx);
                None
            }
            control::Acao::PresencaDeAgente {
                agente,
                evento,
                cwd,
                pid,
            } => {
                self.presenca_reportada(&agente, &evento, cwd.as_deref(), pid, cx)?;
                None
            }
        };

        Ok(resultado)
    }

    /// Presença de agente que não tem o tty da aba (agente client/server, como o OpenCode).
    ///
    /// A aba é a mais específica cuja worktree contém o `cwd` de quem reportou; sem `cwd` (ou sem
    /// casar), a aba focada. Evento desconhecido é erro, não silêncio.
    fn presenca_reportada(
        &mut self,
        agente: &str,
        evento: &str,
        cwd: Option<&Path>,
        pid: Option<u32>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let Some(evento) = core_state::agente::EventoPresenca::do_nome(evento) else {
            return Err(format!("evento de presença desconhecido: {evento}"));
        };

        let aba = self.aba_do_caminho(cwd);
        let silenciar = self.silenciar(aba);

        self.dispatch(
            Event::PresencaDeAgente {
                tab: aba,
                agente: agente.to_owned(),
                evento,
                pid,
                fim: false,
                // O `agent report` do CLI não carrega retomada: ela vem do `OSC 3008` do hook.
                retomar: None,
                silenciar,
                agora: Instant::now(),
            },
            cx,
        );

        Ok(())
    }

    /// Aba da worktree que contém o caminho (a mais específica), ou a aba focada.
    fn aba_do_caminho(&self, cwd: Option<&Path>) -> TabId {
        if let Some(cwd) = cwd {
            let melhor = self
                .state
                .repositories
                .iter()
                .flat_map(|repo| repo.worktrees.iter())
                .filter(|worktree| cwd.starts_with(&worktree.path))
                .max_by_key(|worktree| worktree.path.as_os_str().len());

            if let Some(worktree) = melhor
                && let Some(aba) = self.aba_focada_da(worktree.id)
            {
                return aba;
            }
        }

        self.focused_tab()
            .or_else(|| {
                self.state
                    .layout
                    .panes()
                    .into_iter()
                    .find_map(|pane| pane.selected)
            })
            .unwrap_or_else(|| TabId::from_raw(0))
    }

    /// Aba selecionada da worktree (focada ou guardada).
    fn aba_focada_da(&self, worktree: WorktreeId) -> Option<TabId> {
        let layout = if Some(worktree) == self.state.selected_worktree {
            &self.state.layout
        } else {
            self.state.layouts.get(&worktree)?
        };

        layout.panes().into_iter().find_map(|pane| pane.selected)
    }

    // ---- consultas -------------------------------------------------------

    fn consultar(&mut self, consulta: &control::Consulta) -> control::Resposta {
        match consulta {
            control::Consulta::Repos => control::Resposta::Repos(
                self.state
                    .repositories
                    .iter()
                    .map(|repo| control::RepoInfo {
                        id: control::deeplink::codificar_id(&repo.path),
                        name: repo.name.clone(),
                        kind: match repo.kind {
                            RepoKind::Git => "git".to_owned(),
                            RepoKind::Folder => "folder".to_owned(),
                        },
                        worktrees: repo.worktrees.len(),
                    })
                    .collect(),
            ),
            control::Consulta::Worktrees => control::Resposta::Worktrees(
                self.state
                    .repositories
                    .iter()
                    .flat_map(|repo| repo.worktrees.iter())
                    .map(|worktree| control::WorktreeInfo {
                        id: control::deeplink::codificar_id(&worktree.path),
                        branch: worktree.branch.clone(),
                        status: if worktree.is_main {
                            control::Status::Main
                        } else if worktree.pinned {
                            control::Status::Pinned
                        } else if worktree.archived {
                            control::Status::Archived
                        } else {
                            control::Status::Unpinned
                        },
                        focused: self.state.selected_worktree == Some(worktree.id),
                    })
                    .collect(),
            ),
            control::Consulta::Tabs { worktree } => {
                let Some((ativo, layout)) = self.layout_alvo(worktree.as_deref()) else {
                    return control::Resposta::Erro(format!(
                        "worktree desconhecida: {}",
                        worktree
                            .as_deref()
                            .map_or_else(String::new, |caminho| caminho.display().to_string())
                    ));
                };

                let foco = self.state.focused;
                control::Resposta::Tabs(
                    layout
                        .panes()
                        .into_iter()
                        .flat_map(|pane| {
                            let painel_focado = ativo && foco == Some(pane.id);
                            pane.tabs.iter().map(move |aba| control::TabInfo {
                                id: aba.id.get(),
                                pane: pane.id.get(),
                                focused: painel_focado && pane.selected == Some(aba.id),
                                title: aba.title.clone(),
                            })
                        })
                        .collect(),
                )
            }
            control::Consulta::Panes { worktree } => {
                let Some((ativo, layout)) = self.layout_alvo(worktree.as_deref()) else {
                    return control::Resposta::Erro(format!(
                        "worktree desconhecida: {}",
                        worktree
                            .as_deref()
                            .map_or_else(String::new, |caminho| caminho.display().to_string())
                    ));
                };

                let foco = self.state.focused;
                control::Resposta::Panes(
                    layout
                        .panes()
                        .into_iter()
                        .map(|pane| control::PaneInfo {
                            id: pane.id.get(),
                            focused: ativo && foco == Some(pane.id),
                            abas: pane.tabs.len(),
                        })
                        .collect(),
                )
            }
            control::Consulta::Agenda => control::Resposta::Agenda(self.agenda_para_consulta()),
            control::Consulta::Agents { worktree } => self.consultar_agentes(worktree.as_deref()),
        }
    }

    /// Agentes presentes nas abas com o estado de presença e as últimas linhas da tela.
    ///
    /// Sem `worktree`, percorre todas as worktrees abertas; o `activity` só existe para aba com
    /// terminal vivo (aba hibernada ainda mostra presença, mas sem tela).
    fn consultar_agentes(&mut self, worktree: Option<&Path>) -> control::Resposta {
        let alvo = match worktree {
            Some(caminho) => match self.worktree_por_caminho(caminho) {
                Some(id) => Some(id),
                None => {
                    return control::Resposta::Erro(format!(
                        "worktree desconhecida: {}",
                        caminho.display()
                    ));
                }
            },
            None => None,
        };

        let mut linhas: Vec<control::AgentInfo> = Vec::new();
        {
            let mut layouts: Vec<(WorktreeId, &Layout)> = Vec::new();
            match alvo {
                Some(id) => {
                    if self.state.selected_worktree == Some(id) {
                        layouts.push((id, &self.state.layout));
                    } else if let Some(layout) = self.state.layouts.get(&id) {
                        layouts.push((id, layout));
                    }
                }
                None => {
                    if let Some(id) = self.state.selected_worktree {
                        layouts.push((id, &self.state.layout));
                    }
                    for (id, layout) in &self.state.layouts {
                        if self.state.selected_worktree != Some(*id) {
                            layouts.push((*id, layout));
                        }
                    }
                }
            }

            for (id, layout) in layouts {
                let Some((_, worktree)) = self.state.worktree_location(id) else {
                    continue;
                };
                let worktree_id = control::deeplink::codificar_id(&worktree.path);
                let ativa = self.state.selected_worktree == Some(id);
                for pane in layout.panes() {
                    let painel_focado = ativa && self.state.focused == Some(pane.id);
                    for tab in &pane.tabs {
                        if tab.agents.is_empty() {
                            continue;
                        }
                        let focada = painel_focado && pane.selected == Some(tab.id);
                        for agente in &tab.agents {
                            linhas.push(control::AgentInfo {
                                worktree: worktree_id.clone(),
                                tab: tab.id.get(),
                                focused: focada,
                                title: limpar_campo(&tab.title),
                                agent: agente.id.clone(),
                                state: agente.estado.nome().to_owned(),
                                activity: String::new(),
                            });
                        }
                    }
                }
            }
        }

        for linha in &mut linhas {
            if let Some(terminal) = self.terminals.get_mut(&linha.tab) {
                let grid = terminal.grid();
                linha.activity = atividade_do_grid(&grid);
            }
        }
        linhas.sort_by(|a, b| {
            a.worktree
                .cmp(&b.worktree)
                .then_with(|| a.tab.cmp(&b.tab))
                .then_with(|| a.agent.cmp(&b.agent))
        });

        control::Resposta::Agents(linhas)
    }

    /// Layout da worktree pedida (ou o ativo) e se ele é o ativo.
    fn layout_alvo(&self, worktree: Option<&Path>) -> Option<(bool, &Layout)> {
        let Some(caminho) = worktree else {
            return Some((true, &self.state.layout));
        };

        let id = self.worktree_por_caminho(caminho)?;
        if self.state.selected_worktree == Some(id) {
            Some((true, &self.state.layout))
        } else {
            self.state.layouts.get(&id).map(|layout| (false, layout))
        }
    }

    // ---- resolução de alvo -----------------------------------------------

    /// Painel e worktree dona de um id (painel primeiro, depois aba).
    pub(super) fn localizar(&self, alvo: u64) -> Option<(Option<WorktreeId>, PaneId)> {
        let ativo = self.state.selected_worktree;

        if let Some(painel) = self.state.layout.pane(PaneId::from_raw(alvo)) {
            return Some((ativo, painel.id));
        }
        for (dono, layout) in &self.state.layouts {
            if let Some(painel) = layout.pane(PaneId::from_raw(alvo)) {
                return Some((Some(*dono), painel.id));
            }
        }
        if let Some(painel) = painel_da_aba(&self.state.layout, alvo) {
            return Some((ativo, painel));
        }
        for (dono, layout) in &self.state.layouts {
            if let Some(painel) = painel_da_aba(layout, alvo) {
                return Some((Some(*dono), painel));
            }
        }

        None
    }

    /// Worktree dona de uma aba.
    pub(super) fn worktree_da_aba(&self, aba: TabId) -> Option<WorktreeId> {
        self.localizar(aba.get()).and_then(|(dono, _)| dono)
    }

    fn worktree_ou_erro(&self, caminho: &Path) -> Result<WorktreeId, String> {
        self.worktree_por_caminho(caminho)
            .ok_or_else(|| format!("worktree desconhecida: {}", caminho.display()))
    }

    fn selecionar_worktree(
        &mut self,
        caminho: Option<&Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let Some(caminho) = caminho else {
            return Ok(());
        };
        let id = self.worktree_ou_erro(caminho)?;
        if self.state.selected_worktree != Some(id) {
            self.dispatch(Event::SelectWorktree(id), cx);
        }
        Ok(())
    }

    fn selecionar_se_preciso(&mut self, dono: Option<WorktreeId>, cx: &mut Context<Self>) {
        if let Some(dono) = dono
            && self.state.selected_worktree != Some(dono)
        {
            self.dispatch(Event::SelectWorktree(dono), cx);
        }
    }

    /// Traz o layout da aba para a tela antes de mexer nela.
    fn selecionar_dona(&mut self, aba: TabId, cx: &mut Context<Self>) {
        let dono = self.worktree_da_aba(aba);
        self.selecionar_se_preciso(dono, cx);
    }

    fn painel_alvo(
        &mut self,
        alvo: Option<u64>,
        worktree: Option<&Path>,
        cx: &mut Context<Self>,
    ) -> Result<PaneId, String> {
        self.selecionar_worktree(worktree, cx)?;

        if let Some(alvo) = alvo {
            let Some((dono, painel)) = self.localizar(alvo) else {
                return Err(format!("painel ou aba {alvo} não existe"));
            };
            self.selecionar_se_preciso(dono, cx);
            return Ok(painel);
        }

        self.state
            .focused
            .or_else(|| self.state.layout.panes().first().map(|pane| pane.id))
            .ok_or_else(|| "nenhum painel na tela".to_owned())
    }

    /// Aba pedida, ou a aba do painel focado.
    fn aba_existente(&self, aba: Option<u64>) -> Result<TabId, String> {
        let aba = match aba {
            Some(aba) => TabId::from_raw(aba),
            None => self
                .state
                .focused
                .and_then(|painel| self.state.layout.pane(painel))
                .and_then(|pane| pane.selected)
                .ok_or_else(|| "nenhuma aba focada".to_owned())?,
        };

        if self.painel_da_aba_existe(aba) {
            Ok(aba)
        } else {
            Err(format!("aba {} não existe", aba.get()))
        }
    }

    fn painel_da_aba_existe(&self, aba: TabId) -> bool {
        painel_da_aba(&self.state.layout, aba.get()).is_some()
            || self
                .state
                .layouts
                .values()
                .any(|layout| painel_da_aba(layout, aba.get()).is_some())
    }

    // ---- efeitos de UI ----------------------------------------------------

    /// Digita o texto na aba e dá Enter (`03` §10.1: feito para prompt de agente).
    pub(super) fn digitar(&mut self, aba: TabId, texto: &str, cx: &mut Context<Self>) {
        if let Some(terminal) = self.terminal_for(aba) {
            terminal.paste(texto);
            terminal.write(b"\r");
        }
        self.last_activity = Some(Instant::now());
        cx.notify();
    }

    pub(super) fn ativar_janela(&mut self, cx: &mut Context<Self>) {
        let Some(janela) = self.window else {
            return;
        };
        if janela
            .update(cx, |_, janela, _| janela.activate_window())
            .is_err()
        {
            crate::log_warn!("janela não pôde ser ativada");
        }
    }

    fn abrir_configuracoes(&mut self, secao: Option<&str>, cx: &mut Context<Self>) {
        self.open_settings(cx);

        let secao = secao.and_then(Section::do_nome).unwrap_or(Section::Geral);

        if let Some(Overlay::Settings { section, .. }) = &mut self.overlay {
            *section = secao;
        }
        cx.notify();
    }

    /// Variáveis `ARAPUA_*` da sessão da aba (`04` §4.1) — e a conta do GitHub do projeto.
    pub(super) fn ambiente_da_aba(&self, aba: TabId) -> Vec<(String, String)> {
        let local = self
            .worktree_da_aba(aba)
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, worktree)| (repo.path.as_path(), worktree.path.as_path()));
        let github = local.and_then(|(raiz, _)| self.sessao_do_repo(raiz));

        ambiente_da_sessao(
            aba.get(),
            local,
            github,
            self.control.as_ref().map(|servidor| servidor.caminho()),
            std::env::current_exe().ok(),
        )
    }
}

/// Painel que contém a aba, dentro de um layout.
fn painel_da_aba(layout: &Layout, aba: u64) -> Option<PaneId> {
    layout
        .panes()
        .into_iter()
        .find(|pane| pane.tabs.iter().any(|tab| tab.id.get() == aba))
        .map(|pane| pane.id)
}

fn eixo_do_split(eixo: control::Eixo) -> Axis {
    match eixo {
        control::Eixo::Horizontal => Axis::Horizontal,
        control::Eixo::Vertical => Axis::Vertical,
    }
}

/// Texto de uma linha de TSV: controle (inclusive tab e quebra) vira espaço.
fn limpar_campo(texto: &str) -> String {
    texto
        .chars()
        .map(|caractere| {
            if caractere.is_control() {
                ' '
            } else {
                caractere
            }
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Últimas linhas não vazias da tela, em uma linha só, para dizer o que o agente está fazendo.
fn atividade_do_grid(grid: &terminal::Grid) -> String {
    const LINHAS: usize = 6;
    const LIMITE: usize = 800;

    let mut linhas: Vec<String> = grid
        .lines
        .iter()
        .rev()
        .map(|linha| {
            let mut texto = String::new();
            for cell in linha.iter() {
                if cell.text.is_empty() {
                    texto.push(' ');
                } else {
                    cell.text.push_to(&mut texto);
                }
            }
            texto.trim().to_owned()
        })
        .filter(|linha| !linha.is_empty())
        .take(LINHAS)
        .collect();
    linhas.reverse();

    let texto = limpar_campo(&linhas.join(" ⏎ "));
    if texto.chars().count() <= LIMITE {
        texto
    } else {
        let mut curto: String = texto.chars().take(LIMITE).collect();
        curto.push('…');
        curto
    }
}

/// Texto curto e de uma linha para o diálogo de confirmação de ação externa.
fn texto_resumido(texto: &str) -> String {
    const LIMITE: usize = 120;

    let limpo: String = texto
        .chars()
        .map(|caractere| {
            if caractere.is_control() {
                ' '
            } else {
                caractere
            }
        })
        .collect();
    let limpo = limpo.trim();

    if limpo.is_empty() {
        return "(vazio)".to_owned();
    }

    let mut curto: String = limpo.chars().take(LIMITE).collect();
    if limpo.chars().count() > LIMITE {
        curto.push('…');
    }
    curto
}

/// Descreve para o usuário o que um pedido externo vai fazer na PTY.
fn resumo_da_acao(acao: &control::Acao) -> String {
    match acao {
        control::Acao::Difundir { texto, todos } => format!(
            "Um pedido externo quer digitar `{}` e pressionar Enter em todos os agentes vivos {}.",
            texto_resumido(texto),
            if *todos {
                "da janela"
            } else {
                "da worktree ativa"
            }
        ),
        control::Acao::Agendar {
            worktree,
            script,
            prompt,
            apos_falha,
            atraso_segundos,
            ..
        } => {
            let acao = script
                .as_deref()
                .map(|id| format!("rodar o script `{id}`"))
                .or_else(|| {
                    prompt
                        .as_deref()
                        .map(|texto| format!("enviar o prompt `{}`", texto_resumido(texto)))
                })
                .unwrap_or_else(|| "rodar uma ação".to_owned());
            let quando = if *apos_falha {
                "quando um script do projeto falhar".to_owned()
            } else {
                format!("daqui a {} s", atraso_segundos.unwrap_or_default())
            };
            format!(
                "Um pedido externo quer {acao} na worktree {} ({quando}).",
                worktree.display()
            )
        }
        control::Acao::CancelarAgendamento { id } => {
            format!("Um pedido externo quer cancelar o agendamento `{id}`.")
        }
        control::Acao::CriarWorktree {
            repositorio,
            branch,
            prompt,
            ..
        } => {
            let prompt = prompt
                .as_deref()
                .map(str::trim)
                .filter(|texto| !texto.is_empty())
                .map_or_else(String::new, |texto| {
                    format!(" e digitar `{}` no agente", texto_resumido(texto))
                });
            format!(
                "Um pedido externo quer criar a branch `{}` em {}{prompt}.",
                texto_resumido(branch),
                repositorio.display()
            )
        }
        control::Acao::EnviarTexto { texto, .. } => format!(
            "Um pedido externo quer digitar `{}` e pressionar Enter na aba focada.",
            texto_resumido(texto)
        ),
        control::Acao::NovaAba {
            entrada: Some(texto),
            ..
        } => format!(
            "Um pedido externo quer abrir uma aba e digitar `{}` seguido de Enter.",
            texto_resumido(texto)
        ),
        control::Acao::DividirPainel {
            entrada: Some(texto),
            ..
        } => format!(
            "Um pedido externo quer dividir o painel e digitar `{}` seguido de Enter.",
            texto_resumido(texto)
        ),
        _ => "Um pedido externo pede uma ação que precisa de confirmação.".to_owned(),
    }
}

/// Deeplink recebido no boot (o `main` abre a janela com a URL no ambiente).
pub(super) fn deeplink_pendente() -> Option<String> {
    std::env::var("ARAPUA_DEEPLINK")
        .ok()
        .filter(|url| url.starts_with(control::deeplink::ESQUEMA))
}

/// Monta as variáveis da sessão a partir dos dados já resolvidos (testável sem GPUI).
///
/// `github` é a conta escolhida para o repositório: o token e a identidade vão **por ambiente**
/// para o processo da PTY, sem tocar no `gh auth switch` (que é global).
pub(super) fn ambiente_da_sessao(
    aba: u64,
    local: Option<(&Path, &Path)>,
    github: Option<&crate::github::Sessao>,
    socket: Option<&Path>,
    cli: Option<PathBuf>,
) -> Vec<(String, String)> {
    let mut envs = vec![
        ("ARAPUA_TAB_ID".to_owned(), aba.to_string()),
        ("ARAPUA_SURFACE_ID".to_owned(), aba.to_string()),
        // Todo o mundo que desenha imagem no terminal (superfile, yazi, chafa, o TUI do pi) só
        // usa o protocolo kitty gráfico quando reconhece o terminal pelo `TERM_PROGRAM`: eles não
        // perguntam antes. O emulador aqui é o libghostty-vt, então é essa a identidade — sem
        // este par, a prévia vira meia-bloco ou não aparece.
        ("TERM_PROGRAM".to_owned(), "ghostty".to_owned()),
        (
            "TERM_PROGRAM_VERSION".to_owned(),
            terminal::versao_do_emulador().to_owned(),
        ),
    ];

    if let Some((raiz, worktree)) = local {
        envs.push((
            "ARAPUA_REPO_ID".to_owned(),
            control::deeplink::codificar_id(raiz),
        ));
        envs.push((
            "ARAPUA_WORKTREE_ID".to_owned(),
            control::deeplink::codificar_id(worktree),
        ));
        envs.push((
            "ARAPUA_WORKTREE_PATH".to_owned(),
            worktree.display().to_string(),
        ));
        envs.push(("ARAPUA_ROOT_PATH".to_owned(), raiz.display().to_string()));
    }

    if let Some(sessao) = github {
        envs.push(("GH_TOKEN".to_owned(), sessao.token.clone()));
        if let Some(identidade) = &sessao.identidade {
            for chave in ["GIT_AUTHOR_NAME", "GIT_COMMITTER_NAME"] {
                envs.push(((*chave).to_owned(), identidade.nome.clone()));
            }
            for chave in ["GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL"] {
                envs.push(((*chave).to_owned(), identidade.email.clone()));
            }
        }
    }

    if let Some(socket) = socket {
        envs.push((
            "ARAPUA_SOCKET_PATH".to_owned(),
            socket.display().to_string(),
        ));
    }

    if let Some(cli) = cli {
        envs.push(("ARAPUA_CLI_PATH".to_owned(), cli.display().to_string()));
    }

    envs
}

#[cfg(test)]
mod tests {
    use super::{ambiente_da_sessao, atividade_do_grid};
    use std::path::{Path, PathBuf};

    #[test]
    fn atividade_do_grid_pega_as_ultimas_linhas_uteis() {
        let celula = |texto: char| terminal::Cell {
            text: terminal::Glyph::from(texto),
            width: terminal::CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs: terminal::Attributes::default(),
            link: None,
        };
        let linha = |texto: &str| std::rc::Rc::new(texto.chars().map(celula).collect::<Vec<_>>());
        let grid = terminal::Grid {
            lines: vec![
                linha(""),
                linha("rodando testes"),
                linha(""),
                linha("cargo test"),
            ],
            ..terminal::Grid::default()
        };

        assert_eq!(atividade_do_grid(&grid), "rodando testes ⏎ cargo test");
    }

    #[test]
    fn resumo_de_acao_externa_nao_quebra_o_dialogo() {
        let acao = control::Acao::EnviarTexto {
            aba: None,
            texto: format!("echo oi\n{}", "x".repeat(300)),
        };
        let resumo = super::resumo_da_acao(&acao);

        assert!(resumo.contains("echo oi x"), "quebrou a linha: {resumo}");
        assert!(
            resumo.ends_with("…` e pressionar Enter na aba focada."),
            "{resumo}"
        );
        assert!(resumo.chars().count() < 220, "resumo longo: {resumo}");
    }

    #[test]
    fn ambiente_leva_caminhos_percent_encoded() {
        let envs = ambiente_da_sessao(
            7,
            Some((
                Path::new("/home/ana/api"),
                Path::new("/home/ana/api/.worktrees/x"),
            )),
            None,
            Some(Path::new("/run/user/1000/arapua/pid-42")),
            Some(PathBuf::from("/usr/bin/arapua")),
        );

        let valor = |chave: &str| {
            envs.iter()
                .find(|(nome, _)| nome == chave)
                .map(|(_, valor)| valor.clone())
                .unwrap_or_else(|| panic!("faltou {chave}"))
        };

        assert_eq!(valor("ARAPUA_TAB_ID"), "7");
        assert_eq!(valor("ARAPUA_SURFACE_ID"), "7");
        assert_eq!(
            valor("ARAPUA_WORKTREE_ID"),
            "%2Fhome%2Fana%2Fapi%2F.worktrees%2Fx"
        );
        assert_eq!(valor("ARAPUA_WORKTREE_PATH"), "/home/ana/api/.worktrees/x");
        assert_eq!(valor("ARAPUA_REPO_ID"), "%2Fhome%2Fana%2Fapi");
        assert_eq!(valor("ARAPUA_ROOT_PATH"), "/home/ana/api");
        assert_eq!(valor("ARAPUA_SOCKET_PATH"), "/run/user/1000/arapua/pid-42");
        assert_eq!(valor("ARAPUA_CLI_PATH"), "/usr/bin/arapua");
    }

    #[test]
    fn sem_worktree_ou_socket_so_o_contexto_da_aba() {
        let envs = ambiente_da_sessao(3, None, None, None, None);

        assert_eq!(envs.len(), 4, "as da aba e o `TERM_PROGRAM`: {envs:?}");
        assert!(
            envs.iter()
                .all(|(chave, _)| chave.starts_with("ARAPUA_") || chave.starts_with("TERM_PROGRAM"))
        );
    }

    #[test]
    fn sessao_se_identifica_para_quem_desenha_imagem() {
        // superfile/yazi/chafa decidem o protocolo kitty gráfico pelo `TERM_PROGRAM`.
        let envs = ambiente_da_sessao(3, None, None, None, None);
        let valor = |chave: &str| {
            envs.iter()
                .find(|(nome, _)| nome == chave)
                .map(|(_, valor)| valor.clone())
                .unwrap_or_else(|| panic!("faltou {chave}"))
        };

        assert_eq!(valor("TERM_PROGRAM"), "ghostty");
        // A versão é a do emulador (é o que ele implementa), não a do arapua.
        assert_eq!(
            valor("TERM_PROGRAM_VERSION"),
            terminal::versao_do_emulador()
        );
        assert!(
            valor("TERM_PROGRAM_VERSION")
                .chars()
                .all(|caractere| caractere.is_ascii_digit() || caractere == '.'),
            "versão de terminal de verdade: {}",
            valor("TERM_PROGRAM_VERSION")
        );
    }

    #[test]
    fn ambiente_leva_a_conta_do_github_do_projeto() {
        let sessao = crate::github::Sessao {
            token: "gho_teste".to_owned(),
            identidade: Some(crate::github::Identidade {
                nome: "Ana Silva".to_owned(),
                email: "42+ana@users.noreply.github.com".to_owned(),
            }),
        };

        let envs = ambiente_da_sessao(3, None, Some(&sessao), None, None);
        let valor = |chave: &str| {
            envs.iter()
                .find(|(nome, _)| nome == chave)
                .map(|(_, valor)| valor.clone())
                .unwrap_or_else(|| panic!("faltou {chave}"))
        };

        assert_eq!(valor("GH_TOKEN"), "gho_teste");
        assert_eq!(valor("GIT_AUTHOR_NAME"), "Ana Silva");
        assert_eq!(valor("GIT_COMMITTER_NAME"), "Ana Silva");
        assert_eq!(valor("GIT_AUTHOR_EMAIL"), "42+ana@users.noreply.github.com");
        assert_eq!(
            valor("GIT_COMMITTER_EMAIL"),
            "42+ana@users.noreply.github.com"
        );
    }

    #[test]
    fn sem_identidade_so_o_token_entra() {
        let sessao = crate::github::Sessao {
            token: "gho_teste".to_owned(),
            identidade: None,
        };

        let envs = ambiente_da_sessao(3, None, Some(&sessao), None, None);

        assert!(envs.iter().any(|(chave, _)| chave == "GH_TOKEN"));
        assert!(
            !envs
                .iter()
                .any(|(chave, _)| chave.starts_with("GIT_AUTHOR")),
            "sem identidade o commit fica com o git config: {envs:?}"
        );
    }
}
