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

/// Uma célula da grade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Texto da célula (pode ser vazio em célula de continuação).
    pub text: String,
    /// Cor de frente, quando definida pela aplicação.
    pub fg: Option<Rgb>,
    /// Cor de fundo, quando definida pela aplicação.
    pub bg: Option<Rgb>,
    /// Negrito.
    pub bold: bool,
    /// Célula sob o cursor.
    pub cursor: bool,
}

/// Posição do cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Coluna.
    pub x: u16,
    /// Linha na viewport.
    pub y: u16,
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
            terminal,
            render_state: RenderState::new()?,
            rows: RowIterator::new()?,
            cells: CellIterator::new()?,
            cols: cols.max(1),
            rows_count: rows.max(1),
        })
    }

    /// Interpreta o que o shell escreveu.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.terminal.vt_write(bytes);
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
        let cursor = snapshot
            .cursor()
            .ok()
            .and_then(|cursor| cursor.viewport)
            .map(|viewport| Cursor {
                x: viewport.x,
                y: viewport.y,
            })
            .or_else(
                || match (self.terminal.cursor_x(), self.terminal.cursor_y()) {
                    (Ok(x), Ok(y)) => Some(Cursor { x, y }),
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

    Cell {
        text,
        fg: cell.fg_color().ok().flatten().map(Into::into),
        bg: cell.bg_color().ok().flatten().map(Into::into),
        bold: cell.style().map(|style| style.bold).unwrap_or(false),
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
        assert!(cell.bold);
    }

    #[test]
    fn cursor_anda_com_o_texto() {
        let mut screen = Screen::new(10, 3).expect("tela");
        screen.feed(b"abc");

        let grid = screen.grid();
        assert_eq!(grid.cursor, Some(Cursor { x: 3, y: 0 }));
        assert!(grid.lines[0][3].cursor);
    }

    #[test]
    fn titulo_reportado_por_osc_e_lido() {
        let mut screen = Screen::new(10, 2).expect("tela");
        screen.feed(b"\x1b]0;meu titulo\x07");

        assert_eq!(screen.title().as_deref(), Some("meu titulo"));
    }
}
