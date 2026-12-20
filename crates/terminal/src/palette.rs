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
    /// Dracula.
    Dracula,
    /// Gruvbox Dark.
    GruvboxDark,
    /// Nord.
    Nord,
    /// One Dark.
    OneDark,
    /// Catppuccin Mocha.
    CatppuccinMocha,
    /// Tokyo Night.
    TokyoNight,
    /// Kanagawa.
    Kanagawa,
}

impl Theme {
    /// Todas as paletas, na ordem em que aparecem na UI.
    pub const ALL: [Self; 10] = [
        Self::Xterm,
        Self::Tomorrow,
        Self::SolarizedDark,
        Self::Dracula,
        Self::GruvboxDark,
        Self::Nord,
        Self::OneDark,
        Self::CatppuccinMocha,
        Self::TokyoNight,
        Self::Kanagawa,
    ];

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
            Self::Dracula => [
                0x0021_222C,
                0x00FF_5555,
                0x0050_FA7B,
                0x00F1_FA8C,
                0x00BD_93F9,
                0x00FF_79C6,
                0x008B_E9FD,
                0x00F8_F8F2,
                0x0062_72A4,
                0x00FF_6E6E,
                0x0069_FF94,
                0x00FF_FFA5,
                0x00D6_ACFF,
                0x00FF_92DF,
                0x00A4_FFFF,
                0x00FF_FFFF,
            ],
            Self::GruvboxDark => [
                0x0028_2828,
                0x00CC_241D,
                0x0098_971A,
                0x00D7_9921,
                0x0045_8588,
                0x00B1_6286,
                0x0068_9D6A,
                0x00A8_9984,
                0x0092_8374,
                0x00FB_4934,
                0x00B8_BB26,
                0x00FA_BD2F,
                0x0083_A598,
                0x00D3_869B,
                0x008E_C07C,
                0x00EB_DBB2,
            ],
            Self::Nord => [
                0x003B_4252,
                0x00BF_616A,
                0x00A3_BE8C,
                0x00EB_CB8B,
                0x0081_A1C1,
                0x00B4_8EAD,
                0x0088_C0D0,
                0x00E5_E9F0,
                0x004C_566A,
                0x00BF_616A,
                0x00A3_BE8C,
                0x00EB_CB8B,
                0x0081_A1C1,
                0x00B4_8EAD,
                0x008F_BCBB,
                0x00EC_EFF4,
            ],
            Self::OneDark => [
                0x001E_2127,
                0x00E0_6C75,
                0x0098_C379,
                0x00E5_C07B,
                0x0061_AFEF,
                0x00C6_78DD,
                0x0056_B6C2,
                0x00AB_B2BF,
                0x005C_6370,
                0x00E0_6C75,
                0x0098_C379,
                0x00E5_C07B,
                0x0061_AFEF,
                0x00C6_78DD,
                0x0056_B6C2,
                0x00FF_FFFF,
            ],
            Self::CatppuccinMocha => [
                0x0045_475A,
                0x00F3_8BA8,
                0x00A6_E3A1,
                0x00F9_E2AF,
                0x0089_B4FA,
                0x00F5_C2E7,
                0x0094_E2D5,
                0x00BA_C2DE,
                0x0058_5B70,
                0x00F3_8BA8,
                0x00A6_E3A1,
                0x00F9_E2AF,
                0x0089_B4FA,
                0x00F5_C2E7,
                0x0094_E2D5,
                0x00A6_ADB8,
            ],
            Self::TokyoNight => [
                0x0015_161E,
                0x00F7_768E,
                0x009E_CE6A,
                0x00E0_AF68,
                0x007A_A2F7,
                0x00BB_9AF7,
                0x007D_CFFF,
                0x00A9_B1D6,
                0x0041_4868,
                0x00F7_768E,
                0x009E_CE6A,
                0x00E0_AF68,
                0x007A_A2F7,
                0x00BB_9AF7,
                0x007D_CFFF,
                0x00C0_CAF5,
            ],
            Self::Kanagawa => [
                0x0009_0618,
                0x00C3_4043,
                0x0076_946A,
                0x00C0_A36E,
                0x007E_9CD8,
                0x0095_7FB8,
                0x006A_9589,
                0x00C8_C093,
                0x0072_7169,
                0x00E8_2424,
                0x0098_BB6C,
                0x00E6_C384,
                0x007F_B4CA,
                0x0093_8AA9,
                0x007A_A89F,
                0x00DC_D7BA,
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
            Self::Dracula => "dracula",
            Self::GruvboxDark => "gruvbox-dark",
            Self::Nord => "nord",
            Self::OneDark => "one-dark",
            Self::CatppuccinMocha => "catppuccin-mocha",
            Self::TokyoNight => "tokyo-night",
            Self::Kanagawa => "kanagawa",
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
            Self::Dracula => "dracula",
            Self::GruvboxDark => "gruvbox",
            Self::Nord => "nord",
            Self::OneDark => "one dark",
            Self::CatppuccinMocha => "catppuccin",
            Self::TokyoNight => "tokyo night",
            Self::Kanagawa => "kanagawa",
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
        for (i, a) in Theme::ALL.iter().enumerate() {
            for b in Theme::ALL.iter().skip(i + 1) {
                assert_ne!(a.colors(), b.colors(), "{} vs {}", a.name(), b.name());
            }
        }
    }
}
