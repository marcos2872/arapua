//! Paleta e medidas do app.
//!
//! Os valores vêm da marca (`branding/README.md`) e de
//! `specs/001-arapua/02-interface-e-aparencia.md`: nenhuma cor fixa espalhada pelo código — tudo
//! passa por aqui.

/// Fundo da janela (o tile da marca).
pub const BACKGROUND: u32 = 0x0E0E10;
/// Superfície de painéis, sidebar e barra de título.
pub const SURFACE: u32 = 0x161618;
/// Superfície sob o mouse (hover de botões e linhas).
pub const SURFACE_HOVER: u32 = 0x1F1F23;
/// Borda fina entre regiões.
pub const BORDER: u32 = 0x26262A;
/// Texto principal.
pub const TEXT: u32 = 0xE6E6E9;
/// Texto secundário (rótulos e estado vazio).
pub const TEXT_MUTED: u32 = 0x8A8A93;
/// Âmbar da marca: foco, seleção e destaque.
pub const ACCENT: u32 = 0xF2A33C;

/// Altura da barra de título.
pub const TITLE_BAR_HEIGHT: f32 = 40.0;
/// Altura do strip de abas de um painel.
pub const TAB_STRIP_HEIGHT: f32 = 34.0;
/// Altura da barra de status.
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
/// Lado dos botões de controle da janela.
pub const CONTROL_SIZE: f32 = 28.0;
/// Raio de canto pequeno (botões e chips).
pub const RADIUS_SM: f32 = 6.0;
/// Lado dos ícones.
pub const ICON_SIZE: f32 = 16.0;
/// Lado dos ícones dentro de chips.
pub const ICON_SIZE_SM: f32 = 13.0;
/// Espessura do divisor de splits.
pub const DIVIDER: f32 = 4.0;
/// Cor de frente padrão do terminal.
pub const TERMINAL_FG: u32 = 0xD8D8DC;
/// Cor de fundo do terminal.
pub const TERMINAL_BG: u32 = 0x0A0A0C;
/// Cor da célula sob o cursor.
pub const TERMINAL_CURSOR: u32 = 0xF2A33C;
/// Pilha de fontes do terminal: mono do sistema primeiro, depois fallback para símbolos e emoji.
///
/// Sem o fallback, emoji (logo do pi, ícones de TUI) viram quadrado vazio.
pub const TERMINAL_FONT_FAMILY: &str = "Noto Sans Mono";
/// Fallback de glifos (emoji, símbolos) — o GPUI recebe isso por `Font::fallbacks`.
///
/// O avanço de um glifo de fallback nunca é 0,6 em; o desenho força cada célula na coluna certa
/// (`shape_line(..., Some(largura))`), então aqui o que importa é a fonte existir.
pub const TERMINAL_FONT_FALLBACKS: [&str; 3] = [
    "Noto Color Emoji",
    "Noto Sans Symbols 2",
    "DejaVu Sans Mono",
];
/// Tamanho da fonte monoespaçada do terminal.
pub const TERMINAL_FONT_SIZE: f32 = 13.0;
/// Altura da linha do terminal, como razão do tamanho da fonte.
pub const TERMINAL_LINE_RATIO: f32 = 1.4;

/// Largura padrão da sidebar.
pub const SIDEBAR_WIDTH: f32 = 260.0;
/// Fundo da seleção de texto.
pub const SELECTION_BG: u32 = 0x3a4a6b;
/// Padding interno do terminal, em pixels (usado no desenho e no cálculo de colunas).
pub const TERMINAL_PADDING: f32 = 8.0;
/// Largura mínima da sidebar.
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
/// Largura máxima da sidebar.
pub const SIDEBAR_MAX_WIDTH: f32 = 520.0;
