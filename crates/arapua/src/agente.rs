//! Instalador dos quatro agentes: `arapua agents`.
//!
//! Dois mecanismos, um contrato só (`specs/001-arapua/03-funcionalidades.md` §5.1 e `05` §4.3):
//!
//! - **JSON com hooks por evento** (Claude, Codex): o app acrescenta o comando em cada evento e
//!   reconhece o que é seu pelo marcador `# arapua-managed-hook` (`persistence::agentes`).
//! - **Módulo JS/TS nosso** (OpenCode, Pi): o arquivo inteiro é do app, então instalar é escrever e
//!   remover é apagar.
//!
//! Não fala com o socket e não abre janela: é arquivo local, como `arapua socket`.

use std::path::{Path, PathBuf};

use persistence::agentes::{ASSINATURA, Alvo, EstadoDeHook};

/// Script emissor do `OSC 3008` para os agentes que chamam um comando (`05` §4.2.1).
///
/// Roda sem terminal controlador e com stdout capturado: resolve o tty do processo pai e escreve
/// **lá**, nunca em stdout. Sem `jq`/`python`; `LC_ALL=C` para os limites serem em bytes.
pub const SCRIPT: &str = r#"#!/bin/sh
# arapua-managed-hook — emissor de OSC 3008 para os agentes (`arapua agents remove` apaga).
# uso: arapua-hook.sh <agente> <evento> [notify]
[ -n "$ARAPUA_SURFACE_ID" ] || exit 0

agente="$1"
evento="$2"
[ -n "$agente" ] || exit 0

# O hook não tem tty próprio: o tty é o do processo pai (o agente).
pai="$PPID"
case "$pai" in ''|0|1) pai="" ;; esac

tty=""
if [ -n "$pai" ]; then
    # `ps` imprime `??` sem tty; sem `set -f` o `??` vira glob.
    set -f
    tty=$(ps -o tty= -p "$pai" 2>/dev/null | tr -d ' ')
    set +f
    case "$tty" in ''|'?'*) tty="" ;; esac
fi

if [ -n "$tty" ]; then
    destino="/dev/$tty"
else
    destino="/dev/tty"
fi

pid=""
if [ -n "$ARAPUA_SOCKET_PATH" ] && [ -n "$pai" ]; then
    pid=";pid=$pai"
fi

printf '\033]3008;start=%s;event=%s%s\033\\' "$agente" "$evento" "$pid" >"$destino" 2>/dev/null

[ "$3" = "notify" ] || exit 0

# Notificação rica: lê o JSON do hook do stdin **uma vez** e extrai título/corpo.
json=$(cat)
[ -n "$json" ] || exit 0

campo() {
    printf '%s' "$json" | LC_ALL=C awk -v chave="$1" 'BEGIN { RS = "\001" }
        {
            i = index($0, "\"" chave "\"")
            if (i == 0) exit
            resto = substr($0, i + length(chave) + 2)
            j = index(resto, "\"")
            if (j == 0) exit
            resto = substr(resto, j + 1)
            k = index(resto, "\"")
            if (k == 0) exit
            printf "%s", substr(resto, 1, k - 1)
        }'
}

titulo=$(campo "message")
[ -n "$titulo" ] || titulo=$(campo "last_assistant_message")
[ -n "$titulo" ] || titulo=$(campo "assistant_response")
[ -n "$titulo" ] || titulo="$agente"
corpo="$titulo"

titulo=$(printf '%s' "$titulo" | LC_ALL=C cut -c1-160)
corpo=$(printf '%s' "$corpo" | LC_ALL=C cut -c1-1000)

titulo64=$(printf '%s' "$titulo" | base64 | tr -d '\n')
corpo64=$(printf '%s' "$corpo" | base64 | tr -d '\n')

printf '\033]3008;start=%s;kind=notify;title=%s;body=%s\033\\' \
    "$agente" "$titulo64" "$corpo64" >"$destino" 2>/dev/null
exit 0
"#;

/// Plugin do OpenCode (`~/.config/opencode/plugins`), carregado no boot do agente.
const PLUGIN_OPENCODE: &str = r#"// arapua-managed-hook — presença de agente para o arapua (`arapua agents remove` apaga).
// OpenCode carrega tudo que está em `~/.config/opencode/plugins/` (V1: `plugin/`).
const AGENTE = "opencode";

function emitir(evento, pid, titulo, corpo) {
  if (!process.env.ARAPUA_SURFACE_ID) return;

  const esc = "\u001b]3008;start=" + AGENTE + ";event=" + evento +
    (process.env.ARAPUA_SOCKET_PATH && pid ? ";pid=" + pid : "") + "\u001b\\";
  process.stdout.write(esc);

  if (!titulo) return;
  const b64 = (texto) => Buffer.from(texto, "utf8").toString("base64");
  const rich = "\u001b]3008;start=" + AGENTE + ";kind=notify;title=" +
    b64(String(titulo).slice(0, 160)) + ";body=" + b64(String(corpo || titulo).slice(0, 1000)) +
    "\u001b\\";
  process.stdout.write(rich);
}

export const ArapuaPresence = async () => ({
  event: async ({ event }) => {
    switch (event.type) {
      case "session.created":
        emitir("session_start", process.pid);
        break;
      case "session.idle":
        emitir("idle", process.pid, event.properties?.title, event.properties?.summary);
        break;
      case "session.error":
        emitir("error", process.pid, "erro no opencode");
        break;
      case "session.deleted":
        emitir("session_end", process.pid);
        break;
    }
  },
});
"#;

/// Extensão do Pi (`~/.pi/agent/extensions`), carregada no boot do agente.
///
/// `agent_settled` é o sinal de "parou de verdade" (o `agent_end` pode ser seguido de retry,
/// compactação ou mensagem na fila); `ui_prompt_start` é o momento em que o Pi espera o usuário.
const EXTENSAO_PI: &str = r#"// arapua-managed-hook — presença de agente para o arapua (`arapua agents remove` apaga).
const AGENTE = "pi";

function escapar(texto) {
  return String(texto).slice(0, 160).replace(/[\u0000-\u001f\u007f]/g, " ").trim();
}

function emitir(evento, titulo, corpo) {
  if (!process.env.ARAPUA_SURFACE_ID) return;

  const pid = process.env.ARAPUA_SOCKET_PATH ? ";pid=" + process.pid : "";
  process.stdout.write(
    "\u001b]3008;start=" + AGENTE + ";event=" + evento + pid + "\u001b\\",
  );

  if (!titulo) return;
  const b64 = (texto) => Buffer.from(String(texto), "utf8").toString("base64");
  process.stdout.write(
    "\u001b]3008;start=" + AGENTE + ";kind=notify;title=" + b64(escapar(titulo)) +
      ";body=" + b64(escapar(corpo || titulo)) + "\u001b\\",
  );
}

function ultimoTexto(mensagens) {
  if (!Array.isArray(mensagens)) return "";
  for (let i = mensagens.length - 1; i >= 0; i -= 1) {
    const mensagem = mensagens[i];
    if (!mensagem || mensagem.role !== "assistant") continue;
    const conteudo = mensagem.content;
    if (typeof conteudo === "string") return conteudo;
    if (Array.isArray(conteudo)) {
      return conteudo
        .filter((parte) => parte && parte.type === "text" && typeof parte.text === "string")
        .map((parte) => parte.text)
        .join(" ");
    }
  }
  return "";
}

export default function arapuaPresence(pi) {
  let ultima = "";

  pi.on("session_start", () => emitir("session_start"));
  pi.on("agent_start", () => emitir("busy"));
  pi.on("agent_end", (event) => {
    ultima = ultimoTexto(event && event.messages);
  });
  pi.on("ui_prompt_start", (event) =>
    emitir("awaiting_input", event && event.title, event && event.kind),
  );
  pi.on("agent_settled", (event) => {
    const abortado = event && event.aborted;
    emitir("idle", abortado ? "" : ultima);
  });
  pi.on("session_shutdown", () => emitir("session_end"));
}
"#;

/// Nome público do agente na CLI e no `agents.json`.
pub const AGENTES: [&str; 4] = ["claude", "codex", "opencode", "pi"];

/// Como cada agente recebe a integração.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mecanismo {
    /// JSON com hooks por evento.
    Hooks,
    /// Módulo nosso (arquivo inteiro).
    Modulo(&'static str),
}

/// Eventos instalados no Claude (`~/.claude/settings.json`).
const ALVOS_CLAUDE: [Alvo; 5] = [
    Alvo {
        evento: "SessionStart",
        agente: "claude",
        nosso: "session_start",
        notifica: false,
    },
    Alvo {
        evento: "UserPromptSubmit",
        agente: "claude",
        nosso: "busy",
        notifica: false,
    },
    Alvo {
        evento: "Notification",
        agente: "claude",
        nosso: "awaiting_input",
        notifica: true,
    },
    Alvo {
        evento: "Stop",
        agente: "claude",
        nosso: "idle",
        notifica: true,
    },
    Alvo {
        evento: "SessionEnd",
        agente: "claude",
        nosso: "session_end",
        notifica: false,
    },
];

/// Eventos instalados no Codex (`~/.codex/hooks.json`).
const ALVOS_CODEX: [Alvo; 4] = [
    Alvo {
        evento: "SessionStart",
        agente: "codex",
        nosso: "session_start",
        notifica: false,
    },
    Alvo {
        evento: "UserPromptSubmit",
        agente: "codex",
        nosso: "busy",
        notifica: false,
    },
    Alvo {
        evento: "Stop",
        agente: "codex",
        nosso: "idle",
        notifica: true,
    },
    Alvo {
        evento: "SessionEnd",
        agente: "codex",
        nosso: "session_end",
        notifica: false,
    },
];

/// Uma integração: nome, mecanismo e onde ela mora.
#[derive(Debug, Clone)]
struct Integracao {
    nome: &'static str,
    mecanismo: Mecanismo,
    arquivo: PathBuf,
    alvos: &'static [Alvo],
}

/// Caminho do script emissor (`$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh`).
fn script() -> Option<PathBuf> {
    persistence::dados("hooks/arapua-hook.sh")
}

/// Diretório do OpenCode: `plugin/` (V1) quando é o que existe, senão `plugins/` (V2).
fn opencode_plugins(config: &Path) -> PathBuf {
    let base = config.join("opencode");
    if base.join("plugin").is_dir() && !base.join("plugins").is_dir() {
        base.join("plugin")
    } else {
        base.join("plugins")
    }
}

/// As quatro integrações, com os caminhos resolvidos.
fn integracoes(home: &Path) -> Vec<Integracao> {
    let config = persistence::Bases::do_ambiente()
        .map(|bases| bases.config)
        .unwrap_or_else(|| home.join(".config"));

    vec![
        Integracao {
            nome: "claude",
            mecanismo: Mecanismo::Hooks,
            arquivo: home.join(".claude").join("settings.json"),
            alvos: &ALVOS_CLAUDE,
        },
        Integracao {
            nome: "codex",
            mecanismo: Mecanismo::Hooks,
            arquivo: home.join(".codex").join("hooks.json"),
            alvos: &ALVOS_CODEX,
        },
        Integracao {
            nome: "opencode",
            mecanismo: Mecanismo::Modulo(PLUGIN_OPENCODE),
            arquivo: opencode_plugins(&config).join("arapua.ts"),
            alvos: &[],
        },
        Integracao {
            nome: "pi",
            mecanismo: Mecanismo::Modulo(EXTENSAO_PI),
            arquivo: home
                .join(".pi")
                .join("agent")
                .join("extensions")
                .join("arapua.ts"),
            alvos: &[],
        },
    ]
}

/// Estado da integração, lido do disco.
fn estado(integracao: &Integracao, script: &Path) -> EstadoDeHook {
    let Ok(texto) = std::fs::read_to_string(&integracao.arquivo) else {
        return EstadoDeHook::Ausente;
    };

    match integracao.mecanismo {
        Mecanismo::Hooks => {
            persistence::agentes::estado_dos_hooks(&texto, script, integracao.alvos)
        }
        Mecanismo::Modulo(conteudo) => {
            if texto.trim() == conteudo.trim() {
                EstadoDeHook::Instalado
            } else if texto.contains(ASSINATURA) {
                EstadoDeHook::Desatualizado
            } else {
                EstadoDeHook::Ausente
            }
        }
    }
}

/// Escreve o script emissor (sempre idempotente) e deixa ele executável.
fn instalar_script(script: &Path) -> Result<(), String> {
    persistence::escrever(script, SCRIPT)
        .map_err(|erro| format!("{}: {erro}", script.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let permissoes = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(script, permissoes)
            .map_err(|erro| format!("{}: {erro}", script.display()))?;
    }

    Ok(())
}

/// Instala uma integração.
fn instalar(integracao: &Integracao, script: &Path) -> Result<(), String> {
    let atual = std::fs::read_to_string(&integracao.arquivo).unwrap_or_default();

    let novo = match integracao.mecanismo {
        Mecanismo::Hooks => persistence::agentes::instalar_hooks(&atual, script, integracao.alvos)?,
        Mecanismo::Modulo(conteudo) => (*conteudo).to_owned(),
    };

    persistence::escrever(&integracao.arquivo, &novo)
        .map_err(|erro| format!("{}: {erro}", integracao.arquivo.display()))
}

/// Remove só o que é nosso. Módulo: apaga o arquivo (o diretório fica).
fn remover(integracao: &Integracao) -> Result<(), String> {
    match integracao.mecanismo {
        Mecanismo::Modulo(_) => match std::fs::remove_file(&integracao.arquivo) {
            Ok(()) => Ok(()),
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(erro) => Err(format!("{}: {erro}", integracao.arquivo.display())),
        },
        Mecanismo::Hooks => {
            let Ok(atual) = std::fs::read_to_string(&integracao.arquivo) else {
                return Ok(());
            };
            let limpo = persistence::agentes::remover_hooks(&atual)?;
            persistence::escrever(&integracao.arquivo, &limpo)
                .map_err(|erro| format!("{}: {erro}", integracao.arquivo.display()))
        }
    }
}

/// Nome do estado na saída da CLI.
fn nome_do_estado(estado: EstadoDeHook) -> &'static str {
    match estado {
        EstadoDeHook::Instalado => "instalado",
        EstadoDeHook::Desatualizado => "desatualizado",
        EstadoDeHook::Ausente => "ausente",
    }
}

/// `arapua agents list|install|remove [agente|todos]`.
pub fn cli(args: &[String]) -> i32 {
    let subcomando = args.first().map(String::as_str).unwrap_or("list");

    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        eprintln!("arapua: sem HOME não dá para achar a configuração dos agentes");
        return 1;
    };

    let Some(script) = script() else {
        eprintln!("arapua: sem XDG_DATA_HOME/HOME não dá para gravar o script do hook");
        return 1;
    };

    let integracoes = integracoes(&home);
    let escolhidas: Vec<&Integracao> = match args.get(1).map(String::as_str) {
        None | Some("todos") => integracoes.iter().collect(),
        Some(nome) => match integracoes
            .iter()
            .find(|integracao| integracao.nome == nome)
        {
            Some(integracao) => vec![integracao],
            None => {
                eprintln!(
                    "arapua: agente desconhecido: {nome} (use um de {})",
                    AGENTES.join(", ")
                );
                return 2;
            }
        },
    };

    let mut registro = persistence::Agentes::caminho()
        .map(|caminho| persistence::Agentes::carregar_de(&caminho))
        .unwrap_or_default();

    let resultado = match subcomando {
        "list" => {
            for integracao in &escolhidas {
                println!(
                    "{}\t{}\t{}",
                    integracao.nome,
                    nome_do_estado(estado(integracao, &script)),
                    integracao.arquivo.display()
                );
            }
            Ok(())
        }
        "install" => instalar_script(&script).and_then(|()| {
            for integracao in &escolhidas {
                instalar(integracao, &script)?;
                registro.instalar(integracao.nome, None);
                println!("{}\tinstalado", integracao.nome);
            }
            Ok(())
        }),
        "remove" => {
            let mut resultado = Ok(());
            for integracao in &escolhidas {
                if let Err(erro) = remover(integracao) {
                    resultado = Err(erro);
                    break;
                }
                registro.remover(integracao.nome);
                println!("{}\tremovido", integracao.nome);
            }
            resultado
        }
        "help" | "--help" | "-h" => {
            println!(
                "uso: arapua agents [list|install|remove] [{}|todos]",
                AGENTES.join("|")
            );
            Ok(())
        }
        outro => {
            eprintln!("arapua: subcomando de agents desconhecido: {outro}");
            return 2;
        }
    };

    if let Err(erro) = resultado {
        eprintln!("arapua: {erro}");
        return 1;
    }

    if subcomando == "install" || subcomando == "remove" {
        if let Err(erro) = registro.salvar() {
            eprintln!("arapua: agents.json não pôde ser gravado: {erro}");
            return 1;
        }
        crate::log_info!("integrações de agente: {}", subcomando);
    }

    0
}

#[cfg(test)]
mod tests {
    use super::{AGENTES, EXTENSAO_PI, PLUGIN_OPENCODE, SCRIPT, integracoes, opencode_plugins};
    use persistence::agentes::ASSINATURA;
    use std::path::Path;

    #[test]
    fn os_quatro_agentes_tem_destino() {
        let home = Path::new("/home/ana");
        let lista = integracoes(home);

        let nomes: Vec<&str> = lista.iter().map(|integracao| integracao.nome).collect();
        assert_eq!(nomes, AGENTES.to_vec());
        assert!(
            lista[0].arquivo.ends_with(".claude/settings.json"),
            "{:?}",
            lista[0].arquivo
        );
        assert!(lista[1].arquivo.ends_with(".codex/hooks.json"));
        assert!(lista[3].arquivo.ends_with(".pi/agent/extensions/arapua.ts"));
    }

    #[test]
    fn script_e_modulos_levam_o_marcador_e_o_gate() {
        for texto in [SCRIPT, PLUGIN_OPENCODE, EXTENSAO_PI] {
            assert!(
                texto.contains(ASSINATURA),
                "texto sem marcador: {texto:.40}"
            );
            assert!(texto.contains("ARAPUA_SURFACE_ID"));
        }

        assert!(SCRIPT.contains("ps -o tty= -p"));
        assert!(PLUGIN_OPENCODE.contains("3008"));
        assert!(EXTENSAO_PI.contains("agent_start"));
    }

    #[test]
    fn opencode_usa_o_diretorio_que_existe() {
        let temp = tempfile::tempdir().expect("dir");
        let v1 = temp.path().join("opencode").join("plugin");
        std::fs::create_dir_all(&v1).expect("dir");

        assert_eq!(opencode_plugins(temp.path()), v1);

        std::fs::create_dir_all(temp.path().join("opencode").join("plugins")).expect("dir");
        assert!(
            opencode_plugins(temp.path()).ends_with("opencode/plugins"),
            "com os dois, o V2 ganha"
        );
    }
}
