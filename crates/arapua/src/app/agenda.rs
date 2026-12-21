//! Agendamentos simples (`T735`): fila persistida, disparo por horário ou falha de script.

use super::*;
use crate::ui::settings::{AgendaAlvoRow, AgendaProjetoRow, AgendamentoRow};
use core_state::agenda::{AcaoAgenda, Agendamento, Gatilho};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQUENCIA: AtomicU64 = AtomicU64::new(0);

/// Qual select da tela de agenda está aberto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) enum SeletorAgenda {
    /// Nenhum select aberto.
    #[default]
    Fechado,
    /// Lista de projetos aberta.
    Projeto,
    /// Lista de worktrees do projeto aberta.
    Worktree,
}

/// Dados de um agendamento pedido pelo CLI/MCP.
pub(super) struct NovoAgendamento {
    /// Worktree onde a ação roda.
    pub worktree: PathBuf,
    /// Rótulo opcional.
    pub nome: Option<String>,
    /// Id do script (exclusivo com `prompt`).
    pub script: Option<String>,
    /// Prompt enviado ao agente padrão (exclusivo com `script`).
    pub prompt: Option<String>,
    /// Atraso em segundos (obrigatório sem `apos_falha`).
    pub atraso_segundos: Option<u64>,
    /// Dispara após falha de script do projeto.
    pub apos_falha: bool,
}

fn unix_agora() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duracao| duracao.as_secs() as i64)
}

/// Instante Unix de `atraso_segundos` a partir de agora, recusando overflow em vez de truncar.
fn horario_daqui(atraso_segundos: u64) -> Result<i64, String> {
    let atraso = i64::try_from(atraso_segundos).map_err(|_| "atraso grande demais".to_owned())?;
    unix_agora()
        .checked_add(atraso)
        .ok_or_else(|| "atraso grande demais".to_owned())
}

fn resumo_quando(gatilho: &Gatilho, agora: i64) -> String {
    match gatilho {
        Gatilho::AposFalha => "após falha de script".to_owned(),
        Gatilho::Horario { unix } => {
            let restante = (*unix - agora).max(0) as u64;
            if restante == 0 {
                "agora".to_owned()
            } else if restante < 60 {
                format!("em {restante} s")
            } else if restante < 3600 {
                format!("em {} min", restante / 60)
            } else if restante < 86_400 {
                format!("em {} h", restante / 3600)
            } else {
                format!("em {} d", restante / 86_400)
            }
        }
    }
}

impl Root {
    /// Projeto atual da agenda: o escolhido no primeiro select, senão o da worktree da sidebar.
    fn projeto_da_agenda(&self) -> Option<&core_state::Repository> {
        if let Some(caminho) = &self.agenda_projeto
            && let Some(repo) = self
                .state
                .repositories
                .iter()
                .find(|repo| &repo.path == caminho)
        {
            return Some(repo);
        }
        self.state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo)
    }

    /// Worktree escolhida nos selects da agenda (ou a selecionada na sidebar).
    pub(super) fn worktree_da_agenda(&self) -> Option<WorktreeId> {
        if let Some(caminho) = &self.agenda_alvo
            && let Some(id) = self
                .state
                .repositories
                .iter()
                .flat_map(|repo| repo.worktrees.iter())
                .find(|worktree| &worktree.path == caminho)
                .map(|worktree| worktree.id)
        {
            return Some(id);
        }
        if let Some(repo) = self.agenda_projeto.as_ref().and_then(|caminho| {
            self.state
                .repositories
                .iter()
                .find(|repo| &repo.path == caminho)
        }) {
            return repo
                .worktrees
                .iter()
                .find(|worktree| worktree.is_main)
                .or_else(|| repo.worktrees.first())
                .map(|worktree| worktree.id);
        }
        self.state.selected_worktree
    }

    /// Projetos abertos para o primeiro select da agenda.
    pub(super) fn agenda_projetos_da_tela(&self) -> Vec<AgendaProjetoRow> {
        let atual = self.projeto_da_agenda().map(|repo| repo.path.clone());
        self.state
            .repositories
            .iter()
            .map(|repo| AgendaProjetoRow {
                caminho: repo.path.clone(),
                nome: repo.name.clone(),
                worktrees: repo.worktrees.len(),
                selecionado: atual.as_ref() == Some(&repo.path),
            })
            .collect()
    }

    /// Worktrees do projeto atual para o segundo select da agenda.
    pub(super) fn agenda_alvos_da_tela(&self) -> Vec<AgendaAlvoRow> {
        let selecionado = self.worktree_da_agenda();
        let Some(repo) = self.projeto_da_agenda() else {
            return Vec::new();
        };
        repo.worktrees
            .iter()
            .map(|worktree| AgendaAlvoRow {
                caminho: worktree.path.clone(),
                projeto: repo.name.clone(),
                worktree: worktree.name.clone(),
                branch: worktree.branch.clone(),
                principal: worktree.is_main,
                arquivada: worktree.archived,
                selecionado: selecionado == Some(worktree.id),
            })
            .collect()
    }

    /// Rótulo do primeiro select (projeto).
    pub(super) fn agenda_projeto_rotulo(&self) -> String {
        self.projeto_da_agenda().map_or_else(
            || "selecione o projeto…".to_owned(),
            |repo| repo.name.clone(),
        )
    }

    /// Rótulo do segundo select (worktree/branch).
    pub(super) fn agenda_worktree_rotulo(&self) -> String {
        let Some(repo) = self.projeto_da_agenda() else {
            return "selecione o projeto…".to_owned();
        };
        let Some(id) = self.worktree_da_agenda() else {
            return "branch padrão".to_owned();
        };
        let Some((dono, worktree)) = self.state.worktree_location(id) else {
            return "branch padrão".to_owned();
        };
        if dono.id != repo.id {
            return "branch padrão".to_owned();
        }
        if worktree.is_main {
            worktree.branch.as_deref().map_or_else(
                || "branch padrão".to_owned(),
                |branch| format!("branch padrão · {branch}"),
            )
        } else {
            let branch = worktree
                .branch
                .as_deref()
                .map(|branch| format!(" · {branch}"))
                .unwrap_or_default();
            format!("{}{branch}", worktree.name)
        }
    }

    /// O segundo select só habilita quando o projeto tem mais de uma worktree (além da padrão).
    pub(super) fn agenda_worktree_habilitado(&self) -> bool {
        self.projeto_da_agenda()
            .is_some_and(|repo| repo.worktrees.len() > 1)
    }

    /// Abre/fecha o select de projeto.
    pub(super) fn abrir_select_projeto(&mut self, cx: &mut Context<Self>) {
        self.agenda_select_aberto = if self.agenda_select_aberto == SeletorAgenda::Projeto {
            SeletorAgenda::Fechado
        } else {
            SeletorAgenda::Projeto
        };
        cx.notify();
    }

    /// Abre/fecha o select de worktree (travado quando só existe a branch padrão).
    pub(super) fn abrir_select_worktree(&mut self, cx: &mut Context<Self>) {
        if !self.agenda_worktree_habilitado() {
            return;
        }
        self.agenda_select_aberto = if self.agenda_select_aberto == SeletorAgenda::Worktree {
            SeletorAgenda::Fechado
        } else {
            SeletorAgenda::Worktree
        };
        cx.notify();
    }

    /// Escolhe o projeto; com uma worktree só (branch padrão), seleciona-a direto.
    pub(super) fn selecionar_projeto_agenda(&mut self, caminho: PathBuf, cx: &mut Context<Self>) {
        let Some(repo) = self
            .state
            .repositories
            .iter()
            .find(|repo| repo.path == caminho)
        else {
            return;
        };
        self.agenda_projeto = Some(repo.path.clone());
        self.agenda_alvo = repo
            .worktrees
            .iter()
            .find(|worktree| worktree.is_main)
            .or_else(|| repo.worktrees.first())
            .map(|worktree| worktree.path.clone());
        self.agenda_select_aberto = SeletorAgenda::Fechado;
        cx.notify();
    }

    /// Escolhe a worktree do projeto atual no segundo select.
    pub(super) fn selecionar_worktree_agenda(&mut self, caminho: PathBuf, cx: &mut Context<Self>) {
        let Some((repo, worktree)) = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter().map(move |worktree| (repo, worktree)))
            .find(|(_, worktree)| worktree.path == caminho)
        else {
            return;
        };
        self.agenda_projeto = Some(repo.path.clone());
        self.agenda_alvo = Some(worktree.path.clone());
        self.agenda_select_aberto = SeletorAgenda::Fechado;
        cx.notify();
    }

    /// Valida e grava um agendamento; devolve o id criado.
    fn adicionar_agendamento(
        &mut self,
        projeto: PathBuf,
        worktree: PathBuf,
        nome: Option<String>,
        acao: AcaoAgenda,
        gatilho: Gatilho,
    ) -> String {
        let agora = unix_agora();
        let id = format!("ag-{agora}-{}", SEQUENCIA.fetch_add(1, Ordering::Relaxed));
        let nome = nome
            .map(|valor| valor.trim().to_owned())
            .filter(|valor| !valor.is_empty())
            .unwrap_or_else(|| match &acao {
                AcaoAgenda::Script { script } => format!("script: {script}"),
                AcaoAgenda::Prompt { texto, .. } => {
                    let curto: String = texto.chars().take(42).collect();
                    format!("prompt: {curto}")
                }
            });
        self.agenda.itens.push(Agendamento {
            id: id.clone(),
            nome,
            projeto,
            worktree,
            acao,
            gatilho,
            criado: agora,
        });
        self.salvar_agenda();
        id
    }

    /// Scripts efetivos de um repositório lidos do disco (para validar agenda de outra worktree).
    fn scripts_do_repo(&self, raiz: &Path) -> Vec<core_state::script::Efetivo> {
        let repo = persistence::scripts::carregar(raiz)
            .map(|lido| lido.scripts)
            .unwrap_or_default();
        let globais = persistence::scripts::carregar_globais()
            .map(|lido| lido.scripts)
            .unwrap_or_default();
        core_state::script::efetivos(&repo, &globais)
    }

    /// Cria um agendamento vindo do CLI/MCP (`arapua agenda add`).
    pub(super) fn agendar_externo(
        &mut self,
        pedido: NovoAgendamento,
        cx: &mut Context<Self>,
    ) -> Result<Option<u64>, String> {
        let id_worktree = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|candidata| candidata.path.as_path() == pedido.worktree.as_path())
            .map(|worktree| worktree.id)
            .ok_or_else(|| format!("worktree desconhecida: {}", pedido.worktree.display()))?;
        let Some((projeto, caminho)) = self
            .state
            .worktree_location(id_worktree)
            .map(|(repo, wt)| (repo.path.clone(), wt.path.clone()))
        else {
            return Err(format!(
                "worktree desconhecida: {}",
                pedido.worktree.display()
            ));
        };
        let script = pedido.script.filter(|valor| !valor.trim().is_empty());
        let prompt = pedido.prompt.filter(|valor| !valor.trim().is_empty());
        if script.is_some() == prompt.is_some() {
            return Err("informe --script <id> ou --prompt <texto> (só um)".to_owned());
        }
        let acao = if let Some(script) = script {
            if !self
                .scripts_do_repo(&projeto)
                .iter()
                .any(|efetivo| efetivo.script.id == script)
            {
                return Err(format!("script `{script}` não existe neste repositório"));
            }
            AcaoAgenda::Script { script }
        } else {
            AcaoAgenda::Prompt {
                texto: prompt.expect("prompt validado"),
                agente: None,
            }
        };
        let gatilho = if pedido.apos_falha {
            Gatilho::AposFalha
        } else {
            let atraso = pedido
                .atraso_segundos
                .filter(|segundos| *segundos > 0)
                .ok_or_else(|| "informe --after <tempo> ou --on-failure".to_owned())?;
            Gatilho::Horario {
                unix: horario_daqui(atraso)?,
            }
        };
        let id = self.adicionar_agendamento(projeto, caminho, pedido.nome, acao, gatilho);
        self.status_sucesso = Some((
            format!("agendamento {id} adicionado à fila"),
            Instant::now() + Duration::from_secs(3),
        ));
        cx.notify();
        Ok(None)
    }

    /// Cancela um agendamento pelo CLI/MCP.
    pub(super) fn cancelar_agendamento_externo(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Result<Option<u64>, String> {
        if !core_state::agenda::remover(&mut self.agenda.itens, id) {
            return Err(format!("agendamento não encontrado: {id}"));
        }
        self.salvar_agenda();
        cx.notify();
        Ok(None)
    }

    /// Lista para a consulta `agenda` do socket/CLI/MCP.
    pub(super) fn agenda_para_consulta(&self) -> Vec<control::AgendaInfo> {
        core_state::agenda::em_ordem(&self.agenda.itens)
            .into_iter()
            .filter_map(|indice| self.agenda.itens.get(indice))
            .map(|item| control::AgendaInfo {
                id: item.id.clone(),
                nome: item.nome.clone(),
                worktree: control::deeplink::codificar_id(&item.worktree),
                acao: match &item.acao {
                    AcaoAgenda::Script { script } => format!("script:{script}"),
                    AcaoAgenda::Prompt { texto, .. } => {
                        let curto: String = texto.chars().take(120).collect();
                        format!("prompt:{curto}")
                    }
                },
                quando: match item.gatilho {
                    Gatilho::Horario { unix } => unix.to_string(),
                    Gatilho::AposFalha => "falha".to_owned(),
                },
            })
            .collect()
    }

    /// Linhas da tela de Configurações → agenda.
    pub(super) fn agendamentos_da_tela(&self) -> Vec<AgendamentoRow> {
        let agora = unix_agora();
        core_state::agenda::em_ordem(&self.agenda.itens)
            .into_iter()
            .filter_map(|indice| self.agenda.itens.get(indice))
            .map(|item| {
                let acao = match &item.acao {
                    AcaoAgenda::Script { script } => format!("script {script}"),
                    AcaoAgenda::Prompt { texto, .. } => {
                        let curto: String = texto.chars().take(42).collect();
                        format!("prompt: {curto}")
                    }
                };
                let worktree = item
                    .worktree
                    .file_name()
                    .and_then(|nome| nome.to_str())
                    .map_or_else(|| item.worktree.display().to_string(), str::to_owned);
                AgendamentoRow {
                    id: item.id.clone(),
                    titulo: item.nome.clone(),
                    detalhe: format!("{acao} · {worktree}"),
                    quando: resumo_quando(&item.gatilho, agora),
                }
            })
            .collect()
    }

    /// Carrega a fila do disco (chamado no boot).
    pub(super) fn carregar_agenda() -> persistence::agenda::Agenda {
        let (agenda, aviso) = persistence::agenda::Agenda::carregar();
        if let Some(aviso) = aviso {
            crate::log_warn!("{aviso}");
        }
        agenda
    }

    fn salvar_agenda(&self) {
        let agenda = self.agenda.clone();
        let erros = self.gravador.envio_erro();
        self.gravador.enviar(move || {
            if let Err(erro) = agenda.salvar() {
                crate::log_warn!("agenda.json não foi gravado: {erro}");
                let _ = erros.send(format!("não deu para salvar a agenda: {erro}"));
            }
        });
    }

    /// Verifica horários vencidos uma vez por segundo.
    pub(super) fn atender_agenda(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self.agenda_due.is_some_and(|quando| quando > agora) {
            return;
        }
        self.agenda_due = Some(agora + Duration::from_secs(1));
        let unix = unix_agora();
        for id in core_state::agenda::vencidos(&self.agenda.itens, unix) {
            self.disparar_agendamento(&id, cx);
        }
    }

    /// Dispara (`drain`) os agendamentos ligados a falha de script do projeto.
    pub(super) fn disparar_agenda_falha(&mut self, projeto: &Path, cx: &mut Context<Self>) {
        for id in core_state::agenda::por_falha(&self.agenda.itens, projeto) {
            self.disparar_agendamento(&id, cx);
        }
    }

    /// Cria o agendamento descrito no formulário de Configurações → agenda.
    pub(super) fn criar_agendamento(&mut self, cx: &mut Context<Self>) {
        let alvo = self.agenda_draft.trim().to_owned();
        if alvo.is_empty() {
            self.state.last_error = Some(if self.agenda_tipo_prompt {
                "agendamento: digite o prompt".to_owned()
            } else {
                "agendamento: digite o id do script".to_owned()
            });
            cx.notify();
            return;
        }
        let Some(worktree_id) = self.worktree_da_agenda() else {
            self.state.last_error =
                Some("agendamento: selecione um projeto/worktree primeiro".to_owned());
            cx.notify();
            return;
        };
        let Some((projeto, worktree)) = self
            .state
            .worktree_location(worktree_id)
            .map(|(repo, wt)| (repo.path.clone(), wt.path.clone()))
        else {
            return;
        };

        let (acao, nome) = if self.agenda_tipo_prompt {
            let curto: String = alvo.chars().take(42).collect();
            (
                AcaoAgenda::Prompt {
                    texto: alvo.clone(),
                    agente: None,
                },
                format!("prompt: {curto}"),
            )
        } else {
            if !self
                .scripts_do_repo(&projeto)
                .iter()
                .any(|efetivo| efetivo.script.id == alvo)
            {
                self.state.last_error = Some(format!(
                    "agendamento: script `{alvo}` não existe nesta worktree"
                ));
                cx.notify();
                return;
            }
            (
                AcaoAgenda::Script {
                    script: alvo.clone(),
                },
                format!("script: {alvo}"),
            )
        };

        let gatilho = if self.agenda_gatilho_falha {
            Gatilho::AposFalha
        } else {
            match horario_daqui(self.agenda_atraso) {
                Ok(unix) => Gatilho::Horario { unix },
                Err(erro) => {
                    self.state.last_error = Some(format!("agendamento: {erro}"));
                    cx.notify();
                    return;
                }
            }
        };
        let id = self.adicionar_agendamento(projeto, worktree, Some(nome), acao, gatilho);
        self.agenda_draft.clear();
        self.agenda_editando = false;
        self.status_sucesso = Some((
            format!("agendamento {id} adicionado à fila"),
            Instant::now() + Duration::from_secs(3),
        ));
        cx.notify();
    }

    /// Cancela um agendamento pendente.
    pub(super) fn cancelar_agendamento(&mut self, id: &str, cx: &mut Context<Self>) {
        if core_state::agenda::remover(&mut self.agenda.itens, id) {
            self.salvar_agenda();
            self.status_sucesso = Some((
                format!("agendamento {id} cancelado"),
                Instant::now() + Duration::from_secs(3),
            ));
        }
        cx.notify();
    }

    /// Tira o agendamento da fila e executa a ação na worktree dele.
    pub(super) fn disparar_agendamento(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(item) = self.agenda.itens.iter().find(|item| item.id == id).cloned() else {
            return;
        };
        let worktree = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == item.worktree)
            .map(|worktree| worktree.id);
        // O item sai da fila nos dois caminhos para não repetir o erro a cada segundo.
        core_state::agenda::remover(&mut self.agenda.itens, id);
        self.salvar_agenda();
        let Some(worktree) = worktree else {
            self.state.last_error = Some(format!(
                "agendamento {}: worktree {} não está aberta",
                item.id,
                item.worktree.display()
            ));
            cx.notify();
            return;
        };
        if self.state.selected_worktree != Some(worktree) {
            self.dispatch(Event::SelectWorktree(worktree), cx);
        }
        let Some(pane) = self.state.focused.or_else(|| {
            self.state
                .layout
                .panes()
                .into_iter()
                .next()
                .map(|pane| pane.id)
        }) else {
            return;
        };
        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let titulo: String = item.nome.chars().take(48).collect();
        self.dispatch(Event::SetTabTitle { tab, title: titulo }, cx);

        match item.acao {
            AcaoAgenda::Script { script } => {
                let Some(raiz) = self
                    .state
                    .worktree_location(worktree)
                    .map(|(repo, _)| repo.path.clone())
                else {
                    return;
                };
                let repo = persistence::scripts::carregar(&raiz)
                    .map(|lido| lido.scripts)
                    .unwrap_or_default();
                let globais = persistence::scripts::carregar_globais()
                    .map(|lido| lido.scripts)
                    .unwrap_or_default();
                let efetivo = core_state::script::efetivos(&repo, &globais)
                    .into_iter()
                    .find(|efetivo| efetivo.script.id == script);
                if let Some(efetivo) = efetivo {
                    if let Err(erro) = self.abrir_script(tab, &efetivo.script, efetivo.escopo) {
                        self.state.last_error =
                            Some(format!("agendamento: script não abriu: {erro}"));
                    }
                } else {
                    self.state.last_error =
                        Some(format!("agendamento: script `{script}` não existe"));
                }
            }
            AcaoAgenda::Prompt { texto, agente } => {
                let presets = presets_de_agente();
                let escolhido = agente
                    .as_deref()
                    .and_then(|nome| presets.iter().copied().find(|preset| *preset == nome))
                    .or_else(|| self.preset_de_agente_escolhido());
                if let Some(agente) = escolhido {
                    self.dispatch(
                        Event::SetTabTitle {
                            tab,
                            title: agente.to_owned(),
                        },
                        cx,
                    );
                    self.abrir_agente_na_aba(tab, agente, texto, cx);
                } else {
                    self.state.last_error =
                        Some("agendamento: nenhum agente instalado para o prompt".to_owned());
                }
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::horario_daqui;

    #[test]
    fn atraso_grande_e_recusado() {
        assert!(horario_daqui(u64::MAX).is_err());
        assert!(horario_daqui(60).is_ok());
    }
}
