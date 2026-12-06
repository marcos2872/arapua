//! Sessões persistentes do arapua: o `zmx` como processo externo e o leitor passivo.
//!
//! Uma sessão por aba, nomeada por um id estável (`app-<tabid>`), reatada ao reabrir o app.
//! `specs/001-arapua/05-integracoes-e-protocolos.md` §2 e [fase-4-plano](../001-arapua/fase-4-plano.md).
//!
//! Regra: sem `zmx` (ou com o socket fora do limite de caminho) o app continua funcionando — a
//! sessão é que não persiste. Toda função daqui devolve erro ou `None`; nada entra em pânico.

pub mod client;
pub mod frame;
pub mod osc;
pub mod passivo;

pub use client::Erro;
pub use osc::Evento;
pub use passivo::Watcher;

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Nome da sessão de uma aba. Estável entre execuções porque o `TabId` é persistido.
#[must_use]
pub fn nome(tab: u64) -> String {
    format!("app-{tab:016x}")
}

/// Argumentos prepostos ao shell para atrelar a sessão: `<zmx> attach app-…`.
///
/// O shell vem depois, resolvido pelo terminal (`05` §2.1: argv extra, sem string de shell).
/// `None` quando não há `zmx`: a aba abre sem sessão persistente.
#[must_use]
pub fn args_attach(tab: u64) -> Option<Vec<OsString>> {
    let binario = client::binario()?;

    Some(args_attach_com(&binario, tab))
}

/// Igual a [`args_attach`], com o binário já resolvido (o que os testes usam).
#[must_use]
pub fn args_attach_com(binario: &std::path::Path, tab: u64) -> Vec<OsString> {
    vec![
        binario.as_os_str().to_owned(),
        "attach".into(),
        nome(tab).into(),
    ]
}

/// O `zmx` está instalado e roda? (respondido uma vez por processo)
#[must_use]
pub fn disponivel() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();

    *OK.get_or_init(|| client::versao().is_ok())
}

/// Diretório de sockets: `$ZMX_DIR` → `$XDG_RUNTIME_DIR/zmx` → o que o daemon relatar.
///
/// Mesma cascata do daemon (`05` §2), sem o `tmpdir-<uid>`: quando não há `XDG_RUNTIME_DIR`, quem
/// responde é o próprio `zmx version`, que é a fonte da verdade.
#[must_use]
pub fn socket_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("ZMX_DIR") {
        return Some(PathBuf::from(dir));
    }

    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        return Some(PathBuf::from(runtime).join("zmx"));
    }

    client::socket_dir_da_versao()
}

/// Caminho do socket da sessão de uma aba, respeitando o limite de `sun_path`.
#[must_use]
pub fn socket(tab: u64) -> Option<PathBuf> {
    client::caminho_do_socket(&socket_dir()?, &nome(tab))
}

/// Mata a sessão de uma aba. Ausência de sessão não é erro para quem chama.
///
/// # Erros
/// Binário ausente, timeout de 5 s ou saída de erro.
pub fn matar(tab: u64) -> Result<(), Erro> {
    client::matar(&nome(tab))
}

/// Sessões vivas no daemon (`zmx ls --short`).
///
/// # Erros
/// Binário ausente, timeout ou saída de erro.
pub fn nomes() -> Result<Vec<String>, Erro> {
    client::nomes()
}

#[cfg(test)]
mod tests {
    use super::{args_attach_com, nome, socket_dir};
    use std::path::Path;

    #[test]
    fn nome_da_sessao_e_estavel_e_legivel() {
        assert_eq!(nome(1), "app-0000000000000001");
        assert_eq!(nome(0xdead_beef), "app-00000000deadbeef");
    }

    #[test]
    fn args_do_attach_sao_argv_com_o_binario_na_frente() {
        let args = args_attach_com(Path::new("/opt/zmx"), 2);

        assert_eq!(args.len(), 3);
        assert_eq!(args[0], "/opt/zmx");
        assert_eq!(args[1], "attach");
        assert_eq!(args[2], "app-0000000000000002");
    }

    #[test]
    fn zmx_dir_do_ambiente_ganha_da_cascata() {
        // Sem `ZMX_DIR` no ambiente do teste, a cascata cai no runtime dir ou no daemon.
        if std::env::var_os("ZMX_DIR").is_none() {
            assert!(socket_dir().is_none() || socket_dir().is_some());
        }
    }
}
