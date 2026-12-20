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
# Grava um rastro privado em $XDG_STATE_HOME/arapua/hook.log (o que rodou, para onde escreveu).

# Rastro sempre ligado (uma linha por evento): é como se descobre se o hook rodou.
# Fica num diretório do usuário (nunca em /tmp compartilhado), com permissão 0700/0600 e teto
# de 1 MiB para não crescer sem fim.
RASTRO_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/arapua"
RASTRO="$RASTRO_DIR/hook.log"
rastro() {
    (umask 077; mkdir -p "$RASTRO_DIR" 2>/dev/null) || return 0
    chmod 700 "$RASTRO_DIR" 2>/dev/null
    if [ -f "$RASTRO" ] && [ "$(wc -c < "$RASTRO" 2>/dev/null)" -gt 1048576 ]; then
        : > "$RASTRO"
    fi
    (umask 077; printf '%s %s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${agente:-?}" "$*" \
        >> "$RASTRO" 2>/dev/null)
    chmod 600 "$RASTRO" 2>/dev/null
    return 0
}

# Caminho do binário do app (gravado na instalação): é o plano B quando não há tty.
CLI="ARAPUA_BIN"

agente="$1"
evento="$2"
rastro "inicio evento=$evento notify=$3"

if [ -z "$ARAPUA_SURFACE_ID" ]; then
    rastro "sem ARAPUA_SURFACE_ID (fora de uma aba do arapua)"
    exit 0
fi

[ -n "$agente" ] || exit 0

# O hook não tem tty próprio: o tty é o de um ancestral (o agente). Alguns agentes rodam o hook
# a partir de um daemon (sem terminal nenhum): aí a presença vai pelo socket, e o app atribui pela
# worktree que contém o diretório.
pai="$PPID"
tty=""
nivel=0
while [ "$nivel" -lt 5 ] && [ -n "$pai" ] && [ "$pai" != "0" ] && [ "$pai" != "1" ]; do
    # `ps` imprime `??` sem tty; sem `set -f` o `??` vira glob.
    set -f
    tty=$(ps -o tty= -p "$pai" 2>/dev/null | tr -d ' ')
    set +f
    case "$tty" in ''|'?'*|'?') tty="" ;; esac
    [ -n "$tty" ] && break
    pai=$(ps -o ppid= -p "$pai" 2>/dev/null | tr -d ' ')
    case "$pai" in ''|'?'*) pai="" ;; esac
    nivel=$((nivel + 1))
done

if [ -n "$tty" ]; then
    destino="/dev/$tty"
else
    destino=""
fi

pid=""
if [ -n "$ARAPUA_SOCKET_PATH" ] && [ -n "$pai" ]; then
    pid=";pid=$pai"
fi

# Comando que reabre a conversa depois de um reboot (`03` §5.2). O Claude manda o JSON do hook
# no stdin e o `session_id` dele é o que permite `--resume`. O `cat` só roda quando o stdin é um
# pipe (o agente escreve e fecha): com stdin de terminal — invocação manual do hook — ele ficaria
# esperando, e a espera era o que segurava o `session_start` por um segundo.
retomada=""
retomada_comando=""
case "$agente" in
    claude) retomada_comando="claude --resume" ;;
    codex) retomada_comando="codex resume" ;;
esac
if [ -n "$retomada_comando" ] && [ "$evento" = SessionStart ] && [ ! -t 0 ]; then
    json=$(cat 2>/dev/null)
    id=$(printf '%s' "$json" \
        | sed -n 's/.*"session_id"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
        | head -n 1)
    if [ -n "$id" ] && command -v base64 >/dev/null 2>&1; then
        retomada=";retomar=$(printf '%s %s' "$retomada_comando" "$id" | base64 | tr -d '\n')"
    fi
    rastro "retomada=${retomada:+sim}"
fi

rastro "pai=$pai tty=${tty:-nenhum} destino=${destino:-socket} pid=$pid"

if [ -n "$destino" ] && printf '\033]3008;start=%s;event=%s%s%s\033\\' "$agente" "$evento" "$pid" "$retomada" >"$destino" 2>/dev/null; then
    rastro "presenca enviada no tty"
elif "$CLI" agent report --agent "$agente" --event "$evento" --cwd "$PWD" >/dev/null 2>&1; then
    rastro "presenca enviada pelo socket (cwd=$PWD)"
else
    rastro "presenca FALHOU (tty e socket)"
fi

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

mensagem=$(campo "message")
[ -n "$mensagem" ] || mensagem=$(campo "last_assistant_message")
[ -n "$mensagem" ] || mensagem=$(campo "assistant_response")

# Caminho de arquivo temporário (clipboard, screenshot) não é mensagem.
case "$mensagem" in
    /*.png|/*.jpg|/*.jpeg|/*.gif|/*.webp|/*.pdf|/*.txt) mensagem="" ;;
esac

corpo=$(printf '%s' "$mensagem" | LC_ALL=C cut -c1-1000)
corpo64=$(printf '%s' "$corpo" | base64 | tr -d '\n')
titulo64=$(printf '%s' "$agente" | base64 | tr -d '\n')

if [ -n "$destino" ] && printf '\033]3008;start=%s;kind=notify;title=%s;body=%s\033\\' \
    "$agente" "$titulo64" "$corpo64" >"$destino" 2>/dev/null; then
    rastro "notify enviado (corpo=${#corpo} bytes)"
else
    rastro "notify sem tty (o socket só carrega presença)"
fi

exit 0
"#;

/// Parte **servidor** do plugin do OpenCode: existe para o pacote ser carregado (o auto-descoberta
/// do `plugins/` aceita pacotes com `server`/`tui`); quem emite presença é a parte TUI.
const PLUGIN_OPENCODE_SERVIDOR: &str = r#"// arapua-managed-hook — parte servidor do plugin do arapua (`arapua agents remove` apaga).
// Sem função própria: a presença sai da parte TUI, que roda dentro da aba e tem o terminal.
import { Plugin } from "@opencode/plugin";

export default Plugin.define({
  id: "arapua-presence",
  setup() {},
});
"#;

/// Parte **TUI** do plugin do OpenCode.
///
/// Roda no processo da TUI, dentro da aba do arapua: tem o terminal (`stdout`) e o
/// `ARAPUA_SURFACE_ID` da sessão, então fala `OSC 3008` como a extensão do Pi. A parte servidor roda
/// no daemon compartilhado, que vê os mesmos eventos de todas as abas — atribuir por diretório errava
/// quando havia dois agentes no mesmo projeto.
const PLUGIN_OPENCODE_TUI: &str = r#"// arapua-managed-hook — parte TUI do plugin do arapua (`arapua agents remove` apaga).
// Roda na aba: presença vai por OSC 3008 no stdout, como a integração do Pi.
import { Plugin } from "@opencode/plugin/tui";
import { appendFileSync, chmodSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const AGENTE = "opencode";
const RASTRO_DIR = join(process.env.XDG_STATE_HOME || join(homedir(), ".local", "state"), "arapua");
const RASTRO = join(RASTRO_DIR, "hook.log");
const RASTRO_MAX = 1024 * 1024;

function rastro(linha) {
  try {
    mkdirSync(RASTRO_DIR, { recursive: true, mode: 0o700 });
    chmodSync(RASTRO_DIR, 0o700);
    let tamanho = 0;
    try {
      tamanho = statSync(RASTRO).size;
    } catch {}
    if (tamanho > RASTRO_MAX) writeFileSync(RASTRO, "", { mode: 0o600 });
    appendFileSync(RASTRO, `${new Date().toISOString()} ${AGENTE} tui ${linha}\n`, { mode: 0o600 });
    chmodSync(RASTRO, 0o600);
  } catch {}
}

function emitir(evento) {
  if (!process.env.ARAPUA_SURFACE_ID) {
    rastro(`${evento} sem ARAPUA_SURFACE_ID (fora de uma aba do arapua)`);
    return;
  }

  const pid = process.env.ARAPUA_SOCKET_PATH ? ";pid=" + process.pid : "";
  const b64 = (valor) => Buffer.from(String(valor), "utf8").toString("base64");

  let texto = "\u001b]3008;start=" + AGENTE + ";event=" + evento + pid + "\u001b\\";
  if (evento === "done" || evento === "error") {
    texto +=
      "\u001b]3008;start=" + AGENTE + ";kind=notify;title=" + b64(AGENTE) +
      ";body=" + b64("") + "\u001b\\";
  }

  try {
    process.stdout.write(texto);
    rastro(`${evento} enviado (pid=${process.pid})`);
  } catch (erro) {
    rastro(`${evento} FALHOU: ${erro && erro.message}`);
  }
}

const EVENTOS = {
  "session.execution.started": "busy",
  "session.execution.succeeded": "done",
  "session.execution.failed": "error",
  "session.execution.interrupted": "idle",
};

export default Plugin.define({
  id: "arapua-presence-tui",
  setup(context) {
    rastro("setup");

    const paradas = Object.entries(EVENTOS).map(([tipo, evento]) => {
      try {
        return context.data.on(tipo, () => emitir(evento));
      } catch (erro) {
        rastro(`sem evento ${tipo}: ${erro && erro.message}`);
        return null;
      }
    });

    emitir("session_start");

    return () => {
      emitir("session_end");
      for (const parar of paradas) {
        try {
          parar && parar();
        } catch {}
      }
    };
  },
});
"#;

/// Os dois arquivos do plugin do OpenCode, na pasta do pacote.
const ARQUIVOS_OPENCODE: [(&str, &str); 2] = [
    ("server.ts", PLUGIN_OPENCODE_SERVIDOR),
    ("tui.ts", PLUGIN_OPENCODE_TUI),
];

/// Extensão do Pi (`~/.pi/agent/extensions`), carregada no boot do agente.
///
/// `agent_settled` é o sinal de "parou de verdade" (o `agent_end` pode ser seguido de retry,
/// compactação ou mensagem na fila) e vira `done`, ou `error` quando o último turno terminou em
/// erro; `idle` fica para o turno abortado. `ui_prompt_start`/`ui_prompt_end` marcam a pergunta
/// (`awaiting_input`) e devolvem para `busy`/`idle` quando o diálogo fecha. Um heartbeat de 5 s
/// reemite o estado atual (sem notify rico): se o app perder uma transição por fechar, hibernar ou
/// trocar o leitor passivo, o estado volta a convergir sozinho. O notify leva o nome do agente no
/// título e a última mensagem útil no corpo — caminho de arquivo temporário (o Pi anexa
/// clipboard/screenshot como `/tmp/…png`) não vira notificação.
const EXTENSAO_PI: &str = r#"// arapua-managed-hook — presença de agente para o arapua (`arapua agents remove` apaga).
const AGENTE = "pi";
const HEARTBEAT_MS = 5000;

function textoUtil(valor) {
  const texto = String(valor ?? "").trim();
  if (!texto || texto.length < 4) return "";
  if (/^\/[\w./-]+\.(png|jpe?g|gif|webp|pdf|txt)$/i.test(texto)) return "";
  return texto.replace(/[\u0000-\u001f\u007f]/g, " ").slice(0, 160);
}

// Comando que reabre esta conversa depois de um reboot (`03` §5.2): o id da sessão vem do
// gerenciador do Pi, e `--session` retoma exatamente esta, não a última do diretório.
function retomada(ctx) {
  try {
    const id = ctx && ctx.sessionManager && ctx.sessionManager.getSessionId();
    if (!id) return "";
    return ";retomar=" + Buffer.from("pi --session " + id, "utf8").toString("base64");
  } catch {
    return "";
  }
}

function emitir(evento, corpo, ctx, notificar) {
  if (!process.env.ARAPUA_SURFACE_ID) return;

  const b64 = (valor) => Buffer.from(String(valor), "utf8").toString("base64");
  const retomar = evento === "session_start" ? retomada(ctx) : "";
  // O gate acima já garante que estamos na aba local do app; o pid nunca vem de host remoto.
  const pid = ";pid=" + process.pid;

  let texto = "\u001b]3008;start=" + AGENTE + ";event=" + evento + pid + retomar + "\u001b\\";

  if (notificar) {
    texto +=
      "\u001b]3008;start=" + AGENTE + ";kind=notify;title=" + b64(AGENTE) +
      ";body=" + b64(textoUtil(corpo)) + "\u001b\\";
  }

  try {
    process.stdout.write(texto);
  } catch {
    // Sem terminal: nada a acender e nada pode quebrar.
  }
}

function ultimaMensagem(mensagens) {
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
  let erro = "";
  let estado = "session_start";
  let relogio = null;
  let contexto = null;

  function enviar(evento, corpo, ctx, notificar) {
    estado = evento;
    if (ctx) contexto = ctx;
    emitir(evento, corpo, ctx || contexto, notificar);
  }

  function pararRelogio() {
    if (relogio) {
      clearInterval(relogio);
      relogio = null;
    }
  }

  pi.on("session_start", (_evento, ctx) => {
    pararRelogio();
    ultima = "";
    erro = "";
    enviar("session_start", "", ctx, false);
    // Heartbeat só de presença: o app ignora estado repetido (não notifica nem reacende o badge),
    // mas volta a convergir se uma transição tiver se perdido fora do stream.
    relogio = setInterval(() => emitir(estado, "", null, false), HEARTBEAT_MS);
    if (relogio && typeof relogio.unref === "function") relogio.unref();
  });
  pi.on("agent_start", (_evento, ctx) => {
    erro = "";
    enviar("busy", "", ctx, false);
  });
  pi.on("agent_end", (event) => {
    ultima = ultimaMensagem(event && event.messages);
  });
  pi.on("message_end", (event) => {
    const mensagem = event && event.message;
    if (!mensagem || mensagem.role !== "assistant") return;
    erro =
      mensagem.stopReason === "error"
        ? String(mensagem.errorMessage || "erro").split(/\r?\n/, 1)[0]
        : "";
  });
  pi.on("compaction_start", (_evento, ctx) => enviar("compacting", "", ctx, false));
  pi.on("compaction_end", (_evento, ctx) =>
    enviar(ctx && ctx.isIdle && ctx.isIdle() ? "idle" : "busy", "", ctx, false),
  );
  pi.on("ui_prompt_start", (event, ctx) =>
    enviar(
      "awaiting_input",
      (event && event.title) || (event && event.kind) || "",
      ctx,
      true,
    ),
  );
  pi.on("ui_prompt_end", (_evento, ctx) =>
    enviar(ctx && ctx.isIdle && ctx.isIdle() ? "idle" : "busy", "", ctx, false),
  );
  pi.on("agent_settled", (event, ctx) => {
    const abortado = event && event.aborted;
    const corpo = abortado ? "" : erro || ultima;
    enviar(abortado ? "idle" : erro ? "error" : "done", corpo, ctx, !abortado);
  });
  pi.on("session_shutdown", (_evento, ctx) => {
    pararRelogio();
    enviar("session_end", "", ctx, false);
  });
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
    /// Pasta com mais de um arquivo nosso (`server.ts` + `tui.ts` do OpenCode).
    Pasta(&'static [(&'static str, &'static str)]),
}

impl Mecanismo {
    /// Texto curto para a tela de Ajustes.
    fn rotulo(self) -> &'static str {
        match self {
            Self::Hooks => "hooks",
            Self::Modulo(_) | Self::Pasta(_) => "plugin",
        }
    }
}

/// Situação de um agente: o que existe na máquina e o que é nosso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situacao {
    /// Id do agente (`claude`, `codex`, `opencode`, `pi`).
    pub nome: &'static str,
    /// Onde vive a integração, por extenso (para a dica da tela).
    pub arquivo: String,
    /// Mecanismo (`hooks` ou `plugin`).
    pub mecanismo: &'static str,
    /// O binário está no `PATH` ou a pasta de config existe.
    pub presente: bool,
    /// Nós já estamos instalados nele?
    pub estado: EstadoDeHook,
}

impl Situacao {
    /// Nome do estado (`instalado`, `desatualizado`, `ausente`).
    #[must_use]
    pub fn estado_nome(&self) -> &'static str {
        nome_do_estado(self.estado)
    }

    /// Já tem a nossa integração (instalada ou desatualizada).
    #[must_use]
    pub fn instalado(&self) -> bool {
        self.estado != EstadoDeHook::Ausente
    }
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
        nosso: "done",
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
        nosso: "done",
        notifica: true,
    },
    Alvo {
        evento: "SessionEnd",
        agente: "codex",
        nosso: "session_end",
        notifica: false,
    },
];

/// Uma integração: nome, mecanismo, onde ela mora e onde o binário do agente costuma estar.
#[derive(Debug, Clone)]
struct Integracao {
    nome: &'static str,
    mecanismo: Mecanismo,
    arquivo: PathBuf,
    alvos: &'static [Alvo],
    /// Nomes/caminhos do binário: o primeiro é procurado no `PATH`, o resto relativo ao home.
    binarios: &'static [&'static str],
}

/// Onde cada agente costuma instalar o próprio binário (além do `PATH`).
const BINARIOS_CLAUDE: [&str; 2] = ["claude", ".claude/local/claude"];
const BINARIOS_CODEX: [&str; 2] = ["codex", ".codex/bin/codex"];
const BINARIOS_OPENCODE: [&str; 2] = ["opencode", ".opencode/bin/opencode"];
const BINARIOS_PI: [&str; 2] = ["pi", ".pi/agent/bin/pi"];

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

/// Raiz de configuração XDG (ou `~/.config`).
fn config_root(home: &Path) -> PathBuf {
    persistence::Bases::do_ambiente()
        .map(|bases| bases.config)
        .unwrap_or_else(|| home.join(".config"))
}

/// O binário do agente está no `PATH`?
fn no_path(binario: &str, path: Option<&std::ffi::OsStr>) -> bool {
    let Some(path) = path else {
        return false;
    };

    std::env::split_paths(path).any(|dir| dir.join(binario).is_file())
}

/// O agente existe nesta máquina: no `PATH` ou no lugar onde ele se instala
/// (`~/.opencode/bin/opencode` não entra no `PATH` de ninguém).
fn agente_presente(integracao: &Integracao, home: &Path, path: Option<&std::ffi::OsStr>) -> bool {
    let Some((nome, proprios)) = integracao.binarios.split_first() else {
        return false;
    };

    no_path(nome, path)
        || proprios
            .iter()
            .any(|relativo| home.join(relativo).is_file())
}

/// As quatro integrações, com os caminhos resolvidos.
fn integracoes(home: &Path, config: &Path) -> Vec<Integracao> {
    let home = home.to_path_buf();
    let config = config.to_path_buf();

    vec![
        Integracao {
            nome: "claude",
            mecanismo: Mecanismo::Hooks,
            arquivo: home.join(".claude").join("settings.json"),
            alvos: &ALVOS_CLAUDE,
            binarios: &BINARIOS_CLAUDE,
        },
        Integracao {
            nome: "codex",
            mecanismo: Mecanismo::Hooks,
            arquivo: home.join(".codex").join("hooks.json"),
            alvos: &ALVOS_CODEX,
            binarios: &BINARIOS_CODEX,
        },
        Integracao {
            nome: "opencode",
            mecanismo: Mecanismo::Pasta(&ARQUIVOS_OPENCODE),
            arquivo: opencode_plugins(&config).join("arapua"),
            alvos: &[],
            binarios: &BINARIOS_OPENCODE,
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
            binarios: &BINARIOS_PI,
        },
    ]
}

/// Script emissor com o caminho do binário do app no lugar do marcador `ARAPUA_BIN`.
fn script_com_cli() -> String {
    let binario = std::env::current_exe()
        .map(|caminho| caminho.display().to_string())
        .unwrap_or_else(|_| "arapua".to_owned());

    SCRIPT.replacen("ARAPUA_BIN", &binario, 1)
}

/// Estado da integração, lido do disco.
fn estado(integracao: &Integracao, script: &Path) -> EstadoDeHook {
    match integracao.mecanismo {
        Mecanismo::Hooks => {
            let Ok(texto) = std::fs::read_to_string(&integracao.arquivo) else {
                return EstadoDeHook::Ausente;
            };

            persistence::agentes::estado_dos_hooks(&texto, script, integracao.alvos)
        }
        Mecanismo::Modulo(conteudo) => {
            let Ok(texto) = std::fs::read_to_string(&integracao.arquivo) else {
                return EstadoDeHook::Ausente;
            };

            estado_de_modulo(&texto, conteudo)
        }
        Mecanismo::Pasta(arquivos) => {
            let mut todos_instalados = true;

            for (nome, conteudo) in arquivos {
                let caminho = integracao.arquivo.join(nome);
                let Ok(texto) = std::fs::read_to_string(&caminho) else {
                    return EstadoDeHook::Ausente;
                };

                match estado_de_modulo(&texto, conteudo) {
                    EstadoDeHook::Instalado => {}
                    EstadoDeHook::Desatualizado => todos_instalados = false,
                    EstadoDeHook::Ausente => {
                        if !texto.contains(ASSINATURA) {
                            return EstadoDeHook::Desatualizado;
                        }
                    }
                }
            }

            if todos_instalados {
                EstadoDeHook::Instalado
            } else {
                EstadoDeHook::Desatualizado
            }
        }
    }
}

/// Instalado quando o texto é o nosso, byte por byte.
fn estado_de_modulo(texto: &str, esperado: &str) -> EstadoDeHook {
    if texto.trim() == esperado.trim() {
        EstadoDeHook::Instalado
    } else if texto.contains(ASSINATURA) {
        EstadoDeHook::Desatualizado
    } else {
        EstadoDeHook::Ausente
    }
}

/// Escreve o script emissor (sempre idempotente), com o caminho do binário e bit de execução.
fn instalar_script(script: &Path) -> Result<(), String> {
    persistence::escrever(script, &script_com_cli())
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
    match integracao.mecanismo {
        Mecanismo::Hooks => {
            let atual = ler_para_instalar(&integracao.arquivo)
                .map_err(|erro| format!("{}: {erro}", integracao.arquivo.display()))?;
            let novo = persistence::agentes::instalar_hooks(&atual, script, integracao.alvos)?;

            persistence::escrever(&integracao.arquivo, &novo)
                .map_err(|erro| format!("{}: {erro}", integracao.arquivo.display()))
        }
        Mecanismo::Modulo(conteudo) => persistence::escrever(&integracao.arquivo, conteudo)
            .map_err(|erro| format!("{}: {erro}", integracao.arquivo.display())),
        Mecanismo::Pasta(arquivos) => {
            // O plugin do OpenCode era um arquivo só (`arapua.ts`): sai, senão carrega duas vezes.
            let antigo = integracao.arquivo.with_extension("ts");
            if let Err(erro) = std::fs::remove_file(&antigo)
                && erro.kind() != std::io::ErrorKind::NotFound
            {
                return Err(format!("{}: {erro}", antigo.display()));
            }

            for (nome, conteudo) in arquivos {
                let caminho = integracao.arquivo.join(nome);
                persistence::escrever(&caminho, conteudo)
                    .map_err(|erro| format!("{}: {erro}", caminho.display()))?;
            }

            Ok(())
        }
    }
}

/// Remove só o que é nosso. Módulo: apaga o arquivo (o diretório fica). Pasta: apaga a pasta.
fn remover(integracao: &Integracao) -> Result<(), String> {
    match integracao.mecanismo {
        Mecanismo::Modulo(_) => match std::fs::remove_file(&integracao.arquivo) {
            Ok(()) => Ok(()),
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(erro) => Err(format!("{}: {erro}", integracao.arquivo.display())),
        },
        Mecanismo::Pasta(_) => {
            let antigo = integracao.arquivo.with_extension("ts");
            if let Err(erro) = std::fs::remove_file(&antigo)
                && erro.kind() != std::io::ErrorKind::NotFound
            {
                return Err(format!("{}: {erro}", antigo.display()));
            }

            match std::fs::remove_dir_all(&integracao.arquivo) {
                Ok(()) => Ok(()),
                Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(erro) => Err(format!("{}: {erro}", integracao.arquivo.display())),
            }
        }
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

/// Lê o arquivo de hooks para instalar: ausente vale vazio; existente mas ilegível/não-UTF-8 é
/// erro, nunca motivo para sobrescrever com um documento novo.
fn ler_para_instalar(caminho: &Path) -> std::io::Result<String> {
    match std::fs::read_to_string(caminho) {
        Ok(texto) => Ok(texto),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(erro) => Err(erro),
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

/// Situação dos quatro agentes, lida do disco (e do `PATH`).
///
/// É o que a tela de Ajustes mostra e o que o botão "recarregar" refaz.
#[must_use]
pub fn situacoes() -> Vec<Situacao> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    let config = config_root(&home);
    let path = std::env::var_os("PATH");

    situacoes_de(&home, &config, path.as_deref())
}

/// Mesma leitura, com as raízes já resolvidas (testável sem mexer no ambiente).
#[must_use]
pub fn situacoes_de(home: &Path, config: &Path, path: Option<&std::ffi::OsStr>) -> Vec<Situacao> {
    let Some(script) = script() else {
        return Vec::new();
    };

    integracoes(home, config)
        .into_iter()
        .map(|integracao| Situacao {
            nome: integracao.nome,
            arquivo: integracao.arquivo.display().to_string(),
            mecanismo: integracao.mecanismo.rotulo(),
            // Só o binário no `PATH` conta: a pasta de config pode existir só porque *nós*
            // gravamos a integração ali, e aí o agente pareceria instalado sem estar.
            presente: agente_presente(&integracao, home, path),
            estado: estado(&integracao, &script),
        })
        .collect()
}

/// Instala a integração de um agente (script + arquivo + `agents.json`).
pub fn instalar_agente(nome: &str) -> Result<(), String> {
    let (home, config, script, integracao) = alvo(nome)?;

    let _ = (home, config);
    instalar_script(&script)?;
    instalar(&integracao, &script)?;

    let mut registro = registro();
    registro.instalar(integracao.nome, None);
    salvar_registro(&registro)
}

/// Remove o script emissor quando não sobrou nenhuma integração que o use.
fn remover_script_orfao(registro: &persistence::Agentes) -> Result<(), String> {
    if !registro.agents.is_empty() {
        return Ok(());
    }
    let Some(caminho) = script() else {
        return Ok(());
    };
    remover_script_em(registro, &caminho).map_err(|erro| format!("{}: {erro}", caminho.display()))
}

fn remover_script_em(registro: &persistence::Agentes, caminho: &Path) -> std::io::Result<()> {
    if !registro.agents.is_empty() {
        return Ok(());
    }
    match std::fs::remove_file(caminho) {
        Ok(()) => Ok(()),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(erro) => Err(erro),
    }
}

/// Remove o que é nosso de um agente (o resto do arquivo fica).
pub fn remover_agente(nome: &str) -> Result<(), String> {
    let (_, _, _, integracao) = alvo(nome)?;

    remover(&integracao)?;

    let mut registro = registro();
    registro.remover(integracao.nome);
    salvar_registro(&registro)?;
    remover_script_orfao(&registro)
}

/// Home, raiz de config, script e integração de um agente — o que instalar/remover precisam.
fn alvo(nome: &str) -> Result<(PathBuf, PathBuf, PathBuf, Integracao), String> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Err("sem HOME não dá para achar a configuração dos agentes".to_owned());
    };
    let config = config_root(&home);

    let Some(script) = script() else {
        return Err("sem XDG_DATA_HOME/HOME não dá para gravar o script do hook".to_owned());
    };

    integracoes(&home, &config)
        .into_iter()
        .find(|integracao| integracao.nome == nome)
        .map(|integracao| (home.clone(), config.clone(), script.clone(), integracao))
        .ok_or_else(|| {
            format!(
                "agente desconhecido: {nome} (use um de {})",
                AGENTES.join(", ")
            )
        })
}

/// Registro do `agents.json`, já carregado.
fn registro() -> persistence::Agentes {
    persistence::Agentes::caminho()
        .map(|caminho| persistence::Agentes::carregar_de(&caminho))
        .unwrap_or_default()
}

fn salvar_registro(registro: &persistence::Agentes) -> Result<(), String> {
    registro
        .salvar()
        .map_err(|erro| format!("agents.json não pôde ser gravado: {erro}"))
}

/// Situação das extensões conhecidas (skill/MCP) de um agente, lida do disco.
pub fn extras_situacao(nome: &str) -> Option<persistence::extras::Situacao> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let config = config_root(&home);
    persistence::extras::situacao(&home, &config, nome)
}

/// Aplica (ou simula) skill/MCP conhecidos no agente.
pub fn aplicar_extra(
    nome: &str,
    operacao: persistence::extras::Operacao,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Err("sem HOME não dá para achar a configuração dos agentes".to_owned());
    };
    let config = config_root(&home);
    let binario = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("arapua"));
    persistence::extras::aplicar(&home, &config, nome, &binario, operacao, dry_run)
}

/// `arapua agents skill|mcp list|install|remove [agente] [--dry-run]`.
fn cli_extras(args: &[String]) -> i32 {
    let tipo = args.first().map(String::as_str).unwrap_or("");
    let subcomando = args.get(1).map(String::as_str).unwrap_or("list");
    let dry_run = args.iter().any(|arg| arg == "--dry-run");
    let filtro = args.iter().skip(2).find(|arg| !arg.starts_with('-'));

    let agentes: Vec<&'static str> = match filtro.map(String::as_str) {
        None | Some("todos") => AGENTES.to_vec(),
        Some(nome) => match AGENTES.iter().copied().find(|agente| *agente == nome) {
            Some(agente) => vec![agente],
            None => {
                eprintln!(
                    "arapua: agente desconhecido: {nome} (use um de {})",
                    AGENTES.join(", ")
                );
                return 2;
            }
        },
    };

    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        eprintln!("arapua: sem HOME não dá para achar a configuração dos agentes");
        return 1;
    };
    let config = config_root(&home);
    let alvos = persistence::extras::alvos(&home, &config);
    let binario = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("arapua"));

    match subcomando {
        "list" => {
            for agente in agentes {
                let Some(alvo) = alvos.iter().find(|alvo| alvo.agente == agente) else {
                    continue;
                };
                let Some(situacao) = persistence::extras::situacao(&home, &config, agente) else {
                    continue;
                };
                if tipo == "skill" {
                    println!(
                        "{agente}\t{}\t{}",
                        if situacao.skill {
                            "instalada"
                        } else {
                            "ausente"
                        },
                        alvo.skill.display()
                    );
                } else {
                    println!(
                        "{agente}\t{}\t{}",
                        if situacao.mcp { "instalado" } else { "ausente" },
                        alvo.mcp.display()
                    );
                }
            }
            0
        }
        "install" | "remove" => {
            let instalar = subcomando == "install";
            let operacao = match (tipo, instalar) {
                ("skill", true) => persistence::extras::Operacao::InstalarSkill,
                ("skill", false) => persistence::extras::Operacao::RemoverSkill,
                ("mcp", true) => persistence::extras::Operacao::InstalarMcp,
                _ => persistence::extras::Operacao::RemoverMcp,
            };
            let mut codigo = 0;
            for agente in agentes {
                match persistence::extras::aplicar(
                    &home, &config, agente, &binario, operacao, dry_run,
                ) {
                    Ok(linhas) => {
                        for linha in linhas {
                            println!("{agente}\t{linha}");
                        }
                    }
                    Err(erro) => {
                        eprintln!("arapua: {agente}: {erro}");
                        codigo = 1;
                    }
                }
            }
            codigo
        }
        "help" | "--help" | "-h" => {
            println!(
                "uso: arapua agents {{skill|mcp}} [list|install|remove] [{}|todos] [--dry-run]",
                AGENTES.join("|")
            );
            0
        }
        outro => {
            eprintln!("arapua: subcomando de extras desconhecido: {outro}");
            2
        }
    }
}

/// `arapua agents list|install|remove [agente|todos]`.
pub fn cli(args: &[String]) -> i32 {
    if matches!(args.first().map(String::as_str), Some("skill" | "mcp")) {
        return cli_extras(args);
    }

    let subcomando = args.first().map(String::as_str).unwrap_or("list");

    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        eprintln!("arapua: sem HOME não dá para achar a configuração dos agentes");
        return 1;
    };

    let Some(script) = script() else {
        eprintln!("arapua: sem XDG_DATA_HOME/HOME não dá para gravar o script do hook");
        return 1;
    };

    let integracoes = integracoes(&home, &config_root(&home));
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

    let mut registro = registro();

    let resultado = match subcomando {
        "list" => {
            let path = std::env::var_os("PATH");

            for integracao in &escolhidas {
                println!(
                    "{}\t{}\t{}\t{}",
                    integracao.nome,
                    nome_do_estado(estado(integracao, &script)),
                    if agente_presente(integracao, &home, path.as_deref()) {
                        "na-maquina"
                    } else {
                        "fora-da-maquina"
                    },
                    integracao.arquivo.display()
                );
            }

            Ok(())
        }
        "install" => instalar_script(&script).and_then(|()| {
            for integracao in &escolhidas {
                instalar(integracao, &script)?;
                registro.instalar(integracao.nome, None);
                // O agente lê hook/plugin no boot: instalar com ele aberto não vale para a sessão.
                println!("{}\tinstalado (reinicie o agente)", integracao.nome);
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
        if subcomando == "remove"
            && let Err(erro) = remover_script_orfao(&registro)
        {
            eprintln!("arapua: {erro}");
            return 1;
        }
        crate::log_info!("integrações de agente: {}", subcomando);
    }

    0
}

#[cfg(test)]
mod tests {
    use super::{
        AGENTES, EXTENSAO_PI, PLUGIN_OPENCODE_SERVIDOR, PLUGIN_OPENCODE_TUI, SCRIPT, integracoes,
        opencode_plugins, situacoes_de,
    };
    use persistence::agentes::ASSINATURA;
    use std::path::Path;

    #[test]
    fn instalador_nao_sobrescreve_arquivo_existente_ilegivel() {
        let dir = tempfile::tempdir().expect("dir");
        let caminho = dir.path().join("settings.json");

        assert_eq!(super::ler_para_instalar(&caminho).expect("ausente"), "");
        std::fs::write(&caminho, [0xff, 0xfe]).expect("bytes inválidos");
        assert!(
            super::ler_para_instalar(&caminho).is_err(),
            "arquivo não-UTF-8 não pode virar vazio"
        );
    }

    #[test]
    fn script_orfao_e_removido_so_quando_nao_sobra_integracao() {
        let dir = tempfile::tempdir().expect("dir");
        let script = dir.path().join("arapua-hook.sh");
        std::fs::write(&script, "#!/bin/sh\n").expect("script");

        let mut registro = persistence::Agentes::default();
        registro.instalar("claude", None);
        super::remover_script_em(&registro, &script).expect("mantém com integração");
        assert!(script.exists());

        registro.remover("claude");
        super::remover_script_em(&registro, &script).expect("remove órfão");
        assert!(!script.exists());
    }

    #[test]
    fn opencode_desatualizado_nao_e_reportado_como_instalado() {
        let dir = tempfile::tempdir().expect("dir");
        let pasta = dir.path().join("arapua");
        std::fs::create_dir_all(&pasta).expect("dir");
        for (nome, conteudo) in super::ARQUIVOS_OPENCODE {
            std::fs::write(pasta.join(nome), conteudo).expect("arquivo");
        }
        let integracao = super::Integracao {
            nome: "opencode",
            mecanismo: super::Mecanismo::Pasta(&super::ARQUIVOS_OPENCODE),
            arquivo: pasta.clone(),
            alvos: &[],
            binarios: &super::BINARIOS_OPENCODE,
        };
        let script = Path::new("/qualquer/arapua-hook.sh");

        assert_eq!(
            super::estado(&integracao, script),
            super::EstadoDeHook::Instalado
        );

        let tui = pasta.join("tui.ts");
        let mut texto = std::fs::read_to_string(&tui).expect("ler");
        texto.push_str("\n// versão antiga\n");
        std::fs::write(&tui, texto).expect("gravar");

        assert_eq!(
            super::estado(&integracao, script),
            super::EstadoDeHook::Desatualizado
        );
    }

    #[test]
    fn os_quatro_agentes_tem_destino() {
        let home = Path::new("/home/ana");
        let lista = integracoes(home, &home.join(".config"));

        let nomes: Vec<&str> = lista.iter().map(|integracao| integracao.nome).collect();
        assert_eq!(nomes, AGENTES.to_vec());
        assert!(
            lista[0].arquivo.ends_with(".claude/settings.json"),
            "{:?}",
            lista[0].arquivo
        );
        assert!(
            lista[2].arquivo.ends_with("opencode/plugins/arapua"),
            "o plugin é uma pasta com server.ts e tui.ts: {:?}",
            lista[2].arquivo
        );
        assert!(lista[1].arquivo.ends_with(".codex/hooks.json"));
        assert!(lista[3].arquivo.ends_with(".pi/agent/extensions/arapua.ts"));
    }

    #[test]
    fn script_e_modulos_levam_o_marcador_e_o_canal_certo() {
        let arquivos = [
            SCRIPT,
            PLUGIN_OPENCODE_SERVIDOR,
            PLUGIN_OPENCODE_TUI,
            EXTENSAO_PI,
        ];
        for texto in arquivos {
            assert!(
                texto.contains(ASSINATURA),
                "texto sem marcador: {texto:.40}"
            );
        }

        // Script (Claude/Codex) e extensão (Pi) falam pelo tty/stdout da sessão, com o gate do env.
        for texto in [SCRIPT, EXTENSAO_PI] {
            assert!(texto.contains("ARAPUA_SURFACE_ID"));
            assert!(texto.contains("3008"));
        }

        assert!(SCRIPT.contains("ps -o tty= -p"));
        for texto in [SCRIPT, PLUGIN_OPENCODE_TUI] {
            assert!(
                !texto.contains("/tmp/arapua-hook.log"),
                "log em /tmp: {texto:.80}"
            );
            assert!(texto.contains("hook.log"));
            assert!(texto.contains("RASTRO_DIR"));
        }
        assert!(EXTENSAO_PI.contains("agent_start"));
        assert!(EXTENSAO_PI.contains("ui_prompt_start"));
        assert!(EXTENSAO_PI.contains("ui_prompt_end"));
        assert!(EXTENSAO_PI.contains("message_end"));
        assert!(EXTENSAO_PI.contains("compaction_start"));
        assert!(EXTENSAO_PI.contains("HEARTBEAT_MS"));
        assert!(EXTENSAO_PI.contains("setInterval"));

        // Fim de turno é `done` (verde); `error` quando o turno falha e `idle` para aborto.
        assert!(EXTENSAO_PI.contains("abortado ? \"idle\" : erro ? \"error\" : \"done\""));
        assert!(EXTENSAO_PI.contains("kind=notify"));
        assert!(PLUGIN_OPENCODE_TUI.contains("session.execution.succeeded\": \"done\""));

        // A parte TUI do OpenCode roda na aba e fala pelo stdout, como o Pi; a servidor só existe
        // para o pacote ser carregado.
        assert!(PLUGIN_OPENCODE_TUI.contains("@opencode/plugin/tui"));
        assert!(PLUGIN_OPENCODE_TUI.contains("ARAPUA_SURFACE_ID"));
        assert!(PLUGIN_OPENCODE_TUI.contains("3008"));
        assert!(PLUGIN_OPENCODE_SERVIDOR.contains("@opencode/plugin"));
    }

    #[test]
    fn hooks_mandam_o_comando_de_retomada() {
        // O que sobrevive a um reboot é o comando (`03` §5.2), não o processo: cada integração
        // manda o id da própria sessão no `session_start`.
        assert!(EXTENSAO_PI.contains("ctx.sessionManager.getSessionId()"));
        assert!(EXTENSAO_PI.contains("pi --session "));
        assert!(EXTENSAO_PI.contains(";retomar="));

        // O Claude manda o JSON do hook no stdin; o `session_id` sai de lá.
        assert!(SCRIPT.contains("\"session_id\""));
        assert!(SCRIPT.contains("claude --resume"));
        assert!(SCRIPT.contains(";retomar="));
        // Ler o stdin só quando ele é um pipe: um terminal ali (hook rodado à mão) travaria tudo.
        assert!(SCRIPT.contains("[ ! -t 0 ]"));
    }

    #[test]
    fn fim_de_turno_vira_done_nos_hooks() {
        for alvos in [&super::ALVOS_CLAUDE[..], &super::ALVOS_CODEX[..]] {
            let parada = alvos
                .iter()
                .find(|alvo| alvo.evento == "Stop")
                .expect("Stop instalado");

            assert_eq!(parada.nosso, "done", "o fim de turno é verde");
            assert!(parada.notifica, "terminou merece notificação");
        }
    }

    #[test]
    fn situacao_ve_presenca_na_maquina_e_o_que_e_nosso() {
        let temp = tempfile::tempdir().expect("dir");
        let home = temp.path();
        let config = home.join(".config");

        // OpenCode fora do PATH: o binário fica em `~/.opencode/bin`.
        let proprio = home.join(".opencode").join("bin");
        std::fs::create_dir_all(&proprio).expect("dir");
        std::fs::write(proprio.join("opencode"), "").expect("binário");

        // OpenCode fora do PATH: o binário fica em `~/.opencode/bin`.
        let proprio = home.join(".opencode").join("bin");
        std::fs::create_dir_all(&proprio).expect("dir");
        std::fs::write(proprio.join("opencode"), "").expect("binário");

        // Claude e Pi: binário no PATH. Claude também com o nosso comando instalado.
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).expect("dir");
        std::fs::write(bin.join("claude"), "").expect("binário");
        std::fs::write(bin.join("pi"), "").expect("binário");
        let path = std::env::join_paths([bin]).expect("PATH");

        let claude = home.join(".claude");
        std::fs::create_dir_all(&claude).expect("dir");
        let script = super::script().expect("script");
        let alvos = super::ALVOS_CLAUDE;
        let instalado =
            persistence::agentes::instalar_hooks("", &script, &alvos).expect("instalar");
        std::fs::write(claude.join("settings.json"), instalado).expect("gravar");

        let situacoes = situacoes_de(home, &config, Some(path.as_os_str()));
        let de = |nome: &str| {
            situacoes
                .iter()
                .find(|situacao| situacao.nome == nome)
                .expect("agente")
        };

        assert!(de("claude").presente, "binário no PATH conta como presente");
        assert!(de("claude").instalado());
        assert_eq!(de("claude").estado_nome(), "instalado");
        assert!(de("claude").arquivo.ends_with(".claude/settings.json"));

        assert!(de("pi").presente, "binário no PATH conta como presente");
        assert!(!de("pi").instalado());

        // `~/.opencode/bin/opencode` não está no `PATH`: o caminho próprio do agente conta.
        assert!(
            de("opencode").presente,
            "binário em ~/.opencode/bin/opencode conta como presente"
        );
        assert_eq!(de("opencode").mecanismo, "plugin");

        // Nada além da pasta que o nosso instalador cria: nenhum agente está na máquina.
        assert!(!de("codex").presente);
        let sem_binario = home.join("outra");
        std::fs::create_dir_all(sem_binario.join(".config").join("opencode").join("plugins"))
            .expect("dir");
        let vazio = situacoes_de(&sem_binario, &sem_binario.join(".config"), None);
        assert!(
            !vazio.iter().any(|situacao| situacao.presente),
            "pasta de config criada por nós não é agente instalado"
        );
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
