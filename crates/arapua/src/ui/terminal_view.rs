//! Desenho do grid do terminal.
//!
//! Recebe um snapshot (`terminal::Grid`) e devolve a grade em monoespaçado, agrupando células
//! vizinhas de mesma cor num único span (uma linha de 80 colunas vira poucos elementos).

use gpui::{Div, IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use terminal::{Attributes, Cell, CursorShape, Grid};

use crate::theme;

/// Fonte do terminal com fallback para emoji/símbolos (sem isso o logo do pi vira quadrado).
fn fonte_terminal() -> gpui::Font {
    gpui::Font {
        family: theme::TERMINAL_FONT_FAMILY.into(),
        fallbacks: Some(gpui::FontFallbacks::from_fonts(
            theme::TERMINAL_FONT_FALLBACKS
                .iter()
                .map(|fonte| (*fonte).to_owned())
                .collect(),
        )),
        ..gpui::font(theme::TERMINAL_FONT_FAMILY)
    }
}

/// Desenha a grade inteira. `focused` controla o bloco do cursor (terminal nativo some sem foco).
pub fn terminal_view(
    grid: &Grid,
    font_size: f32,
    focused: bool,
    blink_on: bool,
    selection: Option<(u16, u16, u16, u16)>,
) -> impl IntoElement {
    let mut view = div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .p(px(theme::TERMINAL_PADDING))
        .font(fonte_terminal())
        .text_size(px(font_size))
        .line_height(px(font_size * theme::TERMINAL_LINE_RATIO));

    for (row, line) in grid.lines.iter().enumerate() {
        let shape = grid.cursor.map(|cursor| {
            let pisca_apagado = cursor.blinking && !blink_on;
            (cursor.shape, pisca_apagado)
        });
        view = view.child(line_view(
            line,
            font_size,
            focused,
            shape,
            selection.map(|(r0, c0, r1, c1)| (row as u16, r0, c0, r1, c1)),
        ));
    }

    view
}

fn line_view(
    cells: &[Cell],
    font_size: f32,
    focused: bool,
    cursor_shape: Option<(CursorShape, bool)>,
    selection: Option<(u16, u16, u16, u16, u16)>,
) -> Div {
    // Célula vazia no fim da linha não precisa desenhar espaço — mas o cursor precisa.
    let mut end = cells.len();
    while end > 0 {
        let cell = &cells[end - 1];
        let visible = !cell.text.is_empty() || cell.bg.is_some() || cell.cursor;
        if visible {
            break;
        }
        end -= 1;
    }

    let mut line = div()
        .flex()
        .flex_row()
        .flex_none()
        .h(px(font_size * theme::TERMINAL_LINE_RATIO));
    let mut run = String::new();
    let mut run_style: Option<Style> = None;

    for (col, cell) in cells[..end].iter().enumerate() {
        let style = Style {
            fg: cell.fg.map(terminal::Rgb::hex),
            bg: cell.bg.map(terminal::Rgb::hex),
            attrs: cell.attrs,
            cursor: cell.cursor && focused,
            cursor_shape: cursor_shape.unwrap_or((CursorShape::Block, false)),
            selected: selection.is_some_and(|(row, r0, c0, r1, c1)| {
                let col = col as u16;
                row > r0 && row < r1
                    || (row == r0 && row == r1 && col >= c0 && col <= c1)
                    || (row == r0 && col >= c0)
                    || (row == r1 && col <= c1)
            }),
        };
        let text = if cell.text.is_empty() {
            " "
        } else {
            &cell.text
        };

        if run_style != Some(style) {
            if let Some(previous) = run_style {
                line = line.child(span(&run, previous));
            }
            run.clear();
            run_style = Some(style);
        }

        run.push_str(text);
    }

    if let Some(previous) = run_style {
        line = line.child(span(&run, previous));
    }

    line
}

/// Estilo de um trecho de células.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Style {
    fg: Option<u32>,
    bg: Option<u32>,
    attrs: Attributes,
    cursor: bool,
    cursor_shape: (CursorShape, bool),
    selected: bool,
}

fn span(text: &str, style: Style) -> impl IntoElement {
    let fg_default = style.fg.unwrap_or(theme::TERMINAL_FG);
    let bg_default = style.bg.unwrap_or(theme::TERMINAL_BG);

    // Inversão (SGR 7) troca as duas cores; o cursor inverte por cima de tudo.
    let (mut fg, mut bg): (u32, Option<u32>) = if style.attrs.inverse {
        (bg_default, Some(fg_default))
    } else {
        (fg_default, style.bg)
    };

    if style.attrs.faint {
        fg = blend(fg, bg_default, 0.5);
    }

    if style.attrs.invisible {
        fg = bg.unwrap_or(bg_default);
    }

    // Cursor: bloco inverte a célula; barra e sublinhado desenham uma borda; vazado é contorno.
    let mut cursor_border = None;
    if style.cursor && !style.cursor_shape.1 {
        match style.cursor_shape.0 {
            CursorShape::Block => {
                fg = theme::TERMINAL_BG;
                bg = Some(theme::TERMINAL_CURSOR);
            }
            CursorShape::Bar => cursor_border = Some(CursorBorder::Left),
            CursorShape::Underline => cursor_border = Some(CursorBorder::Bottom),
            CursorShape::Hollow => cursor_border = Some(CursorBorder::All),
        }
    }

    let mut span = div()
        .text_color(rgb(fg))
        .child(SharedString::from(text.to_owned()));

    if style.selected && !style.cursor {
        bg = Some(theme::SELECTION_BG);
    }

    if let Some(bg) = bg {
        span = span.bg(rgb(bg));
    }

    match cursor_border {
        Some(CursorBorder::Left) => {
            span = span
                .border_l(px(2.0))
                .border_color(rgb(theme::TERMINAL_CURSOR));
        }
        Some(CursorBorder::Bottom) => {
            span = span
                .border_b(px(2.0))
                .border_color(rgb(theme::TERMINAL_CURSOR));
        }
        Some(CursorBorder::All) => {
            span = span.border_1().border_color(rgb(theme::TERMINAL_CURSOR));
        }
        None => {}
    }

    if style.attrs.bold {
        span = span.font_weight(gpui::FontWeight::BOLD);
    }

    if style.attrs.italic {
        span = span.italic();
    }

    if style.attrs.underline {
        span = span.underline();
    }

    if style.attrs.strikethrough {
        span = span.line_through();
    }

    span
}

/// Mistura `a` em direção a `b` (0.0 = `a`, 1.0 = `b`). Usado pelo SGR 2 (dim).
fn blend(a: u32, b: u32, amount: f32) -> u32 {
    let channel = |shift: u32| {
        let a = ((a >> shift) & 0xff) as f32;
        let b = ((b >> shift) & 0xff) as f32;
        a.mul_add(1.0 - amount, b * amount).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// Borda usada quando o cursor não é bloco cheio.
#[derive(Debug, Clone, Copy)]
enum CursorBorder {
    /// Barra à esquerda.
    Left,
    /// Sublinhado embaixo.
    Bottom,
    /// Contorno completo.
    All,
}
