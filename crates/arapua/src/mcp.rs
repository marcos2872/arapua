//! Servidor MCP local e fino sobre o CLI/socket existente (`T737`).
//!
//! Fala JSON-RPC 2.0 por stdio (uma mensagem JSON por linha, como o MCP especifica) e só expõe
//! os subcomandos que o CLI já tem: nada de I/O arbitrário nem comandos novos. O processo herda
//! `ARAPUA_*` da aba onde o agente foi aberto, então o contexto de worktree/aba é o mesmo do CLI.

use std::io::{BufRead, Write};
use std::process::Command;

use serde_json::{Value, json};

const VERSAO_PROTOCOLO: &str = "2024-11-05";

/// Nome/versão do servidor no handshake.
const SERVIDOR: &str = "arapua";

/// Executor de um comando CLI: recebe argv e devolve stdout ou erro.
type Executor<'a> = &'a mut dyn FnMut(&[String]) -> Result<String, String>;

fn resposta(id: Value, result: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string()
}

fn erro(id: Value, codigo: i64, mensagem: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": mensagem}}).to_string()
}

fn texto_arg(args: &Value, chave: &str) -> Option<String> {
    args.get(chave)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|valor| !valor.is_empty())
        .map(str::to_owned)
}

fn bool_arg(args: &Value, chave: &str) -> bool {
    args.get(chave).and_then(Value::as_bool).unwrap_or(false)
}

fn ferramentas() -> Value {
    let vazio = json!({"type": "object", "properties": {}, "additionalProperties": false});
    json!([
        {
            "name": "arapua_repos",
            "description": "Lista os repositórios/pastas abertos no arapua (TSV).",
            "inputSchema": vazio
        },
        {
            "name": "arapua_worktrees",
            "description": "Lista as worktrees abertas com branch, status e qual está ativa.",
            "inputSchema": vazio
        },
        {
            "name": "arapua_tabs",
            "description": "Lista as abas da worktree (ou da ativa): id, foco e título.",
            "inputSchema": {
                "type": "object",
                "properties": {"worktree": {"type": "string", "description": "Caminho da worktree (opcional)"}},
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_panes",
            "description": "Lista os painéis da worktree (ou da ativa): id, foco e quantidade de abas.",
            "inputSchema": {
                "type": "object",
                "properties": {"worktree": {"type": "string", "description": "Caminho da worktree (opcional)"}},
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_open",
            "description": "Traz a janela do arapua para frente, opcionalmente selecionando uma worktree.",
            "inputSchema": {
                "type": "object",
                "properties": {"worktree": {"type": "string"}},
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_new_tab",
            "description": "Abre uma aba nova no painel focado, com título e texto iniciais opcionais.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "worktree": {"type": "string"},
                    "title": {"type": "string"},
                    "input": {"type": "string", "description": "Texto digitado e Enter logo depois de abrir"}
                },
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_tab_send",
            "description": "Digita texto e pressiona Enter numa aba (padrão: aba focada).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tab": {"type": "integer", "description": "Id da aba (opcional)"},
                    "input": {"type": "string", "description": "Texto a enviar"}
                },
                "required": ["input"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_broadcast",
            "description": "Envia o mesmo texto (com Enter) aos agentes vivos da worktree ou de toda a janela.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": {"type": "string"},
                    "all": {"type": "boolean", "description": "true = todos os projetos da janela"}
                },
                "required": ["input"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_agenda_list",
            "description": "Lista a fila de agendamentos pendente (TSV: id, nome, worktree, ação, quando).",
            "inputSchema": vazio
        },
        {
            "name": "arapua_agenda_add",
            "description": "Agenda um script ou um prompt (agente padrão) numa worktree, por atraso ou após falha de script. Use o caminho da worktree (veja arapua_worktrees).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "worktree": {"type": "string", "description": "Caminho da worktree onde a ação roda"},
                    "script": {"type": "string", "description": "Id do script em scripts.json (exclui prompt)"},
                    "prompt": {"type": "string", "description": "Prompt enviado ao agente padrão (exclui script)"},
                    "delay": {"type": "string", "description": "Atraso antes de rodar: 30s, 10m, 2h, 1d (padrão 5m)"},
                    "on_failure": {"type": "boolean", "description": "Dispara quando um script do projeto falhar (ignora delay)"},
                    "name": {"type": "string", "description": "Rótulo opcional na fila"}
                },
                "required": ["worktree"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_agenda_cancel",
            "description": "Cancela um agendamento pendente pelo id devolvido por arapua_agenda_list.",
            "inputSchema": {
                "type": "object",
                "properties": {"id": {"type": "string"}},
                "required": ["id"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_worktree_new",
            "description": "Cria uma worktree nova no repositório e, com `prompt`, abre uma aba rodando o agente de código padrão já com esse prompt. Use `repo` fora da sessão; dentro de uma aba o padrão é o projeto da sessão. A criação do git roda em thread no app: confira com `arapua_worktrees` e acompanhe com `arapua_agents`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "repo": {"type": "string", "description": "Caminho do repositório (opcional; padrão: projeto da sessão, ARAPUA_ROOT_PATH)"},
                    "branch": {"type": "string", "description": "Nome da branch/worktree nova"},
                    "base": {"type": "string", "description": "Ref base (opcional; padrão HEAD)"},
                    "prompt": {"type": "string", "description": "Prompt inicial do agente padrão na worktree nova (opcional)"}
                },
                "required": ["branch"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_agents",
            "description": "Lista os agentes presentes nas abas com estado de presença e últimas linhas da tela (TSV: worktree, aba, foco, título, agente, estado, atividade). Sem `worktree`, lista todas as worktrees abertas.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "worktree": {"type": "string", "description": "Caminho ou id da worktree (opcional; omitido = todas)"}
                },
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_worktree_delete",
            "description": "Remove uma worktree pelo caminho ou id (arapua_worktrees). Apaga a worktree e a branch; é uma ação sensível e a política do app pode pedir confirmação.",
            "inputSchema": {
                "type": "object",
                "properties": {"path": {"type": "string", "description": "Caminho ou id percent-encoded da worktree"}},
                "required": ["path"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_worktree_select",
            "description": "Seleciona uma worktree pelo caminho.",
            "inputSchema": {
                "type": "object",
                "properties": {"path": {"type": "string"}},
                "required": ["path"],
                "additionalProperties": false
            }
        },
        {
            "name": "arapua_settings",
            "description": "Abre Configurações numa seção opcional (geral, terminal, atalhos, agentes, scripts, agenda, dev).",
            "inputSchema": {
                "type": "object",
                "properties": {"section": {"type": "string"}},
                "additionalProperties": false
            }
        }
    ])
}

/// Traduz uma chamada de ferramenta em argv do CLI, ou `None` se a ferramenta não existe.
fn argv_da_ferramenta(nome: &str, args: &Value) -> Option<Vec<String>> {
    let mut argv: Vec<String> = Vec::new();
    match nome {
        "arapua_repos" => argv.extend(["repo", "list"].map(str::to_owned)),
        "arapua_worktrees" => argv.extend(["worktree", "list"].map(str::to_owned)),
        "arapua_tabs" => {
            argv.extend(["tab", "list"].map(str::to_owned));
            if let Some(worktree) = texto_arg(args, "worktree") {
                argv.push("--worktree".to_owned());
                argv.push(worktree);
            }
        }
        "arapua_panes" => {
            argv.extend(["pane", "list"].map(str::to_owned));
            if let Some(worktree) = texto_arg(args, "worktree") {
                argv.push("--worktree".to_owned());
                argv.push(worktree);
            }
        }
        "arapua_open" => {
            argv.push("open".to_owned());
            if let Some(worktree) = texto_arg(args, "worktree") {
                argv.push("--worktree".to_owned());
                argv.push(worktree);
            }
        }
        "arapua_new_tab" => {
            argv.extend(["tab", "new"].map(str::to_owned));
            if let Some(worktree) = texto_arg(args, "worktree") {
                argv.push("--worktree".to_owned());
                argv.push(worktree);
            }
            if let Some(title) = texto_arg(args, "title") {
                argv.push("--title".to_owned());
                argv.push(title);
            }
            if let Some(entrada) = texto_arg(args, "input") {
                argv.push("-i".to_owned());
                argv.push(entrada);
            }
        }
        "arapua_tab_send" => {
            let texto = texto_arg(args, "input")?;
            argv.extend(["tab", "send"].map(str::to_owned));
            if let Some(aba) = args.get("tab").and_then(Value::as_u64) {
                argv.push(aba.to_string());
            }
            argv.push("-i".to_owned());
            argv.push(texto);
        }
        "arapua_broadcast" => {
            let texto = texto_arg(args, "input")?;
            argv.extend(["broadcast", "-i", &texto].map(str::to_owned));
            if bool_arg(args, "all") {
                argv.push("--all".to_owned());
            }
        }
        "arapua_agenda_list" => argv.extend(["agenda", "list"].map(str::to_owned)),
        "arapua_agenda_add" => {
            let worktree = texto_arg(args, "worktree")?;
            let script = texto_arg(args, "script");
            let prompt = texto_arg(args, "prompt");
            if script.is_some() == prompt.is_some() {
                return None;
            }
            argv.extend(["agenda", "add", "-w", &worktree].map(str::to_owned));
            if let Some(nome) = texto_arg(args, "name") {
                argv.push("--name".to_owned());
                argv.push(nome);
            }
            if let Some(script) = script {
                argv.push("--script".to_owned());
                argv.push(script);
            } else {
                argv.push("--prompt".to_owned());
                argv.push(prompt?);
            }
            if bool_arg(args, "on_failure") {
                argv.push("--on-failure".to_owned());
            } else {
                let delay = texto_arg(args, "delay").unwrap_or_else(|| "5m".to_owned());
                argv.push("--after".to_owned());
                argv.push(delay);
            }
        }
        "arapua_agenda_cancel" => {
            let id = texto_arg(args, "id")?;
            argv.extend(["agenda", "cancel", &id].map(str::to_owned));
        }
        "arapua_agents" => {
            argv.extend(["agent", "list"].map(str::to_owned));
            if let Some(worktree) = texto_arg(args, "worktree") {
                argv.push("--worktree".to_owned());
                argv.push(worktree);
            } else {
                argv.push("--all".to_owned());
            }
        }
        "arapua_worktree_new" => {
            let branch = texto_arg(args, "branch")?;
            argv.extend(["worktree", "new"].map(str::to_owned));
            if let Some(repo) = texto_arg(args, "repo") {
                argv.push("--repo".to_owned());
                argv.push(repo);
            }
            argv.push("--branch".to_owned());
            argv.push(branch);
            if let Some(base) = texto_arg(args, "base") {
                argv.push("--base".to_owned());
                argv.push(base);
            }
            if let Some(prompt) = texto_arg(args, "prompt") {
                argv.push("--prompt".to_owned());
                argv.push(prompt);
            }
        }
        "arapua_worktree_delete" => {
            let caminho = texto_arg(args, "path")?;
            argv.extend(["worktree", "delete", &caminho].map(str::to_owned));
        }
        "arapua_worktree_select" => {
            let caminho = texto_arg(args, "path")?;
            argv.extend(["worktree", "select", &caminho].map(str::to_owned));
        }
        "arapua_settings" => {
            argv.push("settings".to_owned());
            if let Some(secao) = texto_arg(args, "section") {
                argv.push(secao);
            }
        }
        _ => return None,
    }
    Some(argv)
}

fn chamar_ferramenta(id: Value, params: &Value, executar: Executor<'_>) -> String {
    let Some(nome) = params.get("name").and_then(Value::as_str) else {
        return erro(id, -32602, "tools/call sem name");
    };
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let Some(argv) = argv_da_ferramenta(nome, &args) else {
        return erro(id, -32602, &format!("ferramenta desconhecida: {nome}"));
    };
    match executar(&argv) {
        Ok(saida) => {
            let saida = if saida.trim().is_empty() {
                "ok".to_owned()
            } else {
                saida
            };
            resposta(
                id,
                json!({
                    "content": [{"type": "text", "text": saida}],
                    "isError": false
                }),
            )
        }
        Err(erro_cli) => resposta(
            id,
            json!({
                "content": [{"type": "text", "text": erro_cli}],
                "isError": true
            }),
        ),
    }
}

/// Processa uma linha JSON-RPC. `None` para notificações (sem `id`).
///
/// A função é pura o bastante para teste: quem executa comandos entra por `executar`.
pub fn lidar_linha(linha: &str, executar: Executor<'_>) -> Option<String> {
    if linha.trim().is_empty() {
        return None;
    }
    let valor: Value = match serde_json::from_str(linha) {
        Ok(valor) => valor,
        Err(json_erro) => {
            return Some(erro(
                Value::Null,
                -32700,
                &format!("JSON inválido: {json_erro}"),
            ));
        }
    };
    let id = valor.get("id").cloned();
    let metodo = valor.get("method").and_then(Value::as_str).unwrap_or("");
    let params = valor.get("params").cloned().unwrap_or_else(|| json!({}));

    // Notificação (sem id): o cliente não espera resposta.
    let id = id?;

    match metodo {
        "initialize" => {
            let versao = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(VERSAO_PROTOCOLO);
            Some(resposta(
                id,
                json!({
                    "protocolVersion": versao,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": SERVIDOR, "version": crate::about::VERSION}
                }),
            ))
        }
        "ping" => Some(resposta(id, json!({}))),
        "tools/list" => Some(resposta(id, json!({"tools": ferramentas()}))),
        "tools/call" => Some(chamar_ferramenta(id, &params, executar)),
        outro => Some(erro(id, -32601, &format!("método desconhecido: {outro}"))),
    }
}

fn executar_cli(argv: &[String]) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|erro| format!("binário do arapua: {erro}"))?;
    let saida = Command::new(exe)
        .args(argv)
        .output()
        .map_err(|erro| format!("arapua {}: {erro}", argv.join(" ")))?;
    let texto = String::from_utf8_lossy(&saida.stdout).trim_end().to_owned();
    let erro = String::from_utf8_lossy(&saida.stderr).trim_end().to_owned();
    if saida.status.success() {
        Ok(texto)
    } else if erro.is_empty() {
        Err(if texto.is_empty() {
            format!("arapua {} saiu com {}", argv.join(" "), saida.status)
        } else {
            texto
        })
    } else {
        Err(erro)
    }
}

/// Laço stdio do `arapua mcp`. Devolve o código de saída.
pub fn servir() -> i32 {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for linha in stdin.lock().lines() {
        let Ok(linha) = linha else {
            break;
        };
        if let Some(resposta) = lidar_linha(&linha, &mut executar_cli)
            && writeln!(stdout, "{resposta}").is_err()
        {
            break;
        }
        let _ = stdout.flush();
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn executar_falso(argv: &[String]) -> Result<String, String> {
        Ok(argv.join(" "))
    }

    #[test]
    fn initialize_e_list_dizem_capacidade_de_ferramentas() {
        let init = lidar_linha(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&init).expect("json");
        assert_eq!(valor["result"]["serverInfo"]["name"], "arapua");
        assert!(valor["result"]["capabilities"]["tools"].is_object());

        let lista = lidar_linha(
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&lista).expect("json");
        let nomes: Vec<&str> = valor["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert!(nomes.contains(&"arapua_worktrees"));
        assert!(nomes.contains(&"arapua_tab_send"));
        assert!(nomes.contains(&"arapua_broadcast"));
        assert!(nomes.contains(&"arapua_agenda_add"));
        assert!(nomes.contains(&"arapua_agenda_cancel"));
        assert!(nomes.contains(&"arapua_worktree_new"));
        assert!(nomes.contains(&"arapua_worktree_delete"));
        assert!(nomes.contains(&"arapua_agents"));
    }

    #[test]
    fn tools_call_mapeia_para_cli_e_propaga_erro() {
        let ok = lidar_linha(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"arapua_tab_send","arguments":{"tab":7,"input":"oi"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&ok).expect("json");
        assert_eq!(valor["result"]["isError"], false);
        assert_eq!(valor["result"]["content"][0]["text"], "tab send 7 -i oi");

        let agenda = lidar_linha(
            r#"{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"arapua_agenda_add","arguments":{"worktree":"/repo/wt","prompt":"rode os testes","delay":"2h","name":"testes"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&agenda).expect("json");
        assert_eq!(valor["result"]["isError"], false);
        assert_eq!(
            valor["result"]["content"][0]["text"],
            "agenda add -w /repo/wt --name testes --prompt rode os testes --after 2h"
        );

        let worktree = lidar_linha(
            r#"{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"arapua_worktree_new","arguments":{"repo":"/repo","branch":"feat/x","base":"main","prompt":"rode os testes"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&worktree).expect("json");
        assert_eq!(valor["result"]["isError"], false);
        assert_eq!(
            valor["result"]["content"][0]["text"],
            "worktree new --repo /repo --branch feat/x --base main --prompt rode os testes"
        );

        let agentes = lidar_linha(
            r#"{"jsonrpc":"2.0","id":33,"method":"tools/call","params":{"name":"arapua_agents","arguments":{}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&agentes).expect("json");
        assert_eq!(valor["result"]["content"][0]["text"], "agent list --all");

        let agentes_wt = lidar_linha(
            r#"{"jsonrpc":"2.0","id":34,"method":"tools/call","params":{"name":"arapua_agents","arguments":{"worktree":"/repo/wt"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&agentes_wt).expect("json");
        assert_eq!(
            valor["result"]["content"][0]["text"],
            "agent list --worktree /repo/wt"
        );

        let apagar = lidar_linha(
            r#"{"jsonrpc":"2.0","id":35,"method":"tools/call","params":{"name":"arapua_worktree_delete","arguments":{"path":"%2Frepo%2Fwt"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&apagar).expect("json");
        assert_eq!(valor["result"]["isError"], false);
        assert_eq!(
            valor["result"]["content"][0]["text"],
            "worktree delete %2Frepo%2Fwt"
        );

        let falha = lidar_linha(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"arapua_repos","arguments":{}}}"#,
            &mut |_: &[String]| Err("sem instância".to_owned()),
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&falha).expect("json");
        assert_eq!(valor["result"]["isError"], true);
        assert_eq!(valor["result"]["content"][0]["text"], "sem instância");

        let desconhecida = lidar_linha(
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"shell","arguments":{"cmd":"rm"}}}"#,
            &mut executar_falso,
        )
        .expect("resposta");
        let valor: Value = serde_json::from_str(&desconhecida).expect("json");
        assert_eq!(valor["error"]["code"], -32602);
    }

    #[test]
    fn notificacao_nao_responde_e_json_ruim_vira_erro_de_parse() {
        assert_eq!(
            lidar_linha(
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
                &mut executar_falso
            ),
            None
        );
        let invalido = lidar_linha("não é json", &mut executar_falso).expect("erro");
        let valor: Value = serde_json::from_str(&invalido).expect("json");
        assert_eq!(valor["error"]["code"], -32700);
    }
}
