//! Tela do terminal: emulador `libghostty-vt` e snapshot para desenhar.
//!
//! O snapshot é incremental: o `RenderState` do Ghostty diz quais linhas mudaram desde o quadro
//! anterior e só essas são reconstruídas. Cada linha mora num `Rc`, então entregar o `Grid` para
//! a UI custa uma cópia de ponteiros, não de células.

use std::rc::Rc;

use ghostty_vt::{
    RenderState, Terminal, TerminalOptions, key, mouse, paste,
    render::{CellIterator, RowIterator, Snapshot},
    screen::CellWide,
    style::RgbColor,
    terminal::{Mode, ModeKind},
};

use crate::anyhow_like::Result;

/// Cor RGB de uma célula.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Vermelho.
    pub r: u8,
    /// Verde.
    pub g: u8,
    /// Azul.
    pub b: u8,
}

impl Rgb {
    /// Hex `0xRRGGBB`, pronto para o GPUI.
    pub fn hex(self) -> u32 {
        (u32::from(self.r) << 16) | (u32::from(self.g) << 8) | u32::from(self.b)
    }
}

/// Estilos que o app mandou por SGR para a célula.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Attributes {
    /// Negrito (SGR 1).
    pub bold: bool,
    /// Itálico (SGR 3).
    pub italic: bool,
    /// Esmaecido / dim (SGR 2).
    pub faint: bool,
    /// Sublinhado (SGR 4).
    pub underline: bool,
    /// Piscante (SGR 5).
    pub blink: bool,
    /// Invertido (SGR 7).
    pub inverse: bool,
    /// Invisível (SGR 8).
    pub invisible: bool,
    /// Riscado (SGR 9).
    pub strikethrough: bool,
}

/// Largura que o emulador reporta para a célula.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CellWidth {
    /// Ocupa uma coluna.
    #[default]
    Narrow,
    /// Ocupa duas colunas (CJK, emoji).
    Wide,
    /// Continuação de um glifo largo: nada a desenhar aqui.
    Spacer,
}

/// Uma célula da grade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Texto da célula (vazio em célula de fundo).
    pub text: String,
    /// Largura reportada pelo emulador.
    pub width: CellWidth,
    /// Cor de frente, quando definida pela aplicação.
    pub fg: Option<Rgb>,
    /// Cor de fundo, quando definida pela aplicação.
    pub bg: Option<Rgb>,
    /// Estilos do app para a célula.
    pub attrs: Attributes,
}

/// Forma do cursor pedida pelo app (DECSCUSR).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CursorShape {
    /// Bloco cheio.
    #[default]
    Block,
    /// Barra vertical.
    Bar,
    /// Sublinhado.
    Underline,
    /// Bloco vazado.
    Hollow,
}

/// Posição do cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Coluna.
    pub x: u16,
    /// Linha na viewport.
    pub y: u16,
    /// Forma.
    pub shape: CursorShape,
    /// O app pediu pisca (o app decide o ritmo).
    pub blinking: bool,
}

/// Snapshot da tela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grid {
    /// Colunas.
    pub cols: u16,
    /// Linhas.
    pub rows: u16,
    /// Células por linha (compartilhadas com o cache da tela).
    pub lines: Vec<Rc<Vec<Cell>>>,
    /// Se a linha quebrou por largura (continua na linha seguinte).
    pub wraps: Vec<bool>,
    /// Cursor, se visível.
    pub cursor: Option<Cursor>,
}

/// Emulador de terminal com a tela atual.
pub struct Screen {
    /// Bytes de saída gerados pela UI (mouse) para o shell.
    pending_output: Vec<u8>,
    terminal: Terminal,
    render_state: RenderState,
    rows_it: RowIterator,
    cells_it: CellIterator,
    key_encoder: key::Encoder,
    mouse_encoder: mouse::Encoder,
    cols: u16,
    rows: u16,
    cell_width_px: u32,
    cell_height_px: u32,
    /// Linhas em cache; só as sujas são reconstruídas a cada snapshot.
    lines: Vec<Rc<Vec<Cell>>>,
    /// Quebra de linha (soft wrap) por linha do cache.
    wraps: Vec<bool>,
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Screen")
            .field("cols", &self.cols)
            .field("rows", &self.rows)
            .finish_non_exhaustive()
    }
}

impl Screen {
    /// Cria a tela com o tamanho em células.
    pub fn new(cols: u16, rows: u16) -> Result<Self> {
        let cols = cols.max(1);
        let rows = rows.max(1);

        Ok(Self {
            pending_output: Vec::new(),
            terminal: Terminal::new(TerminalOptions {
                cols,
                rows,
                ..Default::default()
            })?,
            render_state: RenderState::new()?,
            rows_it: RowIterator::new()?,
            cells_it: CellIterator::new()?,
            key_encoder: key::Encoder::new()?,
            mouse_encoder: mouse::Encoder::new()?,
            cols,
            rows,
            cell_width_px: 0,
            cell_height_px: 0,
            lines: (0..rows).map(|_| Rc::new(Vec::new())).collect(),
            wraps: vec![false; usize::from(rows)],
        })
    }

    /// Retira os bytes que a UI precisa mandar para o shell (respostas do mouse).
    pub fn take_output(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.pending_output)
    }

    /// Interpreta o que o shell escreveu.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.terminal.vt_write(bytes);
    }

    /// Se o app está pedindo eventos de mouse (modos xterm).
    pub fn mouse_tracking(&self) -> bool {
        self.terminal.is_mouse_tracking().unwrap_or(false)
    }

    /// Se o app ligou *bracketed paste* (DEC 2004).
    pub fn bracketed_paste(&self) -> bool {
        self.terminal
            .mode(Mode::new(2004, ModeKind::Dec))
            .unwrap_or(false)
    }

    /// Codifica uma tecla do jeito que o app pediu (xterm, kitty, DECCKM…).
    pub fn encode_key(&mut self, event: &key::Event) -> Vec<u8> {
        self.key_encoder
            .set_options_from_terminal(&self.terminal)
            .set_alt_esc_prefix(true);

        let mut bytes = Vec::with_capacity(8);
        self.key_encoder.encode_to_vec(event, &mut bytes).ok();
        bytes
    }

    /// Codifica texto colado, respeitando *bracketed paste* quando o app pediu.
    pub fn encode_paste(&mut self, text: &str) -> Vec<u8> {
        let mut data = text.as_bytes().to_vec();
        let bracketed = self.bracketed_paste();
        let mut bytes = vec![0_u8; data.len() * 2 + 16];

        match paste::encode(&mut data, bracketed, &mut bytes) {
            Ok(len) => {
                bytes.truncate(len);
                bytes
            }
            Err(ghostty_vt::Error::OutOfSpace { required }) => {
                let mut grown = vec![0_u8; required];
                match paste::encode(&mut data, bracketed, &mut grown) {
                    Ok(len) => {
                        grown.truncate(len);
                        grown
                    }
                    Err(_) => text.as_bytes().to_vec(),
                }
            }
            Err(_) => text.as_bytes().to_vec(),
        }
    }

    /// Codifica e escreve um evento de mouse no shell. `false` quando o app não usa mouse.
    pub fn send_mouse(
        &mut self,
        action: mouse::Action,
        button: Option<mouse::Button>,
        x: u16,
        y: u16,
        mods: key::Mods,
        cell: (f32, f32),
    ) -> bool {
        if !self.mouse_tracking() {
            return false;
        }

        let Ok(mut event) = mouse::Event::new() else {
            return false;
        };

        event
            .set_action(action)
            .set_button(button)
            .set_position(mouse::Position {
                x: f32::from(x) + 0.5,
                y: f32::from(y) + 0.5,
            })
            .set_mods(mods);

        let cell_width = cell.0.max(1.0);
        let cell_height = cell.1.max(1.0);

        self.mouse_encoder
            .set_options_from_terminal(&self.terminal)
            .set_size(mouse::EncoderSize {
                screen_width: u32::from(self.cols) * cell_width as u32,
                screen_height: u32::from(self.rows) * cell_height as u32,
                cell_width: cell_width as u32,
                cell_height: cell_height as u32,
                padding_top: 0,
                padding_bottom: 0,
                padding_right: 0,
                padding_left: 0,
            });

        let mut bytes = Vec::new();
        if self
            .mouse_encoder
            .encode_to_vec(&event, &mut bytes)
            .is_err()
        {
            return false;
        }

        self.pending_output.extend(bytes);
        true
    }

    /// Desloca a viewport no histórico (positivo desce, negativo sobe).
    pub fn scroll(&mut self, delta: isize) {
        if delta == 0 {
            return;
        }
        self.terminal
            .scroll_viewport(ghostty_vt::terminal::ScrollViewport::Delta(delta));
    }

    /// Volta a viewport para o fim (chamado ao digitar).
    pub fn scroll_to_bottom(&mut self) {
        self.terminal
            .scroll_viewport(ghostty_vt::terminal::ScrollViewport::Bottom);
    }

    /// Redimensiona a tela. Devolve `false` quando nada mudou (evita trabalho e `SIGWINCH`).
    pub fn resize(
        &mut self,
        cols: u16,
        rows: u16,
        cell_width_px: u32,
        cell_height_px: u32,
    ) -> bool {
        if cols == 0 || rows == 0 {
            return false;
        }

        let changed = cols != self.cols
            || rows != self.rows
            || cell_width_px != self.cell_width_px
            || cell_height_px != self.cell_height_px;
        if !changed {
            return false;
        }

        self.cols = cols;
        self.rows = rows;
        self.cell_width_px = cell_width_px;
        self.cell_height_px = cell_height_px;
        self.terminal
            .resize(cols, rows, cell_width_px, cell_height_px)
            .ok();

        // Depois de redimensionar nenhuma linha do cache vale: recomeça o estado de render para
        // que todas cheguem sujas no próximo snapshot.
        if let (Ok(render_state), Ok(rows_it), Ok(cells_it)) =
            (RenderState::new(), RowIterator::new(), CellIterator::new())
        {
            self.render_state = render_state;
            self.rows_it = rows_it;
            self.cells_it = cells_it;
        }
        self.lines = (0..rows).map(|_| Rc::new(Vec::new())).collect();
        self.wraps = vec![false; usize::from(rows)];

        true
    }

    /// Texto que o app pediu para colocar no clipboard do sistema (OSC 52 / kitty), se houver.
    pub fn take_clipboard(&mut self) -> Option<String> {
        let mut texto = None;
        for event in self.terminal.events() {
            if let ghostty_vt::terminal::Event::ClipboardWrite(write) = event {
                // Preferimos text/plain; alguns apps mandam só o primeiro MIME.
                if let Some(conteudo) = write
                    .contents
                    .iter()
                    .find(|conteudo| conteudo.mime.starts_with("text/"))
                    .or_else(|| write.contents.first())
                {
                    texto = Some(String::from_utf8_lossy(&conteudo.data).into_owned());
                }
            }
        }
        texto
    }

    /// Título reportado por OSC 0/2.
    pub fn title(&self) -> Option<String> {
        self.terminal.title().ok().map(str::to_owned)
    }

    /// Snapshot da tela para desenhar. Só as linhas sujas são reconstruídas.
    pub fn grid(&mut self) -> Grid {
        let mut cursor = None;
        let mut cols = self.cols;
        let mut rows = self.rows;

        if let Ok(snapshot) = self.render_state.update(&self.terminal) {
            cols = snapshot.cols().unwrap_or(self.cols);
            rows = snapshot.rows().unwrap_or(self.rows);
            cursor = cursor_of(&snapshot, &self.terminal);

            if self.lines.len() != usize::from(rows) {
                self.lines = (0..rows).map(|_| Rc::new(Vec::new())).collect();
                self.wraps = vec![false; usize::from(rows)];
            }

            let mut dirty: Vec<(usize, Vec<Cell>, bool)> = Vec::new();
            if let Ok(mut row_iter) = self.rows_it.update(&snapshot) {
                while let Some((y, row)) = row_iter.next_dirty() {
                    let mut line = Vec::new();

                    if let Ok(mut cell_iter) = self.cells_it.update(row) {
                        while let Some(cell) = cell_iter.next() {
                            line.push(cell_of(cell));
                        }
                    }

                    row.set_dirty(false).ok();
                    let wrapped = row
                        .raw_row()
                        .and_then(|raw| raw.is_wrapped())
                        .unwrap_or(false);
                    dirty.push((usize::from(y), line, wrapped));
                }
            }
            snapshot.clean().ok();

            for (y, line, wrapped) in dirty {
                if let Some(slot) = self.lines.get_mut(y) {
                    *slot = Rc::new(line);
                }
                if let Some(slot) = self.wraps.get_mut(y) {
                    *slot = wrapped;
                }
            }
        }

        Grid {
            cols,
            rows,
            lines: self.lines.clone(),
            wraps: self.wraps.clone(),
            cursor,
        }
    }
}

/// Cursor do snapshot, com a forma que o app pediu.
fn cursor_of(snapshot: &Snapshot<'_>, terminal: &Terminal) -> Option<Cursor> {
    let style = snapshot.cursor().ok();
    let shape = style
        .map(|cursor| match cursor.visual_style {
            ghostty_vt::render::CursorVisualStyle::Bar => CursorShape::Bar,
            ghostty_vt::render::CursorVisualStyle::Underline => CursorShape::Underline,
            ghostty_vt::render::CursorVisualStyle::BlockHollow => CursorShape::Hollow,
            _ => CursorShape::Block,
        })
        .unwrap_or_default();
    let blinking = style.is_some_and(|cursor| cursor.blinking);

    // Se o app esconde o cursor (TUIs fazem isso ao desenhar), ainda assim entregamos a
    // posição: quem decide mostrar é a UI, pelo foco da aba.
    style
        .and_then(|cursor| cursor.viewport)
        .map(|viewport| Cursor {
            x: viewport.x,
            y: viewport.y,
            shape,
            blinking,
        })
        .or_else(|| match (terminal.cursor_x(), terminal.cursor_y()) {
            (Ok(x), Ok(y)) => Some(Cursor {
                x,
                y,
                shape,
                blinking,
            }),
            _ => None,
        })
}

impl From<RgbColor> for Rgb {
    fn from(color: RgbColor) -> Self {
        Self {
            r: color.r,
            g: color.g,
            b: color.b,
        }
    }
}

/// Converte a célula do Ghostty no que a UI precisa.
fn cell_of(cell: &ghostty_vt::render::CellIteration<'_>) -> Cell {
    let mut text = String::new();
    cell.graphemes_utf8(&mut text).ok();

    let width = match cell.raw_cell().ok().and_then(|raw| raw.wide().ok()) {
        Some(CellWide::Wide) => CellWidth::Wide,
        Some(CellWide::SpacerTail | CellWide::SpacerHead) => CellWidth::Spacer,
        _ => CellWidth::Narrow,
    };

    let style = cell.style().ok();

    Cell {
        text,
        width,
        fg: cell.fg_color().ok().flatten().map(Into::into),
        bg: cell.bg_color().ok().flatten().map(Into::into),
        attrs: style.map_or_else(Attributes::default, |style| Attributes {
            bold: style.bold,
            italic: style.italic,
            faint: style.faint,
            underline: style.underline != ghostty_vt::style::Underline::None,
            blink: style.blink,
            inverse: style.inverse,
            invisible: style.invisible,
            strikethrough: style.strikethrough,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::KeyChord;

    fn text_of(grid: &Grid) -> Vec<String> {
        grid.lines
            .iter()
            .map(|line| {
                let mut text = String::new();
                for cell in line.iter() {
                    if cell.text.is_empty() {
                        text.push(' ');
                    } else {
                        text.push_str(&cell.text);
                    }
                }
                text.trim_end().to_owned()
            })
            .collect()
    }

    fn key_bytes(screen: &mut Screen, chord: &KeyChord) -> Vec<u8> {
        let event = crate::input::key_event(chord).expect("evento de tecla");
        screen.encode_key(&event)
    }

    #[test]
    fn escreve_texto_e_quebra_linha() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"ola\r\nmundo");

        let lines = text_of(&screen.grid());
        assert_eq!(lines[0], "ola");
        assert_eq!(lines[1], "mundo");
    }

    #[test]
    fn cores_e_negrito_chegam_na_celula() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[31;1mX\x1b[0m");

        let grid = screen.grid();
        let cell = &grid.lines[0][0];

        assert_eq!(cell.text, "X");
        // Negrito resolve para o vermelho brilhante da paleta do Ghostty.
        assert_eq!(
            cell.fg,
            Some(Rgb {
                r: 204,
                g: 102,
                b: 102
            })
        );
        assert!(cell.attrs.bold);
    }

    #[test]
    fn atributos_do_sgr_chegam_na_celula() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[1;2;3;4;5;7;8;9mX\x1b[0m");

        let grid = screen.grid();
        let attrs = grid.lines[0][0].attrs;

        assert!(attrs.bold && attrs.faint && attrs.italic);
        assert!(attrs.underline && attrs.blink && attrs.inverse);
        assert!(attrs.invisible && attrs.strikethrough);
    }

    #[test]
    fn reset_limpa_os_atributos() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[1;3;4mX\x1b[0mY");

        let grid = screen.grid();

        assert!(grid.lines[0][0].attrs.bold);
        assert_eq!(grid.lines[0][1].attrs, Attributes::default());
    }

    #[test]
    fn paleta_256_e_truecolor_chegam_resolvidas() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[38;5;208mA\x1b[38;2;1;2;3mB");

        let grid = screen.grid();

        assert_eq!(
            grid.lines[0][0].fg,
            Some(Rgb {
                r: 255,
                g: 135,
                b: 0
            })
        );
        assert_eq!(grid.lines[0][1].fg, Some(Rgb { r: 1, g: 2, b: 3 }));
    }

    #[test]
    fn cor_default_nao_e_inventada() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"A");

        let grid = screen.grid();

        // Sem SGR, a célula não carrega cor: quem decide o default é o tema da UI.
        assert_eq!(grid.lines[0][0].fg, None);
        assert_eq!(grid.lines[0][0].bg, None);
    }

    #[test]
    fn caractere_largo_ocupa_duas_colunas() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed("日本語".as_bytes());

        let grid = screen.grid();

        // Cada ideograma vem numa célula larga seguida de um espaçador que não se desenha.
        assert_eq!(grid.lines[0][0].width, CellWidth::Wide);
        assert_eq!(grid.lines[0][1].width, CellWidth::Spacer);
        assert_eq!(grid.lines[0][2].text, "本");
        assert_eq!(grid.lines[0][3].width, CellWidth::Spacer);
    }

    #[test]
    fn texto_ascii_e_sempre_estreito() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"abc");

        let grid = screen.grid();

        assert!(
            grid.lines[0][..3]
                .iter()
                .all(|cell| cell.width == CellWidth::Narrow)
        );
    }

    #[test]
    fn scroll_sobe_no_historico_e_volta_ao_fim() {
        let mut screen = Screen::new(10, 3).expect("tela");
        for linha in 0..12 {
            screen.feed(format!("linha{linha}\r\n").as_bytes());
        }

        let fim = text_of(&screen.grid());
        screen.scroll(-4);
        let historico = text_of(&screen.grid());
        screen.scroll_to_bottom();
        let voltou = text_of(&screen.grid());

        assert_ne!(historico, fim);
        assert_eq!(voltou, fim);
    }

    #[test]
    fn trocar_uma_linha_nao_perde_as_outras() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"um\r\ndois\r\ntres");

        let antes = text_of(&screen.grid());
        // Reescreve só a primeira linha, como um app que atualiza um contador.
        screen.feed(b"\x1b[1;1Hquatro\x1b[K");
        let depois = text_of(&screen.grid());

        assert_eq!(antes[1], depois[1]);
        assert_eq!(antes[2], depois[2]);
        assert!(depois[0].starts_with("quatro"), "grade: {depois:?}");
    }

    #[test]
    fn linha_quebrada_por_largura_e_marcada() {
        let mut screen = Screen::new(5, 3).expect("tela");
        screen.feed(b"abcdefgh");

        let grid = screen.grid();

        assert_eq!(
            &text_of(&grid)[..2],
            &["abcde".to_owned(), "fgh".to_owned()]
        );
        assert!(grid.wraps[0], "linha 0 devia estar marcada como quebrada");
        assert!(!grid.wraps[1]);
    }

    #[test]
    fn cursor_anda_com_o_texto() {
        let mut screen = Screen::new(10, 3).expect("tela");
        screen.feed(b"abc");

        let grid = screen.grid();
        assert_eq!(
            grid.cursor,
            Some(Cursor {
                x: 3,
                y: 0,
                shape: CursorShape::Block,
                blinking: false,
            })
        );
    }

    #[test]
    fn titulo_reportado_por_osc_e_lido() {
        let mut screen = Screen::new(10, 2).expect("tela");
        screen.feed(b"\x1b]0;meu titulo\x07");

        assert_eq!(screen.title().as_deref(), Some("meu titulo"));
    }

    #[test]
    fn enter_tab_e_setas_viram_sequencia() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert_eq!(key_bytes(&mut screen, &KeyChord::new("enter", None)), b"\r");
        assert_eq!(key_bytes(&mut screen, &KeyChord::new("tab", None)), b"\t");
        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("up", None)),
            b"\x1b[A"
        );
    }

    #[test]
    fn shift_tab_manda_backtab() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("tab", None).with_shift()),
            b"\x1b[Z"
        );
    }

    #[test]
    fn alt_prefixa_escape() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("b", Some("b")).with_alt()),
            b"\x1bb"
        );
    }

    #[test]
    fn ctrl_vira_byte_de_controle() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("c", Some("c")).with_control()),
            vec![0x03]
        );
        assert_eq!(
            key_bytes(
                &mut screen,
                &KeyChord::new("space", Some(" ")).with_control()
            ),
            vec![0x00]
        );
    }

    #[test]
    fn f5_vira_sequencia_de_funcao() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("f5", None)),
            b"\x1b[15~"
        );
    }

    #[test]
    fn seta_respeita_modo_de_cursor_de_aplicacao() {
        let mut screen = Screen::new(10, 2).expect("tela");

        screen.feed(b"\x1b[?1h");
        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("up", None)),
            b"\x1bOA"
        );
    }

    #[test]
    fn tecla_sem_saida_nao_escreve_nada() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert!(key_bytes(&mut screen, &KeyChord::new("control", None)).is_empty());
    }

    #[test]
    fn bracket_paste_segue_o_modo_do_app() {
        let mut screen = Screen::new(10, 2).expect("tela");

        // Sem o modo ligado: quebras de linha viram \r e nada de marcadores.
        assert_eq!(screen.encode_paste("a\nb"), b"a\rb");

        screen.feed(b"\x1b[?2004h");
        assert!(screen.bracketed_paste());
        assert_eq!(screen.encode_paste("a\nb"), b"\x1b[200~a\nb\x1b[201~");
    }

    #[test]
    fn resize_avisa_quando_nada_mudou() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert!(screen.resize(10, 2, 8, 18));
        assert!(!screen.resize(10, 2, 8, 18));
        assert!(screen.resize(20, 4, 8, 18));
    }
}
