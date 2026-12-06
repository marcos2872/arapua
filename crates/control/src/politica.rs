//! Política de ações automatizadas (`03` §10.3).
//!
//! Um deeplink pode vir de qualquer app (um link numa página web), então ação que destrói dado
//! fora do app pede confirmação em diálogo, a menos que a política dispense.

use crate::proto::{Acao, Origem};

/// `automatedActionPolicy` do `config.json`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Politica {
    /// Só o CLI confiável age sem perguntar; deeplink de fora confirma o que é destrutivo.
    #[default]
    CliOnly,
    /// Toda ação automatizada destrutiva confirma, inclusive vinda do CLI.
    Never,
    /// Nada pergunta.
    Always,
}

impl Politica {
    /// Todas as opções, na ordem em que aparecem numa tela.
    pub const ALL: [Self; 3] = [Self::CliOnly, Self::Never, Self::Always];

    /// Nome estável no arquivo de configuração.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::CliOnly => "cliOnly",
            Self::Never => "never",
            Self::Always => "always",
        }
    }

    /// Rótulo em português.
    #[must_use]
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::CliOnly => "só o CLI age sem perguntar",
            Self::Never => "sempre confirma",
            Self::Always => "nunca confirma",
        }
    }

    /// Política pelo nome gravado.
    #[must_use]
    pub fn do_nome(nome: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|politica| politica.nome() == nome)
    }
}

/// O que fazer com o pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permissao {
    /// Aplica direto.
    Executa,
    /// Abre o diálogo e só aplica se o usuário confirmar.
    Confirma,
}

/// Ação que destrói dado fora do app. Fechar aba ou painel não é: a sessão do `zmx` continua viva.
#[must_use]
pub fn sensivel(acao: &Acao) -> bool {
    matches!(acao, Acao::ApagarWorktree(_))
}

/// Decide o destino de uma ação, conforme a política e a origem do pedido.
#[must_use]
pub fn decidir(politica: Politica, origem: Origem, acao: &Acao) -> Permissao {
    if !sensivel(acao) {
        return Permissao::Executa;
    }

    match (politica, origem) {
        (Politica::Always, _) => Permissao::Executa,
        (Politica::CliOnly, Origem::Cli) => Permissao::Executa,
        (Politica::CliOnly, Origem::Deeplink) | (Politica::Never, _) => Permissao::Confirma,
    }
}

#[cfg(test)]
mod tests {
    use super::{Permissao, Politica, decidir, sensivel};
    use crate::proto::{Acao, Eixo, Origem};
    use std::path::PathBuf;

    fn apagar() -> Acao {
        Acao::ApagarWorktree(PathBuf::from("/tmp/x"))
    }

    fn dividir() -> Acao {
        Acao::DividirPainel {
            painel: None,
            eixo: Eixo::Horizontal,
            entrada: None,
        }
    }

    #[test]
    fn politica_e_origem_decidem_a_confirmacao() {
        // Matriz completa: 3 políticas × 2 origens, para não sobrar célula sem teste.
        let casos = [
            (Politica::CliOnly, Origem::Cli, Permissao::Executa),
            (Politica::CliOnly, Origem::Deeplink, Permissao::Confirma),
            (Politica::Never, Origem::Cli, Permissao::Confirma),
            (Politica::Never, Origem::Deeplink, Permissao::Confirma),
            (Politica::Always, Origem::Cli, Permissao::Executa),
            (Politica::Always, Origem::Deeplink, Permissao::Executa),
        ];

        for (politica, origem, esperado) in casos {
            assert_eq!(
                decidir(politica, origem, &apagar()),
                esperado,
                "{politica:?} de {origem:?}"
            );
        }
    }

    #[test]
    fn acao_comum_nunca_espera_confirmacao() {
        for politica in Politica::ALL {
            for origem in [Origem::Cli, Origem::Deeplink] {
                assert_eq!(decidir(politica, origem, &dividir()), Permissao::Executa);
            }
        }
    }

    #[test]
    fn so_apagar_worktree_e_sensivel() {
        assert!(sensivel(&apagar()));
        assert!(!sensivel(&dividir()));
        assert!(!sensivel(&Acao::FecharAba(Some(1))));
        assert!(!sensivel(&Acao::ArquivarWorktree {
            caminho: PathBuf::from("/tmp/x"),
            arquivada: true
        }));
    }

    #[test]
    fn nome_da_politica_ida_e_volta() {
        for politica in Politica::ALL {
            assert_eq!(Politica::do_nome(politica.nome()), Some(politica));
        }
        assert_eq!(Politica::do_nome("qualquer"), None);
        assert_eq!(Politica::default(), Politica::CliOnly);
    }
}
