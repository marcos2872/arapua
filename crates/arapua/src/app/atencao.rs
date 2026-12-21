//! Overlay "Atenção": fila única de agentes/superfícies esperando o usuário.

use super::*;
use crate::ui::attention::{self as attention_ui, Acao as AcaoAtencao, Item as ItemAtencao};

impl Root {
    /// Atalho `Ctrl+Alt+A`.
    pub(super) fn on_attention(
        &mut self,
        _: &AttentionAction_,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_atencao(cx);
    }

    /// Abre ou fecha a fila de atenção (`Ctrl+Alt+A` / paleta).
    pub(super) fn alternar_atencao(&mut self, cx: &mut Context<Self>) {
        self.notificacoes_popover = None;
        self.overlay = match self.overlay {
            Some(Overlay::Atencao { .. }) => None,
            _ => Some(Overlay::Atencao { selecao: 0 }),
        };
        cx.notify();
    }

    /// Abre a atenção selecionando o primeiro item (usado pela paleta).
    pub(super) fn abrir_atencao(&mut self, cx: &mut Context<Self>) {
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Atencao { selecao: 0 });
        cx.notify();
    }

    /// Itens da fila já com título/detalhe resolvidos para a UI.
    pub(super) fn atencao_itens_ui(&self) -> Vec<ItemAtencao> {
        core_state::atencao::itens(&self.state)
            .into_iter()
            .map(|item| {
                let worktree = item
                    .worktree
                    .and_then(|id| self.state.worktree_location(id))
                    .map(|(_, worktree)| worktree.name.clone())
                    .unwrap_or_else(|| "sem worktree".to_owned());
                let espera = item
                    .desde
                    .map(hora_relativa)
                    .unwrap_or_else(|| "agora".to_owned());
                let quem = item
                    .agente
                    .clone()
                    .map(|agente| format!(" · {agente}"))
                    .unwrap_or_default();
                ItemAtencao {
                    titulo: item.titulo.clone(),
                    detalhe: format!("{worktree}{quem} · {espera}"),
                    agente: item.agente.clone(),
                }
            })
            .collect()
    }

    /// Teclado do overlay de atenção.
    pub(super) fn atencao_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::Atencao { selecao }) = self.overlay.clone() else {
            return;
        };
        let total = core_state::atencao::itens(&self.state).len();

        match keystroke.key.as_str() {
            "escape" => {
                self.overlay = None;
                cx.notify();
            }
            "enter" => self.saltar_atencao(selecao, cx),
            "m" | "x" => self.marcar_atencao_lida(selecao, cx),
            "up" | "down" | "pageup" | "pagedown" | "home" | "end" => {
                if total == 0 {
                    return;
                }
                let nova = match keystroke.key.as_str() {
                    "up" | "pageup" => selecao.saturating_sub(1),
                    "home" => 0,
                    "down" | "pagedown" => (selecao + 1).min(total - 1),
                    _ => total - 1,
                };
                self.overlay = Some(Overlay::Atencao {
                    selecao: nova.min(total - 1),
                });
                cx.notify();
            }
            _ => {}
        }
    }

    fn saltar_atencao(&mut self, indice: usize, cx: &mut Context<Self>) {
        let Some(item) = core_state::atencao::itens(&self.state).get(indice).cloned() else {
            return;
        };
        self.overlay = None;
        if let Some(id) = item.notificacao {
            self.dispatch(Event::AbrirNotificacao(id), cx);
        } else {
            self.dispatch(
                Event::FocarSuperficie {
                    tab: item.tab,
                    worktree: item.worktree,
                },
                cx,
            );
        }
        cx.notify();
    }

    fn marcar_atencao_lida(&mut self, indice: usize, cx: &mut Context<Self>) {
        let Some(item) = core_state::atencao::itens(&self.state).get(indice).cloned() else {
            return;
        };
        self.dispatch(
            Event::MarcarAtencaoLida {
                tab: item.tab,
                agente: item.agente,
            },
            cx,
        );
        let total = core_state::atencao::itens(&self.state).len();
        let selecao = if total == 0 { 0 } else { indice.min(total - 1) };
        if let Some(Overlay::Atencao { selecao: atual }) = &mut self.overlay {
            *atual = selecao;
        }
        cx.notify();
    }

    /// Desenha o overlay; `None` quando ele não está aberto.
    pub(super) fn atencao_element(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let Some(Overlay::Atencao { selecao }) = self.overlay.as_ref() else {
            return None;
        };
        let itens = self.atencao_itens_ui();
        let selecao = (*selecao).min(itens.len().saturating_sub(1));
        let fraco = cx.weak_entity();
        Some(
            attention_ui::attention(palette, &itens, selecao, move |acao, _, cx| {
                fraco
                    .update(cx, |root, cx| match acao {
                        AcaoAtencao::Saltar(indice) => root.saltar_atencao(indice, cx),
                        AcaoAtencao::MarcarLido(indice) => root.marcar_atencao_lida(indice, cx),
                        AcaoAtencao::Fechar => {
                            root.overlay = None;
                            cx.notify();
                        }
                    })
                    .ok();
            })
            .into_any_element(),
        )
    }
}
