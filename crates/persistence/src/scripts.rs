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
    escrever_scripts(caminho, &documento)
}

/// Escreve no arquivo de scripts: dentro de repositório (pai `.arapua`) não segue symlink;
/// config global mantém o modo dotfiles.
fn escrever_scripts(caminho: &Path, documento: &serde_json::Value) -> io::Result<()> {
    let no_repo = caminho
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|nome| nome == DIRETORIO);
    if no_repo {
        crate::arquivo::escrever_json_sem_symlink(caminho, documento)
    } else {
        crate::arquivo::escrever_json(caminho, documento)
    }
}

fn recusar_symlink_no_repo(caminho: &Path) -> io::Result<()> {
    let no_repo = caminho
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|nome| nome == DIRETORIO);
    if no_repo {
        crate::arquivo::verificar_sem_symlink(caminho)?;
    }
    Ok(())
}

/// Grava o `scripts.json` global de exemplo (usado pelo botão em Configurações).
pub fn salvar_exemplo_global() -> io::Result<()> {
    let caminho =
        caminho_global().ok_or_else(|| io::Error::other("sem diretório de configuração"))?;
    exemplo_em(&caminho)
}

/// Grava o exemplo num caminho já resolvido (testável sem tocar no XDG do processo).
pub fn exemplo_em(caminho: &Path) -> io::Result<()> {
    crate::arquivo::escrever(caminho, &exemplo())
}

/// Adiciona um script a um arquivo, mexendo no JSON cru.
///
/// Ler → empurrar → gravar atômico: o que já estava no arquivo (inclusive campo que esta versão não
/// conhece) continua lá, e um arquivo ilegível dá erro **sem** ser reescrito. O id já vem resolvido
/// pela UI (`core_state::script::novo`).
pub fn adicionar(caminho: &Path, script: &Script) -> io::Result<()> {
    recusar_symlink_no_repo(caminho)?;
    let mut documento = match std::fs::read_to_string(caminho) {
        Ok(texto) => match serde_json::from_str::<serde_json::Value>(&texto) {
            Ok(documento) => documento,
            Err(erro) => {
                let _ = crate::arquivo::rotacionar(caminho);
                return Err(io::Error::other(format!(
                    "scripts.json ilegível ({erro}); bytes preservados"
                )));
            }
        },
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => serde_json::json!({ "scripts": [] }),
        Err(erro) => return Err(erro),
    };

    let objeto = &mut documento;
    if !objeto.is_object() {
        return Err(io::Error::other("scripts.json não é um objeto"));
    }

    let lista = objeto
        .as_object_mut()
        .expect("objeto conferido acima")
        .entry("scripts")
        .or_insert_with(|| serde_json::json!([]));
    let Some(lista) = lista.as_array_mut() else {
        return Err(io::Error::other("`scripts` não é uma lista"));
    };
    lista.push(serde_json::to_value(script).map_err(io::Error::other)?);

    escrever_scripts(caminho, objeto)
}

/// Remove um script do arquivo pelo id. Devolve `true` quando havia o que remover.
pub fn remover(caminho: &Path, id: &str) -> io::Result<bool> {
    let mut documento = ler(caminho)?;
    let mut removeu = false;

    if let Some(lista) = documento
        .get_mut("scripts")
        .and_then(|valor| valor.as_array_mut())
    {
        let antes = lista.len();
        lista.retain(|item| item.get("id").and_then(|id| id.as_str()) != Some(id));
        removeu = lista.len() != antes;
    }

    if removeu {
        escrever_scripts(caminho, &documento)?;
    }

    Ok(removeu)
}

/// Substitui o script de mesmo id, preservando os outros (ordem inclusive).
pub fn atualizar(caminho: &Path, script: &Script) -> io::Result<bool> {
    let mut documento = ler(caminho)?;
    let novo = serde_json::to_value(script).map_err(io::Error::other)?;
    let mut trocou = false;

    if let Some(lista) = documento
        .get_mut("scripts")
        .and_then(|valor| valor.as_array_mut())
        && let Some(item) = lista
            .iter_mut()
            .find(|item| item.get("id").and_then(|id| id.as_str()) == Some(script.id.as_str()))
    {
        *item = novo;
        trocou = true;
    }

    if trocou {
        escrever_scripts(caminho, &documento)?;
    }

    Ok(trocou)
}

/// Documento do arquivo, conferindo que `scripts` é lista (arquivo ausente = lista vazia).
fn ler(caminho: &Path) -> io::Result<serde_json::Value> {
    recusar_symlink_no_repo(caminho)?;
    let documento = match std::fs::read_to_string(caminho) {
        Ok(texto) => serde_json::from_str::<serde_json::Value>(&texto)
            .map_err(|erro| io::Error::other(format!("scripts.json ilegível: {erro}")))?,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => serde_json::json!({ "scripts": [] }),
        Err(erro) => return Err(erro),
    };

    if !documento
        .get("scripts")
        .is_some_and(|valor| valor.is_array())
    {
        return Err(io::Error::other("`scripts` não é uma lista"));
    }

    Ok(documento)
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
    fn adicionar_preserva_o_que_ja_estava_no_arquivo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = caminho_do_repo(dir.path());
        std::fs::create_dir_all(caminho.parent().expect("pai")).expect("criar dir");
        std::fs::write(
            &caminho,
            r##"{ "scripts": [ { "id": "run", "tipo": "run", "comando": "cargo run", "cor": "#fff" } ] }"##,
        )
        .expect("escrever");

        let mut novo = script("test");
        novo.nome = "testes".to_owned();
        adicionar(&caminho, &novo).expect("adicionar");

        let texto = std::fs::read_to_string(&caminho).expect("ler");
        assert!(
            texto.contains("\"cor\""),
            "campo desconhecido sobrevive: {texto}"
        );
        let lido = parse(&texto);
        assert_eq!(
            lido.scripts
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            ["run", "test"]
        );
    }

    #[test]
    fn adicionar_cria_o_arquivo_quando_nao_existe() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = caminho_do_repo(dir.path());

        adicionar(&caminho, &script("run")).expect("adicionar");

        assert_eq!(carregar(dir.path()).expect("existe").scripts.len(), 1);
    }

    #[test]
    fn adicionar_em_arquivo_torto_preserva_os_bytes_e_nao_reescreve() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = caminho_do_repo(dir.path());
        std::fs::create_dir_all(caminho.parent().expect("pai")).expect("criar dir");
        std::fs::write(&caminho, "{ isto não é json").expect("escrever");

        let resultado = adicionar(&caminho, &script("run"));

        assert!(
            resultado.is_err(),
            "arquivo corrompido não pode ser reescrito"
        );
        assert!(!caminho.exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join(".arapua/scripts.json.corrupt"))
                .expect("bytes preservados"),
            "{ isto não é json"
        );
    }

    #[test]
    fn scripts_do_repo_nao_seguem_symlink() {
        let dir = tempfile::tempdir().expect("tempdir");
        let alvo = dir.path().join("alvo.txt");
        std::fs::write(&alvo, "original").expect("alvo");
        let arapua = dir.path().join(".arapua");
        std::fs::create_dir_all(&arapua).expect("dir");
        let caminho = arapua.join(ARQUIVO);
        std::os::unix::fs::symlink(&alvo, &caminho).expect("symlink");

        assert!(adicionar(&caminho, &script("run")).is_err());
        assert!(salvar(dir.path(), &[script("run")]).is_err());
        assert_eq!(
            std::fs::read_to_string(&alvo).expect("alvo intacto"),
            "original"
        );
    }

    #[test]
    fn exemplo_grava_e_le_de_volta() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("scripts.json");

        exemplo_em(&caminho).expect("exemplo");
        let lido = carregar_de(&caminho).expect("existe");

        assert_eq!(lido.scripts.len(), 3);
        assert_eq!(lido.problema, None);
    }

    #[test]
    fn remover_tira_so_o_script_pedido() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = caminho_do_repo(dir.path());
        std::fs::create_dir_all(caminho.parent().expect("pai")).expect("criar dir");
        salvar(dir.path(), &[script("run"), script("test")]).expect("salvar");

        assert!(remover(&caminho, "run").expect("remover"));
        let ids: Vec<String> = carregar(dir.path())
            .expect("existe")
            .scripts
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(ids, ["test"]);

        assert!(!remover(&caminho, "nao-existe").expect("remover de novo"));
    }

    #[test]
    fn atualizar_troca_o_script_de_mesmo_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = caminho_do_repo(dir.path());
        std::fs::create_dir_all(caminho.parent().expect("pai")).expect("criar dir");
        salvar(dir.path(), &[script("run")]).expect("salvar");

        let mut novo = script("run");
        novo.nome = "build completo".to_owned();
        novo.comando = "cargo build --release".to_owned();
        assert!(atualizar(&caminho, &novo).expect("atualizar"));

        let lido = carregar(dir.path()).expect("existe");
        assert_eq!(lido.scripts[0].nome, "build completo");
        assert_eq!(lido.scripts[0].comando, "cargo build --release");
    }

    #[test]
    fn exemplo_do_botao_carrega_sem_problema() {
        let lido = parse(&exemplo());
        assert_eq!(lido.scripts.len(), 3);
        assert_eq!(lido.problema, None);
    }
}
