//! Leitura tolerante, escrita atômica e rotação de arquivos JSON.
//!
//! As regras vêm do `04` §5: arquivo ilegível ≠ ausente, arquivo corrompido é preservado ao lado,
//! escrita atômica que não quebra symlink de dotfiles, e versão de schema mais nova é somente
//! leitura.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io;
use std::path::{Path, PathBuf};

/// Versão de schema dos arquivos que este app escreve. Versão maior é de um app mais novo:
/// lê-se, mas não se grava por cima (`04` §5.7).
pub const VERSAO_ESTADO: u32 = 2;

/// Valor lido, com a marca de quem pode ser regravado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Documento<T> {
    /// Conteúdo decodificado.
    pub valor: T,
    /// `false` quando o arquivo veio de uma versão mais nova (somente leitura).
    pub gravavel: bool,
}

/// Resultado de uma leitura tolerante. Nenhum dos casos é erro fatal para o app.
#[derive(Debug)]
pub enum Leitura<T> {
    /// Leu e decodificou.
    Ok(Documento<T>),
    /// Arquivo não existe: use o padrão e grave normalmente.
    Ausente,
    /// Existe e não pôde ser lido: use o padrão, mas **não** grave por cima (`04` §5.2).
    Ilegivel(String),
    /// Não decodificou: os bytes foram movidos para `*.corrupt` e o padrão vale (`04` §5.3).
    Corrompido,
}

/// Só o campo de versão, lido antes do documento.
#[derive(serde::Deserialize)]
struct Meta {
    #[serde(default, rename = "schemaVersion")]
    versao: u32,
}

/// Lê e decodifica o arquivo, aplicando as regras de robustez do `04` §5.
pub fn ler<T: DeserializeOwned>(caminho: &Path) -> Leitura<T> {
    let texto = match std::fs::read_to_string(caminho) {
        Ok(texto) => texto,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Leitura::Ausente,
        Err(erro) => return Leitura::Ilegivel(erro.to_string()),
    };

    let versao = serde_json::from_str::<Meta>(&texto).map_or(0, |meta| meta.versao);
    let mais_nova = versao > VERSAO_ESTADO;

    match serde_json::from_str::<T>(&texto) {
        Ok(valor) => Leitura::Ok(Documento {
            valor,
            gravavel: !mais_nova,
        }),
        // Arquivo de versão mais nova: preservar os bytes importa mais que o erro de decodificação.
        Err(erro) if mais_nova => {
            Leitura::Ilegivel(format!("schemaVersion {versao} mais nova ({erro})"))
        }
        Err(_) => {
            rotacionar(caminho);
            Leitura::Corrompido
        }
    }
}

/// Grava o texto de forma atômica (temporário + rename), criando o diretório e seguindo symlink.
pub fn escrever(caminho: &Path, texto: &str) -> io::Result<()> {
    let destino = destino_real(caminho);

    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai)?;
    }

    let nome = destino.file_name().map_or_else(
        || "arapua".into(),
        |nome| nome.to_string_lossy().into_owned(),
    );
    let temporario = destino.with_file_name(format!(".{nome}.tmp"));

    // `sync_all` antes do rename: sem ele uma queda de energia logo depois do rename pode deixar o
    // arquivo renomeado e **vazio** (o conteúdo ainda no page cache).
    {
        use std::io::Write;
        let mut arquivo = std::fs::File::create(&temporario)?;
        arquivo.write_all(texto.as_bytes())?;
        arquivo.sync_all()?;
    }
    std::fs::rename(&temporario, &destino)?;

    // O nome novo também precisa estar no disco, senão o rename some no próximo boot.
    if let Some(pai) = destino.parent()
        && let Ok(diretorio) = std::fs::File::open(pai)
    {
        let _ = diretorio.sync_all();
    }

    Ok(())
}

/// Grava o valor como JSON indentado.
pub fn escrever_json<T: Serialize>(caminho: &Path, valor: &T) -> io::Result<()> {
    let texto = serde_json::to_string_pretty(valor).map_err(io::Error::other)?;
    escrever(caminho, &texto)
}

/// Move o arquivo ilegível para `<nome>.corrupt` (ou `.corrupt.N`) preservando os bytes.
pub fn rotacionar(caminho: &Path) -> Option<PathBuf> {
    for sufixo in 1..=9 {
        let mut nome = caminho.as_os_str().to_owned();
        nome.push(if sufixo == 1 {
            ".corrupt".into()
        } else {
            format!(".corrupt.{sufixo}")
        });

        let alvo = PathBuf::from(nome);
        if !alvo.exists() {
            return std::fs::rename(caminho, &alvo).ok().map(|()| alvo);
        }
    }

    None
}

/// Onde o conteúdo deve cair: se o caminho é symlink (config em dotfiles), grava no alvo e
/// mantém o link (`04` §5.5).
fn destino_real(caminho: &Path) -> PathBuf {
    let Ok(meta) = std::fs::symlink_metadata(caminho) else {
        return caminho.to_path_buf();
    };

    if !meta.file_type().is_symlink() {
        return caminho.to_path_buf();
    }

    let Ok(link) = std::fs::read_link(caminho) else {
        return caminho.to_path_buf();
    };

    if link.is_absolute() {
        return link;
    }

    caminho.parent().map_or(link.clone(), |pai| pai.join(&link))
}

#[cfg(test)]
mod tests {
    use super::{Leitura, VERSAO_ESTADO, escrever, escrever_json, ler, rotacionar};
    use serde::{Deserialize, Serialize};
    use std::path::{Path, PathBuf};

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Estado {
        #[serde(default, rename = "schemaVersion")]
        versao: u32,
        #[serde(default)]
        nome: String,
    }

    fn arquivo(dir: &tempfile::TempDir, nome: &str) -> PathBuf {
        dir.path().join(nome)
    }

    #[test]
    fn arquivo_ausente_nao_e_erro() {
        let dir = tempfile::tempdir().expect("tempdir");

        assert!(matches!(
            ler::<Estado>(&arquivo(&dir, "state.json")),
            Leitura::Ausente
        ));
    }

    #[test]
    fn le_e_marca_como_gravavel_na_versao_conhecida() {
        let dir = tempfile::tempdir().expect("tempdir");
        escrever(
            &arquivo(&dir, "state.json"),
            &format!(r#"{{"schemaVersion":{VERSAO_ESTADO},"nome":"ana"}}"#),
        )
        .expect("escrever");

        let Leitura::Ok(documento) = ler::<Estado>(&arquivo(&dir, "state.json")) else {
            panic!("deveria ler");
        };

        assert_eq!(documento.valor.nome, "ana");
        assert!(documento.gravavel);
    }

    #[test]
    fn versao_mais_nova_e_somente_leitura() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        escrever(
            &caminho,
            &format!(r#"{{"schemaVersion":{},"nome":"ana"}}"#, VERSAO_ESTADO + 1),
        )
        .expect("escrever");

        let Leitura::Ok(documento) = ler::<Estado>(&caminho) else {
            panic!("deveria ler");
        };

        assert!(!documento.gravavel);
    }

    #[test]
    fn versao_mais_nova_que_nao_decodifica_nao_e_rotacionada() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        escrever(
            &caminho,
            &format!(r#"{{"schemaVersion":{},"outro":1}}"#, VERSAO_ESTADO + 1),
        )
        .expect("escrever");

        // `nome` é obrigatório para o leitor de teste: a decodificação falha.
        let leitura = ler::<EstadoObrigatorio>(&caminho);

        assert!(matches!(leitura, Leitura::Ilegivel(_)));
        assert!(
            caminho.exists(),
            "os bytes do app mais novo são preservados"
        );
        assert!(!arquivo(&dir, "state.json.corrupt").exists());
    }

    #[test]
    fn arquivo_corrompido_vai_para_corrupt_e_o_padrao_vale() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        escrever(&caminho, "{ isso não é json").expect("escrever");

        assert!(matches!(ler::<Estado>(&caminho), Leitura::Corrompido));
        assert!(!caminho.exists());
        assert_eq!(
            std::fs::read_to_string(arquivo(&dir, "state.json.corrupt")).expect("bytes"),
            "{ isso não é json"
        );
    }

    #[test]
    fn arquivo_ilegivel_nao_e_sobrescrito() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        std::fs::create_dir(&caminho).expect("diretório no lugar do arquivo");

        assert!(matches!(ler::<Estado>(&caminho), Leitura::Ilegivel(_)));
        assert!(caminho.is_dir(), "nada é gravado por cima");
    }

    #[test]
    fn escrita_cria_o_diretorio_e_troca_o_conteudo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("a").join("b").join("state.json");

        escrever(&caminho, "um").expect("primeira");
        escrever(&caminho, "dois").expect("segunda");

        assert_eq!(std::fs::read_to_string(&caminho).expect("ler"), "dois");
        assert!(
            !caminho.with_file_name(".state.json.tmp").exists(),
            "temporário é renomeado, não sobra"
        );
    }

    #[test]
    fn escrita_json_ida_e_volta() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        let estado = Estado {
            versao: VERSAO_ESTADO,
            nome: "ana".into(),
        };

        escrever_json(&caminho, &estado).expect("escrever");

        let Leitura::Ok(documento) = ler::<Estado>(&caminho) else {
            panic!("deveria ler");
        };
        assert_eq!(documento.valor, estado);
    }

    #[test]
    fn escrita_preserva_symlink_de_dotfiles() {
        let dir = tempfile::tempdir().expect("tempdir");
        let alvo = dir.path().join("dotfiles").join("config.json");
        std::fs::create_dir_all(alvo.parent().expect("pai")).expect("criar");
        std::fs::write(&alvo, "antigo").expect("alvo");

        let link = dir.path().join("config.json");
        std::os::unix::fs::symlink(Path::new("dotfiles/config.json"), &link).expect("symlink");

        escrever(&link, "novo").expect("gravar pelo link");

        assert_eq!(std::fs::read_to_string(&alvo).expect("alvo"), "novo");
        assert_eq!(
            std::fs::read_link(&link).expect("link"),
            PathBuf::from("dotfiles/config.json"),
            "o link continua link"
        );
    }

    #[test]
    fn rotacao_nao_sobrescreve_corrupt_anterior() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = arquivo(&dir, "state.json");
        escrever(&caminho, "primeiro").expect("escrever");

        let primeiro = rotacionar(&caminho).expect("rotacionou");
        escrever(&caminho, "segundo").expect("escrever");
        let segundo = rotacionar(&caminho).expect("rotacionou");

        assert_eq!(primeiro, arquivo(&dir, "state.json.corrupt"));
        assert_eq!(segundo, arquivo(&dir, "state.json.corrupt.2"));
        assert_eq!(
            std::fs::read_to_string(&primeiro).expect("bytes"),
            "primeiro"
        );
    }

    #[test]
    fn rotacao_de_arquivo_inexistente_nao_cria_nada() {
        let dir = tempfile::tempdir().expect("tempdir");

        assert_eq!(rotacionar(&arquivo(&dir, "sumido.json")), None);
    }

    #[derive(Debug, Deserialize)]
    struct EstadoObrigatorio {
        #[expect(dead_code, reason = "só a decodificação importa neste teste")]
        nome: String,
    }
}
