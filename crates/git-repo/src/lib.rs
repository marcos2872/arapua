//! Leitura de repositórios e worktrees.
//!
//! Só leitura nesta fase: o binário `git` é a fonte de verdade (`specs/001-arapua/05-integracoes-e-protocolos.md`
//! §1). Nenhuma dependência de GPUI: a crate é testável sem janela.

use std::{
    fmt,
    path::{Path, PathBuf},
    process::Command,
};

/// Erro de leitura do git.
#[derive(Debug)]
pub enum Error {
    /// O processo `git` não rodou.
    Io(std::io::Error),
    /// O git rodou e falhou.
    Git {
        /// Código de saída, quando houver.
        code: Option<i32>,
        /// Mensagem do stderr.
        message: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "falha ao executar git: {error}"),
            Error::Git { code, message } => match code {
                Some(code) => write!(f, "git saiu com {code}: {message}"),
                None => write!(f, "git falhou: {message}"),
            },
        }
    }
}

impl std::error::Error for Error {}

/// O que a coisa aberta é: repositório git ou pasta comum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Diretório de trabalho git.
    Git,
    /// Pasta comum (cidadã de primeira classe, ver `01` §2.2).
    Folder,
}

/// Uma worktree como o git a reporta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// Caminho absoluto do diretório de trabalho.
    pub path: PathBuf,
    /// Branch, quando não está em HEAD destacado.
    pub branch: Option<String>,
    /// É a worktree principal (raiz do repositório).
    pub is_main: bool,
}

impl Worktree {
    /// Nome de exibição: último componente do caminho.
    pub fn name(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

/// Descobre se o caminho é um repositório git ou uma pasta comum.
pub fn classify(path: &Path) -> Kind {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.trim() == "true" {
                Kind::Git
            } else {
                Kind::Folder
            }
        }
        _ => Kind::Folder,
    }
}

/// Lista as worktrees de um repositório, na ordem do git (a principal primeiro).
pub fn worktrees(path: &Path) -> Result<Vec<Worktree>, Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .map_err(Error::Io)?;

    if !output.status.success() {
        return Err(Error::Git {
            code: output.status.code(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }

    Ok(parse_porcelain(&String::from_utf8_lossy(&output.stdout)))
}

/// Branch padrão do repositório (a do remoto `origin/HEAD`, senão a atual).
pub fn default_branch(path: &Path) -> Result<String, Error> {
    let output = git(
        path,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    );

    if let Ok(branch) = output {
        let branch = branch.trim().trim_start_matches("origin/").to_owned();
        if !branch.is_empty() {
            return Ok(branch);
        }
    }

    Ok(git(path, &["rev-parse", "--abbrev-ref", "HEAD"])?
        .trim()
        .to_owned())
}

/// Branches que servem de base para uma worktree nova: locais e remotas (a padrão primeiro).
///
/// Nada de nome fixo: o que o git tem é o que aparece. Remota que repete uma branch local sai da
/// lista (`origin/main` com `main` local), mas a que só existe no remoto fica com o nome inteiro
/// (`origin/sandbox` é ref válida; `sandbox` não) e o symref `<remoto>/HEAD` não entra.
pub fn branches(path: &Path) -> Result<Vec<String>, Error> {
    let locais = git(
        path,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?;
    let remotas = git(
        path,
        &["for-each-ref", "--format=%(refname:short)", "refs/remotes"],
    )?;

    let mut nomes: Vec<String> = refs(&locais).map(str::to_owned).collect();

    for remota in refs(&remotas) {
        let Some((_remoto, nome)) = remota.split_once('/') else {
            continue;
        };
        if nome == "HEAD" || nomes.iter().any(|local| local == nome) {
            continue;
        }
        nomes.push(remota.to_owned());
    }

    // A branch padrão é a base mais provável: vai no topo da lista.
    if let Ok(padrao) = default_branch(path)
        && let Some(posicao) = nomes
            .iter()
            .position(|nome| nome == &padrao || nome.ends_with(&format!("/{padrao}")))
    {
        let padrao = nomes.remove(posicao);
        nomes.insert(0, padrao);
    }

    Ok(nomes)
}

/// Nomes das refs da saída de `for-each-ref`, sem linhas vazias.
fn refs(saida: &str) -> impl Iterator<Item = &str> {
    saida
        .lines()
        .map(str::trim)
        .filter(|linha| !linha.is_empty())
}

/// Cria uma worktree nova numa branch nova, a partir de `base`.
pub fn create_worktree(root: &Path, path: &Path, branch: &str, base: &str) -> Result<(), Error> {
    git(
        root,
        &[
            "worktree",
            "add",
            "-b",
            branch,
            path.to_str().unwrap_or_default(),
            base,
        ],
    )?;

    Ok(())
}

/// Remove a worktree do disco e, se pedido, a branch local.
pub fn remove_worktree(root: &Path, path: &Path, branch: Option<&str>) -> Result<(), Error> {
    git(
        root,
        &[
            "worktree",
            "remove",
            "--force",
            path.to_str().unwrap_or_default(),
        ],
    )?;

    if let Some(branch) = branch {
        git(root, &["branch", "-D", branch])?;
    }

    Ok(())
}

/// Roda um comando do git e devolve o stdout, ou o erro com o stderr.
fn git(cwd: &Path, args: &[&str]) -> Result<String, Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .map_err(Error::Io)?;

    if !output.status.success() {
        return Err(Error::Git {
            code: output.status.code(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Interpreta a saída de `git worktree list --porcelain`.
///
/// Blocos separados por linha em branco: `worktree <path>`, `HEAD <sha>`, `branch <ref>` ou
/// `detached`, e `bare` nas worktrees administrativas.
fn parse_porcelain(stdout: &str) -> Vec<Worktree> {
    let mut worktrees = Vec::new();

    for (index, block) in stdout.split("\n\n").enumerate() {
        let mut path = None;
        let mut branch = None;
        let mut is_bare = false;

        for line in block.lines() {
            if let Some(value) = line.strip_prefix("worktree ") {
                path = Some(PathBuf::from(value));
            } else if let Some(value) = line.strip_prefix("branch ") {
                branch = Some(
                    value
                        .strip_prefix("refs/heads/")
                        .unwrap_or(value)
                        .to_owned(),
                );
            } else if line == "bare" {
                is_bare = true;
            }
        }

        if let Some(path) = path {
            worktrees.push(Worktree {
                path,
                branch,
                is_main: index == 0 && !is_bare,
            });
        }
    }

    worktrees
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "arapua")
            .env("GIT_AUTHOR_EMAIL", "arapua@example.com")
            .env("GIT_COMMITTER_NAME", "arapua")
            .env("GIT_COMMITTER_EMAIL", "arapua@example.com")
            .status()
            .expect("git disponível");

        assert!(status.success(), "git {args:?} falhou");
    }

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q", "-b", "main"]);
        std::fs::write(dir.path().join("arquivo.txt"), "oi").expect("escrever arquivo");
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "inicial"]);
        dir
    }

    #[test]
    fn classify_reconhece_repositorio_e_pasta() {
        let dir = repo();
        assert_eq!(classify(dir.path()), Kind::Git);

        let folder = tempfile::tempdir().expect("tempdir");
        assert_eq!(classify(folder.path()), Kind::Folder);
    }

    #[test]
    fn worktrees_lista_a_principal_com_a_branch() {
        let dir = repo();
        let list = worktrees(dir.path()).expect("listar worktrees");

        assert_eq!(list.len(), 1);
        assert!(list[0].is_main);
        assert_eq!(list[0].branch.as_deref(), Some("main"));
    }

    #[test]
    fn worktrees_inclui_worktree_adicional() {
        let dir = repo();
        let target = dir.path().join("segunda");

        git(
            dir.path(),
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "feature",
                target.to_str().unwrap(),
            ],
        );

        let list = worktrees(dir.path()).expect("listar worktrees");
        let feature = list
            .iter()
            .find(|worktree| worktree.branch.as_deref() == Some("feature"))
            .expect("worktree feature na lista");

        assert!(!feature.is_main);
        assert_eq!(feature.name(), "segunda");
    }

    #[test]
    fn cria_e_remove_worktree() {
        let dir = repo();
        let target = dir.path().join("nova");

        create_worktree(dir.path(), &target, "feature/nova", "main").expect("criar worktree");
        let list = worktrees(dir.path()).expect("listar");
        assert!(target.exists());
        assert!(
            list.iter()
                .any(|worktree| worktree.branch.as_deref() == Some("feature/nova"))
        );

        remove_worktree(dir.path(), &target, Some("feature/nova")).expect("remover worktree");
        let list = worktrees(dir.path()).expect("listar");
        assert!(!target.exists());
        assert!(
            !list
                .iter()
                .any(|worktree| worktree.branch.as_deref() == Some("feature/nova"))
        );
    }

    #[test]
    fn branch_padrao_e_a_branch_atual_sem_remoto() {
        let dir = repo();
        assert_eq!(default_branch(dir.path()).expect("branch padrão"), "main");
    }

    #[test]
    fn branches_locais_com_a_padrao_no_topo() {
        let dir = repo();
        git(dir.path(), &["branch", "develop"]);
        git(dir.path(), &["branch", "homolog"]);

        let nomes = branches(dir.path()).expect("branches");

        assert_eq!(nomes, ["main", "develop", "homolog"]);
    }

    #[test]
    fn branches_remotas_sem_repetir_a_local_e_sem_head() {
        let dir = repo();
        let remoto = tempfile::tempdir().expect("tempdir");
        git(remoto.path(), &["init", "-q", "--bare", "-b", "main"]);
        git(
            dir.path(),
            &[
                "remote",
                "add",
                "origin",
                remoto.path().to_str().expect("utf-8"),
            ],
        );
        git(
            dir.path(),
            &["push", "-q", "origin", "main", "main:sandbox"],
        );
        git(dir.path(), &["fetch", "-q", "origin"]);
        git(dir.path(), &["remote", "set-head", "origin", "main"]);

        let nomes = branches(dir.path()).expect("branches");

        // `main` local cobre `origin/main`; `sandbox` só existe no remoto e mantém o prefixo
        // (é o nome que o git resolve como base).
        assert_eq!(nomes, ["main", "origin/sandbox"]);

        // O nome escolhido serve de base de verdade (não só de rótulo).
        let alvo = dir.path().join("do-remoto");
        create_worktree(dir.path(), &alvo, "do-remoto", &nomes[1]).expect("worktree da remota");
        assert!(alvo.exists());
    }

    #[test]
    fn caminho_inexistente_e_pasta_e_worktrees_falha() {
        let missing = std::path::Path::new("/tmp/arapua-nao-existe-mesmo");

        assert_eq!(classify(missing), Kind::Folder);
        assert!(worktrees(missing).is_err());
    }

    #[test]
    fn parse_porcelain_ignora_bare_e_bloco_sem_worktree() {
        let stdout = "worktree /tmp/bare\nbare\n\ngarbage\n";

        let list = parse_porcelain(stdout);

        assert_eq!(list.len(), 1);
        assert!(!list[0].is_main);
        assert_eq!(list[0].branch, None);
    }

    #[test]
    fn parse_porcelain_le_head_destacado_sem_branch() {
        let stdout = "worktree /tmp/a\nHEAD abc123\ndetached\n\nworktree /tmp/b\nHEAD def456\nbranch refs/heads/main\n";

        let list = parse_porcelain(stdout);

        assert_eq!(list.len(), 2);
        assert_eq!(list[0].branch, None);
        assert_eq!(list[1].branch.as_deref(), Some("main"));
        assert!(list[0].is_main);
        assert!(!list[1].is_main);
    }
}
