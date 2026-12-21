//! Fila única de atenção: agentes e superfícies esperando o usuário, do mais antigo ao mais novo.
//!
//! Puro: recebe o `State` e devolve os itens já deduplicados por superfície/agente. O app resolve
//! o nome da worktree e o tempo relativo.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::{
    State,
    agente::Presenca,
    id::{TabId, WorktreeId},
};

/// Um item da fila de atenção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Superfície que espera.
    pub tab: TabId,
    /// Worktree dona da superfície, quando conhecida.
    pub worktree: Option<WorktreeId>,
    /// Agente que espera; `None` para a superfície como um todo (sino, OSC 9…).
    pub agente: Option<String>,
    /// Título curto para a lista.
    pub titulo: String,
    /// Notificação mais recente desse item, quando houver.
    pub notificacao: Option<u64>,
    /// Início da espera (primeira notificação não lida); `None` quando não há relógio.
    pub desde: Option<Instant>,
}

#[derive(Default)]
struct Acumulado {
    worktree: Option<WorktreeId>,
    titulo: String,
    notificacao: Option<u64>,
    desde: Option<Instant>,
}

/// Monta a lista de atenção ordenada por tempo de espera (mais antigo primeiro).
#[must_use]
pub fn itens(state: &State) -> Vec<Item> {
    let mut mapa: BTreeMap<(TabId, Option<String>), Acumulado> = BTreeMap::new();

    // Notificações não lidas: uma linha por (aba, agente), com o início mais antigo e o título
    // da mais recente.
    for notificacao in state.notificacoes.itens().iter().filter(|item| !item.lida) {
        if !state.tem_aba(notificacao.tab) {
            continue;
        }
        let chave = (notificacao.tab, notificacao.agente.clone());
        let entrada = mapa.entry(chave).or_default();
        if entrada.worktree.is_none() {
            entrada.worktree = notificacao
                .worktree
                .or_else(|| state.worktree_of_tab(notificacao.tab));
        }
        entrada.titulo = notificacao.titulo.clone();
        entrada.notificacao = Some(
            entrada
                .notificacao
                .map_or(notificacao.id, |atual| atual.max(notificacao.id)),
        );
        entrada.desde = Some(
            entrada
                .desde
                .map_or(notificacao.quando, |atual| atual.min(notificacao.quando)),
        );
    }

    // Agentes esperando: entram mesmo sem notificação (ex.: silenciado ou presença veio antes).
    for (worktree, layout) in std::iter::once((state.selected_worktree, &state.layout))
        .chain(state.layouts.iter().map(|(id, layout)| (Some(*id), layout)))
    {
        for pane in layout.panes() {
            for tab in &pane.tabs {
                for agente in &tab.agents {
                    if !agente.precisa_de_atencao() {
                        continue;
                    }
                    let chave = (tab.id, Some(agente.id.clone()));
                    let entrada = mapa.entry(chave).or_insert_with(|| Acumulado {
                        worktree,
                        titulo: titulo_do_estado(agente.estado),
                        notificacao: None,
                        desde: None,
                    });
                    if entrada.worktree.is_none() {
                        entrada.worktree = worktree;
                    }
                    if entrada.titulo.is_empty() {
                        entrada.titulo = titulo_do_estado(agente.estado);
                    }
                }
            }
        }
    }

    let mut itens: Vec<Item> = mapa
        .into_iter()
        .filter_map(|((tab, agente), acumulado)| {
            state.tem_aba(tab).then_some(Item {
                tab,
                worktree: acumulado.worktree,
                agente,
                titulo: if acumulado.titulo.is_empty() {
                    "esperando você".to_owned()
                } else {
                    acumulado.titulo
                },
                notificacao: acumulado.notificacao,
                desde: acumulado.desde,
            })
        })
        .collect();

    itens.sort_by(|a, b| {
        a.desde
            .is_none()
            .cmp(&b.desde.is_none())
            .then_with(|| a.desde.cmp(&b.desde))
            .then_with(|| a.tab.get().cmp(&b.tab.get()))
            .then_with(|| a.agente.cmp(&b.agente))
    });

    itens
}

fn titulo_do_estado(estado: Presenca) -> String {
    match estado {
        Presenca::Aguardando => "aguardando você".to_owned(),
        Presenca::Concluido => "terminou o turno".to_owned(),
        Presenca::Erro => "programa com erro".to_owned(),
        _ => "esperando você".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Layout, Pane, Tab,
        agente::{Agente, Origem},
        notificacoes::{Fonte, Notificacoes},
    };
    use std::time::{Duration, Instant};

    fn estado_com_duas_abas() -> State {
        let mut state = State::default();
        let mut pane = Pane::with_tab(
            crate::PaneId::from_raw(1),
            Tab::new(TabId::from_raw(10), "a"),
        );
        pane.push(Tab::new(TabId::from_raw(11), "b"));
        state.layout = Layout::Pane(pane);
        state
    }

    #[test]
    fn ordena_pelo_inicio_da_espera_e_deduplica_aba_agente() {
        let mut state = estado_com_duas_abas();
        state.notificacoes = Notificacoes::new(None);
        let agora = Instant::now();
        state.notificacoes.inserir(
            TabId::from_raw(11),
            None,
            Some("pi"),
            "depois",
            "",
            Fonte::Presenca,
            agora,
        );
        state.notificacoes.inserir(
            TabId::from_raw(10),
            None,
            Some("codex"),
            "primeiro",
            "",
            Fonte::Presenca,
            agora - Duration::from_secs(10),
        );
        state.notificacoes.inserir(
            TabId::from_raw(10),
            None,
            Some("codex"),
            "mais novo",
            "",
            Fonte::Presenca,
            agora,
        );

        let lista = itens(&state);
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].titulo, "mais novo");
        assert_eq!(lista[0].agente.as_deref(), Some("codex"));
        assert_eq!(lista[1].agente.as_deref(), Some("pi"));
    }

    #[test]
    fn agente_esperando_sem_notificacao_entra_na_fila() {
        let mut state = estado_com_duas_abas();
        if let Layout::Pane(pane) = &mut state.layout {
            pane.tabs[0].agents.push(Agente::novo(
                "claude-code",
                Presenca::Aguardando,
                Origem::Osc3008,
            ));
        }

        let lista = itens(&state);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].tab, TabId::from_raw(10));
        assert_eq!(lista[0].agente.as_deref(), Some("claude-code"));
        assert_eq!(lista[0].titulo, "aguardando você");
        assert_eq!(lista[0].notificacao, None);
    }
}
