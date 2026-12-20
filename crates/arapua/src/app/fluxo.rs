//! Fluxo da Fase 9: checkpoints, broadcast, presets de agente e auto-arquivo.

use super::*;
use crate::ui::{
    broadcast::{
        self as broadcast_ui, Acao as AcaoBroadcast, Etapa, Resultado as ResultadoBroadcast,
    },
    checkpoints::{self as checkpoints_ui, Acao as AcaoCheckpoints, Item as ItemCheckpoint},
};

/// Resultado da avaliação assíncrona de uma worktree para auto-arquivo/prune.
#[derive(Debug, Clone)]
pub(super) struct AvaliacaoAuto {
    /// Worktree avaliada.
    pub id: WorktreeId,
    /// Dias desde o último commit (quando há commit).
    pub dias: Option<u64>,
    /// Branch já integrada na padrão.
    pub integrada: bool,
}

/// Alvo de broadcast com a aba que recebe o texto.
#[derive(Debug, Clone)]
pub(super) struct AlvoBroadcast {
    /// Aba alvo.
    pub tab: TabId,
    /// Rótulo exibido.
    pub rotulo: String,
}

/// Decisão pura do auto-arquivo/prune para uma worktree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcaoAutomatica {
    /// Nada a fazer agora.
    Nenhuma,
    /// Arquiva (preserva o layout e as abas).
    Arquivar,
    /// Abre a confirmação de apagar (nunca apaga sem o usuário confirmar).
    PerguntarApagar,
}

#[allow(clippy::too_many_arguments)]
fn decidir_auto(
    dias: Option<u64>,
    integrada: bool,
    arquivada: bool,
    principal: bool,
    fixa: bool,
    archive_days: u32,
    archive_merged: bool,
    prune_days: u32,
) -> AcaoAutomatica {
    if principal || fixa {
        return AcaoAutomatica::Nenhuma;
    }
    if !arquivada {
        let por_dias = archive_days > 0 && dias.is_some_and(|dias| dias >= u64::from(archive_days));
        let por_integrada = archive_merged && integrada;
        return if por_dias || por_integrada {
            AcaoAutomatica::Arquivar
        } else {
            AcaoAutomatica::Nenhuma
        };
    }
    if prune_days > 0 && dias.is_some_and(|dias| dias >= u64::from(prune_days)) {
        AcaoAutomatica::PerguntarApagar
    } else {
        AcaoAutomatica::Nenhuma
    }
}

impl Root {
    // ---- checkpoints -----------------------------------------------------

    fn escopo_da_worktree(&self, id: WorktreeId) -> Option<(PathBuf, String)> {
        let (_, worktree) = self.state.worktree_location(id)?;
        let caminho = worktree.path.clone();
        Some((caminho.clone(), git_repo::namespace_checkpoint(&caminho)))
    }

    /// Salva um checkpoint da worktree, sem interromper a operação em caso de falha.
    pub(super) fn checkpoint_antes_de(&mut self, tab: TabId) {
        let Some((caminho, escopo)) = self
            .worktree_da_aba(tab)
            .and_then(|id| self.escopo_da_worktree(id))
        else {
            return;
        };
        match git_repo::salvar_checkpoint(&caminho, &escopo) {
            Ok(cp) => crate::log_info!("checkpoint {} salvo em {}", cp.id, caminho.display()),
            Err(erro) => crate::log_warn!("checkpoint não salvo: {erro}"),
        }
    }

    /// Abre o overlay de checkpoints da worktree selecionada.
    pub(super) fn abrir_checkpoints(&mut self, cx: &mut Context<Self>) {
        let Some((caminho, escopo)) = self
            .state
            .selected_worktree
            .and_then(|id| self.escopo_da_worktree(id))
        else {
            self.state.last_error = Some("nenhuma worktree selecionada".to_owned());
            cx.notify();
            return;
        };
        let (itens, erro) = match git_repo::listar_checkpoints(&caminho, &escopo) {
            Ok(itens) => (itens, None),
            Err(erro) => (Vec::new(), Some(erro.to_string())),
        };
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Checkpoints {
            itens,
            selecao: 0,
            erro,
        });
        cx.notify();
    }

    /// Reabre a lista de checkpoints (usado ao cancelar a confirmação).
    pub(super) fn reabrir_checkpoints(&mut self, cx: &mut Context<Self>) {
        self.abrir_checkpoints(cx);
    }

    /// Teclado do overlay de checkpoints.
    pub(super) fn checkpoints_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::Checkpoints { itens, selecao, .. }) = self.overlay.clone() else {
            return;
        };
        match keystroke.key.as_str() {
            "escape" => self.close_overlay(cx),
            "enter" => {
                if let Some(cp) = itens.get(selecao) {
                    self.perguntar_restaurar_checkpoint(cp, cx);
                }
            }
            "d" => {
                if let Some(cp) = itens.get(selecao) {
                    self.perguntar_descartar_checkpoint(cp, cx);
                }
            }
            "n" => self.salvar_checkpoint_agora(cx),
            "up" | "down" | "home" | "end" => {
                if itens.is_empty() {
                    return;
                }
                let nova = match keystroke.key.as_str() {
                    "up" => selecao.saturating_sub(1),
                    "home" => 0,
                    "down" => (selecao + 1).min(itens.len() - 1),
                    _ => itens.len() - 1,
                };
                if let Some(Overlay::Checkpoints { selecao, .. }) = &mut self.overlay {
                    *selecao = nova;
                }
                cx.notify();
            }
            _ => {}
        }
    }

    fn salvar_checkpoint_agora(&mut self, cx: &mut Context<Self>) {
        let Some((caminho, escopo)) = self
            .state
            .selected_worktree
            .and_then(|id| self.escopo_da_worktree(id))
        else {
            return;
        };
        match git_repo::salvar_checkpoint(&caminho, &escopo) {
            Ok(cp) => {
                self.status_sucesso = Some((
                    format!("checkpoint {} salvo", cp.id),
                    Instant::now() + Duration::from_secs(4),
                ));
                if let Some(Overlay::Checkpoints {
                    itens,
                    selecao,
                    erro,
                }) = &mut self.overlay
                {
                    itens.insert(0, cp);
                    *selecao = 0;
                    *erro = None;
                }
            }
            Err(erro) => {
                if let Some(Overlay::Checkpoints {
                    erro: erro_atual, ..
                }) = &mut self.overlay
                {
                    *erro_atual = Some(erro.to_string());
                }
            }
        }
        cx.notify();
    }

    fn perguntar_restaurar_checkpoint(
        &mut self,
        cp: &git_repo::Checkpoint,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.state.selected_worktree else {
            return;
        };
        let Some((caminho, escopo)) = self.escopo_da_worktree(id) else {
            return;
        };
        self.confirm(Dialog::RestaurarCheckpoint {
            worktree: id,
            caminho,
            escopo,
            checkpoint: cp.id.clone(),
        });
        cx.notify();
    }

    fn perguntar_descartar_checkpoint(
        &mut self,
        cp: &git_repo::Checkpoint,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.state.selected_worktree else {
            return;
        };
        let Some((caminho, escopo)) = self.escopo_da_worktree(id) else {
            return;
        };
        self.confirm(Dialog::DescartarCheckpoint {
            worktree: id,
            caminho,
            escopo,
            checkpoint: cp.id.clone(),
        });
        cx.notify();
    }

    /// Confirmação de restaurar checkpoint (o resto do estado fica no diálogo).
    pub(super) fn confirmar_restaurar_checkpoint(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::RestaurarCheckpoint {
            worktree,
            caminho,
            escopo,
            checkpoint,
        }) = self.confirm_dialog()
        else {
            return;
        };
        if self.state.selected_worktree != Some(worktree) {
            self.overlay = None;
            cx.notify();
            return;
        }
        match git_repo::restaurar_checkpoint(&caminho, &escopo, &checkpoint) {
            Ok(()) => {
                self.status_sucesso = Some((
                    format!("checkpoint {checkpoint} restaurado"),
                    Instant::now() + Duration::from_secs(4),
                ));
                self.overlay = Some(Overlay::Checkpoints {
                    itens: git_repo::listar_checkpoints(&caminho, &escopo).unwrap_or_default(),
                    selecao: 0,
                    erro: None,
                });
            }
            Err(erro) => {
                self.overlay = Some(Overlay::Checkpoints {
                    itens: git_repo::listar_checkpoints(&caminho, &escopo).unwrap_or_default(),
                    selecao: 0,
                    erro: Some(erro.to_string()),
                });
            }
        }
        cx.notify();
    }

    /// Confirmação de descartar checkpoint.
    pub(super) fn confirmar_descartar_checkpoint(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::DescartarCheckpoint {
            worktree,
            caminho,
            escopo,
            checkpoint,
        }) = self.confirm_dialog()
        else {
            return;
        };
        let resultado = if self.state.selected_worktree == Some(worktree) {
            git_repo::descartar_checkpoint(&caminho, &escopo, &checkpoint)
                .map(|()| format!("checkpoint {checkpoint} descartado"))
                .map_err(|erro| erro.to_string())
        } else {
            Ok("checkpoint descartado".to_owned())
        };
        let (itens, erro) = match git_repo::listar_checkpoints(&caminho, &escopo) {
            Ok(itens) => (itens, resultado.err()),
            Err(erro) => (Vec::new(), Some(erro.to_string())),
        };
        self.overlay = Some(Overlay::Checkpoints {
            itens,
            selecao: 0,
            erro,
        });
        cx.notify();
    }

    /// Ações dos botões do overlay de checkpoints.
    pub(super) fn on_checkpoints_action(&mut self, acao: AcaoCheckpoints, cx: &mut Context<Self>) {
        let itens = match &self.overlay {
            Some(Overlay::Checkpoints { itens, .. }) => itens.clone(),
            _ => return,
        };
        match acao {
            AcaoCheckpoints::Restaurar(indice) => {
                if let Some(cp) = itens.get(indice) {
                    self.perguntar_restaurar_checkpoint(cp, cx);
                }
            }
            AcaoCheckpoints::Descartar(indice) => {
                if let Some(cp) = itens.get(indice) {
                    self.perguntar_descartar_checkpoint(cp, cx);
                }
            }
            AcaoCheckpoints::Salvar => self.salvar_checkpoint_agora(cx),
            AcaoCheckpoints::Fechar => self.close_overlay(cx),
        }
    }

    /// Desenha o overlay de checkpoints.
    pub(super) fn checkpoints_element(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let Some(Overlay::Checkpoints {
            itens,
            selecao,
            erro,
        }) = &self.overlay
        else {
            return None;
        };
        let nome = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map_or("—".to_owned(), |(_, w)| w.name.clone());
        let linhas: Vec<ItemCheckpoint> = itens
            .iter()
            .map(|cp| ItemCheckpoint {
                id: cp.id.clone(),
                commit: cp.commit.chars().take(8).collect(),
                quando: cp
                    .quando_unix
                    .map(unix_para_relativo)
                    .unwrap_or_else(|| "—".to_owned()),
            })
            .collect();
        let fraco = cx.weak_entity();
        let selecao = (*selecao).min(linhas.len().saturating_sub(1));
        Some(
            checkpoints_ui::checkpoints(
                palette,
                &nome,
                &linhas,
                selecao,
                erro.as_deref(),
                move |acao, _, cx| {
                    fraco
                        .update(cx, |root, cx| root.on_checkpoints_action(acao, cx))
                        .ok();
                },
            )
            .into_any_element(),
        )
    }

    // ---- broadcast -------------------------------------------------------

    /// Alvos vivos: abas com registro de agente, no escopo pedido.
    pub(super) fn alvos_broadcast(&self, todos: bool) -> Vec<AlvoBroadcast> {
        let mut alvos = Vec::new();
        let mut vistos = std::collections::HashSet::new();
        let ativo = self.state.selected_worktree;

        let layouts: Vec<(Option<WorktreeId>, &Layout)> = if todos {
            std::iter::once((ativo, &self.state.layout))
                .chain(
                    self.state
                        .layouts
                        .iter()
                        .map(|(id, layout)| (Some(*id), layout)),
                )
                .collect()
        } else {
            vec![(ativo, &self.state.layout)]
        };

        for (worktree, layout) in layouts {
            let nome_worktree = worktree
                .and_then(|id| self.state.worktree_location(id))
                .map_or(String::new(), |(_, worktree)| worktree.name.clone());
            for pane in layout.panes() {
                for tab in &pane.tabs {
                    if tab.agents.is_empty() || !vistos.insert(tab.id) {
                        continue;
                    }
                    let agentes: Vec<String> = tab
                        .agents
                        .iter()
                        .map(|a| {
                            if a.id.is_empty() {
                                "programa".to_owned()
                            } else {
                                a.id.clone()
                            }
                        })
                        .collect();
                    let agentes = agentes.join(", ");
                    let rotulo = if nome_worktree.is_empty() {
                        format!("{} · {agentes}", tab.title)
                    } else {
                        format!("{} / {} · {agentes}", nome_worktree, tab.title)
                    };
                    alvos.push(AlvoBroadcast {
                        tab: tab.id,
                        rotulo,
                    });
                }
            }
        }
        alvos
    }

    /// Abre o overlay de broadcast (texto vazio, etapa de edição).
    pub(super) fn abrir_broadcast(&mut self, todos: bool, cx: &mut Context<Self>) {
        let alvos = self.alvos_broadcast(todos);
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Broadcast {
            todos,
            texto: String::new(),
            etapa: Etapa::Editar,
            alvos,
            relatorio: Vec::new(),
        });
        self.caret = 0;
        cx.notify();
    }

    /// Envia o texto aos alvos vivos e devolve o relatório por alvo.
    pub(super) fn difundir_agora(&mut self, texto: &str, todos: bool) -> Vec<ResultadoBroadcast> {
        let alvos = self.alvos_broadcast(todos);
        let mut relatorio = Vec::new();
        for alvo in alvos {
            let erro_antes = self.state.last_error.clone();
            let enviado = if let Some(terminal) = self.terminal_for(alvo.tab) {
                terminal.paste(texto);
                terminal.write(b"\r");
                true
            } else {
                false
            };
            let motivo = if enviado {
                String::new()
            } else if let Some(erro) = &self.state.last_error
                && Some(erro) != erro_antes.as_ref()
            {
                erro.clone()
            } else {
                "terminal indisponível".to_owned()
            };
            relatorio.push(ResultadoBroadcast {
                alvo: alvo.rotulo,
                enviado,
                motivo,
            });
        }
        relatorio
    }

    /// Executa o broadcast a partir do CLI/deeplink (sem overlay).
    pub(super) fn executar_broadcast_externo(
        &mut self,
        texto: &str,
        todos: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if texto.trim().is_empty() {
            return Err("o broadcast precisa de um texto".to_owned());
        }
        let relatorio = self.difundir_agora(texto, todos);
        if relatorio.is_empty() {
            return Err("nenhum agente vivo no escopo".to_owned());
        }
        let enviados = relatorio.iter().filter(|r| r.enviado).count();
        if enviados == 0 {
            let falhas: Vec<String> = relatorio
                .iter()
                .map(|r| format!("{}: {}", r.alvo, r.motivo))
                .collect();
            return Err(format!("nenhum alvo recebeu: {}", falhas.join("; ")));
        }
        self.status_sucesso = Some((
            format!("broadcast enviado a {enviados} alvo(s)"),
            Instant::now() + Duration::from_secs(4),
        ));
        cx.notify();
        Ok(())
    }

    /// Teclado do overlay de broadcast.
    pub(super) fn broadcast_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::Broadcast {
            todos,
            texto,
            etapa,
            alvos,
            relatorio,
        }) = self.overlay.clone()
        else {
            return;
        };

        match etapa {
            Etapa::Editar => match keystroke.key.as_str() {
                "escape" => self.close_overlay(cx),
                "enter" => {
                    if !texto.trim().is_empty() {
                        self.overlay = Some(Overlay::Broadcast {
                            todos,
                            texto,
                            etapa: Etapa::Confirmar,
                            alvos,
                            relatorio,
                        });
                        cx.notify();
                    }
                }
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    if let Some(Overlay::Broadcast { texto, .. }) = &mut self.overlay {
                        match keystroke.key.as_str() {
                            "left" => texto::recuar(texto, caret),
                            "right" => texto::avancar(texto, caret),
                            "home" => *caret = 0,
                            "end" => *caret = usize::MAX,
                            _ => texto::apagar(texto, caret),
                        }
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada
                        && let Some(Overlay::Broadcast { texto, .. }) = &mut self.overlay
                    {
                        texto::inserir(texto, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            },
            Etapa::Confirmar => match keystroke.key.as_str() {
                "escape" => {
                    self.overlay = Some(Overlay::Broadcast {
                        todos,
                        texto,
                        etapa: Etapa::Editar,
                        alvos,
                        relatorio,
                    });
                    cx.notify();
                }
                "enter" => {
                    let relato = self.difundir_agora(&texto, todos);
                    let enviados = relato.iter().filter(|r| r.enviado).count();
                    if enviados > 0 {
                        self.status_sucesso = Some((
                            format!("broadcast enviado a {enviados} alvo(s)"),
                            Instant::now() + Duration::from_secs(4),
                        ));
                    }
                    self.overlay = Some(Overlay::Broadcast {
                        todos,
                        texto,
                        etapa: Etapa::Relatorio,
                        alvos,
                        relatorio: relato,
                    });
                    cx.notify();
                }
                _ => {}
            },
            Etapa::Relatorio => {
                if matches!(keystroke.key.as_str(), "escape" | "enter") {
                    self.overlay = None;
                    cx.notify();
                }
            }
        }
    }

    /// Ações dos botões do overlay de broadcast.
    pub(super) fn on_broadcast_action(&mut self, acao: AcaoBroadcast, cx: &mut Context<Self>) {
        let Some(Overlay::Broadcast {
            todos,
            texto,
            etapa,
            alvos,
            relatorio,
        }) = self.overlay.clone()
        else {
            return;
        };
        match acao {
            AcaoBroadcast::Voltar => {
                let nova = match etapa {
                    Etapa::Editar => {
                        self.overlay = None;
                        cx.notify();
                        return;
                    }
                    _ => Etapa::Editar,
                };
                self.overlay = Some(Overlay::Broadcast {
                    todos,
                    texto,
                    etapa: nova,
                    alvos,
                    relatorio,
                });
                cx.notify();
            }
            AcaoBroadcast::Confirmar => {
                if !texto.trim().is_empty() {
                    self.overlay = Some(Overlay::Broadcast {
                        todos,
                        texto,
                        etapa: Etapa::Confirmar,
                        alvos,
                        relatorio,
                    });
                }
                cx.notify();
            }
            AcaoBroadcast::Enviar => {
                let relato = self.difundir_agora(&texto, todos);
                self.overlay = Some(Overlay::Broadcast {
                    todos,
                    texto,
                    etapa: Etapa::Relatorio,
                    alvos,
                    relatorio: relato,
                });
                cx.notify();
            }
            AcaoBroadcast::Fechar => {
                self.overlay = None;
                cx.notify();
            }
        }
    }

    /// Desenha o overlay de broadcast.
    pub(super) fn broadcast_element(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let Some(Overlay::Broadcast {
            todos,
            texto,
            etapa,
            alvos,
            relatorio,
        }) = &self.overlay
        else {
            return None;
        };
        let rotulos: Vec<String> = alvos.iter().map(|a| a.rotulo.clone()).collect();
        let escopo = if *todos {
            "todos os projetos"
        } else {
            "worktree ativa"
        };
        let props = broadcast_ui::Props {
            escopo,
            texto,
            etapa: *etapa,
            alvos: &rotulos,
            relatorio,
            cursor: self.blink_on,
            caret: self.caret,
        };
        let fraco = cx.weak_entity();
        Some(
            broadcast_ui::broadcast(palette, props, move |acao, _, cx| {
                fraco
                    .update(cx, |root, cx| root.on_broadcast_action(acao, cx))
                    .ok();
            })
            .into_any_element(),
        )
    }

    // ---- presets de agente ----------------------------------------------

    /// Agente preferido: o configurado (se instalado), senão o primeiro instalado.
    pub(super) fn preset_de_agente_escolhido(&self) -> Option<&'static str> {
        let instalados = presets_de_agente();
        if let Some(preferido) = self.settings.default_agent.as_deref()
            && let Some(agente) = instalados.iter().copied().find(|nome| *nome == preferido)
        {
            return Some(agente);
        }
        instalados.into_iter().next()
    }

    /// Abre um agente instalado numa aba nova, usando o caminho de sessão/hook existente.
    pub(super) fn abrir_agente(&mut self, agente: &'static str, cx: &mut Context<Self>) {
        let Some(pane) = self.state.focused else {
            return;
        };
        self.notificacoes_popover = None;
        self.overlay = None;
        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.focused_tab() else {
            return;
        };
        self.dispatch(
            Event::SetTabTitle {
                tab,
                title: agente.to_owned(),
            },
            cx,
        );
        self.abrir_agente_na_aba(tab, agente, String::new(), cx);
    }

    // ---- auto-arquivo/prune ---------------------------------------------

    /// Verifica periodicamente worktrees sem atividade e aplica a política configurada.
    pub(super) fn atender_auto_arquivo(&mut self, cx: &mut Context<Self>) {
        if self.settings.auto_archive_days == 0
            && !self.settings.auto_archive_merged
            && self.settings.auto_prune_days == 0
        {
            return;
        }

        if let Some(rx) = &self.auto_arquivo_rx {
            match rx.try_recv() {
                Ok(avaliacoes) => {
                    self.auto_arquivo_rx = None;
                    self.aplicar_avaliacao_auto(avaliacoes, cx);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.auto_arquivo_rx = None;
                }
            }
            return;
        }

        let agora = Instant::now();
        if self.auto_arquivo_due.is_some_and(|quando| quando > agora) {
            return;
        }
        self.auto_arquivo_due = Some(agora + Duration::from_secs(60));

        let mut jobs = Vec::new();
        for repo in &self.state.repositories {
            if repo.kind != RepoKind::Git {
                continue;
            }
            for worktree in &repo.worktrees {
                if worktree.is_main || worktree.pinned {
                    continue;
                }
                jobs.push((
                    worktree.id,
                    worktree.path.clone(),
                    worktree.branch.clone(),
                    worktree.archived,
                ));
            }
        }
        if jobs.is_empty() {
            return;
        }
        let calcular_integrada =
            self.settings.auto_archive_merged || self.settings.auto_prune_days > 0;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let agora_unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64);
            let mut avaliacoes = Vec::new();
            for (id, caminho, branch, arquivada) in jobs {
                let dias = git_repo::ultimo_commit_unix(&caminho)
                    .ok()
                    .flatten()
                    .map(|quando| (agora_unix - quando).max(0) as u64 / 86_400);
                let integrada = calcular_integrada
                    && !arquivada
                    && branch
                        .as_deref()
                        .is_some_and(|b| git_repo::branch_integrada(&caminho, b).unwrap_or(false));
                avaliacoes.push(AvaliacaoAuto {
                    id,
                    dias,
                    integrada,
                });
            }
            tx.send(avaliacoes).ok();
        });
        self.auto_arquivo_rx = Some(rx);
    }

    fn aplicar_avaliacao_auto(&mut self, avaliacoes: Vec<AvaliacaoAuto>, cx: &mut Context<Self>) {
        let mut abriu_dialogo = false;
        for avaliacao in avaliacoes {
            let Some((_, worktree)) = self.state.worktree_location(avaliacao.id) else {
                continue;
            };
            let decisao = decidir_auto(
                avaliacao.dias,
                avaliacao.integrada,
                worktree.archived,
                worktree.is_main,
                worktree.pinned,
                self.settings.auto_archive_days,
                self.settings.auto_archive_merged,
                self.settings.auto_prune_days,
            );
            match decisao {
                AcaoAutomatica::Nenhuma => {}
                AcaoAutomatica::Arquivar => {
                    self.dispatch(
                        Event::SetArchived {
                            worktree: avaliacao.id,
                            archived: true,
                        },
                        cx,
                    );
                }
                AcaoAutomatica::PerguntarApagar => {
                    if !self.auto_prune_sugeridos.contains(&avaliacao.id)
                        && !abriu_dialogo
                        && self.janela_ativa
                        && self.overlay.is_none()
                        && !self.dialogo_em_andamento()
                    {
                        self.auto_prune_sugeridos.insert(avaliacao.id);
                        self.ask_delete(avaliacao.id, cx);
                        abriu_dialogo = true;
                    }
                }
            }
        }
    }
}

/// Converte segundos Unix em rótulo relativo curto, para checkpoints.
fn unix_para_relativo(unix: i64) -> String {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(unix, |d| d.as_secs() as i64);
    let segundos = (agora - unix).max(0);
    if segundos < 60 {
        "agora".to_owned()
    } else if segundos < 3600 {
        format!("{} min", segundos / 60)
    } else if segundos < 86_400 {
        format!("{} h", segundos / 3600)
    } else {
        format!("{} d", segundos / 86_400)
    }
}

#[cfg(test)]
mod fase9_auto_tests {
    use super::{AcaoAutomatica, decidir_auto};

    #[test]
    fn auto_arquivo_respeita_limite_integracao_e_pin() {
        assert_eq!(
            decidir_auto(Some(15), false, false, false, false, 14, false, 0),
            AcaoAutomatica::Arquivar
        );
        assert_eq!(
            decidir_auto(Some(3), false, false, false, false, 14, false, 0),
            AcaoAutomatica::Nenhuma
        );
        assert_eq!(
            decidir_auto(None, true, false, false, false, 0, true, 0),
            AcaoAutomatica::Arquivar
        );
        assert_eq!(
            decidir_auto(Some(99), true, false, true, false, 7, true, 30),
            AcaoAutomatica::Nenhuma,
            "worktree principal nunca é arquivada"
        );
        assert_eq!(
            decidir_auto(Some(99), true, false, false, true, 7, true, 30),
            AcaoAutomatica::Nenhuma,
            "worktree fixada nunca é arquivada"
        );
    }

    #[test]
    fn prune_so_pergunta_para_arquivada_e_nunca_apaga_sozinho() {
        assert_eq!(
            decidir_auto(Some(40), false, false, false, false, 7, false, 30),
            AcaoAutomatica::Arquivar,
            "ativa arquiva, não pergunta apagar"
        );
        assert_eq!(
            decidir_auto(Some(40), false, true, false, false, 7, false, 30),
            AcaoAutomatica::PerguntarApagar
        );
        assert_eq!(
            decidir_auto(Some(10), false, true, false, false, 7, false, 30),
            AcaoAutomatica::Nenhuma
        );
    }
}
