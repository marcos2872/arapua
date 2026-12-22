//! Controle externo: socket local, protocolo do CLI e deeplinks `arapua://`.
//!
//! Um deeplink é um comando, e o CLI apenas monta esse deeplink e o envia pelo socket
//! (`specs/001-arapua/03-funcionalidades.md` §10 e `05` §7). Esta crate é só o fio e a tradução:
//! não conhece GPUI nem `core-state` — quem aplica o pedido é o `Root`.
//!
//! ```text
//! argv ─► cli::executar ─► deeplink::codificar ─► socket ─► servidor ─► Pedido
//!                                                          │
//!                                    Root aplica e devolve Resposta
//! ```

pub mod cli;
pub mod deeplink;
pub mod politica;
pub mod proto;
pub mod servidor;
pub mod socket;

pub use politica::{Permissao, Politica, decidir, sensivel};
pub use proto::{
    Acao, AgendaInfo, AgentInfo, Consulta, Eixo, Origem, PaneInfo, Pedido, RepoInfo, Resposta,
    Status, TabInfo, WorktreeInfo,
};
pub use servidor::{Pendente, Servidor};

/// O que pode dar errado no controle externo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Erro {
    /// Falha de sistema (socket, leitura, escrita).
    Io(String),
    /// Linha que não é do protocolo.
    Json(String),
    /// Deeplink malformado (rota, id ou parâmetro).
    Deeplink(String),
    /// Uso errado do CLI.
    Comando(String),
    /// Caminho de socket acima do limite de `sun_path`.
    CaminhoLongo,
    /// Nenhuma instância do app atendendo.
    SemInstancia,
    /// A instância não respondeu dentro do orçamento.
    SemResposta,
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(erro) => write!(f, "{erro}"),
            Self::Json(erro) => write!(f, "resposta fora do protocolo: {erro}"),
            Self::Deeplink(erro) => write!(f, "deeplink inválido: {erro}"),
            Self::Comando(erro) => write!(f, "{erro}"),
            Self::CaminhoLongo => write!(f, "caminho do socket longo demais para o sistema"),
            Self::SemInstancia => write!(f, "nenhuma instância do arapua rodando"),
            Self::SemResposta => write!(f, "o arapua não respondeu a tempo"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(erro: std::io::Error) -> Self {
        Self::Io(erro.to_string())
    }
}
