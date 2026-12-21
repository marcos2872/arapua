//! Sessão de terminal: PTY do sistema + emulador `libghostty-vt`.
//!
//! O `libghostty-vt` faz o trabalho difícil (parse de escape sequence, grade, cores, cursor);
//! aqui ficam só o processo (shell numa PTY) e a conversão do snapshot em dados para a UI.
//!
//! Nada de GPUI nesta crate: dá para testar com `cargo test` sem abrir janela.

pub mod input;
pub mod palette;
mod pty;
mod screen;

pub use input::{KeyChord, key_event};
pub use pty::{Session, processo_em_primeiro_plano};
pub use screen::{
    Attributes, Cell, CellWidth, Cursor, CursorShape, Glyph, Grid, ImageLayer, ImagePlacement,
    Requests, Rgb, Screen, SearchHit, Underline,
};

/// Bytes que um `pump` consome por chamada, para uma saída enorme (`cat` de arquivo grande) não
/// travar a thread da UI: o resto fica para o próximo quadro.
const PUMP_BUDGET: usize = 256 * 1024;

/// Versão do emulador que a sessão anuncia em `TERM_PROGRAM_VERSION`.
///
/// A sessão se identifica como `ghostty` porque as TUIs escolhem o kitty gráfico pelo nome, sem
/// perguntar. A versão é a do `libghostty-vt` em uso ("1.3.2-main+b40acce" → "1.3.2"), não a do
/// arapua: quem gateia recurso por versão vê uma versão coerente com o que o emulador implementa.
#[must_use]
pub fn versao_do_emulador() -> &'static str {
    let versao = ghostty_vt::build_info::pinned_version();

    versao
        .split(['-', '+'])
        .next()
        .filter(|versao| !versao.is_empty())
        .unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// Terminal pronto para a UI: shell rodando numa PTY e a tela correspondente.
#[derive(Debug)]
pub struct Terminal {
    session: Session,
    screen: Screen,
    /// Clipboard pedido pelo app (OSC 52), à espera da UI.
    clipboard: Option<String>,
    /// Varredura dos escapes que não dependem de tela (sino, `OSC 9`, `3008`, `7501`, `133`).
    scanner: sessions::osc::Scanner,
    /// O que o scanner viu e a UI ainda não consumiu.
    eventos: Vec<sessions::osc::Evento>,
}

impl Terminal {
    /// Abre um shell no diretório dado, com o tamanho inicial em células.
    pub fn spawn(cols: u16, rows: u16, cwd: Option<&std::path::Path>) -> anyhow_like::Result<Self> {
        Ok(Self {
            session: Session::spawn(cols, rows, cwd)?,
            screen: Screen::new(cols, rows)?,
            clipboard: None,
            scanner: sessions::osc::Scanner::new(),
            eventos: Vec::new(),
        })
    }

    /// Abre o shell embrulhado por um prefixo de argv (`zmx attach …`), com as variáveis
    /// `ARAPUA_*` da sessão.
    ///
    /// `specs/001-arapua/05-integracoes-e-protocolos.md` §2.1: tudo é argv, então o shell do
    /// usuário continua sendo o shell real — e, com `comando` (a retomada do agente), o agente é
    /// o processo da PTY, sem `sh -c` no meio.
    pub fn spawn_with(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        prefixo: &[std::ffi::OsString],
        envs: &[(&str, &str)],
        comando: &[std::ffi::OsString],
    ) -> anyhow_like::Result<Self> {
        Ok(Self {
            session: Session::spawn_with(cols, rows, cwd, prefixo, envs, comando)?,
            screen: Screen::new(cols, rows)?,
            clipboard: None,
            scanner: sessions::osc::Scanner::new(),
            eventos: Vec::new(),
        })
    }

    /// Abre um comando de shell numa PTY (`$SHELL -c <comando>`), com as variáveis da sessão.
    ///
    /// É a aba de um script de repositório (`03` §4.2): sem `zmx` (script é curto e efêmero) e com
    /// as mesmas cores/paleta do terminal normal.
    pub fn spawn_comando(
        cols: u16,
        rows: u16,
        cwd: Option<&std::path::Path>,
        comando: &str,
        envs: &[(&str, &str)],
    ) -> anyhow_like::Result<Self> {
        Ok(Self {
            session: Session::spawn_comando(cols, rows, cwd, comando, envs)?,
            screen: Screen::new(cols, rows)?,
            clipboard: None,
            scanner: sessions::osc::Scanner::new(),
            eventos: Vec::new(),
        })
    }

    /// Código de saída do processo, quando a sessão já terminou.
    pub fn encerrada(&mut self) -> Option<i32> {
        self.session.encerrada()
    }

    /// Envia bytes do teclado para o shell.
    pub fn write(&mut self, bytes: &[u8]) {
        self.session.write(bytes);
    }

    /// Codifica uma tecla do jeito que o app pediu e envia ao shell. `false` se não há o que
    /// enviar (tecla de modificador sozinha, por exemplo).
    pub fn key(&mut self, chord: &KeyChord) -> bool {
        let Some(event) = key_event(chord) else {
            return false;
        };
        let bytes = self.screen.encode_key(&event);
        if bytes.is_empty() {
            return false;
        }

        self.session.write(&bytes);
        true
    }

    /// Cola texto no shell, com *bracketed paste* quando o app ligou o modo.
    pub fn paste(&mut self, text: &str) {
        let bytes = self.screen.encode_paste(text);
        self.session.write(&bytes);
    }

    /// Texto que o app escreveu no clipboard (OSC 52), se houver.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }

    /// Cores da UI para o emulador reportar em OSC 10/11 (tema claro/escuro dos apps).
    pub fn set_colors(&mut self, fg: u32, bg: u32, claro: bool) {
        self.screen.set_colors(fg, bg, claro);
    }

    /// Paleta de 16 cores que os programas veem (`ESC[31m` e companhia).
    pub fn set_palette(&mut self, theme: palette::Theme) {
        self.screen.set_palette(theme.colors());
    }

    /// Se o app (btop, vim, …) quer receber o mouse.
    pub fn mouse_tracking(&mut self) -> bool {
        self.screen.mouse_tracking()
    }

    /// Envia um evento de mouse para o app, no protocolo que ele pediu.
    ///
    /// `cell` é o tamanho da célula em pixels (para apps que usam coordenadas em pixel).
    /// Devolve `false` quando o app não usa mouse — aí o evento é da seleção da UI.
    pub fn mouse(
        &mut self,
        action: ghostty_vt::mouse::Action,
        button: Option<ghostty_vt::mouse::Button>,
        x: u16,
        y: u16,
        mods: ghostty_vt::key::Mods,
        cell: (f32, f32),
    ) -> bool {
        if !self.screen.send_mouse(action, button, x, y, mods, cell) {
            return false;
        }
        let bytes = self.screen.take_output();
        self.session.write(&bytes);
        true
    }

    /// Começa uma seleção na célula da viewport.
    pub fn selecionar_de(&mut self, linha: u16, coluna: u16) {
        self.screen.selecionar_de(linha, coluna);
    }

    /// Move a ponta da seleção.
    pub fn selecionar_ate(&mut self, linha: u16, coluna: u16) {
        self.screen.selecionar_ate(linha, coluna);
    }

    /// Abandona a seleção.
    pub fn limpar_selecao(&mut self) {
        self.screen.limpar_selecao();
    }

    /// Há uma seleção de mais de uma célula.
    pub fn tem_selecao(&mut self) -> bool {
        self.screen.tem_selecao()
    }

    /// Texto da seleção, mesmo o que já rolou para fora da viewport.
    pub fn selecao_texto(&mut self) -> Option<String> {
        self.screen.selecao_texto()
    }

    /// Define a busca no scrollback e na tela ativa (`vazio` desliga).
    pub fn set_search(&mut self, needle: &str) {
        self.screen.set_search(needle);
    }

    /// Quantos matches a busca ativa encontrou.
    pub fn search_total(&mut self) -> usize {
        self.screen.search_total()
    }

    /// Vai para o próximo match (`forward`) ou o anterior.
    pub fn search_next(&mut self, forward: bool) -> bool {
        self.screen.search_next(forward)
    }

    /// Índice do match selecionado, quando há um.
    pub fn search_selected(&self) -> Option<usize> {
        self.screen.search_selected()
    }

    /// URI do hyperlink OSC 8 sob a célula da viewport.
    pub fn hyperlink_at(&self, linha: u16, coluna: u16) -> Option<String> {
        self.screen.hyperlink_at(linha, coluna)
    }

    /// Desloca a viewport no histórico.
    pub fn scroll(&mut self, delta: isize) {
        self.screen.scroll(delta);
    }

    /// Volta a viewport para o fim.
    pub fn scroll_to_bottom(&mut self) {
        self.screen.scroll_to_bottom();
    }

    /// Redimensiona a PTY e a tela. Devolve `false` quando o tamanho já era esse (aí nem ioctl
    /// nem `SIGWINCH`: é o que evita trabalho por quadro enquanto o divisor é arrastado).
    pub fn resize(
        &mut self,
        cols: u16,
        rows: u16,
        cell_width_px: u32,
        cell_height_px: u32,
    ) -> bool {
        if !self
            .screen
            .resize(cols, rows, cell_width_px, cell_height_px)
        {
            return false;
        }

        self.session
            .resize(cols, rows, cell_width_px, cell_height_px);
        true
    }

    /// Consome o que o shell escreveu e atualiza a tela. Devolve `true` se algo mudou.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        let mut budget = PUMP_BUDGET;

        while budget > 0 {
            let Some(bytes) = self.session.try_recv() else {
                break;
            };
            budget = budget.saturating_sub(bytes.len());
            // Os mesmos bytes vão para o emulador e para o scanner: o `ghostty-vt` consome
            // `3008`/`7501` sem expor o payload (`Event` só tem título, notificação e progresso).
            self.eventos.extend(self.scanner.alimentar(&bytes));
            self.screen.feed(&bytes);

            // Resposta de query (DA, OSC 10/11, kitty, CPR) volta na hora para a PTY: é o que
            // faz o app reconhecer o terminal e usar cor em vez de cair em texto puro.
            let requests = self.screen.take_requests();
            if !requests.write_back.is_empty() {
                self.session.write(&requests.write_back);
            }
            if requests.clipboard.is_some() {
                self.clipboard = requests.clipboard;
            }

            changed = true;
        }

        changed
    }

    /// Snapshot da tela para desenhar (barato: as linhas são compartilhadas).
    pub fn grid(&mut self) -> Grid {
        self.screen.grid()
    }

    /// Título reportado pelo programa (OSC 0/2), se houver.
    pub fn title(&self) -> Option<String> {
        self.screen.title()
    }

    /// Processo em primeiro plano da PTY, quando dá para ler do `/proc`.
    pub fn foreground_process(&self) -> Option<String> {
        self.session.foreground_process()
    }

    /// Nome do tty da PTY (`/dev/pts/N`), para ler o processo em primeiro plano fora da UI.
    pub fn tty_name(&self) -> Option<std::path::PathBuf> {
        self.session.tty_name().map(std::path::Path::to_path_buf)
    }

    /// Drena o que o scanner viu: título, diretório, sino, `OSC 9`, `3008`, `7501` e `133`.
    ///
    /// É o mesmo scanner do leitor passivo, então a aba viva e a hibernada se comportam igual.
    pub fn take_eventos(&mut self) -> Vec<sessions::osc::Evento> {
        std::mem::take(&mut self.eventos)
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
                            " ".to_owned()
                        } else {
                            let mut texto = String::new();
                            cell.text.push_to(&mut texto);
                            texto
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
    fn tecla_sem_modificador_chega_no_shell() {
        let mut terminal = Terminal::spawn(80, 24, None).expect("abrir terminal");
        terminal.write(b"echo arapua-tecla\n");

        // Digita "ab" pelo encoder de teclado e apaga com Backspace.
        assert!(terminal.key(&KeyChord::new("a", Some("a"))));
        assert!(terminal.key(&KeyChord::new("b", Some("b"))));
        assert!(terminal.key(&KeyChord::new("backspace", None)));

        let text = pump_until(&mut terminal, "arapua-tecla");
        assert!(text.contains("arapua-tecla"), "grade: {text:?}");
    }

    #[test]
    fn colar_envia_o_texto() {
        let mut terminal = Terminal::spawn(80, 24, None).expect("abrir terminal");
        terminal.paste("echo arapua-cola");

        let text = pump_until(&mut terminal, "arapua-cola");
        assert!(text.contains("arapua-cola"), "grade: {text:?}");
    }

    #[test]
    fn resize_muda_o_tamanho_da_grade() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        assert_eq!(terminal.grid().cols, 40);

        terminal.resize(100, 30, 8, 18);
        let grid = terminal.grid();

        assert_eq!(grid.cols, 100);
        assert_eq!(grid.rows, 30);
        assert_eq!(grid.lines.len(), 30);
    }

    #[test]
    fn resize_invalido_e_ignorado() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        terminal.resize(0, 0, 8, 18);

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
    fn scanner_ve_presenca_e_status_no_stream_vivo() {
        let mut terminal = Terminal::spawn(80, 24, None).expect("abrir terminal");
        terminal.write(b"printf '\\033]3008;start=claude-code;event=busy;pid=42\\007'\n");
        terminal.write(b"printf '\\033]7501;blocked\\007'\n");

        // O shell também fala no stream (título, diretório): guarda só os dois canais do teste.
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut presenca = None;
        let mut status = None;
        while Instant::now() < deadline && (presenca.is_none() || status.is_none()) {
            terminal.pump();
            for evento in terminal.take_eventos() {
                match evento {
                    sessions::Evento::Presenca(corpo) => presenca = Some(corpo),
                    sessions::Evento::Status(corpo) => status = Some(corpo),
                    _ => {}
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        assert_eq!(
            presenca.as_deref(),
            Some("start=claude-code;event=busy;pid=42")
        );
        assert_eq!(status.as_deref(), Some("blocked"));
    }

    #[test]
    fn spawn_comando_roda_a_linha_e_encerra_com_codigo() {
        let mut terminal = Terminal::spawn_comando(
            80,
            24,
            None,
            "echo arapua-script",
            &[("ARAPUA_SCRIPT_ID", "run")],
        )
        .expect("abrir script");

        let texto = pump_until(&mut terminal, "arapua-script");
        assert!(texto.contains("arapua-script"), "grade: {texto:?}");

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(codigo) = terminal.encerrada() {
                assert_eq!(codigo, 0, "o echo sai com 0");
                break;
            }
            assert!(Instant::now() < deadline, "o comando não terminou");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn spawn_comando_traz_o_codigo_de_saida_da_falha() {
        let mut terminal =
            Terminal::spawn_comando(80, 24, None, "exit 7", &[]).expect("abrir script");

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(codigo) = terminal.encerrada() {
                assert_eq!(codigo, 7);
                break;
            }
            assert!(Instant::now() < deadline, "o comando não terminou");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn processo_vivo_nao_tem_codigo_de_saida() {
        let mut terminal =
            Terminal::spawn_comando(80, 24, None, "sleep 30", &[]).expect("abrir script");
        std::thread::sleep(Duration::from_millis(100));

        assert_eq!(terminal.encerrada(), None);
        terminal.kill();
    }

    #[test]
    fn kill_encerra_a_sessao_sem_panico() {
        let mut terminal = Terminal::spawn(40, 12, None).expect("abrir terminal");
        terminal.write(b"sleep 30\n");

        terminal.kill();
        terminal.grid();
    }
}
