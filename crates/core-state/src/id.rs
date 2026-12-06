//! Identificadores opacos.

/// Identificador de painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaneId(u64);

impl PaneId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Identificador de aba.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TabId(u64);

impl TabId {
    /// Constrói a partir do contador interno do `State`.
    pub(crate) fn new(raw: u64) -> Self {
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

    /// Valor bruto (logs, testes e chaves de UI).
    pub fn get(self) -> u64 {
        self.0
    }
}
