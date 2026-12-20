//! Onde vive o socket de controle, quem está vivo e o fio de uma linha por conexão.
//!
//! `05` §7.1: um socket por processo, `<dir>/pid-<pid>`, em diretório só do usuário.

use std::io::{BufRead, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};

/// Teto de uma linha do protocolo (pedido ou resposta).
pub const TETO_LINHA: usize = 64 * 1024;

/// Margem do `sun_path`: o campo tem 108 bytes no Linux e a margem cobre o terminador.
pub const LIMITE_CAMINHO: usize = 106;

/// Diretório do socket: `$XDG_RUNTIME_DIR/arapua`, senão `/tmp/arapua-<uid>`.
#[must_use]
pub fn diretorio() -> Option<PathBuf> {
    diretorio_de(
        std::env::var_os("XDG_RUNTIME_DIR")
            .as_deref()
            .map(Path::new),
        uid_do_processo(),
    )
}

/// Regra de escolha, testável sem mexer no ambiente do processo.
#[must_use]
pub fn diretorio_de(runtime: Option<&Path>, uid: Option<u32>) -> Option<PathBuf> {
    match runtime.filter(|dir| dir.is_absolute()) {
        Some(dir) => Some(dir.join("arapua")),
        None => uid.map(|uid| PathBuf::from("/tmp").join(format!("arapua-{uid}"))),
    }
}

/// Uid de quem roda o app, lido do `/proc` (sem `libc`).
#[must_use]
pub fn uid_do_processo() -> Option<u32> {
    use std::os::unix::fs::MetadataExt;

    std::fs::metadata("/proc/self").ok().map(|meta| meta.uid())
}

/// Caminho do socket de um processo, quando ele cabe no limite do sistema.
#[must_use]
pub fn caminho(pid: u32) -> Option<PathBuf> {
    diretorio().and_then(|dir| caminho_em(&dir, pid))
}

/// Igual a [`caminho`], com o diretório já resolvido.
#[must_use]
pub fn caminho_em(dir: &Path, pid: u32) -> Option<PathBuf> {
    let caminho = dir.join(format!("pid-{pid}"));

    (caminho.as_os_str().as_bytes().len() <= LIMITE_CAMINHO).then_some(caminho)
}

/// Cria o diretório do socket, fechado para os outros usuários (`0700`).
///
/// Recusa symlink no caminho e diretório que não é do usuário do processo: o fallback em `/tmp`
/// não pode ser redirecionado por outro usuário local.
pub fn preparar(dir: &Path) -> std::io::Result<()> {
    for _ in 0..3 {
        match std::fs::symlink_metadata(dir) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "o diretório do socket é um symlink",
                    ));
                }
                if !meta.is_dir() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::NotADirectory,
                        "o caminho do socket não é um diretório",
                    ));
                }
                if uid_do_processo().is_some_and(|uid| meta.uid() != uid) {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "o diretório do socket pertence a outro usuário",
                    ));
                }
                return std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {
                if let Some(pai) = dir.parent()
                    && !pai.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(pai)?;
                }
                match std::fs::DirBuilder::new().mode(0o700).create(dir) {
                    Ok(()) => {}
                    Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(erro) => return Err(erro),
                }
            }
            Err(erro) => return Err(erro),
        }
    }

    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "o diretório do socket mudou durante a preparação",
    ))
}

/// Nome do arquivo que diz quem é a instância dona da janela.
const TRAVA: &str = "instancia.lock";

/// Quem abre a janela: uma instância por usuário.
///
/// Duas janelas não são dois apps: elas dividem o `state.json` (last-writer-wins, abas da outra
/// somem) e as sessões `app-<tab>` (o `reap` de uma mata as sessões da outra), então a segunda
/// entrega o pedido à primeira e sai.
#[derive(Debug)]
pub enum Instancia {
    /// Este processo é a instância dona da janela.
    Dona(Trava),
    /// Outra instância viva, com o pid do dono.
    Outra(u32),
    /// Não deu para travar (sem diretório ou sem permissão): seguir sem trava é melhor que não
    /// abrir a janela.
    SemTrava,
}

/// Arquivo da trava. Soltar o valor libera a próxima instância.
#[derive(Debug)]
pub struct Trava {
    caminho: PathBuf,
}

impl Drop for Trava {
    fn drop(&mut self) {
        // Se a trava foi roubada/substituída por outra instância, soltar este valor não pode
        // apagar o arquivo do dono novo.
        if dono_da_trava(&self.caminho) == Some(std::process::id()) {
            let _ = std::fs::remove_file(&self.caminho);
        }
    }
}

/// Marca este processo como a instância dona da janela (`instancia.lock` no diretório do socket).
#[must_use]
pub fn travar_instancia() -> Instancia {
    match diretorio() {
        Some(dir) => travar_em(&dir).unwrap_or(Instancia::SemTrava),
        None => Instancia::SemTrava,
    }
}

/// Igual a [`travar_instancia`], com o diretório já resolvido (o que os testes usam).
///
/// # Erros
/// Falha de sistema ao criar o diretório ou o arquivo.
pub fn travar_em(dir: &Path) -> std::io::Result<Instancia> {
    preparar(dir)?;
    let caminho = dir.join(TRAVA);

    for _ in 0..8 {
        match criar_trava(dir, &caminho) {
            Ok(()) => return Ok(Instancia::Dona(Trava { caminho })),
            Err(erro) if erro.kind() == std::io::ErrorKind::AlreadyExists => {
                // O pid é escrito antes do `hard_link`, então a trava nunca aparece vazia numa
                // criação nova; um arquivo vazio só pode ser de uma versão antiga/queda rara.
                let dono = dono_da_trava(&caminho).or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    dono_da_trava(&caminho)
                });

                match dono {
                    Some(pid) if processo_vivo(pid) => return Ok(Instancia::Outra(pid)),
                    // Trava órfã: o dono morreu sem soltar (SIGKILL, queda). Só remove se o
                    // conteúdo ainda for do pid morto que leu.
                    Some(pid) => {
                        if dono_da_trava(&caminho) == Some(pid) {
                            let _ = std::fs::remove_file(&caminho);
                        }
                    }
                    None => {
                        if trava_vazia_antiga(&caminho) {
                            let _ = std::fs::remove_file(&caminho);
                        } else {
                            // Vazio recente: alguém está criando ou algo segura o arquivo. Não
                            // roubamos a trava (duas janelas dividiriam o estado).
                            return Ok(Instancia::Outra(0));
                        }
                    }
                }
            }
            Err(erro) => return Err(erro),
        }
    }

    Ok(Instancia::Outra(0))
}

/// Publica a trava com o pid já escrito: o arquivo só aparece pelo `hard_link` atômico.
fn criar_trava(dir: &Path, caminho: &Path) -> std::io::Result<()> {
    let temporario = dir.join(format!(".{TRAVA}.{}.tmp", std::process::id()));
    let mut arquivo = std::fs::File::create(&temporario)?;
    arquivo.write_all(std::process::id().to_string().as_bytes())?;
    arquivo.sync_all()?;
    drop(arquivo);

    let resultado = std::fs::hard_link(&temporario, caminho);
    let _ = std::fs::remove_file(&temporario);
    resultado
}

/// Trava vazia esquecida por uma criação muito antiga (fora do padrão atual) pode ser limpa.
fn trava_vazia_antiga(caminho: &Path) -> bool {
    std::fs::symlink_metadata(caminho)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|quando| quando.elapsed().ok())
        .is_some_and(|idade| idade >= std::time::Duration::from_secs(5))
}

/// Pid escrito na trava, quando dá para ler.
fn dono_da_trava(caminho: &Path) -> Option<u32> {
    std::fs::read_to_string(caminho).ok()?.trim().parse().ok()
}

/// Apaga sockets de processos que não existem mais. Devolve o que saiu.
pub fn limpar_mortos(dir: &Path) -> Vec<PathBuf> {
    let mut removidos = Vec::new();

    let Ok(entradas) = std::fs::read_dir(dir) else {
        return removidos;
    };

    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let Some(pid) = pid_do_nome(&caminho) else {
            continue;
        };
        if !processo_vivo(pid) && std::fs::remove_file(&caminho).is_ok() {
            removidos.push(caminho);
        }
    }

    removidos
}

/// Sockets de processos vivos, do mais recente para o mais antigo (o CLI escolhe o primeiro).
#[must_use]
pub fn vivos(dir: &Path) -> Vec<PathBuf> {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut encontrados: Vec<(SystemTime, PathBuf)> = entradas
        .flatten()
        .filter(|entrada| pid_do_nome(&entrada.path()).is_some_and(processo_vivo))
        .map(|entrada| {
            let modificado = entrada
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (modificado, entrada.path())
        })
        .collect();

    encontrados.sort_by_key(|(modificado, _)| std::cmp::Reverse(*modificado));
    encontrados
        .into_iter()
        .map(|(_, caminho)| caminho)
        .collect()
}

/// O processo existe? (`/proc/<pid>`, sem sinal: `kill(pid, 0)` precisaria de `libc`)
#[must_use]
pub fn processo_vivo(pid: u32) -> bool {
    Path::new("/proc").join(pid.to_string()).exists()
}

/// Pid de um arquivo `pid-<n>`; `None` para qualquer outro nome.
#[must_use]
pub fn pid_do_nome(caminho: &Path) -> Option<u32> {
    caminho
        .file_name()?
        .to_str()?
        .strip_prefix("pid-")?
        .parse()
        .ok()
}

/// Conecta no socket de uma instância.
pub fn conectar(caminho: &Path) -> std::io::Result<UnixStream> {
    UnixStream::connect(caminho)
}

/// Escreve uma mensagem de uma linha.
pub fn escrever_linha(stream: &mut impl Write, texto: &str) -> std::io::Result<()> {
    stream.write_all(texto.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()
}

/// Lê uma linha, sem o terminador, com teto de tamanho.
pub fn ler_linha(leitor: impl BufRead, teto: usize) -> std::io::Result<String> {
    let mut buffer = Vec::new();
    // +2 cobre o terminador (`\n` ou `\r\n`) de uma linha cujo conteúdo tem exatamente `teto`.
    leitor
        .take(teto as u64 + 2)
        .read_until(b'\n', &mut buffer)?;

    while matches!(buffer.last(), Some(b'\n' | b'\r')) {
        buffer.pop();
    }

    if buffer.len() > teto {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "linha longa demais",
        ));
    }

    String::from_utf8(buffer)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "linha não é UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::{
        Instancia, LIMITE_CAMINHO, TRAVA, Trava, caminho_em, diretorio_de, ler_linha,
        limpar_mortos, pid_do_nome, preparar, processo_vivo, travar_em, vivos,
    };
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    /// Pid acima de qualquer `pid_max` de fábrica: com certeza morto.
    const MORTO: u32 = 4_294_967_294;

    #[test]
    fn trava_de_instancia_bloqueia_a_segunda_e_libera_na_saida() {
        let dir = tempfile::tempdir().expect("tempdir");

        let primeira = travar_em(dir.path()).expect("travar");
        assert!(matches!(primeira, Instancia::Dona(_)));

        let segunda = travar_em(dir.path()).expect("tentar de novo");
        match segunda {
            Instancia::Outra(pid) => assert_eq!(pid, std::process::id()),
            outra => panic!("a segunda devia ver o dono, veio {outra:?}"),
        }

        drop(primeira);

        assert!(
            matches!(travar_em(dir.path()).expect("travar"), Instancia::Dona(_)),
            "sair libera a trava"
        );
    }

    #[test]
    fn trava_de_processo_morto_e_roubada() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("instancia.lock");
        std::fs::write(&caminho, MORTO.to_string()).expect("trava órfã");

        let instancia = travar_em(dir.path()).expect("travar");

        assert!(
            matches!(instancia, Instancia::Dona(_)),
            "trava de pid morto não pode impedir o app de abrir"
        );
        assert_eq!(
            std::fs::read_to_string(&caminho).expect("ler"),
            std::process::id().to_string(),
            "o dono novo assume o arquivo"
        );
    }

    #[test]
    fn trava_vazia_recente_nao_e_roubada() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join(TRAVA);
        std::fs::write(&caminho, b"").expect("vazia");

        let instancia = travar_em(dir.path()).expect("tentar travar");

        assert!(
            matches!(instancia, Instancia::Outra(0)),
            "trava vazia recente não pode ser roubada: {instancia:?}"
        );
        assert!(caminho.exists());
    }

    #[test]
    fn drop_nao_remove_trava_de_outro_dono() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join(TRAVA);
        std::fs::write(&caminho, "1").expect("dono alheio");

        drop(Trava {
            caminho: caminho.clone(),
        });

        assert_eq!(
            std::fs::read_to_string(&caminho).expect("arquivo do outro dono"),
            "1"
        );
    }

    #[test]
    fn preparar_cria_0700_e_recusa_symlink() {
        let dir = tempfile::tempdir().expect("tempdir");
        let alvo = dir.path().join("socket-dir");

        preparar(&alvo).expect("criar diretório");
        let modo = std::fs::metadata(&alvo).expect("meta").permissions().mode() & 0o777;
        assert_eq!(modo, 0o700);

        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&alvo, &link).expect("symlink");
        assert!(preparar(&link).is_err(), "symlink não pode ser aceito");
    }

    #[test]
    fn runtime_dir_ganha_do_tmp() {
        let dir = diretorio_de(Some(Path::new("/run/user/1000")), Some(1000)).expect("dir");
        assert_eq!(dir, PathBuf::from("/run/user/1000/arapua"));

        let sem_runtime = diretorio_de(None, Some(1000)).expect("dir");
        assert_eq!(sem_runtime, PathBuf::from("/tmp/arapua-1000"));

        let relativo = diretorio_de(Some(Path::new("run/user/1000")), Some(7)).expect("dir");
        assert_eq!(relativo, PathBuf::from("/tmp/arapua-7"));

        assert_eq!(diretorio_de(None, None), None);
    }

    #[test]
    fn caminho_longo_demais_e_recusado() {
        let fundo = Path::new("/tmp").join("d".repeat(LIMITE_CAMINHO));
        assert_eq!(caminho_em(&fundo, 1), None);

        assert!(caminho_em(Path::new("/tmp/arapua-1000"), 42).is_some());
    }

    #[test]
    fn nome_de_pid_e_reconhecido() {
        assert_eq!(pid_do_nome(Path::new("/tmp/arapua/pid-42")), Some(42));
        assert_eq!(pid_do_nome(Path::new("/tmp/arapua/outra-coisa")), None);
        assert_eq!(pid_do_nome(Path::new("/tmp/arapua/pid-abc")), None);
    }

    #[test]
    fn limpeza_apaga_socket_de_processo_morto_e_preserva_o_vivo() {
        let dir = tempfile::tempdir().expect("dir");
        let morto = dir.path().join(format!("pid-{MORTO}"));
        let vivo = dir.path().join(format!("pid-{}", std::process::id()));
        std::fs::write(&morto, b"").expect("morto");
        std::fs::write(&vivo, b"").expect("vivo");

        let removidos = limpar_mortos(dir.path());

        assert_eq!(removidos, vec![morto.clone()]);
        assert!(!morto.exists());
        assert!(vivo.exists());
    }

    #[test]
    fn diretorio_inexistente_nao_quebra_a_limpeza() {
        assert!(limpar_mortos(Path::new("/tmp/arapua-nao-existe-42")).is_empty());
        assert!(vivos(Path::new("/tmp/arapua-nao-existe-42")).is_empty());
    }

    #[test]
    fn dono_e_o_socket_mais_recente() {
        // `pid-1` (init) existe em qualquer Linux normal; sem ele o teste não prova nada.
        if !processo_vivo(1) {
            return;
        }

        let dir = tempfile::tempdir().expect("dir");
        let antigo = dir.path().join("pid-1");
        std::fs::write(&antigo, b"").expect("antigo");
        std::thread::sleep(std::time::Duration::from_millis(20));
        let novo = dir.path().join(format!("pid-{}", std::process::id()));
        std::fs::write(&novo, b"").expect("novo");

        assert_eq!(vivos(dir.path()), vec![novo, antigo]);
    }

    #[test]
    fn linha_vai_e_volta_sem_o_terminador() {
        let (leitor, mut escritor) = std::io::pipe().expect("pipe");
        escritor.write_all(b"{\"ok\":true}\n").expect("escrever");
        drop(escritor);

        assert_eq!(
            ler_linha(std::io::BufReader::new(leitor), 64).expect("linha"),
            "{\"ok\":true}"
        );
    }

    #[test]
    fn linha_exatamente_no_teto_e_aceita() {
        let (leitor, mut escritor) = std::io::pipe().expect("pipe");
        escritor.write_all(&[b'a'; 32]).expect("escrever");
        escritor.write_all(b"\n").expect("quebrar");
        drop(escritor);

        assert_eq!(
            ler_linha(std::io::BufReader::new(leitor), 32)
                .expect("linha no teto")
                .len(),
            32
        );
    }

    #[test]
    fn linha_acima_do_teto_e_erro() {
        let (leitor, mut escritor) = std::io::pipe().expect("pipe");
        escritor.write_all(&[b'a'; 32]).expect("escrever");
        escritor.write_all(b"\n").expect("quebrar");
        drop(escritor);

        assert!(ler_linha(std::io::BufReader::new(leitor), 8).is_err());
    }

    #[test]
    fn processo_do_proprio_teste_esta_vivo() {
        assert!(processo_vivo(std::process::id()));
        assert!(!processo_vivo(MORTO));
    }
}
