//! Layout: árvore binária de splits, painéis e abas.
//!
//! Um worktree tem exatamente um layout, com pelo menos um painel. Cada painel tem a sua própria
//! lista de abas e a sua aba selecionada — não existe "lista de abas do worktree"
//! (`specs/001-arapua/01-conceitos-e-arquitetura.md` §4).

use crate::{
    agente::Agente,
    id::{PaneId, TabId, WorktreeId},
};
use serde::{Deserialize, Serialize};

/// Direção de um split.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    /// Um painel ao lado do outro (split à direita).
    Horizontal,
    /// Um painel acima do outro (split abaixo).
    Vertical,
}

/// Direção do foco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Próximo painel na ordem de leitura (esquerda → direita, cima → baixo).
    Next,
    /// Painel anterior.
    Previous,
}

/// Uma aba de terminal.
///
/// É também o formato gravado em `state.json`: campo que falta vira padrão, campo desconhecido é
/// ignorado (`04` §5.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    /// Identificador imutável.
    pub id: TabId,
    /// Título exibido (custom > reportado > automático, ver `01` §4).
    #[serde(default)]
    pub title: String,
    /// Agentes presentes nesta superfície, para o badge sobreviver ao relançamento
    /// (`04` §2.3; eles só emitem `session_start` uma vez por processo).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<Agente>,
    /// Diretório do shell (último `OSC 7`): é onde a aba reabre depois de reiniciar a máquina.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Comando que retoma o agente desta aba (o hook manda pelo `OSC 3008`), se houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retomada: Option<Retomada>,
}

impl Tab {
    /// Aba com título.
    pub fn new(id: TabId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            agents: Vec::new(),
            cwd: None,
            retomada: None,
        }
    }
}

/// Como reabrir o agente que estava nesta aba (`03` §5.2).
///
/// É o que sobrevive a um reboot: o processo morre com a máquina, a conversa não — o agente
/// volta pelo próprio `--resume`/`--session`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Retomada {
    /// Agente dono do comando (`pi`, `claude`, `codex`, `opencode`).
    pub agente: String,
    /// Linha de comando completa, já validada por quem a recebeu (`OSC 3008`).
    pub comando: String,
}

/// Folha da árvore: um painel com abas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pane {
    /// Identificador imutável.
    pub id: PaneId,
    /// Abas na ordem do strip.
    #[serde(default)]
    pub tabs: Vec<Tab>,
    /// Aba selecionada; `None` quando o painel ficou sem abas.
    #[serde(default)]
    pub selected: Option<TabId>,
}

impl Pane {
    /// Painel com uma aba.
    pub fn with_tab(id: PaneId, tab: Tab) -> Self {
        Self {
            id,
            selected: Some(tab.id),
            tabs: vec![tab],
        }
    }

    /// Índice da aba selecionada.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected
            .and_then(|id| self.tabs.iter().position(|t| t.id == id))
    }

    /// Aba selecionada.
    pub fn selected_tab(&self) -> Option<&Tab> {
        self.selected_index().map(|index| &self.tabs[index])
    }

    /// Adiciona a aba e a seleciona.
    pub fn push(&mut self, tab: Tab) {
        self.selected = Some(tab.id);
        self.tabs.push(tab);
    }

    /// Remove a aba. Se era a selecionada, seleciona a vizinha (anterior, senão a próxima).
    pub fn remove(&mut self, id: TabId) {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };

        self.tabs.remove(index);

        if self.selected == Some(id) {
            let next =
                index
                    .checked_sub(1)
                    .filter(|i| *i < self.tabs.len())
                    .or(if self.tabs.is_empty() {
                        None
                    } else {
                        Some(index.min(self.tabs.len() - 1))
                    });
            self.selected = next.map(|i| self.tabs[i].id);
        }
    }
}

/// Nó interno da árvore.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Split {
    /// Direção da divisão.
    pub axis: Axis,
    /// Fração ocupada pelo primeiro filho (0.1–0.9).
    pub ratio: f32,
    /// Primeiro filho (esquerda ou acima).
    pub first: Box<Layout>,
    /// Segundo filho (direita ou abaixo).
    pub second: Box<Layout>,
}

/// Árvore de layout de um worktree.
///
/// A forma no disco é a desta enum: `{"pane": …}` ou `{"split": …}` (`fase-4-plano.md` §4.3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// Painel (folha).
    Pane(Pane),
    /// Divisão (nó interno).
    Split(Split),
}

/// Layout lido do disco: onde ele entra e qual painel fica com o foco.
#[derive(Debug, Clone, PartialEq)]
pub struct Restauracao {
    /// Worktree dona do layout; `None` é o layout raiz (sem worktree selecionada).
    pub worktree: Option<WorktreeId>,
    /// Árvore como foi gravada.
    pub layout: Layout,
    /// Painel com foco ao restaurar.
    pub foco: Option<PaneId>,
}

/// Fração padrão de um split novo.
pub const DEFAULT_RATIO: f32 = 0.5;
/// Menor fração permitida para um painel.
pub const MIN_RATIO: f32 = 0.1;
/// Maior fração permitida para um painel.
pub const MAX_RATIO: f32 = 0.9;

impl Default for Layout {
    fn default() -> Self {
        Self::Pane(Pane {
            id: PaneId::new(0),
            tabs: Vec::new(),
            selected: None,
        })
    }
}

impl Layout {
    /// Layout de uma folha com uma aba.
    pub fn leaf(pane: PaneId, tab: Tab) -> Self {
        Self::Pane(Pane::with_tab(pane, tab))
    }

    /// Todos os painéis, na ordem de leitura.
    pub fn panes(&self) -> Vec<&Pane> {
        let mut panes = Vec::new();
        self.collect_panes(&mut panes);
        panes
    }

    fn collect_panes<'a>(&'a self, panes: &mut Vec<&'a Pane>) {
        match self {
            Layout::Pane(pane) => panes.push(pane),
            Layout::Split(split) => {
                split.first.collect_panes(panes);
                split.second.collect_panes(panes);
            }
        }
    }

    /// Painel com o id, se existir.
    pub fn pane(&self, id: PaneId) -> Option<&Pane> {
        self.panes().into_iter().find(|pane| pane.id == id)
    }

    /// Painel com o id, mutável.
    pub fn pane_mut(&mut self, id: PaneId) -> Option<&mut Pane> {
        match self {
            Layout::Pane(pane) => (pane.id == id).then_some(pane),
            Layout::Split(split) => split
                .first
                .pane_mut(id)
                .or_else(|| split.second.pane_mut(id)),
        }
    }

    /// Ids de todas as abas da árvore, na ordem de leitura.
    pub fn tabs_ids(&self) -> impl Iterator<Item = TabId> + '_ {
        self.panes()
            .into_iter()
            .flat_map(|pane| pane.tabs.iter().map(|tab| tab.id))
    }

    /// Maior id (painel ou aba) da árvore.
    ///
    /// O contador do `State` precisa ficar acima dele, senão a próxima aba criada colide com uma
    /// restaurada.
    #[must_use]
    pub fn maior_id(&self) -> u64 {
        match self {
            Self::Pane(pane) => pane
                .tabs
                .iter()
                .map(|tab| tab.id.get())
                .chain(std::iter::once(pane.id.get()))
                .max()
                .unwrap_or(0),
            Self::Split(split) => split.first.maior_id().max(split.second.maior_id()),
        }
    }

    /// Ids de painel e de aba existem (diferentes de zero) e não se repetem.
    ///
    /// Registro com id repetido é descartado em vez de derrubar o arquivo (`04` §5.8).
    #[must_use]
    pub fn ids_validos(&self) -> bool {
        let mut vistos: Vec<u64> = Vec::new();

        for pane in self.panes() {
            if pane.id.get() == 0 {
                return false;
            }
            vistos.push(pane.id.get());

            for tab in &pane.tabs {
                if tab.id.get() == 0 {
                    return false;
                }
                vistos.push(tab.id.get());
            }
        }

        let mut ordenados = vistos.clone();
        ordenados.sort_unstable();
        ordenados.dedup();

        ordenados.len() == vistos.len()
    }

    /// Traz as razões de volta ao intervalo permitido (arquivo editado à mão, `04` §5.1).
    pub fn normalizar(&mut self) {
        if let Self::Split(split) = self {
            split.ratio = if split.ratio.is_finite() {
                split.ratio.clamp(MIN_RATIO, MAX_RATIO)
            } else {
                DEFAULT_RATIO
            };
            split.first.normalizar();
            split.second.normalizar();
        }
    }

    /// Painel da aba, se existir.
    pub fn pane_of_tab(&self, id: TabId) -> Option<&Pane> {
        self.panes()
            .into_iter()
            .find(|pane| pane.tabs.iter().any(|tab| tab.id == id))
    }

    /// Descarta os registros de agente que não dá para verificar (`agente::sanear`).
    ///
    /// Layout gravado de worktree que não abriu no boot é regravado como veio; sem isso um badge
    /// fantasma sem `pid` sobrevive para sempre no arquivo.
    pub fn sanear_agentes(&mut self) {
        match self {
            Self::Pane(pane) => {
                for tab in &mut pane.tabs {
                    crate::agente::sanear(&mut tab.agents);
                }
            }
            Self::Split(split) => {
                split.first.sanear_agentes();
                split.second.sanear_agentes();
            }
        }
    }

    /// Tira a presença de agente de todas as abas (o snapshot da demo não vai para o disco).
    pub fn limpar_agentes(&mut self) {
        match self {
            Self::Pane(pane) => {
                for tab in &mut pane.tabs {
                    tab.agents.clear();
                }
            }
            Self::Split(split) => {
                split.first.limpar_agentes();
                split.second.limpar_agentes();
            }
        }
    }

    /// Troca a folha `target` por um split com uma folha nova à direita/abaixo.
    ///
    /// Devolve `true` se o painel existia.
    pub fn split(&mut self, target: PaneId, axis: Axis, new_pane: Pane) -> bool {
        match self {
            Layout::Pane(pane) if pane.id == target => {
                let first = Layout::Pane(pane.clone());
                *self = Layout::Split(Split {
                    axis,
                    ratio: DEFAULT_RATIO,
                    first: Box::new(first),
                    second: Box::new(Layout::Pane(new_pane)),
                });
                true
            }
            Layout::Pane(_) => false,
            Layout::Split(split) => {
                split.first.split(target, axis, new_pane.clone())
                    || split.second.split(target, axis, new_pane)
            }
        }
    }

    /// O layout contém o painel?
    pub fn contains_pane(&self, target: PaneId) -> bool {
        self.pane(target).is_some()
    }

    /// Devolve o layout sem o painel, promovendo o irmão dele.
    ///
    /// `None` quando a árvore inteira era só esse painel (o chamador decide o que fazer).
    pub fn without_pane(&self, target: PaneId) -> Option<Layout> {
        if !self.contains_pane(target) {
            return Some(self.clone());
        }

        match self {
            Layout::Pane(_) => None,
            Layout::Split(split) => {
                match (
                    split.first.without_pane(target),
                    split.second.without_pane(target),
                ) {
                    (None, Some(second)) => Some(second),
                    (Some(first), None) => Some(first),
                    (Some(first), Some(second)) => Some(Layout::Split(Split {
                        axis: split.axis,
                        ratio: split.ratio,
                        first: Box::new(first),
                        second: Box::new(second),
                    })),
                    (None, None) => None,
                }
            }
        }
    }

    /// Ajusta a razão do split que contém diretamente o painel.
    ///
    /// `delta` positivo engorda o primeiro filho. Devolve `false` quando o painel não está
    /// num split (painel único) — o chamador ignora.
    pub fn adjust_split_for(&mut self, target: PaneId, delta: f32) -> bool {
        match self {
            Layout::Pane(_) => false,
            Layout::Split(split) => {
                let first = matches!(&*split.first, Layout::Pane(pane) if pane.id == target);
                let second = matches!(&*split.second, Layout::Pane(pane) if pane.id == target);

                if first {
                    split.ratio = (split.ratio + delta).clamp(MIN_RATIO, MAX_RATIO);
                    true
                } else if second {
                    split.ratio = (split.ratio - delta).clamp(MIN_RATIO, MAX_RATIO);
                    true
                } else {
                    split.first.adjust_split_for(target, delta)
                        || split.second.adjust_split_for(target, delta)
                }
            }
        }
    }

    /// Primeiro painel de um split que contém diretamente o painel dado.
    pub fn split_of_pane(&self, target: PaneId) -> Option<(PaneId, Axis)> {
        match self {
            Layout::Pane(_) => None,
            Layout::Split(split) => {
                let direct = matches!(&*split.first, Layout::Pane(pane) if pane.id == target)
                    || matches!(&*split.second, Layout::Pane(pane) if pane.id == target);

                if direct {
                    let first = split.first.panes().first().map(|pane| pane.id);
                    return first.map(|first| (first, split.axis));
                }

                split
                    .first
                    .split_of_pane(target)
                    .or_else(|| split.second.split_of_pane(target))
            }
        }
    }

    /// Próximo painel na ordem de leitura, com volta ao início.
    pub fn cycle_pane(&self, from: PaneId, direction: Direction) -> Option<PaneId> {
        let panes = self.panes();

        if panes.is_empty() {
            return None;
        }

        let index = panes.iter().position(|pane| pane.id == from);
        let next = match (index, direction) {
            (Some(index), Direction::Next) => (index + 1) % panes.len(),
            (Some(0), Direction::Previous) => panes.len() - 1,
            (Some(index), Direction::Previous) => index - 1,
            (None, _) => 0,
        };

        Some(panes[next].id)
    }
}
