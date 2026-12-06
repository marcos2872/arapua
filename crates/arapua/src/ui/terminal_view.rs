//! Desenho do grid do terminal.
//!
//! Recebe um snapshot (`terminal::Grid`) e devolve a grade em monoespaçado, agrupando células
//! vizinhas de mesma cor num único span (uma linha de 80 colunas vira poucos elementos).

use gpui::{Div, IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use terminal::{Cell, Grid};

use crate::theme;

/// Desenha a grade inteira. `focused` controla o bloco do cursor (terminal nativo some sem foco).
pub fn terminal_view(grid: &Grid, font_size: f32, focused: bool) -> impl IntoElement {
    let mut view = div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .p(px(theme::TERMINAL_PADDING))
        .font_family(theme::TERMINAL_FONTS[0])
        .text_size(px(font_size))
        .line_height(px(font_size * theme::TERMINAL_LINE_RATIO));

    for line in &grid.lines {
        view = view.child(line_view(line, font_size, focused));
    }

    view
}

fn line_view(cells: &[Cell], font_size: f32, focused: bool) -> Div {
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

    for cell in &cells[..end] {
        let style = Style {
            fg: cell.fg.map(terminal::Rgb::hex),
            bg: cell.bg.map(terminal::Rgb::hex),
            bold: cell.bold,
            cursor: cell.cursor && focused,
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
    bold: bool,
    cursor: bool,
}

fn span(text: &str, style: Style) -> impl IntoElement {
    // Célula do cursor desenha bloco invertido.
    let (fg, bg) = if style.cursor {
        (theme::TERMINAL_BG, Some(theme::TERMINAL_CURSOR))
    } else {
        (style.fg.unwrap_or(theme::TERMINAL_FG), style.bg)
    };

    let mut span = div()
        .text_color(rgb(fg))
        .child(SharedString::from(text.to_owned()));

    if let Some(bg) = bg {
        span = span.bg(rgb(bg));
    }

    if style.bold {
        span = span.font_weight(gpui::FontWeight::BOLD);
    }

    span
}
