//! Eventos e o `update` puro.

use std::path::PathBuf;

use crate::{
    Command, State,
    id::{PaneId, RepoId, TabId, WorktreeId},
    layout::{Axis, Direction},
    repo::{RepoKind, Repository, Worktree, WorktreeEntry},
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
    /// Abre um repositório ou pasta (o `kind` já foi classificado por quem chamou).
    OpenRepository { path: PathBuf, kind: RepoKind },
    /// Worktrees lidas do git para um repositório.
    WorktreesLoaded {
        repository: RepoId,
        entries: Vec<WorktreeEntry>,
    },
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
}

/// Aplica um evento e devolve os comandos de I/O a executar.
pub fn update(state: &mut State, event: Event) -> Vec<Command> {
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
            let Some(pane_id) = state
                .layout
                .panes()
                .into_iter()
                .find(|pane| pane.tabs.iter().any(|t| t.id == tab))
                .map(|pane| pane.id)
            else {
                return Vec::new();
            };

            if let Some(pane) = state.layout.pane_mut(pane_id) {
                pane.remove(tab);
            }

            // Painel sem abas com irmão na tela: some com a divisão e o foco vai para o vizinho.
            // Painel único pode ficar vazio (estado válido, `01` §4).
            let empty = state
                .layout
                .pane(pane_id)
                .is_none_or(|pane| pane.tabs.is_empty());

            if empty && state.layout.panes().len() > 1 {
                let mut order: Vec<PaneId> = state.layout.panes().iter().map(|p| p.id).collect();
                let index = order.iter().position(|id| *id == pane_id).unwrap_or(0);
                order.remove(index);

                if let Some(layout) = state.layout.without_pane(pane_id) {
                    state.layout = layout;
                }

                let next = order
                    .get(index.saturating_sub(1))
                    .or_else(|| order.first())
                    .copied();
                state.focused = next;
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
            if state.layout.pane(pane).is_some() {
                state.focused = Some(pane);
            }
        }
        Event::OpenRepository { path, kind } => {
            // Abrir o mesmo caminho de novo é idempotente: só relê as worktrees.
            if let Some(existing) = state.repositories.iter().find(|repo| repo.path == path) {
                return vec![Command::LoadWorktrees {
                    repository: existing.id,
                    path,
                }];
            }

            let id = RepoId::new(state.next_id());
            state.repositories.push(Repository {
                id,
                name: Repository::name_from_path(&path),
                path: path.clone(),
                kind,
                worktrees: Vec::new(),
            });

            return vec![Command::LoadWorktrees {
                repository: id,
                path,
            }];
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

            let worktrees: Vec<Worktree> = entries
                .into_iter()
                .map(|entry| Worktree {
                    id: WorktreeId::new(state.next_id()),
                    name: entry.name,
                    path: entry.path,
                    branch: entry.branch,
                    is_main: entry.is_main,
                    pinned: false,
                    archived: false,
                })
                .collect();

            state.repositories[index].worktrees = worktrees;

            if state.selected_worktree.is_none()
                && let Some(first) = state.repositories[index]
                    .worktrees
                    .first()
                    .map(|worktree| worktree.id)
            {
                state.select_worktree(first);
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
                    remove_repository(state, repo);
                }
                return Vec::new();
            }

            return vec![Command::RemoveWorktree { root, path, branch }];
        }
        Event::WorktreeDeleteFailed(message) => {
            state.last_error = Some(message);
        }
        Event::RemoveRepository(id) => {
            remove_repository(state, id);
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
                state.select_worktree(id);
            }
        }
        Event::AdjustSplit { pane, delta } => {
            state.layout.adjust_split_for(pane, delta);
        }
        Event::CycleTab(direction) => {
            let focused = state.focused;
            if let Some(pane) = focused.and_then(|id| state.layout.pane_mut(id))
                && pane.tabs.len() > 1
            {
                let current = pane.selected_index().unwrap_or(0);
                let next = match direction {
                    Direction::Next => (current + 1) % pane.tabs.len(),
                    Direction::Previous => (current + pane.tabs.len() - 1) % pane.tabs.len(),
                };
                pane.selected = Some(pane.tabs[next].id);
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
            }
        }
    }

    Vec::new()
}

/// Tira o repositório do estado e conserta a seleção.
fn remove_repository(state: &mut State, id: RepoId) {
    state.repositories.retain(|repo| repo.id != id);

    let selection_still_valid = state
        .selected_worktree
        .is_some_and(|selected| state.worktree_location(selected).is_some());

    if !selection_still_valid {
        state.selected_worktree = state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .map(|worktree| worktree.id)
            .next();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bucket, Layout};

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
        assert_eq!(commands.len(), 1);
        assert!(matches!(commands[0], Command::LoadWorktrees { .. }));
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
        assert_eq!(commands.len(), 1);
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

        assert!(commands.is_empty());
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
}
