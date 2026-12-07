//! Repositórios e worktrees: modelos e regras de entrada na sidebar.

use std::path::PathBuf;

use crate::id::{RepoId, WorktreeId};

/// O que a coisa aberta é.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoKind {
    /// Repositório git.
    Git,
    /// Pasta comum.
    Folder,
}

/// Bucket de uma worktree na sidebar (`02` §2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    /// Fixada pelo usuário: sempre no topo.
    Pinned,
    /// Fora do fluxo normal de trabalho.
    Archived,
    /// Fluxo normal.
    Active,
}

/// Uma worktree (ou a pasta comum, que ganha uma worktree sintética).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// Identificador estável.
    pub id: WorktreeId,
    /// Nome de exibição (branch ou nome da pasta).
    pub name: String,
    /// Diretório da worktree no disco.
    pub path: PathBuf,
    /// Branch, quando existe.
    pub branch: Option<String>,
    /// É a worktree principal (raiz do repositório).
    pub is_main: bool,
    /// Fixada no topo da sidebar.
    pub pinned: bool,
    /// Fora do fluxo normal (escondida do bucket ativo).
    pub archived: bool,
}

impl Worktree {
    /// Texto secundário da linha: a branch, ou "HEAD destacado".
    pub fn detail(&self) -> String {
        self.branch
            .clone()
            .unwrap_or_else(|| "HEAD destacado".to_owned())
    }

    /// Bucket em que a linha aparece (pin vence arquivado).
    pub fn bucket(&self) -> Bucket {
        if self.pinned {
            Bucket::Pinned
        } else if self.archived {
            Bucket::Archived
        } else {
            Bucket::Active
        }
    }
}

/// Um repositório da sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// Identificador estável.
    pub id: RepoId,
    /// Nome de exibição (último componente do caminho).
    pub name: String,
    /// Caminho no disco.
    pub path: PathBuf,
    /// git ou pasta.
    pub kind: RepoKind,
    /// Worktrees conhecidas.
    pub worktrees: Vec<Worktree>,
    /// Seção recolhida na sidebar (só de sessão, como `pinned`/`archived`).
    pub collapsed: bool,
}

impl Repository {
    /// Worktrees de um bucket, na ordem de entrada.
    pub fn by_bucket(&self, bucket: Bucket) -> impl Iterator<Item = &Worktree> {
        self.worktrees
            .iter()
            .filter(move |worktree| worktree.bucket() == bucket)
    }

    /// Nome de exibição a partir do caminho.
    pub fn name_from_path(path: &std::path::Path) -> String {
        path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

/// Dados de uma worktree vindos do git, prontos para entrar no estado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeEntry {
    /// Nome de exibição.
    pub name: String,
    /// Diretório da worktree no disco.
    pub path: PathBuf,
    /// Branch, se houver.
    pub branch: Option<String>,
    /// É a principal.
    pub is_main: bool,
}
