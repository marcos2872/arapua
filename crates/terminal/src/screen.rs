//! Tela do terminal: emulador `libghostty-vt` e snapshot para desenhar.

use ghostty_vt::{
    RenderState, Terminal, TerminalOptions,
    render::{CellIterator, RowIterator},
    style::RgbColor,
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

/// Uma célula da grade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Texto da célula (pode ser vazio em célula de continuação).
    pub text: String,
    /// Cor de frente, quando definida pela aplicação.
    pub fg: Option<Rgb>,
    /// Cor de fundo, quando definida pela aplicação.
    pub bg: Option<Rgb>,
    /// Estilos do app para a célula.
    pub attrs: Attributes,
    /// Célula sob o cursor.
    pub cursor: bool,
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    /// Colunas.
    pub cols: u16,
    /// Linhas.
    pub rows: u16,
    /// Células por linha.
    pub lines: Vec<Vec<Cell>>,
    /// Cursor, se visível.
    pub cursor: Option<Cursor>,
}

/// Emulador de terminal com a tela atual.
pub struct Screen {
    /// Bytes de saída gerados pela UI (mouse) para o shell.
    pending_output: Vec<u8>,
    terminal: Terminal,
    render_state: RenderState,
    rows: RowIterator,
    cells: CellIterator,
    cols: u16,
    rows_count: u16,
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Screen")
            .field("cols", &self.cols)
            .field("rows", &self.rows_count)
            .finish_non_exhaustive()
    }
}

impl Screen {
    /// Cria a tela com o tamanho em células.
    pub fn new(cols: u16, rows: u16) -> Result<Self> {
        let terminal = Terminal::new(TerminalOptions {
            cols: cols.max(1),
            rows: rows.max(1),
            ..Default::default()
        })?;

        Ok(Self {
            pending_output: Vec::new(),
            terminal,
            render_state: RenderState::new()?,
            rows: RowIterator::new()?,
            cells: CellIterator::new()?,
            cols: cols.max(1),
            rows_count: rows.max(1),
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

    /// Codifica e escreve um evento de mouse no shell. `false` quando o app não usa mouse.
    pub fn send_mouse(
        &mut self,
        action: ghostty_vt::mouse::Action,
        button: Option<ghostty_vt::mouse::Button>,
        x: u16,
        y: u16,
        mods: ghostty_vt::key::Mods,
    ) -> bool {
        if !self.mouse_tracking() {
            return false;
        }

        let (Ok(mut event), Ok(mut encoder)) = (
            ghostty_vt::mouse::Event::new(),
            ghostty_vt::mouse::Encoder::new(),
        ) else {
            return false;
        };

        event
            .set_action(action)
            .set_button(button)
            .set_position(ghostty_vt::mouse::Position {
                x: f32::from(x) + 0.5,
                y: f32::from(y) + 0.5,
            })
            .set_mods(mods);

        encoder.set_options_from_terminal(&self.terminal).set_size(
            ghostty_vt::mouse::EncoderSize {
                screen_width: 0,
                screen_height: 0,
                cell_width: 1,
                cell_height: 1,
                padding_top: 0,
                padding_bottom: 0,
                padding_right: 0,
                padding_left: 0,
            },
        );

        let mut bytes = Vec::new();
        if encoder.encode_to_vec(&event, &mut bytes).is_err() {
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

    /// Redimensiona a tela (o Ghostty faz reflow do conteúdo).
    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols == 0 || rows == 0 {
            return;
        }

        self.cols = cols;
        self.rows_count = rows;
        self.terminal.resize(cols, rows, 0, 0).ok();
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

    /// Snapshot da tela para desenhar.
    pub fn grid(&mut self) -> Grid {
        let snapshot = match self.render_state.update(&self.terminal) {
            Ok(snapshot) => snapshot,
            Err(_) => return self.empty_grid(),
        };

        // Cursor: preferimos o viewport do snapshot; se ele não vier (ex.: cursor reportado
        // fora da viewport), caímos na posição que o terminal expõe.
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

        let cursor = style
            .and_then(|cursor| cursor.viewport)
            .map(|viewport| Cursor {
                x: viewport.x,
                y: viewport.y,
                shape,
                blinking,
            })
            .or_else(
                || match (self.terminal.cursor_x(), self.terminal.cursor_y()) {
                    (Ok(x), Ok(y)) => Some(Cursor {
                        x,
                        y,
                        shape,
                        blinking,
                    }),
                    _ => None,
                },
            );
        // Se o app esconde o cursor (TUIs fazem isso ao desenhar), ainda assim marcamos a célula:
        // quem decide mostrar é a UI, pelo foco da aba — terminal nativo nunca fica "sem cursor".

        let mut lines = Vec::new();

        if let Ok(mut row_iter) = self.rows.update(&snapshot) {
            while let Some(row) = row_iter.next() {
                let mut line = Vec::new();

                if let Ok(mut cell_iter) = self.cells.update(row) {
                    while let Some(cell) = cell_iter.next() {
                        line.push(cell_of(cell));
                    }
                }

                lines.push(line);
            }
        }

        snapshot.clean().ok();

        let cols = snapshot.cols().unwrap_or(self.cols);
        let rows = snapshot.rows().unwrap_or(self.rows_count);

        if let Some(cursor) = cursor
            && let Some(cell) = lines
                .get_mut(usize::from(cursor.y))
                .and_then(|line| line.get_mut(usize::from(cursor.x)))
        {
            cell.cursor = true;
        }

        Grid {
            cols,
            rows,
            lines,
            cursor,
        }
    }

    fn empty_grid(&self) -> Grid {
        Grid {
            cols: self.cols,
            rows: self.rows_count,
            lines: Vec::new(),
            cursor: None,
        }
    }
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
    let text: String = cell.graphemes().unwrap_or_default().into_iter().collect();
    let style = cell.style().ok();

    Cell {
        text,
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
        cursor: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_of(grid: &Grid) -> Vec<String> {
        grid.lines
            .iter()
            .map(|line| {
                let mut text = String::new();
                for cell in line {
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
        assert!(grid.lines[0][3].cursor);
    }

    #[test]
    fn titulo_reportado_por_osc_e_lido() {
        let mut screen = Screen::new(10, 2).expect("tela");
        screen.feed(b"\x1b]0;meu titulo\x07");

        assert_eq!(screen.title().as_deref(), Some("meu titulo"));
    }
}
