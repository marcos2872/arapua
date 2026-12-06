//! Desenho do grid do terminal.
//!
//! Recebe um snapshot (`terminal::Grid`) e devolve a grade em monoespaçado, agrupando células
//! vizinhas de mesma cor num único span (uma linha de 80 colunas vira poucos elementos).

use gpui::{Div, IntoElement, ParentElement, SharedString, Styled, div, px, rgb};

use terminal::{Attributes, Cell, Grid};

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
pub fn terminal_view(grid: &Grid, font_size: f32, focused: bool) -> impl IntoElement {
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
            attrs: cell.attrs,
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
    attrs: Attributes,
    cursor: bool,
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

    if style.cursor {
        fg = theme::TERMINAL_BG;
        bg = Some(theme::TERMINAL_CURSOR);
    }

    let mut span = div()
        .text_color(rgb(fg))
        .child(SharedString::from(text.to_owned()));

    if let Some(bg) = bg {
        span = span.bg(rgb(bg));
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
