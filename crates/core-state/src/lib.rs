//! Estado do app no modelo unidirecional do `specs/001-arapua/plan.md`:
//!
//! ```text
//! State ──(Event)──► update(&mut State, Event) -> Vec<Command>
//! ```
//!
//! Regras desta crate: nenhum I/O, nenhuma dependência de UI, `update` puro. Tudo o que sai daqui
//! e toca o mundo é `Command`, executado por quem chama.

use std::collections::HashMap;

pub mod agenda;
pub mod agente;
pub mod atencao;
mod event;
mod id;
mod layout;
mod names;
pub mod notificacoes;
pub mod paleta;
mod repo;
pub mod script;

pub use event::{Event, assinatura_ui, update};
pub use id::{PaneId, RepoId, TabId, WorktreeId};
pub use layout::{Axis, Direction, Layout, Pane, Restauracao, Retomada, Split, Tab};
pub use names::worktree_name;
pub use notificacoes::{Notificacao, Notificacoes};
pub use repo::{Bucket, RepoKind, Repository, Worktree, WorktreeEntry};
pub use script::{Efetivo, Escopo, Script, TipoScript};

/// Estado completo do app.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// Topologia de painéis e abas da worktree ativa.
    pub layout: Layout,
    /// Layout guardado de cada worktree que não está ativa.
    pub layouts: HashMap<WorktreeId, Layout>,
    /// Painel com foco.
    pub focused: Option<PaneId>,
    /// Repositórios na sidebar, na ordem de entrada.
    pub repositories: Vec<Repository>,
    /// Worktree selecionada (o detalhe mostra ela).
    pub selected_worktree: Option<WorktreeId>,
    /// Último erro de integração, mostrado na barra de status.
    pub last_error: Option<String>,
    /// Notificações do processo (não vão para o disco).
    pub notificacoes: Notificacoes,
    /// Scripts efetivos do repositório da worktree ativa (repo + globais).
    pub scripts: Vec<Efetivo>,
    next_id: u64,
}

impl State {
    /// Estado inicial: um painel, uma aba, foco nele.
    pub fn new() -> Self {
        let mut state = Self::default();
        let pane = state.new_pane_id();
        let tab = state.new_tab("terminal 1");
        state.layout = Layout::leaf(pane, tab);
        state.focused = Some(pane);
        state
    }

    /// Garante que o contador passe do maior id restaurado (o próximo id não colide).
    pub(crate) fn avancar_para(&mut self, id: u64) {
        if id > self.next_id {
            self.next_id = id;
        }
    }

    pub(crate) fn next_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub(crate) fn new_pane_id(&mut self) -> PaneId {
        PaneId::new(self.next_id())
    }

    pub(crate) fn new_tab_id(&mut self) -> TabId {
        TabId::new(self.next_id())
    }

    /// Worktree mutável pelo id, com o repositório dono.
    pub(crate) fn worktree_mut(&mut self, id: WorktreeId) -> Option<&mut Worktree> {
        self.repositories
            .iter_mut()
            .flat_map(|repo| repo.worktrees.iter_mut())
            .find(|worktree| worktree.id == id)
    }

    /// Worktree dona de uma aba (a ativa ou uma guardada).
    #[must_use]
    pub fn worktree_of_tab(&self, tab: TabId) -> Option<WorktreeId> {
        if self.layout.pane_of_tab(tab).is_some() {
            return self.selected_worktree;
        }

        self.layouts
            .iter()
            .find(|(_, layout)| layout.pane_of_tab(tab).is_some())
            .map(|(worktree, _)| *worktree)
    }

    /// A aba ainda existe em algum layout.
    #[must_use]
    pub fn tem_aba(&self, tab: TabId) -> bool {
        std::iter::once(&self.layout)
            .chain(self.layouts.values())
            .any(|layout| layout.pane_of_tab(tab).is_some())
    }

    /// Worktree e repositório dono, imutáveis.
    pub fn worktree_location(&self, id: WorktreeId) -> Option<(&Repository, &Worktree)> {
        self.repositories.iter().find_map(|repo| {
            repo.worktrees
                .iter()
                .find(|worktree| worktree.id == id)
                .map(|worktree| (repo, worktree))
        })
    }

    /// Cria uma aba com o título dado (o chamador numera dentro do painel).
    /// Layout novo: um painel com uma aba.
    pub(crate) fn fresh_layout(&mut self) -> Layout {
        let pane = self.new_pane_id();
        let tab = self.new_tab("terminal 1");
        Layout::leaf(pane, tab)
    }

    /// Troca a worktree ativa, guardando o layout da anterior e recuperando o da nova.
    ///
    /// Cada worktree tem o seu layout (e, portanto, as suas abas e sessões de terminal):
    /// `specs/001-arapua/01-conceitos-e-arquitetura.md` §1.
    pub(crate) fn select_worktree(&mut self, id: WorktreeId) {
        if self.selected_worktree == Some(id) {
            return;
        }

        if let Some(previous) = self.selected_worktree {
            self.layouts.insert(previous, self.layout.clone());
        }

        self.selected_worktree = Some(id);
        self.layout = match self.layouts.remove(&id) {
            Some(layout) => layout,
            None => self.fresh_layout(),
        };
        self.focused = self.layout.panes().first().map(|pane| pane.id);
    }

    pub(crate) fn new_tab(&mut self, title: impl Into<String>) -> Tab {
        let id = self.new_tab_id();
        Tab::new(id, title)
    }
}

/// Comando de I/O devolvido pelo `update`, executado por quem chama.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Ler as worktrees do repositório (o chamador consulta o git e devolve
    /// `Event::WorktreesLoaded`).
    LoadWorktrees {
        /// Repositório a consultar.
        repository: RepoId,
        /// Caminho no disco.
        path: std::path::PathBuf,
    },
    /// Criar uma worktree (`git worktree add -b <branch> <path> <base>`).
    CreateWorktree {
        /// Repositório dono.
        repository: RepoId,
        /// Raiz do repositório.
        root: std::path::PathBuf,
        /// Branch nova.
        branch: String,
        /// Diretório da worktree nova.
        path: std::path::PathBuf,
        /// Ref base.
        base: String,
    },
    /// Gravar o estado dos layouts (`state.json`), pedido por toda mutação de layout.
    SaveState,
    /// Ler os scripts efetivos do repositório (repo + globais) e devolver `ScriptsLoaded`.
    LoadScripts {
        /// Repositório consultado.
        repository: RepoId,
        /// Raiz do repositório (onde mora `.arapua/scripts.json`).
        raiz: std::path::PathBuf,
    },
    /// Gravar a recência da palette (`palette.json`), com o debounce de quem chama.
    SaveRecencia,
    /// Rodar um script numa aba própria (`03` §4.2).
    RunScript {
        /// Aba criada (o chamador sobe a PTY nela).
        tab: TabId,
        /// Script a rodar.
        script: Script,
        /// Onde ele foi definido.
        escopo: Escopo,
    },
    /// Remover uma worktree (`git worktree remove` e, opcionalmente, a branch).
    RemoveWorktree {
        /// Raiz do repositório.
        root: std::path::PathBuf,
        /// Diretório da worktree.
        path: std::path::PathBuf,
        /// Branch a apagar junto, se houver.
        branch: Option<String>,
    },
}
