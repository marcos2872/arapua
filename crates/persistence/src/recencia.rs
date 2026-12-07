//! Recência da command palette (`$XDG_CONFIG_HOME/arapua/palette.json`).
//!
//! É uso, não preferência: fica num arquivo próprio para não reescrever o `config.json` a cada
//! comando executado. A leitura é tolerante (arquivo torto = recência vazia) e nunca reescreve o que
//! não entendeu.

use std::io;
use std::path::PathBuf;

use core_state::paleta::Recencia;

/// Documento do arquivo.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct Arquivo {
    /// Ids dos itens, do mais recente para o mais antigo.
    #[serde(default)]
    recent: Vec<String>,
}

/// Caminho do arquivo, quando dá para descobrir.
#[must_use]
pub fn caminho() -> Option<PathBuf> {
    crate::config("palette.json")
}

/// Recência gravada; arquivo ausente ou ilegível vira recência vazia.
#[must_use]
pub fn carregar() -> Recencia {
    let Some(caminho) = caminho() else {
        return Recencia::default();
    };

    carregar_de(&caminho)
}

/// Recência de um arquivo (para teste e para o caminho resolvido).
#[must_use]
pub fn carregar_de(caminho: &std::path::Path) -> Recencia {
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        return Recencia::default();
    };
    let Ok(arquivo) = serde_json::from_str::<Arquivo>(&texto) else {
        return Recencia::default();
    };

    Recencia::carregar(arquivo.recent)
}

/// Grava a recência de forma atômica.
pub fn salvar(recencia: &Recencia) -> io::Result<()> {
    match caminho() {
        Some(caminho) => salvar_em(&caminho, recencia),
        None => Err(io::Error::other("sem diretório de configuração")),
    }
}

/// Grava no caminho dado (para teste).
pub fn salvar_em(caminho: &std::path::Path, recencia: &Recencia) -> io::Result<()> {
    let arquivo = Arquivo {
        recent: recencia.ids().to_vec(),
    };
    crate::arquivo::escrever_json(caminho, &arquivo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arquivo_ausente_e_recencia_vazia() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(
            carregar_de(&dir.path().join("palette.json"))
                .ids()
                .is_empty()
        );
    }

    #[test]
    fn ida_e_volta() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("palette.json");
        let mut recencia = Recencia::default();
        recencia.usar("novo-worktree");
        recencia.usar("dividir-direita");

        salvar_em(&caminho, &recencia).expect("salvar");
        let lida = carregar_de(&caminho);

        assert_eq!(lida.ids(), ["dividir-direita", "novo-worktree"]);
    }

    #[test]
    fn arquivo_torto_vira_recencia_vazia() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("palette.json");
        std::fs::write(&caminho, "{ nao é json").expect("escrever");

        assert!(carregar_de(&caminho).ids().is_empty());
    }

    #[test]
    fn repetido_e_excedente_ficam_de_fora() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("palette.json");
        let ids: Vec<String> = (0..60).map(|indice| format!("item-{indice}")).collect();
        let arquivo = serde_json::json!({ "recent": ids });
        std::fs::write(&caminho, arquivo.to_string()).expect("escrever");

        let lida = carregar_de(&caminho);

        assert_eq!(lida.ids().len(), core_state::paleta::RECENCIA_MAX);
        assert_eq!(lida.ids()[0], "item-0");
    }
}
