//! `github.json`: a conta do `gh` escolhida para cada repositório.
//!
//! A chave é a **raiz do repositório** — a escolha vale para todas as worktrees dele. Só o login
//! vai para o disco: o token é lido do `gh` na memória do processo, nunca gravado
//! (`04` §5). Repositório sem entrada herda a conta ativa do `gh`.

use crate::Leitura;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Conta escolhida por raiz de repositório.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contas {
    /// Login do `gh` por caminho da raiz do repositório.
    #[serde(default)]
    pub contas: BTreeMap<PathBuf, String>,
}

impl Contas {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("github.json")
    }

    /// Carrega de forma tolerante: ausência é normal, corrupção vira aviso e padrão.
    #[must_use]
    pub fn carregar() -> (Self, Option<String>) {
        Self::caminho().map_or_else(
            || (Self::default(), None),
            |caminho| Self::carregar_de(&caminho),
        )
    }

    /// Carrega de um caminho já resolvido (o que os testes usam).
    #[must_use]
    pub fn carregar_de(caminho: &Path) -> (Self, Option<String>) {
        match crate::ler::<Self>(caminho) {
            Leitura::Ok(documento) => (documento.valor, None),
            Leitura::Ausente => (Self::default(), None),
            Leitura::Corrompido => (
                Self::default(),
                Some("github.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            Leitura::Ilegivel(erro) => (
                Self::default(),
                Some(format!(
                    "github.json ilegível ({erro}); todo repositório herda a conta ativa do gh"
                )),
            ),
        }
    }

    /// Grava a lista atual.
    pub fn salvar(&self) -> std::io::Result<()> {
        match Self::caminho() {
            Some(caminho) => self.salvar_em(&caminho),
            None => Ok(()),
        }
    }

    /// Grava num caminho já resolvido.
    pub fn salvar_em(&self, caminho: &Path) -> std::io::Result<()> {
        crate::escrever_json(caminho, self)
    }

    /// Login escolhido para a raiz do repositório.
    #[must_use]
    pub fn login(&self, raiz: &Path) -> Option<&str> {
        self.contas.get(raiz).map(String::as_str)
    }

    /// Fixa a conta da raiz; `None` volta a herdar a conta ativa do `gh`.
    pub fn definir(&mut self, raiz: &Path, login: Option<&str>) {
        match login {
            Some(login) => {
                self.contas.insert(raiz.to_path_buf(), login.to_owned());
            }
            None => {
                self.contas.remove(raiz);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Contas;
    use std::path::{Path, PathBuf};

    fn temporario() -> tempfile::TempDir {
        tempfile::tempdir().expect("tempdir")
    }

    #[test]
    fn carregar_de_arquivo_ausente_devolve_vazio_sem_aviso() {
        let dir = temporario();
        let (contas, aviso) = Contas::carregar_de(&dir.path().join("github.json"));

        assert!(contas.contas.is_empty());
        assert_eq!(aviso, None);
    }

    #[test]
    fn salvar_e_carregar_de_fazem_ida_e_volta() {
        let dir = temporario();
        let caminho = dir.path().join("github.json");
        let contas = Contas {
            contas: [(PathBuf::from("/home/ana/api"), "ana-corp".to_owned())]
                .into_iter()
                .collect(),
        };

        contas.salvar_em(&caminho).expect("gravar");
        let (lido, aviso) = Contas::carregar_de(&caminho);

        assert_eq!(lido, contas);
        assert_eq!(aviso, None);
        assert_eq!(lido.login(Path::new("/home/ana/api")), Some("ana-corp"));
    }

    #[test]
    fn carregar_de_arquivo_corrompido_avisa_e_preserva_os_bytes() {
        let dir = temporario();
        let caminho = dir.path().join("github.json");
        std::fs::write(&caminho, "não é json").expect("escrever");

        let (contas, aviso) = Contas::carregar_de(&caminho);

        assert!(contas.contas.is_empty());
        assert!(aviso.expect("aviso").contains("corrompido"));
        assert!(dir.path().join("github.json.corrupt").exists());
    }

    #[test]
    fn chave_ausente_fica_vazia() {
        let contas: Contas = serde_json::from_str("{}").expect("ler");

        assert!(contas.contas.is_empty());
    }

    #[test]
    fn definir_grava_e_none_remove() {
        let mut contas = Contas::default();
        let raiz = PathBuf::from("/home/ana/api");

        contas.definir(&raiz, Some("ana-corp"));
        assert_eq!(contas.login(&raiz), Some("ana-corp"));

        contas.definir(&raiz, None);
        assert_eq!(contas.login(&raiz), None);
    }
}
