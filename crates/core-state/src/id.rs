//! Identificadores opacos.

use serde::{Deserialize, Serialize};

/// Identificador de painel.
///
/// No disco é um número; `from_raw` existe para a restauração do layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PaneId(u64);

impl PaneId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Constrói a partir do valor lido do disco (restauração de layout).
    #[must_use]
    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de aba.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TabId(u64);

impl TabId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Constrói a partir do valor lido do disco (restauração de layout).
    #[must_use]
    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de repositório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepoId(u64);

impl RepoId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de worktree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorktreeId(u64);

impl WorktreeId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Constrói a partir do valor lido do disco (restauração de layout).
    #[must_use]
    pub fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}
