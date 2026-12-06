//! Eventos e o `update` puro.

use crate::{
    Command, State,
    id::{PaneId, TabId},
    layout::{Axis, Direction},
};

/// Tudo o que pode acontecer com o estado. Cada mutação é um evento nomeado com payload
/// (`specs/001-arapua/01-conceitos-e-arquitetura.md` §6).
#[derive(Debug, Clone, PartialEq, Eq)]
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
            if let Some(pane) = state
                .layout
                .panes()
                .into_iter()
                .find(|pane| pane.tabs.iter().any(|t| t.id == tab))
                .map(|pane| pane.id)
                && let Some(pane) = state.layout.pane_mut(pane)
            {
                pane.remove(tab);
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
