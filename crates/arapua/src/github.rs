//! Contas do `gh` na máquina e o ambiente que uma sessão recebe quando um repositório escolhe uma.
//!
//! A conta **não** é trocada no `gh`: `gh auth switch` é global e valeria para todos os terminais.
//! Ela vai por ambiente para o processo da PTY — `GH_TOKEN` vale para o `gh` e para o credential
//! helper do git (push, PR), e `GIT_AUTHOR_*`/`GIT_COMMITTER_*` põem o commit no nome da conta.
//! Nada disso é gravado em disco: o `github.json` guarda só o login.
//!
//! Limite conhecido: `GH_TOKEN` só cobre `github.com` (GHE fica com a conta ativa) e remote SSH,
//! que não consulta token nenhum.

use serde_json::Value;
use std::process::Command;

/// Hosta que o token injetado atende (`GH_TOKEN` em URL https do `github.com`).
const HOST: &str = "github.com";

/// Uma conta logada no `gh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    /// Login na conta.
    pub login: String,
    /// É a conta ativa do `gh` (a que um terminal sem escolha usa).
    pub ativa: bool,
}

/// Identidade de commit da conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identidade {
    /// `GIT_AUTHOR_NAME`/`GIT_COMMITTER_NAME`.
    pub nome: String,
    /// `GIT_AUTHOR_EMAIL`/`GIT_COMMITTER_EMAIL`.
    pub email: String,
}

/// O que a sessão de um repositório recebe: o token sempre, a identidade quando o `gh` respondeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessao {
    /// `GH_TOKEN` da conta.
    pub token: String,
    /// Autor dos commits; `None` deixa valer o `git config` (offline, por exemplo).
    pub identidade: Option<Identidade>,
}

/// Contas logadas na máquina, na ordem em que o `gh` lista (a ativa primeiro).
pub fn contas() -> Result<Vec<Conta>, String> {
    contas_de_json(&gh(&["auth", "status", "--json", "hosts"])?)
}

/// Conta + token + identidade, tudo o que a sessão precisa.
pub fn sessao(login: &str) -> Result<Sessao, String> {
    let token = gh(&["auth", "token", "--user", login])?;
    if token.is_empty() {
        return Err(format!("o gh não devolveu token para {login}"));
    }
    Ok(Sessao {
        identidade: identidade(login, &token),
        token,
    })
}

/// Interpreta o `gh auth status --json hosts` (o que os testes cobrem sem ter `gh`).
pub fn contas_de_json(texto: &str) -> Result<Vec<Conta>, String> {
    let documento: Value =
        serde_json::from_str(texto).map_err(|erro| format!("gh auth status: {erro}"))?;

    let contas = documento
        .get("hosts")
        .and_then(|hosts| hosts.get(HOST))
        .and_then(Value::as_array)
        .map(|lista| {
            lista
                .iter()
                .filter_map(|conta| {
                    Some(Conta {
                        login: conta.get("login")?.as_str()?.to_owned(),
                        ativa: conta
                            .get("active")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(contas)
}

/// Interpreta o `gh api user`: nome do perfil e email, com o `noreply` como último recurso.
///
/// O email do perfil costuma vir nulo (privado); o `<id>+<login>@users.noreply.github.com` é o
/// endereço que o GitHub liga à conta, então o commit continua atribuído a ela.
pub fn identidade_de_json(login: &str, texto: &str) -> Option<Identidade> {
    let usuario: Value = serde_json::from_str(texto).ok()?;
    let texto_de = |campo: &str| {
        usuario
            .get(campo)
            .and_then(Value::as_str)
            .filter(|valor| !valor.is_empty())
            .map(str::to_owned)
    };

    let email = texto_de("email").or_else(|| {
        Some(format!(
            "{}+{login}@users.noreply.github.com",
            usuario.get("id")?.as_u64()?
        ))
    })?;

    Some(Identidade {
        nome: texto_de("name").unwrap_or_else(|| login.to_owned()),
        email,
    })
}

/// Identidade da conta: `gh api user` autenticado com o token dela. Falha não é erro (offline).
fn identidade(login: &str, token: &str) -> Option<Identidade> {
    let saida = gh_com_token(token, &["api", "user"]).ok()?;
    identidade_de_json(login, &saida)
}

/// Roda o `gh` e devolve o stdout.
fn gh(args: &[&str]) -> Result<String, String> {
    let saida = Command::new("gh")
        // `GH_TOKEN` no ambiente do app faria o próprio `gh` recusar `auth status`/`auth token`.
        .env_remove("GH_TOKEN")
        .env_remove("GITHUB_TOKEN")
        .args(args)
        .output()
        .map_err(|erro| format!("gh não executou: {erro}"))?;

    if !saida.status.success() {
        return Err(String::from_utf8_lossy(&saida.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&saida.stdout).trim().to_owned())
}

/// Roda o `gh` como a conta do token (é assim que se lê o perfil de uma conta não ativa).
fn gh_com_token(token: &str, args: &[&str]) -> Result<String, String> {
    let saida = Command::new("gh")
        .env("GH_TOKEN", token)
        .args(args)
        .output()
        .map_err(|erro| format!("gh não executou: {erro}"))?;

    if !saida.status.success() {
        return Err(String::from_utf8_lossy(&saida.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&saida.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::{Conta, contas_de_json, identidade_de_json};

    /// Saída real do `gh auth status --json hosts` com duas contas.
    const DUAS_CONTAS: &str = r#"{"hosts":{"github.com":[
        {"state":"success","active":true,"host":"github.com","login":"ana-corp",
         "tokenSource":"keyring","scopes":"repo","gitProtocol":"https"},
        {"state":"success","active":false,"host":"github.com","login":"ana-pessoal",
         "tokenSource":"keyring","scopes":"repo","gitProtocol":"https"}]}}"#;

    #[test]
    fn contas_de_json_le_login_e_ativa() {
        let contas = contas_de_json(DUAS_CONTAS).expect("ler");

        assert_eq!(
            contas,
            vec![
                Conta {
                    login: "ana-corp".to_owned(),
                    ativa: true
                },
                Conta {
                    login: "ana-pessoal".to_owned(),
                    ativa: false
                },
            ]
        );
    }

    #[test]
    fn contas_de_json_sem_conta_fica_vazio() {
        assert!(contas_de_json(r#"{"hosts":{}}"#).expect("ler").is_empty());
    }

    #[test]
    fn contas_de_json_invalido_e_erro() {
        assert!(contas_de_json("não é json").is_err());
    }

    #[test]
    fn identidade_usa_o_email_do_perfil_quando_existe() {
        let identidade = identidade_de_json(
            "ana-corp",
            r#"{"id":42,"login":"ana-corp","name":"Ana Silva","email":"ana@empresa.test"}"#,
        )
        .expect("identidade");

        assert_eq!(identidade.nome, "Ana Silva");
        assert_eq!(identidade.email, "ana@empresa.test");
    }

    #[test]
    fn identidade_sem_email_cai_no_noreply_da_conta() {
        let identidade = identidade_de_json(
            "ana-pessoal",
            r#"{"id":7,"login":"ana-pessoal","name":null,"email":null}"#,
        )
        .expect("identidade");

        assert_eq!(identidade.nome, "ana-pessoal");
        assert_eq!(identidade.email, "7+ana-pessoal@users.noreply.github.com");
    }

    #[test]
    fn identidade_sem_id_nao_inventa_email() {
        assert!(identidade_de_json("ana", r#"{"login":"ana","email":null}"#).is_none());
    }
}
