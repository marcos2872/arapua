//! Eventos e o `update` puro.

use std::path::PathBuf;
use std::time::Instant;

use crate::{
    Command, State,
    agente::{self, EventoPresenca, Presenca, Status},
    id::{PaneId, RepoId, TabId, WorktreeId},
    layout::{Axis, Direction, Layout, Restauracao, Retomada, Tab},
    notificacoes::{Fonte, Notificacao, osc9_e_conemu},
    repo::{RepoKind, Repository, Worktree, WorktreeEntry},
    script::{self, Efetivo},
};

/// Tudo o que pode acontecer com o estado. Cada mutação é um evento nomeado com payload
/// (`specs/001-arapua/01-conceitos-e-arquitetura.md` §6).
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Nova aba no painel (e seleciona).
    NewTab(PaneId),
    /// Fecha a aba; se era a última, o painel fica vazio.
    CloseTab(TabId),
    /// Seleciona a aba.
    SelectTab(TabId),
    /// Divide o painel, criando um painel novo com uma aba.
    SplitPane(PaneId, Axis),
    /// Dá foco ao painel.
    FocusPane(PaneId),
    /// Move o foco para o próximo painel (ou o anterior).
    CycleFocus(Direction),
    /// Vai para a próxima aba (ou a anterior) do painel focado.
    CycleTab(Direction),
    /// Ajusta a razão do split do painel (`delta` positivo engorda o primeiro lado).
    AdjustSplit {
        /// Painel de referência.
        pane: PaneId,
        /// Variação da razão (ex.: 0.05).
        delta: f32,
    },
    /// Título reportado pela aba (OSC 0/2 do terminal, ou leitor passivo de sessão dormente).
    SetTabTitle {
        /// Aba que reportou.
        tab: TabId,
        /// Título novo; vazio é ignorado.
        title: String,
    },
    /// Define o comando de retomada da aba sem passar pela presença (abrir conversa indexada).
    SetTabRetomada {
        /// Aba alvo.
        tab: TabId,
        /// Comando validado que reabre a conversa.
        retomada: Option<Retomada>,
    },
    /// Diretório do shell (`OSC 7`): é onde a aba reabre depois de reiniciar a máquina.
    DiretorioDaAba {
        /// Aba que reportou.
        tab: TabId,
        /// Caminho absoluto.
        caminho: String,
    },
    /// Restaura um layout vindo do disco (boot do app).
    Restore(Restauracao),
    /// Abre um repositório ou pasta (o `kind` já foi classificado por quem chamou).
    OpenRepository { path: PathBuf, kind: RepoKind },
    /// Worktrees lidas do git para um repositório.
    WorktreesLoaded {
        repository: RepoId,
        entries: Vec<WorktreeEntry>,
    },
    /// A leitura das worktrees (git) falhou.
    WorktreesLoadFailed(String),
    /// Seleciona a worktree.
    SelectWorktree(WorktreeId),
    /// Fixa ou solta a worktree do topo da sidebar.
    TogglePin(WorktreeId),
    /// Arquiva ou desarquiva a worktree.
    SetArchived {
        /// Worktree alvo.
        worktree: WorktreeId,
        /// Novo estado.
        archived: bool,
    },
    /// A branch em checkout da worktree mudou (o shell dela rodou `git checkout`).
    WorktreeBranch {
        /// Worktree alvo.
        worktree: WorktreeId,
        /// Branch nova; `None` = HEAD destacado.
        branch: Option<String>,
    },
    /// Recolhe ou expande a seção do repositório na sidebar.
    ToggleCollapsed(RepoId),
    /// Aplica o colapso lembrado de `routes.json`: só os caminhos em `open` abrem; o resto entra
    /// colapsado. Roda depois de os repositórios do arquivo estarem na lista (no fim do boot).
    RestoreCollapsed {
        /// Caminhos que estavam descolapsados.
        open: Vec<PathBuf>,
    },
    /// Cria uma worktree com a branch pedida, a partir da ref base.
    CreateWorktree {
        /// Repositório dono.
        repository: RepoId,
        /// Branch nova (nome escolhido pelo usuário).
        branch: String,
        /// Diretório para a worktree nova (calculado por quem chamou).
        path: PathBuf,
        /// Ref base.
        base: String,
    },
    /// A criação da worktree falhou.
    WorktreeCreateFailed {
        /// Repositório dono.
        repository: RepoId,
        /// Mensagem do git.
        message: String,
    },
    /// Apaga a worktree (o chamador confirma antes).
    DeleteWorktree(WorktreeId),
    /// O git falhou ao apagar a worktree.
    WorktreeDeleteFailed(String),
    /// Relê as worktrees de todos os repositórios.
    ReloadWorktrees,
    /// Tira o repositório do app (unlink). Nada acontece no disco.
    RemoveRepository(RepoId),
    /// Presença de agente vinda do `OSC 3008` (`03` §5.2).
    PresencaDeAgente {
        /// Superfície que recebeu o sinal.
        tab: TabId,
        /// Id do agente.
        agente: String,
        /// Evento reportado.
        evento: EventoPresenca,
        /// Pid do agente, quando o hook rodou no mesmo host.
        pid: Option<u32>,
        /// `end=` no fio: o agente saiu.
        fim: bool,
        /// `retomar=` no fio: comando que reabre a conversa depois de um reboot.
        retomar: Option<String>,
        /// A superfície está focada e visível: não vira notificação nem acende o badge (FR-033).
        silenciar: bool,
        /// Relógio de quem chamou.
        agora: Instant,
    },
    /// Status de programa vindo do `OSC 7501`.
    StatusDePrograma {
        /// Superfície que recebeu o sinal.
        tab: TabId,
        /// Estado reportado.
        status: Status,
        /// A superfície está focada e visível: atualiza o badge e não notifica (FR-033).
        silenciar: bool,
    },
    /// `OSC 133`: o shell terminou o comando; encerra `working`/`blocked` do `7501`.
    AvisoDeComando {
        /// Superfície que recebeu o sinal.
        tab: TabId,
    },
    /// Presença inferida sem hook/OSC (processo em primeiro plano, título e tela).
    PresencaDeProcesso {
        /// Superfície observada.
        tab: TabId,
        /// Agente detectado; `None` limpa os registros de fallback da aba.
        detectado: Option<agente::Detectado>,
    },
    /// Resultado do sweep de liveness: os pids que existem.
    AgentesVivos {
        /// Pids vivos do sistema.
        vivos: Vec<u32>,
        /// Pids que foram efetivamente perguntados ao sistema.
        perguntados: Vec<u32>,
    },
    /// Notificação direta (sino).
    Notificar {
        /// Superfície que emitiu.
        tab: TabId,
        /// Título.
        titulo: String,
        /// Corpo.
        corpo: String,
        /// Canal.
        fonte: Fonte,
        /// A superfície está focada e visível: não entra no histórico (FR-033).
        silenciar: bool,
        /// Relógio de quem chamou.
        agora: Instant,
    },
    /// `OSC 9` do programa: fica segurado esperando o notify rico do mesmo evento.
    Osc9 {
        /// Superfície que emitiu.
        tab: TabId,
        /// Texto do programa.
        texto: String,
        /// A superfície está focada e visível: não entra no histórico (FR-033).
        silenciar: bool,
        /// Relógio de quem chamou.
        agora: Instant,
    },
    /// Notify rico (`OSC 3008` com `kind=notify`).
    NotificacaoRica {
        /// Superfície que emitiu.
        tab: TabId,
        /// Agente que notificou (vai como marca na lista).
        agente: String,
        /// Título.
        titulo: String,
        /// Corpo.
        corpo: String,
        /// A superfície está focada e visível: não entra no histórico (FR-033).
        silenciar: bool,
        /// Relógio de quem chamou.
        agora: Instant,
    },
    /// As notificações seguradas que já venceram.
    LiberarPendentes {
        /// Relógio de quem chamou.
        agora: Instant,
        /// Superfície focada e visível: o que venceu para ela é descartado (FR-033).
        silenciada: Option<TabId>,
    },
    /// Marca notificações como lidas (`None` = todas).
    MarcarNotificacoesLidas {
        /// Worktree filtrada.
        worktree: Option<WorktreeId>,
    },
    /// Tira uma notificação do histórico.
    RemoverNotificacao(u64),
    /// Vai para a notificação não lida mais recente (FR-034).
    IrParaNaoLida,
    /// Vai para a superfície de uma notificação (clique no popover).
    AbrirNotificacao(u64),
    /// Marca uma notificação como lida (linha do inspetor).
    MarcarNotificacaoLida(u64),
    /// Leva a tela para uma superfície (aba e worktree), marcando-a como vista.
    FocarSuperficie {
        /// Aba alvo.
        tab: TabId,
        /// Worktree dona, quando conhecida.
        worktree: Option<WorktreeId>,
    },
    /// Marca um item da fila de atenção como lido sem sair da tela.
    MarcarAtencaoLida {
        /// Superfície do item.
        tab: TabId,
        /// Agente do item; `None` marca a superfície inteira.
        agente: Option<String>,
    },
    /// Scripts efetivos do repositório da worktree ativa (`03` §4.1).
    ScriptsLoaded {
        /// Repositório consultado.
        repository: RepoId,
        /// Lista já mesclada (repo + globais).
        scripts: Vec<Efetivo>,
    },
    /// Roda um script da worktree ativa numa aba própria.
    RunScript(String),
    /// Roda o `setup` do repositório ao criar uma worktree (`03` §4.1).
    RunSetup(WorktreeId),
}

/// Aplica um evento e devolve os comandos de I/O a executar.
pub fn update(state: &mut State, event: Event) -> Vec<Command> {
    let antes = assinatura(state);
    let mut commands = aplicar(state, event);

    // Qualquer evento que mude o layout pede a gravação, sem lista de exceções para esquecer de
    // atualizar: quem decide é a comparação do estado.
    if assinatura(state) != antes {
        commands.push(Command::SaveState);
    }

    commands
}

fn aplicar(state: &mut State, event: Event) -> Vec<Command> {
    let mut commands = Vec::new();

    match event {
        Event::NewTab(pane) => {
            let next_number = state
                .layout
                .pane(pane)
                .map_or(1, |existing| existing.tabs.len() + 1);
            let tab = state.new_tab(format!("terminal {next_number}"));
            if let Some(pane) = state.layout.pane_mut(pane) {
                pane.push(tab);
                state.focused = Some(pane.id);
            }
        }
        Event::CloseTab(tab) => {
            // A aba pode estar no layout ativo ou guardada noutra worktree: quem fecha por id
            // (CLI, notificação, palette) alcança as duas.
            let dono = if state.layout.pane_of_tab(tab).is_some() {
                None
            } else {
                match state
                    .layouts
                    .iter()
                    .find(|(_, layout)| layout.pane_of_tab(tab).is_some())
                {
                    Some((worktree, _)) => Some(*worktree),
                    None => return Vec::new(),
                }
            };

            let pane_id = match dono {
                Some(worktree) => state
                    .layouts
                    .get(&worktree)
                    .and_then(|layout| layout.pane_of_tab(tab))
                    .map(|pane| pane.id),
                None => state.layout.pane_of_tab(tab).map(|pane| pane.id),
            };
            let Some(pane_id) = pane_id else {
                return Vec::new();
            };

            state.notificacoes.remover_aba(tab);

            // Painel sem abas com irmão na tela: some com a divisão e o foco vai para o vizinho.
            // Painel único pode ficar vazio (estado válido, `01` §4). Só o layout ativo mexe no
            // foco global; um layout guardado é consertado para quando voltar à tela.
            let proximo = {
                let layout = match dono {
                    Some(worktree) => match state.layouts.get_mut(&worktree) {
                        Some(layout) => layout,
                        None => return Vec::new(),
                    },
                    None => &mut state.layout,
                };

                if let Some(pane) = layout.pane_mut(pane_id) {
                    pane.remove(tab);
                }
                let empty = layout.pane(pane_id).is_none_or(|pane| pane.tabs.is_empty());

                if empty && layout.panes().len() > 1 {
                    let mut order: Vec<PaneId> = layout.panes().iter().map(|p| p.id).collect();
                    let index = order.iter().position(|id| *id == pane_id).unwrap_or(0);
                    order.remove(index);

                    if let Some(novo) = layout.without_pane(pane_id) {
                        *layout = novo;
                    }

                    order
                        .get(index.saturating_sub(1))
                        .or_else(|| order.first())
                        .copied()
                } else {
                    None
                }
            };
            if dono.is_none()
                && let Some(proximo) = proximo
            {
                state.focused = Some(proximo);
            }
        }
        Event::SelectTab(tab) => {
            if let Some(pane) = state
                .layout
                .panes()
                .into_iter()
                .find(|pane| pane.tabs.iter().any(|t| t.id == tab))
                .map(|pane| pane.id)
                && let Some(pane) = state.layout.pane_mut(pane)
            {
                pane.selected = Some(tab);
                state.focused = Some(pane.id);
            }

            entrar_na_superficie(state, tab);
        }
        Event::SplitPane(target, axis) => {
            let pane_id = state.new_pane_id();
            let tab = state.new_tab("terminal 1");
            let new_pane = crate::layout::Pane::with_tab(pane_id, tab);

            if state.layout.split(target, axis, new_pane) {
                state.focused = Some(pane_id);
            }
        }
        Event::FocusPane(pane) => {
            if let Some(painel) = state.layout.pane(pane) {
                state.focused = Some(pane);
                if let Some(tab) = painel.selected {
                    entrar_na_superficie(state, tab);
                }
            }
        }
        Event::OpenRepository { path, kind } => {
            // Abrir o mesmo caminho de novo é idempotente: só relê as worktrees.
            if let Some(existing) = state.repositories.iter().find(|repo| repo.path == path) {
                return vec![
                    Command::LoadWorktrees {
                        repository: existing.id,
                        path,
                    },
                    Command::LoadScripts {
                        repository: existing.id,
                        raiz: existing.path.clone(),
                    },
                ];
            }

            let id = RepoId::new(state.next_id());
            state.repositories.push(Repository {
                id,
                name: Repository::name_from_path(&path),
                path: path.clone(),
                kind,
                worktrees: Vec::new(),
                collapsed: false,
            });

            return vec![
                Command::LoadWorktrees {
                    repository: id,
                    path: path.clone(),
                },
                Command::LoadScripts {
                    repository: id,
                    raiz: path,
                },
            ];
        }
        Event::WorktreesLoaded {
            repository,
            entries,
        } => {
            let Some(index) = state
                .repositories
                .iter()
                .position(|repo| repo.id == repository)
            else {
                return Vec::new();
            };

            // O id da worktree é a chave do layout (`State::layouts`): recarregar não pode
            // trocá-lo, senão a worktree perde as abas e as sessões ficam sem dono. Só entrada
            // nova (caminho que ainda não estava na lista) ganha id novo.
            let anteriores = state.repositories[index].worktrees.clone();
            let worktrees: Vec<Worktree> = entries
                .into_iter()
                .map(
                    |entry| match anteriores.iter().find(|antiga| antiga.path == entry.path) {
                        Some(antiga) => Worktree {
                            name: entry.name,
                            branch: entry.branch,
                            is_main: entry.is_main,
                            ..antiga.clone()
                        },
                        None => Worktree {
                            id: WorktreeId::new(state.next_id()),
                            name: entry.name,
                            path: entry.path,
                            branch: entry.branch,
                            is_main: entry.is_main,
                            pinned: false,
                            archived: false,
                        },
                    },
                )
                .collect();

            // Worktree que sumiu (apagada do disco ou pelo diálogo) leva o layout junto: sem
            // isso a aba continua viva no daemon e no mapa, sem linha na sidebar que a alcance.
            let removidas: Vec<WorktreeId> = anteriores
                .iter()
                .filter(|antiga| !worktrees.iter().any(|nova| nova.id == antiga.id))
                .map(|antiga| antiga.id)
                .collect();
            for id in &removidas {
                state.layouts.remove(id);
                state.notificacoes.remover_worktree(*id);
            }

            state.repositories[index].worktrees = worktrees;

            // A worktree que estava na tela sumiu: o layout dela foi descartado e o foco vai
            // para a primeira que sobrou (a principal, na prática).
            if state
                .selected_worktree
                .is_some_and(|id| removidas.contains(&id))
            {
                state.selected_worktree = None;
                match state.repositories[index]
                    .worktrees
                    .first()
                    .map(|worktree| worktree.id)
                {
                    Some(first) => state.select_worktree(first),
                    None => {
                        state.layout = state.fresh_layout();
                        state.focused = state.layout.panes().first().map(|pane| pane.id);
                    }
                }
            }

            if state.selected_worktree.is_none()
                && let Some(first) = state.repositories[index]
                    .worktrees
                    .first()
                    .map(|worktree| worktree.id)
            {
                state.select_worktree(first);
            }

            // A worktree na tela pode ser deste repositório: os comandos do botão `Run` são os
            // dela (`03` §4.1). Sem isso o botão ficaria com a lista de outro projeto.
            let selecionada_aqui = state.selected_worktree.is_some_and(|id| {
                state.repositories[index]
                    .worktrees
                    .iter()
                    .any(|worktree| worktree.id == id)
            });
            if selecionada_aqui {
                let repo = &state.repositories[index];
                commands.push(Command::LoadScripts {
                    repository: repo.id,
                    raiz: repo.path.clone(),
                });
            }
        }
        Event::TogglePin(id) => {
            if let Some(worktree) = state.worktree_mut(id) {
                worktree.pinned = !worktree.pinned;
            }
        }
        Event::SetArchived { worktree, archived } => {
            if let Some(found) = state.worktree_mut(worktree) {
                found.archived = archived;
            }
        }
        Event::WorktreeBranch { worktree, branch } => {
            if let Some(found) = state.worktree_mut(worktree) {
                found.branch = branch;
            }
        }
        Event::ToggleCollapsed(repository) => {
            if let Some(repo) = state
                .repositories
                .iter_mut()
                .find(|repo| repo.id == repository)
            {
                repo.collapsed = !repo.collapsed;
            }
        }
        Event::RestoreCollapsed { open } => {
            // Por caminho, não por `RepoId`: o id é do processo. Caminho que sumiu do disco não
            // casa com repositório nenhum e é descartado sem aviso.
            for repo in &mut state.repositories {
                repo.collapsed = !open.contains(&repo.path);
            }
        }
        Event::CreateWorktree {
            repository,
            branch,
            path,
            base,
        } => {
            let Some(repo) = state.repositories.iter().find(|repo| repo.id == repository) else {
                return Vec::new();
            };

            if repo.kind != RepoKind::Git {
                state.last_error = Some("só repositórios git aceitam worktree".to_owned());
                return Vec::new();
            }

            if branch.trim().is_empty() {
                state.last_error = Some("a branch precisa de um nome".to_owned());
                return Vec::new();
            }

            return vec![Command::CreateWorktree {
                repository,
                root: repo.path.clone(),
                branch,
                path,
                base,
            }];
        }
        Event::WorktreeCreateFailed {
            repository: _,
            message,
        } => {
            state.last_error = Some(message);
        }
        Event::WorktreesLoadFailed(message) => {
            state.last_error = Some(message);
        }
        Event::DeleteWorktree(id) => {
            let Some((root, path, branch, kind)) =
                state.worktree_location(id).map(|(repo, worktree)| {
                    (
                        repo.path.clone(),
                        worktree.path.clone(),
                        worktree.branch.clone(),
                        repo.kind,
                    )
                })
            else {
                return Vec::new();
            };

            if kind != RepoKind::Git {
                // Pasta comum: apagar a "worktree" é só sair do app (`03` §1.3).
                if let Some(repo) = state.worktree_location(id).map(|(repo, _)| repo.id) {
                    remove_repository(state, repo, &mut commands);
                }
                return commands;
            }

            return vec![Command::RemoveWorktree { root, path, branch }];
        }
        Event::WorktreeDeleteFailed(message) => {
            state.last_error = Some(message);
        }
        Event::MarcarNotificacaoLida(id) => {
            state.notificacoes.marcar_lida(id);
        }
        Event::ScriptsLoaded {
            repository,
            scripts,
        } => {
            // Só vale a lista do repositório da worktree na tela: a leitura de outro repo pode
            // chegar depois e não pode roubar o menu.
            let da_ativa = state.selected_worktree.is_some_and(|id| {
                state
                    .repositories
                    .iter()
                    .any(|repo| repo.id == repository && repo.worktrees.iter().any(|w| w.id == id))
            });

            if da_ativa {
                state.scripts = scripts;
            }
        }
        Event::RunScript(id) => {
            let Some(efetivo) = state
                .scripts
                .iter()
                .find(|efetivo| efetivo.script.id == id)
                .cloned()
            else {
                return Vec::new();
            };

            return rodar_script(state, efetivo);
        }
        Event::RunSetup(worktree) => {
            if state.selected_worktree != Some(worktree) {
                return Vec::new();
            }

            let Some(efetivo) = script::setup(&state.scripts).cloned() else {
                return Vec::new();
            };

            return rodar_script(state, efetivo);
        }
        Event::RemoveRepository(id) => {
            remove_repository(state, id, &mut commands);
        }
        Event::ReloadWorktrees => {
            state.last_error = None;
            return state
                .repositories
                .iter()
                .map(|repo| Command::LoadWorktrees {
                    repository: repo.id,
                    path: repo.path.clone(),
                })
                .collect();
        }
        Event::SelectWorktree(id) => {
            let exists = state
                .repositories
                .iter()
                .any(|repo| repo.worktrees.iter().any(|worktree| worktree.id == id));
            if exists {
                trocar_de_worktree(state, id, &mut commands);
                // As abas visíveis da worktree nova já estão na tela: as notificações delas também.
                let visiveis: Vec<TabId> = state
                    .layout
                    .panes()
                    .into_iter()
                    .filter_map(|pane| pane.selected)
                    .collect();
                for tab in visiveis {
                    entrar_na_superficie(state, tab);
                }
            }
        }
        Event::SetTabTitle { tab, title } => {
            let title = title.trim().to_owned();
            if title.is_empty() {
                return Vec::new();
            }

            // A aba pode estar numa worktree que não está na tela: o título do leitor passivo
            // chega para qualquer aba do estado, não só para a ativa.
            for layout in std::iter::once(&mut state.layout).chain(state.layouts.values_mut()) {
                let Some(pane) = layout
                    .panes()
                    .into_iter()
                    .find(|pane| pane.tabs.iter().any(|existing| existing.id == tab))
                    .map(|pane| pane.id)
                else {
                    continue;
                };

                if let Some(existing) = layout
                    .pane_mut(pane)
                    .and_then(|pane| pane.tabs.iter_mut().find(|existing| existing.id == tab))
                {
                    existing.title = title;
                }
                break;
            }
        }
        Event::SetTabRetomada { tab, retomada } => {
            if let Some(alvo) = tab_mut(state, tab) {
                alvo.retomada = retomada;
            }
        }
        Event::DiretorioDaAba { tab, caminho } => {
            if !caminho.starts_with('/') {
                return Vec::new();
            }
            if let Some(alvo) = tab_mut(state, tab) {
                alvo.cwd = Some(caminho);
            }
        }
        Event::Restore(restauracao) => {
            // Registro ruim é descartado, o resto do arquivo fica (`04` §5.8).
            if !restauracao.layout.ids_validos() {
                state.last_error = Some("layout gravado inválido; usando o layout novo".to_owned());
            } else {
                let mut layout = restauracao.layout;
                layout.normalizar();
                layout.sanear_agentes();
                let maior = layout.maior_id();
                let foco = restauracao
                    .foco
                    .filter(|id| layout.pane(*id).is_some())
                    .or_else(|| layout.panes().first().map(|pane| pane.id));

                match restauracao.worktree {
                    // Layout de worktree ativa mora em `State::layout`, não no mapa: senão a
                    // restauração guardaria o layout certo no lugar que ninguém desenha.
                    Some(worktree) if state.selected_worktree == Some(worktree) => {
                        state.layout = layout;
                        state.focused = foco;
                    }
                    Some(worktree) => {
                        state.layouts.insert(worktree, layout);
                    }
                    None if state.selected_worktree.is_none() => {
                        state.layout = layout;
                        state.focused = foco;
                    }
                    None => {}
                }

                state.avancar_para(maior);
            }
        }
        Event::AdjustSplit { pane, delta } => {
            state.layout.adjust_split_for(pane, delta);
        }
        Event::CycleTab(direction) => {
            let focused = state.focused;
            let mut escolhida = None;
            if let Some(pane) = focused.and_then(|id| state.layout.pane_mut(id))
                && pane.tabs.len() > 1
            {
                let current = pane.selected_index().unwrap_or(0);
                let next = match direction {
                    Direction::Next => (current + 1) % pane.tabs.len(),
                    Direction::Previous => (current + pane.tabs.len() - 1) % pane.tabs.len(),
                };
                pane.selected = Some(pane.tabs[next].id);
                escolhida = pane.selected;
            }

            if let Some(tab) = escolhida {
                entrar_na_superficie(state, tab);
            }
        }
        Event::CycleFocus(direction) => {
            let from = state
                .focused
                .or_else(|| state.layout.panes().first().map(|pane| pane.id));

            if let Some(from) = from
                && let Some(next) = state.layout.cycle_pane(from, direction)
            {
                state.focused = Some(next);
                if let Some(tab) = state.layout.pane(next).and_then(|pane| pane.selected) {
                    entrar_na_superficie(state, tab);
                }
            }
        }
        Event::PresencaDeAgente {
            tab,
            agente: id,
            evento,
            pid,
            fim,
            retomar,
            silenciar,
            agora,
        } => {
            let sinal = agente::Sinal::Presenca {
                agente: id.clone(),
                evento,
                pid,
                fim,
                retomar: retomar.clone(),
            };

            let pedindo = tab_mut(state, tab).map(|alvo| {
                let pedindo = agente::aplicar(&mut alvo.agents, &sinal);

                // Agente novo na mesma aba: a retomada do anterior não vale mais.
                if alvo.retomada.as_ref().is_some_and(|r| r.agente != id) {
                    alvo.retomada = None;
                }

                // Agente saiu: nada a retomar. Agente mandou o comando: é este que o boot roda.
                if fim || evento == EventoPresenca::SessionEnd {
                    alvo.retomada = None;
                } else if let Some(comando) = retomar {
                    alvo.retomada = Some(Retomada {
                        agente: id.clone(),
                        comando,
                    });
                }

                // Superfície na tela: o pedido já foi visto, então o badge não acende (FR-033).
                if silenciar {
                    agente::reconhecer(alvo.agents.iter_mut());
                }

                pedindo
            });

            // Presença que pede você (ou terminou) também é notificação (FR-031). Ela entra no
            // mesmo carrinho do `OSC 9`: o notify rico do mesmo evento chega logo atrás e
            // substitui; se o rico se perder, fica pelo menos o aviso de presença.
            if !silenciar && let Some(Some(estado)) = pedindo {
                let texto = match estado {
                    Presenca::Concluido => "terminou o turno",
                    Presenca::Erro => "programa com erro",
                    _ => "aguardando você",
                };
                state
                    .notificacoes
                    .segurar(tab, Some(&id), texto, Fonte::Presenca, agora);
            }
        }
        Event::StatusDePrograma {
            tab,
            status,
            silenciar,
        } => {
            let Some(alvo) = tab_mut(state, tab) else {
                return Vec::new();
            };

            let Some(estado) = agente::aplicar_status(&mut alvo.agents, status) else {
                return Vec::new();
            };

            if silenciar {
                // A superfície está na tela: o estado continua guardado, mas o badge não pode
                // ficar pedindo atenção de quem já está olhando (FR-033).
                agente::reconhecer(alvo.agents.iter_mut());
                return Vec::new();
            }

            let agora = Instant::now();
            if !state.notificacoes.liberar_7501(tab, agora) {
                return Vec::new();
            }

            let (titulo, corpo) = mensagem_do_status(estado);
            notificar(state, tab, None, titulo, corpo, Fonte::Presenca, agora);
        }
        Event::AvisoDeComando { tab } => {
            if let Some(alvo) = tab_mut(state, tab) {
                agente::aplicar_status(&mut alvo.agents, Status::Limpar);
            }
        }
        Event::PresencaDeProcesso { tab, detectado } => {
            if let Some(alvo) = tab_mut(state, tab) {
                agente::aplicar_fallback(&mut alvo.agents, detectado.as_ref());
            }
        }
        Event::AgentesVivos { vivos, perguntados } => {
            for layout in std::iter::once(&mut state.layout).chain(state.layouts.values_mut()) {
                para_cada_aba(layout, &mut |tab| {
                    agente::varrer(&mut tab.agents, &perguntados, |pid| vivos.contains(&pid));
                });
            }
        }
        Event::Notificar {
            tab,
            titulo,
            corpo,
            fonte,
            silenciar,
            agora,
        } => {
            if silenciar {
                return Vec::new();
            }

            notificar(state, tab, None, &titulo, &corpo, fonte, agora);
        }
        Event::Osc9 {
            tab,
            texto,
            silenciar,
            agora,
        } => {
            if silenciar || texto.trim().is_empty() || osc9_e_conemu(&texto) {
                return Vec::new();
            }

            state
                .notificacoes
                .segurar(tab, None, &texto, Fonte::Osc9, agora);
        }
        Event::NotificacaoRica {
            tab,
            agente,
            titulo,
            corpo,
            silenciar,
            agora,
        } => {
            // O carrinho é sobre deduplicação, não sobre barulho: o rico cancela o `OSC 9` do
            // mesmo evento mesmo com o histórico silenciado (FR-032).
            state.notificacoes.rica(tab, agora);

            if !silenciar {
                let titulo = agente::titulo_da_notificacao(&agente, &titulo);
                notificar(
                    state,
                    tab,
                    Some(&agente),
                    &titulo,
                    &corpo,
                    Fonte::Rico,
                    agora,
                );
            }
        }
        Event::LiberarPendentes { agora, silenciada } => {
            for pendente in state.notificacoes.vencidas(agora) {
                // Superfície que está na frente agora, ou aba que não existe mais (worktree
                // apagada com `OSC 9` preso): não vira notificação.
                if Some(pendente.tab) == silenciada || !state.tem_aba(pendente.tab) {
                    continue;
                }
                notificar(
                    state,
                    pendente.tab,
                    pendente.agente.as_deref(),
                    &pendente.texto,
                    "",
                    pendente.fonte,
                    agora,
                );
            }
        }
        Event::MarcarNotificacoesLidas { worktree } => {
            state.notificacoes.marcar_lidas(worktree);
        }
        Event::RemoverNotificacao(id) => {
            state.notificacoes.remover(id);
        }
        Event::IrParaNaoLida => {
            if let Some(alvo) = state.notificacoes.ultima_nao_lida().cloned() {
                ir_para(state, &alvo, &mut commands);
            }
        }
        Event::AbrirNotificacao(id) => {
            if let Some(alvo) = state
                .notificacoes
                .itens()
                .iter()
                .find(|item| item.id == id)
                .cloned()
            {
                ir_para(state, &alvo, &mut commands);
            }
        }
        Event::FocarSuperficie { tab, worktree } => {
            if !state.tem_aba(tab) {
                state.last_error = Some("aquela superfície não existe mais".to_owned());
                return commands;
            }
            let dono = worktree.or_else(|| state.worktree_of_tab(tab));
            if let Some(dono) = dono
                && state.worktree_location(dono).is_some()
                && state.selected_worktree != Some(dono)
            {
                trocar_de_worktree(state, dono, &mut commands);
            }
            let pane = state
                .layout
                .panes()
                .into_iter()
                .find_map(|pane| pane.tabs.iter().any(|aba| aba.id == tab).then_some(pane.id));
            if let Some(pane) = pane {
                if let Some(painel) = state.layout.pane_mut(pane) {
                    painel.selected = Some(tab);
                }
                state.focused = Some(pane);
                entrar_na_superficie(state, tab);
            }
        }
        Event::MarcarAtencaoLida { tab, agente } => {
            state
                .notificacoes
                .marcar_lida_de_superficie(tab, agente.as_deref());
            if let Some(alvo) = tab_mut(state, tab) {
                if let Some(nome) = agente {
                    for registro in alvo.agents.iter_mut().filter(|a| a.id == nome) {
                        registro.reconhecido = true;
                    }
                } else {
                    agente::reconhecer(alvo.agents.iter_mut());
                }
            }
        }
    }

    commands
}

/// Notificação numa superfície, com a worktree resolvida na hora do evento.
fn notificar(
    state: &mut State,
    tab: TabId,
    agente: Option<&str>,
    titulo: &str,
    corpo: &str,
    fonte: Fonte,
    agora: Instant,
) {
    let worktree = state.worktree_of_tab(tab);
    state
        .notificacoes
        .inserir(tab, worktree, agente, titulo, corpo, fonte, agora);
}

/// Título e corpo de uma notificação derivada de `OSC 7501` (`03` §6.2).
fn mensagem_do_status(estado: Presenca) -> (&'static str, &'static str) {
    match estado {
        Presenca::Aguardando => ("aguardando você", "o programa está esperando uma resposta"),
        Presenca::Erro => ("programa com erro", "o último comando falhou"),
        _ => ("programa terminou", ""),
    }
}

/// Seleciona a worktree e a aba de uma notificação.
fn ir_para(state: &mut State, alvo: &Notificacao, commands: &mut Vec<Command>) {
    if !state.tem_aba(alvo.tab) {
        state.last_error = Some("a superfície daquela notificação não existe mais".to_owned());
        return;
    }

    if let Some(worktree) = alvo.worktree
        && state.worktree_location(worktree).is_some()
    {
        trocar_de_worktree(state, worktree, commands);
    }

    let foco = state.layout.panes().into_iter().find_map(|pane| {
        pane.tabs
            .iter()
            .any(|tab| tab.id == alvo.tab)
            .then_some(pane.id)
    });

    if let Some(pane) = foco {
        if let Some(painel) = state.layout.pane_mut(pane) {
            painel.selected = Some(alvo.tab);
        }
        state.focused = Some(pane);
    }

    // Entrar na superfície marca tudo o que ela notificou como visto (a marca e o ponto somem).
    entrar_na_superficie(state, alvo.tab);
}

/// Aba pelo id, em qualquer layout.
fn tab_mut(state: &mut State, id: TabId) -> Option<&mut Tab> {
    for layout in std::iter::once(&mut state.layout).chain(state.layouts.values_mut()) {
        let foco = layout
            .panes()
            .into_iter()
            .find_map(|pane| pane.tabs.iter().any(|tab| tab.id == id).then_some(pane.id));

        if let Some(pane) = foco {
            return layout
                .pane_mut(pane)
                .and_then(|pane| pane.tabs.iter_mut().find(|tab| tab.id == id));
        }
    }

    None
}

/// Cria a aba do script no painel focado e devolve o comando que sobe a PTY.
fn rodar_script(state: &mut State, efetivo: Efetivo) -> Vec<Command> {
    let Some(focused) = state.focused else {
        return Vec::new();
    };

    let tab = state.new_tab(efetivo.script.nome.clone());
    let id = tab.id;
    if let Some(pane) = state.layout.pane_mut(focused) {
        pane.push(tab);
        state.focused = Some(pane.id);
    } else {
        return Vec::new();
    }

    vec![Command::RunScript {
        tab: id,
        script: efetivo.script,
        escopo: efetivo.escopo,
    }]
}

/// A superfície foi para a tela (aba escolhida, painel focado, worktree selecionada): o que ela
/// notificou já foi visto, então a marca dela volta à cor de presença.
///
/// Não basta a worktree estar selecionada: trocar de aba também é entrar na superfície (FR-026).
/// Superfície entrou na tela: as notificações dela são lidas e os agentes dela, reconhecidos.
///
/// É o único ponto que decide "o que esta superfície pediu já foi visto" — `SelectTab`, `FocusPane`,
/// `CycleTab`/`CycleFocus` e a worktree que volta para a tela passam todos por aqui (FR-026).
fn entrar_na_superficie(state: &mut State, tab: TabId) {
    state.notificacoes.marcar_lida_de_aba(tab);

    if let Some(alvo) = tab_mut(state, tab) {
        agente::reconhecer(alvo.agents.iter_mut());
    }
}

/// Troca a worktree na tela, recarregando o que depende do repositório dela.
///
/// Scripts e notificações são do repositório: todo caminho que troca de worktree (sidebar, paleta,
/// CLI, salto para notificação) tem de passar por aqui, senão o botão de rodar fala do repo anterior.
fn trocar_de_worktree(state: &mut State, id: WorktreeId, commands: &mut Vec<Command>) {
    if state.selected_worktree != Some(id) {
        state.scripts.clear();
    }
    state.select_worktree(id);

    if let Some(repo) = state
        .repositories
        .iter()
        .find(|repo| repo.worktrees.iter().any(|worktree| worktree.id == id))
    {
        commands.push(Command::LoadScripts {
            repository: repo.id,
            raiz: repo.path.clone(),
        });
    }
}

/// Percorre todas as abas de um layout, inclusive as de painel vazio.
fn para_cada_aba(layout: &mut Layout, aplicar: &mut impl FnMut(&mut Tab)) {
    match layout {
        Layout::Pane(pane) => {
            for tab in &mut pane.tabs {
                aplicar(tab);
            }
        }
        Layout::Split(split) => {
            para_cada_aba(&mut split.first, aplicar);
            para_cada_aba(&mut split.second, aplicar);
        }
    }
}

/// Tira o repositório do estado e conserta a seleção.
fn remove_repository(state: &mut State, id: RepoId, commands: &mut Vec<Command>) {
    let worktrees: Vec<WorktreeId> = state
        .repositories
        .iter()
        .filter(|repo| repo.id == id)
        .flat_map(|repo| repo.worktrees.iter().map(|worktree| worktree.id))
        .collect();

    for worktree in worktrees {
        // O layout guardado vai junto: senão as abas continuam vivas no mapa e no daemon, sem
        // linha na sidebar que as alcance.
        state.layouts.remove(&worktree);
        state.notificacoes.remover_worktree(worktree);
    }

    state.repositories.retain(|repo| repo.id != id);

    let selection_still_valid = state
        .selected_worktree
        .is_some_and(|selected| state.worktree_location(selected).is_some());

    if !selection_still_valid {
        // Trocar só o `selected_worktree` deixava `State::layout` descrevendo o repositório que
        // saiu: a tela continuava na worktree morta e `worktree_of_tab` passava a atribuir as abas
        // dela à worktree nova (a notificação caía no popover errado).
        state.selected_worktree = None;
        let proxima = state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .map(|worktree| worktree.id)
            .next();

        match proxima {
            Some(worktree) => trocar_de_worktree(state, worktree, commands),
            None => {
                state.layout = state.fresh_layout();
                state.focused = state.layout.panes().first().map(|pane| pane.id);
            }
        }
    }
}

/// Ajuda para os testes: a aba selecionada de um painel.
#[cfg(test)]
fn selected_title(state: &State, pane: PaneId) -> Option<String> {
    state
        .layout
        .pane(pane)
        .and_then(|pane| pane.selected_tab())
        .map(|tab| tab.title.clone())
}

/// Impressão digital de tudo o que a UI desenha a partir do estado.
///
/// O `dispatch` compara antes e depois do evento para só pedir um quadro quando algo visível
/// mudou — inclusive o que não vai para o disco (repositórios, erro, notificações, scripts).
#[must_use]
pub fn assinatura_ui(state: &State) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    assinatura(state).hash(&mut hasher);

    for repo in &state.repositories {
        repo.id.get().hash(&mut hasher);
        repo.name.hash(&mut hasher);
        repo.path.hash(&mut hasher);
        repo.collapsed.hash(&mut hasher);
        (repo.kind == RepoKind::Git).hash(&mut hasher);
        for worktree in &repo.worktrees {
            worktree.id.get().hash(&mut hasher);
            worktree.name.hash(&mut hasher);
            worktree.path.hash(&mut hasher);
            worktree.branch.hash(&mut hasher);
            worktree.is_main.hash(&mut hasher);
            worktree.pinned.hash(&mut hasher);
            worktree.archived.hash(&mut hasher);
        }
    }

    state.last_error.hash(&mut hasher);

    for notificacao in state.notificacoes.itens() {
        notificacao.id.hash(&mut hasher);
        notificacao.tab.get().hash(&mut hasher);
        notificacao.worktree.map(WorktreeId::get).hash(&mut hasher);
        notificacao.agente.hash(&mut hasher);
        notificacao.titulo.hash(&mut hasher);
        notificacao.corpo.hash(&mut hasher);
        notificacao.lida.hash(&mut hasher);
        notificacao.fonte.nome().hash(&mut hasher);
    }

    for efetivo in &state.scripts {
        efetivo.script.id.hash(&mut hasher);
        efetivo.script.nome.hash(&mut hasher);
        efetivo.script.tipo.nome().hash(&mut hasher);
        efetivo.script.comando.hash(&mut hasher);
        efetivo.escopo.nome().hash(&mut hasher);
    }

    hasher.finish()
}

/// Impressão digital do que é persistido: layout ativo, layouts guardados, foco e worktree.
///
/// Serve para saber se o evento mudou algo que vale gravar, sem manter à mão a lista de eventos
/// que mudam layout (que envelhece mal).
fn assinatura(state: &State) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    assinar_layout(&state.layout, &mut hasher);

    let mut guardados: Vec<_> = state.layouts.iter().collect();
    guardados.sort_by_key(|(worktree, _)| worktree.get());
    for (worktree, layout) in guardados {
        worktree.get().hash(&mut hasher);
        assinar_layout(layout, &mut hasher);
    }

    state
        .selected_worktree
        .map(WorktreeId::get)
        .hash(&mut hasher);
    state.focused.map(PaneId::get).hash(&mut hasher);

    hasher.finish()
}

fn assinar_layout(layout: &crate::layout::Layout, hasher: &mut impl std::hash::Hasher) {
    use std::hash::Hash;

    match layout {
        crate::layout::Layout::Pane(pane) => {
            pane.id.get().hash(hasher);
            pane.selected.map(TabId::get).hash(hasher);
            for tab in &pane.tabs {
                tab.id.get().hash(hasher);
                tab.title.hash(hasher);
                tab.cwd.hash(hasher);
                tab.retomada.hash(hasher);
                // A presença de agente vai para o `state.json`: fora do hash, o badge só sobrevivia
                // ao quit por acidente (quando outro evento sujava o layout depois do sinal).
                tab.agents.hash(hasher);
            }
        }
        crate::layout::Layout::Split(split) => {
            split.axis.hash(hasher);
            split.ratio.to_bits().hash(hasher);
            assinar_layout(&split.first, hasher);
            assinar_layout(&split.second, hasher);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Bucket, Layout, Pane, Restauracao, Tab,
        script::{Escopo, Script},
    };

    fn first_pane(state: &State) -> PaneId {
        state.layout.panes()[0].id
    }

    #[test]
    fn estado_inicial_tem_um_painel_com_uma_aba() {
        let state = State::new();
        let panes = state.layout.panes();

        assert_eq!(panes.len(), 1);
        assert_eq!(panes[0].tabs.len(), 1);
        assert_eq!(state.focused, Some(panes[0].id));
    }

    #[test]
    fn nova_aba_entra_no_fim_e_ganha_selecao() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let primeira = state.layout.pane(pane).unwrap().tabs[0].id;

        update(&mut state, Event::NewTab(pane));

        let pane = state.layout.pane(pane).unwrap();
        assert_eq!(pane.tabs.len(), 2);
        assert_ne!(pane.selected, Some(primeira));
        assert_eq!(pane.selected, Some(pane.tabs[1].id));
    }

    #[test]
    fn fechar_aba_selecionada_escolhe_a_anterior() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::NewTab(pane));
        update(&mut state, Event::NewTab(pane));

        let ids: Vec<TabId> = state
            .layout
            .pane(pane)
            .unwrap()
            .tabs
            .iter()
            .map(|t| t.id)
            .collect();
        update(&mut state, Event::CloseTab(ids[2]));

        let pane_state = state.layout.pane(pane).unwrap();
        assert_eq!(pane_state.selected, Some(ids[1]));
    }

    #[test]
    fn fechar_a_ultima_aba_deixa_o_painel_vazio() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let tab = state.layout.pane(pane).unwrap().tabs[0].id;

        update(&mut state, Event::CloseTab(tab));

        let pane_state = state.layout.pane(pane).unwrap();
        assert!(pane_state.tabs.is_empty());
        assert_eq!(pane_state.selected, None);
        assert_eq!(state.focused, Some(pane));
    }

    #[test]
    fn fechar_a_ultima_aba_de_um_split_colapsa_a_divisao() {
        let mut state = State::new();
        let primeiro = first_pane(&state);
        update(&mut state, Event::SplitPane(primeiro, Axis::Horizontal));
        let segundo = state.focused.unwrap();
        let tab = state.layout.pane(segundo).unwrap().tabs[0].id;

        update(&mut state, Event::CloseTab(tab));

        assert_eq!(state.layout.panes().len(), 1);
        assert_eq!(state.layout.panes()[0].id, primeiro);
        assert_eq!(state.focused, Some(primeiro));
    }

    #[test]
    fn fechar_a_ultima_aba_do_painel_unico_mantem_a_divisao_vazia() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let tab = state.layout.pane(pane).unwrap().tabs[0].id;

        update(&mut state, Event::CloseTab(tab));

        assert_eq!(state.layout.panes().len(), 1);
        assert!(state.layout.pane(pane).unwrap().tabs.is_empty());
    }

    #[test]
    fn dividir_cria_painel_com_aba_e_move_o_foco() {
        let mut state = State::new();
        let pane = first_pane(&state);

        update(&mut state, Event::SplitPane(pane, Axis::Horizontal));

        let panes = state.layout.panes();
        assert_eq!(panes.len(), 2);
        assert_eq!(panes[0].id, pane);
        assert_eq!(panes[1].tabs.len(), 1);
        assert_eq!(state.focused, Some(panes[1].id));
    }

    #[test]
    fn dividir_preserva_as_abas_do_painel_original() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::NewTab(pane));
        update(&mut state, Event::SplitPane(pane, Axis::Vertical));

        assert_eq!(state.layout.pane(pane).unwrap().tabs.len(), 2);
    }

    #[test]
    fn ciclo_de_foco_percorre_os_paineis_e_volta() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::SplitPane(pane, Axis::Horizontal));
        let segundo = state.focused.unwrap();

        update(&mut state, Event::CycleFocus(Direction::Next));
        assert_eq!(state.focused, Some(pane));

        update(&mut state, Event::CycleFocus(Direction::Previous));
        assert_eq!(state.focused, Some(segundo));
    }

    /// Estado com um repositório git carregado e a lista de scripts já recebida.
    fn com_scripts(scripts: Vec<(Script, Escopo)>) -> (State, RepoId) {
        let mut state = State::new();
        let path = PathBuf::from("/tmp/api");
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: path.clone(),
                kind: RepoKind::Git,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            outro => panic!("esperava LoadWorktrees, veio {outro:?}"),
        };
        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![WorktreeEntry {
                    path,
                    name: "api".to_owned(),
                    branch: Some("main".to_owned()),
                    is_main: true,
                }],
            },
        );

        let efetivos = scripts
            .into_iter()
            .map(|(script, escopo)| Efetivo { script, escopo })
            .collect();
        update(
            &mut state,
            Event::ScriptsLoaded {
                repository,
                scripts: efetivos,
            },
        );

        (state, repository)
    }

    fn script_de(id: &str, tipo: crate::script::TipoScript) -> Script {
        Script {
            id: id.to_owned(),
            nome: format!("{id}!").to_owned(),
            tipo,
            comando: "cargo test".to_owned(),
        }
    }

    #[test]
    fn run_script_cria_aba_com_o_nome_e_devolve_o_comando() {
        let (mut state, _) = com_scripts(vec![(
            script_de("test", crate::script::TipoScript::Test),
            Escopo::Repo,
        )]);
        let pane = first_pane(&state);
        let antes = state.layout.pane(pane).map_or(0, |pane| pane.tabs.len());

        let commands = update(&mut state, Event::RunScript("test".to_owned()));

        assert_eq!(
            state.layout.pane(pane).map(|pane| pane.tabs.len()),
            Some(antes + 1)
        );
        assert_eq!(
            state
                .layout
                .pane(pane)
                .and_then(|pane| pane.selected_tab())
                .map(|tab| tab.title.as_str()),
            Some("test!")
        );
        match &commands[0] {
            Command::RunScript {
                tab,
                script,
                escopo,
            } => {
                assert_eq!(
                    *tab,
                    state.layout.pane(pane).expect("painel").tabs[antes].id
                );
                assert_eq!(script.id, "test");
                assert_eq!(*escopo, Escopo::Repo);
            }
            outro => panic!("esperava RunScript, veio {outro:?}"),
        }
    }

    #[test]
    fn run_script_desconhecido_nao_cria_aba() {
        let (mut state, _) = com_scripts(Vec::new());
        let antes = state
            .layout
            .pane(first_pane(&state))
            .map_or(0, |p| p.tabs.len());

        let commands = update(&mut state, Event::RunScript("nao-existe".to_owned()));

        assert!(commands.is_empty());
        assert_eq!(
            state
                .layout
                .pane(first_pane(&state))
                .map_or(0, |p| p.tabs.len()),
            antes
        );
    }

    #[test]
    fn run_setup_sem_script_de_preparacao_nao_cria_aba() {
        let (mut state, _) = com_scripts(vec![(
            script_de("run", crate::script::TipoScript::Run),
            Escopo::Repo,
        )]);
        let worktree = state.selected_worktree.expect("worktree selecionada");
        let antes = state
            .layout
            .pane(first_pane(&state))
            .map_or(0, |p| p.tabs.len());

        let commands = update(&mut state, Event::RunSetup(worktree));

        assert!(commands.is_empty(), "sem `setup` configurado não há aba");
        assert_eq!(
            state
                .layout
                .pane(first_pane(&state))
                .map_or(0, |p| p.tabs.len()),
            antes
        );
    }

    #[test]
    fn run_setup_roda_o_script_de_preparacao() {
        let (mut state, _) = com_scripts(vec![(
            script_de("setup", crate::script::TipoScript::Setup),
            Escopo::Repo,
        )]);
        let worktree = state.selected_worktree.expect("worktree selecionada");

        let commands = update(&mut state, Event::RunSetup(worktree));

        assert!(matches!(commands[0], Command::RunScript { .. }));
    }

    #[test]
    fn scripts_de_outro_repositorio_nao_roubam_o_menu() {
        let (mut state, _) = com_scripts(vec![(
            script_de("run", crate::script::TipoScript::Run),
            Escopo::Repo,
        )]);
        let outro = RepoId::new(99);

        update(
            &mut state,
            Event::ScriptsLoaded {
                repository: outro,
                scripts: vec![Efetivo {
                    script: script_de("lint", crate::script::TipoScript::Lint),
                    escopo: Escopo::Global,
                }],
            },
        );

        assert_eq!(state.scripts.len(), 1);
        assert_eq!(state.scripts[0].script.id, "run");
    }

    #[test]
    fn trocar_de_worktree_limpa_os_scripts_ate_recarregar() {
        let (mut state, repository) = com_scripts(vec![(
            script_de("run", crate::script::TipoScript::Run),
            Escopo::Repo,
        )]);
        let outra = PathBuf::from("/tmp/api-outra");
        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![
                    WorktreeEntry {
                        path: PathBuf::from("/tmp/api"),
                        name: "api".to_owned(),
                        branch: Some("main".to_owned()),
                        is_main: true,
                    },
                    WorktreeEntry {
                        path: outra.clone(),
                        name: "api-outra".to_owned(),
                        branch: Some("outra".to_owned()),
                        is_main: false,
                    },
                ],
            },
        );
        let nova = state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == outra)
            .map(|worktree| worktree.id)
            .expect("worktree nova");

        let commands = update(&mut state, Event::SelectWorktree(nova));

        assert!(
            state.scripts.is_empty(),
            "a lista antiga não sobrevive à troca"
        );
        assert!(
            commands
                .iter()
                .any(|c| matches!(c, Command::LoadScripts { .. }))
        );
    }

    #[test]
    fn marcar_notificacao_lida_marca_uma_so() {
        let (mut state, _) = com_scripts(Vec::new());
        let tab = state.layout.pane(first_pane(&state)).expect("painel").tabs[0].id;
        let agora = Instant::now();
        for titulo in ["primeira", "segunda"] {
            update(
                &mut state,
                Event::Notificar {
                    tab,
                    titulo: titulo.to_owned(),
                    corpo: String::new(),
                    fonte: Fonte::Sino,
                    silenciar: false,
                    agora,
                },
            );
        }

        let alvo = state.notificacoes.itens()[0].id;
        update(&mut state, Event::MarcarNotificacaoLida(alvo));

        assert!(state.notificacoes.itens()[0].lida);
        assert!(!state.notificacoes.itens()[1].lida);
    }

    #[test]
    fn abrir_repositorio_emite_comando_de_leitura() {
        let mut state = State::new();

        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/api"),
                kind: RepoKind::Git,
            },
        );

        assert_eq!(state.repositories.len(), 1);
        assert_eq!(state.repositories[0].name, "api");
        assert!(matches!(commands[0], Command::LoadWorktrees { .. }));
        // O repo novo também tem scripts a ler (o arquivo pode nem existir).
        assert!(matches!(commands[1], Command::LoadScripts { .. }));
    }

    #[test]
    fn abrir_o_mesmo_caminho_nao_duplica_e_rele() {
        let mut state = State::new();
        let path = PathBuf::from("/tmp/api");
        update(
            &mut state,
            Event::OpenRepository {
                path: path.clone(),
                kind: RepoKind::Git,
            },
        );

        let commands = update(
            &mut state,
            Event::OpenRepository {
                path,
                kind: RepoKind::Git,
            },
        );

        assert_eq!(state.repositories.len(), 1);
        assert!(matches!(commands[0], Command::LoadWorktrees { .. }));
        assert!(matches!(commands[1], Command::LoadScripts { .. }));
    }

    #[test]
    fn worktrees_carregadas_pedem_os_scripts_do_repositorio() {
        let mut state = State::new();
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/api"),
                kind: RepoKind::Git,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            outro => panic!("esperava LoadWorktrees, veio {outro:?}"),
        };

        let commands = update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![WorktreeEntry {
                    path: PathBuf::from("/tmp/api"),
                    name: "api".to_owned(),
                    branch: Some("main".to_owned()),
                    is_main: true,
                }],
            },
        );

        // Botão `Run` de cada projeto mostra os comandos do repositório da worktree na tela.
        assert!(
            commands
                .iter()
                .any(|command| matches!(command, Command::LoadScripts { repository: id, .. } if *id == repository))
        );
    }

    #[test]
    fn worktrees_carregadas_entram_e_a_primeira_e_selecionada() {
        let mut state = State::new();
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/api"),
                kind: RepoKind::Git,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            other => panic!("esperava LoadWorktrees, veio {other:?}"),
        };

        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![
                    WorktreeEntry {
                        name: "api".to_owned(),
                        path: PathBuf::from("/tmp/api"),
                        branch: Some("main".to_owned()),
                        is_main: true,
                    },
                    WorktreeEntry {
                        name: "feature".to_owned(),
                        path: PathBuf::from("/tmp/feature"),
                        branch: Some("feature/x".to_owned()),
                        is_main: false,
                    },
                ],
            },
        );

        let worktrees = &state.repositories[0].worktrees;
        assert_eq!(worktrees.len(), 2);
        assert_eq!(state.selected_worktree, Some(worktrees[0].id));
        assert_eq!(worktrees[1].detail(), "feature/x");
    }

    #[test]
    fn selecionar_worktree_inexistente_nao_muda_nada() {
        let mut state = State::new();

        update(&mut state, Event::SelectWorktree(WorktreeId::new(99)));

        assert_eq!(state.selected_worktree, None);
    }

    fn entradas() -> Vec<WorktreeEntry> {
        vec![
            WorktreeEntry {
                name: "api".to_owned(),
                path: PathBuf::from("/tmp/api"),
                branch: Some("main".to_owned()),
                is_main: true,
            },
            WorktreeEntry {
                name: "feature".to_owned(),
                path: PathBuf::from("/tmp/feature"),
                branch: Some("feature/x".to_owned()),
                is_main: false,
            },
        ]
    }

    #[test]
    fn recarregar_worktrees_mantem_id_e_layout() {
        let (mut state, repository, ids) = com_worktrees();
        let aba = state.layout.panes()[0].tabs[0].id;

        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: entradas(),
            },
        );

        let depois: Vec<WorktreeId> = state.repositories[0]
            .worktrees
            .iter()
            .map(|worktree| worktree.id)
            .collect();
        assert_eq!(depois, ids, "o id da worktree mudou ao recarregar");
        assert_eq!(state.selected_worktree, Some(ids[0]));
        assert!(state.tem_aba(aba), "a aba da worktree se perdeu no reload");
    }

    #[test]
    fn worktree_que_sumiu_leva_o_layout_junto() {
        let (mut state, repository, ids) = com_worktrees();
        // As duas worktrees têm layout guardado; a primeira está na tela.
        state.layouts.insert(ids[0], state.layout.clone());
        state.layouts.insert(ids[1], state.layout.clone());

        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![entradas()[1].clone()],
            },
        );

        assert_eq!(state.repositories[0].worktrees.len(), 1);
        assert_eq!(state.repositories[0].worktrees[0].id, ids[1]);
        assert!(
            !state.layouts.contains_key(&ids[0]),
            "o layout da worktree apagada ficou no mapa"
        );
        assert_eq!(state.selected_worktree, Some(ids[1]));
    }

    fn com_worktrees() -> (State, RepoId, Vec<WorktreeId>) {
        let mut state = State::new();
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/api"),
                kind: RepoKind::Git,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            other => panic!("esperava LoadWorktrees, veio {other:?}"),
        };

        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: entradas(),
            },
        );

        let ids: Vec<WorktreeId> = state.repositories[0]
            .worktrees
            .iter()
            .map(|worktree| worktree.id)
            .collect();

        (state, repository, ids)
    }

    #[test]
    fn pin_e_arquivar_movem_a_linha_de_bucket() {
        let (mut state, _, ids) = com_worktrees();

        update(&mut state, Event::TogglePin(ids[1]));
        assert_eq!(state.repositories[0].worktrees[1].bucket(), Bucket::Pinned);
        assert_eq!(state.repositories[0].by_bucket(Bucket::Pinned).count(), 1);

        update(
            &mut state,
            Event::SetArchived {
                worktree: ids[1],
                archived: true,
            },
        );
        // pin vence arquivado
        assert_eq!(state.repositories[0].worktrees[1].bucket(), Bucket::Pinned);

        update(&mut state, Event::TogglePin(ids[1]));
        assert_eq!(
            state.repositories[0].worktrees[1].bucket(),
            Bucket::Archived
        );
    }

    #[test]
    fn branch_da_worktree_atualiza_a_linha_da_sidebar() {
        let (mut state, _, ids) = com_worktrees();

        update(
            &mut state,
            Event::WorktreeBranch {
                worktree: ids[1],
                branch: Some("outra".to_owned()),
            },
        );

        let (_, worktree) = state.worktree_location(ids[1]).expect("worktree na lista");
        assert_eq!(worktree.detail(), "outra");
        assert_eq!(
            worktree.id, ids[1],
            "o id é a chave do layout, não pode mudar"
        );

        update(
            &mut state,
            Event::WorktreeBranch {
                worktree: ids[1],
                branch: None,
            },
        );
        let (_, worktree) = state.worktree_location(ids[1]).expect("worktree na lista");
        assert_eq!(worktree.detail(), "HEAD destacado");
    }

    #[test]
    fn colapsar_esconde_a_secao_sem_mexer_nas_worktrees() {
        let (mut state, repository, _) = com_worktrees();
        let antes = state.repositories[0].worktrees.len();

        update(&mut state, Event::ToggleCollapsed(repository));
        assert!(state.repositories[0].collapsed);
        assert_eq!(state.repositories[0].worktrees.len(), antes);

        update(&mut state, Event::ToggleCollapsed(repository));
        assert!(!state.repositories[0].collapsed);
    }

    #[test]
    fn restaurar_colapso_abre_so_os_caminhos_lembrados() {
        let (mut state, _, _) = com_worktrees();
        update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/notas"),
                kind: RepoKind::Folder,
            },
        );

        // Antes de as worktrees chegarem o colapso já vale: o evento não toca nas worktrees.
        update(
            &mut state,
            Event::RestoreCollapsed {
                open: vec![PathBuf::from("/tmp/notas"), PathBuf::from("/tmp/sumiu")],
            },
        );

        assert!(
            state.repositories[0].collapsed,
            "/tmp/api não estava aberto"
        );
        assert!(!state.repositories[1].collapsed);
        assert_eq!(state.repositories[0].worktrees.len(), 2);
    }

    #[test]
    fn criar_worktree_emite_comando_com_a_branch_pedida() {
        let (mut state, repository, _) = com_worktrees();

        let commands = update(
            &mut state,
            Event::CreateWorktree {
                repository,
                branch: "feature/nova".to_owned(),
                path: PathBuf::from("/tmp/novo"),
                base: "main".to_owned(),
            },
        );

        match &commands[0] {
            Command::CreateWorktree {
                branch,
                base,
                path,
                root,
                ..
            } => {
                assert_eq!(branch, "feature/nova");
                assert_eq!(base, "main");
                assert_eq!(path, &PathBuf::from("/tmp/novo"));
                assert_eq!(root, &PathBuf::from("/tmp/api"));
            }
            other => panic!("esperava CreateWorktree, veio {other:?}"),
        }
    }

    #[test]
    fn apagar_worktree_emite_comando_com_branch() {
        let (mut state, _, ids) = com_worktrees();

        let commands = update(&mut state, Event::DeleteWorktree(ids[1]));

        match &commands[0] {
            Command::RemoveWorktree { branch, path, .. } => {
                assert_eq!(branch.as_deref(), Some("feature/x"));
                assert_eq!(path, &PathBuf::from("/tmp/feature"));
            }
            other => panic!("esperava RemoveWorktree, veio {other:?}"),
        }
    }

    #[test]
    fn remover_repositorio_sai_do_app_e_conserta_a_selecao() {
        let (mut state, repository, _) = com_worktrees();
        assert!(state.selected_worktree.is_some());

        update(&mut state, Event::RemoveRepository(repository));

        assert!(state.repositories.is_empty());
        assert_eq!(state.selected_worktree, None);
    }

    #[test]
    fn apagar_worktree_de_pasta_remove_o_repositorio_sem_chamar_git() {
        let mut state = State::new();
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/documentos"),
                kind: RepoKind::Folder,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            other => panic!("esperava LoadWorktrees, veio {other:?}"),
        };
        update(
            &mut state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![WorktreeEntry {
                    name: "documentos".to_owned(),
                    path: PathBuf::from("/tmp/documentos"),
                    branch: None,
                    is_main: true,
                }],
            },
        );
        let id = state.repositories[0].worktrees[0].id;

        let commands = update(&mut state, Event::DeleteWorktree(id));

        // Só a gravação do estado: nada de git para uma pasta comum.
        assert_eq!(commands, vec![Command::SaveState]);
        assert!(state.repositories.is_empty());
        assert_eq!(state.last_error, None);
    }

    #[test]
    fn pasta_nao_cria_worktree_e_explica_o_motivo() {
        let mut state = State::new();
        let commands = update(
            &mut state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/documentos"),
                kind: RepoKind::Folder,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            other => panic!("esperava LoadWorktrees, veio {other:?}"),
        };

        let commands = update(
            &mut state,
            Event::CreateWorktree {
                repository,
                branch: "feature/nova".to_owned(),
                path: PathBuf::from("/tmp/x"),
                base: "main".to_owned(),
            },
        );

        assert!(commands.is_empty());
        assert_eq!(
            state.last_error.as_deref(),
            Some("só repositórios git aceitam worktree")
        );
    }

    #[test]
    fn falha_de_criacao_vira_erro_na_barra_de_status() {
        let (mut state, repository, _) = com_worktrees();

        update(
            &mut state,
            Event::WorktreeCreateFailed {
                repository,
                message: "branch já existe".to_owned(),
            },
        );

        assert_eq!(state.last_error.as_deref(), Some("branch já existe"));

        update(&mut state, Event::ReloadWorktrees);
        assert_eq!(state.last_error, None);
    }

    #[test]
    fn cada_worktree_tem_o_seu_layout_e_as_suas_abas() {
        let (mut state, _, ids) = com_worktrees();
        let primeira = ids[0];
        let segunda = ids[1];

        // A primeira worktree já vem selecionada com uma aba.
        let pane_primeira = first_pane(&state);
        assert_eq!(state.layout.pane(pane_primeira).unwrap().tabs.len(), 1);
        update(&mut state, Event::NewTab(pane_primeira));
        assert_eq!(state.layout.pane(pane_primeira).unwrap().tabs.len(), 2);

        // A segunda nasce com layout próprio: um painel, uma aba.
        update(&mut state, Event::SelectWorktree(segunda));
        let panes = state.layout.panes();
        assert_eq!(panes.len(), 1);
        assert_eq!(panes[0].tabs.len(), 1);
        let pane_segunda = panes[0].id;
        assert_ne!(pane_segunda, pane_primeira);

        update(&mut state, Event::NewTab(pane_segunda));
        update(&mut state, Event::NewTab(pane_segunda));
        assert_eq!(state.layout.pane(pane_segunda).unwrap().tabs.len(), 3);

        // Voltar restaura o layout (e as abas) de cada worktree.
        update(&mut state, Event::SelectWorktree(primeira));
        assert_eq!(state.layout.pane(pane_primeira).unwrap().tabs.len(), 2);

        update(&mut state, Event::SelectWorktree(segunda));
        assert_eq!(state.layout.pane(pane_segunda).unwrap().tabs.len(), 3);
    }

    #[test]
    fn entrar_na_aba_marca_o_que_ela_notificou_como_lido() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let pi = state.layout.pane(pane).unwrap().tabs[0].id;
        update(&mut state, Event::NewTab(pane));
        let shell = state.layout.pane(pane).unwrap().tabs[1].id;

        // O `pi` notifica enquanto o usuário está na outra aba.
        update(&mut state, Event::SelectTab(shell));
        notificar(
            &mut state,
            pi,
            Some("pi"),
            "terminei",
            "",
            Fonte::Rico,
            Instant::now(),
        );
        assert_eq!(state.notificacoes.nao_lidas(None), 1);

        // Entrar na aba do `pi` é ler: o aviso cai sem tocar na sidebar.
        update(&mut state, Event::SelectTab(pi));
        assert_eq!(state.notificacoes.nao_lidas(None), 0);

        // O mesmo vale para trocar de aba pelo teclado e para o painel focado.
        notificar(
            &mut state,
            shell,
            Some("pi"),
            "de novo",
            "",
            Fonte::Rico,
            Instant::now(),
        );
        assert_eq!(state.notificacoes.nao_lidas(None), 1);
        update(&mut state, Event::CycleTab(Direction::Next));
        assert_eq!(state.notificacoes.nao_lidas(None), 0);
    }

    #[test]
    fn ajustar_split_muda_a_razao_e_respeita_os_limites() {
        let mut state = State::new();
        let primeiro = first_pane(&state);
        update(&mut state, Event::SplitPane(primeiro, Axis::Horizontal));

        update(
            &mut state,
            Event::AdjustSplit {
                pane: primeiro,
                delta: 0.2,
            },
        );
        let Layout::Split(split) = &state.layout else {
            panic!("esperava split");
        };
        assert!((split.ratio - 0.7).abs() < f32::EPSILON);

        for _ in 0..20 {
            update(
                &mut state,
                Event::AdjustSplit {
                    pane: primeiro,
                    delta: 0.2,
                },
            );
        }
        let Layout::Split(split) = &state.layout else {
            panic!("esperava split");
        };
        assert!((split.ratio - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn ajustar_split_vertical_e_aninhado() {
        let mut state = State::new();
        let primeiro = first_pane(&state);
        update(&mut state, Event::SplitPane(primeiro, Axis::Horizontal));
        let segundo = state.focused.unwrap();
        update(&mut state, Event::SplitPane(segundo, Axis::Vertical));
        let terceiro = state.focused.unwrap();

        // O split interno (vertical, entre segundo e terceiro) responde ao terceiro painel.
        update(
            &mut state,
            Event::AdjustSplit {
                pane: terceiro,
                delta: 0.1,
            },
        );

        let Layout::Split(externo) = &state.layout else {
            panic!("esperava split externo");
        };
        let Layout::Split(interno) = &*externo.second else {
            panic!("esperava split interno");
        };
        // O painel alvo é o segundo filho: encolher o primeiro lado.
        assert!((interno.ratio - 0.4).abs() < 0.001);
        assert_eq!(interno.axis, Axis::Vertical);
    }

    #[test]
    fn fechar_aba_colapsa_split_aninhado() {
        let mut state = State::new();
        let primeiro = first_pane(&state);
        update(&mut state, Event::SplitPane(primeiro, Axis::Horizontal));
        let segundo = state.focused.unwrap();
        update(&mut state, Event::SplitPane(segundo, Axis::Vertical));
        let terceiro = state.focused.unwrap();
        let tab = state.layout.pane(terceiro).unwrap().tabs[0].id;

        update(&mut state, Event::CloseTab(tab));

        assert_eq!(state.layout.panes().len(), 2);
        let Layout::Split(externo) = &state.layout else {
            panic!("esperava split externo");
        };
        assert!(matches!(&*externo.second, Layout::Pane(_)));
    }

    #[test]
    fn ciclo_de_aba_com_uma_aba_nao_muda_nada() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let antes = state.layout.pane(pane).unwrap().selected;

        update(&mut state, Event::CycleTab(Direction::Next));
        update(&mut state, Event::CycleTab(Direction::Previous));

        assert_eq!(state.layout.pane(pane).unwrap().selected, antes);
    }

    #[test]
    fn abas_novas_sao_numeradas_dentro_do_painel() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::NewTab(pane));

        let titulos: Vec<String> = state
            .layout
            .pane(pane)
            .unwrap()
            .tabs
            .iter()
            .map(|tab| tab.title.clone())
            .collect();
        assert_eq!(titulos, vec!["terminal 1", "terminal 2"]);
    }

    #[test]
    fn criar_worktree_sem_nome_e_recusado() {
        let (mut state, repository, _) = com_worktrees();
        let commands = update(
            &mut state,
            Event::CreateWorktree {
                repository,
                branch: "   ".to_owned(),
                path: PathBuf::from("/tmp/x"),
                base: "main".to_owned(),
            },
        );

        assert!(commands.is_empty());
        assert_eq!(
            state.last_error.as_deref(),
            Some("a branch precisa de um nome")
        );
    }

    #[test]
    fn remover_repositorio_preserva_a_worktree_de_outro() {
        let mut state = State::new();
        for (path, kind) in [("/tmp/a", RepoKind::Git), ("/tmp/b", RepoKind::Git)] {
            let commands = update(
                &mut state,
                Event::OpenRepository {
                    path: PathBuf::from(path),
                    kind,
                },
            );
            if let Command::LoadWorktrees { repository, .. } = &commands[0] {
                update(
                    &mut state,
                    Event::WorktreesLoaded {
                        repository: *repository,
                        entries: vec![WorktreeEntry {
                            name: path.trim_start_matches("/tmp/").to_owned(),
                            path: PathBuf::from(path),
                            branch: Some("main".to_owned()),
                            is_main: true,
                        }],
                    },
                );
            }
        }

        let manter = state.repositories[1].id;
        let remover = state.repositories[0].id;
        update(&mut state, Event::RemoveRepository(remover));

        assert_eq!(state.repositories.len(), 1);
        assert_eq!(state.repositories[0].id, manter);
        assert!(state.selected_worktree.is_some());
    }

    #[test]
    fn ajustar_painel_sem_split_nao_faz_nada() {
        let mut state = State::new();
        let pane = first_pane(&state);

        update(&mut state, Event::AdjustSplit { pane, delta: 0.1 });

        assert!(matches!(state.layout, Layout::Pane(_)));
    }

    #[test]
    fn ciclo_de_abas_anda_e_da_a_volta() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::NewTab(pane));
        let ids: Vec<TabId> = state
            .layout
            .pane(pane)
            .unwrap()
            .tabs
            .iter()
            .map(|t| t.id)
            .collect();

        update(&mut state, Event::CycleTab(Direction::Next));
        assert_eq!(state.layout.pane(pane).unwrap().selected, Some(ids[0]));

        update(&mut state, Event::CycleTab(Direction::Previous));
        assert_eq!(state.layout.pane(pane).unwrap().selected, Some(ids[1]));
    }

    #[test]
    fn abas_de_paineis_diferentes_sao_independentes() {
        let mut state = State::new();
        let pane = first_pane(&state);
        update(&mut state, Event::SplitPane(pane, Axis::Horizontal));
        let segundo = state.focused.unwrap();

        update(&mut state, Event::NewTab(segundo));
        let terceira = state.layout.pane(segundo).unwrap().tabs[1].id;
        update(&mut state, Event::CloseTab(terceira));

        assert_eq!(state.layout.pane(pane).unwrap().tabs.len(), 1);
        assert!(selected_title(&state, segundo).is_some());
    }

    // ---- restauração de layout (fase 4) ----

    /// Abre `/tmp/api` e carrega a worktree principal; devolve o id dela.
    fn worktree_carregada(state: &mut State) -> WorktreeId {
        let comandos = update(
            state,
            Event::OpenRepository {
                path: PathBuf::from("/tmp/api"),
                kind: RepoKind::Git,
            },
        );
        let repository = match &comandos[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            outro => panic!("esperava LoadWorktrees, veio {outro:?}"),
        };
        update(
            state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![WorktreeEntry {
                    name: "main".to_owned(),
                    path: PathBuf::from("/tmp/api"),
                    branch: Some("main".to_owned()),
                    is_main: true,
                }],
            },
        );

        state.repositories[0].worktrees[0].id
    }

    fn arvore_restaurada() -> Layout {
        let um = Tab::new(TabId::from_raw(10), "bash");
        let dois = Tab::new(TabId::from_raw(11), "vim");
        let mut primeiro = Pane::with_tab(PaneId::from_raw(20), um);
        primeiro.push(dois);

        Layout::Split(crate::layout::Split {
            axis: Axis::Vertical,
            ratio: 0.3,
            first: Box::new(Layout::Pane(primeiro)),
            second: Box::new(Layout::Pane(Pane::with_tab(
                PaneId::from_raw(21),
                Tab::new(TabId::from_raw(12), "top"),
            ))),
        })
    }

    #[test]
    fn restaurar_reconstroi_arvore_abas_e_foco() {
        let mut state = State::new();

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: None,
                layout: arvore_restaurada(),
                foco: Some(PaneId::from_raw(21)),
            }),
        );

        let paineis = state.layout.panes();
        assert_eq!(paineis.len(), 2);
        assert_eq!(paineis[0].tabs.len(), 2);
        assert_eq!(paineis[0].selected, Some(TabId::from_raw(11)));
        assert_eq!(state.focused, Some(PaneId::from_raw(21)));
    }

    #[test]
    fn restaurar_avanca_o_contador_acima_do_maior_id() {
        let mut state = State::new();

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: None,
                layout: arvore_restaurada(),
                foco: None,
            }),
        );
        let comandos = update(&mut state, Event::NewTab(PaneId::from_raw(20)));

        assert!(comandos.contains(&Command::SaveState));
        let nova = state
            .layout
            .pane(PaneId::from_raw(20))
            .and_then(|pane| pane.selected)
            .expect("aba nova selecionada");
        assert!(
            nova.get() > 21,
            "id {nova:?} não pode colidir com os restaurados"
        );
    }

    #[test]
    fn restaurar_descarta_layout_com_id_repetido() {
        let mut state = State::new();
        let antes = state.layout.clone();
        let repetida = Layout::Split(crate::layout::Split {
            axis: Axis::Horizontal,
            ratio: 0.5,
            first: Box::new(Layout::leaf(
                PaneId::from_raw(7),
                Tab::new(TabId::from_raw(8), "a"),
            )),
            second: Box::new(Layout::leaf(
                PaneId::from_raw(7),
                Tab::new(TabId::from_raw(9), "b"),
            )),
        });

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: None,
                layout: repetida,
                foco: None,
            }),
        );

        assert_eq!(state.layout, antes, "layout inválido não substitui o atual");
        assert!(state.last_error.is_some());
    }

    #[test]
    fn restaurar_descarta_layout_com_id_zero() {
        let mut state = State::new();
        let antes = state.layout.clone();

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: None,
                layout: Layout::leaf(PaneId::from_raw(0), Tab::new(TabId::from_raw(1), "zero")),
                foco: None,
            }),
        );

        assert_eq!(state.layout, antes);
    }

    #[test]
    fn restaurar_normaliza_razao_e_foco_inexistente() {
        let mut state = State::new();
        let mut arvore = arvore_restaurada();
        if let Layout::Split(split) = &mut arvore {
            split.ratio = 0.99;
        }

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: None,
                layout: arvore,
                foco: Some(PaneId::from_raw(999)),
            }),
        );

        assert_eq!(
            state.focused,
            Some(PaneId::from_raw(20)),
            "foco cai no primeiro painel"
        );
        let Layout::Split(split) = &state.layout else {
            panic!("deveria continuar sendo um split");
        };
        assert!((split.ratio - crate::layout::MAX_RATIO).abs() < f32::EPSILON);
    }

    #[test]
    fn restaurar_layout_de_worktree_nao_troca_o_ativo() {
        let mut state = State::new();
        let ativo = state.layout.clone();

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: Some(WorktreeId::from_raw(5)),
                layout: arvore_restaurada(),
                foco: None,
            }),
        );

        assert_eq!(state.layout, ativo);
        assert_eq!(state.layouts.len(), 1);
    }

    #[test]
    fn evento_que_muda_layout_pede_para_gravar() {
        let mut state = State::new();
        let pane = first_pane(&state);

        let comandos = update(&mut state, Event::NewTab(pane));

        assert!(comandos.contains(&Command::SaveState));
    }

    #[test]
    fn evento_que_nao_muda_layout_nao_pede_para_gravar() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        let comandos = update(&mut state, Event::SelectTab(tab));

        assert!(
            !comandos.contains(&Command::SaveState),
            "selecionar a aba já ativa é no-op"
        );
    }

    #[test]
    fn presenca_de_agente_entra_na_gravacao() {
        // O agente só emite `session_start` uma vez por processo: sem gravar, o badge some no quit
        // e não volta sozinho.
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        let comandos = update(
            &mut state,
            Event::PresencaDeAgente {
                tab,
                agente: "pi".to_owned(),
                evento: crate::agente::EventoPresenca::Done,
                pid: Some(42),
                fim: false,
                retomar: None,
                silenciar: false,
                agora: std::time::Instant::now(),
            },
        );

        assert!(comandos.contains(&Command::SaveState), "badge persistido");
    }

    #[test]
    fn restaurar_a_worktree_ativa_troca_o_layout_que_esta_na_tela() {
        let mut state = State::new();
        let worktree = worktree_carregada(&mut state);
        update(&mut state, Event::SelectWorktree(worktree));
        let ativo_antes = state.layout.clone();

        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: Some(worktree),
                layout: arvore_restaurada(),
                foco: Some(PaneId::from_raw(21)),
            }),
        );

        assert_eq!(
            state.layout.maior_id(),
            21,
            "o layout restaurado entrou na tela"
        );
        assert_ne!(state.layout, ativo_antes);
        assert_eq!(state.focused, Some(PaneId::from_raw(21)));
    }

    #[test]
    fn titulo_reportado_atualiza_a_aba() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        let comandos = update(
            &mut state,
            Event::SetTabTitle {
                tab,
                title: "  vim README.md  ".to_owned(),
            },
        );

        assert_eq!(state.layout.panes()[0].tabs[0].title, "vim README.md");
        assert!(
            comandos.contains(&Command::SaveState),
            "título é persistido"
        );
    }

    #[test]
    fn diretorio_do_shell_fica_na_aba_e_e_persistido() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        let comandos = update(
            &mut state,
            Event::DiretorioDaAba {
                tab,
                caminho: "/home/ana/api/src".to_owned(),
            },
        );

        assert_eq!(
            state.layout.panes()[0].tabs[0].cwd.as_deref(),
            Some("/home/ana/api/src")
        );
        assert!(comandos.contains(&Command::SaveState), "cwd é persistido");

        // Caminho relativo não é diretório de shell: ignorado.
        update(
            &mut state,
            Event::DiretorioDaAba {
                tab,
                caminho: "src".to_owned(),
            },
        );
        assert_eq!(
            state.layout.panes()[0].tabs[0].cwd.as_deref(),
            Some("/home/ana/api/src")
        );
    }

    #[test]
    fn presenca_guarda_e_limpa_o_comando_de_retomada() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        let presenca = |retomar: Option<&str>, fim: bool| Event::PresencaDeAgente {
            tab,
            agente: "pi".to_owned(),
            evento: if fim {
                EventoPresenca::SessionEnd
            } else {
                EventoPresenca::SessionStart
            },
            pid: Some(42),
            fim,
            retomar: retomar.map(str::to_owned),
            silenciar: false,
            agora: Instant::now(),
        };

        update(&mut state, presenca(Some("pi --session 01a2"), false));
        let retomada = state.layout.panes()[0].tabs[0]
            .retomada
            .clone()
            .expect("retomada gravada");
        assert_eq!(retomada.agente, "pi");
        assert_eq!(retomada.comando, "pi --session 01a2");

        // O agente saiu: não há o que retomar.
        update(&mut state, presenca(None, true));
        assert_eq!(state.layout.panes()[0].tabs[0].retomada, None);
    }

    #[test]
    fn set_tab_retomada_guarda_comando_e_pede_gravacao() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let retomada = Retomada {
            agente: "claude".to_owned(),
            comando: "claude --resume abc".to_owned(),
        };
        let comandos = update(
            &mut state,
            Event::SetTabRetomada {
                tab,
                retomada: Some(retomada.clone()),
            },
        );
        assert_eq!(state.layout.panes()[0].tabs[0].retomada, Some(retomada));
        assert!(comandos.contains(&Command::SaveState));

        update(
            &mut state,
            Event::SetTabRetomada {
                tab,
                retomada: None,
            },
        );
        assert_eq!(state.layout.panes()[0].tabs[0].retomada, None);
    }

    #[test]
    fn titulo_de_aba_de_worktree_guardada_tambem_atualiza() {
        let mut state = State::new();
        let worktree = worktree_carregada(&mut state);
        update(&mut state, Event::SelectWorktree(worktree));
        let guardada = WorktreeId::from_raw(77);
        let layout = Layout::leaf(PaneId::from_raw(30), Tab::new(TabId::from_raw(31), "antes"));
        update(
            &mut state,
            Event::Restore(Restauracao {
                worktree: Some(guardada),
                layout,
                foco: None,
            }),
        );

        update(
            &mut state,
            Event::SetTabTitle {
                tab: TabId::from_raw(31),
                title: "da-oculta".to_owned(),
            },
        );

        let guardado = state.layouts.get(&guardada).expect("layout guardado");
        assert_eq!(guardado.panes()[0].tabs[0].title, "da-oculta");
    }

    #[test]
    fn titulo_vazio_ou_de_aba_inexistente_nao_muda_nada() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let antes = state.layout.clone();

        update(
            &mut state,
            Event::SetTabTitle {
                tab,
                title: "   ".to_owned(),
            },
        );
        update(
            &mut state,
            Event::SetTabTitle {
                tab: TabId::from_raw(999),
                title: "fantasma".to_owned(),
            },
        );

        assert_eq!(state.layout, antes);
    }

    #[test]
    fn layout_no_disco_tem_forma_estavel() {
        let json = serde_json::to_string(&Layout::leaf(
            PaneId::from_raw(3),
            Tab::new(TabId::from_raw(4), "bash"),
        ))
        .expect("serializar");

        assert_eq!(
            json,
            r#"{"pane":{"id":3,"tabs":[{"id":4,"title":"bash"}],"selected":4}}"#
        );
        assert_eq!(
            serde_json::from_str::<Layout>(&json).expect("voltar"),
            Layout::leaf(PaneId::from_raw(3), Tab::new(TabId::from_raw(4), "bash"))
        );
    }

    #[test]
    fn layout_com_campo_faltando_usa_o_padrao() {
        let lido = serde_json::from_str::<Layout>(r#"{"pane":{"id":7}}"#).expect("ler");

        let Layout::Pane(pane) = lido else {
            panic!("deveria ser painel");
        };
        assert!(pane.tabs.is_empty());
        assert_eq!(pane.selected, None);
    }

    #[test]
    fn maior_id_percorre_a_arvore_inteira() {
        assert_eq!(arvore_restaurada().maior_id(), 21);
    }

    /// Abre um repositório com a worktree principal e devolve (repo, worktree).
    fn repo_com_worktree(state: &mut State, path: &str) -> (RepoId, WorktreeId) {
        let commands = update(
            state,
            Event::OpenRepository {
                path: PathBuf::from(path),
                kind: RepoKind::Git,
            },
        );
        let repository = match &commands[0] {
            Command::LoadWorktrees { repository, .. } => *repository,
            outro => panic!("esperava LoadWorktrees, veio {outro:?}"),
        };
        update(
            state,
            Event::WorktreesLoaded {
                repository,
                entries: vec![WorktreeEntry {
                    name: path.trim_start_matches('/').to_owned(),
                    path: PathBuf::from(path),
                    branch: Some("main".to_owned()),
                    is_main: true,
                }],
            },
        );

        (
            repository,
            state.repositories.last().expect("repo").worktrees[0].id,
        )
    }

    fn presenca(tab: TabId, evento: EventoPresenca, agora: Instant) -> Event {
        Event::PresencaDeAgente {
            tab,
            agente: "pi".to_owned(),
            evento,
            pid: None,
            fim: false,
            retomar: None,
            silenciar: false,
            agora,
        }
    }

    fn liberar(state: &mut State, agora: Instant) {
        update(
            state,
            Event::LiberarPendentes {
                agora,
                silenciada: None,
            },
        );
    }

    #[test]
    fn selecionar_uma_aba_reconhece_so_a_dela() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let primeira = state.layout.pane(pane).unwrap().tabs[0].id;
        update(&mut state, Event::NewTab(pane));
        let segunda = state.layout.pane(pane).unwrap().selected.unwrap();

        let agora = Instant::now();
        for tab in [primeira, segunda] {
            update(&mut state, presenca(tab, EventoPresenca::Done, agora));
        }

        // A segunda é a selecionada pelo `NewTab`, que não passa por `SelectTab`.
        update(&mut state, Event::SelectTab(primeira));

        let agents = |tab: TabId| {
            state
                .layout
                .pane(pane)
                .unwrap()
                .tabs
                .iter()
                .find(|t| t.id == tab)
                .unwrap()
                .agents
                .clone()
        };
        assert!(agents(primeira)[0].reconhecido, "a aba que entrou na tela");
        assert!(
            !agents(segunda)[0].reconhecido,
            "o vizinho de painel não foi visto"
        );
    }

    #[test]
    fn trocar_de_aba_no_teclado_reconhece_a_que_entrou_na_tela() {
        let mut state = State::new();
        let pane = first_pane(&state);
        let primeira = state.layout.pane(pane).unwrap().tabs[0].id;
        update(&mut state, Event::NewTab(pane));
        let segunda = state.layout.pane(pane).unwrap().selected.unwrap();
        update(&mut state, Event::SelectTab(primeira));

        let agora = Instant::now();
        update(&mut state, presenca(segunda, EventoPresenca::Done, agora));
        update(&mut state, Event::CycleTab(Direction::Next));

        let aba = state
            .layout
            .pane(pane)
            .unwrap()
            .tabs
            .iter()
            .find(|t| t.id == segunda)
            .unwrap();
        assert_eq!(
            aba.agents[0].exibicao(),
            Presenca::Ocioso,
            "o badge não fica pedindo atenção da aba que está na frente"
        );
    }

    #[test]
    fn status_na_superficie_na_frente_nao_acende_o_badge() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;

        update(
            &mut state,
            Event::StatusDePrograma {
                tab,
                status: Status::Estado(Presenca::Concluido),
                silenciar: true,
            },
        );

        let aba = &state.layout.panes()[0].tabs[0];
        assert_eq!(aba.agents[0].estado, Presenca::Concluido, "o estado fica");
        assert_eq!(
            aba.agents[0].exibicao(),
            Presenca::Ocioso,
            "mas o badge não pede atenção de quem já está olhando"
        );
        assert!(state.notificacoes.itens().is_empty());
    }

    #[test]
    fn presenca_na_superficie_na_frente_nao_acende_o_badge_nem_notifica() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            Event::PresencaDeAgente {
                tab,
                agente: "pi".to_owned(),
                evento: EventoPresenca::AwaitingInput,
                pid: None,
                fim: false,
                retomar: None,
                silenciar: true,
                agora,
            },
        );

        let aba = &state.layout.panes()[0].tabs[0];
        assert_eq!(
            aba.agents[0].exibicao(),
            Presenca::Ocioso,
            "quem está olhando a pergunta não recebe badge"
        );

        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);
        assert!(state.notificacoes.itens().is_empty());
    }

    #[test]
    fn presenca_que_espera_vira_notificacao_depois_do_carrinho() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            presenca(tab, EventoPresenca::AwaitingInput, agora),
        );
        assert!(
            state.notificacoes.itens().is_empty(),
            "espera o notify rico do mesmo evento"
        );

        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);

        let item = &state.notificacoes.itens()[0];
        assert_eq!(item.agente.as_deref(), Some("pi"));
        assert_eq!(item.titulo, "aguardando você");
        assert_eq!(item.fonte, Fonte::Presenca);
    }

    #[test]
    fn presenca_concluida_vira_notificacao_se_o_rico_faltar() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(&mut state, presenca(tab, EventoPresenca::Done, agora));
        assert!(state.notificacoes.itens().is_empty());

        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);

        let item = &state.notificacoes.itens()[0];
        assert_eq!(item.agente.as_deref(), Some("pi"));
        assert_eq!(item.titulo, "terminou o turno");
        assert_eq!(item.fonte, Fonte::Presenca);
    }

    #[test]
    fn repetir_estado_por_heartbeat_nao_notifica_de_novo() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            presenca(tab, EventoPresenca::AwaitingInput, agora),
        );
        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);
        let antes = state.notificacoes.itens().len();

        // Heartbeat do Pi reemite o mesmo estado: não pode acender de novo o badge nem
        // duplicar a notificação.
        let depois = agora + crate::notificacoes::ESPERA_OSC9 + std::time::Duration::from_secs(5);
        update(
            &mut state,
            Event::PresencaDeAgente {
                tab,
                agente: "pi".to_owned(),
                evento: EventoPresenca::AwaitingInput,
                pid: Some(99),
                fim: false,
                retomar: None,
                silenciar: false,
                agora: depois,
            },
        );
        liberar(&mut state, depois + crate::notificacoes::ESPERA_OSC9);

        assert_eq!(state.notificacoes.itens().len(), antes);
        assert_eq!(
            state.layout.panes()[0].tabs[0].agents[0].pids,
            vec![99],
            "o pid mais recente substitui o histórico"
        );
    }

    #[test]
    fn responder_a_pergunta_volta_para_trabalhando() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            presenca(tab, EventoPresenca::AwaitingInput, agora),
        );
        // O usuário entrou na aba para responder: o badge fica reconhecido.
        update(&mut state, Event::SelectTab(tab));
        assert!(state.layout.panes()[0].tabs[0].agents[0].reconhecido);

        // `ui_prompt_end` emite `busy` no meio do run: sai do cinza de espera.
        update(&mut state, presenca(tab, EventoPresenca::Busy, agora));
        let agente = &state.layout.panes()[0].tabs[0].agents[0];
        assert_eq!(agente.estado, Presenca::Trabalhando);
        assert!(!agente.reconhecido);
        assert_eq!(agente.exibicao(), Presenca::Trabalhando);
    }

    #[test]
    fn notify_rico_substitui_a_notificacao_de_presenca() {
        let mut state = State::new();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            presenca(tab, EventoPresenca::AwaitingInput, agora),
        );
        update(
            &mut state,
            Event::NotificacaoRica {
                tab,
                agente: "pi".to_owned(),
                titulo: "precisa".to_owned(),
                corpo: "permissão".to_owned(),
                silenciar: false,
                agora,
            },
        );
        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);

        assert_eq!(
            state.notificacoes.itens().len(),
            1,
            "o mesmo evento não avisa duas vezes"
        );
        assert_eq!(state.notificacoes.itens()[0].fonte, Fonte::Rico);
    }

    #[test]
    fn notificacao_segurada_de_aba_que_sumiu_e_descartada() {
        let mut state = State::new();
        let (repository, _) = repo_com_worktree(&mut state, "/tmp/a");
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();

        update(
            &mut state,
            Event::Osc9 {
                tab,
                texto: "acabou".to_owned(),
                silenciar: false,
                agora,
            },
        );
        update(&mut state, Event::RemoveRepository(repository));
        liberar(&mut state, agora + crate::notificacoes::ESPERA_OSC9);

        assert!(!state.tem_aba(tab));
        assert!(state.notificacoes.itens().is_empty());
    }

    #[test]
    fn remover_o_repositorio_da_tela_troca_para_a_worktree_que_sobrou() {
        let mut state = State::new();
        let (repo_a, wt_a) = repo_com_worktree(&mut state, "/tmp/a");
        let (_, wt_b) = repo_com_worktree(&mut state, "/tmp/b");

        update(&mut state, Event::SelectWorktree(wt_a));
        let pane = first_pane(&state);
        update(&mut state, Event::NewTab(pane));
        update(&mut state, Event::NewTab(pane));
        assert_eq!(state.layout.tabs_ids().count(), 3);

        update(&mut state, Event::RemoveRepository(repo_a));

        assert_eq!(state.selected_worktree, Some(wt_b));
        assert_eq!(
            state.layout.tabs_ids().count(),
            1,
            "a tela não pode continuar no layout do repositório que saiu"
        );
        assert!(
            !state.layouts.contains_key(&wt_a),
            "layout fantasma no mapa"
        );
    }

    #[test]
    fn fechar_aba_de_outra_worktree_fecha_e_limpa_a_notificacao() {
        let (mut state, _, ids) = com_worktrees();
        update(&mut state, Event::SelectWorktree(ids[0]));
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();
        update(
            &mut state,
            Event::Notificar {
                tab,
                titulo: "acabou".to_owned(),
                corpo: String::new(),
                fonte: Fonte::Sino,
                silenciar: false,
                agora,
            },
        );

        // A aba fica guardada na worktree que saiu da tela; fechar pelo id alcança o layout dela
        // sem mexer no layout ativo nem no foco.
        update(&mut state, Event::SelectWorktree(ids[1]));
        let ativo_antes = state.layout.clone();
        let foco_antes = state.focused;
        update(&mut state, Event::CloseTab(tab));

        assert!(!state.tem_aba(tab), "a aba guardada fecha");
        assert_eq!(state.layout, ativo_antes, "o layout ativo não muda");
        assert_eq!(state.focused, foco_antes, "o foco ativo não muda");
        assert!(
            state
                .layouts
                .get(&ids[0])
                .is_none_or(|layout| layout.tabs_ids().count() == 0),
            "o layout guardado fica sem abas"
        );
        assert!(
            state.notificacoes.itens().is_empty(),
            "notificação da aba fechada sai do histórico"
        );
    }

    #[test]
    fn apagar_worktree_que_o_git_recusou_mantem_o_historico() {
        let (mut state, _, ids) = com_worktrees();
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();
        update(
            &mut state,
            Event::Notificar {
                tab,
                titulo: "acabou".to_owned(),
                corpo: String::new(),
                fonte: Fonte::Sino,
                silenciar: false,
                agora,
            },
        );

        update(&mut state, Event::DeleteWorktree(ids[0]));
        update(
            &mut state,
            Event::WorktreeDeleteFailed("worktree suja".to_owned()),
        );

        assert!(state.worktree_location(ids[0]).is_some());
        assert_eq!(
            state.notificacoes.itens().len(),
            1,
            "a worktree continua no app: o histórico dela também"
        );
    }

    #[test]
    fn salto_para_notificacao_troca_de_worktree_e_recarrega_os_scripts() {
        let (mut state, repository, ids) = com_worktrees();
        update(&mut state, Event::SelectWorktree(ids[1]));
        let tab = state.layout.panes()[0].tabs[0].id;
        let agora = Instant::now();
        let id =
            state
                .notificacoes
                .inserir(tab, Some(ids[1]), None, "acabou", "", Fonte::Sino, agora);

        update(&mut state, Event::SelectWorktree(ids[0]));
        let commands = update(&mut state, Event::AbrirNotificacao(id));

        assert_eq!(state.selected_worktree, Some(ids[1]));
        assert!(
            commands.iter().any(|comando| matches!(
                comando,
                Command::LoadScripts { repository: dono, .. } if *dono == repository
            )),
            "o botão de rodar é do repositório da worktree nova"
        );
    }

    #[test]
    fn assinatura_ui_muda_com_o_que_aparece_na_tela() {
        let (mut state, _repository, ids) = com_worktrees();
        let antes = assinatura_ui(&state);

        // Mudança visível no domínio (branch da worktree): muda a assinatura.
        update(
            &mut state,
            Event::WorktreeBranch {
                worktree: ids[0],
                branch: Some("branch-assinatura".to_owned()),
            },
        );
        let depois = assinatura_ui(&state);
        assert_ne!(depois, antes);

        // Evento repetido com o mesmo valor não muda nada.
        update(
            &mut state,
            Event::WorktreeBranch {
                worktree: ids[0],
                branch: Some("branch-assinatura".to_owned()),
            },
        );
        assert_eq!(assinatura_ui(&state), depois);

        // Mudança só de domínio não persistido (erro de integração) também conta.
        state.last_error = Some("falhou".to_owned());
        assert_ne!(assinatura_ui(&state), depois);
    }
}

#[cfg(test)]
mod atencao_event_tests {
    use super::*;
    use crate::{
        Layout, Pane, Tab,
        agente::{Agente, Origem},
        notificacoes::{Fonte, Notificacoes},
    };
    use std::time::Instant;

    fn estado_com_duas_abas() -> (State, PaneId, TabId, TabId) {
        let mut state = State::default();
        let pane = PaneId::from_raw(1);
        let primeira = TabId::from_raw(10);
        let segunda = TabId::from_raw(11);
        let mut folha = Pane::with_tab(pane, Tab::new(primeira, "a"));
        folha.push(Tab::new(segunda, "b"));
        folha.selected = Some(primeira);
        state.layout = Layout::Pane(folha);
        state.focused = Some(pane);
        (state, pane, primeira, segunda)
    }

    #[test]
    fn focar_superficie_seleciona_a_aba_e_marca_como_vista() {
        let (mut state, pane, primeira, segunda) = estado_com_duas_abas();
        state.notificacoes = Notificacoes::new(None);
        state.notificacoes.inserir(
            segunda,
            None,
            Some("pi"),
            "aviso",
            "",
            Fonte::Presenca,
            Instant::now(),
        );
        if let Layout::Pane(p) = &mut state.layout {
            p.tabs[1]
                .agents
                .push(Agente::novo("pi", Presenca::Aguardando, Origem::Osc3008));
        }
        assert_eq!(state.notificacoes.nao_lidas(None), 1);
        assert_eq!(
            state.layout.pane(pane).and_then(|p| p.selected),
            Some(primeira)
        );

        update(
            &mut state,
            Event::FocarSuperficie {
                tab: segunda,
                worktree: None,
            },
        );

        let p = state.layout.pane(pane).expect("painel");
        assert_eq!(p.selected, Some(segunda));
        assert_eq!(state.notificacoes.nao_lidas(None), 0);
        assert!(p.tabs[1].agents[0].reconhecido);
    }

    #[test]
    fn marcar_atencao_lida_marca_so_o_agente_escolhido() {
        let (mut state, _, primeira, _) = estado_com_duas_abas();
        state.notificacoes = Notificacoes::new(None);
        let agora = Instant::now();
        state
            .notificacoes
            .inserir(primeira, None, Some("pi"), "pi", "", Fonte::Presenca, agora);
        state.notificacoes.inserir(
            primeira,
            None,
            Some("codex"),
            "codex",
            "",
            Fonte::Presenca,
            agora,
        );
        if let Layout::Pane(p) = &mut state.layout {
            p.tabs[0]
                .agents
                .push(Agente::novo("pi", Presenca::Aguardando, Origem::Osc3008));
            p.tabs[0]
                .agents
                .push(Agente::novo("codex", Presenca::Concluido, Origem::Osc3008));
        }

        update(
            &mut state,
            Event::MarcarAtencaoLida {
                tab: primeira,
                agente: Some("pi".to_owned()),
            },
        );

        assert_eq!(state.notificacoes.nao_lidas(None), 1);
        let Layout::Pane(p) = &state.layout else {
            panic!("esperava folha");
        };
        assert!(p.tabs[0].agents[0].reconhecido);
        assert!(!p.tabs[0].agents[1].reconhecido);
    }
}
