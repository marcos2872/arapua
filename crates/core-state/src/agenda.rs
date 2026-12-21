//! Agendamentos simples: rodar um script ou enviar um prompt depois de um horário ou quando um
//! script do projeto falhar (`T735`). Regras puras; o I/O mora em `persistence`/`Root`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// O que o agendamento faz quando dispara.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum AcaoAgenda {
    /// Roda um script do repositório da worktree.
    Script {
        /// Id do script em `scripts.json`.
        script: String,
    },
    /// Abre um agente novo na worktree e digita o prompt.
    Prompt {
        /// Texto enviado ao agente.
        texto: String,
        /// Agente escolhido; `None` usa o preset padrão/padrão detectado.
        agente: Option<String>,
    },
}

/// Quando o agendamento dispara.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Gatilho {
    /// Uma vez, quando o relógio passar de `unix` (segundos desde 1970).
    Horario {
        /// Instante Unix em segundos.
        unix: i64,
    },
    /// Uma vez, logo depois que um script do mesmo projeto terminar com código diferente de zero.
    AposFalha,
}

/// Um item da fila de agendamentos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agendamento {
    /// Identificador único (curto, gerado pelo app).
    pub id: String,
    /// Rótulo curto na tela.
    pub nome: String,
    /// Raiz do repositório/projeto dono (para o gatilho de falha).
    pub projeto: PathBuf,
    /// Worktree onde a ação roda.
    pub worktree: PathBuf,
    /// O que fazer.
    pub acao: AcaoAgenda,
    /// Quando disparar.
    pub gatilho: Gatilho,
    /// Quando entrou na fila (Unix em segundos).
    #[serde(default)]
    pub criado: i64,
}

/// Ids com horário vencido (`<= agora`), sem tocar no relógio do sistema.
#[must_use]
pub fn vencidos(itens: &[Agendamento], agora: i64) -> Vec<String> {
    itens
        .iter()
        .filter(|item| matches!(item.gatilho, Gatilho::Horario { unix } if unix <= agora))
        .map(|item| item.id.clone())
        .collect()
}

/// Ids ligados a falha de script do projeto.
#[must_use]
pub fn por_falha(itens: &[Agendamento], projeto: &Path) -> Vec<String> {
    itens
        .iter()
        .filter(|item| item.projeto == projeto && matches!(item.gatilho, Gatilho::AposFalha))
        .map(|item| item.id.clone())
        .collect()
}

/// Remove um id da fila; devolve `true` quando existia.
pub fn remover(itens: &mut Vec<Agendamento>, id: &str) -> bool {
    let antes = itens.len();
    itens.retain(|item| item.id != id);
    itens.len() != antes
}

/// Ordem visível da fila: horário mais cedo primeiro; gatilhos por falha no fim.
#[must_use]
pub fn em_ordem(itens: &[Agendamento]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..itens.len()).collect();
    indices.sort_by_key(|indice| {
        let item = &itens[*indice];
        match item.gatilho {
            Gatilho::Horario { unix } => (unix, item.criado, indice.to_string()),
            Gatilho::AposFalha => (i64::MAX, item.criado, (*indice).to_string()),
        }
    });
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, gatilho: Gatilho, projeto: &str) -> Agendamento {
        Agendamento {
            id: id.to_owned(),
            nome: id.to_owned(),
            projeto: PathBuf::from(projeto),
            worktree: PathBuf::from(projeto),
            acao: AcaoAgenda::Prompt {
                texto: "oi".to_owned(),
                agente: None,
            },
            gatilho,
            criado: 0,
        }
    }

    #[test]
    fn vencidos_respeita_horario_e_ignora_gatilho_de_falha() {
        let itens = vec![
            item("cedo", Gatilho::Horario { unix: 100 }, "/p/um"),
            item("depois", Gatilho::Horario { unix: 500 }, "/p/um"),
            item("falha", Gatilho::AposFalha, "/p/um"),
        ];

        assert_eq!(vencidos(&itens, 100), ["cedo"]);
        assert_eq!(vencidos(&itens, 499), ["cedo"]);
        assert_eq!(vencidos(&itens, 500), ["cedo", "depois"]);
    }

    #[test]
    fn por_falha_filtra_projeto_e_gatilho() {
        let itens = vec![
            item("um", Gatilho::AposFalha, "/p/um"),
            item("dois", Gatilho::AposFalha, "/p/dois"),
            item("hora", Gatilho::Horario { unix: 1 }, "/p/um"),
        ];

        assert_eq!(por_falha(&itens, Path::new("/p/um")), ["um"]);
        assert_eq!(por_falha(&itens, Path::new("/p/dois")), ["dois"]);
        assert!(por_falha(&itens, Path::new("/p/outro")).is_empty());
    }

    #[test]
    fn remover_e_ordem_estavel() {
        let mut itens = vec![
            item("falha", Gatilho::AposFalha, "/p"),
            item("tarde", Gatilho::Horario { unix: 200 }, "/p"),
            item("cedo", Gatilho::Horario { unix: 50 }, "/p"),
        ];
        let ordem: Vec<&str> = em_ordem(&itens)
            .into_iter()
            .map(|indice| itens[indice].id.as_str())
            .collect();
        assert_eq!(ordem, ["cedo", "tarde", "falha"]);

        assert!(remover(&mut itens, "tarde"));
        assert!(!remover(&mut itens, "nao-existe"));
        assert_eq!(itens.len(), 2);
    }
}
