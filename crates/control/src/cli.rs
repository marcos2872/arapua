//! O CLI `arapua`: argv → deeplink → socket (`03` §10.1 e `05` §7).
//!
//! O CLI não tem gramática própria: ele monta um deeplink e manda pelo socket. Assim o que o
//! terminal de fora pode pedir é exatamente o que um link `arapua://` pode pedir.

use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::Erro;
use crate::deeplink;
use crate::proto::{
    self, Acao, AgendaInfo, AgentInfo, Consulta, Eixo, Origem, PaneInfo, Pedido, Resposta, TabInfo,
};
use crate::socket;

/// Orçamento padrão de espera do app (`03` §10.1).
pub const TIMEOUT_PADRAO: u64 = 180;

/// Folga sobre o orçamento do app, para receber a resposta de timeout dele em vez de estourar a
/// própria leitura.
const FOLGA: u64 = 5;

/// Texto de uso, curto o bastante para caber num terminal.
const USO: &str = "\
uso: arapua <comando> [opções]

  open [--worktree <id>]                       traz a janela para frente
  socket                                       imprime o socket da instância viva
  tab list [-f] [--worktree <id>]              TSV: id, focada, título
  tab new [-i <texto>] [--title <t>] [-p <painel|aba>] [--background]
  tab focus|close [<id>]
  tab rename [<id>] --title <t>
  tab send [<id>] -i <texto>                   digita e dá Enter
  broadcast -i <texto> [--all]                  envia o texto a todos os agentes vivos
  agenda list                                  TSV: id, nome, worktree, ação, quando
  agenda add -w <worktree> (--script <id> | --prompt <texto>)
             [--after <tempo>|--on-failure] [--name <nome>]
  agenda cancel <id>                           tira um agendamento da fila
  agent list [-f] [--worktree <id>] [--all]   TSV: worktree, aba, foco, título, agente, estado, atividade
  agent report --agent <id> --event <evento>    presença de agente sem tty (OpenCode)
               [--cwd <dir>] [--pid <n>]
  pane list [-f] [--worktree <id>]             TSV: id, focado, abas
  pane focus (-p <painel> | -d next|prev|left|right|up|down)
  pane split [-p <painel>] [-d h|v] [-i <texto>]
  pane close [-p <painel>]
  repo list                                    TSV: id, nome, tipo, worktrees
  repo add|remove <caminho>
  worktree list                                TSV: id, branch, status, ativa
  worktree new <repo> --branch <nome> [--base <ref>] [--prompt <texto>]
  worktree select|archive|unarchive|pin|unpin|delete <caminho|id>
  settings [geral|terminal|atalhos|agentes|scripts|dev|agenda]
  mcp                                          servidor MCP local por stdio (JSON-RPC)

globais: --timeout <s> (0 = infinito, padrão 180), --socket <caminho>
sem alvo, o comando usa o contexto da sessão (ARAPUA_TAB_ID / ARAPUA_WORKTREE_ID)";

/// O que o `main` deve fazer depois do modo CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saida {
    /// Imprimiu o que tinha para imprimir; este é o código de saída.
    Codigo(i32),
    /// Não há instância viva: abrir a janela (já com a URL, quando veio uma).
    AbrirApp {
        /// Deeplink a despachar depois do boot.
        url: Option<String>,
    },
}

/// O primeiro argumento é de um subcomando (ou uma URL do app)?
#[must_use]
pub fn e_comando(argv: &[String]) -> bool {
    match argv.first().map(String::as_str) {
        Some(
            "open" | "socket" | "tab" | "pane" | "agent" | "surface" | "repo" | "worktree"
            | "broadcast" | "agenda" | "settings" | "help" | "-h" | "--help",
        ) => true,
        // Qualquer flag é do CLI: sem isso, `arapua --versao` abriria uma janela por engano.
        Some(flag) if flag.starts_with('-') => true,
        Some(url) => url.starts_with(deeplink::ESQUEMA),
        None => false,
    }
}

/// Executa o CLI. Imprime em stdout/stderr o que couber ao comando.
#[must_use]
pub fn executar(argv: &[String]) -> Saida {
    // `--help` vale em qualquer posição, antes de o parser reclamar de flag desconhecida.
    if argv
        .iter()
        .any(|arg| matches!(arg.as_str(), "-h" | "--help"))
    {
        println!("{USO}");
        return Saida::Codigo(0);
    }

    let opcoes = match analisar(argv) {
        Ok(opcoes) => opcoes,
        Err(erro) => return uso(&erro),
    };

    let Some(comando) = opcoes.pos.first().cloned() else {
        return uso(&Erro::Comando("falta o comando".to_owned()));
    };

    // Comandos que não falam com o app.
    match comando.as_str() {
        "socket" => return socket_do_dono(&opcoes),
        "surface" => return substituicao(),
        "help" => {
            println!("{USO}");
            return Saida::Codigo(0);
        }
        _ => {}
    }

    // URL vinda de outro app: vai como veio, marcada para a política (`03` §10.3).
    if comando.starts_with(deeplink::ESQUEMA) {
        return match deeplink::parse(&comando) {
            Ok(acao) => enviar(
                Pedido::Acao {
                    acao,
                    origem: Origem::Deeplink,
                },
                &opcoes,
                Some(comando),
            ),
            Err(erro) => falha(&erro),
        };
    }

    match montar(&comando, &opcoes) {
        Ok(pedido) => enviar(pedido, &opcoes, None),
        Err(erro) => uso(&erro),
    }
}

/// Opções lidas do argv.
#[derive(Debug, Default)]
struct Opcoes {
    timeout: Option<u64>,
    socket: Option<PathBuf>,
    input: Option<String>,
    title: Option<String>,
    pane: Option<u64>,
    direction: Option<String>,
    focused: bool,
    background: bool,
    all: bool,
    worktree: Option<String>,
    branch: Option<String>,
    base: Option<String>,
    prompt: Option<String>,
    script: Option<String>,
    after: Option<u64>,
    on_failure: bool,
    name: Option<String>,
    repo: Option<String>,
    agent: Option<String>,
    event: Option<String>,
    cwd: Option<std::path::PathBuf>,
    pid: Option<u32>,
    pos: Vec<String>,
}

impl Opcoes {
    fn timeout(&self) -> u64 {
        self.timeout.unwrap_or(TIMEOUT_PADRAO)
    }
}

fn analisar(argv: &[String]) -> Result<Opcoes, Erro> {
    let mut opcoes = Opcoes::default();
    let mut itens = argv.iter();

    while let Some(item) = itens.next() {
        let mut valor = |nome: &str| -> Result<String, Erro> {
            itens
                .next()
                .cloned()
                .ok_or_else(|| Erro::Comando(format!("`{nome}` precisa de um valor")))
        };

        match item.as_str() {
            "-i" | "--input" => opcoes.input = Some(valor(item)?),
            "--title" => opcoes.title = Some(valor(item)?),
            "-p" | "--pane" => opcoes.pane = Some(numero(&valor(item)?, item)?),
            "-d" | "--direction" => opcoes.direction = Some(valor(item)?),
            "-f" | "--focused" => opcoes.focused = true,
            "--background" => opcoes.background = true,
            "--all" => opcoes.all = true,
            "-w" | "--worktree" => opcoes.worktree = Some(valor(item)?),
            "--branch" => opcoes.branch = Some(valor(item)?),
            "--base" => opcoes.base = Some(valor(item)?),
            "--prompt" => opcoes.prompt = Some(valor(item)?),
            "--script" => opcoes.script = Some(valor(item)?),
            "--after" => opcoes.after = Some(duracao(&valor(item)?)?),
            "--on-failure" => opcoes.on_failure = true,
            "--name" => opcoes.name = Some(valor(item)?),
            "--repo" => opcoes.repo = Some(valor(item)?),
            "--agent" => opcoes.agent = Some(valor(item)?),
            "--event" => opcoes.event = Some(valor(item)?),
            "--cwd" => opcoes.cwd = Some(std::path::PathBuf::from(valor(item)?)),
            "--pid" => {
                let texto = valor(item)?;
                opcoes.pid =
                    Some(texto.parse().map_err(|_| {
                        Erro::Comando(format!("`--pid` precisa ser número: {texto}"))
                    })?);
            }
            "--timeout" => opcoes.timeout = Some(numero(&valor(item)?, item)?),
            "--socket" => opcoes.socket = Some(PathBuf::from(valor(item)?)),
            outro if outro.starts_with('-') => {
                return Err(Erro::Comando(format!("opção desconhecida: `{outro}`")));
            }
            outro => opcoes.pos.push(outro.to_owned()),
        }
    }

    Ok(opcoes)
}

fn numero(texto: &str, opcao: &str) -> Result<u64, Erro> {
    texto
        .parse()
        .map_err(|_| Erro::Comando(format!("`{opcao}` espera um número, não `{texto}`")))
}

/// Duração curta para agenda: segundos nus ou sufixo `s`, `m`, `h`, `d` (`30m`, `2h`, `1d`).
fn duracao(texto: &str) -> Result<u64, Erro> {
    let texto = texto.trim();
    let (numero, multiplicador) = match texto.as_bytes().last().copied() {
        Some(b's') => (&texto[..texto.len() - 1], 1_u64),
        Some(b'm') => (&texto[..texto.len() - 1], 60),
        Some(b'h') => (&texto[..texto.len() - 1], 3_600),
        Some(b'd') => (&texto[..texto.len() - 1], 86_400),
        _ => (texto, 1),
    };
    let valor: u64 = numero.parse().map_err(|_| {
        Erro::Comando(format!(
            "`--after` precisa de tempo como 30m, 2h ou 1d: `{texto}`"
        ))
    })?;
    if valor == 0 {
        return Err(Erro::Comando(
            "`--after` precisa de um tempo maior que zero".to_owned(),
        ));
    }
    valor
        .checked_mul(multiplicador)
        .ok_or_else(|| Erro::Comando("`--after` passou do limite".to_owned()))
}

/// Traduz o subcomando no pedido que vai para o socket.
fn montar(comando: &str, opcoes: &Opcoes) -> Result<Pedido, Erro> {
    let acao = match comando {
        "open" => Acao::AbrirJanela {
            worktree: worktree(opcoes)?,
        },
        "settings" => Acao::AbrirConfiguracoes {
            secao: opcoes.pos.get(1).cloned(),
        },
        "repo" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => return Ok(Pedido::Consulta(Consulta::Repos)),
            Some(acao @ ("add" | "remove")) => {
                let caminho = opcoes
                    .pos
                    .get(2)
                    .filter(|caminho| !caminho.is_empty())
                    .map(PathBuf::from)
                    .or_else(|| opcoes.repo.clone().map(PathBuf::from))
                    .ok_or_else(|| Erro::Comando(format!("`repo {acao}` precisa de <caminho>")))?;
                if acao == "add" {
                    Acao::AbrirRepositorio { caminho }
                } else {
                    Acao::RemoverRepositorio { caminho }
                }
            }
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `repo` (list, add, remove)".to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `repo` desconhecido: `{outro}`"
                )));
            }
        },
        "worktree" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => return Ok(Pedido::Consulta(Consulta::Worktrees)),
            Some("new") => {
                let texto = opcoes
                    .repo
                    .clone()
                    .or_else(|| opcoes.pos.get(2).cloned())
                    .or_else(|| std::env::var("ARAPUA_ROOT_PATH").ok())
                    .ok_or_else(|| {
                        Erro::Comando("`worktree new` precisa do repositório".to_owned())
                    })?;
                let repositorio = deeplink::decodificar_id(&texto)?;
                Acao::CriarWorktree {
                    repositorio,
                    branch: exigir(&opcoes.branch, "--branch")?,
                    base: opcoes.base.clone(),
                    prompt: opcoes.prompt.clone(),
                }
            }
            Some(acao @ ("select" | "archive" | "unarchive" | "pin" | "unpin" | "delete")) => {
                let texto = opcoes
                    .pos
                    .get(2)
                    .cloned()
                    .or_else(|| opcoes.worktree.clone())
                    .ok_or_else(|| {
                        Erro::Comando(format!("`worktree {acao}` precisa de <caminho>"))
                    })?;
                let caminho = deeplink::decodificar_id(&texto)?;
                match acao {
                    "select" => Acao::SelecionarWorktree(caminho),
                    "archive" => Acao::ArquivarWorktree {
                        caminho,
                        arquivada: true,
                    },
                    "unarchive" => Acao::ArquivarWorktree {
                        caminho,
                        arquivada: false,
                    },
                    "pin" => Acao::DefinirFixo {
                        caminho,
                        fixa: true,
                    },
                    "unpin" => Acao::DefinirFixo {
                        caminho,
                        fixa: false,
                    },
                    _ => Acao::ApagarWorktree(caminho),
                }
            }
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `worktree` (list, new, select, archive, delete)"
                        .to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `worktree` desconhecido: `{outro}`"
                )));
            }
        },
        "agenda" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => return Ok(Pedido::Consulta(Consulta::Agenda)),
            Some("add") => {
                let caminho = worktree(opcoes)?.ok_or_else(|| {
                    Erro::Comando("`agenda add` precisa de --worktree <worktree>".to_owned())
                })?;
                let script = opcoes
                    .script
                    .clone()
                    .filter(|valor| !valor.trim().is_empty());
                let prompt = opcoes
                    .prompt
                    .clone()
                    .filter(|valor| !valor.trim().is_empty());
                if script.is_some() == prompt.is_some() {
                    return Err(Erro::Comando(
                        "`agenda add` precisa de --script <id> ou --prompt <texto> (só um)"
                            .to_owned(),
                    ));
                }
                if !opcoes.on_failure && opcoes.after.is_none() {
                    return Err(Erro::Comando(
                        "`agenda add` precisa de --after <tempo> (ex.: 30m) ou --on-failure"
                            .to_owned(),
                    ));
                }
                Acao::Agendar {
                    worktree: caminho,
                    nome: opcoes.name.clone(),
                    script,
                    prompt,
                    atraso_segundos: opcoes.after,
                    apos_falha: opcoes.on_failure,
                }
            }
            Some("cancel") => {
                let id = opcoes
                    .pos
                    .get(2)
                    .filter(|id| !id.trim().is_empty())
                    .cloned()
                    .ok_or_else(|| Erro::Comando("`agenda cancel` precisa de <id>".to_owned()))?;
                Acao::CancelarAgendamento { id }
            }
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `agenda` (list, add, cancel)".to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `agenda` desconhecido: `{outro}`"
                )));
            }
        },
        "broadcast" => Acao::Difundir {
            texto: exigir(&opcoes.input, "-i/--input")?,
            todos: opcoes.all,
        },
        "tab" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => {
                return Ok(Pedido::Consulta(Consulta::Tabs {
                    worktree: worktree(opcoes)?,
                }));
            }
            Some("new") => Acao::NovaAba {
                worktree: worktree(opcoes)?,
                alvo: opcoes.pane.or_else(contexto_aba),
                titulo: opcoes.title.clone(),
                entrada: opcoes.input.clone(),
                fundo: opcoes.background,
            },
            Some("focus") => Acao::FocarAba(Some(aba(opcoes)?)),
            Some("close") => Acao::FecharAba(Some(aba(opcoes)?)),
            Some("rename") => Acao::RenomearAba {
                aba: Some(aba(opcoes)?),
                titulo: exigir(&opcoes.title, "--title")?,
            },
            Some("send") => Acao::EnviarTexto {
                aba: Some(aba(opcoes)?),
                texto: exigir(&opcoes.input, "-i/--input")?,
            },
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `tab` (list, new, focus, close, rename, send)"
                        .to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `tab` desconhecido: `{outro}`"
                )));
            }
        },
        // Presença de agente que não tem o tty da aba (agente client/server, como o OpenCode).
        "agent" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => {
                return Ok(Pedido::Consulta(Consulta::Agents {
                    worktree: if opcoes.all { None } else { worktree(opcoes)? },
                }));
            }
            Some("report") => Acao::PresencaDeAgente {
                agente: exigir(&opcoes.agent, "--agent")?,
                evento: exigir(&opcoes.event, "--event")?,
                cwd: opcoes.cwd.clone(),
                pid: opcoes.pid,
            },
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `agent` (list, report)".to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `agent` desconhecido: `{outro}`"
                )));
            }
        },
        "pane" => match opcoes.pos.get(1).map(String::as_str) {
            Some("list") => {
                return Ok(Pedido::Consulta(Consulta::Panes {
                    worktree: worktree(opcoes)?,
                }));
            }
            Some("focus") => match (opcoes.pane, foco(opcoes.direction.as_deref())?) {
                (Some(painel), _) => Acao::FocarPainel {
                    painel: Some(painel),
                },
                (None, Some(proximo)) => Acao::CiclarFoco { proximo },
                (None, None) => {
                    return Err(Erro::Comando(
                        "`pane focus` precisa de -p <painel> ou -d <direção>".to_owned(),
                    ));
                }
            },
            Some("split") => Acao::DividirPainel {
                painel: opcoes.pane,
                eixo: eixo(opcoes.direction.as_deref())?,
                entrada: opcoes.input.clone(),
            },
            Some("close") => Acao::FecharPainel {
                painel: opcoes.pane,
            },
            None => {
                return Err(Erro::Comando(
                    "falta o subcomando de `pane` (list, focus, split, close)".to_owned(),
                ));
            }
            Some(outro) => {
                return Err(Erro::Comando(format!(
                    "subcomando de `pane` desconhecido: `{outro}`"
                )));
            }
        },
        outro => {
            return Err(Erro::Comando(format!("comando desconhecido: `{outro}`")));
        }
    };

    Ok(Pedido::Acao {
        acao,
        origem: Origem::Cli,
    })
}

fn exigir<T: Clone>(valor: &Option<T>, opcao: &str) -> Result<T, Erro> {
    valor
        .clone()
        .ok_or_else(|| Erro::Comando(format!("falta `{opcao}`")))
}

fn eixo(direcao: Option<&str>) -> Result<Eixo, Erro> {
    match direcao {
        None | Some("h" | "horizontal") => Ok(Eixo::Horizontal),
        Some("v" | "vertical") => Ok(Eixo::Vertical),
        Some(outro) => Err(Erro::Comando(format!("`-d` aceita h ou v, não `{outro}`"))),
    }
}

/// Direção do foco: o app só conhece a ordem de leitura (`next`/`prev`).
fn foco(direcao: Option<&str>) -> Result<Option<bool>, Erro> {
    match direcao {
        None => Ok(None),
        Some("next" | "right" | "down") => Ok(Some(true)),
        Some("prev" | "previous" | "left" | "up") => Ok(Some(false)),
        Some(outro) => Err(Erro::Comando(format!(
            "`-d` aceita next, prev, left, right, up ou down, não `{outro}`"
        ))),
    }
}

/// Aba alvo: o id posicional ou a aba da sessão.
fn aba(opcoes: &Opcoes) -> Result<u64, Erro> {
    match opcoes.pos.get(2) {
        Some(id) => numero(id, "aba"),
        None => contexto_aba().ok_or_else(|| {
            Erro::Comando("informe a aba (ou rode de dentro de uma aba do app)".to_owned())
        }),
    }
}

/// Aba desta sessão (`04` §4.1).
fn contexto_aba() -> Option<u64> {
    std::env::var("ARAPUA_TAB_ID").ok()?.parse().ok()
}

/// Worktree alvo: `--worktree` (id ou caminho) ou a da sessão.
fn worktree(opcoes: &Opcoes) -> Result<Option<PathBuf>, Erro> {
    if let Some(id) = &opcoes.worktree {
        return Ok(Some(deeplink::decodificar_id(id)?));
    }

    if let Ok(id) = std::env::var("ARAPUA_WORKTREE_ID") {
        return Ok(Some(deeplink::decodificar_id(&id)?));
    }

    Ok(std::env::var_os("ARAPUA_WORKTREE_PATH").map(PathBuf::from))
}

/// Leva o foco para a instância que já está rodando. `false` quando ela não respondeu.
///
/// É o que faz abrir o app de novo só trazer a janela existente: o orçamento é curto de propósito
/// (a segunda janela não pode ficar esperando 180 s por uma instância travada).
#[must_use]
pub fn trazer_instancia_viva() -> bool {
    let Some(caminho) = dono(&Opcoes::default()) else {
        return false;
    };

    trocar(
        &caminho,
        &Pedido::Acao {
            acao: Acao::AbrirJanela { worktree: None },
            origem: Origem::Cli,
        },
        Some(Duration::from_secs(5)),
    )
    .is_ok()
}

/// Manda o pedido para a instância viva e mostra a resposta.
fn enviar(pedido: Pedido, opcoes: &Opcoes, url: Option<String>) -> Saida {
    let Some(caminho) = dono(opcoes) else {
        return sem_instancia(&pedido, url);
    };

    match trocar(&caminho, &pedido, espera(opcoes.timeout())) {
        Ok(resposta) => mostrar(resposta, opcoes.focused),
        Err(Erro::SemInstancia) => sem_instancia(&pedido, url),
        Err(erro) => falha(&erro),
    }
}

/// `open` (e o deeplink) abrem a janela; o resto precisa do app rodando.
fn sem_instancia(pedido: &Pedido, url: Option<String>) -> Saida {
    if let Pedido::Acao { acao, .. } = pedido
        && (matches!(acao, Acao::AbrirJanela { .. }) || url.is_some())
    {
        return Saida::AbrirApp { url };
    }

    falha(&Erro::SemInstancia)
}

/// Orçamento de leitura da resposta.
fn espera(timeout: u64) -> Option<Duration> {
    (timeout > 0).then(|| Duration::from_secs(timeout + FOLGA))
}

/// Socket que deve atender: `--socket`, o da sessão, ou o da instância mais recente.
fn dono(opcoes: &Opcoes) -> Option<PathBuf> {
    if let Some(caminho) = &opcoes.socket {
        return Some(caminho.clone());
    }

    if let Some(caminho) = std::env::var_os("ARAPUA_SOCKET_PATH").map(PathBuf::from)
        && socket::conectar(&caminho).is_ok()
    {
        return Some(caminho);
    }

    socket::vivos(&socket::diretorio()?)
        .into_iter()
        .find(|caminho| socket::conectar(caminho).is_ok())
}

fn trocar(caminho: &Path, pedido: &Pedido, espera: Option<Duration>) -> Result<Resposta, Erro> {
    let mut conexao = socket::conectar(caminho).map_err(|_| Erro::SemInstancia)?;
    if let Some(espera) = espera {
        conexao.set_read_timeout(Some(espera))?;
    }

    socket::escrever_linha(&mut conexao, &proto::codificar_pedido(pedido))?;

    let linha =
        socket::ler_linha(BufReader::new(conexao), socket::TETO_LINHA).map_err(
            |erro| match erro.kind() {
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => Erro::SemResposta,
                _ => Erro::Io(erro.to_string()),
            },
        )?;

    proto::decodificar_resposta(&linha)
}

fn socket_do_dono(opcoes: &Opcoes) -> Saida {
    match dono(opcoes) {
        Some(caminho) => {
            println!("{}", caminho.display());
            Saida::Codigo(0)
        }
        None => falha(&Erro::SemInstancia),
    }
}

fn substituicao() -> Saida {
    eprintln!("arapua: `surface` foi substituído por `tab` e `pane`");
    Saida::Codigo(2)
}

fn mostrar(resposta: Resposta, so_focada: bool) -> Saida {
    match resposta {
        Resposta::Ok { id } => {
            if let Some(id) = id {
                println!("{id}");
            }
            Saida::Codigo(0)
        }
        Resposta::Erro(erro) => falha(&Erro::Comando(erro)),
        Resposta::Tabs(lista) => {
            for info in lista {
                if !so_focada || info.focused {
                    println!("{}", linha_de_aba(&info));
                }
            }
            Saida::Codigo(0)
        }
        Resposta::Panes(lista) => {
            for info in lista {
                if !so_focada || info.focused {
                    println!("{}", linha_de_painel(&info));
                }
            }
            Saida::Codigo(0)
        }
        Resposta::Repos(lista) => {
            for info in lista {
                println!(
                    "{}\t{}\t{}\t{}",
                    info.id, info.name, info.kind, info.worktrees
                );
            }
            Saida::Codigo(0)
        }
        Resposta::Worktrees(lista) => {
            for info in lista {
                println!(
                    "{}\t{}\t{}\t{}",
                    info.id,
                    info.branch.unwrap_or_default(),
                    info.status.nome(),
                    info.focused
                );
            }
            Saida::Codigo(0)
        }
        Resposta::Agenda(lista) => {
            for info in lista {
                println!("{}", linha_de_agendamento(&info));
            }
            Saida::Codigo(0)
        }
        Resposta::Agents(lista) => {
            for info in lista {
                if !so_focada || info.focused {
                    println!("{}", linha_de_agente(&info));
                }
            }
            Saida::Codigo(0)
        }
    }
}

/// Linha de TSV de um agendamento (`id`, nome, worktree, ação, quando).
#[must_use]
pub fn linha_de_agendamento(info: &AgendaInfo) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}",
        info.id, info.nome, info.worktree, info.acao, info.quando
    )
}

/// Linha de TSV de um agente (`worktree`, aba, foco, título, agente, estado, atividade).
#[must_use]
pub fn linha_de_agente(info: &AgentInfo) -> String {
    let campo = |texto: &str| {
        texto
            .chars()
            .map(|caractere| {
                if caractere.is_control() {
                    ' '
                } else {
                    caractere
                }
            })
            .collect::<String>()
    };
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}",
        info.worktree,
        info.tab,
        info.focused,
        campo(&info.title),
        campo(&info.agent),
        info.state,
        campo(&info.activity)
    )
}

/// Linha de TSV de uma aba (`id`, focada, título).
#[must_use]
pub fn linha_de_aba(info: &TabInfo) -> String {
    format!("{}\t{}\t{}", info.id, info.focused, info.title)
}

/// Linha de TSV de um painel (`id`, focado, abas).
#[must_use]
pub fn linha_de_painel(info: &PaneInfo) -> String {
    format!("{}\t{}\t{}", info.id, info.focused, info.abas)
}

fn falha(erro: &Erro) -> Saida {
    eprintln!("arapua: {erro}");
    Saida::Codigo(1)
}

fn uso(erro: &Erro) -> Saida {
    eprintln!("arapua: {erro}\n\n{USO}");
    Saida::Codigo(2)
}

#[cfg(test)]
mod tests {
    use super::{
        Opcoes, Saida, analisar, e_comando, executar, linha_de_aba, linha_de_agente,
        linha_de_painel, montar,
    };
    use crate::deeplink;
    use crate::proto::{Acao, AgentInfo, Consulta, Eixo, Origem, Pedido, TabInfo};
    use crate::servidor::Servidor;
    use crate::{Erro, proto, socket};
    use std::path::PathBuf;
    use std::thread;
    use std::time::{Duration, Instant};

    fn args(itens: &[&str]) -> Vec<String> {
        itens.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn primeiro_argumento_decide_o_modo() {
        assert!(e_comando(&args(&["tab", "new"])));
        assert!(e_comando(&args(&["open"])));
        assert!(e_comando(&args(&["arapua://open"])));
        assert!(e_comando(&args(&["--help"])));
        assert!(
            e_comando(&args(&["--versao"])),
            "flag desconhecida não abre janela"
        );
        assert!(!e_comando(&args(&[])));
    }

    #[test]
    fn flags_e_posicionais_sao_separados() {
        let opcoes = analisar(&args(&[
            "tab",
            "new",
            "-i",
            "make test",
            "-p",
            "3",
            "--timeout",
            "0",
            "--socket",
            "/tmp/s",
        ]))
        .expect("opções");

        assert_eq!(opcoes.pos, vec!["tab".to_owned(), "new".to_owned()]);
        assert_eq!(opcoes.input.as_deref(), Some("make test"));
        assert_eq!(opcoes.pane, Some(3));
        assert_eq!(opcoes.timeout(), 0);
        assert_eq!(opcoes.socket, Some(PathBuf::from("/tmp/s")));
    }

    #[test]
    fn opcao_desconhecida_e_erro() {
        assert!(analisar(&args(&["tab", "--colorido"])).is_err());
        assert!(analisar(&args(&["tab", "-p"])).is_err(), "sem valor");
    }

    #[test]
    fn subcomandos_viram_o_pedido_certo() {
        let pedido = |itens: &[&str]| {
            montar(itens[0], &analisar(&args(itens)).expect("opções")).expect("pedido")
        };

        assert_eq!(
            pedido(&[
                "tab",
                "new",
                "-i",
                "ls",
                "--title",
                "testes",
                "-p",
                "2",
                "--background"
            ]),
            Pedido::Acao {
                acao: Acao::NovaAba {
                    worktree: None,
                    alvo: Some(2),
                    titulo: Some("testes".into()),
                    entrada: Some("ls".into()),
                    fundo: true
                },
                origem: Origem::Cli
            }
        );

        assert_eq!(
            pedido(&[
                "agent",
                "report",
                "--agent",
                "opencode",
                "--event",
                "busy",
                "--cwd",
                "/home/ana/api",
                "--pid",
                "42"
            ]),
            Pedido::Acao {
                acao: Acao::PresencaDeAgente {
                    agente: "opencode".into(),
                    evento: "busy".into(),
                    cwd: Some(std::path::PathBuf::from("/home/ana/api")),
                    pid: Some(42)
                },
                origem: Origem::Cli
            }
        );

        assert_eq!(
            pedido(&["tab", "send", "7", "-i", "make test"]),
            Pedido::Acao {
                acao: Acao::EnviarTexto {
                    aba: Some(7),
                    texto: "make test".into()
                },
                origem: Origem::Cli
            }
        );

        assert_eq!(
            pedido(&["pane", "split", "-p", "1", "-d", "v", "-i", "btop"]),
            Pedido::Acao {
                acao: Acao::DividirPainel {
                    painel: Some(1),
                    eixo: Eixo::Vertical,
                    entrada: Some("btop".into())
                },
                origem: Origem::Cli
            }
        );

        assert_eq!(
            pedido(&["pane", "focus", "-d", "left"]),
            Pedido::Acao {
                acao: Acao::CiclarFoco { proximo: false },
                origem: Origem::Cli
            }
        );

        assert_eq!(
            pedido(&["tab", "list", "--worktree", "/tmp/x"]),
            Pedido::Consulta(Consulta::Tabs {
                worktree: Some(PathBuf::from("/tmp/x"))
            })
        );

        assert_eq!(
            pedido(&["agent", "list", "--worktree", "/tmp/x"]),
            Pedido::Consulta(Consulta::Agents {
                worktree: Some(PathBuf::from("/tmp/x"))
            })
        );
        assert_eq!(
            pedido(&["agent", "list", "--all"]),
            Pedido::Consulta(Consulta::Agents { worktree: None })
        );

        assert_eq!(
            pedido(&["open"]),
            Pedido::Acao {
                acao: Acao::AbrirJanela { worktree: None },
                origem: Origem::Cli
            }
        );
    }

    #[test]
    fn repo_worktree_e_settings_viram_pedido() {
        let pedido = |itens: &[&str]| {
            montar(itens[0], &analisar(&args(itens)).expect("opções")).expect("pedido")
        };

        assert_eq!(pedido(&["repo", "list"]), Pedido::Consulta(Consulta::Repos));
        assert_eq!(
            pedido(&["worktree", "list"]),
            Pedido::Consulta(Consulta::Worktrees)
        );
        assert_eq!(
            pedido(&[
                "worktree",
                "new",
                "/home/ana/api",
                "--branch",
                "feat/x",
                "--prompt",
                "oi"
            ]),
            Pedido::Acao {
                acao: Acao::CriarWorktree {
                    repositorio: PathBuf::from("/home/ana/api"),
                    branch: "feat/x".into(),
                    base: None,
                    prompt: Some("oi".into()),
                },
                origem: Origem::Cli,
            }
        );
        assert_eq!(
            pedido(&["worktree", "delete", "%2Frepo%2Fwt"]),
            Pedido::Acao {
                acao: Acao::ApagarWorktree(PathBuf::from("/repo/wt")),
                origem: Origem::Cli,
            }
        );
        assert_eq!(
            pedido(&["worktree", "select", "/repo/wt"]),
            Pedido::Acao {
                acao: Acao::SelecionarWorktree(PathBuf::from("/repo/wt")),
                origem: Origem::Cli,
            }
        );
        assert_eq!(
            pedido(&["worktree", "new", "%2Frepo", "--branch", "feat/x"]),
            Pedido::Acao {
                acao: Acao::CriarWorktree {
                    repositorio: PathBuf::from("/repo"),
                    branch: "feat/x".into(),
                    base: None,
                    prompt: None,
                },
                origem: Origem::Cli,
            }
        );
        assert_eq!(
            pedido(&["settings", "terminal"]),
            Pedido::Acao {
                acao: Acao::AbrirConfiguracoes {
                    secao: Some("terminal".into())
                },
                origem: Origem::Cli,
            }
        );
        assert_eq!(
            pedido(&["repo", "add", "/home/ana/api"]),
            Pedido::Acao {
                acao: Acao::AbrirRepositorio {
                    caminho: PathBuf::from("/home/ana/api")
                },
                origem: Origem::Cli,
            }
        );
    }

    #[test]
    fn alvo_ausente_e_erro_claro() {
        let erro =
            montar("tab", &analisar(&args(&["tab", "close"])).expect("opções")).expect_err("erro");
        assert!(erro.to_string().contains("informe a aba"), "{erro}");

        let erro = montar(
            "tab",
            &analisar(&args(&["tab", "rename", "1"])).expect("opções"),
        )
        .expect_err("erro");
        assert!(erro.to_string().contains("--title"), "{erro}");

        assert!(
            montar(
                "pane",
                &analisar(&args(&["pane", "focus"])).expect("opções")
            )
            .is_err()
        );
        assert!(
            montar(
                "pane",
                &analisar(&args(&["pane", "split", "-d", "x"])).expect("opções")
            )
            .is_err()
        );
    }

    #[test]
    fn tsv_de_lista() {
        assert_eq!(
            linha_de_aba(&TabInfo {
                id: 3,
                pane: 1,
                focused: true,
                title: "bash".into()
            }),
            "3\ttrue\tbash"
        );
        assert_eq!(
            linha_de_painel(&super::PaneInfo {
                id: 4,
                focused: false,
                abas: 2
            }),
            "4\tfalse\t2"
        );
        assert_eq!(
            linha_de_agente(&AgentInfo {
                worktree: "%2Frepo%2Fwt".into(),
                tab: 5,
                focused: true,
                title: "pi".into(),
                agent: "pi".into(),
                state: "trabalhando".into(),
                activity: "rodando\ntestes".into(),
            }),
            "%2Frepo%2Fwt\t5\ttrue\tpi\tpi\ttrabalhando\trodando testes"
        );
    }

    #[test]
    fn surface_avisa_a_substituicao() {
        assert_eq!(executar(&args(&["surface", "list"])), Saida::Codigo(2));
    }

    #[test]
    fn comando_desconhecido_mostra_o_uso() {
        assert_eq!(executar(&args(&["estrelas"])), Saida::Codigo(2));
    }

    #[test]
    fn ajuda_sai_zero() {
        assert_eq!(executar(&args(&["--help"])), Saida::Codigo(0));
    }

    #[test]
    fn url_vai_como_deeplink() {
        let opcoes = analisar(&args(&["arapua://open"])).expect("opções");
        assert_eq!(opcoes.pos, vec!["arapua://open".to_owned()]);
        assert_eq!(
            deeplink::parse(&opcoes.pos[0]).expect("rota"),
            Acao::AbrirJanela { worktree: None }
        );
    }

    #[test]
    fn socket_explicito_e_o_dono() {
        let dir = tempfile::tempdir().expect("dir");
        let caminho = dir.path().join("pid-1");
        std::os::unix::net::UnixListener::bind(&caminho).expect("socket");

        let opcoes = analisar(&args(&[
            "socket",
            "--socket",
            caminho.to_str().expect("utf8"),
        ]))
        .expect("opções");

        assert_eq!(super::dono(&opcoes), Some(caminho));
    }

    #[test]
    fn cli_fala_com_o_servidor_e_recebe_o_id() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();

        let cliente = thread::spawn(move || {
            super::trocar(
                &caminho,
                &Pedido::Acao {
                    acao: Acao::FocarAba(Some(9)),
                    origem: Origem::Cli,
                },
                Some(Duration::from_secs(5)),
            )
            .expect("resposta")
        });

        let pendente = esperar(&servidor);
        assert!(matches!(pendente.pedido, Pedido::Acao { .. }));
        pendente.responder(crate::Resposta::Ok { id: Some(9) });

        assert_eq!(
            cliente.join().expect("cliente"),
            crate::Resposta::Ok { id: Some(9) }
        );
    }

    #[test]
    fn quem_nao_responde_estoura_o_orcamento() {
        let dir = tempfile::tempdir().expect("dir");
        let caminho = dir.path().join("pid-1");
        let ouvinte = std::os::unix::net::UnixListener::bind(&caminho).expect("socket");

        // Aceita e fica calado: o CLI tem que desistir sozinho.
        let aceitador = thread::spawn(move || {
            // Mantém a conexão aberta e calada: o CLI tem que desistir sozinho.
            let _conexao = ouvinte.accept();
            thread::sleep(Duration::from_secs(2));
        });

        let erro = super::trocar(
            &caminho,
            &Pedido::Consulta(Consulta::Worktrees),
            Some(Duration::from_millis(50)),
        )
        .expect_err("sem resposta");

        assert_eq!(erro, Erro::SemResposta);
        aceitador.join().ok();
    }

    #[test]
    fn servidor_calado_devolve_erro_do_app() {
        let dir = tempfile::tempdir().expect("dir");
        let servidor = Servidor::iniciar_em(dir.path(), std::process::id()).expect("servidor");
        let caminho = servidor.caminho().to_path_buf();

        let cliente = thread::spawn(move || {
            super::trocar(
                &caminho,
                &Pedido::Consulta(Consulta::Worktrees),
                Some(Duration::from_secs(5)),
            )
            .expect("resposta")
        });

        esperar(&servidor).responder(crate::Resposta::Erro("sem worktrees".into()));

        assert_eq!(
            cliente.join().expect("cliente"),
            crate::Resposta::Erro("sem worktrees".into())
        );
    }

    #[test]
    fn pedido_serializado_no_fio_volta_como_acao() {
        let linha = proto::codificar_pedido(&Pedido::Acao {
            acao: Acao::FocarAba(Some(4)),
            origem: Origem::Cli,
        });
        assert_eq!(
            proto::decodificar_pedido(&linha).expect("pedido"),
            Pedido::Acao {
                acao: Acao::FocarAba(Some(4)),
                origem: Origem::Cli
            }
        );
    }

    fn esperar(servidor: &Servidor) -> crate::Pendente {
        let limite = Instant::now() + Duration::from_secs(5);
        while Instant::now() < limite {
            if let Some(pendente) = servidor.receber() {
                return pendente;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("nenhum pedido chegou em 5 s");
    }

    #[test]
    fn opcoes_default_nao_sobrescrevem_flags() {
        let opcoes = Opcoes::default();
        assert_eq!(opcoes.timeout(), super::TIMEOUT_PADRAO);
        assert!(opcoes.pos.is_empty());
        assert_eq!(socket::TETO_LINHA, 64 * 1024);
    }
}

#[cfg(test)]
mod broadcast_cli_tests {
    use super::*;

    fn argv(itens: &[&str]) -> Vec<String> {
        itens.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn agenda_add_list_e_cancel_viram_pedido() {
        let opcoes = analisar(&argv(&[
            "agenda",
            "add",
            "--worktree",
            "/repo/wt",
            "--script",
            "test",
            "--after",
            "2h",
            "--name",
            "testes",
        ]))
        .expect("opções");
        assert_eq!(
            montar("agenda", &opcoes).expect("pedido"),
            Pedido::Acao {
                acao: Acao::Agendar {
                    worktree: PathBuf::from("/repo/wt"),
                    nome: Some("testes".into()),
                    script: Some("test".into()),
                    prompt: None,
                    atraso_segundos: Some(7200),
                    apos_falha: false,
                },
                origem: Origem::Cli,
            }
        );

        let falha = analisar(&argv(&[
            "agenda",
            "add",
            "-w",
            "/repo/wt",
            "--prompt",
            "revise",
            "--on-failure",
        ]))
        .expect("opções");
        assert!(matches!(
            montar("agenda", &falha).expect("pedido"),
            Pedido::Acao {
                acao: Acao::Agendar {
                    apos_falha: true,
                    atraso_segundos: None,
                    ..
                },
                ..
            }
        ));

        let lista = analisar(&argv(&["agenda", "list"])).expect("opções");
        assert_eq!(
            montar("agenda", &lista).expect("pedido"),
            Pedido::Consulta(Consulta::Agenda)
        );
        let cancelar = analisar(&argv(&["agenda", "cancel", "ag-1-0"])).expect("opções");
        assert_eq!(
            montar("agenda", &cancelar).expect("pedido"),
            Pedido::Acao {
                acao: Acao::CancelarAgendamento {
                    id: "ag-1-0".into()
                },
                origem: Origem::Cli,
            }
        );

        assert!(
            analisar(&argv(&[
                "agenda", "add", "-w", "/x", "--prompt", "oi", "--after", "0"
            ]))
            .is_err()
        );
        assert!(
            analisar(&argv(&[
                "agenda", "add", "-w", "/x", "--prompt", "oi", "--after", "2w"
            ]))
            .is_err()
        );
        assert!(
            montar(
                "agenda",
                &analisar(&argv(&["agenda", "add", "-w", "/x", "--prompt", "oi"])).expect("opções")
            )
            .is_err()
        );
    }

    #[test]
    fn broadcast_vira_pedido_com_texto_e_escopo() {
        let opcoes = analisar(&argv(&["broadcast", "-i", "teste tudo", "--all"])).expect("opções");
        assert_eq!(
            montar("broadcast", &opcoes).expect("pedido"),
            Pedido::Acao {
                acao: Acao::Difundir {
                    texto: "teste tudo".into(),
                    todos: true,
                },
                origem: Origem::Cli,
            }
        );
        let sem_texto = analisar(&argv(&["broadcast", "--all"])).expect("opções");
        assert!(montar("broadcast", &sem_texto).is_err());
    }
}
