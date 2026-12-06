//! Ícone monocromático.

use gpui::{IntoElement, Rgba, Styled, px, svg};

/// Caminho de asset do ícone no `crate::assets::Assets`.
#[derive(Debug, Clone, Copy)]
pub enum IconName {
    /// Menu principal (hambúrguer).
    Menu,
    /// Informações do app (Sobre).
    Info,
    /// Configurações.
    Cog,
    /// Voltar (seta à esquerda).
    ChevronLeft,
    /// Abre link externo.
    ExternalLink,
    /// Minimizar janela.
    Minimize,
    /// Maximizar janela.
    Maximize,
    /// Restaurar janela.
    Restore,
    /// Fechar janela.
    Close,
    /// Branch git.
    Branch,
    /// Worktree.
    Worktree,
    /// Nova aba.
    Plus,
    /// Dividir à direita.
    SplitRight,
    /// Dividir abaixo.
    SplitDown,
    /// Fixar no topo.
    Pin,
    /// Arquivar.
    Archive,
    /// Apagar.
    Trash,
}

impl IconName {
    /// Caminho do asset, como o `AssetSource` conhece.
    pub fn path(self) -> &'static str {
        match self {
            IconName::Menu => "icons/menu.svg",
            IconName::Info => "icons/info.svg",
            IconName::Cog => "icons/cog.svg",
            IconName::ChevronLeft => "icons/chevron-left.svg",
            IconName::ExternalLink => "icons/external-link.svg",
            IconName::Minimize => "icons/minimize.svg",
            IconName::Maximize => "icons/maximize.svg",
            IconName::Restore => "icons/restore.svg",
            IconName::Close => "icons/close.svg",
            IconName::Branch => "icons/branch.svg",
            IconName::Worktree => "icons/worktree.svg",
            IconName::Plus => "icons/plus.svg",
            IconName::SplitRight => "icons/split-right.svg",
            IconName::SplitDown => "icons/split-down.svg",
            IconName::Pin => "icons/pin.svg",
            IconName::Archive => "icons/archive.svg",
            IconName::Trash => "icons/trash.svg",
        }
    }
}

/// Desenha o ícone no tamanho e na cor pedidos.
///
/// A cor é aplicada no próprio SVG: o renderizador só pinta quando o elemento tem cor de texto
/// resolvida, então não dá para confiar na herança do pai.
pub fn icon(name: IconName, size: f32, color: Rgba) -> impl IntoElement {
    svg()
        .flex_none()
        .size(px(size))
        .text_color(color)
        .path(name.path())
}
