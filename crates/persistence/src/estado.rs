//! `state.json`: layouts por worktree e a worktree selecionada (fase 4, T302/T303).
//!
//! A chave é o **caminho** da worktree, não o id: o id é do processo e muda a cada execução
//! (`04` §3 — o id público de worktree é o caminho).
//!
//! Decodificação tolerante por registro: um layout que não decodifica é descartado, o resto do
//! arquivo fica (`04` §5.8).

use crate::Leitura;
use core_state::{Layout, PaneId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Layout de uma worktree, com o painel que estava com foco.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Gravado {
    /// Árvore de splits, painéis e abas.
    pub layout: Layout,
    /// Painel com foco na última sessão.
    #[serde(default)]
    pub focused: Option<PaneId>,
}

/// Documento de `state.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    /// Versão do formato; maior que [`crate::VERSAO_ESTADO`] é somente leitura.
    #[serde(default, rename = "schemaVersion")]
    pub schema_version: u32,
    /// Id do boot do kernel em que o arquivo foi gravado.
    ///
    /// Presença de agente só vale dentro do boot que a viu: depois de reiniciar a máquina os pids
    /// foram reciclados e `/proc/<pid>` responde por outro processo qualquer (badge fantasma).
    #[serde(default, rename = "bootId")]
    pub boot_id: Option<String>,
    /// Worktree que estava selecionada, pelo caminho.
    #[serde(default, rename = "selectedWorktree")]
    pub selected_worktree: Option<PathBuf>,
    /// Layout raiz (sem worktree selecionada).
    #[serde(default, deserialize_with = "registro_ou_nada")]
    pub root: Option<Gravado>,
    /// Layouts das worktrees, pelo caminho do diretório de trabalho.
    #[serde(default, deserialize_with = "registros")]
    pub worktrees: BTreeMap<PathBuf, Gravado>,
}

impl Default for Estado {
    fn default() -> Self {
        Self {
            schema_version: crate::VERSAO_ESTADO,
            boot_id: None,
            selected_worktree: None,
            root: None,
            worktrees: BTreeMap::new(),
        }
    }
}

impl Estado {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::estado("state.json")
    }

    /// Carrega de forma tolerante junto com o aviso a mostrar no registro.
    #[must_use]
    pub fn carregar() -> (Self, bool, Option<String>) {
        Self::caminho().map_or_else(
            || (Self::default(), true, None),
            |caminho| Self::carregar_de(&caminho),
        )
    }

    /// Carrega de um caminho já resolvido. Devolve também se pode ser regravado.
    #[must_use]
    pub fn carregar_de(caminho: &std::path::Path) -> (Self, bool, Option<String>) {
        match crate::ler::<Self>(caminho) {
            Leitura::Ok(documento) => {
                let aviso = (!documento.gravavel).then(|| {
                    "state.json é de uma versão mais nova; layout não será regravado".to_owned()
                });

                (documento.valor, documento.gravavel, aviso)
            }
            Leitura::Ausente => (Self::default(), true, None),
            Leitura::Corrompido => (
                Self::default(),
                true,
                Some("state.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            Leitura::Ilegivel(erro) => (
                Self::default(),
                false,
                Some(format!("state.json ilegível ({erro}); usando layout novo")),
            ),
        }
    }

    /// Grava o estado atual.
    pub fn salvar(&self) -> std::io::Result<()> {
        match Self::caminho() {
            Some(caminho) => self.salvar_em(&caminho),
            None => Ok(()),
        }
    }

    /// Grava num caminho já resolvido.
    pub fn salvar_em(&self, caminho: &std::path::Path) -> std::io::Result<()> {
        crate::escrever_json(caminho, self)
    }
}

/// Mantém os registros que decodificam e descarta os que não (sem derrubar o arquivo).
fn registros<'de, D>(deserializer: D) -> Result<BTreeMap<PathBuf, Gravado>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bruto = BTreeMap::<PathBuf, serde_json::Value>::deserialize(deserializer)?;

    Ok(bruto
        .into_iter()
        .filter_map(|(caminho, valor)| {
            serde_json::from_value::<Gravado>(valor)
                .ok()
                .map(|gravado| (caminho, gravado))
        })
        .collect())
}

/// Igual a [`registros`], para o layout raiz (um registro só).
fn registro_ou_nada<'de, D>(deserializer: D) -> Result<Option<Gravado>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bruto = Option::<serde_json::Value>::deserialize(deserializer)?;

    Ok(bruto.and_then(|valor| serde_json::from_value::<Gravado>(valor).ok()))
}

#[cfg(test)]
mod tests {
    use super::{Estado, Gravado};
    use core_state::{Layout, Pane, PaneId, Tab, TabId};
    use std::path::PathBuf;

    fn temporario() -> tempfile::TempDir {
        tempfile::tempdir().expect("tempdir")
    }

    fn aba(id: u64, titulo: &str) -> Tab {
        Tab::new(TabId::from_raw(id), titulo)
    }

    fn estado_de_exemplo() -> Estado {
        let mut painel = Pane::with_tab(PaneId::from_raw(1), aba(2, "bash"));
        painel.push(aba(3, "vim"));

        // O que sobrevive a um reboot: onde o shell estava e como reabrir o agente.
        if let Some(primeira) = painel.tabs.first_mut() {
            primeira.cwd = Some("/home/ana/api/src".to_owned());
            primeira.retomada = Some(core_state::Retomada {
                agente: "pi".to_owned(),
                comando: "pi --session 01a2".to_owned(),
            });
        }

        Estado {
            schema_version: crate::VERSAO_ESTADO,
            boot_id: Some("3f2a-11".to_owned()),
            selected_worktree: Some(PathBuf::from("/home/ana/api")),
            root: Some(Gravado {
                layout: Layout::leaf(PaneId::from_raw(10), aba(11, "raiz")),
                focused: Some(PaneId::from_raw(10)),
            }),
            worktrees: [(
                PathBuf::from("/home/ana/api"),
                Gravado {
                    layout: Layout::Pane(painel),
                    focused: Some(PaneId::from_raw(1)),
                },
            )]
            .into_iter()
            .collect(),
        }
    }

    #[test]
    fn ida_e_volta_completa() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        let estado = estado_de_exemplo();

        estado.salvar_em(&caminho).expect("gravar");
        let (lido, gravavel, aviso) = Estado::carregar_de(&caminho);

        assert_eq!(lido, estado);
        assert!(gravavel);
        assert_eq!(aviso, None);
    }

    #[test]
    fn cwd_e_retomada_da_aba_vem_do_arquivo() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        let json = r#"{
            "schemaVersion": 2,
            "worktrees": {
                "/tmp/api": {"layout": {"pane": {"id": 1, "tabs": [{
                    "id": 2,
                    "cwd": "/tmp/api/src",
                    "retomada": {"agente": "claude", "comando": "claude --resume abc"}
                }]}}}
            }
        }"#;
        std::fs::write(&caminho, json).expect("escrever");

        let (estado, _, _) = Estado::carregar_de(&caminho);
        let aba = &estado.worktrees[&PathBuf::from("/tmp/api")].layout.panes()[0].tabs[0];

        assert_eq!(aba.cwd.as_deref(), Some("/tmp/api/src"));
        assert_eq!(
            aba.retomada.as_ref().map(|r| r.comando.as_str()),
            Some("claude --resume abc")
        );
    }

    #[test]
    fn arquivo_ausente_vem_como_padrao_grauavel() {
        let dir = temporario();

        let (estado, gravavel, aviso) = Estado::carregar_de(&dir.path().join("state.json"));

        assert_eq!(estado, Estado::default());
        assert!(gravavel);
        assert_eq!(aviso, None);
    }

    #[test]
    fn arquivo_sem_boot_id_continua_legivel() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        std::fs::write(&caminho, r#"{"schemaVersion":2}"#).expect("escrever");

        let (estado, gravavel, _) = Estado::carregar_de(&caminho);

        assert!(gravavel);
        assert_eq!(estado.boot_id, None, "campo novo é aditivo");
    }

    #[test]
    fn registro_que_nao_decodifica_e_descartado_sem_derrubar_o_arquivo() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        let json = r#"{
            "schemaVersion": 2,
            "worktrees": {
                "/tmp/boa": {"layout": {"pane": {"id": 1, "tabs": [{"id": 2}]}}},
                "/tmp/ruim": {"layout": {"split": {"axis": "diagonal"}}}
            }
        }"#;
        std::fs::write(&caminho, json).expect("escrever");

        let (estado, gravavel, aviso) = Estado::carregar_de(&caminho);

        assert!(gravavel);
        assert_eq!(aviso, None, "registro ruim não é corrupção do arquivo");
        assert_eq!(estado.worktrees.len(), 1);
        assert!(estado.worktrees.contains_key(&PathBuf::from("/tmp/boa")));
    }

    #[test]
    fn campo_desconhecido_e_ignorado() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        std::fs::write(
            &caminho,
            r#"{"schemaVersion":2,"futuro":true,"root":{"layout":{"pane":{"id":5,"tabs":[]}}}}"#,
        )
        .expect("escrever");

        let (estado, _, _) = Estado::carregar_de(&caminho);

        assert_eq!(
            estado.root.expect("raiz").layout,
            Layout::Pane(Pane {
                id: PaneId::from_raw(5),
                tabs: Vec::new(),
                selected: None,
            })
        );
    }

    #[test]
    fn versao_mais_nova_nao_pode_ser_regravada() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        std::fs::write(&caminho, r#"{"schemaVersion":99}"#).expect("escrever");

        let (estado, gravavel, aviso) = Estado::carregar_de(&caminho);

        assert!(!gravavel);
        assert!(aviso.expect("aviso").contains("mais nova"));
        assert_eq!(estado.worktrees.len(), 0);
    }

    #[test]
    fn arquivo_corrompido_avisa_e_preserva_os_bytes() {
        let dir = temporario();
        let caminho = dir.path().join("state.json");
        std::fs::write(&caminho, "{]").expect("escrever");

        let (estado, gravavel, aviso) = Estado::carregar_de(&caminho);

        assert_eq!(estado, Estado::default());
        assert!(gravavel);
        assert!(aviso.expect("aviso").contains("corrompido"));
        assert!(dir.path().join("state.json.corrupt").exists());
    }
}
