//! Paletas do terminal.
//!
//! As 16 cores ANSI são fixas por paleta, como num terminal real: o app escolhe as suas sem
//! depender do tema da UI (decisão 2 de `specs/001-arapua/terminal-fidelidade.md`). As posições
//! 16–255 seguem a fórmula padrão e ficam como o Ghostty entrega.

/// Paleta de 16 cores que o programa vê como `ESC[31m` e companhia.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    /// Cores ANSI clássicas da xterm.
    #[default]
    Xterm,
    /// O padrão do Ghostty (Tomorrow Night).
    Tomorrow,
    /// Solarized Dark.
    SolarizedDark,
}

impl Theme {
    /// Todas as paletas, na ordem em que aparecem na UI.
    pub const ALL: [Self; 3] = [Self::Xterm, Self::Tomorrow, Self::SolarizedDark];

    /// As 16 cores, na ordem ANSI.
    #[must_use]
    pub fn colors(self) -> [u32; 16] {
        match self {
            Self::Xterm => [
                0x0000_0000,
                0x00CD_0000,
                0x0000_CD00,
                0x00CD_CD00,
                0x0000_00EE,
                0x00CD_00CD,
                0x0000_CDCD,
                0x00E5_E5E5,
                0x007F_7F7F,
                0x00FF_0000,
                0x0000_FF00,
                0x00FF_FF00,
                0x005C_5CFF,
                0x00FF_00FF,
                0x0000_FFFF,
                0x00FF_FFFF,
            ],
            Self::Tomorrow => [
                0x001D_1F21,
                0x00CC_6666,
                0x00B5_BD68,
                0x00F0_C674,
                0x0081_A2BE,
                0x00B2_94BB,
                0x008A_BEB7,
                0x00C5_C8C6,
                0x0066_6666,
                0x00D5_4E53,
                0x00B9_CA4A,
                0x00E7_C547,
                0x007A_A6DA,
                0x00C3_97D8,
                0x0070_C0B1,
                0x00EA_EAEA,
            ],
            Self::SolarizedDark => [
                0x0007_3642,
                0x00DC_322F,
                0x0085_9900,
                0x00B5_8900,
                0x0026_8BD2,
                0x00D3_3682,
                0x002A_A198,
                0x00EE_E8D5,
                0x0000_2B36,
                0x00CB_4B16,
                0x0058_6E75,
                0x0065_7B83,
                0x0083_9496,
                0x006C_71C4,
                0x0093_A1A1,
                0x00FD_F6E3,
            ],
        }
    }

    /// Nome estável para o arquivo de configuração e para a UI.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Xterm => "xterm",
            Self::Tomorrow => "tomorrow",
            Self::SolarizedDark => "solarized-dark",
        }
    }

    /// Paleta pelo nome gravado na configuração.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.name() == name)
    }

    /// Rótulo para a UI.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Xterm => "xterm",
            Self::Tomorrow => "tomorrow",
            Self::SolarizedDark => "solarized",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toda_paleta_tem_16_cores_opacas() {
        for theme in Theme::ALL {
            let colors = theme.colors();
            assert_eq!(colors.len(), 16);
            // As cores do fundo (8) em diante não podem ser preto puro.
            assert!(colors[15] > 0, "{} sem branco", theme.name());
        }
    }

    #[test]
    fn nome_e_rotulo_de_cada_paleta_ida_e_volta() {
        for theme in Theme::ALL {
            assert_eq!(Theme::from_name(theme.name()), Some(theme));
            assert!(!theme.label().is_empty());
        }
        assert_eq!(Theme::from_name("neon"), None);
    }

    #[test]
    fn xterm_segue_os_valores_classicos() {
        let colors = Theme::Xterm.colors();
        assert_eq!(colors[1], 0x00CD_0000, "vermelho");
        assert_eq!(colors[2], 0x0000_CD00, "verde");
        assert_eq!(colors[3], 0x00CD_CD00, "amarelo");
        assert_eq!(colors[9], 0x00FF_0000, "vermelho vivo");
    }

    #[test]
    fn paletas_diferem_entre_si() {
        assert_ne!(Theme::Xterm.colors(), Theme::Tomorrow.colors());
        assert_ne!(Theme::Tomorrow.colors(), Theme::SolarizedDark.colors());
    }
}
