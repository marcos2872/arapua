//! Leitor passivo: lê a sessão dormente sem renderizador, só para título, sino e cwd.
//!
//! O `Watcher` é um cliente do socket da sessão que envia `Tail` e recebe apenas tráfego vivo
//! (sem replay de tela). `specs/001-arapua/05-integracoes-e-protocolos.md` §2.3.

use crate::frame::{Decodificador, Tag, cabecalho};
use crate::osc::{Evento, Scanner};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

/// Primeira espera antes de reconectar.
const ESPERA_INICIAL: Duration = Duration::from_millis(100);

/// Teto do backoff exponencial.
const ESPERA_MAXIMA: Duration = Duration::from_secs(5);

/// Falhas seguidas antes de desistir (socket que sumiu não pode girar para sempre).
const MAX_FALHAS: u32 = 8;

/// Intervalo de leitura: curto o bastante para o `Drop` não esperar, longo o bastante para não
/// girar em falso.
const INTERVALO_LEITURA: Duration = Duration::from_millis(250);

/// Leitor de uma sessão dormente. Ao cair, a thread termina.
#[derive(Debug)]
pub struct Watcher {
    parar: Arc<AtomicBool>,
    eventos: Receiver<Evento>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    /// Abre o watcher de uma aba, quando o socket existe. Nada acontece sem `zmx`.
    #[must_use]
    pub fn abrir(tab: u64) -> Option<Self> {
        let caminho = crate::socket(tab)?;

        Some(Self::abrir_em(caminho))
    }

    /// Abre o watcher para um socket já resolvido.
    #[must_use]
    pub fn abrir_em(socket: PathBuf) -> Self {
        let (eventos_tx, eventos) = channel();
        let parar = Arc::new(AtomicBool::new(false));
        let sinal = Arc::clone(&parar);
        let thread = std::thread::spawn(move || acompanhar(&socket, &sinal, &eventos_tx));

        Self {
            parar,
            eventos,
            thread: Some(thread),
        }
    }

    /// Eventos extraídos do stream (título, sino, cwd…).
    #[must_use]
    pub fn eventos(&self) -> &Receiver<Evento> {
        &self.eventos
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        // Fechar a aba exige parar o leitor antes de qualquer kill (`05` §2.3, item 8).
        self.parar.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Repete a conexão até a sessão morrer ou o app mandar parar.
fn acompanhar(socket: &Path, parar: &AtomicBool, eventos: &Sender<Evento>) {
    let mut espera = ESPERA_INICIAL;
    let mut falhas = 0;

    while !parar.load(Ordering::Relaxed) {
        match conectar(socket, parar, eventos) {
            Ok(()) => {
                falhas = 0;
                espera = ESPERA_INICIAL;
            }
            Err(()) => {
                falhas += 1;
                if falhas > MAX_FALHAS {
                    return;
                }
            }
        }

        // Espera em fatias curtas para que o `Drop` não fique preso no sleep.
        let mut restante = espera;
        while !restante.is_zero() && !parar.load(Ordering::Relaxed) {
            let fatia = restante.min(INTERVALO_LEITURA);
            std::thread::sleep(fatia);
            restante -= fatia;
        }

        espera = (espera * 2).min(ESPERA_MAXIMA);
    }
}

/// Uma conexão: manda `Tail` e devolve eventos até o socket fechar.
fn conectar(socket: &Path, parar: &AtomicBool, eventos: &Sender<Evento>) -> Result<(), ()> {
    let mut fluxo = UnixStream::connect(socket).map_err(|_| ())?;
    fluxo
        .set_read_timeout(Some(INTERVALO_LEITURA))
        .map_err(|_| ())?;
    fluxo.write_all(&cabecalho(Tag::TAIL)).map_err(|_| ())?;

    let mut decodificador = Decodificador::new();
    let mut scanner = Scanner::new();
    let mut buffer = [0_u8; 8192];

    loop {
        if parar.load(Ordering::Relaxed) {
            return Ok(());
        }

        match fluxo.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(lidos) => {
                decodificador.alimentar(&buffer[..lidos]);

                loop {
                    match decodificador.proximo() {
                        Ok(Some(frame)) => {
                            if frame.tag != Tag::Output {
                                continue;
                            }
                            for evento in scanner.alimentar(&frame.payload) {
                                if eventos.send(evento).is_err() {
                                    return Ok(());
                                }
                            }
                        }
                        Ok(None) => break,
                        // Versão de protocolo diferente: não interpretar.
                        Err(_) => return Err(()),
                    }
                }
            }
            Err(erro)
                if erro.kind() == std::io::ErrorKind::WouldBlock
                    || erro.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Watcher;
    use crate::frame::{Tag, cabecalho};
    use crate::osc::Evento;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    fn frame(payload: &[u8]) -> Vec<u8> {
        let mut bytes = cabecalho(1).to_vec();
        bytes[4..8].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    fn esperar(eventos: &Receiver<Evento>) -> Option<Evento> {
        eventos.recv_timeout(Duration::from_secs(3)).ok()
    }

    #[test]
    fn le_titulo_de_sessao_dormente() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("app-1");
        let servidor = UnixListener::bind(&caminho).expect("bind");

        std::thread::spawn(move || {
            let Ok((mut fluxo, _)) = servidor.accept() else {
                return;
            };
            let mut pedido = [0_u8; 8];
            if fluxo.read_exact(&mut pedido).is_err() {
                return;
            }
            assert_eq!(pedido, cabecalho(Tag::TAIL), "o cliente pede Tail");
            let _ = fluxo.write_all(&frame(b"\x1b]2;do watcher\x07"));
            std::thread::sleep(Duration::from_millis(400));
        });

        let watcher = Watcher::abrir_em(caminho);

        assert_eq!(
            esperar(watcher.eventos()),
            Some(Evento::Titulo("do watcher".into()))
        );
    }

    #[test]
    fn frames_de_outras_tags_nao_viram_evento() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("app-2");
        let servidor = UnixListener::bind(&caminho).expect("bind");

        std::thread::spawn(move || {
            let Ok((mut fluxo, _)) = servidor.accept() else {
                return;
            };
            let mut pedido = [0_u8; 8];
            if fluxo.read_exact(&mut pedido).is_err() {
                return;
            }
            let _ = fluxo.write_all(&frame(b"\x1b]2;replay\x07"));
            let mut lixo = cabecalho(7).to_vec();
            lixo[4..8].copy_from_slice(&(b"\x1b]9;ignorar\x07".len() as u32).to_le_bytes());
            lixo.extend_from_slice(b"\x1b]9;ignorar\x07");
            let _ = fluxo.write_all(&lixo);
            let _ = fluxo.write_all(&frame(b"\x07"));
            std::thread::sleep(Duration::from_millis(400));
        });

        let watcher = Watcher::abrir_em(caminho);

        assert_eq!(
            esperar(watcher.eventos()),
            Some(Evento::Titulo("replay".into()))
        );
        assert_eq!(esperar(watcher.eventos()), Some(Evento::Sino));
    }

    #[test]
    fn socket_que_nao_existe_nao_derruba_o_app() {
        let dir = tempfile::tempdir().expect("tempdir");

        let watcher = Watcher::abrir_em(dir.path().join("nada"));

        assert_eq!(esperar(watcher.eventos()), None, "sem evento, sem pânico");
    }
}
