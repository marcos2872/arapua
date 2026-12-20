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
