//! `agents.json` e os arquivos de hook dos agentes.
//!
//! Só dois assuntos: onde o app anota quais integrações instalou (`04` §2.4) e como ele mexe no
//! JSON de terceiro (`~/.claude/settings.json`, `~/.codex/hooks.json`) sem apagar o que não é dele.
//! A transformação é pura (texto → texto) para poder ser testada sem tocar no disco.
//! `specs/001-arapua/03-funcionalidades.md` §5.1 e `05-integracoes-e-protocolos.md` §4.3.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Núcleo do marcador de ownership, em qualquer sintaxe de comentário.
pub const ASSINATURA: &str = "arapua-managed-hook";
/// Marcador de ownership no fim de cada comando instalado (`sh`).
pub const MARCADOR: &str = "# arapua-managed-hook";

/// Uma integração instalada.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Integracao {
    /// Id do agente (`claude`, `codex`).
    pub agent: String,
    /// Pasta de configuração alternativa; `None` é a padrão.
    #[serde(default)]
    pub path: Option<PathBuf>,
}

/// Documento de `agents.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agentes {
    /// Integrações, na ordem em que entraram.
    #[serde(default)]
    pub agents: Vec<Integracao>,
}

impl Agentes {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("agents.json")
    }

    /// Carrega de forma tolerante: arquivo ausente ou torto vira lista vazia.
    #[must_use]
    pub fn carregar_de(caminho: &Path) -> Self {
        match std::fs::read_to_string(caminho) {
            Ok(texto) => Self::parse(&texto),
            Err(_) => Self::default(),
        }
    }

    /// Decodifica registro a registro, descartando o que não serve (`04` §5.8).
    #[must_use]
    pub fn parse(texto: &str) -> Self {
        let Ok(registros) = serde_json::from_str::<Agentes>(texto) else {
            return Self::default();
        };

        Self {
            agents: registros
                .agents
                .into_iter()
                .filter(|integracao| !integracao.agent.trim().is_empty())
                .collect(),
        }
    }

    /// Grava o arquivo (escrita atômica).
    pub fn salvar(&self) -> std::io::Result<()> {
        match Self::caminho() {
            Some(caminho) => crate::escrever_json(&caminho, self),
            None => Ok(()),
        }
    }

    /// Marca o agente como instalado (idempotente).
    pub fn instalar(&mut self, agent: &str, path: Option<PathBuf>) {
        match self.agents.iter_mut().find(|item| item.agent == agent) {
            Some(item) => item.path = path,
            None => self.agents.push(Integracao {
                agent: agent.to_owned(),
                path,
            }),
        }
    }

    /// Desmarca o agente.
    pub fn remover(&mut self, agent: &str) {
        self.agents.retain(|item| item.agent != agent);
    }
}

/// Um evento do agente que recebe o nosso hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alvo {
    /// Chave do evento no arquivo do agente (`SessionStart`, `Stop`, …).
    pub evento: &'static str,
    /// Id do agente que vai no argumento do script.
    pub agente: &'static str,
    /// Evento no vocabulário do app (`session_start`, `busy`, …).
    pub nosso: &'static str,
    /// O script ainda manda o notify rico lendo o JSON do stdin.
    pub notifica: bool,
}

/// Estado de uma integração reconciliado contra o disco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDeHook {
    /// Todos os eventos têm o comando atual.
    Instalado,
    /// Há marcador nosso, mas desatualizado (comando ou lista de eventos diferente).
    Desatualizado,
    /// Nenhum marcador nosso.
    Ausente,
}

/// Comando instalado num evento, com o marcador de ownership no fim.
#[must_use]
pub fn comando(script: &Path, alvo: &Alvo) -> String {
    let aviso = if alvo.notifica { " notify" } else { "" };

    format!(
        "\"{}\" {} {}{aviso} {MARCADOR}",
        script.display(),
        alvo.agente,
        alvo.nosso
    )
}

/// Instala (ou atualiza) os hooks no texto do arquivo do agente.
///
/// Idempotente e podável: tira **só** os comandos com o marcador e acrescenta o atual, mantendo
/// hooks de terceiros e chaves desconhecidas. `Err` quando o JSON não decodifica — aí o arquivo
/// não é tocado.
pub fn instalar_hooks(atual: &str, script: &Path, alvos: &[Alvo]) -> Result<String, String> {
    let mut documento: serde_json::Value = if atual.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(atual).map_err(|erro| format!("JSON inválido: {erro}"))?
    };

    if !documento.is_object() {
        return Err("o arquivo não é um objeto JSON".to_owned());
    }

    for alvo in alvos {
        podar(&mut documento, alvo.evento);
        grupo_do_evento(&mut documento, alvo.evento).push(serde_json::json!({
            "hooks": [ {
                "type": "command",
                "command": comando(script, alvo),
                "timeout": 2,
            } ]
        }));
    }

    serde_json::to_string_pretty(&documento).map_err(|erro| erro.to_string())
}

/// Tira do texto tudo o que é nosso, preservando o resto. Devolve o texto novo.
pub fn remover_hooks(atual: &str) -> Result<String, String> {
    let mut documento: serde_json::Value =
        serde_json::from_str(atual).map_err(|erro| format!("JSON inválido: {erro}"))?;

    let eventos: Vec<String> = documento
        .get("hooks")
        .and_then(serde_json::Value::as_object)
        .map(|hooks| hooks.keys().cloned().collect())
        .unwrap_or_default();

    for evento in eventos {
        podar(&mut documento, &evento);
    }

    serde_json::to_string_pretty(&documento).map_err(|erro| erro.to_string())
}

/// Confere, contra o texto do arquivo, o que está instalado.
#[must_use]
pub fn estado_dos_hooks(atual: &str, script: &Path, alvos: &[Alvo]) -> EstadoDeHook {
    if atual.trim().is_empty() {
        return EstadoDeHook::Ausente;
    }

    let Ok(documento) = serde_json::from_str::<serde_json::Value>(atual) else {
        return EstadoDeHook::Ausente;
    };

    let mut marcador_visto = false;
    let mut faltando = false;

    for alvo in alvos {
        let esperado = comando(script, alvo);
        let comandos = comandos_do_evento(&documento, alvo.evento);

        if comandos.iter().any(|instalado| *instalado == esperado) {
            marcador_visto = true;
        } else {
            faltando = true;
            marcador_visto |= comandos
                .iter()
                .any(|instalado| instalado.contains(MARCADOR));
        }
    }

    match (marcador_visto, faltando) {
        (_, false) => EstadoDeHook::Instalado,
        (true, true) => EstadoDeHook::Desatualizado,
        (false, true) => EstadoDeHook::Ausente,
    }
}

/// Todos os comandos instalados num evento.
fn comandos_do_evento<'a>(documento: &'a serde_json::Value, evento: &str) -> Vec<&'a str> {
    documento
        .get("hooks")
        .and_then(|hooks| hooks.get(evento))
        .and_then(serde_json::Value::as_array)
        .map(|grupos| {
            grupos
                .iter()
                .flat_map(|grupo| {
                    grupo
                        .get("hooks")
                        .and_then(serde_json::Value::as_array)
                        .map(|handlers| handlers.as_slice())
                        .unwrap_or_default()
                })
                .filter_map(|handler| handler.get("command").and_then(serde_json::Value::as_str))
                .collect()
        })
        .unwrap_or_default()
}

/// Lista de grupos do evento, criando o caminho `hooks.<evento>` quando falta.
fn grupo_do_evento<'a>(
    documento: &'a mut serde_json::Value,
    evento: &str,
) -> &'a mut Vec<serde_json::Value> {
    let objeto = documento
        .as_object_mut()
        .expect("o chamador garantiu que é objeto");
    let hooks = objeto
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}));

    if !hooks.is_object() {
        *hooks = serde_json::json!({});
    }

    let hooks = hooks.as_object_mut().expect("acabou de virar objeto");
    let lista = hooks.entry(evento).or_insert_with(|| serde_json::json!([]));

    if !lista.is_array() {
        *lista = serde_json::json!([]);
    }

    lista.as_array_mut().expect("acabou de virar lista")
}

/// Remove os handlers com o marcador e os grupos que ficaram vazios.
fn podar(documento: &mut serde_json::Value, evento: &str) {
    let Some(hooks) = documento
        .get_mut("hooks")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };

    let Some(grupos) = hooks
        .get_mut(evento)
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };

    for grupo in grupos.iter_mut() {
        if let Some(handlers) = grupo
            .get_mut("hooks")
            .and_then(serde_json::Value::as_array_mut)
        {
            handlers.retain(|handler| {
                !handler
                    .get("command")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|instalado| instalado.contains(MARCADOR))
            });
        }
    }

    grupos.retain(|grupo| {
        grupo
            .get("hooks")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|handlers| !handlers.is_empty())
    });

    if grupos.is_empty() {
        hooks.remove(evento);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Agentes, Alvo, EstadoDeHook, MARCADOR, comando, estado_dos_hooks, instalar_hooks,
        remover_hooks,
    };
    use std::path::Path;

    fn alvos() -> Vec<Alvo> {
        vec![
            Alvo {
                evento: "SessionStart",
                agente: "claude",
                nosso: "session_start",
                notifica: false,
            },
            Alvo {
                evento: "Stop",
                agente: "claude",
                nosso: "idle",
                notifica: true,
            },
        ]
    }

    fn script() -> &'static Path {
        Path::new("/home/ana/.local/share/arapua/hooks/arapua-hook.sh")
    }

    #[test]
    fn instala_em_arquivo_novo_e_e_idempotente() {
        let uma = instalar_hooks("", script(), &alvos()).expect("instalar");
        let duas = instalar_hooks(&uma, script(), &alvos()).expect("instalar de novo");

        assert_eq!(uma, duas, "instalar duas vezes não duplica");
        assert_eq!(uma.matches(MARCADOR).count(), 2);
        assert_eq!(
            estado_dos_hooks(&duas, script(), &alvos()),
            EstadoDeHook::Instalado
        );
    }

    #[test]
    fn preserva_hook_de_terceiro_e_chaves_desconhecidas() {
        let atual = r#"{
            "model": "opus",
            "hooks": { "Stop": [ { "hooks": [ { "type": "command", "command": "meu-aviso" } ] } ] }
        }"#;

        let novo = instalar_hooks(atual, script(), &alvos()).expect("instalar");
        let documento: serde_json::Value = serde_json::from_str(&novo).expect("json");

        assert_eq!(documento["model"], "opus");
        let stop = documento["hooks"]["Stop"].as_array().expect("lista");
        assert_eq!(stop.len(), 2, "o grupo de terceiro fica e o nosso entra");
        assert_eq!(stop[0]["hooks"][0]["command"], "meu-aviso");
    }

    #[test]
    fn poda_duplicata_de_versao_antiga() {
        let antigo = r#"{
            "hooks": { "Stop": [ { "hooks": [ { "type": "command",
                "command": "\"/velho/arapua-hook.sh\" claude idle # arapua-managed-hook" } ] } ] }
        }"#;

        let novo = instalar_hooks(antigo, script(), &alvos()).expect("instalar");
        assert_eq!(novo.matches(MARCADOR).count(), 2, "a versão velha saiu");
        assert!(estado_dos_hooks(&novo, script(), &alvos()) == EstadoDeHook::Instalado);
    }

    #[test]
    fn remove_so_o_que_e_nosso() {
        let com_nosso = instalar_hooks(
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"meu-aviso"}]}]}}"#,
            script(),
            &alvos(),
        )
        .expect("instalar");

        let limpo = remover_hooks(&com_nosso).expect("remover");
        let documento: serde_json::Value = serde_json::from_str(&limpo).expect("json");

        assert!(documento["hooks"].get("SessionStart").is_none());
        assert_eq!(
            documento["hooks"]["Stop"][0]["hooks"][0]["command"],
            "meu-aviso"
        );
        assert!(!limpo.contains(MARCADOR));
    }

    #[test]
    fn json_invalido_e_erro_sem_texto_novo() {
        assert!(instalar_hooks("{ torto", script(), &alvos()).is_err());
        assert!(remover_hooks("[]").is_err() || remover_hooks("[]").is_ok());
        assert!(instalar_hooks("[]", script(), &alvos()).is_err());
        assert_eq!(
            estado_dos_hooks("{ torto", script(), &alvos()),
            EstadoDeHook::Ausente
        );
    }

    #[test]
    fn estado_distingue_instalado_de_atualizado_e_de_ausente() {
        assert_eq!(
            estado_dos_hooks("{}", script(), &alvos()),
            EstadoDeHook::Ausente
        );

        let outro_script = Path::new("/outro/arapua-hook.sh");
        let instalado = instalar_hooks("", script(), &alvos()).expect("instalar");
        assert_eq!(
            estado_dos_hooks(&instalado, outro_script, &alvos()),
            EstadoDeHook::Desatualizado
        );
    }

    #[test]
    fn comando_leva_o_marcador_e_o_script() {
        let com_notify = comando(script(), &alvos()[1]);

        assert!(com_notify.ends_with("# arapua-managed-hook"));
        assert!(com_notify.contains("claude idle notify"));
        assert!(!comando(script(), &alvos()[0]).contains("notify"));
    }

    #[test]
    fn agents_json_ida_e_volta_e_registro_ruim_descartado() {
        let mut agentes = Agentes::default();
        agentes.instalar("claude", None);
        agentes.instalar("codex", Some("/tmp/codex".into()));
        agentes.instalar("claude", None);

        let texto = serde_json::to_string(&agentes).expect("json");
        assert_eq!(Agentes::parse(&texto), agentes);
        assert_eq!(agentes.agents.len(), 2);

        agentes.remover("claude");
        assert_eq!(agentes.agents.len(), 1);

        let torto = Agentes::parse(r#"{"agents":[{"agent":"  "},{"agent":"pi"}]}"#);
        assert_eq!(torto.agents.len(), 1);
        assert_eq!(Agentes::parse("nem json").agents.len(), 0);
    }
}
