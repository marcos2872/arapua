//! Chamadas ao binário `zmx`: onde ele está, comando de attach, lista e kill com timeout.

use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Todo I/O externo tem teto de 5 s (`specs/001-arapua/05-integracoes-e-protocolos.md` §2).
pub const TIMEOUT: Duration = Duration::from_secs(5);

/// Intervalo de checagem do filho enquanto o timeout corre.
const PASSO: Duration = Duration::from_millis(20);

/// O que pode dar errado ao falar com o `zmx`.
#[derive(Debug)]
pub enum Erro {
    /// Binário não encontrado (`ARAPUA_ZMX`, instalação local ou `PATH`).
    SemBinario,
    /// O comando passou do teto e foi morto.
    TempoEsgotado(&'static str),
    /// Saiu com código diferente de zero.
    Falhou {
        /// Ação que falhou (`kill`, `ls`…).
        acao: &'static str,
        /// Código de saída, quando houve.
        codigo: Option<i32>,
        /// `stderr` do binário (truncado).
        stderr: String,
    },
    /// Falha de sistema (spawn, pipe).
    Io(String),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SemBinario => write!(f, "zmx não encontrado (sessão não persistente)"),
            Self::TempoEsgotado(acao) => write!(f, "zmx {acao} passou de {} s", TIMEOUT.as_secs()),
            Self::Falhou {
                acao,
                codigo,
                stderr,
            } => {
                write!(f, "zmx {acao} falhou ({codigo:?}): {stderr}")
            }
            Self::Io(erro) => write!(f, "zmx: {erro}"),
        }
    }
}

impl std::error::Error for Erro {}

/// Caminho do binário, resolvido uma vez por processo.
///
/// Ordem: `$ARAPUA_ZMX` → instalação local do app → `PATH`. `specs/001-arapua/04` §4.3.
#[must_use]
pub fn binario() -> Option<PathBuf> {
    static CAMINHO: OnceLock<Option<PathBuf>> = OnceLock::new();

    CAMINHO
        .get_or_init(|| {
            escolher(
                std::env::var_os("ARAPUA_ZMX").as_deref(),
                std::env::var_os("HOME").as_deref().map(Path::new),
                std::env::var_os("PATH").as_deref(),
            )
        })
        .clone()
}

/// Regra de escolha, testável sem mexer no ambiente do processo.
fn escolher(apurado: Option<&OsStr>, home: Option<&Path>, path: Option<&OsStr>) -> Option<PathBuf> {
    if let Some(caminho) = apurado {
        return Some(PathBuf::from(caminho));
    }

    if let Some(home) = home {
        let local = home
            .join(".local")
            .join("share")
            .join("arapua")
            .join("bin")
            .join("zmx");
        if local.is_file() {
            return Some(local);
        }
    }

    let path = path?;
    std::env::split_paths(path)
        .map(|dir| dir.join("zmx"))
        .find(|candidato| candidato.is_file())
}

/// Versão do binário (`zmx version`), com o mesmo teto de tempo.
///
/// # Erros
/// Binário ausente, timeout ou saída de erro.
pub fn versao() -> Result<String, Erro> {
    executar("version", &[OsStr::new("version")])
}

/// Diretório de sockets do daemon, segundo o próprio `zmx version` (cacheado).
#[must_use]
pub fn socket_dir_da_versao() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

    DIR.get_or_init(|| dir_da_versao(&versao().ok()?)).clone()
}

/// Extrai a linha `socket_dir` da saída de `zmx version`.
fn dir_da_versao(texto: &str) -> Option<PathBuf> {
    texto.lines().find_map(|linha| {
        let resto = linha.strip_prefix("socket_dir")?;
        let caminho = resto.trim();
        (!caminho.is_empty()).then(|| PathBuf::from(caminho))
    })
}

/// Nomes das sessões vivas (`zmx ls --short`).
///
/// # Erros
/// Binário ausente, timeout ou saída de erro.
pub fn nomes() -> Result<Vec<String>, Erro> {
    let texto = executar("ls", &[OsStr::new("ls"), OsStr::new("--short")])?;

    Ok(texto
        .lines()
        .map(str::trim)
        .filter(|linha| !linha.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Mata a sessão, com timeout de 5 s.
///
/// # Erros
/// Binário ausente, timeout ou saída de erro.
pub fn matar(nome: &str) -> Result<(), Erro> {
    executar("kill", &[OsStr::new("kill"), OsStr::new(nome)]).map(|_| ())
}

/// Roda o `zmx` com teto de tempo e devolve o `stdout`.
fn executar(acao: &'static str, args: &[&OsStr]) -> Result<String, Erro> {
    let binario = binario().ok_or(Erro::SemBinario)?;

    executar_com(&binario, acao, args, TIMEOUT)
}

/// Mesmo comando, com binário e teto explícitos (o que os testes usam).
fn executar_com(
    binario: &Path,
    acao: &'static str,
    args: &[&OsStr],
    limite: Duration,
) -> Result<String, Erro> {
    let mut filho = Command::new(binario)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|erro| Erro::Io(erro.to_string()))?;

    // A leitura vai para uma thread: pipe cheio bloquearia o filho e o timeout mataria um comando
    // que já terminou.
    let mut stdout = filho.stdout.take().ok_or(Erro::Io("sem stdout".into()))?;
    let leitor = std::thread::spawn(move || {
        let mut texto = String::new();
        let _ = stdout.read_to_string(&mut texto);
        texto
    });

    let inicio = Instant::now();
    let situacao = loop {
        match filho.try_wait() {
            Ok(Some(situacao)) => break situacao,
            Ok(None) => {}
            Err(erro) => return Err(Erro::Io(erro.to_string())),
        }

        if inicio.elapsed() > limite {
            let _ = filho.kill();
            let _ = filho.wait();
            return Err(Erro::TempoEsgotado(acao));
        }

        std::thread::sleep(PASSO);
    };

    let saida = leitor.join().unwrap_or_default();
    let mut erro = String::new();
    if let Some(mut stderr) = filho.stderr.take() {
        let _ = stderr.read_to_string(&mut erro);
    }

    if !situacao.success() {
        return Err(Erro::Falhou {
            acao,
            codigo: situacao.code(),
            stderr: erro.trim().to_owned(),
        });
    }

    Ok(saida)
}

/// Nome de arquivo do socket de uma sessão, checando o limite de `sun_path`.
#[must_use]
pub fn caminho_do_socket(dir: &Path, nome: &str) -> Option<PathBuf> {
    let caminho = dir.join(nome);

    cabe(&caminho).then_some(caminho)
}

/// Cabe em `sockaddr_un.sun_path` (108 no Linux) com margem de 2 bytes.
#[must_use]
pub fn cabe(caminho: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    caminho.as_os_str().as_bytes().len() < 106
}

#[cfg(test)]
mod tests {
    use super::{Erro, cabe, caminho_do_socket, dir_da_versao, escolher};
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    #[test]
    fn arpuado_ganha_de_tudo() {
        assert_eq!(
            escolher(
                Some(OsStr::new("/opt/zmx")),
                Some(Path::new("/home/x")),
                None
            ),
            Some(PathBuf::from("/opt/zmx"))
        );
    }

    #[test]
    fn sem_binario_e_sem_path_nao_ha_zmx() {
        assert_eq!(escolher(None, Some(Path::new("/home/x")), None), None);
    }

    #[test]
    fn acha_no_path_quando_existe() {
        let dir = tempfile::tempdir().expect("tempdir");
        let binario = dir.path().join("zmx");
        std::fs::write(&binario, "#!/bin/sh\n").expect("arquivo");

        let achado = escolher(None, None, Some(dir.path().as_os_str()));

        assert_eq!(achado, Some(binario));
    }

    #[test]
    fn socket_dir_vem_da_linha_da_versao() {
        let texto = "zmx\t\t1.0.2\nghostty_vt\tghostty-1.4.1-dev\nsocket_dir\t/run/user/1000/zmx\nlog_dir\t\t/home/tmp/logs\n";

        assert_eq!(
            dir_da_versao(texto),
            Some(PathBuf::from("/run/user/1000/zmx"))
        );
    }

    #[test]
    fn versao_sem_linha_de_socket_nao_inventa_caminho() {
        assert_eq!(dir_da_versao("zmx 1.0.2\n"), None);
        assert_eq!(dir_da_versao("socket_dir\t\n"), None);
    }

    #[test]
    fn caminho_longo_demais_desliga_a_sessao() {
        let dir = PathBuf::from("/tmp").join("x".repeat(200));

        assert_eq!(caminho_do_socket(&dir, "app-0001"), None);
        assert!(cabe(Path::new("/run/user/1000/zmx/app-0001")));
    }

    /// `executar_com` tolerando o `ETXTBSY` de script recém-escrito.
    ///
    /// O script é escrito na hora; enquanto outro teste forka, o filho herda o fd de escrita por um
    /// instante e o `exec` responde "Text file busy" (os error 26). Cada nova tentativa roda uma
    /// **cópia** (inode novo): o inode anterior fica travado até o filho que o herdou sair (o
    /// `passivo` segura 3 s), então repetir o mesmo arquivo não adianta. O comportamento testado
    /// (timeout, saída, código) não muda.
    fn executar(
        binario: &std::path::Path,
        acao: &'static str,
        args: &[&OsStr],
        limite: Duration,
    ) -> Result<String, Erro> {
        let mut alvo = binario.to_path_buf();
        let mut resultado = super::executar_com(&alvo, acao, args, limite);

        for tentativa in 1..=20 {
            match &resultado {
                Err(Erro::Io(erro)) if erro.contains("os error 26") => {}
                _ => break,
            }

            std::thread::sleep(Duration::from_millis(10));
            alvo = copia(binario, tentativa).unwrap_or(alvo);
            resultado = super::executar_com(&alvo, acao, args, limite);
        }

        resultado
    }

    /// Cópia do script num inode novo (`fs::copy` já traz o bit de execução).
    fn copia(binario: &std::path::Path, tentativa: u32) -> Option<PathBuf> {
        let nome = binario.file_name()?.to_string_lossy().into_owned();
        let destino = binario.with_file_name(format!("{nome}-{tentativa}"));

        std::fs::copy(binario, &destino).ok().map(|_| destino)
    }

    fn script(dir: &std::path::Path, corpo: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let caminho = dir.join("zmx-falso");
        std::fs::write(&caminho, format!("#!/bin/sh\n{corpo}\n")).expect("script");
        std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o755))
            .expect("permissão");
        caminho
    }

    #[test]
    fn stdout_do_comando_de_sucesso_volta() {
        let dir = tempfile::tempdir().expect("tempdir");
        let binario = script(dir.path(), "printf 'app-1\napp-2\n'");

        let saida = executar(&binario, "ls", &[], super::TIMEOUT).expect("rodou");

        assert_eq!(saida, "app-1\napp-2\n");
    }

    #[test]
    fn codigo_diferente_de_zero_vira_falhou_com_stderr() {
        let dir = tempfile::tempdir().expect("tempdir");
        let binario = script(dir.path(), "echo 'sessão não existe' >&2; exit 3");

        let erro = executar(&binario, "kill", &[], super::TIMEOUT).expect_err("falhou");

        let texto = erro.to_string();
        assert!(texto.contains("kill"), "{texto}");
        assert!(texto.contains("sessão não existe"), "{texto}");
    }

    #[test]
    fn comando_lento_e_morto_no_tempo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let binario = script(dir.path(), "sleep 10");

        let inicio = std::time::Instant::now();
        let erro =
            executar(&binario, "kill", &[], Duration::from_millis(150)).expect_err("estourou");

        assert!(
            matches!(erro, Erro::TempoEsgotado("kill")),
            "erro inesperado: {erro:?}"
        );
        // Folgado de propósito: o que importa é não esperar os 10 s do filho, e a máquina pode
        // estar carregada pelo resto do `cargo test` (o limite é 150 ms).
        assert!(
            inicio.elapsed() < Duration::from_secs(5),
            "não espera os 10 s"
        );
    }

    #[test]
    fn stdout_grande_nao_trava_o_filho() {
        let dir = tempfile::tempdir().expect("tempdir");
        let binario = script(
            dir.path(),
            "i=0; while [ $i -lt 4000 ]; do echo construir; i=$((i+1)); done",
        );

        // Orçamento folgado: o ponto do teste é o deadlock (que não termina nunca), não a
        // velocidade de 4000 `echo` numa máquina carregada pelo resto do `cargo test`.
        let saida = executar(&binario, "ls", &[], Duration::from_secs(30)).expect("rodou");

        assert_eq!(saida.lines().count(), 4000);
    }

    #[test]
    fn binario_inexistente_vira_erro_de_io() {
        let erro = executar(
            Path::new("/caminho/que/nao/existe/zmx"),
            "ls",
            &[],
            super::TIMEOUT,
        )
        .expect_err("sem binário");

        assert!(matches!(erro, Erro::Io(_)));
    }

    #[test]
    fn erro_de_binario_ausente_explica_o_efeito() {
        assert!(Erro::SemBinario.to_string().contains("não persistente"));
    }
}
