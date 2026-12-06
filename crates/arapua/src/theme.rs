//! Paleta e medidas do app.
//!
//! Os valores vêm da marca (`branding/README.md`) e de
//! `specs/001-arapua/02-interface-e-aparencia.md`: nenhuma cor fixa espalhada pelo código — tudo
//! passa por aqui.

/// Fundo da janela (o tile da marca).
pub const BACKGROUND: u32 = 0x0E0E10;
/// Superfície de painéis e da sidebar.
pub const SURFACE: u32 = 0x161618;
/// Borda fina entre regiões.
pub const BORDER: u32 = 0x26262A;
/// Texto principal.
pub const TEXT: u32 = 0xE6E6E9;
/// Texto secundário (rótulos e estado vazio).
pub const TEXT_MUTED: u32 = 0x8A8A93;
/// Âmbar da marca: foco, seleção e destaque.
pub const ACCENT: u32 = 0xF2A33C;

/// Largura da sidebar.
pub const SIDEBAR_WIDTH: f32 = 260.0;
