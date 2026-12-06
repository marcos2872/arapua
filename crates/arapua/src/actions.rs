//! Ações de teclado do app.
//!
//! Cada ação é um evento de UI sem payload; o `Root` traduz para `core_state::Event`. Os atalhos
//! ficam em `crate::keymap`.

use gpui::actions;

actions!(
    arapua,
    [
        /// Nova aba no painel focado.
        NewTab,
        /// Fecha a aba selecionada.
        CloseTab,
        /// Divide o painel à direita.
        SplitRight,
        /// Divide o painel abaixo.
        SplitDown,
        /// Próxima aba do painel focado.
        NextTab,
        /// Aba anterior do painel focado.
        PreviousTab,
        /// Próximo painel.
        NextPane,
        /// Painel anterior.
        PreviousPane,
        /// Engorda o painel na horizontal (Ctrl+Shift+=).
        GrowWidth,
        /// Encolhe o painel na horizontal (Ctrl+Shift+-).
        ShrinkWidth,
        /// Engorda o painel na vertical (Ctrl+Alt+=).
        GrowHeight,
        /// Encolhe o painel na vertical (Ctrl+Alt+-).
        ShrinkHeight,
        /// Aumenta a fonte do terminal (Ctrl+=).
        ZoomIn,
        /// Diminui a fonte do terminal (Ctrl+-).
        ZoomOut,
        /// Abre a tela de Configurações (Ctrl+,).
        OpenSettings,
        /// Copia a seleção do terminal (Ctrl+Shift+C).
        CopySelection,
        /// Cola no terminal (Ctrl+Shift+V).
        PasteClipboard,
        /// Vai para a notificação não lida mais recente (Ctrl+Alt+U).
        JumpToLatestUnread,
    ]
);
