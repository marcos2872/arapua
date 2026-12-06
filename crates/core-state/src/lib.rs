//! Estado do app no modelo unidirecional do `specs/001-arapua/plan.md`:
//!
//! ```text
//! State ──(Event)──► update(&mut State, Event) -> Vec<Command>
//! ```
//!
//! Regras desta crate: nenhum I/O, nenhuma dependência de UI, `update` puro. Tudo o que sai daqui
//! e toca o mundo é `Command`, executado por quem chama.

mod event;
mod id;
mod layout;

pub use event::{Event, update};
pub use id::{PaneId, TabId};
pub use layout::{Axis, Direction, Layout, Pane, Split, Tab};

/// Estado completo do app.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// Topologia de painéis e abas.
    pub layout: Layout,
    /// Painel com foco.
    pub focused: Option<PaneId>,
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

    /// Cria uma aba com o título dado (o chamador numera dentro do painel).
    pub(crate) fn new_tab(&mut self, title: impl Into<String>) -> Tab {
        let id = self.new_tab_id();
        Tab::new(id, title)
    }
}

/// Comando de I/O devolvido pelo `update`.
///
/// Vazio enquanto a fase 1 não tem integração: o layout inteiro é estado puro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {}
