//! Mapa de atalhos do app.
//!
//! Cada atalho tem nome estável (a chave no `config.json`), rótulo em pt-BR e chord padrão; o
//! `Settings` guarda o chord escolhido pessoa afora. `apply` reescreve os bindings do GPUI e
//! `resolve` responde se um chord é do app — é o que impede o atalho de vazar para o shell.
//!
//! Adaptação de `specs/001-arapua/02-interface-e-aparencia.md` §9 do macOS para Linux: ⌘ vira
//! Ctrl, ⌥ vira Alt.

use gpui::{App, KeyBinding, Keystroke};

use crate::actions::{
    Attention, CloseTab, CopySelection, GrowHeight, GrowWidth, InspectorGit,
    InspectorNotifications, JumpToLatestUnread, NewTab, NextPane, NextTab, NextWorktree,
    OpenSettings, Palette, PaletteWorktree, PasteClipboard, PreviousPane, PreviousTab,
    PreviousWorktree, Review, Search, ShrinkHeight, ShrinkWidth, SplitDown, SplitRight,
    ToggleFocusMode, TogglePaneZoom, ToggleSidebar, Worktree1, Worktree2, Worktree3, Worktree4,
    Worktree5, Worktree6, Worktree7, Worktree8, Worktree9, ZoomIn, ZoomOut,
};

/// Identificador do contexto de teclado da janela principal.
pub const CONTEXT: &str = "Arapua";

/// Um atalho do app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shortcut {
    /// Aba nova no painel focado.
    NewTab,
    /// Fecha a aba selecionada.
    CloseTab,
    /// Divide à direita.
    SplitRight,
    /// Divide abaixo.
    SplitDown,
    /// Próxima aba.
    NextTab,
    /// Aba anterior.
    PreviousTab,
    /// Próximo painel.
    NextPane,
    /// Painel anterior.
    PreviousPane,
    /// Próxima worktree não arquivada.
    NextWorktree,
    /// Worktree anterior não arquivada.
    PreviousWorktree,
    /// Alarga o painel.
    GrowWidth,
    /// Estreita o painel.
    ShrinkWidth,
    /// Aumenta a altura do painel.
    GrowHeight,
    /// Diminui a altura do painel.
    ShrinkHeight,
    /// Aumenta a fonte do terminal.
    ZoomIn,
    /// Diminui a fonte do terminal.
    ZoomOut,
    /// Copia a seleção do terminal.
    CopySelection,
    /// Cola no terminal.
    PasteClipboard,
    /// Abre as configurações.
    OpenSettings,
    /// Vai para a notificação não lida mais recente.
    JumpToLatestUnread,
    /// Abre a command palette.
    Palette,
    /// Abre a palette filtrada por worktree.
    PaletteWorktree,
    /// Mostra ou oculta a sidebar.
    ToggleSidebar,
    /// Abre o inspetor de notificações.
    InspectorNotifications,
    /// Abre o inspetor de git.
    InspectorGit,
    /// Maximiza ou restaura o painel focado.
    TogglePaneZoom,
    /// Esconde a moldura da área de trabalho (sidebar, abas e status).
    ToggleFocusMode,
    /// Fila única de agentes/superfícies esperando você.
    Attention,
    /// Revisão da worktree ativa (diff, stage, commit).
    Review,
    /// Busca no terminal focado.
    Search,
    /// Salta para a worktree visível da posição 1.
    Worktree1,
    /// Salta para a worktree visível da posição 2.
    Worktree2,
    /// Salta para a worktree visível da posição 3.
    Worktree3,
    /// Salta para a worktree visível da posição 4.
    Worktree4,
    /// Salta para a worktree visível da posição 5.
    Worktree5,
    /// Salta para a worktree visível da posição 6.
    Worktree6,
    /// Salta para a worktree visível da posição 7.
    Worktree7,
    /// Salta para a worktree visível da posição 8.
    Worktree8,
    /// Salta para a worktree visível da posição 9.
    Worktree9,
}

impl Shortcut {
    /// Todos os atalhos, na ordem da tela de Configurações.
    pub const ALL: [Self; 39] = [
        Self::NewTab,
        Self::CloseTab,
        Self::SplitRight,
        Self::SplitDown,
        Self::NextTab,
        Self::PreviousTab,
        Self::NextPane,
        Self::PreviousPane,
        Self::NextWorktree,
        Self::PreviousWorktree,
        Self::GrowWidth,
        Self::ShrinkWidth,
        Self::GrowHeight,
        Self::ShrinkHeight,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::CopySelection,
        Self::PasteClipboard,
        Self::OpenSettings,
        Self::JumpToLatestUnread,
        Self::Palette,
        Self::PaletteWorktree,
        Self::ToggleSidebar,
        Self::InspectorNotifications,
        Self::InspectorGit,
        Self::TogglePaneZoom,
        Self::ToggleFocusMode,
        Self::Attention,
        Self::Review,
        Self::Search,
        Self::Worktree1,
        Self::Worktree2,
        Self::Worktree3,
        Self::Worktree4,
        Self::Worktree5,
        Self::Worktree6,
        Self::Worktree7,
        Self::Worktree8,
        Self::Worktree9,
    ];

    /// Atalhos de salto para as nove primeiras worktrees visíveis.
    pub const WORKTREE_SHORTCUTS: [Self; 9] = [
        Self::Worktree1,
        Self::Worktree2,
        Self::Worktree3,
        Self::Worktree4,
        Self::Worktree5,
        Self::Worktree6,
        Self::Worktree7,
        Self::Worktree8,
        Self::Worktree9,
    ];

    /// Nome estável no arquivo de configuração (`shortcut.<nome>`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::NewTab => "new_tab",
            Self::CloseTab => "close_tab",
            Self::SplitRight => "split_right",
            Self::SplitDown => "split_down",
            Self::NextTab => "next_tab",
            Self::PreviousTab => "previous_tab",
            Self::NextPane => "next_pane",
            Self::PreviousPane => "previous_pane",
            Self::NextWorktree => "next_worktree",
            Self::PreviousWorktree => "previous_worktree",
            Self::GrowWidth => "grow_width",
            Self::ShrinkWidth => "shrink_width",
            Self::GrowHeight => "grow_height",
            Self::ShrinkHeight => "shrink_height",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
            Self::CopySelection => "copy_selection",
            Self::PasteClipboard => "paste_clipboard",
            Self::OpenSettings => "open_settings",
            Self::JumpToLatestUnread => "jump_to_latest_unread",
            Self::Palette => "palette",
            Self::PaletteWorktree => "palette_worktree",
            Self::ToggleSidebar => "toggle_sidebar",
            Self::InspectorNotifications => "inspector_notifications",
            Self::InspectorGit => "inspector_git",
            Self::TogglePaneZoom => "toggle_pane_zoom",
            Self::ToggleFocusMode => "toggle_focus_mode",
            Self::Attention => "attention",
            Self::Review => "review",
            Self::Search => "search",
            Self::Worktree1 => "worktree_1",
            Self::Worktree2 => "worktree_2",
            Self::Worktree3 => "worktree_3",
            Self::Worktree4 => "worktree_4",
            Self::Worktree5 => "worktree_5",
            Self::Worktree6 => "worktree_6",
            Self::Worktree7 => "worktree_7",
            Self::Worktree8 => "worktree_8",
            Self::Worktree9 => "worktree_9",
        }
    }

    /// Rótulo da linha na tela de Configurações.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::NewTab => "nova aba",
            Self::CloseTab => "fechar aba",
            Self::SplitRight => "dividir à direita",
            Self::SplitDown => "dividir abaixo",
            Self::NextTab => "próxima aba",
            Self::PreviousTab => "aba anterior",
            Self::NextPane => "próximo painel",
            Self::PreviousPane => "painel anterior",
            Self::NextWorktree => "próxima worktree",
            Self::PreviousWorktree => "worktree anterior",
            Self::GrowWidth => "alargar painel",
            Self::ShrinkWidth => "estreitar painel",
            Self::GrowHeight => "aumentar altura",
            Self::ShrinkHeight => "diminuir altura",
            Self::ZoomIn => "aumentar fonte",
            Self::ZoomOut => "diminuir fonte",
            Self::CopySelection => "copiar seleção",
            Self::PasteClipboard => "colar",
            Self::OpenSettings => "configurações",
            Self::JumpToLatestUnread => "ir para a não lida",
            Self::Palette => "paleta de comandos",
            Self::PaletteWorktree => "ir para worktree",
            Self::ToggleSidebar => "mostrar/ocultar sidebar",
            Self::InspectorNotifications => "inspetor de notificações",
            Self::InspectorGit => "inspetor de git",
            Self::TogglePaneZoom => "maximizar painel",
            Self::ToggleFocusMode => "modo foco",
            Self::Attention => "atenção",
            Self::Review => "revisão",
            Self::Search => "buscar no terminal",
            Self::Worktree1 => "ir para a worktree 1",
            Self::Worktree2 => "ir para a worktree 2",
            Self::Worktree3 => "ir para a worktree 3",
            Self::Worktree4 => "ir para a worktree 4",
            Self::Worktree5 => "ir para a worktree 5",
            Self::Worktree6 => "ir para a worktree 6",
            Self::Worktree7 => "ir para a worktree 7",
            Self::Worktree8 => "ir para a worktree 8",
            Self::Worktree9 => "ir para a worktree 9",
        }
    }

    /// Chord padrão, no formato do `Keystroke::parse`.
    #[must_use]
    pub fn default_chord(self) -> &'static str {
        match self {
            Self::NewTab => "ctrl-alt-t",
            Self::CloseTab => "ctrl-alt-w",
            Self::SplitRight => "ctrl-alt-r",
            // Todo atalho é `Ctrl+Alt+…`: não depende de `Shift` (o backend Wayland não o reporta no
            // chord com segurança, `AGENTS.md`) e não rouba do shell `Ctrl+T`/`Ctrl+D`/`Ctrl+W`.
            Self::SplitDown => "ctrl-alt-b",
            Self::NextTab => "ctrl-alt-pagedown",
            Self::PreviousTab => "ctrl-alt-pageup",
            Self::NextPane => "ctrl-alt-right",
            Self::PreviousPane => "ctrl-alt-left",
            // Setas seguem a lista: ↑ sobe (anterior), ↓ desce (próxima).
            Self::NextWorktree => "ctrl-alt-down",
            Self::PreviousWorktree => "ctrl-alt-up",
            Self::GrowWidth => "ctrl-alt-]",
            Self::ShrinkWidth => "ctrl-alt-[",
            Self::GrowHeight => "ctrl-alt-=",
            Self::ShrinkHeight => "ctrl-alt--",
            Self::ZoomIn => "ctrl-alt-i",
            Self::ZoomOut => "ctrl-alt-o",
            Self::CopySelection => "ctrl-alt-c",
            Self::PasteClipboard => "ctrl-alt-v",
            Self::OpenSettings => "ctrl-alt-,",
            // `02` §9 pede `⇧⌘U`; o backend Wayland não reporta `Shift` no chord, então o padrão é
            // `Ctrl+Alt+U` (`AGENTS.md`).
            Self::JumpToLatestUnread => "ctrl-alt-u",
            // `02` §5 pede `⇧⌘P`; Wayland não reporta `Shift` no chord e `Ctrl+P` é do shell.
            Self::Palette => "ctrl-alt-p",
            Self::PaletteWorktree => "ctrl-alt-k",
            Self::ToggleSidebar => "ctrl-alt-h",
            Self::InspectorNotifications => "ctrl-alt-n",
            Self::InspectorGit => "ctrl-alt-g",
            Self::TogglePaneZoom => "ctrl-alt-z",
            Self::ToggleFocusMode => "ctrl-alt-f",
            Self::Attention => "ctrl-alt-a",
            Self::Review => "ctrl-alt-e",
            Self::Search => "ctrl-alt-s",
            Self::Worktree1 => "ctrl-alt-1",
            Self::Worktree2 => "ctrl-alt-2",
            Self::Worktree3 => "ctrl-alt-3",
            Self::Worktree4 => "ctrl-alt-4",
            Self::Worktree5 => "ctrl-alt-5",
            Self::Worktree6 => "ctrl-alt-6",
            Self::Worktree7 => "ctrl-alt-7",
            Self::Worktree8 => "ctrl-alt-8",
            Self::Worktree9 => "ctrl-alt-9",
        }
    }

    /// Posição em [`Shortcuts`].
    fn index(self) -> usize {
        Shortcut::ALL
            .iter()
            .position(|shortcut| *shortcut == self)
            .unwrap_or(0)
    }

    /// Binding do GPUI para o chord dado. O chord já foi validado por `Shortcuts::set`.
    fn binding(self, chord: &str) -> KeyBinding {
        let context = Some(CONTEXT);
        match self {
            Self::NewTab => KeyBinding::new(chord, NewTab, context),
            Self::CloseTab => KeyBinding::new(chord, CloseTab, context),
            Self::SplitRight => KeyBinding::new(chord, SplitRight, context),
            Self::SplitDown => KeyBinding::new(chord, SplitDown, context),
            Self::NextTab => KeyBinding::new(chord, NextTab, context),
            Self::PreviousTab => KeyBinding::new(chord, PreviousTab, context),
            Self::NextPane => KeyBinding::new(chord, NextPane, context),
            Self::PreviousPane => KeyBinding::new(chord, PreviousPane, context),
            Self::NextWorktree => KeyBinding::new(chord, NextWorktree, context),
            Self::PreviousWorktree => KeyBinding::new(chord, PreviousWorktree, context),
            Self::GrowWidth => KeyBinding::new(chord, GrowWidth, context),
            Self::ShrinkWidth => KeyBinding::new(chord, ShrinkWidth, context),
            Self::GrowHeight => KeyBinding::new(chord, GrowHeight, context),
            Self::ShrinkHeight => KeyBinding::new(chord, ShrinkHeight, context),
            Self::ZoomIn => KeyBinding::new(chord, ZoomIn, context),
            Self::ZoomOut => KeyBinding::new(chord, ZoomOut, context),
            Self::CopySelection => KeyBinding::new(chord, CopySelection, context),
            Self::PasteClipboard => KeyBinding::new(chord, PasteClipboard, context),
            Self::OpenSettings => KeyBinding::new(chord, OpenSettings, context),
            Self::JumpToLatestUnread => KeyBinding::new(chord, JumpToLatestUnread, context),
            Self::Palette => KeyBinding::new(chord, Palette, context),
            Self::PaletteWorktree => KeyBinding::new(chord, PaletteWorktree, context),
            Self::ToggleSidebar => KeyBinding::new(chord, ToggleSidebar, context),
            Self::InspectorNotifications => KeyBinding::new(chord, InspectorNotifications, context),
            Self::InspectorGit => KeyBinding::new(chord, InspectorGit, context),
            Self::TogglePaneZoom => KeyBinding::new(chord, TogglePaneZoom, context),
            Self::ToggleFocusMode => KeyBinding::new(chord, ToggleFocusMode, context),
            Self::Attention => KeyBinding::new(chord, Attention, context),
            Self::Review => KeyBinding::new(chord, Review, context),
            Self::Search => KeyBinding::new(chord, Search, context),
            Self::Worktree1 => KeyBinding::new(chord, Worktree1, context),
            Self::Worktree2 => KeyBinding::new(chord, Worktree2, context),
            Self::Worktree3 => KeyBinding::new(chord, Worktree3, context),
            Self::Worktree4 => KeyBinding::new(chord, Worktree4, context),
            Self::Worktree5 => KeyBinding::new(chord, Worktree5, context),
            Self::Worktree6 => KeyBinding::new(chord, Worktree6, context),
            Self::Worktree7 => KeyBinding::new(chord, Worktree7, context),
            Self::Worktree8 => KeyBinding::new(chord, Worktree8, context),
            Self::Worktree9 => KeyBinding::new(chord, Worktree9, context),
        }
    }
}

/// Chord escolhido para cada atalho, na ordem de [`Shortcut::ALL`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcuts {
    /// Um chord por atalho, sempre válido e sem repetição.
    chords: [String; Shortcut::ALL.len()],
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            chords: Shortcut::ALL.map(|shortcut| shortcut.default_chord().to_owned()),
        }
    }
}

impl Shortcuts {
    /// Chord em uso pelo atalho.
    #[must_use]
    pub fn chord(&self, shortcut: Shortcut) -> &str {
        &self.chords[shortcut.index()]
    }

    /// Impressão digital dos chords: caches de rótulos (palette, dicas) comparam isto.
    #[must_use]
    pub fn assinatura(&self) -> u64 {
        use std::hash::{Hash, Hasher};

        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.chords.hash(&mut hasher);
        hasher.finish()
    }

    /// Troca o chord. Recusa chord inválido — `KeyBinding::new` entra em pânico com string
    /// malformada — e chord sem Ctrl e Alt juntos, que roubaria a digitação do terminal.
    pub fn set(&mut self, shortcut: Shortcut, chord: &str) -> bool {
        if !usable(chord) {
            return false;
        }

        self.chords[shortcut.index()] = chord.to_owned();
        true
    }

    /// Volta o atalho ao padrão.
    pub fn reset(&mut self, shortcut: Shortcut) {
        self.chords[shortcut.index()] = shortcut.default_chord().to_owned();
    }

    /// Volta todos ao padrão.
    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    /// Quem já usa o chord, se alguém usa (a tela recusa o conflito).
    #[must_use]
    pub fn owner(&self, shortcut: Shortcut, chord: &str) -> Option<Shortcut> {
        let keystroke = parse(chord)?;

        Shortcut::ALL
            .into_iter()
            .find(|other| *other != shortcut && same(self.chord(*other), &keystroke))
    }
}

/// Os bindings do app passam a valer os chords de `shortcuts`.
///
/// `clear_key_bindings` zera tudo — inclusive os padrões —, então a lista nova vai inteira num
/// `bind_keys` só: ou o app fica com todos os atalhos, ou com nenhum.
pub fn apply(cx: &mut App, shortcuts: &Shortcuts) {
    cx.clear_key_bindings();
    cx.bind_keys(Shortcut::ALL.map(|shortcut| shortcut.binding(shortcuts.chord(shortcut))));
}

/// Chord em vigor, escrito para a UI (`ctrl-alt-p` → `Ctrl+Alt+P`).
#[must_use]
pub fn label(shortcuts: &Shortcuts, shortcut: Shortcut) -> String {
    shortcuts
        .chord(shortcut)
        .split('-')
        .map(|parte| match parte {
            "ctrl" => "Ctrl".to_owned(),
            "alt" => "Alt".to_owned(),
            "shift" => "Shift".to_owned(),
            "pagedown" => "PageDown".to_owned(),
            "pageup" => "PageUp".to_owned(),
            "left" => "←".to_owned(),
            "right" => "→".to_owned(),
            "up" => "↑".to_owned(),
            "down" => "↓".to_owned(),
            outra => outra.to_uppercase(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// O atalho que responde por este chord, se for do app.
#[must_use]
pub fn resolve(keystroke: &Keystroke, shortcuts: &Shortcuts) -> Option<Shortcut> {
    Shortcut::ALL
        .into_iter()
        .find(|shortcut| same(shortcuts.chord(*shortcut), keystroke))
}

/// Chord que pode virar atalho: parseia e tem Ctrl **e** Alt (tecla solta ou Alt+letra roubaria
/// o terminal/readline).
#[must_use]
pub fn usable(chord: &str) -> bool {
    parse(chord).is_some_and(|keystroke| keystroke.modifiers.control && keystroke.modifiers.alt)
}

/// Chord em `Keystroke`.
fn parse(chord: &str) -> Option<Keystroke> {
    Keystroke::parse(chord).ok()
}

/// Compara tecla e modificadores, não a string: `ctrl-alt-b` vale escrito em qualquer ordem e
/// o `key_char` do evento (que vem do layout) não conta.
fn same(chord: &str, keystroke: &Keystroke) -> bool {
    parse(chord)
        .is_some_and(|saved| saved.key == keystroke.key && saved.modifiers == keystroke.modifiers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_padrao_e_um_chord_valido() {
        for shortcut in Shortcut::ALL {
            let chord = shortcut.default_chord();
            assert!(usable(chord), "{}: {chord}", shortcut.name());
        }
    }

    #[test]
    fn salto_de_worktree_e_busca_tem_ctrl_alt_e_numero() {
        let shortcuts = Shortcuts::default();
        for (indice, shortcut) in Shortcut::WORKTREE_SHORTCUTS.into_iter().enumerate() {
            let numero = indice + 1;
            assert_eq!(shortcuts.chord(shortcut), format!("ctrl-alt-{numero}"));
            assert_eq!(label(&shortcuts, shortcut), format!("Ctrl+Alt+{numero}"));
        }
        assert_eq!(shortcuts.chord(Shortcut::Search), "ctrl-alt-s");
        assert_eq!(label(&shortcuts, Shortcut::Search), "Ctrl+Alt+S");
    }

    #[test]
    fn todo_padrao_tem_ctrl_e_alt() {
        // Três teclas em todo atalho: `Ctrl+Alt+…` não depende de `Shift` (que o backend Wayland
        // não reporta no chord com segurança) nem rouba do shell `Ctrl+T`/`Ctrl+D`/`Ctrl+W`.
        for shortcut in Shortcut::ALL {
            let keystroke = parse(shortcut.default_chord()).expect("chord válido");
            assert!(
                keystroke.modifiers.control
                    && keystroke.modifiers.alt
                    && !keystroke.modifiers.shift,
                "{}: {}",
                shortcut.name(),
                shortcut.default_chord()
            );
        }
    }

    #[test]
    fn padroes_nao_se_repetem() {
        let shortcuts = Shortcuts::default();

        for shortcut in Shortcut::ALL {
            assert_eq!(
                shortcuts.owner(shortcut, shortcuts.chord(shortcut)),
                None,
                "{}",
                shortcut.name()
            );
        }
    }

    #[test]
    fn resolve_acha_cada_atalho_pelo_chord() {
        let shortcuts = Shortcuts::default();

        for shortcut in Shortcut::ALL {
            let keystroke = parse(shortcuts.chord(shortcut)).expect("chord válido");
            assert_eq!(resolve(&keystroke, &shortcuts), Some(shortcut));
        }
    }

    #[test]
    fn ciclo_de_worktrees_tem_chord_proprio() {
        let shortcuts = Shortcuts::default();
        assert_eq!(
            resolve(&parse("ctrl-alt-up").expect("chord"), &shortcuts),
            Some(Shortcut::PreviousWorktree)
        );
        assert_eq!(
            resolve(&parse("ctrl-alt-down").expect("chord"), &shortcuts),
            Some(Shortcut::NextWorktree)
        );
        assert_eq!(label(&shortcuts, Shortcut::NextWorktree), "Ctrl+Alt+↓");
        assert_eq!(label(&shortcuts, Shortcut::PreviousWorktree), "Ctrl+Alt+↑");
    }

    #[test]
    fn chord_trocado_deixa_de_resolver_no_antigo() {
        let mut shortcuts = Shortcuts::default();
        assert!(shortcuts.set(Shortcut::NewTab, "ctrl-alt-n"));

        let antigo = parse("ctrl-alt-t").expect("chord válido");
        let novo = parse("ctrl-alt-n").expect("chord válido");

        assert_eq!(resolve(&antigo, &shortcuts), None);
        assert_eq!(resolve(&novo, &shortcuts), Some(Shortcut::NewTab));
    }

    #[test]
    fn chord_sem_ctrl_ou_alt_e_recusado() {
        let mut shortcuts = Shortcuts::default();

        assert!(!shortcuts.set(Shortcut::NewTab, "t"));
        assert!(!shortcuts.set(Shortcut::NewTab, "shift-t"));
        assert!(!shortcuts.set(Shortcut::NewTab, "alt-b"));
        assert!(!shortcuts.set(Shortcut::NewTab, "ctrl-b"));
        assert!(!shortcuts.set(Shortcut::NewTab, "nada-a-ver"));
        assert_eq!(shortcuts.chord(Shortcut::NewTab), "ctrl-alt-t");
    }

    #[test]
    fn owner_aponta_quem_usa_o_chord() {
        let shortcuts = Shortcuts::default();

        assert_eq!(
            shortcuts.owner(Shortcut::NewTab, "ctrl-alt-w"),
            Some(Shortcut::CloseTab)
        );
        // O próprio dono não conta como conflito.
        assert_eq!(shortcuts.owner(Shortcut::NewTab, "ctrl-alt-t"), None);
        // Escrito em outra ordem ainda é o mesmo chord.
        assert_eq!(
            shortcuts.owner(Shortcut::SplitRight, "alt-ctrl-b"),
            Some(Shortcut::SplitDown)
        );
    }

    #[test]
    fn reset_volta_ao_padrao() {
        let mut shortcuts = Shortcuts::default();
        shortcuts.set(Shortcut::NewTab, "ctrl-alt-n");

        shortcuts.reset(Shortcut::NewTab);
        assert_eq!(shortcuts.chord(Shortcut::NewTab), "ctrl-alt-t");

        shortcuts.set(Shortcut::CloseTab, "ctrl-alt-g");
        shortcuts.reset_all();
        assert_eq!(shortcuts, Shortcuts::default());
    }
}
