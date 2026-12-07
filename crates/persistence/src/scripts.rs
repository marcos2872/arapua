//! Scripts do repositório (`.arapua/scripts.json`) e globais (`$XDG_CONFIG_HOME/arapua/scripts.json`).
//!
//! A leitura é tolerante registro a registro (`04` §5.8): um script torto é descartado com o motivo
//! e os outros entram. Arquivo ausente é "não configurado" (`None`), que é diferente de lista vazia
//! (`03` §4.1). A escrita é a atômica de `arquivo` (temporário + rename).

use std::io;
use std::path::{Path, PathBuf};

use core_state::script::{self, Script};

/// Diretório dentro do repositório.
pub const DIRETORIO: &str = ".arapua";
/// Nome do arquivo, no repositório e na config.
pub const ARQUIVO: &str = "scripts.json";

/// Documento do arquivo.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct Documento {
    #[serde(default)]
    scripts: Vec<serde_json::Value>,
}

/// O que a leitura devolveu: os scripts válidos e o que foi descartado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lido {
    /// Scripts válidos, na ordem do arquivo.
    pub scripts: Vec<Script>,
    /// Motivo do descarte, quando houve algum.
    pub problema: Option<String>,
}

impl Lido {
    /// Descreve o descarte juntando os motivos (para a barra de status).
    fn anotar(&mut self, motivo: impl std::fmt::Display) {
        match &mut self.problema {
            Some(anterior) => anterior.push_str(&format!("; {motivo}")),
            None => self.problema = Some(motivo.to_string()),
        }
    }
}

/// Caminho do arquivo do repositório (existe ou não).
#[must_use]
pub fn caminho_do_repo(raiz: &Path) -> PathBuf {
    raiz.join(DIRETORIO).join(ARQUIVO)
}

/// Caminho do arquivo global, quando dá para descobrir.
#[must_use]
pub fn caminho_global() -> Option<PathBuf> {
    crate::config(ARQUIVO)
}

/// Scripts do repositório; `None` = arquivo ausente (não configurado).
#[must_use]
pub fn carregar(raiz: &Path) -> Option<Lido> {
    carregar_de(&caminho_do_repo(raiz))
}

/// Scripts globais; `None` = arquivo ausente ou sem config descobrível.
#[must_use]
pub fn carregar_globais() -> Option<Lido> {
    caminho_global().and_then(|caminho| carregar_de(&caminho))
}

/// Scripts de um arquivo; `None` = ausente ou ilegível (não inventa lista vazia).
#[must_use]
pub fn carregar_de(caminho: &Path) -> Option<Lido> {
    let texto = std::fs::read_to_string(caminho).ok()?;
    Some(parse(&texto))
}

/// Decodifica o texto descartando o que não serve.
#[must_use]
pub fn parse(texto: &str) -> Lido {
    let Ok(documento) = serde_json::from_str::<Documento>(texto) else {
        return Lido {
            scripts: Vec::new(),
            problema: Some("scripts.json ilegível".to_owned()),
        };
    };

    let mut lido = Lido::default();
    for (indice, valor) in documento.scripts.into_iter().enumerate() {
        let mut script = match serde_json::from_value::<Script>(valor) {
            Ok(script) => script,
            Err(erro) => {
                lido.anotar(format!("script {}: {erro}", indice + 1));
                continue;
            }
        };

        if let Err(motivo) = script.validar() {
            lido.anotar(format!("script {} (`{}`): {motivo}", indice + 1, script.id));
            continue;
        }

        if lido.scripts.iter().any(|outro| outro.id == script.id) {
            lido.anotar(format!(
                "script {}: id `{}` repetido",
                indice + 1,
                script.id
            ));
            continue;
        }

        lido.scripts.push(script);
    }

    lido
}

/// Grava os scripts do repositório (cria `.arapua/`), de forma atômica.
pub fn salvar(raiz: &Path, scripts: &[Script]) -> io::Result<()> {
    salvar_em(&caminho_do_repo(raiz), scripts)
}

/// Grava os scripts globais.
pub fn salvar_globais(scripts: &[Script]) -> io::Result<()> {
    match caminho_global() {
        Some(caminho) => salvar_em(&caminho, scripts),
        None => Err(io::Error::other("sem diretório de configuração")),
    }
}

fn salvar_em(caminho: &Path, scripts: &[Script]) -> io::Result<()> {
    // A lista do arquivo é o que foi validado: o `Documento` só existe para ter o campo `scripts`.
    let documento = serde_json::json!({ "scripts": scripts });
    crate::arquivo::escrever_json(caminho, &documento)
}

/// Conteúdo de exemplo, usado pelo botão "criar exemplo" dos Ajustes.
#[must_use]
pub fn exemplo() -> String {
    let scripts = [
        Script {
            id: "setup".to_owned(),
            nome: "preparação".to_owned(),
            tipo: script::TipoScript::Setup,
            comando: "echo 'instalando dependências…' # mise install; cargo fetch".to_owned(),
        },
        Script {
            id: "run".to_owned(),
            nome: "rodar".to_owned(),
            tipo: script::TipoScript::Run,
            comando: "cargo run".to_owned(),
        },
        Script {
            id: "test".to_owned(),
            nome: "testes".to_owned(),
            tipo: script::TipoScript::Test,
            comando: "cargo test".to_owned(),
        },
    ];

    serde_json::to_string_pretty(&serde_json::json!({ "scripts": scripts }))
        .unwrap_or_else(|_| "{\"scripts\": []}".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_state::script::TipoScript;

    fn script(id: &str) -> Script {
        Script {
            id: id.to_owned(),
            nome: id.to_owned(),
            tipo: TipoScript::Custom,
            comando: "echo ok".to_owned(),
        }
    }

    #[test]
    fn arquivo_ausente_nao_e_lista_vazia() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(carregar(dir.path()).is_none());
    }

    #[test]
    fn json_quebrado_nao_derruba_e_nao_inventa_script() {
        let lido = parse("{ isto não é json");
        assert!(lido.scripts.is_empty());
        assert!(lido.problema.is_some());
    }

    #[test]
    fn script_invalido_e_descartado_sem_derrubar_os_outros() {
        let texto = r#"{
            "scripts": [
                { "id": "run", "tipo": "run", "comando": "cargo run" },
                { "id": "Run!", "tipo": "run", "comando": "quebrado" },
                { "id": "misterio", "tipo": "desconhecido", "comando": "x" },
                { "id": "test", "nome": "", "tipo": "test", "comando": "cargo test" }
            ]
        }"#;

        let lido = parse(texto);

        assert_eq!(
            lido.scripts
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            ["run", "test"]
        );
        assert_eq!(lido.scripts[1].nome, "test", "nome vazio vira o id");
        let problema = lido.problema.expect("motivo do descarte");
        assert!(problema.contains("Run!"), "{problema}");
    }

    #[test]
    fn id_repetido_fica_com_o_primeiro() {
        let texto = r#"{
            "scripts": [
                { "id": "run", "nome": "um", "tipo": "run", "comando": "um" },
                { "id": "run", "nome": "dois", "tipo": "run", "comando": "dois" }
            ]
        }"#;

        let lido = parse(texto);

        assert_eq!(lido.scripts.len(), 1);
        assert_eq!(lido.scripts[0].nome, "um");
        assert!(lido.problema.is_some_and(|p| p.contains("repetido")));
    }

    #[test]
    fn ida_e_volta_no_repositorio() {
        let dir = tempfile::tempdir().expect("tempdir");
        let scripts = vec![script("run"), script("test")];

        salvar(dir.path(), &scripts).expect("salvar");
        let lido = carregar(dir.path()).expect("arquivo existe");

        assert_eq!(lido.scripts, scripts);
        assert_eq!(lido.problema, None);
        assert!(caminho_do_repo(dir.path()).ends_with(".arapua/scripts.json"));
    }

    #[test]
    fn exemplo_do_botao_carrega_sem_problema() {
        let lido = parse(&exemplo());
        assert_eq!(lido.scripts.len(), 3);
        assert_eq!(lido.problema, None);
    }
}
