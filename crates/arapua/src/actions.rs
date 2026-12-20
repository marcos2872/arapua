//! Ações de teclado do app.
//!
//! Cada ação é um evento de UI sem payload; o `Root` traduz para `core_state::Event`. Os atalhos
//! ficam em `crate::keymap`.

use gpui::actions;

actions!(
    arapua,
    [
        /// Nova aba no painel focado (Ctrl+Alt+T).
        NewTab,
        /// Fecha a aba selecionada (Ctrl+Alt+W).
        CloseTab,
        /// Divide o painel à direita (Ctrl+Alt+R).
        SplitRight,
        /// Divide o painel abaixo (Ctrl+Alt+B).
        SplitDown,
        /// Próxima aba do painel focado (Ctrl+Alt+PageDown).
        NextTab,
        /// Aba anterior do painel focado (Ctrl+Alt+PageUp).
        PreviousTab,
        /// Próximo painel (Ctrl+Alt+→).
        NextPane,
        /// Painel anterior (Ctrl+Alt+←).
        PreviousPane,
        /// Próxima worktree (Ctrl+Alt+↓).
        NextWorktree,
        /// Worktree anterior (Ctrl+Alt+↑).
        PreviousWorktree,
        /// Engorda o painel na horizontal (Ctrl+Alt+]).
        GrowWidth,
        /// Encolhe o painel na horizontal (Ctrl+Alt+[).
        ShrinkWidth,
        /// Engorda o painel na vertical (Ctrl+Alt+=).
        GrowHeight,
        /// Encolhe o painel na vertical (Ctrl+Alt+-).
        ShrinkHeight,
        /// Aumenta a fonte do terminal (Ctrl+Alt+I).
        ZoomIn,
        /// Diminui a fonte do terminal (Ctrl+Alt+O).
        ZoomOut,
        /// Abre a tela de Configurações (Ctrl+Alt+,).
        OpenSettings,
        /// Copia a seleção do terminal (Ctrl+Alt+C).
        CopySelection,
        /// Cola no terminal (Ctrl+Alt+V).
        PasteClipboard,
        /// Vai para a notificação não lida mais recente (Ctrl+Alt+U).
        JumpToLatestUnread,
        /// Abre a command palette (Ctrl+Alt+P).
        Palette,
        /// Abre a palette já filtrada por worktree (Ctrl+Alt+K).
        PaletteWorktree,
        /// Mostra/oculta a sidebar (Ctrl+Alt+H).
        ToggleSidebar,
        /// Abre o inspetor de notificações (Ctrl+Alt+N).
        InspectorNotifications,
        /// Abre o inspetor de git (Ctrl+Alt+G).
        InspectorGit,
        /// Maximiza/restaura o painel focado (Ctrl+Alt+Z).
        TogglePaneZoom,
        /// Modo foco: esconde sidebar, abas e barra de status (Ctrl+Alt+F).
        ToggleFocusMode,
        /// Fila de atenção: agentes/superfícies esperando você (Ctrl+Alt+A).
        Attention,
        /// Revisão da worktree ativa: diff, stage e commit (Ctrl+Alt+E).
        Review,
    ]
);
