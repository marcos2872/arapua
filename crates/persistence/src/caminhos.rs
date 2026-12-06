//! Raízes de configuração e de estado, resolvidas como o padrão XDG manda.

use std::path::{Path, PathBuf};

/// Raízes onde o app grava: configuração (versionável, editável à mão), estado (interno) e dados
/// (o script de hook, por exemplo).
///
/// `04` §1.1: `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME` e `$XDG_DATA_HOME` só valem quando
/// **absolutos**; relativos são ignorados, como manda a especificação XDG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bases {
    /// Raiz de configuração (`~/.config` por padrão).
    pub config: PathBuf,
    /// Raiz de estado (`~/.local/state` por padrão).
    pub estado: PathBuf,
    /// Raiz de dados (`~/.local/share` por padrão).
    pub dados: PathBuf,
}

impl Bases {
    /// Resolve a partir das variáveis de ambiente do processo.
    #[must_use]
    pub fn do_ambiente() -> Option<Self> {
        Self::de(
            std::env::var_os("XDG_CONFIG_HOME")
                .as_deref()
                .map(Path::new),
            std::env::var_os("XDG_STATE_HOME").as_deref().map(Path::new),
            std::env::var_os("XDG_DATA_HOME").as_deref().map(Path::new),
            std::env::var_os("HOME").as_deref().map(Path::new),
        )
    }

    /// Resolve a partir de valores já lidos do ambiente (testável sem mexer no processo).
    #[must_use]
    pub fn de(
        config: Option<&Path>,
        estado: Option<&Path>,
        dados: Option<&Path>,
        home: Option<&Path>,
    ) -> Option<Self> {
        let config = absoluto(config).or_else(|| home.map(|home| home.join(".config")))?;
        let estado =
            absoluto(estado).or_else(|| home.map(|home| home.join(".local").join("state")))?;
        let dados =
            absoluto(dados).or_else(|| home.map(|home| home.join(".local").join("share")))?;

        Some(Self {
            config,
            estado,
            dados,
        })
    }
}

/// Caminho XDG apenas quando é absoluto.
fn absoluto(caminho: Option<&Path>) -> Option<PathBuf> {
    caminho
        .filter(|caminho| caminho.is_absolute())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::Bases;
    use std::path::{Path, PathBuf};

    #[test]
    fn xdg_absoluto_ganha_do_home() {
        let bases = Bases::de(
            Some(Path::new("/etc/xdg")),
            None,
            None,
            Some(Path::new("/home/ana")),
        )
        .expect("bases");

        assert_eq!(bases.config, PathBuf::from("/etc/xdg"));
        assert_eq!(
            bases.estado,
            PathBuf::from("/home/ana/.local/state"),
            "sem XDG_STATE_HOME o estado cai no home"
        );
        assert_eq!(
            bases.dados,
            PathBuf::from("/home/ana/.local/share"),
            "sem XDG_DATA_HOME os dados caem no home"
        );
    }

    #[test]
    fn xdg_relativo_e_ignorado() {
        let bases = Bases::de(
            Some(Path::new("config-relativo")),
            Some(Path::new("estado-relativo")),
            Some(Path::new("dados-relativo")),
            Some(Path::new("/home/ana")),
        )
        .expect("bases");

        assert_eq!(bases.config, PathBuf::from("/home/ana/.config"));
        assert_eq!(bases.estado, PathBuf::from("/home/ana/.local/state"));
        assert_eq!(bases.dados, PathBuf::from("/home/ana/.local/share"));
    }

    #[test]
    fn sem_home_e_sem_xdg_nao_ha_onde_gravar() {
        assert_eq!(Bases::de(None, None, None, None), None);
    }

    #[test]
    fn xdg_absoluto_dispensa_home() {
        let bases = Bases::de(
            Some(Path::new("/run/conf")),
            Some(Path::new("/run/estado")),
            Some(Path::new("/run/dados")),
            None,
        )
        .expect("bases");

        assert_eq!(bases.config, PathBuf::from("/run/conf"));
        assert_eq!(bases.estado, PathBuf::from("/run/estado"));
        assert_eq!(bases.dados, PathBuf::from("/run/dados"));
    }
}
