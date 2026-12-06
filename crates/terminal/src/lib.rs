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
pub use screen::{Attributes, Cell, Cursor, CursorShape, Grid, Rgb, Screen};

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

    /// Texto que o app escreveu no clipboard (OSC 52), se houver.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.screen.take_clipboard()
    }

    /// Se o app (btop, vim, …) quer receber o mouse.
    pub fn mouse_tracking(&mut self) -> bool {
        self.screen.mouse_tracking()
    }

    /// Envia um evento de mouse para o app, no protocolo que ele pediu.
    ///
    /// Devolve `false` quando o app não usa mouse — aí o evento é da seleção da UI.
    pub fn mouse(
        &mut self,
        action: ghostty_vt::mouse::Action,
        button: Option<ghostty_vt::mouse::Button>,
        x: u16,
        y: u16,
        mods: ghostty_vt::key::Mods,
    ) -> bool {
        if !self.screen.send_mouse(action, button, x, y, mods) {
            return false;
        }
        let bytes = self.screen.take_output();
        self.session.write(&bytes);
        true
    }

    /// Desloca a viewport no histórico.
    pub fn scroll(&mut self, delta: isize) {
        self.screen.scroll(delta);
    }

    /// Volta a viewport para o fim.
    pub fn scroll_to_bottom(&mut self) {
        self.screen.scroll_to_bottom();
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn grid_text(terminal: &mut Terminal) -> String {
        terminal
            .grid()
            .lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|cell| {
                        if cell.text.is_empty() {
                            " "
                        } else {
                            cell.text.as_str()
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn pump_until(terminal: &mut Terminal, needle: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let changed = terminal.pump();
            let text = grid_text(terminal);
            if text.contains(needle) || Instant::now() > deadline {
                return text;
            }
            if !changed {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }

    #[test]
    fn terminal_completo_executa_comando_e_mostra_saida() {
        let mut terminal = Terminal::spawn(80, 24, None).expect("abrir terminal");
        terminal.write(b"echo arapua-integracao\n");

        let text = pump_until(&mut terminal, "arapua-integracao");
        assert!(text.contains("arapua-integracao"), "grade: {text:?}");
    }

    #[test]
    fn resize_muda_o_tamanho_da_grade() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        assert_eq!(terminal.grid().cols, 40);

        terminal.resize(100, 30);
        let grid = terminal.grid();

        assert_eq!(grid.cols, 100);
        assert_eq!(grid.rows, 30);
    }

    #[test]
    fn resize_invalido_e_ignorado() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        terminal.resize(0, 0);

        assert_eq!(terminal.grid().cols, 40);
    }

    #[test]
    fn pump_sem_saida_nao_marca_sujo() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        terminal.grid();

        // Sem comando novo, nada chega da PTY.
        assert!(!terminal.pump());
    }

    #[test]
    fn kill_encerra_a_sessao_sem_panico() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        terminal.write(b"sleep 30\n");

        terminal.kill();
        terminal.grid();
    }
}
