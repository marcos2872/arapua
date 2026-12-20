//! Notificações in-app: fontes, carrinho do `OSC 9` × notify rico, retenção e lido/não lido.
//!
//! Tudo aqui é memória do processo (`04` §2.3 só persiste agentes). O relógio entra por parâmetro
//! para o teste ser determinístico (FR-032).
//! `specs/001-arapua/03-funcionalidades.md` §6 e `05-integracoes-e-protocolos.md` §8.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{
    agente::sanitizar,
    id::{TabId, WorktreeId},
};

/// Quanto tempo o `OSC 9` espera o notify rico do mesmo evento.
pub const ESPERA_OSC9: Duration = Duration::from_millis(500);
/// Depois de um notify rico, o `OSC 9` da mesma superfície fica calado por mais isso.
pub const SILENCIO_APOS_RICA: Duration = Duration::from_millis(500);
/// Intervalo mínimo entre duas notificações de `OSC 7501` na mesma superfície.
pub const INTERVALO_7501: Duration = Duration::from_secs(3);
/// Teto de notificações por worktree quando a configuração pede o padrão (`03` §6.2).
pub const RETENCAO_PADRAO: usize = 200;

/// De onde a notificação veio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fonte {
    /// Sino do terminal (BEL).
    Sino,
    /// `OSC 9` do programa.
    Osc9,
    /// Notify rico do `OSC 3008`.
    Rico,
    /// Mudança de estado do `OSC 7501`.
    Presenca,
}

impl Fonte {
    /// Nome estável (log e teste).
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Sino => "sino",
            Self::Osc9 => "osc9",
            Self::Rico => "rico",
            Self::Presenca => "presenca",
        }
    }
}

/// Uma notificação do histórico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notificacao {
    /// Id estável dentro do processo.
    pub id: u64,
    /// Superfície que emitiu.
    pub tab: TabId,
    /// Worktree dela no momento do evento.
    pub worktree: Option<WorktreeId>,
    /// Agente que notificou (`None` para sino, `OSC 9` e status de programa).
    pub agente: Option<String>,
    /// Título já sanitizado.
    pub titulo: String,
    /// Corpo já sanitizado.
    pub corpo: String,
    /// Quando chegou.
    pub quando: Instant,
    /// Já foi lida.
    pub lida: bool,
    /// Canal de origem.
    pub fonte: Fonte,
}

/// Notificação esperando o notify rico do mesmo evento (`OSC 9` e presença).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pendente {
    /// Superfície que emitiu.
    pub tab: TabId,
    /// Agente que pediu (presença); `None` no `OSC 9`, que não diz quem falou.
    pub agente: Option<String>,
    /// Título.
    pub texto: String,
    /// Canal de origem.
    pub fonte: Fonte,
    /// Quando vence.
    pub vence: Instant,
}

/// Histórico de notificações do app.
#[derive(Debug, Clone, Default)]
pub struct Notificacoes {
    itens: Vec<Notificacao>,
    pendentes: Vec<Pendente>,
    ultima_rica: Vec<(TabId, Instant)>,
    ultimo_7501: Vec<(TabId, Instant)>,
    limite: Option<usize>,
    proximo_id: u64,
}

impl Notificacoes {
    /// Histórico vazio com a retenção pedida (`None` = ilimitado).
    #[must_use]
    pub fn new(limite: Option<usize>) -> Self {
        Self {
            limite,
            ..Self::default()
        }
    }

    /// Retenção por worktree; `None` é ilimitado (o `0` da configuração).
    pub fn definir_limite(&mut self, limite: Option<usize>) {
        self.limite = limite;
        self.podar();
    }

    /// Todas as notificações, da mais antiga para a mais nova.
    #[must_use]
    pub fn itens(&self) -> &[Notificacao] {
        &self.itens
    }

    /// Total de não lidas (`worktree` `None` = todas).
    #[must_use]
    pub fn nao_lidas(&self, worktree: Option<WorktreeId>) -> usize {
        self.contar(|item| ja_filtrada(item, worktree))
    }

    /// Conta as não lidas que casam com o filtro.
    fn contar(&self, filtro: impl Fn(&Notificacao) -> bool) -> usize {
        self.itens
            .iter()
            .filter(|item| !item.lida && filtro(item))
            .count()
    }

    /// Não lidas de um agente nesta worktree (o aviso que acende a marca dele).
    #[must_use]
    pub fn nao_lidas_do_agente(&self, worktree: WorktreeId, agente: &str) -> usize {
        self.contar(|item| {
            item.worktree == Some(worktree) && item.agente.as_deref() == Some(agente)
        })
    }

    /// Não lidas de um agente nesta aba.
    #[must_use]
    pub fn nao_lidas_da_aba(&self, tab: TabId, agente: &str) -> usize {
        self.contar(|item| item.tab == tab && item.agente.as_deref() == Some(agente))
    }

    /// Notificações de uma worktree, da mais nova para a mais antiga.
    #[must_use]
    pub fn da_worktree(&self, worktree: WorktreeId) -> Vec<&Notificacao> {
        self.itens
            .iter()
            .rev()
            .filter(|item| item.worktree == Some(worktree))
            .collect()
    }

    /// Não lida mais recente (o alvo do `jumpToLatestUnread`).
    #[must_use]
    pub fn ultima_nao_lida(&self) -> Option<&Notificacao> {
        self.itens.iter().rev().find(|item| !item.lida)
    }

    /// Registra uma notificação e poda a worktree pelo limite. Devolve o id.
    #[allow(clippy::too_many_arguments)]
    pub fn inserir(
        &mut self,
        tab: TabId,
        worktree: Option<WorktreeId>,
        agente: Option<&str>,
        titulo: &str,
        corpo: &str,
        fonte: Fonte,
        agora: Instant,
    ) -> u64 {
        self.proximo_id += 1;
        self.itens.push(Notificacao {
            id: self.proximo_id,
            tab,
            worktree,
            agente: agente.map(str::to_owned),
            titulo: sanitizar(titulo, crate::agente::LIMITE_TITULO),
            corpo: sanitizar(corpo, crate::agente::LIMITE_CORPO),
            quando: agora,
            lida: false,
            fonte,
        });
        self.podar();

        self.proximo_id
    }

    /// Segura a notificação esperando o notify rico do mesmo evento.
    ///
    /// Duas mensagens seguidas da mesma superfície convivem: cada uma tem o seu vencimento, e
    /// substituir a anterior perdia a primeira fala (`OSC 9` de um programa que avisa duas vezes).
    pub fn segurar(
        &mut self,
        tab: TabId,
        agente: Option<&str>,
        texto: &str,
        fonte: Fonte,
        agora: Instant,
    ) {
        if self.rica_ha_pouco(tab, agora) {
            return;
        }

        self.pendentes.push(Pendente {
            tab,
            agente: agente.map(str::to_owned),
            texto: texto.to_owned(),
            fonte,
            vence: agora + ESPERA_OSC9,
        });
    }

    /// Notify rico: substitui o `OSC 9` do mesmo evento e cala o da mesma superfície por 0,5 s.
    pub fn rica(&mut self, tab: TabId, agora: Instant) {
        self.pendentes.retain(|pendente| pendente.tab != tab);
        self.ultima_rica
            .retain(|(superficie, _)| *superficie != tab);
        self.ultima_rica.push((tab, agora));
    }

    /// As seguradas que venceram a espera e podem virar notificação.
    pub fn vencidas(&mut self, agora: Instant) -> Vec<Pendente> {
        let mut prontas = Vec::new();

        self.pendentes.retain(|pendente| {
            if pendente.vence <= agora {
                prontas.push(pendente.clone());
                false
            } else {
                true
            }
        });

        prontas
    }

    /// Quando a próxima segurada vence.
    #[must_use]
    pub fn proximo_vencimento(&self) -> Option<Instant> {
        self.pendentes.iter().map(|pendente| pendente.vence).min()
    }

    /// O `OSC 7501` desta superfície pode notificar de novo? (limite de 3 s)
    pub fn liberar_7501(&mut self, tab: TabId, agora: Instant) -> bool {
        let recente = self
            .ultimo_7501
            .iter()
            .find(|(superficie, _)| *superficie == tab)
            .is_some_and(|(_, quando)| agora.duration_since(*quando) < INTERVALO_7501);

        if recente {
            return false;
        }

        self.ultimo_7501
            .retain(|(superficie, _)| *superficie != tab);
        self.ultimo_7501.push((tab, agora));
        true
    }

    /// Marca como lidas (todas ou as de uma worktree). Devolve quantas mudaram.
    pub fn marcar_lidas(&mut self, worktree: Option<WorktreeId>) -> usize {
        let mut marcadas = 0;

        for item in &mut self.itens {
            if !item.lida && ja_filtrada(item, worktree) {
                item.lida = true;
                marcadas += 1;
            }
        }

        marcadas
    }

    /// Marca como lidas as notificações de uma superfície (ela passou a estar na tela).
    pub fn marcar_lida_de_aba(&mut self, tab: TabId) -> usize {
        let mut marcadas = 0;

        for item in &mut self.itens {
            if !item.lida && item.tab == tab {
                item.lida = true;
                marcadas += 1;
            }
        }

        marcadas
    }

    /// Marca como lidas as notificações de uma superfície (opcionalmente só de um agente).
    pub fn marcar_lida_de_superficie(&mut self, tab: TabId, agente: Option<&str>) -> usize {
        let mut marcadas = 0;
        for item in &mut self.itens {
            if !item.lida
                && item.tab == tab
                && agente.is_none_or(|alvo| item.agente.as_deref() == Some(alvo))
            {
                item.lida = true;
                marcadas += 1;
            }
        }
        marcadas
    }

    /// Marca uma notificação como lida.
    pub fn marcar_lida(&mut self, id: u64) {
        if let Some(item) = self.itens.iter_mut().find(|item| item.id == id) {
            item.lida = true;
        }
    }

    /// Tira uma notificação do histórico.
    pub fn remover(&mut self, id: u64) {
        self.itens.retain(|item| item.id != id);
    }

    /// Tira as notificações de uma superfície (aba fechada).
    ///
    /// Os caches por superfície também saem: o id da aba não volta a ser usado, então guardá-los
    /// só faria a lista crescer com cada aba que já passou pelo app.
    pub fn remover_aba(&mut self, tab: TabId) {
        self.itens.retain(|item| item.tab != tab);
        self.pendentes.retain(|pendente| pendente.tab != tab);
        self.ultima_rica
            .retain(|(superficie, _)| *superficie != tab);
        self.ultimo_7501
            .retain(|(superficie, _)| *superficie != tab);
    }

    /// Tira as notificações de uma worktree (worktree apagada ou repositório removido).
    pub fn remover_worktree(&mut self, worktree: WorktreeId) {
        self.itens.retain(|item| item.worktree != Some(worktree));
    }

    fn rica_ha_pouco(&self, tab: TabId, agora: Instant) -> bool {
        self.ultima_rica
            .iter()
            .find(|(superficie, _)| *superficie == tab)
            .is_some_and(|(_, quando)| agora.duration_since(*quando) < SILENCIO_APOS_RICA)
    }

    /// Mantém as `limite` mais novas de cada worktree.
    ///
    /// Uma passada só: conta o excedente por worktree e remove as mais antigas na ordem do vetor
    /// (que é a ordem de chegada). Fazer `position` + `remove` por item era quadrático no
    /// histograma cheio — e isso acontece a cada notificação.
    fn podar(&mut self) {
        let Some(limite) = self.limite else {
            return;
        };

        let mut excedente: HashMap<Option<WorktreeId>, usize> = HashMap::new();
        for item in &self.itens {
            *excedente.entry(item.worktree).or_default() += 1;
        }
        for quantidade in excedente.values_mut() {
            *quantidade = quantidade.saturating_sub(limite);
        }

        self.itens
            .retain(|item| match excedente.get_mut(&item.worktree) {
                Some(restante) if *restante > 0 => {
                    *restante -= 1;
                    false
                }
                _ => true,
            });
    }
}

/// `OSC 9` em formato ConEmu (`9;<1-12>;…`) não é notificação de desktop.
#[must_use]
pub fn osc9_e_conemu(texto: &str) -> bool {
    texto
        .split_once(';')
        .and_then(|(primeiro, _)| primeiro.parse::<u32>().ok())
        .is_some_and(|numero| (1..=12).contains(&numero))
}

fn ja_filtrada(item: &Notificacao, worktree: Option<WorktreeId>) -> bool {
    worktree.is_none_or(|alvo| item.worktree == Some(alvo))
}

#[cfg(test)]
mod tests {
    use super::{
        ESPERA_OSC9, Fonte, INTERVALO_7501, Notificacoes, RETENCAO_PADRAO, SILENCIO_APOS_RICA,
    };
    use crate::id::{TabId, WorktreeId};
    use std::time::{Duration, Instant};

    fn tab(numero: u64) -> TabId {
        TabId::new(numero)
    }

    fn worktree(numero: u64) -> WorktreeId {
        WorktreeId::new(numero)
    }

    /// O que saiu do carrinho: superfície, agente e texto (o `vence` não interessa ao teste).
    fn liberadas(
        notificacoes: &mut Notificacoes,
        agora: Instant,
    ) -> Vec<(u64, Option<String>, String)> {
        notificacoes
            .vencidas(agora)
            .into_iter()
            .map(|pendente| (pendente.tab.get(), pendente.agente, pendente.texto))
            .collect()
    }

    #[test]
    fn osc9_espera_meio_segundo_antes_de_disparar() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.segurar(tab(1), None, "acabou", Fonte::Osc9, agora);
        assert!(liberadas(&mut notificacoes, agora).is_empty());
        assert_eq!(
            liberadas(&mut notificacoes, agora + ESPERA_OSC9),
            vec![(1, None, "acabou".to_owned())]
        );
        assert_eq!(notificacoes.proximo_vencimento(), None);
    }

    #[test]
    fn duas_mensagens_seguidas_da_mesma_superficie_nao_se_perdem() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.segurar(tab(1), None, "primeira", Fonte::Osc9, agora);
        notificacoes.segurar(tab(1), None, "segunda", Fonte::Osc9, agora);

        assert_eq!(
            liberadas(&mut notificacoes, agora + ESPERA_OSC9),
            vec![
                (1, None, "primeira".to_owned()),
                (1, None, "segunda".to_owned())
            ]
        );
    }

    #[test]
    fn presenca_segurada_leva_o_agente_e_o_canal() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.segurar(tab(1), Some("pi"), "pi", Fonte::Presenca, agora);

        let vencidas = notificacoes.vencidas(agora + ESPERA_OSC9);
        assert_eq!(vencidas.len(), 1);
        assert_eq!(vencidas[0].agente.as_deref(), Some("pi"));
        assert_eq!(vencidas[0].fonte, Fonte::Presenca);
    }

    #[test]
    fn notify_rico_descarta_o_osc9_do_mesmo_evento() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.segurar(tab(1), None, "acabou", Fonte::Osc9, agora);
        notificacoes.rica(tab(1), agora + Duration::from_millis(100));

        assert!(liberadas(&mut notificacoes, agora + ESPERA_OSC9).is_empty());
    }

    #[test]
    fn depois_do_rico_o_osc9_fica_calado_por_meio_segundo() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.rica(tab(1), agora);
        notificacoes.segurar(
            tab(1),
            None,
            "duplicado",
            Fonte::Osc9,
            agora + Duration::from_millis(100),
        );
        assert!(liberadas(&mut notificacoes, agora + SILENCIO_APOS_RICA + ESPERA_OSC9).is_empty());

        notificacoes.segurar(
            tab(1),
            None,
            "novo",
            Fonte::Osc9,
            agora + Duration::from_secs(2),
        );
        assert_eq!(
            liberadas(&mut notificacoes, agora + Duration::from_secs(3)),
            vec![(1, None, "novo".to_owned())]
        );
    }

    #[test]
    fn retencao_poda_a_worktree_e_poupa_as_outras() {
        let mut notificacoes = Notificacoes::new(Some(2));
        let agora = Instant::now();

        for _ in 0..4 {
            notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        }
        notificacoes.inserir(tab(2), Some(worktree(2)), None, "b", "", Fonte::Sino, agora);

        assert_eq!(notificacoes.itens().len(), 3);
        assert_eq!(
            notificacoes.inserir(tab(1), Some(worktree(1)), None, "c", "", Fonte::Sino, agora),
            6
        );
    }

    #[test]
    fn ilimitado_nao_poda() {
        let mut notificacoes = Notificacoes::new(None);
        let agora = Instant::now();

        for _ in 0..RETENCAO_PADRAO + 5 {
            notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        }

        assert_eq!(notificacoes.itens().len(), RETENCAO_PADRAO + 5);
    }

    #[test]
    fn lidas_e_nao_lidas_por_worktree() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        notificacoes.inserir(tab(2), Some(worktree(2)), None, "b", "", Fonte::Rico, agora);

        assert_eq!(notificacoes.nao_lidas(None), 2);
        assert_eq!(notificacoes.nao_lidas(Some(worktree(1))), 1);
        assert_eq!(notificacoes.marcar_lidas(Some(worktree(1))), 1);
        assert_eq!(notificacoes.nao_lidas(None), 1);
        assert_eq!(notificacoes.marcar_lidas(None), 1);
        assert_eq!(notificacoes.nao_lidas(None), 0);
    }

    #[test]
    fn nao_lidas_por_agente_na_worktree_e_na_aba() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(
            tab(1),
            Some(worktree(1)),
            Some("pi"),
            "a",
            "",
            Fonte::Rico,
            agora,
        );
        notificacoes.inserir(
            tab(2),
            Some(worktree(1)),
            Some("claude-code"),
            "b",
            "",
            Fonte::Rico,
            agora,
        );
        // Sem agente: sino não acende marca nenhuma.
        notificacoes.inserir(tab(1), Some(worktree(1)), None, "c", "", Fonte::Sino, agora);

        assert_eq!(notificacoes.nao_lidas_do_agente(worktree(1), "pi"), 1);
        assert_eq!(notificacoes.nao_lidas_do_agente(worktree(1), "codex"), 0);
        assert_eq!(notificacoes.nao_lidas_do_agente(worktree(2), "pi"), 0);
        assert_eq!(notificacoes.nao_lidas_da_aba(tab(2), "claude-code"), 1);
        assert_eq!(notificacoes.nao_lidas_da_aba(tab(1), "claude-code"), 0);

        notificacoes.marcar_lida_de_aba(tab(1));
        assert_eq!(notificacoes.nao_lidas_do_agente(worktree(1), "pi"), 0);
    }

    #[test]
    fn entrar_na_superficie_marca_as_delas_como_lidas() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        notificacoes.inserir(tab(1), Some(worktree(1)), None, "b", "", Fonte::Sino, agora);
        notificacoes.inserir(tab(2), Some(worktree(1)), None, "c", "", Fonte::Sino, agora);

        assert_eq!(notificacoes.marcar_lida_de_aba(tab(1)), 2);
        assert_eq!(notificacoes.nao_lidas(None), 1);
        assert_eq!(notificacoes.nao_lidas(Some(worktree(1))), 1);
        assert_eq!(notificacoes.marcar_lida_de_aba(tab(1)), 0, "idempotente");
    }

    #[test]
    fn ultima_nao_lida_e_a_mais_recente() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        notificacoes.inserir(tab(2), Some(worktree(2)), None, "b", "", Fonte::Sino, agora);
        notificacoes.marcar_lida(2);

        assert_eq!(
            notificacoes
                .ultima_nao_lida()
                .map(|item| item.titulo.as_str()),
            Some("a")
        );
    }

    #[test]
    fn fechar_aba_e_apagar_worktree_tiram_do_historico() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(tab(1), Some(worktree(1)), None, "a", "", Fonte::Sino, agora);
        notificacoes.inserir(tab(2), Some(worktree(1)), None, "b", "", Fonte::Sino, agora);
        notificacoes.segurar(tab(1), None, "pendente", Fonte::Osc9, agora);

        notificacoes.remover_aba(tab(1));
        assert_eq!(notificacoes.itens().len(), 1);
        assert!(notificacoes.proximo_vencimento().is_none());

        notificacoes.remover_worktree(worktree(1));
        assert!(notificacoes.itens().is_empty());
    }

    #[test]
    fn osc7501_tem_intervalo_de_tres_segundos() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        assert!(notificacoes.liberar_7501(tab(1), agora));
        assert!(!notificacoes.liberar_7501(tab(1), agora + Duration::from_secs(1)));
        assert!(notificacoes.liberar_7501(tab(1), agora + INTERVALO_7501));
        assert!(notificacoes.liberar_7501(tab(2), agora + Duration::from_secs(1)));
    }

    #[test]
    fn osc9_em_formato_conemu_nao_e_notificacao() {
        assert!(super::osc9_e_conemu("9;0;mensagem"));
        assert!(super::osc9_e_conemu("2;texto"));
        assert!(!super::osc9_e_conemu("acabou o build"));
        assert!(!super::osc9_e_conemu("13;fora da faixa"));
    }

    #[test]
    fn texto_de_fora_e_sanitizado_e_truncado() {
        let mut notificacoes = Notificacoes::default();
        let agora = Instant::now();

        notificacoes.inserir(
            tab(1),
            None,
            None,
            "t\u{7}itulo",
            &"x".repeat(2000),
            Fonte::Osc9,
            agora,
        );

        let item = &notificacoes.itens()[0];
        assert_eq!(item.titulo, "t itulo");
        assert_eq!(item.corpo.chars().count(), 1000);
    }
}
