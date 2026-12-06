//! Sessão de terminal: PTY do sistema + emulador `libghostty-vt`.
//!
//! O `libghostty-vt` faz o trabalho difícil (parse de escape sequence, grade, cores, cursor);
//! aqui ficam só o processo (shell numa PTY) e a conversão do snapshot em dados para a UI.
//!
//! Nada de GPUI nesta crate: dá para testar com `cargo test` sem abrir janela.

pub mod input;
mod pty;
mod screen;

pub use input::{KeyChord, key_to_bytes};
pub use pty::Session;
pub use screen::{Cell, Cursor, Grid, Rgb, Screen};

/// Terminal pronto para a UI: shell rodando numa PTY e a tela correspondente.
#[derive(Debug)]
pub struct Terminal {
    session: Session,
    screen: Screen,
    dirty: bool,
}

impl Terminal {
    /// Abre um shell no diretório dado, com o tamanho inicial em células.
    pub fn spawn(cols: u16, rows: u16, cwd: Option<&std::path::Path>) -> anyhow_like::Result<Self> {
        Ok(Self {
            session: Session::spawn(cols, rows, cwd)?,
            screen: Screen::new(cols, rows)?,
            dirty: true,
        })
    }

    /// Envia bytes do teclado para o shell.
    pub fn write(&mut self, bytes: &[u8]) {
        self.session.write(bytes);
    }

    /// Redimensiona a PTY e a tela.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols == 0 || rows == 0 {
            return;
        }

        self.session.resize(cols, rows);
        self.screen.resize(cols, rows);
        self.dirty = true;
    }

    /// Consome o que o shell escreveu e atualiza a tela. Devolve `true` se algo mudou.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;

        while let Some(bytes) = self.session.try_recv() {
            self.screen.feed(&bytes);
            changed = true;
        }

        if changed {
            self.dirty = true;
        }

        changed
    }

    /// Snapshot da tela para desenhar.
    pub fn grid(&mut self) -> Grid {
        self.dirty = false;
        self.screen.grid()
    }

    /// Título reportado pelo programa (OSC 0/2), se houver.
    pub fn title(&self) -> Option<String> {
        self.screen.title()
    }

    /// Mata o shell.
    pub fn kill(&mut self) {
        self.session.kill();
    }
}

/// Resultado mínimo, para não arrastar `anyhow` na API pública desta crate.
pub mod anyhow_like {
    /// Erro de terminal.
    pub type Error = Box<dyn std::error::Error + Send + Sync>;

    /// Resultado de terminal.
    pub type Result<T> = std::result::Result<T, Error>;
}
