//! Leitura de repositórios e worktrees.
//!
//! Só leitura nesta fase: o binário `git` é a fonte de verdade (`specs/001-arapua/05-integracoes-e-protocolos.md`
//! §1). Nenhuma dependência de GPUI: a crate é testável sem janela.

use std::{
    fmt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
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

/// Branch em checkout lida direto do `.git/HEAD`, sem abrir processo (é o poll da sidebar: o
/// `git checkout` roda no terminal e não avisa ninguém).
///
/// `Some(None)` é HEAD destacado; `None` é caminho que não se lê como worktree git (bare, disco
/// fora): quem chama mantém o rótulo que já está na tela.
#[must_use]
pub fn branch_at(path: &Path) -> Option<Option<String>> {
    let dot_git = path.join(".git");
    // Worktree ligada tem `.git` que é arquivo: `gitdir: <caminho>`, relativo à própria worktree.
    let gitdir = if dot_git.is_file() {
        let texto = std::fs::read_to_string(&dot_git).ok()?;
        let alvo = texto.trim().strip_prefix("gitdir: ").unwrap_or_default();
        path.join(alvo)
    } else {
        dot_git
    };

    let head = std::fs::read_to_string(gitdir.join("HEAD")).ok()?;
    Some(
        head.trim()
            .strip_prefix("ref: refs/heads/")
            .map(str::to_owned),
    )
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

/// Padrões padrão de arquivos locais ignorados que acompanham a worktree nova.
const PADROES_LOCAIS: [&str; 5] = [
    ".env",
    ".env.*",
    ".envrc",
    ".claude/settings.local.json",
    ".codex/config.toml",
];

/// Padrões de arquivos locais do repositório: os padrões padrão + `.arapua/arapuaignore`.
#[must_use]
pub fn padroes_locais(root: &Path) -> Vec<String> {
    let mut padroes: Vec<String> = PADROES_LOCAIS.iter().map(|p| (*p).to_owned()).collect();
    if let Ok(texto) = std::fs::read_to_string(root.join(".arapua").join("arapuaignore")) {
        for linha in texto.lines() {
            let linha = linha.trim();
            if !linha.is_empty() && !linha.starts_with('#') {
                padroes.push(linha.to_owned());
            }
        }
    }
    padroes
}

/// Copia do checkout principal para a worktree nova os arquivos locais **ignorados pelo git**
/// que casam com os padrões (`.env`, `.envrc`, configs locais). Arquivos não rastreados e não
/// ignorados nunca entram; arquivo que já existe no destino não é sobrescrito.
///
/// # Erros
/// Falha do git ao listar os ignorados.
pub fn copiar_arquivos_locais(
    root: &Path,
    destino: &Path,
    padroes: &[String],
) -> Result<usize, Error> {
    let saida = git(
        root,
        &[
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "-z",
        ],
    )?;
    let mut copiados = 0;

    for relativo in saida.split('\0').filter(|caminho| !caminho.is_empty()) {
        let relativo = Path::new(relativo);
        if relativo.is_absolute()
            || relativo
                .components()
                .any(|componente| !matches!(componente, std::path::Component::Normal(_)))
        {
            continue;
        }
        if !padroes
            .iter()
            .any(|padrao| combina_arquivo(padrao, relativo))
        {
            continue;
        }

        let origem = root.join(relativo);
        let alvo = destino.join(relativo);
        if !origem.is_file() || alvo.exists() {
            continue;
        }
        if let Some(pai) = alvo.parent() {
            std::fs::create_dir_all(pai).map_err(Error::Io)?;
        }
        std::fs::copy(&origem, &alvo).map_err(Error::Io)?;
        copiados += 1;
    }

    Ok(copiados)
}

/// Padrão de arquivo local: sem `/` casa com o nome em qualquer pasta; com `/` casa com o
/// caminho relativo. Suporta `*` e `?`.
fn combina_arquivo(padrao: &str, relativo: &Path) -> bool {
    let padrao = padrao.trim_start_matches("./");
    let candidato = if padrao.contains('/') {
        relativo.to_string_lossy().into_owned()
    } else {
        relativo
            .file_name()
            .map_or_else(String::new, |nome| nome.to_string_lossy().into_owned())
    };
    if padrao.contains('/') && !candidato.contains('/') {
        return false;
    }
    casa_wildcard(padrao, &candidato)
}

/// Casa com `*` (qualquer sequência) e `?` (um caractere), sem dependência de glob.
fn casa_wildcard(padrao: &str, texto: &str) -> bool {
    let (padrao, texto) = (padrao.as_bytes(), texto.as_bytes());
    let (mut i, mut j) = (0, 0);
    let (mut estrela, mut ultimo) = (None, 0);

    while j < texto.len() {
        if i < padrao.len() && (padrao[i] == b'?' || padrao[i] == texto[j]) {
            i += 1;
            j += 1;
        } else if i < padrao.len() && padrao[i] == b'*' {
            estrela = Some(i);
            ultimo = j;
            i += 1;
        } else if let Some(pos) = estrela {
            i = pos + 1;
            ultimo += 1;
            j = ultimo;
        } else {
            return false;
        }
    }

    while i < padrao.len() && padrao[i] == b'*' {
        i += 1;
    }
    i == padrao.len()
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

/// Resumo do estado de trabalho de um diretório (inspetor de git, `02` §4.1).
///
/// Lido numa única chamada de `git status --porcelain=v2 --branch -z`: quatro processos
/// (`rev-list` + dois `diff` + `status`) viram um, e `-z` sobrevive a caminho com acento.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resumo {
    /// Branch atual; `None` em HEAD destacado.
    pub branch: Option<String>,
    /// Commits à frente do upstream.
    pub ahead: u32,
    /// Commits atrás do upstream.
    pub behind: u32,
    /// Linhas somadas e removidas no índice.
    pub staged: (u32, u32),
    /// Linhas somadas e removidas na árvore de trabalho.
    pub unstaged: (u32, u32),
    /// Arquivos em conflito.
    pub conflitos: u16,
    /// Arquivos não rastreados.
    pub nao_rastreados: u16,
}

/// Estado de trabalho do diretório; `None` quando ele não é um repositório git.
///
/// `path` é a raiz do repositório ou uma worktree: o git resolve os dois.
pub fn resumo(path: &Path) -> Result<Option<Resumo>, Error> {
    if classify(path) != Kind::Git {
        return Ok(None);
    }

    let stdout = git(
        path,
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=normal",
        ],
    )?;

    let mut resumo = parse_resumo(&stdout);
    // O porcelain v2 diz *quais* arquivos mudaram, não quantas linhas: as linhas vêm de dois
    // `diff --numstat` (um por eixo). Ainda é uma leitura só, com três processos curtos.
    resumo.unstaged = numstat(path, &["diff", "--numstat"])?;
    resumo.staged = numstat(path, &["diff", "--numstat", "--cached"])?;

    Ok(Some(resumo))
}

/// Linhas somadas e removidas de um `diff --numstat`.
fn numstat(cwd: &Path, args: &[&str]) -> Result<(u32, u32), Error> {
    let stdout = git(cwd, args)?;
    let (mut somadas, mut removidas) = (0, 0);

    for linha in stdout.lines() {
        let mut campos = linha.split('\t');
        // Binário vem como `-	-	<path>`: não conta linha.
        if let Some(somada) = campos.next().and_then(|campo| campo.parse::<u32>().ok()) {
            somadas += somada;
        }
        if let Some(removida) = campos.next().and_then(|campo| campo.parse::<u32>().ok()) {
            removidas += removida;
        }
    }

    Ok((somadas, removidas))
}

/// Interpreta `git status --porcelain=v2 --branch -z`.
///
/// As linhas de cabeçalho (`# branch.head`, `# branch.ab`) vêm antes das entradas; cada entrada
/// começa com `1`/`2`/`u`/`?`. No modo `-z` o caminho vem no próprio campo e o rename usa dois
/// campos NUL, então basta ler campo a campo.
fn parse_resumo(saida: &str) -> Resumo {
    let mut resumo = Resumo::default();

    for campo in saida.split('\0') {
        if let Some(resto) = campo.strip_prefix("# branch.head ") {
            let nome = resto.trim();
            resumo.branch = (nome != "(detached)").then(|| nome.to_owned());
            continue;
        }

        if let Some(resto) = campo.strip_prefix("# branch.ab ") {
            for parte in resto.split_whitespace() {
                let (sinal, valor) = parte.split_at(parte.len().min(1));
                let valor = valor.parse::<u32>().unwrap_or(0);
                if sinal == "+" {
                    resumo.ahead = valor;
                } else if sinal == "-" {
                    resumo.behind = valor;
                }
            }
            continue;
        }

        // `1 <XY> …`, `2 <XY> …` (renomeado): as linhas vêm dos `diff`, aqui só os conflitos e os
        // não rastreados interessam.
        if campo.starts_with("u ") {
            resumo.conflitos += 1;
            continue;
        }

        if campo.starts_with("? ") {
            resumo.nao_rastreados += 1;
        }
    }

    resumo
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
    fn resumo_de_repo_limpo_mostra_a_branch_e_zeros() {
        let dir = repo();

        let resumo = resumo(dir.path()).expect("ler").expect("é git");

        assert_eq!(resumo.branch.as_deref(), Some("main"));
        assert_eq!(resumo.staged, (0, 0));
        assert_eq!(resumo.unstaged, (0, 0));
        assert_eq!(resumo.conflitos, 0);
    }

    #[test]
    fn resumo_conta_linhas_do_indice_e_da_arvore_separadamente() {
        let dir = repo();
        let arquivo = dir.path().join("arquivo.txt");
        std::fs::write(&arquivo, "um\ndois\ntres\n").expect("linhas");
        git(dir.path(), &["commit", "-q", "-am", "linhas"]);
        std::fs::write(&arquivo, "um\nDOIS\ntres\n").expect("modificar");

        let so_arvore = resumo(dir.path()).expect("ler").expect("é git");
        assert_eq!(so_arvore.unstaged, (1, 1));
        assert_eq!(so_arvore.staged, (0, 0));

        git(dir.path(), &["add", "arquivo.txt"]);
        let so_indice = resumo(dir.path()).expect("ler").expect("é git");
        assert_eq!(
            so_indice.staged,
            (1, 1),
            "depois do add o delta vai para o índice"
        );
        assert_eq!(so_indice.unstaged, (0, 0));
    }

    #[test]
    fn resumo_conta_conflito_e_nao_rastreado() {
        let dir = repo();
        std::fs::write(dir.path().join("novo.txt"), "sem commit").expect("criar");

        let com_nao_rastreado = resumo(dir.path()).expect("ler").expect("é git");
        assert_eq!(com_nao_rastreado.nao_rastreados, 1);

        git(dir.path(), &["checkout", "-q", "-b", "outra"]);
        std::fs::write(dir.path().join("arquivo.txt"), "da outra").expect("modificar");
        git(dir.path(), &["commit", "-q", "-am", "outra"]);
        git(dir.path(), &["checkout", "-q", "main"]);
        std::fs::write(dir.path().join("arquivo.txt"), "da main").expect("modificar");
        git(dir.path(), &["commit", "-q", "-am", "main"]);
        // Merge que conflita: o arquivo fica com as duas versões.
        let _ = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["merge", "outra"])
            .env("GIT_AUTHOR_NAME", "arapua")
            .env("GIT_AUTHOR_EMAIL", "arapua@example.com")
            .env("GIT_COMMITTER_NAME", "arapua")
            .env("GIT_COMMITTER_EMAIL", "arapua@example.com")
            .status();

        let com_conflito = resumo(dir.path()).expect("ler").expect("é git");
        assert_eq!(com_conflito.conflitos, 1);
    }

    #[test]
    fn resumo_de_pasta_comum_e_none() {
        let folder = tempfile::tempdir().expect("tempdir");
        assert!(resumo(folder.path()).expect("ler").is_none());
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
    fn branch_at_le_o_head_da_principal_e_da_ligada() {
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

        assert_eq!(branch_at(dir.path()), Some(Some("main".to_owned())));
        assert_eq!(branch_at(&target), Some(Some("feature".to_owned())));

        git(dir.path(), &["checkout", "-q", "-b", "outra"]);
        assert_eq!(branch_at(dir.path()), Some(Some("outra".to_owned())));

        git(dir.path(), &["checkout", "-q", "--detach"]);
        assert_eq!(branch_at(dir.path()), Some(None));
    }

    #[test]
    fn branch_at_de_pasta_comum_e_none() {
        let folder = tempfile::tempdir().expect("tempdir");
        assert_eq!(branch_at(folder.path()), None);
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
    fn wildcard_de_arquivo_local_casa_nome_e_caminho() {
        assert!(casa_wildcard(".env.*", ".env.local"));
        assert!(casa_wildcard(".env", ".env"));
        assert!(!casa_wildcard(".env", ".env.local"));
        assert!(casa_wildcard("a?c", "abc"));
        let padrao = ".claude/settings.local.json";
        assert!(combina_arquivo(
            padrao,
            Path::new(".claude/settings.local.json")
        ));
        assert!(!combina_arquivo(
            padrao,
            Path::new("outro/settings.local.json")
        ));
    }

    #[test]
    fn worktree_nova_herda_so_arquivos_locais_ignorados() {
        let dir = repo();
        std::fs::write(
            dir.path().join(".gitignore"),
            ".env\nnode_modules/\nlocal.txt\n",
        )
        .expect("gitignore");
        git(dir.path(), &["add", ".gitignore"]);
        git(dir.path(), &["commit", "-q", "-m", "ignora"]);
        std::fs::write(dir.path().join(".env"), "SEGREDO=1").expect("env");
        std::fs::write(dir.path().join("local.txt"), "local").expect("local");
        std::fs::create_dir_all(dir.path().join("node_modules")).expect("pasta");
        std::fs::write(dir.path().join("node_modules/x.js"), "x").expect("mod");
        std::fs::write(dir.path().join("nao-ignorado.txt"), "solto").expect("solto");
        std::fs::create_dir_all(dir.path().join(".arapua")).expect("arapua");
        std::fs::write(dir.path().join(".arapua/arapuaignore"), "local.txt\n").expect("ignore");

        let alvo = dir.path().join("nova");
        create_worktree(dir.path(), &alvo, "nova", "main").expect("worktree");
        let padroes = padroes_locais(dir.path());
        let copiados = copiar_arquivos_locais(dir.path(), &alvo, &padroes).expect("copiar");

        assert_eq!(copiados, 2);
        assert_eq!(
            std::fs::read_to_string(alvo.join(".env")).expect("env"),
            "SEGREDO=1"
        );
        assert!(alvo.join("local.txt").exists());
        assert!(!alvo.join("node_modules/x.js").exists());
        assert!(!alvo.join("nao-ignorado.txt").exists());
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

// ---------------------------------------------------------------------------
// Revisão (diff/stage/commit), checkpoints e atividade para a Fase 9.
// ---------------------------------------------------------------------------

/// Um arquivo alterado no working tree/índice, já classificado para a tela de revisão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alteracao {
    /// Caminho relativo à raiz da worktree.
    pub caminho: String,
    /// Código `XY` do `git status --porcelain=v1` (ex.: ` M`, `M `, `??`).
    pub estado: String,
    /// Tem mudança no índice (staged).
    pub staged: bool,
    /// Tem mudança na árvore de trabalho.
    pub unstaged: bool,
    /// Arquivo não rastreado.
    pub nao_rastreado: bool,
}

impl Alteracao {
    /// Rótulo curto em pt-BR para a lista.
    #[must_use]
    pub fn rotulo(&self) -> &'static str {
        if self.nao_rastreado || self.estado.starts_with('?') {
            "novo"
        } else if self.estado.starts_with('A') {
            "adicionado"
        } else if self.estado.starts_with('D') || self.estado.ends_with('D') {
            "apagado"
        } else if self.estado.starts_with('R') || self.estado.starts_with('C') {
            "renomeado"
        } else if self.staged && self.unstaged {
            "parcial"
        } else if self.staged {
            "staged"
        } else {
            "modificado"
        }
    }
}

/// Lista os arquivos alterados de uma worktree (working tree + staged + não rastreados).
///
/// `--no-renames` evita o par `R`/`D` com dois campos NUL e mantém o parser simples; o diff por
/// arquivo continua correto.
pub fn alteracoes(path: &Path) -> Result<Vec<Alteracao>, Error> {
    if classify(path) != Kind::Git {
        return Ok(Vec::new());
    }

    let saida = git(
        path,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--no-renames",
            "--untracked-files=normal",
        ],
    )?;

    Ok(parse_alteracoes(&saida))
}

fn parse_alteracoes(saida: &str) -> Vec<Alteracao> {
    let mut lista = Vec::new();

    for registro in saida.split('\0').filter(|registro| registro.len() >= 3) {
        let bytes = registro.as_bytes();
        if bytes[2] != b' ' {
            continue;
        }
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        let caminho = registro[3..].to_owned();
        if caminho.is_empty() {
            continue;
        }
        let nao_rastreado = x == '?' && y == '?';
        lista.push(Alteracao {
            caminho,
            estado: format!("{x}{y}"),
            staged: if nao_rastreado { false } else { x != ' ' },
            unstaged: if nao_rastreado { false } else { y != ' ' },
            nao_rastreado,
        });
    }

    lista
}

/// Diff de um arquivo, separando o índice (staged) da árvore de trabalho; para arquivo não
/// rastreado mostra o conteúdo como linhas adicionadas (limitado a 400 linhas).
pub fn diff_do_arquivo(path: &Path, arquivo: &str) -> Result<String, Error> {
    let staged = git(
        path,
        &[
            "diff",
            "--cached",
            "--no-color",
            "--no-ext-diff",
            "--",
            arquivo,
        ],
    )?;
    let trabalho = git(
        path,
        &["diff", "--no-color", "--no-ext-diff", "--", arquivo],
    )?;

    let mut saida = String::new();
    if !staged.trim().is_empty() {
        saida.push_str("── staged ──\n");
        saida.push_str(staged.trim_end());
        saida.push('\n');
    }
    if !trabalho.trim().is_empty() {
        saida.push_str("── árvore de trabalho ──\n");
        saida.push_str(trabalho.trim_end());
        saida.push('\n');
    }

    if saida.is_empty() && caminho_seguro(arquivo) {
        let caminho = path.join(arquivo);
        if caminho.is_file()
            && let Ok(conteudo) = std::fs::read_to_string(&caminho)
        {
            saida.push_str("── não rastreado ──\n");
            for linha in conteudo.lines().take(400) {
                saida.push('+');
                saida.push_str(linha);
                saida.push('\n');
            }
            if conteudo.lines().count() > 400 {
                saida.push_str("… (conteúdo cortado em 400 linhas)\n");
            }
        }
    }

    if saida.is_empty() {
        saida.push_str("sem diferenças");
    }
    Ok(saida)
}

/// Caminho relativo sem `..`, absoluto nem componente especial.
fn caminho_seguro(relativo: &str) -> bool {
    let caminho = Path::new(relativo);
    !caminho.is_absolute()
        && caminho
            .components()
            .all(|componente| matches!(componente, std::path::Component::Normal(_)))
}

/// Prepara (`git add`) um arquivo.
pub fn preparar_arquivo(path: &Path, arquivo: &str) -> Result<(), Error> {
    git(path, &["add", "--", arquivo]).map(|_| ())
}

/// Tira um arquivo do índice (`git reset HEAD --`), preservando a árvore de trabalho.
pub fn despreparar_arquivo(path: &Path, arquivo: &str) -> Result<(), Error> {
    git(path, &["reset", "-q", "HEAD", "--", arquivo]).map(|_| ())
}

/// Descarta as alterações de um arquivo, voltando-o ao `HEAD`; para não rastreado/adicionado
/// novo, tira do índice e apaga o arquivo do disco.
pub fn descartar_arquivo(path: &Path, arquivo: &str, estado: &str) -> Result<(), Error> {
    if !caminho_seguro(arquivo) {
        return Err(Error::Git {
            code: None,
            message: format!("caminho inválido: {arquivo}"),
        });
    }

    if estado.starts_with("??") {
        let alvo = path.join(arquivo);
        if alvo.is_dir() {
            // `git clean -fd` (sem `-x`) apaga só o que o git enxerga: arquivos ignorados
            // dentro da pasta continuam no disco (`remove_dir_all` levava `.env` junto).
            return git(path, &["clean", "-fd", "--", arquivo]).map(|_| ());
        }
        return match std::fs::remove_file(&alvo) {
            Ok(()) => Ok(()),
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(erro) => Err(Error::Io(erro)),
        };
    }

    if estado.starts_with('A') {
        let _ = git(path, &["rm", "-f", "--cached", "--", arquivo]);
        let alvo = path.join(arquivo);
        return match std::fs::remove_file(&alvo) {
            Ok(()) => Ok(()),
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(erro) => Err(Error::Io(erro)),
        };
    }

    git(
        path,
        &[
            "restore",
            "--staged",
            "--worktree",
            "--source=HEAD",
            "--",
            arquivo,
        ],
    )
    .map(|_| ())
}

/// Faz commit com a mensagem dada (o índice já preparado).
pub fn commit(path: &Path, mensagem: &str) -> Result<(), Error> {
    if mensagem.trim().is_empty() {
        return Err(Error::Git {
            code: None,
            message: "mensagem de commit vazia".to_owned(),
        });
    }
    git(path, &["commit", "-q", "-m", mensagem]).map(|_| ())
}

/// Identificador estável de namespace de checkpoint para uma worktree (FNV-1a de 64 bits).
#[must_use]
pub fn namespace_checkpoint(path: &Path) -> String {
    let texto = path.to_string_lossy();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in texto.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Um checkpoint de worktree guardado numa ref oculta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    /// Id curto dentro do namespace da worktree.
    pub id: String,
    /// Hash do commit de snapshot.
    pub commit: String,
    /// Quando foi criado (segundos Unix), quando o git souber.
    pub quando_unix: Option<i64>,
}

fn ref_de_checkpoint(escopo: &str, id: &str) -> String {
    format!("refs/arapua/checkpoints/{escopo}/{id}")
}

/// Roda o git com variáveis de ambiente extras (usado no índice temporário do checkpoint).
fn git_com_env(cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> Result<String, Error> {
    let mut comando = Command::new("git");
    comando.arg("-C").arg(cwd).args(args);
    for (chave, valor) in envs {
        comando.env(chave, valor);
    }
    let output = comando.output().map_err(Error::Io)?;
    if !output.status.success() {
        return Err(Error::Git {
            code: output.status.code(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Salva um snapshot da árvore de trabalho (inclui não rastreados não ignorados) numa ref oculta,
/// sem tocar no `HEAD` nem no índice real.
pub fn salvar_checkpoint(path: &Path, escopo: &str) -> Result<Checkpoint, Error> {
    let head = git(path, &["rev-parse", "--verify", "HEAD"])?
        .trim()
        .to_owned();
    static SEQUENCIA: AtomicU64 = AtomicU64::new(0);
    let agora_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let sequencia = SEQUENCIA.fetch_add(1, Ordering::Relaxed);
    let temporario = std::env::temp_dir().join(format!(
        "arapua-checkpoint-{}-{agora_ms}-{sequencia}",
        std::process::id()
    ));
    std::fs::create_dir_all(&temporario).map_err(Error::Io)?;
    let indice = temporario.join("index");
    let indice_str = indice.to_string_lossy().into_owned();
    let envs = [("GIT_INDEX_FILE", indice_str.as_str())];

    let resultado = (|| -> Result<String, Error> {
        git_com_env(path, &["read-tree", "HEAD"], &envs)?;
        git_com_env(path, &["add", "-A"], &envs)?;
        let tree = git_com_env(path, &["write-tree"], &envs)?;
        // Snapshot interno não depende da identidade git configurada pelo usuário.
        let commit = git_com_env(
            path,
            &[
                "-c",
                "user.name=arapua",
                "-c",
                "user.email=arapua@localhost",
                "commit-tree",
                tree.trim(),
                "-p",
                &head,
                "-m",
                "checkpoint arapua",
            ],
            &[],
        )?;
        Ok(commit.trim().to_owned())
    })();
    let _ = std::fs::remove_dir_all(&temporario);
    let commit = resultado?;

    // Id único no namespace: timestamp em ms, com sufixo se a ref já existir.
    let base = agora_ms.to_string();
    let mut id = base.clone();
    let mut sufixo = 0u32;
    loop {
        let refname = ref_de_checkpoint(escopo, &id);
        let existe = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(["rev-parse", "--verify", "--quiet"])
            .arg(&refname)
            .output()
            .map_err(Error::Io)?
            .status
            .success();
        if !existe {
            break;
        }
        sufixo += 1;
        id = format!("{base}-{sufixo}");
    }

    git(
        path,
        &["update-ref", &ref_de_checkpoint(escopo, &id), &commit],
    )?;
    Ok(Checkpoint {
        id,
        commit,
        quando_unix: Some((agora_ms / 1000) as i64),
    })
}

/// Lista os checkpoints do namespace, do mais recente para o mais antigo.
pub fn listar_checkpoints(path: &Path, escopo: &str) -> Result<Vec<Checkpoint>, Error> {
    let prefixo = format!("refs/arapua/checkpoints/{escopo}/");
    let formato = "--format=%(refname)%00%(objectname)%00%(creatordate:unix)";
    let filtro = format!("{prefixo}*");
    let saida = git(path, &["for-each-ref", formato, &filtro])?;
    let mut lista = Vec::new();
    for linha in saida.lines() {
        let mut campos = linha.split('\0');
        let Some(refname) = campos.next() else {
            continue;
        };
        let Some(id) = refname.strip_prefix(&prefixo) else {
            continue;
        };
        let commit = campos.next().unwrap_or_default().to_owned();
        let quando_unix = campos.next().and_then(|v| v.parse::<i64>().ok());
        lista.push(Checkpoint {
            id: id.to_owned(),
            commit,
            quando_unix,
        });
    }
    lista.reverse();
    Ok(lista)
}

/// Restaura o índice e a árvore de trabalho ao snapshot do checkpoint, sem mexer no `HEAD`.
///
/// Arquivos não rastreados criados depois do snapshot não são apagados (o git não os conhece);
/// o snapshot restaura o conteúdo dos arquivos que ele guardou.
pub fn restaurar_checkpoint(path: &Path, escopo: &str, id: &str) -> Result<(), Error> {
    let refname = ref_de_checkpoint(escopo, id);
    let commit = git(path, &["rev-parse", "--verify", &refname])?;
    git(path, &["read-tree", "--reset", "-u", commit.trim()]).map(|_| ())
}

/// Remove a ref do checkpoint (os objetos ficam para o gc do git).
pub fn descartar_checkpoint(path: &Path, escopo: &str, id: &str) -> Result<(), Error> {
    git(path, &["update-ref", "-d", &ref_de_checkpoint(escopo, id)]).map(|_| ())
}

/// Último commit da worktree em segundos Unix (`None` quando ainda não há commit).
pub fn ultimo_commit_unix(path: &Path) -> Result<Option<i64>, Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["log", "-1", "--format=%ct"])
        .output()
        .map_err(Error::Io)?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().parse().ok())
}

/// Branch de referência para integração: `origin/HEAD`, senão `main`/`master` locais, senão a
/// branch atual (numa worktree de feature a atual é a própria feature, por isso a ordem importa).
fn base_de_integracao(path: &Path) -> Result<String, Error> {
    if let Ok(saida) = git(
        path,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    ) {
        let branch = saida.trim().trim_start_matches("origin/").to_owned();
        if !branch.is_empty() {
            return Ok(branch);
        }
    }
    for candidata in ["main", "master"] {
        let refname = format!("refs/heads/{candidata}");
        let existe = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(["rev-parse", "--verify", "--quiet", &refname])
            .output()
            .map_err(Error::Io)?
            .status
            .success();
        if existe {
            return Ok(candidata.to_owned());
        }
    }
    default_branch(path)
}

/// A branch já foi integrada na branch padrão do repositório?
pub fn branch_integrada(path: &Path, branch: &str) -> Result<bool, Error> {
    let base = base_de_integracao(path)?;
    if base == branch || base.is_empty() {
        return Ok(false);
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["merge-base", "--is-ancestor", branch, &base])
        .output()
        .map_err(Error::Io)?;
    if output.status.success() {
        return Ok(true);
    }
    if output.status.code() == Some(1) {
        return Ok(false);
    }
    Err(Error::Git {
        code: output.status.code(),
        message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
}

#[cfg(test)]
mod fase9_tests {
    use super::*;

    fn rodar_git(dir: &Path, args: &[&str]) {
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
        rodar_git(dir.path(), &["init", "-q", "-b", "main"]);
        rodar_git(dir.path(), &["config", "user.name", "arapua"]);
        rodar_git(dir.path(), &["config", "user.email", "arapua@example.com"]);
        std::fs::write(dir.path().join("arquivo.txt"), "um\ndois\n").expect("arquivo");
        rodar_git(dir.path(), &["add", "."]);
        rodar_git(dir.path(), &["commit", "-q", "-m", "inicial"]);
        dir
    }

    #[test]
    fn alteracoes_e_diff_mostram_staged_arvore_e_nao_rastreado() {
        let dir = repo();
        std::fs::write(dir.path().join("arquivo.txt"), "um\nDOIS\n").expect("modifica");
        std::fs::write(dir.path().join("novo.txt"), "novo\n").expect("novo");
        rodar_git(dir.path(), &["add", "arquivo.txt"]);

        let lista = alteracoes(dir.path()).expect("lê");
        assert_eq!(lista.len(), 2);
        let alterado = lista
            .iter()
            .find(|a| a.caminho == "arquivo.txt")
            .expect("arquivo");
        assert!(alterado.staged, "add staged");
        let novo = lista
            .iter()
            .find(|a| a.caminho == "novo.txt")
            .expect("novo");
        assert!(novo.nao_rastreado);

        let diff = diff_do_arquivo(dir.path(), "novo.txt").expect("diff");
        assert!(diff.contains("não rastreado"));
        assert!(diff.contains("+novo"));

        rodar_git(dir.path(), &["reset", "-q", "HEAD", "--", "arquivo.txt"]);
        let diff = diff_do_arquivo(dir.path(), "arquivo.txt").expect("diff");
        assert!(diff.contains("árvore de trabalho"));
        assert!(diff.contains("+DOIS"));
    }

    #[test]
    fn preparar_despreparar_descartar_e_commit() {
        let dir = repo();
        std::fs::write(dir.path().join("arquivo.txt"), "mudou\n").expect("modifica");
        preparar_arquivo(dir.path(), "arquivo.txt").expect("add");
        assert!(
            alteracoes(dir.path())
                .expect("lê")
                .iter()
                .any(|a| a.caminho == "arquivo.txt" && a.staged)
        );
        despreparar_arquivo(dir.path(), "arquivo.txt").expect("reset");
        assert!(
            alteracoes(dir.path())
                .expect("lê")
                .iter()
                .any(|a| a.caminho == "arquivo.txt" && a.unstaged)
        );
        descartar_arquivo(dir.path(), "arquivo.txt", " M").expect("descarta");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("arquivo.txt")).expect("lê"),
            "um\ndois\n"
        );

        std::fs::write(dir.path().join("outro.txt"), "novo\n").expect("novo");
        descartar_arquivo(dir.path(), "outro.txt", "??").expect("apaga novo");
        assert!(!dir.path().join("outro.txt").exists());

        std::fs::write(dir.path().join("arquivo.txt"), "tres\n").expect("modifica");
        preparar_arquivo(dir.path(), "arquivo.txt").expect("add");
        commit(dir.path(), "altera arquivo").expect("commit");
        let assunto = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["log", "-1", "--format=%s"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default();
        assert_eq!(assunto, "altera arquivo");
        assert!(commit(dir.path(), "  ").is_err());
    }

    #[test]
    fn checkpoint_salva_restaura_lista_e_descarta_sem_mexer_no_head() {
        let dir = repo();
        let head_antes = super::git(dir.path(), &["rev-parse", "HEAD"]).expect("head");
        std::fs::write(dir.path().join("arquivo.txt"), "snapshot\n").expect("modifica");
        std::fs::write(dir.path().join("novo.txt"), "guardado\n").expect("novo");

        let escopo = namespace_checkpoint(dir.path());
        let cp = salvar_checkpoint(dir.path(), &escopo).expect("salva");
        assert_eq!(
            super::git(dir.path(), &["rev-parse", "HEAD"]).expect("head"),
            head_antes
        );
        assert!(dir.path().join("novo.txt").exists());
        // Índice real intacto: o arquivo modificado continua não staged.
        assert!(
            alteracoes(dir.path())
                .expect("lê")
                .iter()
                .any(|a| a.caminho == "arquivo.txt" && a.unstaged && !a.staged)
        );

        std::fs::write(dir.path().join("arquivo.txt"), "depois\n").expect("modifica");
        restaurar_checkpoint(dir.path(), &escopo, &cp.id).expect("restaura");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("arquivo.txt")).expect("lê"),
            "snapshot\n"
        );
        assert_eq!(
            super::git(dir.path(), &["rev-parse", "HEAD"]).expect("head"),
            head_antes
        );

        let lista = listar_checkpoints(dir.path(), &escopo).expect("lista");
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].id, cp.id);
        descartar_checkpoint(dir.path(), &escopo, &cp.id).expect("descarta");
        assert!(
            listar_checkpoints(dir.path(), &escopo)
                .expect("lista")
                .is_empty()
        );
    }

    #[test]
    fn atividade_e_branch_integrada() {
        let dir = repo();
        assert!(ultimo_commit_unix(dir.path()).expect("lê").is_some());

        rodar_git(dir.path(), &["checkout", "-q", "-b", "feature"]);
        std::fs::write(dir.path().join("feature.txt"), "f\n").expect("feature");
        rodar_git(dir.path(), &["add", "."]);
        rodar_git(dir.path(), &["commit", "-q", "-m", "feature"]);
        assert!(!branch_integrada(dir.path(), "feature").expect("consulta"));

        rodar_git(dir.path(), &["checkout", "-q", "main"]);
        rodar_git(
            dir.path(),
            &["merge", "-q", "--no-ff", "feature", "-m", "merge"],
        );
        assert!(branch_integrada(dir.path(), "feature").expect("consulta"));
    }

    #[test]
    fn descartar_pasta_nao_rastreada_preserva_ignorados() {
        let dir = repo();
        std::fs::write(dir.path().join(".gitignore"), "pasta/segredo.txt\n").expect("gitignore");
        rodar_git(dir.path(), &["add", ".gitignore"]);
        rodar_git(dir.path(), &["commit", "-q", "-m", "ignora"]);
        std::fs::create_dir_all(dir.path().join("pasta")).expect("pasta");
        std::fs::write(dir.path().join("pasta/novo.txt"), "novo\n").expect("novo");
        std::fs::write(dir.path().join("pasta/segredo.txt"), "SEGREDO=1\n").expect("segredo");

        let lista = alteracoes(dir.path()).expect("lê");
        let pasta = lista
            .iter()
            .find(|a| a.caminho == "pasta/" && a.nao_rastreado)
            .expect("pasta não rastreada");
        descartar_arquivo(dir.path(), &pasta.caminho, &pasta.estado).expect("descarta");

        assert!(!dir.path().join("pasta/novo.txt").exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("pasta/segredo.txt")).expect("lê"),
            "SEGREDO=1\n"
        );
    }
}
