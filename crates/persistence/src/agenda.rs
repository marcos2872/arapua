//! Fila persistida de agendamentos (`T735`) em `$XDG_CONFIG_HOME/arapua/agenda.json`.
//!
//! A regra de quando disparar é pura em `core_state::agenda`; aqui só se lê/grava a lista.

use core_state::agenda::Agendamento;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::{Leitura, escrever_json};

/// Documento de `agenda.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agenda {
    /// Agendamentos pendentes.
    #[serde(default)]
    pub itens: Vec<Agendamento>,
}

impl Agenda {
    /// Caminho do arquivo.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("agenda.json")
    }

    /// Carrega tolerante: arquivo ausente vira fila vazia.
    #[must_use]
    pub fn carregar() -> (Self, Option<String>) {
        Self::caminho().map_or_else(
            || (Self::default(), None),
            |caminho| Self::carregar_de(&caminho),
        )
    }

    /// Carrega de um caminho resolvido (teste).
    #[must_use]
    pub fn carregar_de(caminho: &Path) -> (Self, Option<String>) {
        match crate::ler::<Self>(caminho) {
            Leitura::Ok(documento) => (documento.valor, None),
            Leitura::Ausente => (Self::default(), None),
            Leitura::Corrompido => (
                Self::default(),
                Some("agenda.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            Leitura::Ilegivel(erro) => (
                Self::default(),
                Some(format!("agenda.json ilegível ({erro}); fila vazia")),
            ),
        }
    }

    /// Grava a fila atual.
    pub fn salvar(&self) -> std::io::Result<()> {
        match Self::caminho() {
            Some(caminho) => self.salvar_em(&caminho),
            None => Ok(()),
        }
    }

    /// Grava num caminho resolvido.
    pub fn salvar_em(&self, caminho: &Path) -> std::io::Result<()> {
        escrever_json(caminho, self)
    }
}

#[cfg(test)]
mod tests {
    use super::Agenda;
    use core_state::agenda::{AcaoAgenda, Agendamento, Gatilho};
    use std::path::PathBuf;

    #[test]
    fn fila_faz_ida_e_volta_e_corrompida_avisa() {
        let dir = tempfile::tempdir().expect("dir");
        let caminho = dir.path().join("agenda.json");
        let agenda = Agenda {
            itens: vec![Agendamento {
                id: "a1".into(),
                nome: "rodar testes".into(),
                projeto: PathBuf::from("/repo"),
                worktree: PathBuf::from("/repo"),
                acao: AcaoAgenda::Script {
                    script: "test".into(),
                },
                gatilho: Gatilho::Horario { unix: 123 },
                criado: 1,
            }],
        };
        agenda.salvar_em(&caminho).expect("salvar");
        let (lida, aviso) = Agenda::carregar_de(&caminho);
        assert_eq!(lida, agenda);
        assert_eq!(aviso, None);

        std::fs::write(&caminho, "não é json").expect("escrever");
        let (vazia, aviso) = Agenda::carregar_de(&caminho);
        assert!(vazia.itens.is_empty());
        assert!(aviso.expect("aviso").contains("corrompido"));
    }
}
