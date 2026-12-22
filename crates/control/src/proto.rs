//! O que trafega no socket: pedido (ação ou consulta) e resposta.
//!
//! Contrato público do `05` §7.2: `{"deeplink": "arapua://…"}` ou
//! `{"query": "tabs", "params": {"worktree": "…"}}`, uma linha por conexão.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Erro;
use crate::deeplink;

/// De onde veio o pedido (`03` §10.3). Uma conexão no socket é `Cli`; um `argv` com URL é
/// `Deeplink`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// CLI `arapua …`, disparado por quem já está no terminal.
    Cli,
    /// Link `arapua://…` aberto por outro app.
    Deeplink,
}

impl Origem {
    /// Nome no fio.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Deeplink => "deeplink",
        }
    }

    fn do_nome(nome: &str) -> Option<Self> {
        match nome {
            "cli" => Some(Self::Cli),
            "deeplink" => Some(Self::Deeplink),
            _ => None,
        }
    }
}

/// Direção de uma divisão de painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eixo {
    /// Lado a lado.
    Horizontal,
    /// Empilhados.
    Vertical,
}

/// O que o app deve fazer. Sempre um pedido idempotente e com alvo explícito ou "o focado".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Acao {
    /// Traz a janela para frente (e seleciona a worktree, quando dada).
    AbrirJanela {
        /// Worktree a selecionar antes.
        worktree: Option<PathBuf>,
    },
    /// Aba nova no painel de `alvo` (painel ou aba; `None` = foco).
    NovaAba {
        /// Worktree onde a aba nasce (`None` = a ativa).
        worktree: Option<PathBuf>,
        /// Painel ou aba de referência.
        alvo: Option<u64>,
        /// Título inicial.
        titulo: Option<String>,
        /// Texto digitado logo depois de abrir (com Enter).
        entrada: Option<String>,
        /// Cria sem roubar o foco.
        fundo: bool,
    },
    /// Seleciona a aba (`None` = já focada, não faz nada).
    FocarAba(Option<u64>),
    /// Fecha a aba.
    FecharAba(Option<u64>),
    /// Renomeia a aba.
    RenomearAba {
        /// Aba alvo.
        aba: Option<u64>,
        /// Título novo.
        titulo: String,
    },
    /// Envia o mesmo texto (com Enter) a todos os agentes vivos do escopo.
    Difundir {
        /// Texto a digitar.
        texto: String,
        /// `true` = todos os projetos da janela; `false` = worktree ativa.
        todos: bool,
    },
    /// Enfileira um agendamento simples numa worktree (horário ou após falha de script).
    Agendar {
        /// Worktree onde a ação roda (a branch sai dela).
        worktree: PathBuf,
        /// Rótulo opcional na fila.
        nome: Option<String>,
        /// Id do script (`scripts.json`) a rodar.
        script: Option<String>,
        /// Prompt enviado ao agente padrão (exclusivo com `script`).
        prompt: Option<String>,
        /// Atraso em segundos a partir de agora (obrigatório sem `apos_falha`).
        atraso_segundos: Option<u64>,
        /// Dispara quando um script do mesmo projeto falhar.
        apos_falha: bool,
    },
    /// Cancela um agendamento pendente pelo id.
    CancelarAgendamento {
        /// Id devolvido por `agenda list`.
        id: String,
    },
    /// Digita o texto na aba e dá Enter (`03` §10.1: feito para prompt de agente).
    EnviarTexto {
        /// Aba alvo.
        aba: Option<u64>,
        /// Texto a digitar.
        texto: String,
    },
    /// Divide o painel.
    DividirPainel {
        /// Painel de referência.
        painel: Option<u64>,
        /// Direção.
        eixo: Eixo,
        /// Texto digitado na aba nova (com Enter).
        entrada: Option<String>,
    },
    /// Passa o foco para o próximo painel (ou o anterior), na ordem de leitura.
    CiclarFoco {
        /// Próximo, e não anterior.
        proximo: bool,
    },
    /// Dá foco ao painel.
    FocarPainel {
        /// Painel alvo.
        painel: Option<u64>,
    },
    /// Fecha o painel (a aba selecionada dele).
    FecharPainel {
        /// Painel alvo.
        painel: Option<u64>,
    },
    /// Seleciona a worktree pelo caminho.
    SelecionarWorktree(PathBuf),
    /// Arquiva ou desarquiva.
    ArquivarWorktree {
        /// Caminho da worktree.
        caminho: PathBuf,
        /// Estado novo.
        arquivada: bool,
    },
    /// Fixa ou solta do topo da sidebar (idempotente, não alterna por engano).
    DefinirFixo {
        /// Caminho da worktree.
        caminho: PathBuf,
        /// Estado novo.
        fixa: bool,
    },
    /// Apaga a worktree (sensível: passa pela política).
    ApagarWorktree(PathBuf),
    /// Abre a tela de Configurações numa seção.
    AbrirConfiguracoes {
        /// Seção pedida (nome do `03` §10.1).
        secao: Option<String>,
    },
    /// Abre um repositório/pasta na sidebar.
    AbrirRepositorio {
        /// Caminho do repositório ou pasta.
        caminho: PathBuf,
    },
    /// Tira um repositório da sidebar (não apaga do disco).
    RemoverRepositorio {
        /// Caminho do repositório.
        caminho: PathBuf,
    },
    /// Cria uma worktree nova, com prompt opcional para um agente.
    CriarWorktree {
        /// Caminho da raiz do repositório (ou de uma worktree dele).
        repositorio: PathBuf,
        /// Nome da branch nova.
        branch: String,
        /// Ref base; `None` usa `HEAD`.
        base: Option<String>,
        /// Prompt inicial de um agente na primeira aba.
        prompt: Option<String>,
    },
    /// Presença de agente reportada de fora do terminal (agente client/server, como o OpenCode).
    ///
    /// O agente shared-daemon não tem o tty da aba nem o env da sessão: ele fala pelo socket, e o
    /// app atribui o evento à aba cuja worktree contém `cwd` (ou à aba focada, sem `cwd`).
    PresencaDeAgente {
        /// Id do agente (`opencode`, `claude-code`, …).
        agente: String,
        /// Evento no vocabulário do `OSC 3008` (`session_start`, `busy`, `awaiting_input`, …).
        evento: String,
        /// Diretório de trabalho de quem reportou.
        cwd: Option<PathBuf>,
        /// Pid do agente, quando conhecido.
        pid: Option<u32>,
    },
}

/// Consulta de estado, sem efeito colateral.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Consulta {
    /// Repositórios abertos (sidebar).
    Repos,
    /// Repositórios e worktrees abertos.
    Worktrees,
    /// Abas da worktree (ou da ativa).
    Tabs {
        /// Caminho da worktree.
        worktree: Option<PathBuf>,
    },
    /// Painéis da worktree (ou da ativa).
    Panes {
        /// Caminho da worktree.
        worktree: Option<PathBuf>,
    },
    /// Fila de agendamentos pendente.
    Agenda,
    /// Agentes presentes nas abas, com estado de presença e o que está na tela.
    Agents {
        /// Worktree alvo (caminho ou id); `None` lista todas as worktrees abertas.
        worktree: Option<PathBuf>,
    },
}

/// Pedido completo, com a origem (que a política consulta).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    /// Efeito colateral.
    Acao {
        /// O que fazer.
        acao: Acao,
        /// De onde veio.
        origem: Origem,
    },
    /// Leitura.
    Consulta(Consulta),
}

/// Situação da worktree na sidebar (`04` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Raiz do repositório.
    Main,
    /// Fixada.
    Pinned,
    /// Arquivada.
    Archived,
    /// Fluxo normal, sem pin.
    Unpinned,
}

impl Status {
    /// Nome no fio e no CLI.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Pinned => "pinned",
            Self::Archived => "archived",
            Self::Unpinned => "unpinned",
        }
    }

    fn do_nome(nome: &str) -> Option<Self> {
        match nome {
            "main" => Some(Self::Main),
            "pinned" => Some(Self::Pinned),
            "archived" => Some(Self::Archived),
            "unpinned" => Some(Self::Unpinned),
            _ => None,
        }
    }
}

/// Um repositório na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoInfo {
    /// Caminho percent-encoded (id público).
    pub id: String,
    /// Nome exibido.
    pub name: String,
    /// `git` ou `folder`.
    pub kind: String,
    /// Quantas worktrees ele tem.
    pub worktrees: usize,
}

/// Uma worktree na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    /// Caminho percent-encoded (é o id público, `04` §3).
    pub id: String,
    /// Branch, quando existe.
    pub branch: Option<String>,
    /// Situação.
    pub status: Status,
    /// É a worktree selecionada?
    pub focused: bool,
}

/// Uma aba na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInfo {
    /// Id.
    pub id: u64,
    /// Painel dono.
    pub pane: u64,
    /// É a aba selecionada do painel focado?
    pub focused: bool,
    /// Título exibido.
    pub title: String,
}

/// Um agente presente numa aba na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentInfo {
    /// Worktree dona (id público percent-encoded).
    pub worktree: String,
    /// Id da aba.
    pub tab: u64,
    /// É a aba selecionada do painel focado?
    pub focused: bool,
    /// Título exibido da aba.
    pub title: String,
    /// Id do agente (`claude`, `codex`, `pi`, …); vazio no `OSC 7501`.
    pub agent: String,
    /// Estado de presença (`trabalhando`, `aguardando`, `ocioso`, `concluido`, `erro`, `compactando`).
    pub state: String,
    /// Últimas linhas úteis da tela da aba (o que o agente está fazendo).
    pub activity: String,
}

/// Um agendamento na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaInfo {
    /// Id curto do agendamento.
    pub id: String,
    /// Rótulo exibido.
    pub nome: String,
    /// Caminho percent-encoded da worktree (id público).
    pub worktree: String,
    /// Ação (`script:<id>` ou `prompt:<texto>`).
    pub acao: String,
    /// Gatilho (`<unix>` ou `falha`).
    pub quando: String,
}

/// Um painel na resposta de consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneInfo {
    /// Id.
    pub id: u64,
    /// Está com o foco?
    pub focused: bool,
    /// Quantas abas tem.
    pub abas: usize,
}

/// O que o app devolve na mesma conexão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resposta {
    /// Feito (com o id novo, quando a ação cria alguma coisa).
    Ok {
        /// Id criado.
        id: Option<u64>,
    },
    /// Repositórios abertos.
    Repos(Vec<RepoInfo>),
    /// Worktrees abertas.
    Worktrees(Vec<WorktreeInfo>),
    /// Abas.
    Tabs(Vec<TabInfo>),
    /// Painéis.
    Panes(Vec<PaneInfo>),
    /// Agendamentos pendentes.
    Agenda(Vec<AgendaInfo>),
    /// Agentes presentes nas abas.
    Agents(Vec<AgentInfo>),
    /// Não deu: a mensagem vai para o stderr do CLI.
    Erro(String),
}

impl Resposta {
    /// Resposta de sucesso sem id.
    #[must_use]
    pub fn ok() -> Self {
        Self::Ok { id: None }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Requisicao {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deeplink: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    params: Option<Params>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Params {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    worktree: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RepoWire {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    worktrees: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct WorktreeWire {
    id: String,
    #[serde(default)]
    branch: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    focused: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct TabWire {
    id: u64,
    #[serde(default)]
    pane: u64,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    title: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AgendaWire {
    id: String,
    #[serde(default)]
    nome: String,
    #[serde(default)]
    worktree: String,
    #[serde(default)]
    acao: String,
    #[serde(default)]
    quando: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AgentWire {
    worktree: String,
    tab: u64,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    title: String,
    #[serde(default)]
    agent: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    activity: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PaneWire {
    id: u64,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    abas: usize,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct RespostaWire {
    ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repos: Option<Vec<RepoWire>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    worktrees: Option<Vec<WorktreeWire>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tabs: Option<Vec<TabWire>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    panes: Option<Vec<PaneWire>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agenda: Option<Vec<AgendaWire>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agents: Option<Vec<AgentWire>>,
}

/// Serializa o pedido como uma linha JSON (sem o `\n`).
#[must_use]
pub fn codificar_pedido(pedido: &Pedido) -> String {
    let requisicao = match pedido {
        Pedido::Acao { acao, origem } => Requisicao {
            deeplink: Some(deeplink::codificar(acao)),
            query: None,
            params: None,
            origin: Some(origem.nome().to_owned()),
        },
        Pedido::Consulta(consulta) => Requisicao {
            deeplink: None,
            query: Some(
                match consulta {
                    Consulta::Repos => "repos",
                    Consulta::Worktrees => "worktrees",
                    Consulta::Tabs { .. } => "tabs",
                    Consulta::Panes { .. } => "panes",
                    Consulta::Agenda => "agenda",
                    Consulta::Agents { .. } => "agents",
                }
                .to_owned(),
            ),
            params: match consulta {
                Consulta::Repos | Consulta::Worktrees | Consulta::Agenda => None,
                Consulta::Tabs { worktree }
                | Consulta::Panes { worktree }
                | Consulta::Agents { worktree } => worktree.as_ref().map(|caminho| Params {
                    worktree: Some(deeplink::codificar_id(caminho)),
                }),
            },
            origin: None,
        },
    };

    serde_json::to_string(&requisicao).unwrap_or_default()
}

/// Lê o pedido de uma linha; a origem vem do fio (quem escreveu decide), porque o CLI é o mesmo
/// binário do app: uma URL aberta pelo navegador chega marcada como `deeplink`.
pub fn decodificar_pedido(linha: &str) -> Result<Pedido, Erro> {
    let requisicao: Requisicao =
        serde_json::from_str(linha).map_err(|erro| Erro::Json(erro.to_string()))?;

    let origem = requisicao
        .origin
        .as_deref()
        .and_then(Origem::do_nome)
        .unwrap_or(Origem::Cli);

    match (requisicao.deeplink, requisicao.query) {
        (Some(url), _) => Ok(Pedido::Acao {
            acao: deeplink::parse(&url)?,
            origem,
        }),
        (None, Some(consulta)) => {
            let worktree = requisicao
                .params
                .and_then(|params| params.worktree)
                .map(|id| deeplink::decodificar_id(&id))
                .transpose()?;

            match consulta.as_str() {
                "repos" => Ok(Pedido::Consulta(Consulta::Repos)),
                "worktrees" => Ok(Pedido::Consulta(Consulta::Worktrees)),
                "tabs" => Ok(Pedido::Consulta(Consulta::Tabs { worktree })),
                "panes" => Ok(Pedido::Consulta(Consulta::Panes { worktree })),
                "agenda" => Ok(Pedido::Consulta(Consulta::Agenda)),
                "agents" => Ok(Pedido::Consulta(Consulta::Agents { worktree })),
                outro => Err(Erro::Json(format!("consulta desconhecida: `{outro}`"))),
            }
        }
        (None, None) => Err(Erro::Json(
            "pedido precisa de `deeplink` ou `query`".to_owned(),
        )),
    }
}

/// Serializa a resposta como uma linha JSON (sem o `\n`).
#[must_use]
pub fn codificar_resposta(resposta: &Resposta) -> String {
    let wire = match resposta {
        Resposta::Ok { id } => RespostaWire {
            ok: true,
            id: *id,
            ..RespostaWire::default()
        },
        Resposta::Erro(erro) => RespostaWire {
            ok: false,
            error: Some(erro.clone()),
            ..RespostaWire::default()
        },
        Resposta::Repos(lista) => RespostaWire {
            ok: true,
            repos: Some(
                lista
                    .iter()
                    .map(|info| RepoWire {
                        id: info.id.clone(),
                        name: info.name.clone(),
                        kind: info.kind.clone(),
                        worktrees: info.worktrees,
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
        Resposta::Worktrees(lista) => RespostaWire {
            ok: true,
            worktrees: Some(
                lista
                    .iter()
                    .map(|info| WorktreeWire {
                        id: info.id.clone(),
                        branch: info.branch.clone(),
                        status: info.status.nome().to_owned(),
                        focused: info.focused,
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
        Resposta::Tabs(lista) => RespostaWire {
            ok: true,
            tabs: Some(
                lista
                    .iter()
                    .map(|info| TabWire {
                        id: info.id,
                        pane: info.pane,
                        focused: info.focused,
                        title: info.title.clone(),
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
        Resposta::Panes(lista) => RespostaWire {
            ok: true,
            panes: Some(
                lista
                    .iter()
                    .map(|info| PaneWire {
                        id: info.id,
                        focused: info.focused,
                        abas: info.abas,
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
        Resposta::Agenda(lista) => RespostaWire {
            ok: true,
            agenda: Some(
                lista
                    .iter()
                    .map(|info| AgendaWire {
                        id: info.id.clone(),
                        nome: info.nome.clone(),
                        worktree: info.worktree.clone(),
                        acao: info.acao.clone(),
                        quando: info.quando.clone(),
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
        Resposta::Agents(lista) => RespostaWire {
            ok: true,
            agents: Some(
                lista
                    .iter()
                    .map(|info| AgentWire {
                        worktree: info.worktree.clone(),
                        tab: info.tab,
                        focused: info.focused,
                        title: info.title.clone(),
                        agent: info.agent.clone(),
                        state: info.state.clone(),
                        activity: info.activity.clone(),
                    })
                    .collect(),
            ),
            ..RespostaWire::default()
        },
    };

    serde_json::to_string(&wire).unwrap_or_default()
}

/// Lê a resposta de uma linha (o CLI faz isso).
pub fn decodificar_resposta(linha: &str) -> Result<Resposta, Erro> {
    let wire: RespostaWire =
        serde_json::from_str(linha).map_err(|erro| Erro::Json(erro.to_string()))?;

    if let Some(erro) = wire.error {
        return Ok(Resposta::Erro(erro));
    }

    if let Some(lista) = wire.repos {
        return Ok(Resposta::Repos(
            lista
                .into_iter()
                .map(|info| RepoInfo {
                    id: info.id,
                    name: info.name,
                    kind: info.kind,
                    worktrees: info.worktrees,
                })
                .collect(),
        ));
    }

    if let Some(lista) = wire.worktrees {
        return Ok(Resposta::Worktrees(
            lista
                .into_iter()
                .map(|info| WorktreeInfo {
                    id: info.id,
                    branch: info.branch,
                    status: Status::do_nome(&info.status).unwrap_or(Status::Unpinned),
                    focused: info.focused,
                })
                .collect(),
        ));
    }

    if let Some(lista) = wire.tabs {
        return Ok(Resposta::Tabs(
            lista
                .into_iter()
                .map(|info| TabInfo {
                    id: info.id,
                    pane: info.pane,
                    focused: info.focused,
                    title: info.title,
                })
                .collect(),
        ));
    }

    if let Some(lista) = wire.panes {
        return Ok(Resposta::Panes(
            lista
                .into_iter()
                .map(|info| PaneInfo {
                    id: info.id,
                    focused: info.focused,
                    abas: info.abas,
                })
                .collect(),
        ));
    }

    if let Some(lista) = wire.agenda {
        return Ok(Resposta::Agenda(
            lista
                .into_iter()
                .map(|info| AgendaInfo {
                    id: info.id,
                    nome: info.nome,
                    worktree: info.worktree,
                    acao: info.acao,
                    quando: info.quando,
                })
                .collect(),
        ));
    }

    if let Some(lista) = wire.agents {
        return Ok(Resposta::Agents(
            lista
                .into_iter()
                .map(|info| AgentInfo {
                    worktree: info.worktree,
                    tab: info.tab,
                    focused: info.focused,
                    title: info.title,
                    agent: info.agent,
                    state: info.state,
                    activity: info.activity,
                })
                .collect(),
        ));
    }

    if wire.ok {
        Ok(Resposta::Ok { id: wire.id })
    } else {
        Err(Erro::Json("resposta sem `ok`".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Acao, Consulta, Origem, Pedido, Resposta, Status, TabInfo, codificar_pedido,
        codificar_resposta, decodificar_pedido, decodificar_resposta,
    };
    use std::path::PathBuf;

    #[test]
    fn acao_vira_deeplink_no_fio_e_volta_igual() {
        let acoes = [
            Acao::AbrirJanela { worktree: None },
            Acao::NovaAba {
                worktree: Some(PathBuf::from("/home/ana/api")),
                alvo: Some(3),
                titulo: Some("testes".into()),
                entrada: Some("make test".into()),
                fundo: true,
            },
            Acao::EnviarTexto {
                aba: None,
                texto: "ls -la".into(),
            },
            Acao::DividirPainel {
                painel: Some(1),
                eixo: super::Eixo::Vertical,
                entrada: None,
            },
            Acao::ArquivarWorktree {
                caminho: PathBuf::from("/home/ana/api/.worktrees/x"),
                arquivada: true,
            },
            Acao::ApagarWorktree(PathBuf::from("/home/ana/api/.worktrees/x")),
            Acao::Agendar {
                worktree: PathBuf::from("/home/ana/api/.worktrees/x"),
                nome: Some("rotina".into()),
                script: None,
                prompt: Some("rode testes".into()),
                atraso_segundos: Some(3600),
                apos_falha: false,
            },
            Acao::CancelarAgendamento {
                id: "ag-1-0".into(),
            },
        ];

        for acao in acoes {
            let linha = codificar_pedido(&Pedido::Acao {
                acao: acao.clone(),
                origem: Origem::Cli,
            });
            let pedido = decodificar_pedido(&linha).expect("pedido");

            assert_eq!(
                pedido,
                Pedido::Acao {
                    acao,
                    origem: Origem::Cli
                }
            );
        }
    }

    #[test]
    fn origem_vem_no_fio_e_ausente_vale_cli() {
        let sem_origem = decodificar_pedido(r#"{"deeplink":"arapua://open"}"#).expect("pedido");
        assert_eq!(
            sem_origem,
            Pedido::Acao {
                acao: Acao::AbrirJanela { worktree: None },
                origem: Origem::Cli
            }
        );

        let deeplink = decodificar_pedido(
            r#"{"deeplink":"arapua://worktree/%2Ftmp%2Fx/delete","origin":"deeplink"}"#,
        )
        .expect("pedido");
        assert!(matches!(
            deeplink,
            Pedido::Acao {
                origem: Origem::Deeplink,
                ..
            }
        ));
    }

    #[test]
    fn consulta_de_abas_leva_o_caminho_percent_encoded() {
        let linha = codificar_pedido(&Pedido::Consulta(Consulta::Tabs {
            worktree: Some(PathBuf::from("/home/ana/api")),
        }));
        assert!(linha.contains("%2Fhome%2Fana%2Fapi"), "linha: {linha}");

        assert_eq!(
            decodificar_pedido(&linha).expect("pedido"),
            Pedido::Consulta(Consulta::Tabs {
                worktree: Some(PathBuf::from("/home/ana/api"))
            })
        );

        let agenda = codificar_pedido(&Pedido::Consulta(Consulta::Agenda));
        assert_eq!(
            decodificar_pedido(&agenda).expect("pedido"),
            Pedido::Consulta(Consulta::Agenda)
        );

        let agents = codificar_pedido(&Pedido::Consulta(Consulta::Agents {
            worktree: Some(PathBuf::from("/home/ana/api")),
        }));
        assert_eq!(
            decodificar_pedido(&agents).expect("pedido"),
            Pedido::Consulta(Consulta::Agents {
                worktree: Some(PathBuf::from("/home/ana/api")),
            })
        );
        let agents_todas = codificar_pedido(&Pedido::Consulta(Consulta::Agents { worktree: None }));
        assert_eq!(
            decodificar_pedido(&agents_todas).expect("pedido"),
            Pedido::Consulta(Consulta::Agents { worktree: None })
        );
    }

    #[test]
    fn consulta_desconhecida_e_erro_com_o_nome() {
        let erro = decodificar_pedido(r#"{"query":"estrelas"}"#).expect_err("erro");
        assert!(erro.to_string().contains("estrelas"), "{erro}");
    }

    #[test]
    fn pedido_vazio_ou_json_torto_e_erro() {
        assert!(decodificar_pedido("{}").is_err());
        assert!(decodificar_pedido("não é json").is_err());
        assert!(decodificar_pedido(r#"{"deeplink":"https://exemplo"}"#).is_err());
    }

    #[test]
    fn resposta_ida_e_volta_para_cada_pagina() {
        let respostas = [
            Resposta::Ok { id: Some(7) },
            Resposta::Erro("aba 9 não existe".into()),
            Resposta::Tabs(vec![TabInfo {
                id: 3,
                pane: 1,
                focused: true,
                title: "bash".into(),
            }]),
            Resposta::Panes(vec![super::PaneInfo {
                id: 1,
                focused: true,
                abas: 2,
            }]),
            Resposta::Worktrees(vec![super::WorktreeInfo {
                id: "%2Fhome%2Fana".into(),
                branch: Some("main".into()),
                status: Status::Pinned,
                focused: false,
            }]),
            Resposta::Agenda(vec![super::AgendaInfo {
                id: "ag-1-0".into(),
                nome: "testes".into(),
                worktree: "%2Fhome%2Fana".into(),
                acao: "script:test".into(),
                quando: "falha".into(),
            }]),
            Resposta::Agents(vec![super::AgentInfo {
                worktree: "%2Fhome%2Fana".into(),
                tab: 3,
                focused: true,
                title: "pi".into(),
                agent: "pi".into(),
                state: "trabalhando".into(),
                activity: "rodando testes".into(),
            }]),
        ];

        for resposta in respostas {
            let linha = codificar_resposta(&resposta);
            assert_eq!(decodificar_resposta(&linha).expect("resposta"), resposta);
        }
    }
}
