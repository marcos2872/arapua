//! Shell rodando numa PTY do sistema.

use std::{
    io::{Read, Write},
    sync::mpsc::{Receiver, channel},
    thread,
};

use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};

use crate::anyhow_like::Result;

/// Shell numa PTY, com a leitura acontecendo numa thread própria.
pub struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    rx: Receiver<Vec<u8>>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

impl Session {
    /// Sobe o shell padrão do usuário (`$SHELL`, senão `/bin/sh`) no diretório dado.
    pub fn spawn(cols: u16, rows: u16, cwd: Option<&std::path::Path>) -> Result<Self> {
        Self::spawn_with(cols, rows, cwd, &[], &[], None)
    }

    /// Sobe um comando prefixado ao shell (usado para `zmx attach … <shell>`), com variáveis de
    /// ambiente extras (`ARAPUA_*` de cada sessão, `04` §4.1).
    ///
    /// O prefixo é argv, não string de shell: o shell do usuário continua sendo o shell real
    /// (`specs/001-arapua/05-integracoes-e-protocolos.md` §2.1).
    pub fn spawn_with(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        prefixo: &[std::ffi::OsString],
        envs: &[(&str, &str)],
        comando: Option<&str>,
    ) -> Result<Self> {
        // Comando de retomada: roda antes do shell e deixa o shell no lugar dele quando o
        // agente sai (`03` §5.2). Vai como argv do `sh -c`, nunca interpolado numa string.
        let corpo = comando.map(|comando| format!("{comando}; exec {} -l", shell()));

        let mut command = match prefixo.split_first() {
            Some((programa, args)) => {
                let mut command = CommandBuilder::new(programa);
                for arg in args {
                    command.arg(arg);
                }
                command
            }
            None => CommandBuilder::new(shell()),
        };

        match &corpo {
            Some(corpo) if !prefixo.is_empty() => {
                command.arg("/bin/sh");
                command.arg("-lc");
                command.arg(corpo);
            }
            Some(corpo) => {
                // Sem sessão (`zmx`) não há prefixo: o comando é o próprio processo da PTY.
                command = CommandBuilder::new("/bin/sh");
                command.arg("-lc");
                command.arg(corpo);
            }
            None if !prefixo.is_empty() => {
                command.arg(shell());
            }
            None => {}
        }

        Self::spawn_programa(cols, rows, cwd, command, envs)
    }

    /// Sobe um comando de shell (`$SHELL -c <comando>`) numa PTY, com as variáveis extras.
    ///
    /// É o que roda um script de repositório (`03` §4.2): o script vê o mesmo shell do usuário,
    /// herda o tty e recebe as respostas de query do terminal. A sessão termina quando o comando
    /// termina — não fica um prompt esperando.
    pub fn spawn_comando(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        comando: &str,
        envs: &[(&str, &str)],
    ) -> Result<Self> {
        let mut command = CommandBuilder::new(shell());
        command.arg("-c");
        command.arg(comando);

        Self::spawn_programa(cols, rows, cwd, command, envs)
    }

    /// Código de saída do processo, quando ele já terminou.
    pub fn encerrada(&mut self) -> Option<i32> {
        match self.child.try_wait() {
            Ok(Some(status)) => Some(status.exit_code() as i32),
            _ => None,
        }
    }

    /// Corpo comum: abre a PTY, liga a leitura numa thread e devolve a sessão.
    fn spawn_programa(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        mut command: CommandBuilder,
        envs: &[(&str, &str)],
    ) -> Result<Self> {
        let size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = native_pty_system().openpty(size)?;

        command.env("TERM", "xterm-256color");
        // Sem COLORTERM, TUIs como pi desligam cor/estilo e emoji (caem em texto puro).
        command.env("COLORTERM", "truecolor");
        for (chave, valor) in envs {
            command.env(chave, valor);
        }
        if let Some(cwd) = cwd {
            command.cwd(cwd);
        }

        let child = pair.slave.spawn_command(command)?;
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;

        // A leitura bloqueia; a thread termina quando a PTY fecha (EOF ou erro).
        let (tx, rx) = channel();
        thread::spawn(move || {
            let mut buffer = [0_u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if tx.send(buffer[..read].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        Ok(Self {
            master: pair.master,
            writer,
            child,
            rx,
        })
    }

    /// Escreve no shell.
    pub fn write(&mut self, bytes: &[u8]) {
        self.writer.write_all(bytes).ok();
        self.writer.flush().ok();
    }

    /// Avisa a PTY e o shell do novo tamanho (células e pixels da célula).
    pub fn resize(&self, cols: u16, rows: u16, cell_width_px: u32, cell_height_px: u32) {
        self.master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: cell_width_px.saturating_mul(u32::from(cols)) as u16,
                pixel_height: cell_height_px.saturating_mul(u32::from(rows)) as u16,
            })
            .ok();
    }

    /// Bytes que o shell escreveu desde a última chamada.
    pub fn try_recv(&self) -> Option<Vec<u8>> {
        self.rx.try_recv().ok()
    }

    /// Mata o shell.
    pub fn kill(&mut self) {
        self.child.kill().ok();
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Shell do usuário, com fallback para `/bin/sh`.
fn shell() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn read_until(session: &Session, needle: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut collected = Vec::new();

        while Instant::now() < deadline {
            if let Some(bytes) = session.try_recv() {
                collected.extend(bytes);
                let text = String::from_utf8_lossy(&collected);
                if text.contains(needle) {
                    return text.into_owned();
                }
            } else {
                thread::sleep(Duration::from_millis(10));
            }
        }

        String::from_utf8_lossy(&collected).into_owned()
    }

    #[test]
    fn shell_roda_e_responde_ao_comando() {
        let mut session = Session::spawn(80, 24, None).expect("abrir PTY");

        session.write(b"echo arapua-ok\n");

        let output = read_until(&session, "arapua-ok");
        assert!(output.contains("arapua-ok"), "saída: {output:?}");
    }

    #[test]
    fn prefixo_de_argv_embrulha_o_shell_sem_string_de_shell() {
        // `env ARAPUA_TESTE=1 <shell>`: o embrulho é argv, o shell do usuário continua sendo o
        // último argumento (é o que o `zmx attach` usa).
        let prefixo = [
            std::ffi::OsString::from("/usr/bin/env"),
            std::ffi::OsString::from("ARAPUA_TESTE=1"),
        ];
        let mut session =
            Session::spawn_with(80, 24, None, &prefixo, &[], None).expect("abrir PTY");

        session.write(b"echo embrulho=$ARAPUA_TESTE\n");

        let output = read_until(&session, "embrulho=1");
        assert!(output.contains("embrulho=1"), "saída: {output:?}");
    }

    #[test]
    fn comando_de_retomada_roda_antes_do_shell() {
        // O comando de retomada (`03` §5.2) roda e deixa o shell no lugar dele: quem usa a aba
        // depois do agente não fica sem terminal.
        let mut session =
            Session::spawn_with(80, 24, None, &[], &[], Some("echo retomei")).expect("abrir PTY");

        let saida = read_until(&session, "retomei");
        assert!(saida.contains("retomei"), "o comando não rodou: {saida:?}");

        session.write(b"echo depois\n");

        let output = read_until(&session, "depois");
        assert!(
            output.contains("depois"),
            "o shell não ficou no lugar: {output:?}"
        );
    }

    #[test]
    fn variaveis_de_ambiente_chegam_na_sessao() {
        let mut session = Session::spawn_with(80, 24, None, &[], &[("ARAPUA_TAB_ID", "7")], None)
            .expect("abrir PTY");

        session.write(b"echo aba=$ARAPUA_TAB_ID\n");

        let output = read_until(&session, "aba=7");
        assert!(output.contains("aba=7"), "saída: {output:?}");
    }

    #[test]
    fn resize_nao_quebra_a_sessao() {
        let mut session = Session::spawn(80, 24, None).expect("abrir PTY");
        session.resize(120, 40, 8, 18);
        session.write(b"echo depois-do-resize\n");

        let output = read_until(&session, "depois-do-resize");
        assert!(output.contains("depois-do-resize"));
    }
}
