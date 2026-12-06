//! Dados do "Sobre": versão e descrição vêm do `Cargo.toml`, como os links.

/// Nome exibido.
pub const NAME: &str = "arapua";
/// Versão do pacote.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Descrição de uma linha do `Cargo.toml`.
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

/// Repositório declarado em `[workspace.package] repository`.
///
/// Vazio quando o manifesto não declara nada: aí o "Sobre" não mostra link nenhum em vez de
/// apontar para um endereço inventado.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Links do "Sobre", como (rótulo, URL).
#[must_use]
pub fn links() -> Vec<(&'static str, String)> {
    if REPOSITORY.is_empty() {
        return Vec::new();
    }

    vec![
        ("repositório", REPOSITORY.to_owned()),
        ("issues", format!("{REPOSITORY}/issues")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versao_nao_e_vazia() {
        assert!(!VERSION.is_empty());
        assert!(VERSION.starts_with(char::is_numeric), "versão: {VERSION}");
    }

    #[test]
    fn links_apontam_para_o_repositorio_ou_nao_existem() {
        let links = links();

        if REPOSITORY.is_empty() {
            assert!(links.is_empty());
            return;
        }

        assert_eq!(links.len(), 2);
        assert!(links[0].1.starts_with("https://"));
        assert!(links[1].1.ends_with("/issues"));
    }
}
