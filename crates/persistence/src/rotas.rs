//! `routes.json`: os repositórios abertos, que a sidebar reabre no boot (`04` §1.1).

use crate::Leitura;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Repositórios abertos, na ordem em que entraram na sidebar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rotas {
    /// Caminhos locais.
    #[serde(default)]
    pub local: Vec<PathBuf>,
    /// Os que estavam descolapsados na sidebar: só estes abrem no boot, o resto entra colapsado.
    /// Arquivo antigo (sem a chave) decodifica como "tudo colapsado".
    #[serde(default)]
    pub expanded: Vec<PathBuf>,
}

impl Rotas {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("routes.json")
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
    pub fn carregar_de(caminho: &std::path::Path) -> (Self, Option<String>) {
        match crate::ler::<Self>(caminho) {
            Leitura::Ok(documento) => (documento.valor, None),
            Leitura::Ausente => (Self::default(), None),
            Leitura::Corrompido => (
                Self::default(),
                Some("routes.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            Leitura::Ilegivel(erro) => (
                Self::default(),
                Some(format!(
                    "routes.json ilegível ({erro}); repositórios não reabertos"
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
    pub fn salvar_em(&self, caminho: &std::path::Path) -> std::io::Result<()> {
        crate::escrever_json(caminho, self)
    }

    /// Acrescenta o caminho se ainda não estiver na lista.
    pub fn adicionar(&mut self, caminho: PathBuf) {
        if !self.local.contains(&caminho) {
            self.local.push(caminho);
        }
    }

    /// Retira o caminho da lista.
    pub fn remover(&mut self, caminho: &PathBuf) {
        self.local.retain(|entrada| entrada != caminho);
    }
}

#[cfg(test)]
mod tests {
    use super::Rotas;
    use std::path::PathBuf;

    fn temporario() -> tempfile::TempDir {
        tempfile::tempdir().expect("tempdir")
    }

    #[test]
    fn carregar_de_arquivo_ausente_devolve_vazio_sem_aviso() {
        let dir = temporario();
        let (rotas, aviso) = Rotas::carregar_de(&dir.path().join("routes.json"));

        assert!(rotas.local.is_empty());
        assert_eq!(aviso, None);
    }

    #[test]
    fn salvar_e_carregar_de_fazem_ida_e_volta() {
        let dir = temporario();
        let caminho = dir.path().join("routes.json");
        let rotas = Rotas {
            local: vec![PathBuf::from("/home/ana/api")],
            expanded: vec![PathBuf::from("/home/ana/api")],
        };

        rotas.salvar_em(&caminho).expect("gravar");
        let (lido, aviso) = Rotas::carregar_de(&caminho);

        assert_eq!(lido, rotas);
        assert_eq!(aviso, None);
    }

    #[test]
    fn carregar_de_arquivo_corrompido_avisa_e_preserva_os_bytes() {
        let dir = temporario();
        let caminho = dir.path().join("routes.json");
        std::fs::write(&caminho, "não é json").expect("escrever");

        let (rotas, aviso) = Rotas::carregar_de(&caminho);

        assert!(rotas.local.is_empty());
        assert!(aviso.expect("aviso").contains("corrompido"));
        assert!(dir.path().join("routes.json.corrupt").exists());
    }

    #[test]
    fn carregar_de_arquivo_ilegivel_avisa_e_nao_grava_por_cima() {
        let dir = temporario();
        let caminho = dir.path().join("routes.json");
        std::fs::create_dir(&caminho).expect("diretório no lugar do arquivo");

        let (rotas, aviso) = Rotas::carregar_de(&caminho);

        assert!(rotas.local.is_empty());
        assert!(aviso.expect("aviso").contains("ilegível"));
        assert!(caminho.is_dir());
    }

    #[test]
    fn ida_e_volta_do_json() {
        let rotas = Rotas {
            local: vec![PathBuf::from("/home/ana/api"), PathBuf::from("/tmp/notas")],
            expanded: vec![PathBuf::from("/tmp/notas")],
        };
        let texto = serde_json::to_string(&rotas).expect("serializar");

        assert_eq!(serde_json::from_str::<Rotas>(&texto).expect("ler"), rotas);
    }

    #[test]
    fn chave_local_ausente_fica_vazia() {
        let rotas: Rotas = serde_json::from_str("{}").expect("ler");

        assert!(rotas.local.is_empty());
    }

    #[test]
    fn chave_expanded_ausente_le_como_tudo_colapsado() {
        let rotas: Rotas = serde_json::from_str(r#"{"local":["/tmp/a"]}"#).expect("ler");

        assert_eq!(rotas.local, vec![PathBuf::from("/tmp/a")]);
        assert!(rotas.expanded.is_empty());
    }

    #[test]
    fn chave_desconhecida_e_ignorada() {
        let rotas: Rotas =
            serde_json::from_str(r#"{"local":["/tmp/a"],"remoto":["ana@box:22/srv"]}"#)
                .expect("ler");

        assert_eq!(rotas.local, vec![PathBuf::from("/tmp/a")]);
    }

    #[test]
    fn adicionar_nao_duplica_e_remover_tira() {
        let mut rotas = Rotas::default();
        rotas.adicionar(PathBuf::from("/tmp/a"));
        rotas.adicionar(PathBuf::from("/tmp/a"));
        rotas.adicionar(PathBuf::from("/tmp/b"));

        assert_eq!(rotas.local.len(), 2);

        rotas.remover(&PathBuf::from("/tmp/a"));

        assert_eq!(rotas.local, vec![PathBuf::from("/tmp/b")]);
    }
}
