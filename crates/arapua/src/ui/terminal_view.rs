//! Desenho do grid do terminal.
//!
//! Recebe o snapshot (`terminal::Grid`) e pinta tudo num único `canvas`: fundos, seleção e cursor
//! como retângulos, texto como `ShapedLine` posicionado em `coluna × largura_da_célula`.
//!
//! A largura vem da fonte (medida em `cell_metrics`), não de chute: cada glifo é forçado a ocupar
//! exatamente uma célula com `shape_line(..., Some(largura))`. É o mesmo desenho do Zed
//! (`crates/terminal_view/src/terminal_element.rs`), e é o que mantém molduras de TUI alinhadas.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Bounds, FontStyle, FontWeight, Hsla, IntoElement, ParentElement, Pixels, Point, RenderImage,
    ShapedLine, SharedString, StrikethroughStyle, Styled, TextRun, UnderlineStyle, Window, canvas,
    div, fill, outline, point, px, rgb, size,
};

use terminal::{Cell, CellWidth, Cursor, Grid, ImageLayer, ImagePlacement};

use crate::theme::{self, Palette};
use crate::ui::box_draw::{self, Ret};
use crate::ui::terminal_images::TerminalImages;

/// Fonte do terminal com fallback para emoji/símbolos (sem isso o logo do pi vira quadrado).
pub fn fonte_terminal() -> gpui::Font {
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

/// Tamanho da célula em pixels, medido na fonte que desenha o terminal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellMetrics {
    /// Largura de uma coluna.
    pub width: f32,
    /// Altura de uma linha.
    pub height: f32,
}

impl CellMetrics {
    /// Métrica aproximada (0,6 em), usada até a primeira medição da fonte.
    #[must_use]
    pub fn estimate(font_size: f32) -> Self {
        Self {
            width: (font_size * 0.6).max(1.0),
            height: (font_size * theme::TERMINAL_LINE_RATIO).max(1.0),
        }
    }
}

/// Mede a célula na fonte do terminal. Sem isso a PTY e o desenho discordam das colunas.
pub fn cell_metrics(window: &mut Window, font_size: f32) -> CellMetrics {
    let fallback = CellMetrics::estimate(font_size);
    let text_system = window.text_system();
    let font_id = text_system.resolve_font(&fonte_terminal());

    let width = text_system
        .advance(font_id, px(font_size), 'm')
        .map_or(fallback.width, |advance| f32::from(advance.width));

    CellMetrics {
        width: width.max(1.0),
        ..fallback
    }
}

/// Tempo gasto no preparo e na pintura do canvas, em nanossegundos (só para a aba `dev`).
pub mod medida {
    use std::sync::atomic::AtomicU64;

    /// Tempo de `prepaint` acumulado no último quadro.
    pub static PREPAINT_NS: AtomicU64 = AtomicU64::new(0);
    /// Tempo de `paint` acumulado no último quadro.
    pub static PAINT_NS: AtomicU64 = AtomicU64::new(0);

    /// Soma o tempo de um passo e devolve se ele foi gasto.
    pub fn somar(alvo: &AtomicU64, inicio: std::time::Instant) {
        alvo.fetch_add(
            inicio.elapsed().as_nanos() as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
    }

    /// Lê e zera um contador.
    pub fn tirar(alvo: &AtomicU64) -> f32 {
        alvo.swap(0, std::sync::atomic::Ordering::Relaxed) as f32 / 1e6
    }
}

/// Desenha a grade inteira.
///
/// `focused` controla o cursor (terminal nativo some sem foco) e `blink_on` a pisca do app.
/// `images` é o cache de texturas das imagens do app (kitty gráfico), por aba.
#[allow(
    clippy::too_many_arguments,
    reason = "é o desenho do painel: grade, métrica, foco e imagens do mesmo quadro"
)]
pub fn terminal_view(
    palette: &Palette,
    grid: Grid,
    font_size: f32,
    cell: CellMetrics,
    focused: bool,
    blink_on: bool,
    selection: Option<(u16, u16, u16, u16)>,
    images: Rc<RefCell<TerminalImages>>,
    tab: u64,
) -> impl IntoElement {
    let palette = *palette;

    // A área do canvas é o painel inteiro: é dela que sai o número de colunas da PTY. O desenho
    // usa a métrica da célula (coluna × largura), não o layout do texto.
    div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .overflow_hidden()
        .p(px(theme::TERMINAL_PADDING))
        .bg(rgb(palette.terminal_bg))
        .child(
            canvas(
                move |bounds, window, _| {
                    let inicio = std::time::Instant::now();
                    let pintado = prepaint(
                        &palette, bounds, &grid, font_size, cell, focused, blink_on, selection,
                        &images, tab, window,
                    );
                    medida::somar(&medida::PREPAINT_NS, inicio);
                    pintado
                },
                move |_, painted, window, cx| {
                    let inicio = std::time::Instant::now();
                    paint(painted, px(cell.height), window, cx);
                    medida::somar(&medida::PAINT_NS, inicio);
                },
            )
            .size_full(),
        )
}

/// O que o quadro tem para pintar, já posicionado.
struct TerminalPaint {
    /// Fundos, seleção e cursor em bloco (antes do texto).
    quads: Vec<(Bounds<Pixels>, Hsla)>,
    /// Traços de moldura e bloco, pintados sobre os fundos e antes do texto.
    glifos: Vec<(Bounds<Pixels>, Hsla)>,
    /// Trechos de texto na posição da coluna.
    lines: Vec<(Point<Pixels>, ShapedLine)>,
    /// Barra, sublinhado e contorno do cursor (por cima do texto).
    overlays: Vec<gpui::PaintQuad>,
    /// Imagens do app (kitty gráfico), com a camada em que entram.
    images: Vec<(Bounds<Pixels>, Arc<RenderImage>, ImageLayer)>,
}

/// Estilo de um trecho de células.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RunStyle {
    color: Hsla,
    bold: bool,
    italic: bool,
    underline: terminal::Underline,
    strikethrough: bool,
}

/// Trecho contíguo de células com o mesmo estilo, ainda sem forma.
struct Run {
    /// Coluna da primeira célula.
    start: u16,
    /// Texto acumulado.
    text: String,
    /// Estilo do trecho.
    style: RunStyle,
}

impl Run {
    fn new(default_color: Hsla) -> Self {
        Self {
            start: 0,
            text: String::new(),
            style: RunStyle {
                color: default_color,
                bold: false,
                italic: false,
                underline: terminal::Underline::None,
                strikethrough: false,
            },
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "é o passo de pintura, com o estado do quadro"
)]
fn prepaint(
    palette: &Palette,
    bounds: Bounds<Pixels>,
    grid: &Grid,
    font_size: f32,
    cell: CellMetrics,
    focused: bool,
    blink_on: bool,
    selection: Option<(u16, u16, u16, u16)>,
    images: &Rc<RefCell<TerminalImages>>,
    tab: u64,
    window: &mut Window,
) -> TerminalPaint {
    let cell_width = px(cell.width);
    let cell_height = px(cell.height);
    let font = fonte_terminal();
    let cursor = grid
        .cursor
        .filter(|cursor| focused && !(cursor.blinking && !blink_on));

    let mut paint = TerminalPaint {
        quads: Vec::new(),
        glifos: Vec::new(),
        lines: Vec::new(),
        overlays: Vec::new(),
        images: Vec::new(),
    };

    // Imagens do app (kitty gráfico): a textura sai do cache por geração; a posição, da célula.
    // `row` negativa (imagem que rolou para cima) é cortada pelo `overflow_hidden` do painel.
    if !grid.images.is_empty() {
        let mut cache = images.borrow_mut();
        for placement in &grid.images {
            let Some(textura) = cache.texture(tab, placement, window) else {
                continue;
            };
            let origin = image_origin(bounds, placement, cell_width, cell_height);
            paint.images.push((
                Bounds::new(
                    origin,
                    size(px(placement.width as f32), px(placement.height as f32)),
                ),
                textura,
                placement.layer,
            ));
        }
    }

    for (y, line) in grid.lines.iter().enumerate() {
        let y = y as u16;
        let row_origin = point(
            bounds.origin.x,
            bounds.origin.y + cell_height * f32::from(y),
        );
        let cursor_here = cursor.filter(|cursor| cursor.y == y);
        let selected = selection
            .filter(|(start, _, end, _)| y >= *start && y <= *end)
            .map(|(start, start_col, end, end_col)| {
                let (from, to) = if y == start {
                    (start_col, if y == end { end_col } else { grid.cols })
                } else if y == end {
                    (0, end_col)
                } else {
                    (0, grid.cols)
                };
                (from, to)
            });

        // Fim útil da linha: não desenha célula vazia sobrando, mas o cursor e a seleção contam.
        let mut end = line.len();
        while end > 0 {
            let cell = &line[end - 1];
            let col = (end - 1) as u16;
            let visible = !cell.text.is_empty()
                || cell.bg.is_some()
                || cursor_here.is_some_and(|cursor| cursor.x == col)
                || selected.is_some_and(|(from, to)| col >= from && col <= to);
            if visible {
                break;
            }
            end -= 1;
        }

        let mut run = Run::new(hsla(palette.terminal_fg));
        let mut background: Option<(u16, u16, Hsla)> = None;

        for (col, cell) in line.iter().take(end).enumerate() {
            let col = col as u16;
            let under_cursor = cursor_here.is_some_and(|cursor| cursor.x == col);
            let bit = selected.is_some_and(|(from, to)| col >= from && col <= to);

            let style = cell_style(palette, cell, under_cursor, cursor_here, bit, blink_on);

            // Fundo da célula, emendando células vizinhas da mesma cor num retângulo só.
            match (style.background, background) {
                (Some(color), Some((start, len, current))) if current == color => {
                    background = Some((start, len + 1, current));
                }
                (Some(color), Some((start, len, current))) => {
                    paint.quads.push((
                        cell_rect(row_origin, start, len, cell_width, cell_height),
                        current,
                    ));
                    background = Some((col, 1, color));
                }
                (Some(color), None) => background = Some((col, 1, color)),
                (None, Some((start, len, current))) => {
                    paint.quads.push((
                        cell_rect(row_origin, start, len, cell_width, cell_height),
                        current,
                    ));
                    background = None;
                }
                (None, None) => {}
            }

            // Sombreado (`░▒▓`) é a célula inteira com alfa, no lugar do glifo.
            if let Some(alfa) = sombra_da_celula(cell) {
                flush_run(
                    &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
                );
                paint.glifos.push((
                    cell_rect(row_origin, col, 1, cell_width, cell_height),
                    style.run.color.opacity(alfa),
                ));
                continue;
            }

            // Moldura e bloco têm desenho próprio: saem do texto e viram retângulos na célula
            // inteira (é o que emenda a linha entre uma linha de texto e a seguinte).
            if let Some(tracos) = molduras_da_celula(cell, cell_width, cell_height) {
                flush_run(
                    &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
                );
                let color = style.run.color;
                for traco in tracos {
                    paint.glifos.push((
                        Bounds::new(
                            point(
                                row_origin.x + cell_width * (f32::from(col) + traco.0),
                                row_origin.y + cell_height * traco.1,
                            ),
                            size(cell_width * traco.2, cell_height * traco.3),
                        ),
                        color,
                    ));
                }
                continue;
            }

            // Célula de continuação de glifo largo não desenha nada (o glifo invade as 2 colunas).
            if cell.width == CellWidth::Spacer {
                flush_run(
                    &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
                );
                continue;
            }

            // Glifo largo ou combinante fica sozinho no seu `shape_line`: assim não desloca os
            // vizinhos, que continuam na coluna exata.
            let solo = cell.width == CellWidth::Wide || cell.text.chars().count() > 1;

            if run.text.is_empty() {
                run.start = col;
                run.style = style.run;
            } else if solo || run.style != style.run {
                flush_run(
                    &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
                );
                run.start = col;
                run.style = style.run;
            }

            let text = if cell.text.is_empty() {
                " "
            } else {
                cell.text.as_str()
            };
            run.text.push_str(text);

            if solo {
                flush_run(
                    &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
                );
            }
        }

        flush_run(
            &mut run, &mut paint, row_origin, font_size, cell_width, &font, window,
        );

        if let Some((start, len, color)) = background {
            paint.quads.push((
                cell_rect(row_origin, start, len, cell_width, cell_height),
                color,
            ));
        }

        if let Some(cursor_here) = cursor_here {
            push_cursor(
                palette,
                &mut paint,
                cursor_here,
                row_origin,
                cell_width,
                cell_height,
            );
        }
    }

    paint
}

/// Traços de moldura/bloco de uma célula, em fração da célula (vazio para texto comum).
///
/// Sombreado (`░▒▓`) não é traço: é a célula inteira com alfa, então vira um retângulo só.
fn molduras_da_celula(cell: &Cell, cell_width: Pixels, cell_height: Pixels) -> Option<Vec<Ret>> {
    let c = caractere_unico(cell)?;
    let traco = px(theme::TERMINAL_LINE_THICKNESS);
    let tx = f32::from(traco) / f32::from(cell_width);
    let ty = f32::from(traco) / f32::from(cell_height);

    box_draw::molduras(c, tx, ty)
}

/// Opacidade de um bloco de sombreado (`░▒▓`), se a célula for um.
fn sombra_da_celula(cell: &Cell) -> Option<f32> {
    box_draw::sombra(caractere_unico(cell)?)
}

/// O caractere da célula, se ela tiver exatamente um (glifo largo/combinante não conta).
fn caractere_unico(cell: &Cell) -> Option<char> {
    let mut chars = cell.text.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}

#[allow(
    clippy::too_many_arguments,
    reason = "é o passo de pintura, com o estado do quadro"
)]
fn paint(paint: TerminalPaint, line_height: Pixels, window: &mut Window, cx: &mut gpui::App) {
    let TerminalPaint {
        quads,
        glifos,
        lines,
        overlays,
        images,
    } = paint;

    paint_images(&images, ImageLayer::BelowBg, window);

    for (bounds, color) in quads {
        window.paint_quad(fill(bounds, color));
    }

    paint_images(&images, ImageLayer::BelowText, window);

    for (bounds, color) in glifos {
        window.paint_quad(fill(bounds, color));
    }

    for (origin, line) in lines {
        line.paint(origin, line_height, window, cx).ok();
    }

    paint_images(&images, ImageLayer::AboveText, window);

    for quad in overlays {
        window.paint_quad(quad);
    }
}

/// Pinta as imagens de uma camada (o protocolo kitty tem três, pelo `z` do app).
fn paint_images(
    images: &[(Bounds<Pixels>, Arc<RenderImage>, ImageLayer)],
    layer: ImageLayer,
    window: &mut Window,
) {
    for (bounds, image, camada) in images {
        if *camada == layer {
            // Textura que não sobe não derruba o quadro: a grade continua desenhada.
            window
                .paint_image(
                    *bounds,
                    gpui::Corners::default(),
                    Arc::clone(image),
                    0,
                    false,
                )
                .ok();
        }
    }
}

/// Canto superior esquerdo da imagem: a célula em que o app a colocou mais o deslocamento
/// dentro dela (placeholder unicode centraliza a imagem nos seus células).
fn image_origin(
    bounds: Bounds<Pixels>,
    placement: &ImagePlacement,
    cell_width: Pixels,
    cell_height: Pixels,
) -> Point<Pixels> {
    point(
        bounds.origin.x + cell_width * placement.col as f32 + px(placement.offset_x as f32),
        bounds.origin.y + cell_height * placement.row as f32 + px(placement.offset_y as f32),
    )
}

/// Estilo resolvido de uma célula: cores e atributos prontos para pintar.
struct CellStyle {
    run: RunStyle,
    background: Option<Hsla>,
}

/// Resolve a célula (SGR + seleção + cursor) no que vai para a tela.
fn cell_style(
    palette: &Palette,
    cell: &Cell,
    under_cursor: bool,
    cursor: Option<Cursor>,
    selected: bool,
    blink_on: bool,
) -> CellStyle {
    let fg = cell.fg.map_or(palette.terminal_fg, terminal::Rgb::hex);
    let bg = cell
        .bg
        .map(terminal::Rgb::hex)
        .unwrap_or(palette.terminal_bg);

    // Inversão (SGR 7) troca as duas cores.
    let (mut color, mut background) = if cell.attrs.inverse {
        (bg, Some(fg))
    } else {
        (fg, cell.bg.map(terminal::Rgb::hex))
    };

    if cell.attrs.faint {
        color = blend(color, bg, 0.5);
    }

    if cell.attrs.invisible {
        color = background.unwrap_or(bg);
    }

    // SGR 5 apaga o texto na fase escura do pisca (o fundo não pisca). Usa o mesmo relógio do
    // cursor, então não entra um segundo laço de quadro.
    if cell.attrs.blink && !blink_on {
        color = background.unwrap_or(bg);
    }

    if under_cursor && cursor.is_some_and(|cursor| cursor.shape == terminal::CursorShape::Block) {
        // O bloco inverte a célula; barra/sublinhado/contorno vão em `overlays`.
        color = palette.terminal_bg;
        background = Some(palette.terminal_cursor);
    } else if selected {
        background = Some(palette.selection_bg);
    }

    CellStyle {
        run: RunStyle {
            color: hsla(color),
            bold: cell.attrs.bold,
            italic: cell.attrs.italic,
            underline: cell.attrs.underline,
            strikethrough: cell.attrs.strikethrough,
        },
        background: background.map(hsla),
    }
}

/// Fecha o trecho atual em forma de texto pintável.
fn flush_run(
    run: &mut Run,
    paint: &mut TerminalPaint,
    row_origin: Point<Pixels>,
    font_size: f32,
    cell_width: Pixels,
    font: &gpui::Font,
    window: &mut Window,
) {
    if run.text.is_empty() {
        return;
    }

    let mut run_font = font.clone();
    if run.style.bold {
        run_font.weight = FontWeight::BOLD;
    }
    if run.style.italic {
        run_font.style = FontStyle::Italic;
    }

    let text_run = TextRun {
        len: run.text.len(),
        font: run_font,
        color: run.style.color,
        background_color: None,
        underline: (run.style.underline != terminal::Underline::None).then(|| UnderlineStyle {
            thickness: px(1.0),
            color: Some(run.style.color),
            // O GPUI só sabe reto e ondulado: duplo/pontilhado/tracejado saem retos (o SGR 4:x é
            // preservado no grid para quando o desenho acompanhar).
            wavy: run.style.underline == terminal::Underline::Curly,
        }),
        strikethrough: run.style.strikethrough.then(|| StrikethroughStyle {
            thickness: px(1.0),
            color: Some(run.style.color),
        }),
    };

    let text = SharedString::from(std::mem::take(&mut run.text));
    let shaped = window.text_system().shape_line(
        text,
        px(font_size),
        std::slice::from_ref(&text_run),
        Some(cell_width),
    );

    paint.lines.push((
        point(
            row_origin.x + cell_width * f32::from(run.start),
            row_origin.y,
        ),
        shaped,
    ));
}

/// Cursor cuja forma não é bloco cheio: barra, sublinhado ou contorno.
fn push_cursor(
    palette: &Palette,
    paint: &mut TerminalPaint,
    cursor: Cursor,
    row_origin: Point<Pixels>,
    cell_width: Pixels,
    cell_height: Pixels,
) {
    let origin = point(
        row_origin.x + cell_width * f32::from(cursor.x),
        row_origin.y,
    );
    let color = hsla(palette.terminal_cursor);

    match cursor.shape {
        terminal::CursorShape::Bar => paint
            .overlays
            .push(fill(Bounds::new(origin, size(px(2.0), cell_height)), color)),
        terminal::CursorShape::Underline => paint.overlays.push(fill(
            Bounds::new(
                point(origin.x, origin.y + cell_height - px(2.0)),
                size(cell_width, px(2.0)),
            ),
            color,
        )),
        // `outline` já é o retângulo vazado: contorno de 1 px.
        terminal::CursorShape::Hollow => paint.overlays.push(outline(
            Bounds::new(origin, size(cell_width, cell_height)),
            color,
            gpui::BorderStyle::Solid,
        )),
        terminal::CursorShape::Block => {}
    }
}

/// Retângulo de `len` células a partir da coluna `col`, dentro da linha.
fn cell_rect(
    row_origin: Point<Pixels>,
    col: u16,
    len: u16,
    cell_width: Pixels,
    cell_height: Pixels,
) -> Bounds<Pixels> {
    Bounds::new(
        point(row_origin.x + cell_width * f32::from(col), row_origin.y),
        size(cell_width * f32::from(len), cell_height),
    )
}

/// Cor hex do tema em `Hsla`.
fn hsla(hex: u32) -> Hsla {
    rgb(hex).into()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_do_dim_fica_no_meio() {
        // Preto para branco, 50%: cinza médio.
        assert_eq!(blend(0x000000, 0xffffff, 0.5), 0x808080);
    }

    #[test]
    fn mistura_zero_mantem_a_cor() {
        assert_eq!(blend(0x112233, 0xffffff, 0.0), 0x112233);
    }

    #[test]
    fn blink_apaga_o_texto_e_nao_o_fundo() {
        let palette = Palette::DARK;
        let celula = Cell {
            text: "X".to_owned(),
            width: terminal::CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs: terminal::Attributes {
                blink: true,
                ..terminal::Attributes::default()
            },
        };

        let acesso = cell_style(&palette, &celula, false, None, false, true);
        let apagado = cell_style(&palette, &celula, false, None, false, false);

        assert_eq!(acesso.run.color, hsla(palette.terminal_fg));
        assert_eq!(apagado.run.color, hsla(palette.terminal_bg));
        assert_eq!(apagado.background, None, "o fundo não pisca");
    }

    #[test]
    fn metrica_de_emergencia_segue_o_ratio_do_tema() {
        let cell = CellMetrics::estimate(10.0);
        assert_eq!(cell.width, 6.0);
        assert!((cell.height - 10.0 * theme::TERMINAL_LINE_RATIO).abs() < f32::EPSILON);
    }
}
