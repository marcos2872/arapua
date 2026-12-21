//! Shell rodando numa PTY do sistema.

use std::{
    io::{Read, Write},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread,
};

use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};

use crate::anyhow_like::Result;

/// Blocos de 8 KiB que a fila da PTY aceita antes de a leitura pausar (~512 KiB).
const FILA: usize = 64;

/// Shell numa PTY, com a leitura acontecendo numa thread própria.
pub struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    rx: Receiver<Vec<u8>>,
    /// Nome do tty da PTY (`/dev/pts/N`), para achar o processo em primeiro plano no `/proc`.
    tty: Option<std::path::PathBuf>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

impl Session {
    /// Sobe o shell padrão do usuário (`$SHELL`, senão `/bin/sh`) no diretório dado.
    pub fn spawn(cols: u16, rows: u16, cwd: Option<&std::path::Path>) -> Result<Self> {
        Self::spawn_with(cols, rows, cwd, &[], &[], &[])
    }

    /// Sobe um comando prefixado ao shell (usado para `zmx attach … <shell>`), com variáveis de
    /// ambiente extras (`ARAPUA_*` de cada sessão, `04` §4.1).
    ///
    /// Tudo é argv, não string de shell: o prefixo (`zmx attach …`) e o `comando` (o agente da
    /// retomada, `03` §5.2) nunca passam por um shell no meio
    /// (`specs/001-arapua/05-integracoes-e-protocolos.md` §2.1).
    pub fn spawn_with(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        prefixo: &[std::ffi::OsString],
        envs: &[(&str, &str)],
        comando: &[std::ffi::OsString],
    ) -> Result<Self> {
        let mut argv: Vec<std::ffi::OsString> = prefixo.to_vec();

        // Sem comando, quem fecha o argv é o shell do usuário (o prompt de sempre). Com comando,
        // ele é o processo da PTY: o agente roda direto, sem `sh -c` interpretando nada.
        if comando.is_empty() {
            argv.push(shell().into());
        } else {
            argv.extend(comando.iter().cloned());
        }

        // `argv` nunca é vazio (o shell entra acima); o `if let` só evita o `unwrap`.
        let Some((programa, args)) = argv.split_first() else {
            return Err("sessão sem programa".to_owned().into());
        };
        let mut command = CommandBuilder::new(programa);
        for arg in args {
            command.arg(arg);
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

        let tty = pair.master.tty_name();
        let child = pair.slave.spawn_command(command)?;
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;

        // A leitura bloqueia; a thread termina quando a PTY fecha (EOF ou erro).
        //
        // Fila limitada é o *backpressure*: cheia, o `send` bloqueia, a thread para de ler, o
        // buffer da PTY enche e o programa espera — como num terminal de verdade. Sem teto, um
        // `yes` despeja mais rápido do que o `pump` consome e a memória do app cresce sem limite.
        let (tx, rx): (SyncSender<Vec<u8>>, Receiver<Vec<u8>>) = sync_channel(FILA);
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
            tty,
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

    /// Nome do tty desta sessão (`/dev/pts/N`), quando a PTY informou.
    pub fn tty_name(&self) -> Option<&std::path::Path> {
        self.tty.as_deref()
    }

    /// Nome do processo em primeiro plano da PTY (lido do `/proc`, sem `unsafe`).
    ///
    /// É só o palpite do fallback de presença: com `zmx`, o processo em primeiro plano é o
    /// `zmx attach`; quem lê título/tela continua sendo a fonte útil.
    pub fn foreground_process(&self) -> Option<String> {
        self.tty.as_deref().and_then(processo_em_primeiro_plano)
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

/// Nome do processo em primeiro plano que usa o tty dado (lido do `/proc`, sem `unsafe`).
///
/// Fica livre para rodar fora da thread de UI: ler `/proc` inteiro a cada segundo no laço de
/// desenho congelaria quadros em máquinas com muitos processos.
pub fn processo_em_primeiro_plano(tty: &std::path::Path) -> Option<String> {
    let tty = tty.to_string_lossy();
    let mut candidatos: Vec<(u32, i32, String)> = Vec::new();

    for entrada in std::fs::read_dir("/proc").ok()?.flatten() {
        let Ok(pid) = entrada.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(tty_do_processo) = std::fs::read_link(entrada.path().join("fd/0")) else {
            continue;
        };
        if tty_do_processo.to_string_lossy() != tty {
            continue;
        }
        let Ok(stat) = std::fs::read_to_string(entrada.path().join("stat")) else {
            continue;
        };
        let Some((comm, pgrp, tpgid)) = parse_stat(&stat) else {
            continue;
        };
        if i32::try_from(pid).ok() == Some(tpgid) || pgrp == tpgid {
            candidatos.push((pid, tpgid, comm));
        }
    }

    candidatos
        .into_iter()
        .min_by_key(|(pid, _, _)| *pid)
        .map(|(_, _, comm)| comm)
}

/// `(comm, pgrp, tpgid)` de `/proc/<pid>/stat` (o campo `comm` pode conter espaços e parênteses).
fn parse_stat(stat: &str) -> Option<(String, i32, i32)> {
    let abre = stat.find('(')?;
    let fecha = stat.rfind(')')?;
    let comm = stat[abre + 1..fecha].to_owned();
    let campos: Vec<&str> = stat[fecha + 1..].split_whitespace().collect();
    let pgrp = campos.get(2)?.parse().ok()?;
    let tpgid = campos.get(5)?.parse().ok()?;
    Some((comm, pgrp, tpgid))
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
        let mut session = Session::spawn_with(80, 24, None, &prefixo, &[], &[]).expect("abrir PTY");

        session.write(b"echo embrulho=$ARAPUA_TESTE\n");

        let output = read_until(&session, "embrulho=1");
        assert!(output.contains("embrulho=1"), "saída: {output:?}");
    }

    #[test]
    fn comando_de_retomada_e_o_processo_da_pty_sem_shell() {
        // A retomada (`03` §5.2) é argv: ela roda direto, sem `sh -c` no meio. Sem shell, a PTY
        // encerra quando o agente sai — é o que a aba mostra depois (`encerrada`).
        let comando = [
            std::ffi::OsString::from("/usr/bin/env"),
            std::ffi::OsString::from("ARAPUA_TESTE=retomei"),
        ];
        let mut session = Session::spawn_with(80, 24, None, &[], &[], &comando).expect("abrir PTY");

        let saida = read_until(&session, "ARAPUA_TESTE=retomei");
        assert!(
            saida.contains("ARAPUA_TESTE=retomei"),
            "o comando não rodou: {saida:?}"
        );

        // Nada de shell depois: quem terminou foi o processo da PTY.
        let encerrada = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            session.encerrada().is_some()
        });
        assert!(encerrada, "a PTY devia encerrar com o comando");
    }

    #[test]
    fn comando_de_retomada_entra_depois_do_prefixo() {
        // `zmx attach <nome> <agente> …`: o prefixo continua sendo argv e o comando entra no fim,
        // sem interpolação. Aqui o `env` faz o papel do `zmx`.
        let prefixo = [std::ffi::OsString::from("/usr/bin/env")];
        let comando = [std::ffi::OsString::from("ARAPUA_TESTE=depois-do-prefixo")];
        let session =
            Session::spawn_with(80, 24, None, &prefixo, &[], &comando).expect("abrir PTY");

        let saida = read_until(&session, "ARAPUA_TESTE=depois-do-prefixo");
        assert!(
            saida.contains("ARAPUA_TESTE=depois-do-prefixo"),
            "o comando não entrou no fim do argv: {saida:?}"
        );
    }

    #[test]
    fn variaveis_de_ambiente_chegam_na_sessao() {
        // `GH_TOKEN` entra junto: é a env que faz `gh` e o credential helper do git seguirem a
        // conta do projeto (`07`), e ela tem de chegar no processo da aba.
        let mut session = Session::spawn_with(
            80,
            24,
            None,
            &[],
            &[("ARAPUA_TAB_ID", "7"), ("GH_TOKEN", "gho_teste")],
            &[],
        )
        .expect("abrir PTY");

        session.write(b"echo aba=$ARAPUA_TAB_ID\n");

        let output = read_until(&session, "aba=7");
        assert!(output.contains("aba=7"), "saída: {output:?}");

        session.write(b"echo token=$GH_TOKEN\n");
        let output = read_until(&session, "token=gho_teste");
        assert!(output.contains("token=gho_teste"), "saída: {output:?}");
    }

    #[test]
    fn resize_nao_quebra_a_sessao() {
        let mut session = Session::spawn(80, 24, None).expect("abrir PTY");
        session.resize(120, 40, 8, 18);
        session.write(b"echo depois-do-resize\n");

        let output = read_until(&session, "depois-do-resize");
        assert!(output.contains("depois-do-resize"));
    }

    #[test]
    fn stat_do_proc_separa_comm_com_espacos() {
        let stat = "123 (claude code) S 1 123 123 34816 123 4194304 0 0";
        assert_eq!(parse_stat(stat), Some(("claude code".to_owned(), 123, 123)));
    }

    #[test]
    fn saida_maior_que_a_fila_atravessa_sem_perder_nada() {
        let mut session = Session::spawn(80, 24, None).expect("abrir PTY");
        // 1 MiB, o dobro da fila (64 × 8 KiB): a thread de leitura trava no `send` e a produção
        // espera o consumo. O que não pode acontecer é a saída sumir por causa do limite.
        session.write(b"head -c 1048576 /dev/zero | tr '\\0' x\n");

        let mut total = 0_usize;
        let deadline = Instant::now() + Duration::from_secs(60);
        while total < 1024 * 1024 {
            assert!(
                Instant::now() < deadline,
                "a saída parou em {total} bytes com a fila limitada"
            );
            match session.try_recv() {
                Some(bytes) => total += bytes.len(),
                None => thread::sleep(Duration::from_millis(2)),
            }
        }
    }
}
