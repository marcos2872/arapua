//! Mapa de atalhos do app.
//!
//! Adaptação de `specs/001-arapua/02-interface-e-aparencia.md` §9 do macOS para Linux: ⌘ vira
//! Ctrl, ⌥ vira Alt. O `Ctrl+W` (fechar aba) é o mesmo chord que o shell usa para apagar palavra;
//! quando o terminal entrar, o `libghostty` recebe o chord primeiro e o app só atua fora dele —
//! ver riscos em `plan.md`.

use gpui::{App, KeyBinding};

use crate::actions::{
    CloseTab, GrowHeight, GrowWidth, NewTab, NextPane, NextTab, PreviousPane, PreviousTab,
    ShrinkHeight, ShrinkWidth, SplitDown, SplitRight,
};

/// Registra os atalhos padrão.
pub fn bind_defaults(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-t", NewTab, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", CloseTab, Some(CONTEXT)),
        KeyBinding::new("ctrl-d", SplitRight, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-d", SplitDown, Some(CONTEXT)),
        KeyBinding::new("ctrl-tab", NextTab, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-tab", PreviousTab, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-right", NextPane, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-left", PreviousPane, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-=", GrowWidth, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift--", ShrinkWidth, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-=", GrowHeight, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt--", ShrinkHeight, Some(CONTEXT)),
    ]);
}

/// Identificador do contexto de teclado da janela principal.
pub const CONTEXT: &str = "Arapua";
