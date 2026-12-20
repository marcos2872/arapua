//! Caminhos XDG, leitura tolerante e escrita atômica dos arquivos do app.
//!
//! Esta crate é só arquivo e caminho: nenhuma regra de domínio e nenhuma dependência de UI
//! (`specs/001-arapua/04-dados-persistencia-e-ambientes.md` §1 e §5).

pub mod agenda;
pub mod agentes;
pub mod arquivo;
pub mod caminhos;
pub mod contas_agente;
pub mod conversas;
pub mod estado;
pub mod extras;
pub mod github;
pub mod recencia;
pub mod rotas;
pub mod scripts;

pub use agentes::{Agentes, Integracao};
pub use arquivo::{Documento, Leitura, VERSAO_ESTADO, escrever, escrever_json, ler, rotacionar};
pub use caminhos::Bases;
pub use conversas::{Conversa, Indice as IndiceConversas, Uso as UsoTokens};
pub use estado::{Estado, Gravado};
pub use github::Contas;
pub use rotas::Rotas;

/// Arquivo de configuração (`$XDG_CONFIG_HOME/arapua/<nome>`), quando dá para descobrir o caminho.
#[must_use]
pub fn config(nome: &str) -> Option<std::path::PathBuf> {
    Bases::do_ambiente().map(|bases| bases.config.join("arapua").join(nome))
}

/// Arquivo de dados (`$XDG_DATA_HOME/arapua/<nome>`), quando dá para descobrir o caminho.
#[must_use]
pub fn dados(nome: &str) -> Option<std::path::PathBuf> {
    Bases::do_ambiente().map(|bases| bases.dados.join("arapua").join(nome))
}

/// Arquivo de estado (`$XDG_STATE_HOME/arapua/<nome>`), quando dá para descobrir o caminho.
#[must_use]
pub fn estado(nome: &str) -> Option<std::path::PathBuf> {
    Bases::do_ambiente().map(|bases| bases.estado.join("arapua").join(nome))
}
