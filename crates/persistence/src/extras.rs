//! Skill e servidor MCP conhecidos do arapua, instaláveis por agente (`T733`).
//!
//! O conteúdo nosso é sempre marcado (`ARAPUA_MANAGED` no JSON, comentário no TOML): instalar
//! duas vezes não muda nada, remover não toca em servidor de terceiro, e `dry_run` só descreve
//! o que seria feito. Nenhuma credencial é gravada aqui.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// Nome da skill instalada em cada agente.
pub const SKILL_NOME: &str = "arapua";
/// Nome do servidor MCP local (`arapua mcp`).
pub const MCP_NOME: &str = "arapua";
/// Marca de ownership em entradas JSON de MCP.
pub const MARCA_ENV: &str = "ARAPUA_MANAGED";
/// Marcador do bloco TOML do Codex.
const MARCA_TOML_INICIO: &str = "# >>> arapua-managed-mcp >>>";
const MARCA_TOML_FIM: &str = "# <<< arapua-managed-mcp <<<";

/// Skill embutida: ensina o agente a usar o CLI/socket do arapua sem inventar comandos.
pub const SKILL_CONTEUDO: &str = r#"---
name: arapua
description: Controla o terminal e as worktrees do arapua pelo CLI local e pelo MCP (abas, painéis, worktrees, agentes, broadcast e presença).
---

# arapua

Use o CLI `arapua` (normalmente já no `PATH`, ou em `$ARAPUA_CLI_PATH`) quando precisar agir
sobre o próprio terminal. As variáveis `ARAPUA_WORKTREE_PATH`, `ARAPUA_TAB_ID` e
`ARAPUA_SOCKET_PATH` da sessão já dão o contexto da aba.

- `arapua worktree list` / `arapua worktree new [<repo>|--repo <caminho>] --branch <nome> [--base <ref>] [--prompt <texto>]`
- `arapua worktree select|archive|unarchive|pin|unpin|delete <caminho|id>`
- `arapua agent list [--worktree <id>] [--all]`
- `arapua tab list` / `arapua tab new [-i <texto>] [--title <título>]` / `arapua tab send -i <texto>`
- `arapua pane list` / `arapua pane split -d h|v` / `arapua pane focus -d next|prev`
- `arapua broadcast -i <texto> [--all]`
- `arapua agenda list`
- `arapua agenda add -w <worktree> --script <id> --after 30m` (ou `--on-failure`)
- `arapua agenda add -w <worktree> --prompt "texto" --after 2h`
- `arapua agenda cancel <id>`
- `arapua settings [geral|terminal|atalhos|agentes|scripts|agenda|dev]`

Pelo MCP local (`arapua mcp`, ferramentas `arapua_*`):

- `arapua_worktree_new` (`branch`, `repo` opcional, `base` opcional, `prompt` opcional): cria a worktree
  no projeto da sessão (ou em `repo`) e, com `prompt`, abre uma aba com o agente de código padrão já
  recebendo esse prompt — use para delegar uma tarefa numa worktree nova. A criação do git roda em
  thread no app: confira o caminho em `arapua_worktrees`.
- `arapua_agents` (`worktree` opcional; omitido = todas): lista agentes por aba com estado
  (`trabalhando`, `aguardando`, `concluido`, `erro`, ...) e últimas linhas da tela — use para ver
  o que cada agente está fazendo.
- `arapua_worktree_delete` (`path`: caminho ou id de `arapua_worktrees`): remove a worktree e a
  branch; é ação sensível, então a política do app pode pedir confirmação.
- `arapua_worktrees` para descobrir o caminho/id das worktrees; `arapua_agenda_add` para agendar
  (com `script` ou `prompt`, `delay` como `30m`/`2h`/`1d`, ou `on_failure: true`),
  `arapua_agenda_list` e `arapua_agenda_cancel`.

Não imprima segredos no terminal; comandos que digitam em PTYs passam pela política de ações
automatizadas do app.
"#;

/// Formato do arquivo de configuração de MCP de cada agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoMcp {
    /// `mcpServers.<nome>` em JSON (Claude e Pi).
    JsonMcpServers,
    /// `mcp.servers.<nome>` em JSON (OpenCode).
    JsonOpencode,
    /// Bloco `[mcp_servers.<nome>]` em TOML (Codex).
    TomlCodex,
}

/// Caminhos e formato de um agente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alvo {
    /// Id do agente (`claude`, `codex`, `opencode`, `pi`).
    pub agente: &'static str,
    /// Arquivo `SKILL.md` da skill conhecida.
    pub skill: PathBuf,
    /// Arquivo de configuração MCP.
    pub mcp: PathBuf,
    /// Formato do arquivo MCP.
    pub formato: FormatoMcp,
}

/// Alvos dos quatro agentes integrados.
#[must_use]
pub fn alvos(home: &Path, config: &Path) -> Vec<Alvo> {
    vec![
        Alvo {
            agente: "claude",
            skill: home
                .join(".claude/skills")
                .join(SKILL_NOME)
                .join("SKILL.md"),
            mcp: home.join(".claude.json"),
            formato: FormatoMcp::JsonMcpServers,
        },
        Alvo {
            agente: "codex",
            skill: home.join(".codex/skills").join(SKILL_NOME).join("SKILL.md"),
            mcp: home.join(".codex/config.toml"),
            formato: FormatoMcp::TomlCodex,
        },
        Alvo {
            agente: "opencode",
            skill: config
                .join("opencode/skills")
                .join(SKILL_NOME)
                .join("SKILL.md"),
            mcp: config.join("opencode/opencode.json"),
            formato: FormatoMcp::JsonOpencode,
        },
        Alvo {
            agente: "pi",
            skill: home
                .join(".agents/skills")
                .join(SKILL_NOME)
                .join("SKILL.md"),
            mcp: home.join(".pi/agent/mcp.json"),
            formato: FormatoMcp::JsonMcpServers,
        },
    ]
}

/// Situação lida do disco para a tela de Configurações.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situacao {
    /// A skill está instalada com o conteúdo atual?
    pub skill: bool,
    /// O servidor MCP está instalado?
    pub mcp: bool,
}

/// Situação de um agente; `None` se o agente não é conhecido.
#[must_use]
pub fn situacao(home: &Path, config: &Path, agente: &str) -> Option<Situacao> {
    let alvo = alvos(home, config)
        .into_iter()
        .find(|a| a.agente == agente)?;
    let skill = std::fs::read_to_string(&alvo.skill)
        .is_ok_and(|texto| texto.trim() == SKILL_CONTEUDO.trim());
    let mcp =
        std::fs::read_to_string(&alvo.mcp).is_ok_and(|texto| mcp_instalado(&texto, alvo.formato));
    Some(Situacao { skill, mcp })
}

/// Operação pedida pela UI/CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operacao {
    /// Instalar a skill conhecida.
    InstalarSkill,
    /// Remover a skill conhecida.
    RemoverSkill,
    /// Instalar o servidor MCP local.
    InstalarMcp,
    /// Remover o servidor MCP local.
    RemoverMcp,
}

impl Operacao {
    /// Nome na CLI.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::InstalarSkill => "instalar-skill",
            Self::RemoverSkill => "remover-skill",
            Self::InstalarMcp => "instalar-mcp",
            Self::RemoverMcp => "remover-mcp",
        }
    }
}

/// Aplica (ou só descreve, com `dry_run`) uma operação no agente dado.
///
/// Devolve linhas curtas do que foi feito/planejado. Idempotente: repetir não altera o arquivo.
pub fn aplicar(
    home: &Path,
    config: &Path,
    agente: &str,
    binario: &Path,
    operacao: Operacao,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    let alvo = alvos(home, config)
        .into_iter()
        .find(|a| a.agente == agente)
        .ok_or_else(|| format!("agente desconhecido: {agente}"))?;
    let mut saida = Vec::new();

    match operacao {
        Operacao::InstalarSkill => {
            let atual = std::fs::read_to_string(&alvo.skill).unwrap_or_default();
            if atual.trim() == SKILL_CONTEUDO.trim() {
                saida.push(format!("{}: skill já instalada", alvo.skill.display()));
            } else if dry_run {
                saida.push(format!("gravaria skill em {}", alvo.skill.display()));
            } else {
                crate::escrever(&alvo.skill, SKILL_CONTEUDO)
                    .map_err(|erro| format!("{}: {erro}", alvo.skill.display()))?;
                saida.push(format!("{}: skill instalada", alvo.skill.display()));
            }
        }
        Operacao::RemoverSkill => {
            if !alvo.skill.exists() {
                saida.push(format!("{}: skill ausente", alvo.skill.display()));
            } else if dry_run {
                saida.push(format!("removeria skill em {}", alvo.skill.display()));
            } else {
                match std::fs::remove_file(&alvo.skill) {
                    Ok(()) => {}
                    Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {}
                    Err(erro) => return Err(format!("{}: {erro}", alvo.skill.display())),
                }
                if let Some(pai) = alvo.skill.parent()
                    && std::fs::remove_dir(pai).is_ok()
                {}
                saida.push(format!("{}: skill removida", alvo.skill.display()));
            }
        }
        Operacao::InstalarMcp | Operacao::RemoverMcp => {
            let atual = match std::fs::read_to_string(&alvo.mcp) {
                Ok(texto) => texto,
                Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {
                    if alvo.formato == FormatoMcp::TomlCodex {
                        String::new()
                    } else {
                        "{}".to_owned()
                    }
                }
                Err(erro) => return Err(format!("{}: {erro}", alvo.mcp.display())),
            };
            let novo = match (operacao, alvo.formato) {
                (Operacao::InstalarMcp, FormatoMcp::JsonMcpServers) => {
                    mcp_json_servers::instalar(&atual, binario)?
                }
                (Operacao::InstalarMcp, FormatoMcp::JsonOpencode) => {
                    mcp_json_opencode::instalar(&atual, binario)?
                }
                (Operacao::InstalarMcp, FormatoMcp::TomlCodex) => {
                    mcp_toml::instalar(&atual, binario)?
                }
                (Operacao::RemoverMcp, FormatoMcp::JsonMcpServers) => {
                    mcp_json_servers::remover(&atual)?
                }
                (Operacao::RemoverMcp, FormatoMcp::JsonOpencode) => {
                    mcp_json_opencode::remover(&atual)?
                }
                (Operacao::RemoverMcp, FormatoMcp::TomlCodex) => mcp_toml::remover(&atual)?,
                _ => unreachable!("skill tratada acima"),
            };
            if novo == atual {
                saida.push(format!("{}: sem mudança", alvo.mcp.display()));
            } else if dry_run {
                saida.push(format!("gravaria MCP em {}", alvo.mcp.display()));
            } else {
                crate::escrever(&alvo.mcp, &novo)
                    .map_err(|erro| format!("{}: {erro}", alvo.mcp.display()))?;
                saida.push(format!(
                    "{}: MCP {}",
                    alvo.mcp.display(),
                    if operacao == Operacao::InstalarMcp {
                        "instalado"
                    } else {
                        "removido"
                    }
                ));
            }
        }
    }

    Ok(saida)
}

/// Há entrada MCP gerenciada pelo app neste texto?
#[must_use]
pub fn mcp_instalado(texto: &str, formato: FormatoMcp) -> bool {
    match formato {
        FormatoMcp::JsonMcpServers | FormatoMcp::JsonOpencode => {
            let Ok(valor) = serde_json::from_str::<Value>(texto) else {
                return false;
            };
            let entrada = entrada_json(&valor, formato);
            entrada.is_some_and(eh_nossa)
        }
        FormatoMcp::TomlCodex => {
            texto.contains(MARCA_TOML_INICIO) && texto.contains(MARCA_TOML_FIM)
        }
    }
}

fn entrada_json(valor: &Value, formato: FormatoMcp) -> Option<&Value> {
    match formato {
        FormatoMcp::JsonMcpServers => valor.get("mcpServers").and_then(|m| m.get(MCP_NOME)),
        FormatoMcp::JsonOpencode => valor
            .get("mcp")
            .and_then(|m| m.get("servers"))
            .and_then(|m| m.get(MCP_NOME)),
        FormatoMcp::TomlCodex => None,
    }
}

fn eh_nossa(entrada: &Value) -> bool {
    entrada
        .get("env")
        .or_else(|| entrada.get("environment"))
        .and_then(|env| env.get(MARCA_ENV))
        .and_then(Value::as_str)
        == Some("1")
}

fn json_da_entrada(formato: FormatoMcp, binario: &Path) -> Value {
    let binario = binario.display().to_string();
    match formato {
        FormatoMcp::JsonMcpServers => serde_json::json!({
            "command": binario,
            "args": ["mcp"],
            "env": { MARCA_ENV: "1" }
        }),
        FormatoMcp::JsonOpencode => serde_json::json!({
            "type": "local",
            "command": [binario, "mcp"],
            "environment": { MARCA_ENV: "1" }
        }),
        FormatoMcp::TomlCodex => Value::Null,
    }
}

fn objeto_pai_mut(
    documento: &mut Value,
    formato: FormatoMcp,
) -> Result<&mut serde_json::Map<String, Value>, String> {
    let raiz = documento
        .as_object_mut()
        .ok_or_else(|| "o arquivo não é um objeto JSON".to_owned())?;
    match formato {
        FormatoMcp::JsonMcpServers => {
            let chave = raiz
                .entry("mcpServers".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if !chave.is_object() {
                *chave = serde_json::json!({});
            }
            Ok(chave.as_object_mut().expect("objeto"))
        }
        FormatoMcp::JsonOpencode => {
            let mcp = raiz
                .entry("mcp".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            let mcp = mcp
                .as_object_mut()
                .ok_or_else(|| "\"mcp\" não é um objeto JSON".to_owned())?;
            let servidores = mcp
                .entry("servers".to_owned())
                .or_insert_with(|| serde_json::json!({}));
            if !servidores.is_object() {
                *servidores = serde_json::json!({});
            }
            Ok(servidores.as_object_mut().expect("objeto"))
        }
        FormatoMcp::TomlCodex => Err("formato TOML tratado à parte".to_owned()),
    }
}

fn json_instalar(atual: &str, formato: FormatoMcp, binario: &Path) -> Result<String, String> {
    let mut documento: Value = if atual.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(atual).map_err(|erro| format!("JSON inválido: {erro}"))?
    };
    if !documento.is_object() {
        return Err("o arquivo não é um objeto JSON".to_owned());
    }
    if let Some(existente) = entrada_json(&documento, formato)
        && !eh_nossa(existente)
    {
        return Err(format!(
            "já existe um servidor MCP \"{MCP_NOME}\" que não é do arapua; nada foi alterado"
        ));
    }
    objeto_pai_mut(&mut documento, formato)?
        .insert(MCP_NOME.to_owned(), json_da_entrada(formato, binario));
    serde_json::to_string_pretty(&documento).map_err(|erro| erro.to_string())
}

fn json_remover(atual: &str, formato: FormatoMcp) -> Result<String, String> {
    let mut documento: Value = if atual.trim().is_empty() {
        return Ok(atual.to_owned());
    } else {
        serde_json::from_str(atual).map_err(|erro| format!("JSON inválido: {erro}"))?
    };
    if !documento.is_object() {
        return Err("o arquivo não é um objeto JSON".to_owned());
    }
    let Some(existente) = entrada_json(&documento, formato) else {
        return Ok(atual.to_owned());
    };
    if !eh_nossa(existente) {
        return Ok(atual.to_owned());
    }
    objeto_pai_mut(&mut documento, formato)?.remove(MCP_NOME);
    serde_json::to_string_pretty(&documento).map_err(|erro| erro.to_string())
}

mod mcp_json_servers {
    use super::{FormatoMcp, Path, json_instalar, json_remover};

    pub fn instalar(atual: &str, binario: &Path) -> Result<String, String> {
        json_instalar(atual, FormatoMcp::JsonMcpServers, binario)
    }

    pub fn remover(atual: &str) -> Result<String, String> {
        json_remover(atual, FormatoMcp::JsonMcpServers)
    }
}

mod mcp_json_opencode {
    use super::{FormatoMcp, Path, json_instalar, json_remover};

    pub fn instalar(atual: &str, binario: &Path) -> Result<String, String> {
        json_instalar(atual, FormatoMcp::JsonOpencode, binario)
    }

    pub fn remover(atual: &str) -> Result<String, String> {
        json_remover(atual, FormatoMcp::JsonOpencode)
    }
}

fn toml_string(texto: &str) -> String {
    let mut saida = String::from("\"");
    for caractere in texto.chars() {
        match caractere {
            '\\' => saida.push_str("\\\\"),
            '"' => saida.push_str("\\\""),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if c.is_control() => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

fn toml_sem_bloco(atual: &str) -> Result<String, String> {
    let mut saida = String::new();
    let mut dentro = false;
    for linha in atual.lines() {
        let limpa = linha.trim();
        if limpa == MARCA_TOML_INICIO {
            if dentro {
                return Err("bloco MCP do arapua duplicado no config.toml".to_owned());
            }
            dentro = true;
            continue;
        }
        if limpa == MARCA_TOML_FIM {
            if !dentro {
                return Err("fim do bloco MCP do arapua sem início no config.toml".to_owned());
            }
            dentro = false;
            continue;
        }
        if dentro {
            continue;
        }
        saida.push_str(linha);
        saida.push('\n');
    }
    if dentro {
        return Err("bloco MCP do arapua sem fim no config.toml".to_owned());
    }
    if !atual.is_empty() && !saida.is_empty() && !saida.ends_with("\n\n") {
        saida.push('\n');
    }
    Ok(saida)
}

fn tem_mcp_codex_de_terceiro(texto: &str) -> bool {
    texto.lines().any(|linha| {
        let limpa = linha.trim();
        limpa == format!("[mcp_servers.{MCP_NOME}]")
            || limpa.starts_with(&format!("[mcp_servers.{MCP_NOME}."))
    })
}

mod mcp_toml {
    use super::{
        MARCA_TOML_FIM, MARCA_TOML_INICIO, MCP_NOME, Path, tem_mcp_codex_de_terceiro,
        toml_sem_bloco, toml_string,
    };

    pub fn instalar(atual: &str, binario: &Path) -> Result<String, String> {
        let limpo = toml_sem_bloco(atual)?;
        if tem_mcp_codex_de_terceiro(&limpo) {
            return Err(format!(
                "já existe [mcp_servers.{MCP_NOME}] no config.toml que não é do arapua; nada foi alterado"
            ));
        }
        let mut novo = limpo;
        if !novo.is_empty() && !novo.ends_with("\n\n") {
            novo.push('\n');
        }
        novo.push_str(MARCA_TOML_INICIO);
        novo.push('\n');
        novo.push_str(&format!("[mcp_servers.{MCP_NOME}]\n"));
        novo.push_str(&format!(
            "command = {}\n",
            toml_string(&binario.display().to_string())
        ));
        novo.push_str("args = [\"mcp\"]\n");
        novo.push_str(MARCA_TOML_FIM);
        novo.push('\n');
        Ok(novo)
    }

    pub fn remover(atual: &str) -> Result<String, String> {
        if !atual.contains(MARCA_TOML_INICIO) {
            return Ok(atual.to_owned());
        }
        toml_sem_bloco(atual)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alvo_json() -> FormatoMcp {
        FormatoMcp::JsonMcpServers
    }

    #[test]
    fn skill_instala_e_remove_idempotente_e_dry_run_nao_grava() {
        let dir = tempfile::tempdir().expect("dir");
        let home = dir.path();
        let config = home.join(".config");
        let binario = Path::new("/usr/bin/arapua");

        let plano =
            aplicar(home, &config, "pi", binario, Operacao::InstalarSkill, true).expect("dry");
        assert!(plano.iter().any(|linha| linha.contains("gravaria")));
        let caminho = home.join(".agents/skills/arapua/SKILL.md");
        assert!(!caminho.exists(), "dry-run não pode gravar");

        aplicar(home, &config, "pi", binario, Operacao::InstalarSkill, false).expect("instalar");
        assert_eq!(
            std::fs::read_to_string(&caminho).expect("ler"),
            SKILL_CONTEUDO
        );
        assert!(situacao(home, &config, "pi").expect("situação").skill);

        let repetido =
            aplicar(home, &config, "pi", binario, Operacao::InstalarSkill, false).expect("repetir");
        assert!(repetido.iter().any(|linha| linha.contains("já instalada")));

        aplicar(home, &config, "pi", binario, Operacao::RemoverSkill, false).expect("remover");
        assert!(!caminho.exists());
        assert!(!situacao(home, &config, "pi").expect("situação").skill);
    }

    #[test]
    fn mcp_json_instala_sem_apagar_terceiros_e_recusa_colisao() {
        let atual = r#"{"tema":"dark","mcpServers":{"outro":{"command":"x"}}}"#;
        let binario = Path::new("/usr/bin/arapua");
        let novo = json_instalar(atual, alvo_json(), binario).expect("instalar");
        let valor: Value = serde_json::from_str(&novo).expect("json");
        assert_eq!(valor["tema"], "dark");
        assert_eq!(valor["mcpServers"]["outro"]["command"], "x");
        assert_eq!(valor["mcpServers"]["arapua"]["args"][0], "mcp");
        assert!(mcp_instalado(&novo, alvo_json()));
        assert_eq!(
            novo,
            json_instalar(&novo, alvo_json(), binario).expect("idempotente")
        );
        let sem_nosso: Value =
            serde_json::from_str(&json_remover(&novo, alvo_json()).expect("remover"))
                .expect("json");
        assert!(sem_nosso["mcpServers"].get("arapua").is_none());
        assert_eq!(sem_nosso["mcpServers"]["outro"]["command"], "x");
        assert_eq!(sem_nosso["tema"], "dark");

        let conflito = r#"{"mcpServers":{"arapua":{"command":"/outro"}}}"#;
        assert!(json_instalar(conflito, alvo_json(), binario).is_err());
        assert_eq!(
            json_remover(conflito, alvo_json()).expect("remover"),
            conflito
        );
    }

    #[test]
    fn mcp_opencode_usa_mcp_servers_e_respeita_marca() {
        let binario = Path::new("/home/ana/arapua");
        let novo = json_instalar("{}", FormatoMcp::JsonOpencode, binario).expect("instalar");
        let valor: Value = serde_json::from_str(&novo).expect("json");
        assert_eq!(valor["mcp"]["servers"]["arapua"]["type"], "local");
        assert_eq!(valor["mcp"]["servers"]["arapua"]["command"][1], "mcp");
        assert!(mcp_instalado(&novo, FormatoMcp::JsonOpencode));
        assert_eq!(
            novo,
            json_instalar(&novo, FormatoMcp::JsonOpencode, binario).expect("idem")
        );
        let sem_nosso: Value =
            serde_json::from_str(&json_remover(&novo, FormatoMcp::JsonOpencode).expect("remover"))
                .expect("json");
        assert!(sem_nosso["mcp"]["servers"].get("arapua").is_none());
    }

    #[test]
    fn mcp_codex_toml_preserva_config_e_remove_so_o_bloco_gerenciado() {
        let atual = "model = \"gpt-5\"\n[tui]\ntheme = \"dark\"\n";
        let binario = Path::new("/usr/bin/arapua");
        let novo = mcp_toml::instalar(atual, binario).expect("instalar");
        assert!(novo.contains("model = \"gpt-5\""));
        assert!(novo.contains("[mcp_servers.arapua]"));
        assert!(novo.contains("command = \"/usr/bin/arapua\""));
        assert!(mcp_instalado(&novo, FormatoMcp::TomlCodex));
        assert_eq!(
            novo,
            mcp_toml::instalar(&novo, binario).expect("idempotente")
        );

        let removido = mcp_toml::remover(&novo).expect("remover");
        assert_eq!(removido.trim(), atual.trim());
        assert!(!mcp_instalado(&removido, FormatoMcp::TomlCodex));

        let conflito = "model = \"x\"\n[mcp_servers.arapua]\ncommand = \"outro\"\n";
        assert!(mcp_toml::instalar(conflito, binario).is_err());
    }

    #[test]
    fn caminhos_dos_quatro_agentes_sao_distintos() {
        let dir = tempfile::tempdir().expect("dir");
        let home = dir.path();
        let config = home.join(".config");
        let lista = alvos(home, &config);
        let nomes: Vec<&str> = lista.iter().map(|a| a.agente).collect();
        assert_eq!(nomes, ["claude", "codex", "opencode", "pi"]);
        assert_eq!(lista[0].skill, home.join(".claude/skills/arapua/SKILL.md"));
        assert_eq!(lista[3].mcp, home.join(".pi/agent/mcp.json"));
    }
}
