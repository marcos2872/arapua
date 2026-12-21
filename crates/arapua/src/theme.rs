//! Paleta e medidas do app.
//!
//! As cores vivem numa variante de [`Palette`] (escura ou clara) escolhida em tempo de execução
//! pela configuração; os componentes recebem `&Palette` e não conhecem `theme::*` de cor. Medidas
//! continuam constantes: não mudam com o tema.

/// Cores de uma variante do tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Fundo da janela (o tile da marca).
    pub background: u32,
    /// Superfície de painéis, sidebar e barra de título.
    pub surface: u32,
    /// Superfície sob o mouse (hover de botões e linhas).
    pub surface_hover: u32,
    /// Fundo tênue de acento para seleção (palette, navegação ativa, linhas).
    pub accent_soft: u32,
    /// Borda de controle (botão, campo, cartão): precisa de 3:1.
    pub border: u32,
    /// Linha estrutural entre seções, painéis e linhas: discreta, sem competir com controles.
    pub divider: u32,
    /// Texto principal.
    pub text: u32,
    /// Texto secundário (rótulos e estado vazio).
    pub text_muted: u32,
    /// Âmbar da marca: foco, seleção e destaque.
    pub accent: u32,
    /// Cor de frente padrão do terminal.
    pub terminal_fg: u32,
    /// Cor de fundo do terminal.
    pub terminal_bg: u32,
    /// Cor da célula sob o cursor.
    pub terminal_cursor: u32,
    /// Fundo de texto selecionado.
    pub selection_bg: u32,
    /// Falha (log de erro, aviso de limite).
    pub danger: u32,
    /// Atenção (log de aviso, fps abaixo da meta).
    pub warning: u32,
    /// Confirmação (log de sucesso, fps na meta).
    pub success: u32,
    /// Agente trabalhando (a não lida não pinta a marca: fica na dica e no popover).
    pub info: u32,
}

impl Palette {
    /// Tema escuro: grafite frio da estação de comando, com o âmbar da marca como sinal.
    pub const DARK: Self = Self {
        background: 0x0E1013,
        surface: 0x15181D,
        surface_hover: 0x1E232A,
        accent_soft: 0x382E22,
        border: 0x646E7A,
        divider: 0x2C323B,
        text: 0xE8ECEF,
        text_muted: 0xA0A9B3,
        accent: 0xF2A33C,
        terminal_fg: 0xDDE2E7,
        terminal_bg: 0x0A0C0F,
        terminal_cursor: 0xF2A33C,
        selection_bg: 0x344A66,
        danger: 0xF05A60,
        warning: 0xE6B24A,
        success: 0x58B96D,
        info: 0x5DA0FF,
    };

    /// Tema claro: papel frio, com o âmbar escurecido para manter contraste no texto.
    pub const LIGHT: Self = Self {
        background: 0xF2F3F5,
        surface: 0xFFFFFF,
        surface_hover: 0xE6E9EE,
        accent_soft: 0xEFE7DB,
        border: 0x7C8590,
        divider: 0xD5DAE1,
        text: 0x171A1F,
        text_muted: 0x5D6672,
        // Escurecido o bastante para passar AA (4,5:1) como texto nos três fundos do tema.
        accent: 0x8A5600,
        terminal_fg: 0x262A30,
        terminal_bg: 0xFAFBFC,
        terminal_cursor: 0x8A5600,
        selection_bg: 0xC7D5EC,
        danger: 0xC03036,
        warning: 0x825B00,
        success: 0x2A7040,
        info: 0x1F5FB8,
    };
}

/// Altura da barra de título.
pub const TITLE_BAR_HEIGHT: f32 = 40.0;
/// Altura do strip de abas de um painel.
pub const TAB_STRIP_HEIGHT: f32 = 34.0;
/// Altura da barra de status.
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
/// Lado dos botões de controle da janela.
pub const CONTROL_SIZE: f32 = 28.0;
/// Raio de canto pequeno (botões e chips): quase reto, a geometria da estação.
pub const RADIUS_SM: f32 = 4.0;
/// Lado dos ícones.
pub const ICON_SIZE: f32 = 16.0;
/// Lado dos ícones dentro de chips.
pub const ICON_SIZE_SM: f32 = 13.0;
/// Área de hit do divisor de splits/sidebar (a linha visível tem 1 px).
pub const DIVIDER: f32 = 6.0;
/// Diâmetro e espaçamento dos três pontos da alça de arraste do divisor.
pub const DIVIDER_DOT_SIZE: f32 = 2.0;
pub const DIVIDER_DOT_GAP: f32 = 2.0;
/// Largura do popover do menu principal.
pub const MENU_WIDTH: f32 = 264.0;

/// Teto do chip de conta na barra de título: login comprido trunca em vez de empurrar os botões.
pub const TITLE_CHIP_MAX_WIDTH: f32 = 220.0;

/// Largura padrão e arrastável do painel de inspetor (`02` §4).
pub const INSPECTOR_WIDTH: f32 = 320.0;
/// Menor largura aceita para o inspetor.
pub const INSPECTOR_MIN_WIDTH: f32 = 240.0;
/// Maior largura aceita para o inspetor.
pub const INSPECTOR_MAX_WIDTH: f32 = 720.0;
/// Largura máxima do inspetor quando ele flutua sobre o workspace estreito.
pub const INSPECTOR_OVERLAY_MAX_WIDTH: f32 = 420.0;
/// Espaço mínimo para o terminal antes de o inspetor sair do fluxo horizontal.
pub const WORKSPACE_MIN_WIDTH: f32 = 360.0;

/// Largura do cartão da command palette.
pub const PALETTE_WIDTH: f32 = 560.0;
/// Largura do overlay de atenção.
pub const ATTENTION_WIDTH: f32 = 460.0;
/// Altura da lista de atenção.
pub const ATTENTION_LIST_HEIGHT: f32 = 280.0;
/// Largura do overlay de revisão.
pub const REVIEW_WIDTH: f32 = 760.0;
/// Largura da coluna de arquivos da revisão.
pub const REVIEW_LIST_WIDTH: f32 = 240.0;
/// Altura do diff na revisão.
pub const REVIEW_DIFF_HEIGHT: f32 = 360.0;
/// Largura do overlay de broadcast.
pub const BROADCAST_WIDTH: f32 = 480.0;

/// Largura da barra flutuante de busca do terminal.
pub const SEARCH_BAR_WIDTH: f32 = 320.0;

/// Altura fixa da grade de temas do terminal nas Configurações (rola dentro).
pub const SETTINGS_THEME_GRID_HEIGHT: f32 = 320.0;

/// Quantos itens a palette mostra por vez (o bastante para filtrar; sem rolagem).
pub const PALETTE_MAX_ITENS: usize = 9;

/// Espaçamento pequeno (dentro de uma linha de lista).
pub const SPACE_S: f32 = 8.0;

/// Espaçamento médio (entre blocos de um painel).
pub const SPACE_M: f32 = 12.0;
/// Largura da coluna de navegação da tela de Configurações.
pub const SETTINGS_NAV_WIDTH: f32 = 200.0;
/// Largura máxima da coluna de conteúdo de Configurações (medida de leitura).
pub const SETTINGS_CONTENT_MAX_WIDTH: f32 = 840.0;
/// Altura da lista de bases do diálogo de worktree nova (cabe na janela mínima de 400 px).
pub const NEW_WORKTREE_LIST_HEIGHT: f32 = 112.0;
/// Altura mínima do registro na seção `dev`: espaço para acompanhar logs enquanto o app roda.
pub const LOG_MIN_HEIGHT: f32 = 560.0;
/// Pilha de fontes do terminal: mono do sistema primeiro, depois fallback para símbolos e emoji.
///
/// `JetBrainsMono Nerd Font` é a JetBrains Mono com os ícones de TUI colados dentro (instalada por
/// `make fonte`) — a mesma família que o Ghostty usa aqui. Sem ela vale a JetBrains Mono pura, e
/// sem o fallback emoji (logo do pi) e ícone viram buraco na tela.
pub const TERMINAL_FONT_FAMILY: &str = "JetBrainsMono Nerd Font";
/// Fallback de glifos (mono comum, símbolos, emoji) — o GPUI recebe isso por `Font::fallbacks`.
///
/// O avanço de um glifo de fallback nunca é 0,6 em; o desenho força cada célula na coluna certa
/// (`shape_line(..., Some(largura))`), então aqui o que importa é a fonte existir.
pub const TERMINAL_FONT_FALLBACKS: [&str; 4] = [
    "JetBrains Mono",
    "Noto Color Emoji",
    "Symbols Nerd Font Mono",
    "DejaVu Sans Mono",
];
/// Tamanho da fonte monoespaçada do terminal.
pub const TERMINAL_FONT_SIZE: f32 = 13.0;
/// Altura da linha do terminal, como razão do tamanho da fonte.
pub const TERMINAL_LINE_RATIO: f32 = 1.4;
/// Espessura do traço das molduras que o app desenha (`ui::box_draw`), em pixels.
pub const TERMINAL_LINE_THICKNESS: f32 = 1.0;
/// Largura padrão da sidebar.
pub const SIDEBAR_WIDTH: f32 = 260.0;
/// Padding interno do terminal, em pixels (usado no desenho e no cálculo de colunas).
pub const TERMINAL_PADDING: f32 = 8.0;
/// Diâmetro da marca de agente e do ponto de não lida.
pub const AGENT_BADGE_SIZE: f32 = 14.0;
/// Largura mínima da sidebar.
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
/// Largura máxima da sidebar.
pub const SIDEBAR_MAX_WIDTH: f32 = 520.0;

/// Altura padrão de um controle (botão, campo, item de menu).
pub const CONTROL_HEIGHT: f32 = 28.0;

/// Altura dos controles pequenos (chips, botão `sm`).
pub const CONTROL_SM: f32 = 24.0;

/// Altura de uma linha de lista.
pub const LIST_ROW_HEIGHT: f32 = 30.0;

/// Espaço mínimo (dentro de um chip, entre um ícone e o texto).
pub const SPACE_XS: f32 = 4.0;

/// Texto micro (contagem de notificação, inicial do agente): não escala com o rem.
pub const MICRO_TEXT: f32 = 9.0;

/// Ponto de estado (presença de agente, status de script), em pixels.
pub const DOT_SIZE: f32 = 6.0;

/// Espaço grande (padding de cartão, respiro entre blocos).
pub const SPACE_L: f32 = 16.0;

/// Largura de um cartão de camada modal.
pub const CARD_WIDTH: f32 = 420.0;

/// Largura do rótulo de uma linha de Configurações.
pub const LABEL_WIDTH: f32 = 200.0;

/// Véu escuro atrás de uma camada modal.
pub const OVERLAY_SCRIM: u32 = 0x0000_00B0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variantes_diferem_no_texto_e_no_fundo() {
        assert_ne!(Palette::DARK.background, Palette::LIGHT.background);
        assert_ne!(Palette::DARK.text, Palette::LIGHT.text);
        assert_ne!(Palette::DARK.accent, Palette::LIGHT.accent);
    }

    #[test]
    fn medidas_do_kit_sao_coerentes() {
        // O controle pequeno não pode passar do padrão, e todo espaço é múltiplo de 2 (medida
        // solta nova denuncia o descuido na hora).
        const { assert!(CONTROL_SM < CONTROL_HEIGHT) };
        const { assert!(LIST_ROW_HEIGHT >= CONTROL_HEIGHT) };
        for espaco in [SPACE_XS, SPACE_S, SPACE_M, SPACE_L] {
            assert_eq!(espaco % 2.0, 0.0, "espaço fora da grade: {espaco}");
        }
    }

    #[test]
    fn texto_no_rem_maximo_cabe_nos_controles_fixos() {
        // `app_font_size` vai até 20 (rem); `text_sm` é 0,875 rem e a altura de linha padrão do
        // GPUI fica em torno de 1,2. Os controles têm altura fixa em pixels.
        let rem = crate::settings::APP_FONT_SIZE_MAX;
        let linha = 0.875 * rem * 1.2;
        for altura in [
            CONTROL_SM,
            CONTROL_HEIGHT,
            LIST_ROW_HEIGHT,
            TAB_STRIP_HEIGHT,
            STATUS_BAR_HEIGHT,
            TITLE_BAR_HEIGHT,
        ] {
            assert!(
                linha <= altura,
                "texto de {linha:.1} px não cabe em {altura} px"
            );
        }
    }

    #[test]
    fn texto_e_fundo_tem_contraste_nas_duas_variantes() {
        // Contraste WCAG: (L1 + 0,05) / (L2 + 0,05), com a luminância relativa.
        fn luminancia(color: u32) -> f32 {
            let canal = |shift: u32| {
                let v = ((color >> shift) & 0xff) as f32 / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * canal(16) + 0.7152 * canal(8) + 0.0722 * canal(0)
        }
        fn contraste(a: u32, b: u32) -> f32 {
            let (a, b) = (luminancia(a), luminancia(b));
            let (maior, menor) = if a > b { (a, b) } else { (b, a) };
            (maior + 0.05) / (menor + 0.05)
        }

        for palette in [Palette::DARK, Palette::LIGHT] {
            // Texto normal sobre cada fundo do tema.
            for fundo in [palette.background, palette.surface, palette.surface_hover] {
                for (nome, cor) in [
                    ("text", palette.text),
                    ("text_muted", palette.text_muted),
                    ("accent", palette.accent),
                    ("danger", palette.danger),
                    ("warning", palette.warning),
                    ("success", palette.success),
                    ("info", palette.info),
                ] {
                    let razao = contraste(cor, fundo);
                    assert!(
                        razao >= 4.5,
                        "{nome} sobre {fundo:#08X} em {palette:?}: {razao:.2}:1"
                    );
                }
            }

            // Rótulo sobre preenchimento de acento (botão primário/selecionado).
            let razao = contraste(palette.background, palette.accent);
            assert!(razao >= 4.5, "rótulo sobre âmbar: {razao:.2}:1");

            // Texto e acento sobre o fundo tênue de seleção (palette, navegação ativa).
            for (nome, cor) in [
                ("text", palette.text),
                ("text_muted", palette.text_muted),
                ("accent", palette.accent),
            ] {
                let razao = contraste(cor, palette.accent_soft);
                assert!(
                    razao >= 4.5,
                    "{nome} sobre accent_soft em {palette:?}: {razao:.2}:1"
                );
            }

            // Cursor e grade do terminal.
            let razao = contraste(palette.terminal_fg, palette.terminal_bg);
            assert!(razao >= 4.5, "terminal: {razao:.2}:1");

            // Borda de controle/divisor: fronteira não-textual, mínimo 3:1.
            for fundo in [palette.background, palette.surface, palette.surface_hover] {
                let razao = contraste(palette.border, fundo);
                assert!(
                    razao >= 3.0,
                    "borda sobre {fundo:#08X} em {palette:?}: {razao:.2}:1"
                );
            }
        }
    }
}
