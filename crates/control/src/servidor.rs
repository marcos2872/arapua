//! Servidor do socket de controle: aceita conexões e entrega os pedidos ao laço da UI.
//!
//! Cada conexão é uma linha de pedido e uma de resposta. A thread da conexão entrega o `Pendente`
//! (com o canal de resposta) para quem roda o laço da interface e espera; quem responde é o `Root`,
//! de dentro do laço de quadro (`specs/001-arapua/fase-5-plano.md` §7).

use std::io::BufReader;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::Erro;
use crate::proto::{Pedido, Resposta, codificar_resposta, decodificar_pedido};
use crate::socket::{self, TETO_LINHA};

/// Orçamento de resposta: os 180 s do CLI mais os 5 s de folga (`03` §10.1).
pub const TEMPO_RESPOSTA: Duration = Duration::from_secs(185);

/// Quanto uma conexão pode ficar parada antes de mandar o pedido.
const TEMPO_LEITURA: Duration = Duration::from_secs(5);

/// Passo do laço de `accept` (o listener é não bloqueante para o `Drop` poder parar a thread).
const PASSO_ACCEPT: Duration = Duration::from_millis(20);

/// Pedidos que podem esperar na fila entre o socket e a UI.
const FILA: usize = 64;

/// Servidor do socket de controle de uma instância do app.
pub struct Servidor {
    caminho: PathBuf,
    pedidos: Receiver<Pendente>,
    parar: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for Servidor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Servidor")
            .field("caminho", &self.caminho)
            .finish()
    }
}

impl Servidor {
    /// Sobe o servidor no diretório padrão, com o pid do processo.
    ///
    /// # Erros
    /// Sem diretório para o socket, caminho acima de `sun_path` ou falha ao criar o socket.
    pub fn iniciar() -> Result<Self, Erro> {
        let dir = socket::diretorio().ok_or_else(|| {
            Erro::Io("sem diretório para o socket (XDG_RUNTIME_DIR e uid ausentes)".to_owned())
        })?;

        Self::iniciar_em(&dir, std::process::id())
    }

    /// Igual a [`Servidor::iniciar`], com diretório e pid já resolvidos (o que os testes usam).
    pub fn iniciar_em(dir: &Path, pid: u32) -> Result<Self, Erro> {
        let caminho = socket::caminho_em(dir, pid).ok_or(Erro::CaminhoLongo)?;

        socket::preparar(dir)?;
        socket::limpar_mortos(dir);
        // Sobra de um pid reciclado: o bind falharia com o arquivo no caminho.
        let _ = std::fs::remove_file(&caminho);

        let listener = UnixListener::bind(&caminho)?;
        listener.set_nonblocking(true)?;

        let (envio, pedidos) = sync_channel(FILA);
        let parar = Arc::new(AtomicBool::new(false));
        let sinal = Arc::clone(&parar);

        let thread = thread::spawn(move || {
            while !sinal.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((conexao, _)) => {
                        let envio = envio.clone();
                        thread::spawn(move || atender(conexao, &envio));
                    }
                    // Sem conexão agora, ou sem descritor: dorme em vez de girar em falso.
                    Err(_) => thread::sleep(PASSO_ACCEPT),
                }
            }
        });

        Ok(Self {
            caminho,
            pedidos,
            parar,
            thread: Some(thread),
        })
    }

    /// Caminho do socket (é o que vai em `ARAPUA_SOCKET_PATH`).
    #[must_use]
    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    /// Pedido que chegou, se houver. Chamado pelo laço de quadro.
    #[must_use]
    pub fn receber(&self) -> Option<Pendente> {
        self.pedidos.try_recv().ok()
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let _ = std::fs::remove_file(&self.caminho);
    }
}

/// Um pedido à espera da resposta da UI.
pub struct Pendente {
    /// O que foi pedido.
    pub pedido: Pedido,
    responder: SyncSender<Resposta>,
}

impl std::fmt::Debug for Pendente {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pendente")
            .field("pedido", &self.pedido)
            .finish()
    }
}

impl Pendente {
    /// Devolve a resposta a quem está conectado (a conexão pode já ter ido embora).
    pub fn responder(self, resposta: Resposta) {
        let _ = self.responder.send(resposta);
    }

    /// Responde com o resultado da função aplicada ao pedido.
    ///
    /// Existe para o app não mover o pedido para fora antes de responder (o `Pendente` é o dono
    /// do canal de resposta).
    pub fn responder_com(self, aplicar: impl FnOnce(Pedido) -> Resposta) {
        let resposta = aplicar(self.pedido);
        let _ = self.responder.send(resposta);
    }
}

/// Atende uma conexão: uma linha de pedido, uma de resposta.
fn atender(conexao: UnixStream, envio: &SyncSender<Pendente>) {
    let mut conexao = conexao;
    let _ = conexao.set_read_timeout(Some(TEMPO_LEITURA));

    let resposta = match ler_pedido(&conexao) {
        Ok(pedido) => {
            let (responder, resposta) = sync_channel(1);
            if envio.send(Pendente { pedido, responder }).is_err() {
                Resposta::Erro("o arapua está encerrando".to_owned())
            } else {
                resposta
                    .recv_timeout(TEMPO_RESPOSTA)
                    .unwrap_or_else(|_| Resposta::Erro("o arapua não respondeu a tempo".to_owned()))
            }
        }
        Err(erro) => Resposta::Erro(erro.to_string()),
    };

    let _ = socket::escrever_linha(&mut conexao, &codificar_resposta(&resposta));
}

fn ler_pedido(conexao: &UnixStream) -> Result<Pedido, Erro> {
    let leitor = conexao.try_clone().map_err(Erro::from)?;
    let linha = socket::ler_linha(BufReader::new(leitor), TETO_LINHA)?;

    decodificar_pedido(&linha)
}

#[cfg(test)]
mod tests {
    use super::Servidor;
    use crate::proto::{Acao, Origem, Pedido, Resposta};
    use crate::socket;
    use std::io::BufReader;
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;
    use std::thread;
    use std::time::{Duration, Instant};

    fn esperar_pedido(servidor: &Servidor) -> crate::Pendente {
        let limite = Instant::now() + Duration::from_secs(5);
        while Instant::now() < limite {
            if let Some(pendente) = servidor.receber() {
                return pendente;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("nenhum pedido chegou em 5 s");
    }

    #[test]
    fn pedido_vai_e_volta_pela_conexao() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();

        let cliente = thread::spawn(move || {
            let mut conexao = socket::conectar(&caminho).expect("conectar");
            socket::escrever_linha(&mut conexao, r#"{"deeplink":"arapua://open"}"#)
                .expect("enviar");
            socket::ler_linha(BufReader::new(conexao), socket::TETO_LINHA).expect("resposta")
        });

        let pendente = esperar_pedido(&servidor);
        assert_eq!(
            pendente.pedido,
            Pedido::Acao {
                acao: Acao::AbrirJanela { worktree: None },
                origem: Origem::Cli
            }
        );
        pendente.responder(Resposta::Ok { id: Some(7) });

        assert_eq!(cliente.join().expect("cliente"), r#"{"ok":true,"id":7}"#);
    }

    #[test]
    fn pedido_invalido_responde_erro_sem_chegar_na_ui() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();

        let resposta = thread::spawn(move || {
            let mut conexao = socket::conectar(&caminho).expect("conectar");
            socket::escrever_linha(&mut conexao, "nada a ver").expect("enviar");
            socket::ler_linha(BufReader::new(conexao), socket::TETO_LINHA).expect("resposta")
        })
        .join()
        .expect("cliente");

        assert!(resposta.contains(r#""ok":false"#), "resposta: {resposta}");
        assert!(resposta.contains("protocolo"), "resposta: {resposta}");
        assert!(servidor.receber().is_none());
    }

    #[test]
    fn querys_chegam_como_consulta() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();

        let cliente = thread::spawn(move || {
            let mut conexao = socket::conectar(&caminho).expect("conectar");
            socket::escrever_linha(
                &mut conexao,
                r#"{"query":"tabs","params":{"worktree":"%2Ftmp%2Fx"}}"#,
            )
            .expect("enviar");
            socket::ler_linha(BufReader::new(conexao), socket::TETO_LINHA).expect("resposta")
        });

        let pendente = esperar_pedido(&servidor);
        assert_eq!(
            pendente.pedido,
            Pedido::Consulta(crate::Consulta::Tabs {
                worktree: Some(PathBuf::from("/tmp/x"))
            })
        );
        pendente.responder(Resposta::Ok { id: None });
        cliente.join().expect("cliente");
    }

    #[test]
    fn fechar_o_servidor_apaga_o_socket() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();
        assert!(caminho.exists());

        drop(servidor);

        assert!(!caminho.exists());
        assert!(UnixStream::connect(&caminho).is_err());
    }

    #[test]
    fn caminho_longo_demais_recusa_subir() {
        let dir = tempfile::tempdir().expect("dir");
        let fundo = dir.path().join("d".repeat(socket::LIMITE_CAMINHO));

        assert_eq!(
            Servidor::iniciar_em(&fundo, 1)
                .expect_err("erro")
                .to_string(),
            crate::Erro::CaminhoLongo.to_string()
        );
    }
}
