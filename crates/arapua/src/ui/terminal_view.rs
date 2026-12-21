//! Desenho do grid do terminal.
//!
//! Recebe o snapshot (`terminal::Grid`) e pinta tudo num único `canvas`: fundos, seleção e cursor
//! como retângulos, texto como `ShapedLine` posicionado em `coluna × largura_da_célula`.
//!
//! A largura vem da fonte (medida em `cell_metrics`), não de chute: cada glifo é forçado a ocupar
//! exatamente uma célula com `shape_line(..., Some(largura))`. É o mesmo desenho do Zed
//! (`crates/terminal_view/src/terminal_element.rs`), e é o que mantém molduras de TUI alinhadas.

use std::cell::RefCell;
use std::collections::HashMap;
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
///
/// A fonte é a mesma a vida toda: montar o `Font` (com o vetor de fallbacks) a cada quadro custava
/// alocação e o hash da família em cada `resolve_font` do `shape_line`.
pub fn fonte_terminal(familia: &str) -> gpui::Font {
    thread_local! {
        static FONTE: RefCell<Option<(String, gpui::Font)>> = const { RefCell::new(None) };
    }

    FONTE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((guardada, fonte)) = cache.as_ref()
            && guardada == familia
        {
            return fonte.clone();
        }
        let fonte = montar_fonte(familia);
        *cache = Some((familia.to_owned(), fonte.clone()));
        fonte
    })
}

fn montar_fonte(familia: &str) -> gpui::Font {
    gpui::Font {
        family: familia.to_owned().into(),
        fallbacks: Some(gpui::FontFallbacks::from_fonts(
            theme::TERMINAL_FONT_FALLBACKS
                .iter()
                .filter(|fonte| **fonte != familia)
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
pub fn cell_metrics(window: &mut Window, font_size: f32, familia: &str) -> CellMetrics {
    let fallback = CellMetrics::estimate(font_size);
    let text_system = window.text_system();
    let font_id = text_system.resolve_font(&fonte_terminal(familia));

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
/// `images` é o cache de texturas das imagens do app (kitty gráfico), por aba; `desenhos` é o
/// desenho pronto de cada linha (o que evita re-shapear a tela inteira a cada quadro).
#[allow(
    clippy::too_many_arguments,
    reason = "é o desenho do painel: grade, métrica, foco, imagens e cache de linha do mesmo quadro"
)]
pub fn terminal_view(
    palette: &Palette,
    grid: Grid,
    font_size: f32,
    cell: CellMetrics,
    focused: bool,
    blink_on: bool,
    images: Rc<RefCell<TerminalImages>>,
    desenhos: Rc<RefCell<CacheDeLinhas>>,
    tab: u64,
    font_family: &str,
) -> impl IntoElement {
    let font_family = font_family.to_owned();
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
                        &palette,
                        bounds,
                        &grid,
                        font_size,
                        cell,
                        focused,
                        blink_on,
                        &images,
                        &desenhos,
                        tab,
                        &font_family,
                        window,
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
    /// Trechos de texto na posição da coluna (o trecho é compartilhado com o cache da linha).
    lines: Vec<(Point<Pixels>, Rc<ShapedLine>)>,
    /// Barra, sublinhado e contorno do cursor (por cima do texto).
    overlays: Vec<gpui::PaintQuad>,
    /// Imagens do app (kitty gráfico), com a camada em que entram.
    images: Vec<(Bounds<Pixels>, Arc<RenderImage>, ImageLayer)>,
}

impl TerminalPaint {
    /// Quadro vazio, com espaço para o que uma tela costuma ter (evita crescer todo frame).
    fn novo(rows: usize) -> Self {
        Self {
            quads: Vec::with_capacity(rows),
            glifos: Vec::with_capacity(rows / 4),
            lines: Vec::with_capacity(rows),
            overlays: Vec::with_capacity(1),
            images: Vec::with_capacity(1),
        }
    }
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

/// Desenho pronto de uma linha, em coordenadas relativas à origem dela.
///
/// `Screen::grid` entrega cada linha num `Rc` que só muda quando a linha muda. Guardar o desenho
/// pronto evita, no quadro de quem está parado (digitação, `vim`, pisca do cursor), montar trechos
/// e re-shapear a tela inteira: só as linhas que mudaram são refeitas.
#[derive(Debug, Default)]
struct LinhaPintada {
    /// Linha que gerou este desenho. Manter o `Rc` vivo é o que impede o ponteiro comparado em
    /// [`LinhaPintada::bate`] de ser reciclado por outra linha.
    linha: Option<Rc<Vec<Cell>>>,
    /// Seleção nesta linha: `(da coluna, até a coluna)`.
    selecao: Option<(u16, u16)>,
    /// Cursor nesta linha: coluna e forma.
    cursor: Option<(u16, terminal::CursorShape)>,
    /// A linha tem célula com SGR 5 (pisca)?
    pisca: bool,
    /// Fase da pisca em que o desenho foi feito (só importa quando `pisca`).
    fase: bool,
    /// Fundos, seleção e cursor em bloco.
    quads: Vec<(Ret, Hsla)>,
    /// Traços de moldura e bloco.
    glifos: Vec<(Ret, Hsla)>,
    /// Trechos de texto: `(x relativo à linha, trecho já em forma)`.
    trechos: Vec<(f32, Rc<ShapedLine>)>,
    /// Barra, sublinhado ou contorno do cursor (bloco cheio vai em `quads`).
    sobreposicao: Option<Sobreposicao>,
    /// Buffer dos traços de moldura, reaproveitado entre células e entre montagens.
    tracos: Vec<Ret>,
}

/// Cursor com forma que não é bloco cheio.
#[derive(Debug, Clone, Copy)]
enum Sobreposicao {
    /// Barra ou sublinhado.
    Cheia(Ret, Hsla),
    /// Contorno.
    Contorno(Ret, Hsla),
}

/// Estado que vale para a grade inteira: mudou um campo, o cache todo cai.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EstadoDoQuadro {
    cols: u16,
    font_size: u32,
    cell_width: u32,
    cell_height: u32,
    fonte: u64,
    fundo: u32,
    frente: u32,
    cursor: u32,
    selecao: u32,
}

/// Assinatura da família de fonte (FNV-1a): trocar a fonte com a mesma métrica também invalida
/// as linhas já moldadas.
fn assinatura_da_fonte(familia: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in familia.bytes() {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// O que o desenho precisa saber do quadro, além da grade.
struct Quadro<'a> {
    palette: &'a Palette,
    font_size: f32,
    cell: CellMetrics,
    font: gpui::Font,
    fonte: u64,
    cursor: Option<Cursor>,
    selecao: Option<(u16, u16, u16, u16)>,
    blink_on: bool,
}

impl Quadro<'_> {
    /// Assinatura do que muda a grade inteira (fonte, métrica, paleta, colunas).
    fn estado(&self, grid: &Grid) -> EstadoDoQuadro {
        EstadoDoQuadro {
            cols: grid.cols,
            font_size: self.font_size.to_bits(),
            cell_width: self.cell.width.to_bits(),
            cell_height: self.cell.height.to_bits(),
            fonte: self.fonte,
            fundo: self.palette.terminal_bg,
            frente: self.palette.terminal_fg,
            cursor: self.palette.terminal_cursor,
            selecao: self.palette.selection_bg,
        }
    }

    /// Trecho da seleção que cai nesta linha, se a linha estiver dentro dela.
    fn selecao_da_linha(&self, y: u16, cols: u16) -> Option<(u16, u16)> {
        self.selecao
            .filter(|(start, _, end, _)| y >= *start && y <= *end)
            .map(|(start, start_col, end, end_col)| {
                if y == start {
                    (start_col, if y == end { end_col } else { cols })
                } else if y == end {
                    (0, end_col)
                } else {
                    (0, cols)
                }
            })
    }
}

/// Cache do desenho por linha, por aba.
///
/// Chave: a linha (comparada por ponteiro) + seleção, cursor e fase de pisca que caem nela. É o
/// que mantém o quadro parado em ~0,5 ms de prepaint em vez de re-montar a tela toda.
#[derive(Debug, Default)]
pub struct CacheDeLinhas {
    abas: HashMap<u64, Aba>,
}

/// O desenho de uma aba: o estado do quadro e o desenho de cada linha.
#[derive(Debug, Default)]
struct Aba {
    estado: EstadoDoQuadro,
    linhas: Vec<LinhaPintada>,
}

impl CacheDeLinhas {
    /// Handle compartilhado com o `Root` (o `canvas` do GPUI exige um `'static`).
    pub fn shared() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::default()))
    }

    /// Larga o desenho das abas que não existem mais (aba fechada).
    pub fn podar(&mut self, vivo: impl Fn(u64) -> bool) {
        self.abas.retain(|aba, _| vivo(*aba));
    }

    /// Preenche `paint` com a grade inteira, montando só as linhas que mudaram.
    fn pintar(
        &mut self,
        tab: u64,
        bounds: Bounds<Pixels>,
        grid: &Grid,
        quadro: &Quadro,
        paint: &mut TerminalPaint,
        window: &mut Window,
    ) {
        let estado = quadro.estado(grid);
        let aba = self.abas.entry(tab).or_default();
        if aba.estado != estado {
            aba.estado = estado;
            aba.linhas.clear();
        }
        aba.linhas
            .resize_with(grid.lines.len(), LinhaPintada::default);

        let cell_height = px(quadro.cell.height);

        for (y, linha) in grid.lines.iter().enumerate() {
            let y = y as u16;
            let selecao = quadro.selecao_da_linha(y, grid.cols);
            let cursor = quadro
                .cursor
                .filter(|cursor| cursor.y == y)
                .map(|cursor| (cursor.x, cursor.shape));

            let pintada = &mut aba.linhas[usize::from(y)];
            if !pintada.bate(linha, selecao, cursor, quadro.blink_on) {
                pintada.montar(linha, selecao, cursor, quadro, window);
            }

            let origem = point(
                bounds.origin.x,
                bounds.origin.y + cell_height * f32::from(y),
            );
            pintada.transferir(paint, origem);
        }
    }
}

impl LinhaPintada {
    /// O desenho guardado ainda vale para esta linha, com esta seleção, cursor e fase de pisca?
    fn bate(
        &self,
        linha: &Rc<Vec<Cell>>,
        selecao: Option<(u16, u16)>,
        cursor: Option<(u16, terminal::CursorShape)>,
        blink_on: bool,
    ) -> bool {
        self.linha
            .as_ref()
            .is_some_and(|guardada| Rc::ptr_eq(guardada, linha))
            && self.selecao == selecao
            && self.cursor == cursor
            // Só a linha que tem célula piscante é que depende da fase.
            && (!self.pisca || self.fase == blink_on)
    }

    /// (Re)monta o desenho da linha. Os `Vec` são reaproveitados: refazer uma linha não aloca.
    fn montar(
        &mut self,
        linha: &Rc<Vec<Cell>>,
        selecao: Option<(u16, u16)>,
        cursor: Option<(u16, terminal::CursorShape)>,
        quadro: &Quadro,
        window: &mut Window,
    ) {
        self.linha = Some(Rc::clone(linha));
        self.selecao = selecao;
        self.cursor = cursor;
        self.fase = quadro.blink_on;
        self.pisca = false;
        self.quads.clear();
        self.glifos.clear();
        self.trechos.clear();
        self.sobreposicao = None;

        let palette = quadro.palette;
        let cell_width = px(quadro.cell.width);
        let cell_height = px(quadro.cell.height);
        let bloco = cursor.is_some_and(|(_, shape)| shape == terminal::CursorShape::Block);

        // Fim útil da linha: não desenha célula vazia sobrando, mas o cursor e a seleção contam.
        let mut end = linha.len();
        while end > 0 {
            let cell = &linha[end - 1];
            let col = (end - 1) as u16;
            let visible = !cell.text.is_empty()
                || cell.bg.is_some()
                || cursor.is_some_and(|(x, _)| x == col)
                || selecao.is_some_and(|(from, to)| col >= from && col <= to);
            if visible {
                break;
            }
            end -= 1;
        }

        let mut run = Run::new(hsla(palette.terminal_fg));
        let mut background: Option<(u16, u16, Hsla)> = None;

        for (col, cell) in linha.iter().take(end).enumerate() {
            let col = col as u16;
            let under_cursor = cursor.is_some_and(|(x, _)| x == col);
            let bit = selecao.is_some_and(|(from, to)| col >= from && col <= to);

            let style = cell_style(palette, cell, under_cursor, bloco, bit, quadro.blink_on);
            self.pisca |= cell.attrs.blink;

            // Fundo da célula, emendando células vizinhas da mesma cor num retângulo só.
            match (style.background, background) {
                (Some(color), Some((start, len, current))) if current == color => {
                    background = Some((start, len + 1, current));
                }
                (Some(color), Some((start, len, current))) => {
                    self.quads
                        .push((cell_rect(start, len, cell_width, cell_height), current));
                    background = Some((col, 1, color));
                }
                (Some(color), None) => background = Some((col, 1, color)),
                (None, Some((start, len, current))) => {
                    self.quads
                        .push((cell_rect(start, len, cell_width, cell_height), current));
                    background = None;
                }
                (None, None) => {}
            }

            // Sombreado (`░▒▓`) é a célula inteira com alfa, no lugar do glifo.
            if let Some(alfa) = sombra_da_celula(cell) {
                flush_run(
                    &mut run,
                    &mut self.trechos,
                    quadro.font_size,
                    cell_width,
                    &quadro.font,
                    window,
                );
                self.glifos.push((
                    cell_rect(col, 1, cell_width, cell_height),
                    style.run.color.opacity(alfa),
                ));
                continue;
            }

            // Moldura e bloco têm desenho próprio: saem do texto e viram retângulos na célula
            // inteira (é o que emenda a linha entre uma linha de texto e a seguinte).
            self.tracos.clear();
            if molduras_da_celula(cell, cell_width, cell_height, &mut self.tracos) {
                flush_run(
                    &mut run,
                    &mut self.trechos,
                    quadro.font_size,
                    cell_width,
                    &quadro.font,
                    window,
                );
                let color = style.run.color;
                for &(x, y, w, h) in &self.tracos {
                    self.glifos.push((
                        (
                            f32::from(cell_width) * (f32::from(col) + x),
                            f32::from(cell_height) * y,
                            f32::from(cell_width) * w,
                            f32::from(cell_height) * h,
                        ),
                        color,
                    ));
                }
                continue;
            }

            // Célula de continuação de glifo largo não desenha nada (o glifo invade as 2 colunas).
            if cell.width == CellWidth::Spacer {
                flush_run(
                    &mut run,
                    &mut self.trechos,
                    quadro.font_size,
                    cell_width,
                    &quadro.font,
                    window,
                );
                continue;
            }

            // Glifo largo ou combinante fica sozinho no seu `shape_line`: assim não desloca os
            // vizinhos, que continuam na coluna exata.
            let solo = cell.width == CellWidth::Wide || cell.text.is_cluster();

            if run.text.is_empty() {
                run.start = col;
                run.style = style.run;
            } else if solo || run.style != style.run {
                flush_run(
                    &mut run,
                    &mut self.trechos,
                    quadro.font_size,
                    cell_width,
                    &quadro.font,
                    window,
                );
                run.start = col;
                run.style = style.run;
            }

            if cell.text.is_empty() {
                run.text.push(' ');
            } else {
                cell.text.push_to(&mut run.text);
            }

            if solo {
                flush_run(
                    &mut run,
                    &mut self.trechos,
                    quadro.font_size,
                    cell_width,
                    &quadro.font,
                    window,
                );
            }
        }

        flush_run(
            &mut run,
            &mut self.trechos,
            quadro.font_size,
            cell_width,
            &quadro.font,
            window,
        );

        if let Some((start, len, color)) = background {
            self.quads
                .push((cell_rect(start, len, cell_width, cell_height), color));
        }

        if let Some((x, shape)) = cursor {
            self.sobreposicao = cursor_sobreposicao(palette, x, shape, cell_width, cell_height);
        }
    }

    /// Passa o desenho para o quadro, somando a origem da linha.
    fn transferir(&self, paint: &mut TerminalPaint, origem: Point<Pixels>) {
        for (ret, color) in &self.quads {
            paint.quads.push((deslocar(origem, *ret), *color));
        }
        for (ret, color) in &self.glifos {
            paint.glifos.push((deslocar(origem, *ret), *color));
        }
        for (x, trecho) in &self.trechos {
            paint
                .lines
                .push((point(origem.x + px(*x), origem.y), Rc::clone(trecho)));
        }
        if let Some(sobreposicao) = self.sobreposicao {
            paint.overlays.push(match sobreposicao {
                Sobreposicao::Cheia(ret, color) => fill(deslocar(origem, ret), color),
                Sobreposicao::Contorno(ret, color) => {
                    outline(deslocar(origem, ret), color, gpui::BorderStyle::Solid)
                }
            });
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
    images: &Rc<RefCell<TerminalImages>>,
    desenhos: &Rc<RefCell<CacheDeLinhas>>,
    tab: u64,
    font_family: &str,
    window: &mut Window,
) -> TerminalPaint {
    let cell_width = px(cell.width);
    let cell_height = px(cell.height);
    let mut paint = TerminalPaint::novo(grid.lines.len());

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

    let quadro = Quadro {
        palette,
        font_size,
        cell,
        font: fonte_terminal(font_family),
        fonte: assinatura_da_fonte(font_family),
        cursor: grid
            .cursor
            .filter(|cursor| focused && !(cursor.blinking && !blink_on)),
        // A seleção vem no snapshot da grade, já presa ao texto pelo emulador.
        selecao: grid.selection,
        blink_on,
    };

    desenhos
        .borrow_mut()
        .pintar(tab, bounds, grid, &quadro, &mut paint, window);

    // Destaques da busca ativa: por cima do texto, com o match atual contornado.
    for hit in &grid.search {
        let ret: Ret = (
            f32::from(cell_width) * f32::from(hit.start),
            f32::from(cell_height) * f32::from(hit.row),
            f32::from(cell_width) * f32::from(hit.end.saturating_sub(hit.start).saturating_add(1)),
            f32::from(cell_height),
        );
        let area = Bounds::new(
            point(bounds.origin.x + px(ret.0), bounds.origin.y + px(ret.1)),
            size(px(ret.2), px(ret.3)),
        );
        let cor = hsla(palette.accent);
        if hit.current {
            paint.overlays.push(fill(area, cor.opacity(0.30)));
            paint
                .overlays
                .push(outline(area, cor, gpui::BorderStyle::Solid));
        } else {
            paint.overlays.push(fill(area, cor.opacity(0.16)));
        }
    }

    paint
}

/// Traços de moldura/bloco de uma célula, em fração da célula (`false` = texto comum).
///
/// Sombreado (`░▒▓`) não é traço: é a célula inteira com alfa, então vira um retângulo só.
fn molduras_da_celula(
    cell: &Cell,
    cell_width: Pixels,
    cell_height: Pixels,
    saida: &mut Vec<Ret>,
) -> bool {
    let Some(c) = cell.text.single() else {
        return false;
    };
    let traco = px(theme::TERMINAL_LINE_THICKNESS);
    let tx = f32::from(traco) / f32::from(cell_width);
    let ty = f32::from(traco) / f32::from(cell_height);

    box_draw::molduras(c, tx, ty, saida)
}

/// Opacidade de um bloco de sombreado (`░▒▓`), se a célula for um.
fn sombra_da_celula(cell: &Cell) -> Option<f32> {
    box_draw::sombra(cell.text.single()?)
}

/// Retângulo de `len` células a partir da coluna `col`, em coordenadas da linha.
fn cell_rect(col: u16, len: u16, cell_width: Pixels, cell_height: Pixels) -> Ret {
    (
        f32::from(cell_width) * f32::from(col),
        0.0,
        f32::from(cell_width) * f32::from(len),
        f32::from(cell_height),
    )
}

/// Retângulo relativo levado para a posição da linha no painel.
fn deslocar(origem: Point<Pixels>, (x, y, w, h): Ret) -> Bounds<Pixels> {
    Bounds::new(
        point(origem.x + px(x), origem.y + px(y)),
        size(px(w), px(h)),
    )
}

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
    bloco: bool,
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

    if cell.link.is_some() {
        color = palette.info;
    }

    if under_cursor && bloco {
        // O bloco inverte a célula; barra/sublinhado/contorno vão em `overlays`.
        color = palette.terminal_bg;
        background = Some(palette.terminal_cursor);
    } else if selected {
        background = Some(palette.selection_bg);
    }

    let underline = if cell.link.is_some() && cell.attrs.underline == terminal::Underline::None {
        terminal::Underline::Single
    } else {
        cell.attrs.underline
    };

    CellStyle {
        run: RunStyle {
            color: hsla(color),
            bold: cell.attrs.bold,
            italic: cell.attrs.italic,
            underline,
            strikethrough: cell.attrs.strikethrough,
        },
        background: background.map(hsla),
    }
}

/// Fecha o trecho atual em forma de texto pintável, em coordenadas da linha.
fn flush_run(
    run: &mut Run,
    trechos: &mut Vec<(f32, Rc<ShapedLine>)>,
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

    trechos.push((
        f32::from(cell_width) * f32::from(run.start),
        Rc::new(shaped),
    ));
}

/// Cursor cuja forma não é bloco cheio: barra, sublinhado ou contorno (em coordenadas da linha).
fn cursor_sobreposicao(
    palette: &Palette,
    x: u16,
    shape: terminal::CursorShape,
    cell_width: Pixels,
    cell_height: Pixels,
) -> Option<Sobreposicao> {
    let coluna = f32::from(cell_width) * f32::from(x);
    let largura = f32::from(cell_width);
    let altura = f32::from(cell_height);
    let color = hsla(palette.terminal_cursor);

    match shape {
        terminal::CursorShape::Bar => Some(Sobreposicao::Cheia((coluna, 0.0, 2.0, altura), color)),
        terminal::CursorShape::Underline => Some(Sobreposicao::Cheia(
            (coluna, altura - 2.0, largura, 2.0),
            color,
        )),
        // `outline` já é o retângulo vazado: contorno de 1 px.
        terminal::CursorShape::Hollow => Some(Sobreposicao::Contorno(
            (coluna, 0.0, largura, altura),
            color,
        )),
        terminal::CursorShape::Block => None,
    }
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
            text: terminal::Glyph::Char('X'),
            width: terminal::CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs: terminal::Attributes {
                blink: true,
                ..terminal::Attributes::default()
            },
            link: None,
        };

        let acesso = cell_style(&palette, &celula, false, false, false, true);
        let apagado = cell_style(&palette, &celula, false, false, false, false);

        assert_eq!(acesso.run.color, hsla(palette.terminal_fg));
        assert_eq!(apagado.run.color, hsla(palette.terminal_bg));
        assert_eq!(apagado.background, None, "o fundo não pisca");
    }

    /// Célula com um caractere e nada mais.
    fn celula(c: char) -> Cell {
        Cell {
            text: terminal::Glyph::Char(c),
            width: terminal::CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs: terminal::Attributes::default(),
            link: None,
        }
    }

    #[test]
    fn cache_da_linha_so_remonta_o_que_mudou() {
        let linha: Rc<Vec<Cell>> = Rc::new(vec![celula('a')]);
        let outra: Rc<Vec<Cell>> = Rc::new(vec![celula('a')]);
        let mut pintada = LinhaPintada {
            linha: Some(Rc::clone(&linha)),
            fase: true,
            ..LinhaPintada::default()
        };

        // Mesma linha, mesma seleção e cursor: reaproveita o desenho.
        assert!(pintada.bate(&linha, None, None, true));
        // Seleção ou cursor nesta linha mudando: refaz.
        assert!(!pintada.bate(&linha, Some((0, 0)), None, true));
        assert!(!pintada.bate(&linha, None, Some((0, terminal::CursorShape::Block)), true));
        // Linha nova (ponteiro diferente) com o mesmo texto: refaz, não compara conteúdo.
        assert!(!pintada.bate(&outra, None, None, true));
        // Linha com célula piscante depende da fase da pisca.
        pintada.pisca = true;
        assert!(!pintada.bate(&linha, None, None, false));
        pintada.fase = false;
        assert!(pintada.bate(&linha, None, None, false));
    }

    #[test]
    fn metrica_de_emergencia_segue_o_ratio_do_tema() {
        let cell = CellMetrics::estimate(10.0);
        assert_eq!(cell.width, 6.0);
        assert!((cell.height - 10.0 * theme::TERMINAL_LINE_RATIO).abs() < f32::EPSILON);
    }

    #[test]
    fn assinatura_da_fonte_difere_por_familia() {
        assert_ne!(
            assinatura_da_fonte("JetBrainsMono Nerd Font"),
            assinatura_da_fonte("Fira Code")
        );
        assert_eq!(
            assinatura_da_fonte("JetBrainsMono Nerd Font"),
            assinatura_da_fonte("JetBrainsMono Nerd Font")
        );
    }
}
