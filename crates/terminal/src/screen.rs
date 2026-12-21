//! Tela do terminal: emulador `libghostty-vt` e snapshot para desenhar.
//!
//! O snapshot é incremental: o `RenderState` do Ghostty diz quais linhas mudaram desde o quadro
//! anterior e só essas são reconstruídas. Cada linha mora num `Rc`, então entregar o `Grid` para
//! a UI custa uma cópia de ponteiros, não de células.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ghostty_vt::{
    RenderState, Terminal, TerminalOptions, key,
    kitty::graphics::{ImageFormat, RustPngDecoder, set_png_decoder},
    mouse, paste,
    render::{
        CellIterator, ImageIterator, ImageLayer as RenderLayer, ImagePlacement as RenderPlacement,
        RowIterator, Snapshot,
    },
    screen::{CellWide, Screen as Tela, TrackedGridRef},
    search::{Scroll as SearchScroll, Search},
    selection::{FormatOptions, Selection},
    style::RgbColor,
    terminal::{Mode, ModeKind, Point, PointCoordinate, PointSpace},
};

use crate::anyhow_like::Result;

/// Quanto de imagem o emulador guarda por tela. É o mesmo limite do Ghostty (320 MB por tela):
/// com os 10 MB padrão da crate, um print 2059×1406 em RGBA (11,6 MB) é recusado.
const IMAGE_STORAGE_LIMIT: u64 = 320 * 1000 * 1000;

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
    /// Sublinhado (SGR 4) e o estilo dele (SGR 4:1..4:5).
    pub underline: Underline,
    /// Piscante (SGR 5).
    pub blink: bool,
    /// Invertido (SGR 7).
    pub inverse: bool,
    /// Invisível (SGR 8).
    pub invisible: bool,
    /// Riscado (SGR 9).
    pub strikethrough: bool,
}

/// Estilo do sublinhado (SGR 4:x) — o mesmo leque do Ghostty/kitty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Underline {
    /// Sem sublinhado.
    #[default]
    None,
    /// Reto (SGR 4).
    Single,
    /// Duplo (SGR 4:2).
    Double,
    /// Ondulado (SGR 4:3) — é o que o LSP do Neovim usa para erro.
    Curly,
    /// Pontilhado (SGR 4:4).
    Dotted,
    /// Tracejado (SGR 4:5).
    Dashed,
}

impl From<ghostty_vt::style::Underline> for Underline {
    fn from(estilo: ghostty_vt::style::Underline) -> Self {
        match estilo {
            ghostty_vt::style::Underline::None => Self::None,
            ghostty_vt::style::Underline::Single => Self::Single,
            ghostty_vt::style::Underline::Double => Self::Double,
            ghostty_vt::style::Underline::Curly => Self::Curly,
            ghostty_vt::style::Underline::Dotted => Self::Dotted,
            ghostty_vt::style::Underline::Dashed => Self::Dashed,
            // O enum do ghostty-vt é `non_exhaustive`: estilo novo cai no reto.
            _ => Self::Single,
        }
    }
}

/// O que o programa pediu ao terminal e precisa sair daqui.
#[derive(Debug, Default)]
pub struct Requests {
    /// Bytes para escrever de volta na PTY: resposta de query (DA, OSC 10/11, kitty, CPR) e
    /// relato de modo. Sem isso o app não reconhece o terminal e cai em modo sem cor.
    pub write_back: Vec<u8>,
    /// Texto que o app pediu para colocar no clipboard do sistema (OSC 52).
    pub clipboard: Option<String>,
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

/// Texto de uma célula.
///
/// A grade é monoespaçada: quase toda célula tem exatamente um caractere. Guardar um `String` por
/// célula custava a alocação (e a liberação) por célula em todo quadro de tela cheia — era metade
/// do custo de montar o snapshot. O caso comum fica sem alocação nenhuma.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Glyph {
    /// Célula sem texto (fundo).
    #[default]
    Empty,
    /// Um caractere só.
    Char(char),
    /// Aglomerado de grafemas: base + combinante, emoji com modificador.
    Cluster(String),
}

impl Glyph {
    /// A célula não tem texto.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// O caractere, quando a célula tem exatamente um.
    #[must_use]
    pub fn single(&self) -> Option<char> {
        match self {
            Self::Char(c) => Some(*c),
            _ => None,
        }
    }

    /// Tem mais de um grafema (o glifo precisa ocupar a célula sozinho).
    #[must_use]
    pub fn is_cluster(&self) -> bool {
        matches!(self, Self::Cluster(_))
    }

    /// Anexa o texto da célula ao fim de `saida` (sem alocar no caso de um caractere).
    pub fn push_to(&self, saida: &mut String) {
        match self {
            Self::Empty => {}
            Self::Char(c) => saida.push(*c),
            Self::Cluster(texto) => saida.push_str(texto),
        }
    }
}

impl From<&str> for Glyph {
    fn from(texto: &str) -> Self {
        let mut chars = texto.chars();
        match (chars.next(), chars.next()) {
            (None, _) => Self::Empty,
            (Some(c), None) => Self::Char(c),
            (Some(_), Some(_)) => Self::Cluster(texto.to_owned()),
        }
    }
}

impl From<char> for Glyph {
    fn from(c: char) -> Self {
        Self::Char(c)
    }
}

/// Uma célula da grade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Texto da célula (vazio em célula de fundo).
    pub text: Glyph,
    /// Largura reportada pelo emulador.
    pub width: CellWidth,
    /// Cor de frente, quando definida pela aplicação.
    pub fg: Option<Rgb>,
    /// Cor de fundo, quando definida pela aplicação.
    pub bg: Option<Rgb>,
    /// Estilos do app para a célula.
    pub attrs: Attributes,
    /// URI do hyperlink OSC 8, quando a célula tem um.
    pub link: Option<Arc<str>>,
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

/// Camada de desenho de uma imagem (o `z` do protocolo kitty gráfico).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImageLayer {
    /// Atrás do fundo das células.
    BelowBg,
    /// Entre o fundo e o texto.
    BelowText,
    /// Por cima do texto (o padrão do protocolo, `z = 0`).
    AboveText,
}

/// Uma imagem do protocolo kitty gráfico posicionada na grade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePlacement {
    /// Id da imagem no terminal (compor com a geração para a chave do cache da UI).
    pub id: u32,
    /// Geração dos pixels: muda quando a imagem é reenviada ou anima.
    pub generation: u64,
    /// Coluna do canto superior esquerdo na viewport (pode passar da borda).
    pub col: i32,
    /// Linha do canto superior esquerdo na viewport (negativa quando rolou para cima).
    pub row: i32,
    /// Distância do pixel inicial à borda esquerda da célula (a imagem pode estar centrada).
    pub offset_x: u32,
    /// Distância do pixel inicial à borda de cima da célula.
    pub offset_y: u32,
    /// Largura de destino em pixels.
    pub width: u32,
    /// Altura de destino em pixels.
    pub height: u32,
    /// Recorte da imagem a desenhar, em pixels: `(x, y, largura, altura)`.
    pub source: (u32, u32, u32, u32),
    /// Largura da imagem em pixels (dimensão do buffer de `rgba`).
    pub image_width: u32,
    /// Altura da imagem em pixels.
    pub image_height: u32,
    /// Camada de desenho.
    pub layer: ImageLayer,
    /// Ordem dentro da camada: menor desenha primeiro.
    pub z: i32,
    /// Pixels RGBA (4 bytes por pixel), já decodificados.
    pub rgba: Arc<[u8]>,
}

/// Um trecho de uma busca na viewport, já quebrado por linha para desenhar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchHit {
    /// Linha da viewport.
    pub row: u16,
    /// Coluna inicial (inclusive).
    pub start: u16,
    /// Coluna final (inclusive).
    pub end: u16,
    /// É o match selecionado no momento?
    pub current: bool,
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
    /// Imagens do app (kitty gráfico) visíveis na viewport.
    pub images: Vec<ImagePlacement>,
    /// Seleção ativa na viewport, inclusive nas duas pontas:
    /// `(linha do início, coluna do início, linha do fim, coluna do fim)`.
    pub selection: Option<(u16, u16, u16, u16)>,
    /// Destaques da busca ativa na viewport.
    pub search: Vec<SearchHit>,
}

/// Emulador de terminal com a tela atual.
pub struct Screen {
    /// Bytes de saída gerados pela UI (mouse) para o shell.
    pending_output: Vec<u8>,
    terminal: Terminal,
    render_state: RenderState,
    rows_it: RowIterator,
    cells_it: CellIterator,
    /// Imagens a desenhar no quadro (o emulador já resolveu placeholder e recorte).
    images_it: ImageIterator,
    key_encoder: key::Encoder,
    mouse_encoder: mouse::Encoder,
    cols: u16,
    rows: u16,
    cell_width_px: u32,
    cell_height_px: u32,
    /// Linhas em cache; só as sujas são reconstruídas a cada snapshot.
    lines: Vec<Rc<Vec<Cell>>>,
    /// Assinatura do conteúdo de cada linha do cache (`None` = ainda não calculada).
    ///
    /// O emulador marca como suja toda linha por onde o cursor passou, mesmo que o conteúdo seja
    /// o do quadro anterior. Comparar a assinatura evita trocar o `Rc` de uma linha igual — e é a
    /// troca do `Rc` que invalida o desenho pronto da UI (`Rc::ptr_eq`).
    assinaturas: Vec<Option<u64>>,
    /// Quebra de linha (soft wrap) por linha do cache.
    wraps: Vec<bool>,
    /// Pixels das imagens do app, por `(id, geração)`. O emulador invalida a imagem a cada
    /// `vt_write`, então sem esta cópia os pixels seriam relidos dezenas de vezes por segundo.
    imagens: HashMap<(u32, u64), Arc<[u8]>>,
    /// Seleção de texto, presa ao conteúdo (não à viewport).
    selecao: Option<Selecao>,
    /// Busca ativa (scrollback + viewport) e o match selecionado.
    busca: Option<Search>,
}

/// Seleção de texto presa ao conteúdo.
///
/// As pontas são referências rastreadas do emulador: rolar, reflow do resize e poda do histórico
/// movem a referência junto com a célula. Guardar linha/coluna da viewport deixava o destaque
/// parado enquanto o texto passava por ele.
struct Selecao {
    inicio: TrackedGridRef,
    fim: TrackedGridRef,
    /// Tela em que a seleção nasceu: trocar de tela (`vim`, `less`) abandona a seleção, como no
    /// Ghostty — a referência aponta para células da tela anterior.
    tela: Tela,
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Screen")
            .field("cols", &self.cols)
            .field("rows", &self.rows)
            .finish_non_exhaustive()
    }
}

/// Ponto da viewport a partir da célula que a UI entregou (linha, coluna, base zero).
fn ponto_da_viewport(linha: u16, coluna: u16) -> Point {
    Point::Viewport(PointCoordinate {
        x: coluna,
        y: u32::from(linha),
    })
}

/// Ponto em coordenadas de tela (com o histórico): não muda quando a viewport rola.
fn ponto_absoluto(referencia: &TrackedGridRef) -> Option<PointCoordinate> {
    referencia.point(PointSpace::Screen).ok().flatten()
}

/// Aplica as 16 cores ANSI no emulador, preservando 16–255.
fn apply_palette(mut terminal: Terminal, colors: [u32; 16]) -> Terminal {
    let Ok(mut palette) = terminal.color_palette() else {
        return terminal;
    };

    for (indice, hex) in colors.iter().enumerate() {
        palette.0[indice] = RgbColor {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: *hex as u8,
        };
    }

    terminal.set_default_color_palette(Some(palette)).ok();
    terminal
}

impl Screen {
    /// Cria a tela com o tamanho em células.
    pub fn new(cols: u16, rows: u16) -> Result<Self> {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let terminal = Terminal::new(TerminalOptions {
            cols,
            rows,
            ..Default::default()
        })?;

        // PNG do kitty gráfico (o que `kitten icat` e as TUIs mandam): o decodificador é por
        // thread e o `Screen` vive na thread da UI, então basta instalá-lo aqui.
        set_png_decoder(Some(Box::new(RustPngDecoder::new()))).ok();

        let mut terminal = apply_palette(terminal, crate::palette::Theme::default().colors());
        terminal
            .set_kitty_image_storage_limit(IMAGE_STORAGE_LIMIT)
            .ok();

        Ok(Self {
            pending_output: Vec::new(),
            terminal,
            render_state: RenderState::new()?,
            rows_it: RowIterator::new()?,
            cells_it: CellIterator::new()?,
            images_it: ImageIterator::new()?,
            key_encoder: key::Encoder::new()?,
            mouse_encoder: mouse::Encoder::new()?,
            cols,
            rows,
            cell_width_px: 0,
            cell_height_px: 0,
            lines: (0..rows).map(|_| Rc::new(Vec::new())).collect(),
            assinaturas: vec![None; usize::from(rows)],
            wraps: vec![false; usize::from(rows)],
            imagens: HashMap::new(),
            selecao: None,
            busca: None,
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

        // O encoder do `ghostty-vt` devolve vazio para Ctrl+letra sem texto no evento quando o
        // app liga o protocolo kitty (o pi liga as flags 1+2+4) — e a tecla some. O protocolo
        // mantém essas teclas no mapeamento antigo, então o byte de controle é a resposta certa.
        // shortcut: Ctrl+I e Ctrl+M seguem mudos nesse estado (o protocolo os trata como
        // ambíguos com Tab/Enter e exigiria CSI-u); trocar quando o `ghostty-vt` codificar o
        // evento sem `utf8`.
        if bytes.is_empty()
            && let Some(byte) = legacy_control_byte(event)
        {
            bytes.push(byte);
        }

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
    ///
    /// `x`/`y` são índice de célula (0-based). O protocolo quer a posição em pixels da
    /// superfície: quem divide pelo tamanho da célula é o encoder.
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

        // Fora da grade o encoder descarta o evento: o padding do painel cairia no vazio, então
        // clampa na última célula.
        let x = x.min(self.cols.saturating_sub(1));
        let y = y.min(self.rows.saturating_sub(1));
        // A grade mede a célula em fração de pixel; o encoder só aceita pixel inteiro. Arredonda
        // e usa o mesmo valor na posição: célula fracionária fazia o clique derivar conforme se
        // afastava da origem (medido: coluna 100 chegava como 107).
        let cell_width = cell.0.max(1.0).round();
        let cell_height = cell.1.max(1.0).round();

        let Ok(mut event) = mouse::Event::new() else {
            return false;
        };

        event
            .set_action(action)
            .set_button(button)
            .set_position(mouse::Position {
                // Centro da célula: o encoder arredonda para a célula que contém esse pixel.
                x: (f32::from(x) + 0.5) * cell_width,
                y: (f32::from(y) + 0.5) * cell_height,
            })
            .set_mods(mods);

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

    /// Começa uma seleção na célula `(linha, coluna)` da viewport.
    pub fn selecionar_de(&mut self, linha: u16, coluna: u16) {
        let ponto = ponto_da_viewport(linha, coluna);
        let (Ok(inicio), Ok(fim)) = (
            self.terminal.track_grid_ref(ponto),
            self.terminal.track_grid_ref(ponto),
        ) else {
            return;
        };

        self.selecao = Some(Selecao {
            inicio,
            fim,
            tela: self
                .terminal
                .active_screen()
                .unwrap_or(ghostty_vt::screen::Screen::Primary),
        });
    }

    /// Move a ponta da seleção para a célula da viewport (o início fica ancorado no texto).
    pub fn selecionar_ate(&mut self, linha: u16, coluna: u16) {
        let Some(selecao) = &mut self.selecao else {
            return;
        };
        selecao
            .fim
            .set(&mut self.terminal, ponto_da_viewport(linha, coluna))
            .ok();
    }

    /// Abandona a seleção.
    pub fn limpar_selecao(&mut self) {
        self.selecao = None;
    }

    /// Há uma seleção de mais de uma célula na tela atual.
    pub fn tem_selecao(&mut self) -> bool {
        if !self.selecao_viva() {
            return false;
        }
        let Some(selecao) = &self.selecao else {
            return false;
        };
        let (Some(inicio), Some(fim)) = (
            ponto_absoluto(&selecao.inicio),
            ponto_absoluto(&selecao.fim),
        ) else {
            return false;
        };

        // Clique sem arrasto seleciona uma célula só: não é o que `Ctrl+C`/`copiar` copiam.
        inicio != fim
    }

    /// Define a busca (vazio ou `None` desliga). A busca cobre o scrollback e a tela ativa,
    /// com letras ASCII sem diferenciar maiúsculas/minúsculas.
    pub fn set_search(&mut self, needle: &str) {
        if needle.is_empty() {
            self.busca = None;
            return;
        }

        if self.busca.is_none() {
            let Ok(mut nova) = Search::new(&self.terminal) else {
                return;
            };
            nova.set_select_scroll(Some(SearchScroll::IfNeeded)).ok();
            self.busca = Some(nova);
        }
        let Some(busca) = self.busca.as_mut() else {
            return;
        };
        if busca.set_needle(&self.terminal, Some(needle)).is_err() {
            self.busca = None;
            return;
        }
        busca.run(&self.terminal).ok();
    }

    /// Quantos matches a busca encontrou até agora.
    pub fn search_total(&mut self) -> usize {
        let Some(busca) = &mut self.busca else {
            return 0;
        };
        busca.feed(&self.terminal).ok();
        busca.total_matches().unwrap_or(0)
    }

    /// Seleciona o próximo match (`forward`) ou o anterior, rolando a viewport quando preciso.
    pub fn search_next(&mut self, forward: bool) -> bool {
        let Some(busca) = &mut self.busca else {
            return false;
        };
        let escolhido = if forward {
            busca.select_next(&self.terminal)
        } else {
            busca.select_prev(&self.terminal)
        };
        matches!(escolhido, Ok(true))
    }

    /// Índice do match selecionado (0 = o mais novo), quando há um.
    pub fn search_selected(&self) -> Option<usize> {
        self.busca
            .as_ref()
            .and_then(|busca| busca.selected_index().ok().flatten())
    }

    /// Destaques da busca na viewport, com o match selecionado marcado.
    fn search_highlights(&mut self) -> Vec<SearchHit> {
        let Some(busca) = &mut self.busca else {
            return Vec::new();
        };
        busca.feed(&self.terminal).ok();
        let selecionado = busca
            .selected_match(&self.terminal)
            .ok()
            .flatten()
            .map(|selecao| {
                let inicio = self
                    .terminal
                    .point_from_grid_ref(&selecao.start(), PointSpace::Viewport)
                    .ok()
                    .flatten();
                let fim = self
                    .terminal
                    .point_from_grid_ref(&selecao.end(), PointSpace::Viewport)
                    .ok()
                    .flatten();
                (inicio, fim)
            });
        let Ok(matches) = busca.viewport_matches(&self.terminal) else {
            return Vec::new();
        };
        let mut hits = Vec::new();
        for selecao in matches {
            let (Ok(Some(inicio)), Ok(Some(fim))) = (
                self.terminal
                    .point_from_grid_ref(&selecao.start(), PointSpace::Viewport),
                self.terminal
                    .point_from_grid_ref(&selecao.end(), PointSpace::Viewport),
            ) else {
                continue;
            };
            let atual = selecionado.is_some_and(|(s, e)| s == Some(inicio) && e == Some(fim));
            let (a, b) = if (inicio.y, inicio.x) <= (fim.y, fim.x) {
                (inicio, fim)
            } else {
                (fim, inicio)
            };
            for y in a.y..=b.y {
                if y >= u32::from(self.rows) {
                    break;
                }
                let col_inicio = if y == a.y { a.x } else { 0 };
                let col_fim = if y == b.y {
                    b.x
                } else {
                    self.cols.saturating_sub(1)
                };
                hits.push(SearchHit {
                    row: y as u16,
                    start: col_inicio,
                    end: col_fim,
                    current: atual,
                });
            }
        }
        hits
    }

    /// URI do hyperlink OSC 8 sob a célula da viewport, se houver.
    pub fn hyperlink_at(&self, linha: u16, coluna: u16) -> Option<String> {
        if linha >= self.rows || coluna >= self.cols {
            return None;
        }
        let referencia = self
            .terminal
            .grid_ref(ponto_da_viewport(linha, coluna))
            .ok()?;
        let mut buffer = [0_u8; 1024];
        let tamanho = referencia.hyperlink_uri(&mut buffer).ok()?;
        if tamanho == 0 {
            return None;
        }
        String::from_utf8(buffer[..tamanho].to_vec()).ok()
    }

    /// Texto da seleção, do jeito que o Ghostty copia: sem espaços à direita e com as linhas
    /// quebradas por largura remontadas.
    ///
    /// Sai do emulador, não do snapshot da viewport: cobre o que já rolou para fora da tela.
    pub fn selecao_texto(&mut self) -> Option<String> {
        if !self.selecao_viva() {
            return None;
        }
        let selecao = self.selecao.as_ref()?;
        let inicio = selecao.inicio.snapshot(&self.terminal).ok().flatten()?;
        let fim = selecao.fim.snapshot(&self.terminal).ok().flatten()?;
        let faixa = Selection::new(inicio, fim, false);
        let bytes = self
            .terminal
            .format_selection_alloc(
                FormatOptions::new()
                    .with_selection(&faixa)
                    .with_unwrap(true)
                    .with_trim(true),
            )
            .ok()??;

        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Descarta a seleção que não vale mais: referência perdida na poda do histórico ou de uma
    /// tela que não é mais a ativa. `false` = não há seleção.
    fn selecao_viva(&mut self) -> bool {
        let viva = self.selecao.as_ref().is_some_and(|selecao| {
            self.terminal.active_screen().ok() == Some(selecao.tela)
                && selecao.inicio.has_value()
                && selecao.fim.has_value()
        });

        if !viva {
            self.selecao = None;
        }

        viva
    }

    /// Faixa da seleção na viewport, cortada nas bordas: rolar até a seleção sair da tela deixa
    /// a parte visível marcada (como no Ghostty), não esconde tudo.
    fn selecao_na_viewport(&mut self) -> Option<(u16, u16, u16, u16)> {
        if !self.selecao_viva() {
            return None;
        }
        let selecao = self.selecao.as_ref()?;
        let (a, b) = (
            ponto_absoluto(&selecao.inicio)?,
            ponto_absoluto(&selecao.fim)?,
        );
        let topo = self.topo_da_viewport()?;
        let (a, b) = if (a.y, a.x) <= (b.y, b.x) {
            (a, b)
        } else {
            (b, a)
        };

        let linha = |ponto: PointCoordinate| i64::from(ponto.y) - i64::from(topo);
        let ultima = i64::from(self.rows) - 1;
        let (mut inicio, mut fim) = (linha(a), linha(b));
        if fim < 0 || inicio > ultima {
            return None;
        }

        let (mut coluna_inicio, mut coluna_fim) = (a.x, b.x);
        if inicio < 0 {
            inicio = 0;
            coluna_inicio = 0;
        }
        if fim > ultima {
            fim = ultima;
            coluna_fim = self.cols.saturating_sub(1);
        }

        Some((inicio as u16, coluna_inicio, fim as u16, coluna_fim))
    }

    /// Linha absoluta (com o histórico) da primeira linha da viewport.
    fn topo_da_viewport(&self) -> Option<u32> {
        let referencia = self
            .terminal
            .grid_ref(Point::Viewport(PointCoordinate { x: 0, y: 0 }))
            .ok()?;

        self.terminal
            .point_from_grid_ref(&referencia, PointSpace::Screen)
            .ok()
            .flatten()
            .map(|ponto| ponto.y)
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
        if let (Ok(render_state), Ok(rows_it), Ok(cells_it), Ok(images_it)) = (
            RenderState::new(),
            RowIterator::new(),
            CellIterator::new(),
            ImageIterator::new(),
        ) {
            self.render_state = render_state;
            self.rows_it = rows_it;
            self.cells_it = cells_it;
            self.images_it = images_it;
        }
        self.lines = (0..rows).map(|_| Rc::new(Vec::new())).collect();
        self.assinaturas = vec![None; usize::from(rows)];
        self.wraps = vec![false; usize::from(rows)];

        true
    }

    /// Drena o que o app pediu: respostas para a PTY e texto para o clipboard.
    ///
    /// A fila de eventos é consumida de uma vez, então tudo que interessa sai numa passada só.
    pub fn take_requests(&mut self) -> Requests {
        let mut requests = Requests::default();

        for event in self.terminal.events() {
            match event {
                ghostty_vt::terminal::Event::PtyWrite(bytes) => {
                    requests.write_back.extend(bytes);
                }
                ghostty_vt::terminal::Event::ClipboardWrite(write) => {
                    // Preferimos text/plain; alguns apps mandam só o primeiro MIME.
                    if let Some(conteudo) = write
                        .contents
                        .iter()
                        .find(|conteudo| conteudo.mime.starts_with("text/"))
                        .or_else(|| write.contents.first())
                    {
                        requests.clipboard =
                            Some(String::from_utf8_lossy(&conteudo.data).into_owned());
                    }
                }
                _ => {}
            }
        }

        requests
    }

    /// Troca as 16 cores ANSI da tela (vale para o conteúdo já desenhado).
    pub fn set_palette(&mut self, colors: [u32; 16]) {
        let Ok(mut palette) = self.terminal.color_palette() else {
            return;
        };

        for (indice, hex) in colors.iter().enumerate() {
            palette.0[indice] = RgbColor {
                r: (hex >> 16) as u8,
                g: (hex >> 8) as u8,
                b: *hex as u8,
            };
        }

        self.terminal.set_default_color_palette(Some(palette)).ok();
        // A tela inteira depende da paleta: força o próximo snapshot a reconstruir tudo.
        if let (Ok(state), Ok(rows_it), Ok(cells_it)) =
            (RenderState::new(), RowIterator::new(), CellIterator::new())
        {
            self.render_state = state;
            self.rows_it = rows_it;
            self.cells_it = cells_it;
        }
        self.lines = (0..self.rows).map(|_| Rc::new(Vec::new())).collect();
    }

    /// Diz ao emulador quais são as cores da UI e o esquema claro/escuro: é o que ele responde
    /// ao OSC 10/11 e à consulta de esquema, que os apps consultam para escolher o próprio tema.
    pub fn set_colors(&mut self, fg: u32, bg: u32, claro: bool) {
        let rgb = |hex: u32| RgbColor {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: hex as u8,
        };

        self.terminal.set_default_fg_color(Some(rgb(fg))).ok();
        self.terminal.set_default_bg_color(Some(rgb(bg))).ok();
        let esquema = if claro {
            ghostty_vt::terminal::ColorScheme::Light
        } else {
            ghostty_vt::terminal::ColorScheme::Dark
        };
        self.terminal.set_color_scheme(Some(esquema));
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
        let mut images = Vec::new();

        if let Ok(snapshot) = self.render_state.update(&self.terminal) {
            cols = snapshot.cols().unwrap_or(self.cols);
            rows = snapshot.rows().unwrap_or(self.rows);
            cursor = cursor_of(&snapshot, &self.terminal);

            if self.lines.len() != usize::from(rows) {
                self.lines = (0..rows).map(|_| Rc::new(Vec::new())).collect();
                self.assinaturas = vec![None; usize::from(rows)];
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
                    let raw = row.raw_row().ok();
                    let wrapped = raw
                        .as_ref()
                        .and_then(|raw| raw.is_wrapped().ok())
                        .unwrap_or(false);
                    let has_link = raw
                        .as_ref()
                        .and_then(|raw| raw.has_hyperlink().ok())
                        .unwrap_or(false);
                    if has_link {
                        let mut link_buf = [0_u8; 1024];
                        for (col, cell) in line.iter_mut().enumerate() {
                            let col = col as u16;
                            let ponto = Point::Viewport(PointCoordinate {
                                x: col,
                                y: u32::from(y),
                            });
                            if let Ok(referencia) = self.terminal.grid_ref(ponto)
                                && let Ok(tamanho) = referencia.hyperlink_uri(&mut link_buf)
                                && tamanho > 0
                                && let Ok(uri) = std::str::from_utf8(&link_buf[..tamanho])
                            {
                                cell.link = Some(Arc::from(uri));
                            }
                        }
                    }
                    dirty.push((usize::from(y), line, wrapped));
                }
            }
            images = collect_images(
                &snapshot,
                &mut self.images_it,
                &self.terminal,
                &mut self.imagens,
            );
            snapshot.clean().ok();

            for (y, line, wrapped) in dirty {
                // Linha igual à do quadro anterior (só o cursor passou por ela): o `Rc` fica, e
                // com ele o desenho pronto que a UI guardou para essa linha.
                let assinatura = assinatura_da_linha(&line);
                let igual = self
                    .assinaturas
                    .get(y)
                    .is_some_and(|antiga| *antiga == Some(assinatura));
                if !igual {
                    if let Some(slot) = self.lines.get_mut(y) {
                        *slot = Rc::new(line);
                    }
                    if let Some(slot) = self.assinaturas.get_mut(y) {
                        *slot = Some(assinatura);
                    }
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
            images,
            selection: self.selecao_na_viewport(),
            search: self.search_highlights(),
        }
    }
}

/// Imagens a desenhar neste quadro, na ordem de desenho (camada e depois `z`).
///
/// A lista vem do estado de render do emulador, não do armazenamento: é dela que saem os
/// placeholders unicode (a imagem que a TUI desenha com células `U+10EEEE`, caso do superfile)
/// já resolvidos em retângulos por linha, o deslocamento dentro da célula e o recorte.
fn collect_images<'s>(
    snapshot: &'s Snapshot<'s>,
    iterator: &mut ImageIterator,
    terminal: &Terminal,
    cache: &mut HashMap<(u32, u64), Arc<[u8]>>,
) -> Vec<ImagePlacement> {
    let Ok(mut placements) = iterator.update(snapshot) else {
        return Vec::new();
    };
    let graphics = terminal.kitty_graphics().ok();

    let mut images = Vec::new();
    let mut seen: Vec<(u32, u64)> = Vec::new();

    while let Some(placement) = placements.next() {
        // `kind` (fixed/virtual/relativa) fica de fora de propósito: a geometria vem do estado de
        // render já resolvida (`viewport_*`, `cell_offset_*` e o recorte), que é a mesma que o
        // renderer do Ghostty usa. Filtrar por `kind` perderia as relativas (o `icat` usa).
        let Ok(RenderPlacement {
            image_id,
            image_generation,
            layer,
            z,
            viewport_col,
            viewport_row,
            cell_offset_x,
            cell_offset_y,
            pixel_width,
            pixel_height,
            source_x,
            source_y,
            source_width,
            source_height,
            ..
        }) = placement
        else {
            continue;
        };

        let Some(image) = graphics
            .as_ref()
            .and_then(|graphics| graphics.image(image_id))
        else {
            continue;
        };
        let (Ok(image_width), Ok(image_height)) = (image.width(), image.height()) else {
            continue;
        };

        let key = (image_id, image_generation);
        let rgba = match cache.get(&key) {
            Some(rgba) => Arc::clone(rgba),
            None => {
                let (Ok(data), Ok(format)) = (image.data(), image.format()) else {
                    continue;
                };
                let Some(pixels) = rgba_of(data, format, image_width, image_height) else {
                    continue;
                };
                let rgba: Arc<[u8]> = Arc::from(pixels.into_boxed_slice());
                cache.insert(key, Arc::clone(&rgba));
                rgba
            }
        };
        seen.push(key);

        images.push(ImagePlacement {
            id: image_id,
            generation: image_generation,
            col: viewport_col,
            row: viewport_row,
            offset_x: cell_offset_x,
            offset_y: cell_offset_y,
            width: pixel_width,
            height: pixel_height,
            source: (source_x, source_y, source_width, source_height),
            image_width,
            image_height,
            layer: match layer {
                RenderLayer::BelowBackground => ImageLayer::BelowBg,
                RenderLayer::BelowText => ImageLayer::BelowText,
                RenderLayer::AboveText => ImageLayer::AboveText,
            },
            z,
            rgba,
        });
    }

    // Fora da tela também sai do cache: o app apaga e reenvia imagem o tempo todo.
    cache.retain(|key, _| seen.contains(key));

    images.sort_by_key(|image| (image.layer, image.z));
    images
}

/// Normaliza os pixels de uma imagem do kitty gráfico em RGBA de 8 bits.
///
/// `None` para o que não sabemos desenhar: cinza (raro) e PNG sem decodificador instalado
/// (nesse caso o buffer ainda é o arquivo comprimido).
fn rgba_of(dados: &[u8], formato: ImageFormat, largura: u32, altura: u32) -> Option<Vec<u8>> {
    let pixels = usize::try_from(largura).ok()? * usize::try_from(altura).ok()?;

    match formato {
        // Com o decodificador instalado o PNG chega aqui já decodificado, mas o formato
        // continua sendo `Png`.
        ImageFormat::Rgba | ImageFormat::Png if dados.len() == pixels * 4 => Some(dados.to_vec()),
        ImageFormat::Rgb if dados.len() == pixels * 3 => {
            let mut rgba = Vec::with_capacity(pixels * 4);
            for pixel in dados.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 0xff]);
            }
            Some(rgba)
        }
        _ => None,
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

/// Assinatura do conteúdo de uma linha (FNV-1a sobre texto, cores e atributos).
///
/// Serve para não trocar o `Rc` de uma linha que o emulador marcou como suja mas cujo conteúdo é
/// o mesmo do quadro anterior. Colisão aqui custaria um quadro com uma linha desatualizada; com
/// 64 bits, é a mesma margem de qualquer cache por conteúdo.
fn assinatura_da_linha(cells: &[Cell]) -> u64 {
    const BASE: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIMO: u64 = 0x0000_0100_0000_01b3;

    #[inline]
    fn misturar(h: u64, valor: u64) -> u64 {
        (h ^ valor).wrapping_mul(PRIMO)
    }

    /// Cor como u64 (`0` = sem cor, senão `1 + hex`).
    #[inline]
    fn cor(valor: Option<Rgb>) -> u64 {
        valor.map_or(0, |rgb| 1 + u64::from(rgb.hex()))
    }

    /// Atributos como máscara de bits.
    #[inline]
    fn atributos(a: Attributes) -> u64 {
        let mut bits = u64::from(a.bold)
            | u64::from(a.italic) << 1
            | u64::from(a.faint) << 2
            | u64::from(a.blink) << 3
            | u64::from(a.inverse) << 4
            | u64::from(a.invisible) << 5
            | u64::from(a.strikethrough) << 6;
        bits |= (a.underline as u64) << 7;
        bits
    }

    let mut h = misturar(BASE, cells.len() as u64);
    for cell in cells {
        match &cell.text {
            Glyph::Empty => h = misturar(h, 0),
            Glyph::Char(c) => h = misturar(h, 1 + *c as u64),
            Glyph::Cluster(texto) => {
                h = misturar(h, 2);
                for byte in texto.bytes() {
                    h = misturar(h, 3 + u64::from(byte));
                }
            }
        }
        h = misturar(h, cell.width as u64);
        h = misturar(h, cor(cell.fg));
        h = misturar(h, cor(cell.bg));
        h = misturar(h, atributos(cell.attrs));
        match &cell.link {
            None => h = misturar(h, 0),
            Some(uri) => {
                h = misturar(h, 1);
                for byte in uri.bytes() {
                    h = misturar(h, 2 + u64::from(byte));
                }
            }
        }
    }
    h
}

/// Texto da célula, em `Glyph`.
///
/// O `String` de destino é reaproveitado entre células (é um `thread_local`): a extração do glifo
/// escreve nele e só aloca quando a célula é um aglomerado de grafemas.
fn glyph_of(cell: &ghostty_vt::render::CellIteration<'_>) -> Glyph {
    thread_local! {
        static TEXTO: std::cell::RefCell<String> =
            const { std::cell::RefCell::new(String::new()) };
    }

    TEXTO.with(|texto| {
        let mut texto = texto.borrow_mut();
        texto.clear();
        cell.graphemes_utf8(&mut texto).ok();

        let mut chars = texto.chars();
        match chars.next() {
            None => Glyph::Empty,
            // Placeholder do kitty gráfico (`U+10EEEE` + diacríticos que dizem a linha e a coluna
            // da imagem): quem desenha a imagem é o app, então o código do placeholder não pode
            // virar glifo — sem isto a prévia da TUI vira uma parede de `@`.
            Some('\u{10EEEE}') => Glyph::Empty,
            Some(primeiro) if chars.next().is_none() => Glyph::Char(primeiro),
            // Aglomerado: sai do buffer reaproveitado (o `take` deixa o `String` vazio para a
            // próxima célula, sem alocar de novo).
            Some(_) => Glyph::Cluster(std::mem::take(&mut *texto)),
        }
    })
}

/// Converte a célula do Ghostty no que a UI precisa.
fn cell_of(cell: &ghostty_vt::render::CellIteration<'_>) -> Cell {
    let text = glyph_of(cell);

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
            underline: style.underline.into(),
            blink: style.blink,
            inverse: style.inverse,
            invisible: style.invisible,
            strikethrough: style.strikethrough,
        }),
        link: None,
    }
}

/// Byte de controle do mapeamento antigo (`Ctrl+V` → 0x16), quando a tecla é letra.
fn legacy_control_byte(event: &key::Event) -> Option<u8> {
    let mods = event.mods();
    if !mods.contains(key::Mods::CTRL)
        || mods.intersects(key::Mods::SHIFT | key::Mods::ALT | key::Mods::SUPER)
    {
        return None;
    }

    let letra = crate::input::letter_of(event.key())?;
    if matches!(letra, 'i' | 'm') {
        return None;
    }

    Some(letra as u8 - b'a' + 1)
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
                        cell.text.push_to(&mut text);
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
    fn imagem_do_kitty_grafico_chega_na_grade() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.resize(20, 4, 10, 20);
        // `a=T` transmite e mostra 1 pixel RGB preto na célula do cursor (0,0).
        screen.feed(b"\x1b_Ga=T,f=24,s=1,v=1,i=7;AAAA\x1b\\");

        let grid = screen.grid();
        let [imagem] = grid.images.as_slice() else {
            panic!("esperava uma imagem: {:?}", grid.images);
        };

        assert_eq!(imagem.id, 7);
        assert_eq!((imagem.col, imagem.row), (0, 0));
        assert_eq!(imagem.layer, ImageLayer::AboveText);
        assert_eq!((imagem.image_width, imagem.image_height), (1, 1));
        // RGB vira RGBA com alfa opaco.
        assert_eq!(&*imagem.rgba, &[0, 0, 0, 0xff]);
    }

    #[test]
    fn placeholder_unicode_do_kitty_vira_imagem() {
        let mut screen = Screen::new(20, 8).expect("tela");
        screen.resize(20, 8, 10, 20);

        // `U=1`: a imagem é presa a células placeholder em vez de um ponto da grade. É o que o
        // superfile faz. 1 pixel RGBA preto e opaco (`AAAA/w==`).
        screen.feed(b"\x1b_Ga=T,f=32,s=1,v=1,i=1,U=1,c=2,r=1;AAAA/w==\x1b\\");
        // As células: `U+10EEEE` + diacríticos de linha/coluna; a cor de frente (paleta 1)
        // carrega o id da imagem.
        screen.feed("\x1b[38;5;1m\u{10EEEE}\u{0305}\u{0305}\x1b[39m".as_bytes());

        let grid = screen.grid();
        assert!(!grid.images.is_empty(), "nenhuma imagem: {grid:?}");
        assert_eq!(grid.images[0].id, 1);
        // O placeholder não pode virar glifo: era isso que saía como parede de `@`.
        assert_eq!(grid.lines[0][0].text, Glyph::Empty);
    }

    #[test]
    fn pixels_da_imagem_ficam_em_cache() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.resize(20, 4, 10, 20);
        screen.feed(b"\x1b_Ga=T,f=24,s=1,v=1,i=7;AAAA\x1b\\");

        let primeiro = screen.grid().images[0].rgba.clone();
        // Nenhum `vt_write` entre os dois snapshots: os pixels não são recopiados.
        let segundo = screen.grid().images[0].rgba.clone();

        assert!(Arc::ptr_eq(&primeiro, &segundo));
    }

    #[test]
    fn snapshot_reaproveita_a_linha_que_nao_mudou() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"aaa\r\nbbb\r\nccc");
        let antes = screen.grid();

        // Escrever na primeira linha suja a linha do cursor também; só a linha que mudou de
        // conteúdo pode ganhar um `Rc` novo (é o que a UI usa para não redesenhar a linha).
        screen.feed(b"\x1b[1;1H\x1b[0mX");
        let depois = screen.grid();

        assert!(
            !Rc::ptr_eq(&antes.lines[0], &depois.lines[0]),
            "linha 0 mudou"
        );
        for y in 1..4 {
            assert!(
                Rc::ptr_eq(&antes.lines[y], &depois.lines[y]),
                "linha {y} não mudou"
            );
        }
    }

    #[test]
    fn assinatura_acompanha_texto_cor_e_atributo() {
        let celula = |texto: Glyph, attrs: Attributes| Cell {
            text: texto,
            width: CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs,
            link: None,
        };
        let base = assinatura_da_linha(&[celula(Glyph::Char('a'), Attributes::default())]);

        assert_eq!(
            base,
            assinatura_da_linha(&[celula(Glyph::Char('a'), Attributes::default())])
        );
        assert_ne!(
            base,
            assinatura_da_linha(&[celula(Glyph::Char('b'), Attributes::default())])
        );
        assert_ne!(
            base,
            assinatura_da_linha(&[celula(
                Glyph::Char('a'),
                Attributes {
                    bold: true,
                    ..Attributes::default()
                }
            )])
        );
        assert_ne!(
            base,
            assinatura_da_linha(&[
                celula(Glyph::Char('a'), Attributes::default()),
                celula(Glyph::Empty, Attributes::default())
            ])
        );
    }

    #[test]
    fn celula_ascii_vira_caractere_e_combinante_vira_aglomerado() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed("e\u{0301}b".as_bytes());

        let grid = screen.grid();

        // Base + combinante é um glifo só: precisa ocupar a célula sozinho no desenho.
        assert_eq!(
            grid.lines[0][0].text,
            Glyph::Cluster("e\u{0301}".to_owned())
        );
        assert!(grid.lines[0][0].text.is_cluster());
        assert_eq!(grid.lines[0][0].text.single(), None);
        // Uma letra só fica sem alocação nenhuma.
        assert_eq!(grid.lines[0][1].text.single(), Some('b'));
        assert_eq!(grid.lines[0][2].text, Glyph::Empty);
    }

    #[test]
    fn glyph_guarda_um_caractere_por_vez_e_anexa_o_texto() {
        let mut saida = String::new();
        for glyph in [
            Glyph::from('a'),
            Glyph::from("xy"),
            Glyph::from(""),
            Glyph::from("z"),
        ] {
            glyph.push_to(&mut saida);
        }

        assert_eq!(saida, "axyz");
        assert_eq!(Glyph::from("").single(), None);
        assert!(!Glyph::from("x").is_empty());
    }

    #[test]
    fn cores_e_negrito_chegam_na_celula() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[31;1mX\x1b[0m");

        let grid = screen.grid();
        let cell = &grid.lines[0][0];

        assert_eq!(cell.text, Glyph::Char('X'));
        // Negrito não troca a cor: continua o vermelho da paleta xterm (o peso cresce).
        assert_eq!(
            cell.fg,
            Some(Rgb {
                r: 0xCD,
                g: 0,
                b: 0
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
        assert_eq!(attrs.underline, Underline::Single);
        assert!(attrs.blink && attrs.inverse);
        assert!(attrs.invisible && attrs.strikethrough);
    }

    #[test]
    fn sgr_4_x_traz_o_estilo_do_sublinhado() {
        let mut screen = Screen::new(20, 2).expect("tela");
        screen.feed(b"\x1b[4:3mA\x1b[4:2mB\x1b[4:0mC\x1b[0m");

        let grid = screen.grid();
        assert_eq!(grid.lines[0][0].attrs.underline, Underline::Curly);
        assert_eq!(grid.lines[0][1].attrs.underline, Underline::Double);
        assert_eq!(grid.lines[0][2].attrs.underline, Underline::None);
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
        assert_eq!(grid.lines[0][2].text, Glyph::Char('本'));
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
    fn selecao_segue_o_texto_ao_rolar() {
        let mut screen = Screen::new(20, 3).expect("tela");
        for linha in 0..12 {
            screen.feed(format!("linha{linha}\r\n").as_bytes());
        }

        // Sobe no histórico e seleciona a segunda linha da tela.
        screen.scroll(-5);
        let tela = text_of(&screen.grid());
        screen.selecionar_de(1, 0);
        screen.selecionar_ate(1, 5);
        let antes = screen.grid().selection.expect("destaque na tela");
        let texto = screen.selecao_texto().expect("texto da seleção");

        // Desce um passo: o texto selecionado sobe uma linha e o destaque vai com ele.
        screen.scroll(1);
        let depois = screen.grid().selection.expect("destaque ainda na tela");

        assert_eq!(antes.0, 1);
        assert_eq!(depois.0, 0, "o destaque ficou parado na tela");
        assert_eq!(depois.2, antes.2 - 1);
        assert_eq!(depois.1, antes.1);
        assert_eq!(depois.3, antes.3);
        // O texto copiado é o mesmo de antes de rolar (a seleção está presa nele).
        assert_eq!(screen.selecao_texto().as_deref(), Some(texto.as_str()));
        assert_eq!(texto, tela[1].chars().take(6).collect::<String>());
    }

    #[test]
    fn copiar_alcanca_o_que_saiu_da_tela() {
        let mut screen = Screen::new(20, 3).expect("tela");
        for linha in 0..12 {
            screen.feed(format!("linha{linha}\r\n").as_bytes());
        }

        let fim = text_of(&screen.grid());
        screen.selecionar_de(2, 0);
        screen.selecionar_ate(2, 5);
        let texto = screen.selecao_texto().expect("texto");

        // Rola até a seleção sair da tela: o destaque some, o texto copiado não.
        screen.scroll(-6);
        assert_eq!(screen.grid().selection, None);
        assert!(screen.tem_selecao());
        assert_eq!(screen.selecao_texto().as_deref(), Some(texto.as_str()));
        assert_eq!(texto, fim[2].chars().take(6).collect::<String>());
    }

    #[test]
    fn selecao_que_encosta_na_borda_e_cortada() {
        let mut screen = Screen::new(20, 3).expect("tela");
        for linha in 0..12 {
            screen.feed(format!("linha{linha}\r\n").as_bytes());
        }

        // Duas linhas da tela (a do topo e a do meio) e depois rola para a primeira sair.
        screen.scroll(-4);
        screen.selecionar_de(0, 0);
        screen.selecionar_ate(1, 5);
        screen.scroll(1);

        let cortada = screen.grid().selection.expect("destaque na tela");
        assert_eq!(cortada.0, 0, "o início fora da tela é cortado no topo");
        assert_eq!(cortada.1, 0);
        assert_eq!(cortada.2, 0);
        assert_eq!(cortada.3, 5);
    }

    #[test]
    fn clique_sem_arrasto_nao_e_selecao_e_limpar_apaga() {
        let mut screen = Screen::new(20, 3).expect("tela");
        screen.feed(b"um\r\ndois\r\ntres");

        screen.selecionar_de(1, 0);
        assert!(!screen.tem_selecao(), "uma célula só não é seleção");
        assert_eq!(screen.grid().selection, Some((1, 0, 1, 0)));

        screen.selecionar_ate(2, 3);
        assert!(screen.tem_selecao());
        assert_eq!(screen.selecao_texto().as_deref(), Some("dois\ntres"));

        screen.limpar_selecao();
        assert!(!screen.tem_selecao());
        assert_eq!(screen.grid().selection, None);
        assert_eq!(screen.selecao_texto(), None);
    }

    #[test]
    fn busca_alcanca_o_scrollback_e_destaca_na_viewport() {
        let mut screen = Screen::new(20, 3).expect("tela");
        for linha in 0..12 {
            screen.feed(format!("linha {linha} alvo\r\n").as_bytes());
        }

        screen.set_search("ALVO");
        assert_eq!(screen.search_total(), 12);
        assert!(screen.search_next(true), "seleciona um match");
        assert!(screen.search_selected().is_some());
        let grid = screen.grid();
        assert!(
            !grid.search.is_empty(),
            "a busca deve aparecer na viewport: {:?}",
            grid.search
        );
        assert!(grid.search.iter().any(|hit| hit.current));

        screen.set_search("");
        assert_eq!(screen.search_total(), 0);
        assert!(screen.grid().search.is_empty());
    }

    #[test]
    fn hyperlink_osc8_aponta_para_a_celula() {
        let mut screen = Screen::new(40, 3).expect("tela");
        screen.feed(b"\x1b]8;;https://example.com\x1b\\link\x1b]8;;\x1b\\");

        assert_eq!(
            screen.hyperlink_at(0, 1).as_deref(),
            Some("https://example.com")
        );
        assert_eq!(screen.hyperlink_at(0, 20), None);
        let grid = screen.grid();
        assert_eq!(
            grid.lines[0][0].link.as_deref(),
            Some("https://example.com")
        );
        assert_eq!(grid.lines[0][20].link, None);
    }

    #[test]
    fn assinatura_muda_quando_link_ou_texto_muda() {
        let celula = |link: Option<&str>| Cell {
            text: Glyph::Char('a'),
            width: CellWidth::Narrow,
            fg: None,
            bg: None,
            attrs: Attributes::default(),
            link: link.map(std::sync::Arc::from),
        };
        let sem = celula(None);
        let com = celula(Some("https://example.com"));
        let outro = celula(Some("https://outro.example"));

        assert_ne!(
            assinatura_da_linha(std::slice::from_ref(&sem)),
            assinatura_da_linha(std::slice::from_ref(&com))
        );
        assert_ne!(
            assinatura_da_linha(std::slice::from_ref(&com)),
            assinatura_da_linha(std::slice::from_ref(&outro))
        );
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
    fn tecla_morta_nao_escreve_no_shell() {
        let mut screen = Screen::new(10, 2).expect("tela");

        // `~`/`^` do ABNT2 chegam em composição: nenhum byte pode ir antes do acento.
        assert!(key_bytes(&mut screen, &KeyChord::new("'", None)).is_empty());
        assert!(key_bytes(&mut screen, &KeyChord::new("'", None).with_shift()).is_empty());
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
    fn ctrl_letra_sobrevive_ao_protocolo_kitty() {
        let mut screen = Screen::new(10, 2).expect("tela");
        // É o que o pi manda ao subir: flags 1 (disambiguate) + 2 (eventos) + 4 (teclas alternativas).
        screen.feed(b"\x1b[>7u\x1b[?u");

        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("v", Some("v")).with_control()),
            vec![0x16]
        );
        assert_eq!(
            key_bytes(&mut screen, &KeyChord::new("c", Some("c")).with_control()),
            vec![0x03]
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
    fn paleta_ansi_e_a_da_xterm() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"\x1b[32mG\x1b[31mR\x1b[33mY");

        let grid = screen.grid();

        // Verde, vermelho e amarelo da xterm — não os tons oliva do Ghostty.
        assert_eq!(
            grid.lines[0][0].fg,
            Some(Rgb {
                r: 0,
                g: 0xCD,
                b: 0
            })
        );
        assert_eq!(
            grid.lines[0][1].fg,
            Some(Rgb {
                r: 0xCD,
                g: 0,
                b: 0
            })
        );
        assert_eq!(
            grid.lines[0][2].fg,
            Some(Rgb {
                r: 0xCD,
                g: 0xCD,
                b: 0
            })
        );
    }

    #[test]
    fn trocar_a_paleta_muda_a_cor_resolvida() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"\x1b[32mG");
        assert_eq!(
            screen.grid().lines[0][0].fg,
            Some(Rgb {
                r: 0,
                g: 0xCD,
                b: 0
            })
        );

        screen.set_palette(crate::palette::Theme::Tomorrow.colors());
        let grid = screen.grid();

        assert_eq!(
            grid.lines[0][0].fg,
            Some(Rgb {
                r: 0xB5,
                g: 0xBD,
                b: 0x68
            })
        );
    }

    #[test]
    fn responde_ao_da1() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"\x1b[c");

        let requests = screen.take_requests();

        // O app pergunta "que terminal é você"; sem resposta ele assume o mais burro.
        assert!(!requests.write_back.is_empty());
        assert_eq!(requests.write_back.first(), Some(&0x1b));
    }

    #[test]
    fn responde_a_posicao_do_cursor() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"\x1b[3;5H\x1b[6n");

        let requests = screen.take_requests();
        let resposta = String::from_utf8_lossy(&requests.write_back);

        assert!(resposta.contains("3;5R"), "resposta: {resposta:?}");
    }

    #[test]
    fn responde_as_cores_do_tema() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.set_colors(0xD8D8DC, 0x0A0A0C, false);
        screen.feed(b"\x1b]11;?\x07");

        let requests = screen.take_requests();
        let resposta = String::from_utf8_lossy(&requests.write_back);

        // Resposta: `ESC ] 11 ; rgb:0a0a/0a0a/0c0c BEL` — é assim que o app descobre o tema.
        assert!(
            resposta.contains("rgb:0a0a/0a0a/0c0c"),
            "resposta: {resposta:?}"
        );
    }

    #[test]
    fn responde_ao_esquema_claro_e_escuro() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.set_colors(0xFBFBFC, 0xFBFBFC, true);
        screen.feed(b"\x1b[?996n");
        let claro = String::from_utf8_lossy(&screen.take_requests().write_back).into_owned();
        assert!(claro.contains("\x1b[?997;2n"), "claro: {claro:?}");

        screen.set_colors(0xD8D8DC, 0x0A0A0C, false);
        screen.feed(b"\x1b[?996n");
        let escuro = String::from_utf8_lossy(&screen.take_requests().write_back).into_owned();
        assert!(escuro.contains("\x1b[?997;1n"), "escuro: {escuro:?}");
    }

    #[test]
    fn responde_ao_kitty_keyboard() {
        let mut screen = Screen::new(20, 4).expect("tela");
        screen.feed(b"\x1b[?u");

        let requests = screen.take_requests();

        assert!(!requests.write_back.is_empty());
    }

    #[test]
    fn resize_avisa_quando_nada_mudou() {
        let mut screen = Screen::new(10, 2).expect("tela");

        assert!(screen.resize(10, 2, 8, 18));
        assert!(!screen.resize(10, 2, 8, 18));
        assert!(screen.resize(20, 4, 8, 18));
    }

    #[test]
    fn mouse_vai_para_a_celula_sob_o_ponteiro() {
        let mut screen = Screen::new(120, 40).expect("tela");
        // SGR com botão: é o que pi, opencode e btop pedem.
        screen.feed(b"\x1b[?1000h\x1b[?1006h");

        // Célula medida de verdade é fracionária (8,5 × 18,2). O encoder só aceita pixel
        // inteiro, então é ela que precisa ser arredondada — senão o clique deriva.
        let enviado = screen.send_mouse(
            mouse::Action::Press,
            Some(mouse::Button::Left),
            100,
            30,
            key::Mods::empty(),
            (8.5, 18.2),
        );

        // Coluna 101, linha 31 (1-based no protocolo) = a célula (100, 30) que foi clicada.
        assert!(enviado);
        assert_eq!(
            String::from_utf8_lossy(&screen.take_output()),
            "\x1b[<0;101;31M"
        );
    }

    #[test]
    fn mouse_fora_da_grade_cai_na_ultima_celula() {
        let mut screen = Screen::new(20, 6).expect("tela");
        screen.feed(b"\x1b[?1000h\x1b[?1006h");

        // O padding do painel pode cair uma célula além da grade, e o encoder descarta o evento.
        let enviado = screen.send_mouse(
            mouse::Action::Press,
            Some(mouse::Button::Left),
            40,
            40,
            key::Mods::empty(),
            (8.5, 18.2),
        );

        assert!(enviado);
        assert_eq!(
            String::from_utf8_lossy(&screen.take_output()),
            "\x1b[<0;20;6M"
        );
    }

    #[test]
    fn mouse_sem_tracking_nao_escreve() {
        let mut screen = Screen::new(20, 6).expect("tela");

        let enviado = screen.send_mouse(
            mouse::Action::Press,
            Some(mouse::Button::Left),
            2,
            1,
            key::Mods::empty(),
            (8.0, 17.0),
        );

        assert!(!enviado);
        assert!(screen.take_output().is_empty());
    }
}
