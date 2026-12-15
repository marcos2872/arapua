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
    /// Projeto expandido na sidebar.
    ChevronDown,
    /// Projeto colapsado na sidebar.
    ChevronRight,
    /// Mais opções da linha.
    Ellipsis,
    /// Copiar para a área de transferência.
    Copy,
    /// Colar da área de transferência.
    Clipboard,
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
    /// Rodar comando (triângulo).
    Play,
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
    /// Marca do Claude.
    Claude,
    /// Marca do Codex.
    Codex,
    /// Marca do OpenCode.
    OpenCode,
    /// Marca do Pi.
    Pi,
    /// GitHub (conta do projeto na barra de título).
    GitHub,
    /// Indicador de carregamento (arco girando; o giro fica no componente `spinner`).
    Spinner,
}

impl IconName {
    /// Caminho do asset, como o `AssetSource` conhece.
    pub fn path(self) -> &'static str {
        match self {
            IconName::Menu => "icons/menu.svg",
            IconName::Info => "icons/info.svg",
            IconName::Cog => "icons/cog.svg",
            IconName::ChevronLeft => "icons/chevron-left.svg",
            IconName::ChevronDown => "icons/chevron-down.svg",
            IconName::ChevronRight => "icons/chevron-right.svg",
            IconName::Ellipsis => "icons/ellipsis.svg",
            IconName::Copy => "icons/copy.svg",
            IconName::Clipboard => "icons/clipboard.svg",
            IconName::ExternalLink => "icons/external-link.svg",
            IconName::Minimize => "icons/minimize.svg",
            IconName::Maximize => "icons/maximize.svg",
            IconName::Restore => "icons/restore.svg",
            IconName::Close => "icons/close.svg",
            IconName::Branch => "icons/branch.svg",
            IconName::Worktree => "icons/worktree.svg",
            IconName::Plus => "icons/plus.svg",
            IconName::Play => "icons/play.svg",
            IconName::SplitRight => "icons/split-right.svg",
            IconName::SplitDown => "icons/split-down.svg",
            IconName::Pin => "icons/pin.svg",
            IconName::Archive => "icons/archive.svg",
            IconName::Trash => "icons/trash.svg",
            IconName::Claude => "icons/agent-claude.svg",
            IconName::Codex => "icons/agent-codex.svg",
            IconName::OpenCode => "icons/agent-opencode.svg",
            IconName::Pi => "icons/agent-pi.svg",
            IconName::GitHub => "icons/github.svg",
            IconName::Spinner => "icons/spinner.svg",
        }
    }

    /// Marca do agente pelo id público (`claude`, `codex`, `opencode`, `pi`).
    ///
    /// Aceita os apelidos que os hooks usam (`claude-code`, `claude_code`) e não inventa marca
    /// para agente desconhecido: a lista cai no chip com a inicial.
    #[must_use]
    pub fn do_agente(nome: &str) -> Option<Self> {
        Some(match nome {
            "claude" | "claude-code" | "claude_code" => Self::Claude,
            "codex" | "openai-codex" => Self::Codex,
            "opencode" | "open-code" => Self::OpenCode,
            "pi" | "pi-coding-agent" => Self::Pi,
            _ => return None,
        })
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

#[cfg(test)]
mod tests {
    use super::IconName;
    use gpui::AssetSource as _;

    #[test]
    fn todo_icone_tem_asset_embutido() {
        let assets = crate::assets::Assets;

        // `assets.rs` é uma lista à mão: ícone novo sem entrada aqui não desenha nada.
        let todos = [
            IconName::Menu,
            IconName::Info,
            IconName::Cog,
            IconName::ChevronLeft,
            IconName::ChevronDown,
            IconName::ChevronRight,
            IconName::Ellipsis,
            IconName::Copy,
            IconName::Clipboard,
            IconName::ExternalLink,
            IconName::Minimize,
            IconName::Maximize,
            IconName::Restore,
            IconName::Close,
            IconName::Branch,
            IconName::Worktree,
            IconName::Plus,
            IconName::SplitRight,
            IconName::SplitDown,
            IconName::Pin,
            IconName::Archive,
            IconName::Trash,
            IconName::Claude,
            IconName::Codex,
            IconName::OpenCode,
            IconName::Pi,
            IconName::GitHub,
            IconName::Spinner,
        ];

        for icone in todos {
            assert!(
                assets.load(icone.path()).expect("listar").is_some(),
                "{} não está embutido em assets.rs",
                icone.path()
            );
        }
    }

    #[test]
    fn marca_de_cada_agente_tem_asset() {
        let assets = crate::assets::Assets;

        for nome in ["claude", "codex", "opencode", "pi"] {
            let icone = IconName::do_agente(nome).unwrap_or_else(|| panic!("{nome} sem marca"));
            assert!(
                assets.load(icone.path()).expect("listar").is_some(),
                "{nome}: {} não está embutido",
                icone.path()
            );
        }

        assert!(
            IconName::do_agente("hermes").is_none(),
            "sem marca inventada"
        );
    }
}
