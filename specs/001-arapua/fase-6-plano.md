# Fase 6 — Agentes e notificações: plano de implementação

**Tarefas**: T501–T504 de [tasks.md](tasks.md) | **Contratos**: [02 §2.1/§2.3/§3.2/§4.3](02-interface-e-aparencia.md),
[03 §5/§6](03-funcionalidades.md), [04 §2.3/§2.4/§7](04-dados-persistencia-e-ambientes.md),
[05 §2.3/§4/§8](05-integracoes-e-protocolos.md) | **Spec**: FR-025…FR-034, História 6

Entrega num PR só, com os commits por assunto listados em §8.

## 1. O que a fase entrega

| História | Aceite |
|---|---|
| 6.1 | Rodo `claude`, uso de verdade: o badge alterna trabalhando → aguardando → ocioso em ≤ 1 s e a linha sobe para a seção `ativas` |
| 6.2 | Com o hook instalado (stdout capturado pelo agente), o sinal chega à superfície: o hook escreve no tty do pai, nunca em stdout |
| 6.3 | Agente morto por crash: o sweep de liveness apaga o badge fantasma em ≤ 30 s (e no boot, antes de pintar) |
| 6.4 | A notificação (OSC 9 ou notify rico) chega com ponto laranja na linha; `Ctrl+Alt+U` pula para a não lida mais recente |
| 6.5 | Sair e reabrir com agente vivo: o badge volta (presença restaurada do `state.json` + liveness) |

O que fecha as quatro tarefas:

| Tarefa | Entrega |
|---|---|
| T501 | Varredura de `OSC 3008`/`OSC 7501` no stream vivo **e** dormente; modelo de presença por (superfície, agente) |
| T502 | Badge na sidebar e na aba, seção `ativas`, sweep de liveness |
| T503 | Instaladores idempotentes (Claude, Codex, OpenCode, Pi) + script emissor + `arapua agents` |
| T504 | Notificações in-app (fontes, carrinho de 0,5 s, retenção, lido/não lido), ponto na linha, popover, jump-to-unread |

## 2. Decisões

| Assunto | Decisão | Por quê |
|---|---|---|
| Quem lê o OSC | `sessions::osc::Scanner`, **o mesmo** para a aba viva e a dormente | O leitor passivo já faz isso desde a fase 4 (`crates/sessions/src/osc.rs`). O emulador não serve: `ghostty_vt::terminal::Event` não expõe `3008`/`7501` (só `TitleChanged`, `DesktopNotification`, `ProgressReport`) e o `osc::Parser` do crate devolve `CommandType::HierarchicalContext`/`ProgramStatus` **sem payload** |
| Direção da dependência | `terminal` passa a depender de `sessions` (que não tem dependências) | Reusa um scanner já testado; o contrário puxaria `portable-pty` para dentro de `sessions`. Registrado em §10 e no `AGENTS.md` |
| Onde mora o parser do payload | `core-state::agente` (puro) | Gramática e regras (evento desconhecido, base64, limites, `error` pegajoso) são domínio testável sem I/O |
| `OSC 7501` não identifica agente | registro com `id` vazio; a UI desenha **ponto de estado**, não marca de agente | O `program_status` é do "programa" (`05` §4.2), não de um agente nomeado. Evita inventar um id |
| Marca do agente | **marca de cada agente** em `assets/icons/agent-*.svg` (simple-icons CC0 e lobe-icons MIT, normalizadas para 24×24 monocromático), tingida pelo estado no chip de 14 px | `02` §5.5 pede marca por agente; os arquivos e a licença estão em `assets/icons/LEIA-ME.md` |
| Estado "reconhecido" em vez de apagar | `Agente { estado, reconhecido }`: focar a superfície marca `reconhecido`, o estado de origem fica | `05` §4.2 exige guardar o estado de origem do `blocked` (o programa continua bloqueado) e FR-026 pede `error` pegajoso |
| Presença no disco | `Tab.agents` em `state.json` (aditivo, `serde(default)`), gravado no **flush do quit** (`04` §2.3/§7); na volta, registro **sem `pid` é descartado** e os demais passam pelo sweep | Os agentes só emitem `session_start` uma vez por processo: sem persistir, todo relançamento perde o badge. Mas registro sem pid não é verificável: restaurado, virava badge fantasma eterno (aconteceu com os agentes da demo). O preço é perder badge de agente por SSH no relançamento — ele volta no próximo sinal |
| Notificações no disco | **não** — só memória do processo | `04` §2.3 não persiste notificação, e a retenção por worktree continua valendo dentro da sessão. Registrado em §10 |
| Base64 | decodificador à mão em `core-state::agente` (~25 linhas, testado) | O workspace não tem crate de base64 e duas sequências não justificam dependência (`05` §4.2 fixa base64 padrão) |
| Carrinho do `OSC 9` | `core-state::notificacoes`: pendente com vencimento, liberado por `Event::LiberarPendentes { agora }` no laço de 8 ms | FR-032 pede relógio injetável; um `Instant` no evento deixa o teste determinístico |
| Pid vivo | `Path::new("/proc/<pid>").exists()`, como `control::socket::limpar_mortos` | Já é a escolha do projeto (sem `libc`); o `/proc` só é lido para registros com `pid` |
| Sweep de liveness | boot **numa thread** (antes de pintar) + a cada 30 s no laço para registros já conhecidos | FR-030 manda fora da thread de UI no boot; os ticks seguintes são poucos `stat` |
| Silenciamento | `Root` decide (só ele sabe foco/visibilidade) **antes** de virar evento | FR-033; manter o `update` sem conhecer foco de tela |
| Instalador | `arapua agents list\|install\|remove` no `main.rs`, **antes** do GPUI | Não é ação de socket (mexe em arquivo de terceiro) e não pode subir a janela. Mesmo padrão do `arapua socket` |
| Quatro agentes, dois mecanismos | **JSON com hooks por evento** (Claude, Codex) e **arquivo inteiro nosso** (OpenCode, Pi) | `03` §5.1 já separa hooks de plugin/extensão. Onde o agente lê JSON, `persistence::agentes` faz o merge tolerante; onde ele lê módulo JS/TS, o arquivo é só nosso e o `remove` apaga |
| Arquivos de hook | `~/.claude/settings.json`, `~/.codex/hooks.json`, `~/.config/opencode/plugins/arapua.ts`, `~/.pi/agent/extensions/arapua.ts` | São os caminhos que cada agente carrega. TOML (`~/.codex/config.toml` → `notify`) exigiria parser novo; o `hooks.json` do Codex tem a mesma forma do Claude. No OpenCode, `plugin/` (V1) e `plugins/` (V2) existem: o instalador usa o diretório que já existir |
| Presença na máquina | **binário**: no `PATH` ou no caminho próprio do agente (`~/.opencode/bin/opencode`, `~/.claude/local/claude`, `~/.codex/bin/codex`, `~/.pi/agent/bin/pi`). Pasta de config não conta | O `opencode` instala em `~/.opencode/bin`, que não entra no `PATH`: só o `PATH` o daria como ausente. E a pasta de config pode existir só porque *nós* gravamos ali — contá-la fazia o agente parecer instalado sem estar |
| UI de instalação | CLI (`arapua agents`) **e** a seção `agentes` em Configurações: lista os quatro com presença na máquina, estado da integração, botão de instalar/desinstalar por linha e "recarregar identificação" | O instalador já existia; a seção é a mesma função (`agente::situacoes`/`instalar_agente`/`remover_agente`), só com clique em vez de terminal. O resto da T604 continua fora |
| Atalho de jump-to-unread | `Ctrl+Alt+U` (padrão), não `Ctrl+Shift+U` | O backend Wayland não reporta `Shift` no chord (`AGENTS.md`); `02` §9 pede `⇧⌘U` — troca registrada em §9 |

## 3. Contratos desta fase

### 3.1 Presença — `OSC 3008`

```
ESC ] 3008 ; <start|end>=<agente> [ ; <metadata> ] ST        (BEL também aceito)
  metadata de presença: event=<evento>[;pid=<pid>]
  metadata de notifica: kind=notify;title=<base64>;body=<base64>
```

O app aceita e o que faz com cada forma:

| Entrada | Efeito |
|---|---|
| `start=<agente>` (sem `event`) | `session_start` → registra o agente como `ocioso` |
| `start=`/`end=` + `event=<e>` | aplica `<e>` ∈ `session_start`, `session_end`, `busy`, `awaiting_input`, `idle`, `error`, `compacting` |
| `end=<agente>` | remove o registro daquele agente na superfície |
| `kind=notify;title=;body=` | notificação rica (título/corpo base64 padrão) |

Regras (FR-025/FR-026, `03` §5.2):

- `<agente>`: 1–64 bytes ASCII imprimível; fora disso a mensagem é descartada.
- `event:`/`kind:` **repetidos** invalidam o metadata (não vale "o último ganha"); evento desconhecido é descartado.
- `pid` só entra no registro quando presente (gate do hook: `ARAPUA_SOCKET_PATH` + pai resolvido). Sem `pid` o registro nunca é varrido.
- O evento é atribuído à **superfície que o recebeu**; nada de worktree/superfície vem no fio.
- `busy`/`working` limpam `error`; `error` é pegajoso até novo turno, `session_start` ou foco explícito.
- Focar/selecionar a aba marca `reconhecido` (o estado de origem continua guardado).
- Transições: `ocioso`, `trabalhando`, `aguardando`, `erro`, `compactando` (transiente: volta ao anterior no próximo evento).

### 3.2 Program status — `OSC 7501`

`idle | done | working | blocked | error | clear` (corpo cru, sem metadata).

| Estado | Presença | Notificação |
|---|---|---|
| `working` | `trabalhando` | — |
| `blocked` | `aguardando` | sim, corpo pelo tipo (`permission`/`question`/`auth` quando vier) |
| `done` | `ocioso` | sim, só em mudança para `done` |
| `error` | `erro` | sim |
| `idle` / `clear` | `ocioso` / remove o registro | — |

- No máximo **1 notificação a cada 3 s por superfície** e só para o registro raiz; repetir o mesmo estado não notifica.
- `OSC 133` (fim de comando) encerra o registro `working`/`blocked` do `7501` (`05` §3.2).

### 3.3 Notificações

| Fonte | Como chega | Regra |
|---|---|---|
| BEL | `Evento::Sino` | notificação "terminal apitou" na hora |
| `OSC 9` | `Evento::Notificacao(texto)` | **segura 0,5 s** esperando o notify rico; ConEmu (`9;<1-12>` como primeiro campo numérico) não é notificação |
| notify rico (`3008 kind=notify`) | `Evento::Presenca` | substitui o `OSC 9` do mesmo evento; depois dele, `OSC 9` da mesma superfície é suprimido por mais 0,5 s |
| presença `awaiting_input`/`error` | `Evento::Presenca` | título = id do agente, corpo = o que o hook mandou (quando mandou) |

- Sanitização: sem caracteres de controle; quebra de linha e tab viram espaço; título ≤ 200 escalares, corpo ≤ 1000.
- Silenciada quando a superfície que emitiu está focada e visível (sem ponto, sem som) — decidido no `Root`.
- Retenção **por worktree**: `100 | 200 | 500 | 1000 | ilimitado`, padrão 200; ao estourar, caem as mais antigas daquela worktree.
- **Agente client/server** (OpenCode): o plugin roda no daemon compartilhado (`opencode serve
  --service`), sem tty e sem o env da sessão. Ali a presença vai pelo socket —
  `arapua agent report --agent opencode --event <e> --cwd <dir>` — e o app atribui a aba pela
  worktree que contém o `cwd` (a mais específica), com a aba focada como reserva. É a única exceção
  à regra "presença não passa pelo socket" (`05` §7), e ela existe porque não há terminal do outro
  lado. O daemon carrega uma instância por diretório e entrega os mesmos eventos a todas: só a
  instância cujo diretório é o da sessão (`ctx.session.get`) relata.
- Notificação de agente mostra **a marca + o nome do agente** (o `Sinal::Notificacao` carrega o id
  do `3008`, e a `Notificacao` guarda `agente`); título vazio cai no nome do agente
  (`agente::titulo_da_notificacao`). O `body` é a última mensagem útil: caminho de arquivo
  temporário (`/tmp/pi-clipboard-….png`, screenshot) não vira notificação.
- Estado lido/não lido por notificação: entrar na superfície (`SelectTab`) ou trazer a worktree para
  a tela (`SelectWorktree`) marca as notificações **daquelas abas** como lidas — quem voltou para a
  sessão já viu. "Marcar todas como lidas" (com contagem) segue no popover.
- O badge da linha é **um por agente**: `agente::resumo` deduplica por id e fica com o estado mais
  urgente (`erro` > `aguardando` > `compactando` > `trabalhando` > `ocioso`). O mesmo agente em duas
  abas não vira dois chips.
- Notificação de aba **hibernada** é normal: o canal é o leitor passivo (`05` §2.3).

### 3.4 Hook

Um script, escrito pelo app, sem dependência de `jq`/`python` (`05` §4.2.1):

```
$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh   (0755, uma linha "# arapua-managed-hook")
```

Funciona assim: `[ -n "$ARAPUA_SURFACE_ID" ] || exit 0` (no-op fora da superfície do app); resolve o
tty do processo pai (`ps -o tty= -p $PPID`, com `set -f` por causa do `??`, fallback `/dev/tty`, pai
`0`/`1` descartado); lê o JSON do hook do **stdin, uma vez**; no caminho de notificação extrai
`message`/`last_assistant_message`/`assistant_response` (nessa ordem) com `awk` portável
(`LC_ALL=C`) e base64 padrão; escreve o OSC **no dispositivo do tty**, nunca em stdout; `pid=$PPID`
(o agente), e não o pid do próprio hook.

Comando instalado em cada evento — o marcador de ownership fecha a linha:

```jsonc
{ "type": "command",
  "command": "\"$HOME/.local/share/arapua/hooks/arapua-hook.sh\" claude-code busy # arapua-managed-hook",
  "timeout": 2 }
```

| Agente | Mecanismo | Arquivo | Evento → nosso | Notifica |
|---|---|---|---|---|
| Claude | hooks em JSON | `~/.claude/settings.json` (`hooks`) | `SessionStart`→`session_start`, `UserPromptSubmit`→`busy`, `Notification`→`awaiting_input`, `Stop`→`idle`, `SessionEnd`→`session_end` | `Notification`, `Stop` |
| Codex | hooks em JSON | `~/.codex/hooks.json` (`hooks`) | `SessionStart`→`session_start`, `UserPromptSubmit`→`busy`, `Stop`→`idle`, `SessionEnd`→`session_end` | `Stop` |
| OpenCode | plugin TS/JS (arquivo nosso) | `~/.config/opencode/plugins/arapua.ts` (V1: `…/plugin/arapua.ts`) | evento `session.created`→`session_start`, `session.idle`→`idle`, `session.error`→`error` | `session.idle`, `session.error` |
| Pi | extensão TS (arquivo nosso) | `~/.pi/agent/extensions/arapua.ts` | `session_start`→`session_start`, `agent_start`→`busy`, `ui_prompt_start`→`awaiting_input`, `agent_settled`→`idle`, `session_shutdown`→`session_end` | `agent_settled` |

Os quatro escrevem no mesmo canal: `OSC 3008` no stream do terminal, com `ARAPUA_SURFACE_ID` de
gate. No Pi, `agent_settled` (e não `agent_end`) é o "parou de verdade": depois de um `agent_end` o
Pi ainda pode repetir, compactar ou puxar mensagem da fila, e `ui_prompt_start` é o momento em que
ele espera o usuário. O script em `sh` serve Claude e Codex (hooks de comando, stdin com o JSON do evento); nos dois
agentes de módulo quem emite é o próprio plugin/extensão, com `process.stdout.write` e base64 do
`Buffer` — o `pid` vai como `process.pid`, e o `notify` sai da última mensagem do assistente que o
evento carrega.

Instalação idempotente e podável (FR-027). Nos dois JSON: para cada evento alvo, remove **só** as
entradas cujo comando contém o marcador e acrescenta a atual; eventos e chaves que não são nossos
ficam intactos; `remove` apaga apenas o que tem o marcador; JSON ilegível **não** é reescrito (erro
com mensagem, arquivo preservado). Nos dois módulos: o arquivo é inteiro nosso (nome fixo), então
instalar é reescrever o conteúdo com o marcador e `remove` é apagar o arquivo.

Estado reconciliado contra o disco (`Instalado | Desatualizado | Ausente`) comparando a linha
esperada com o que está no arquivo — é o que a seção `developer` dos Ajustes vai ler em T604.

### 3.5 `agents.json`

`$XDG_CONFIG_HOME/arapua/agents.json` (`04` §2.4), gravado pelo `install`/`remove`:

```json
{ "agents": [ { "agent": "claude", "path": null }, { "agent": "codex", "path": null },
              { "agent": "opencode", "path": null }, { "agent": "pi", "path": null } ] }
```

`path` é a pasta de config alternativa (`null` = padrão). Registro ilegível é descartado sem derrubar
o arquivo (mesma decodificação tolerante de `04` §5.8).

### 3.6 Chaves de configuração (lidas nesta fase, sem linha na UI)

| Chave | Default | Efeito |
|---|---|---|
| `agentPresenceBadgesEnabled` | `true` | desenha (ou não) marca/ponto de agente |
| `inAppNotificationsEnabled` | `true` | coleta notificação; desligado, nada é registrado |
| `muteNotificationsForActiveSurface` | `true` | silencia a superfície focada |
| `richAgentNotificationsEnabled` | `true` | desligado, o notify rico é tratado como presença pura |
| `notificationRetentionLimit` | `200` | teto por worktree (`0` = ilimitado) |

Chave desconhecida ou inválida cai no default sem derrubar o arquivo (parser atual). A tela que
edita essas chaves é T604.

### 3.7 Sidebar e atalho

- Seção **`ativas`** (hoisting global) acima das seções de repositório: linhas com agente
  `aguardando`/`erro` não reconhecido ou notificação não lida. A linha continua na seção do seu
  repositório com os mesmos badges (`02` §2.1) — **id de elemento distinto por seção** (§5).
- Sem chave de configuração para ligar/desligar a seção nesta fase (o menu Exibir de `02` §6 chega
  com a tela de Ajustes; anotado em §10).
- Atalho novo: `JumpToLatestUnread`, padrão `Ctrl+Alt+U` (registrado em `Shortcut::ALL`, capturável
  como os outros 17).

## 4. Arquitetura

```text
crates/
├── sessions/        osc: "7501" vira Evento::Status; nada mais muda (scanner já testado)
├── terminal/        passa a depender de sessions: `pump` alimenta o scanner com os mesmos bytes
│                    e guarda os eventos para o app (`take_eventos`)
├── core-state/      agente.rs (parser 3008/7501 + presença + liveness), notificacoes.rs
│                    (fontes, carrinho, retenção, lido/não lido, jump), Tab.agents, Event novos
├── persistence/     agentes.rs: agents.json + transformação dos arquivos de hook (JSON tolerante);
│                    caminhos: raiz de dados XDG (`hooks/`)
└── arapua/          ui/agent_badge.rs, ui/notifications.rs; Root: sinal→evento (vivo e dormente),
                     popover, seção ativas, sweep, relógio do carrinho; main: subcomando `agents`
```

Nenhuma crate de baixo conhece GPUI. A única inversão é `terminal → sessions` (§2).

### 4.1 `sessions::osc`

```rust
pub enum Evento {
    Titulo(String), Diretorio(String), Sino, Notificacao(String),
    Presenca(String),        // OSC 3008 — corpo cru
    Status(String),          // NOVO: OSC 7501 — corpo cru
    FimDeComando(String),
}
```

`"7501" => eventos.push(Evento::Status(corpo.to_owned()))` em `Scanner::concluir`. O scanner continua
sem interpretar payload: quem interpreta é o `core-state` (§4.3).

### 4.2 `terminal`

```rust
pub struct Terminal {
    session: Session,
    screen: Screen,
    clipboard: Option<String>,
    scanner: sessions::osc::Scanner,        // novo
    eventos: Vec<sessions::osc::Evento>,    // novo
}

pub fn pump(&mut self) -> bool {
    // antes de `screen.feed(&bytes)`:
    self.eventos.extend(self.scanner.alimentar(&bytes));
    ...
}

/// Drena o que o scanner viu (sino, OSC 9, 3008, 7501, 133). Título e cwd ficam com o emulador.
pub fn take_eventos(&mut self) -> Vec<sessions::osc::Evento>;
```

O app ignora `Titulo`/`Diretorio` neste canal: título continua vindo do emulador (`screen.title()`) e
cwd ainda não é usado. Nada muda no desenho da grade.

### 4.3 `core-state`

```rust
// agente.rs
pub enum Presenca { Ocioso, Trabalhando, Aguardando, Erro, Compactando }
pub struct Agente { pub id: String, pub estado: Presenca, pub pids: Vec<u32>,
                     pub origem: Origem, pub reconhecido: bool }
pub enum Origem { Osc3008, Osc7501 }

pub enum Sinal {
    Presenca { agente: String, evento: EventoDePresenca, pid: Option<u32>, fim: bool },
    Notificacao { titulo: String, corpo: String },
}
pub fn interpretar_3008(corpo: &str) -> Option<Sinal>;      // aplica as regras de §3.1
pub fn interpretar_7501(corpo: &str) -> Option<Presenca>;   // §3.2
pub fn aplicar(agentes: &mut Vec<Agente>, sinal: &Sinal);   // transições + error pegajoso
pub fn varrer(agentes: &mut Vec<Agente>, vivo: impl Fn(u32) -> bool);   // liveness, FR-029
fn base64(texto: &str) -> Option<Vec<u8>>;                  // decodificador padrão, testado

// notificacoes.rs
pub enum Fonte { Sino, Osc9, Rico, Presenca }
pub struct Notificacao { pub id: u64, pub tab: TabId, pub worktree: Option<WorktreeId>,
                         pub titulo: String, pub corpo: String, pub quando: Instant,
                         pub lida: bool, pub fonte: Fonte }
pub struct Notificacoes { itens: Vec<Notificacao>, pendentes: Vec<Pendente>, limite: Option<usize> }
impl Notificacoes {
    pub fn inserir(&mut self, notificacao: Notificacao);      // poda a worktree pelo limite
    pub fn segurar_osc9(&mut self, tab: TabId, texto: String, agora: Instant);
    pub fn ricas(&mut self, ...) -> Vec<Notificacao>;         // cancela o pendente da superfície
    pub fn vencidas(&mut self, agora: Instant) -> Vec<Notificacao>;
    pub fn proximo_vencimento(&self) -> Option<Instant>;
    pub fn ultima_nao_lida(&self) -> Option<&Notificacao>;
    pub fn marcar_lidas(&mut self, worktree: Option<WorktreeId>) -> usize;
    pub fn remover(&mut self, id: u64);
    pub fn nao_lidas(&self, worktree: WorktreeId) -> usize;
}
```

Eventos novos (`Event`), todos puros:

| Evento | Efeito |
|---|---|
| `SinalDeAgente { tab, sinal }` | aplica presença/notify rico na aba (`error` pegajoso, `reconhecido` limpo, remove no `end`) |
| `StatusDePrograma { tab, presenca }` | registro de id vazio; notifica em `done`/`blocked`/`error` respeitando 3 s |
| `AvisoDeComando { tab }` | `OSC 133`: encerra o registro `working`/`blocked` do `7501` |
| `AgentesVivos { vivos: Vec<u32> }` | sweep de liveness sobre todas as abas (ativas e guardadas) |
| `Notificar { tab, titulo, corpo, fonte, agora }` | entrada direta (BEL, presença) |
| `Osc9 { tab, texto, agora }` / `NotificacaoRica { tab, titulo, corpo, agora }` | carrinho de 0,5 s |
| `LiberarPendentes { agora }` | o que venceu vira notificação |
| `MarcarNotificacoesLidas { worktree: Option<WorktreeId> }` | zera não lidas (todas ou de uma worktree) |
| `RemoverNotificacao(u64)` | tira do histórico |
| `IrParaNaoLida` | seleciona worktree/aba da não lida mais recente; superfície morta → `last_error` e seleção intacta |

`SelectTab`/`SelectWorktree` passam a marcar `reconhecido` (FR-026: foco explícito reconhece).
`CloseTab`/`DeleteWorktree`/`RemoveRepository`/`ClosePane` varrem as notificações daquela superfície
ou worktree. `Tab.agents` entra no `state.json` com `serde(default)` (a forma do disco continua
compatível; `schemaVersion` não muda).

### 4.4 `persistence`

```rust
// caminhos.rs: XDG_DATA_HOME, absoluto, com fallback ~/.local/share
pub struct Bases { pub config, pub estado, pub dados: PathBuf }
pub fn dados(nome: &str) -> Option<PathBuf>;    // $XDG_DATA_HOME/arapua/<nome>

// agentes.rs — nada de GPUI, nada de socket
pub struct Integracao { pub agent: String, pub path: Option<PathBuf> }
pub fn carregar_agents_json(...) -> Vec<Integracao>;
pub fn salvar_agents_json(...) -> io::Result<()>;

pub struct Alvo { pub evento: &'static str, pub agente: &'static str, pub nosso_evento: &'static str,
                  pub notifica: bool }
/// Texto do arquivo → texto novo, idempotente e podável. `Err` = não mexe no arquivo.
pub fn instalar_hooks(atual: &str, raiz: &str, alvos: &[Alvo]) -> Result<String, ErroDeHook>;
pub fn remover_hooks(atual: &str) -> Result<String, ErroDeHook>;
pub fn estado_dos_hooks(atual: &str, raiz: &str, alvos: &[Alvo]) -> EstadoDeHook; // Instalado/Desatualizado/Ausente
```

`instalar_hooks` percorre `hooks.<evento>[]` como `serde_json::Value`, remove grupos/handlers com o
marcador e insere o nosso no grupo de `matcher` vazio (criando o grupo quando não existe). Chaves
fora de `hooks` são preservadas; a ordem das chaves pode ser reordenada (`serde_json::Map` ordena) —
inofensivo para os dois arquivos.

### 4.5 `arapua/src` — o que muda

| Arquivo | Mudança |
|---|---|
| `ui/agent_badge.rs` (novo) | `marca(palette, &Agente)` (chip 14 px com a inicial, cor por estado, tooltip "claude · aguardando você"), `ponto(palette, Presenca)`, `pilha(palette, &[Agente])` (até 3 sobrepostos) |
| `ui/notifications.rs` (novo) | `ponto(palette, unread)` e `popover(palette, itens, ações)` no formato de `ui/menu.rs` |
| `ui/sidebar.rs` | `row()` recebe o **id do elemento** (o `key` numérico vira id fixo e colidiria entre a seção `ativas` e a do repositório); ações da linha ganham os badges e o ponto |
| `ui/tab.rs` | ganha `badge: Option<AnyElement>` antes do `×` |
| `app.rs` | `pump_terminals`/`drain_watchers` chamam `Root::sinal(tab, evento)`; seção `ativas`; popover com hover (150 ms para abrir, 400 ms para fechar); `liberar_notificacoes(agora)` no laço de 8 ms; sweep de boot na thread + tick de 30 s; `JumpToLatestUnread` |
| `settings.rs` | cinco chaves de §3.6 (ida e volta + limites) |
| `keymap.rs` | `Shortcut::JumpToLatestUnread`, padrão `Ctrl+Alt+U` |
| `main.rs` | `argv[1] == "agents"` → `agente::instalador::cli(&args)` antes do `Application` |
| `agente/instalador.rs` (novo, sem GPUI) | mapeamento agente→arquivo→eventos, escrita do script e do `agents.json`, texto de saída do CLI |

`Root::sinal` é a **única** tradução `sessions::Evento` → `core_state::Event`, usada pelos dois canais
(vivo e dormente), então aba hibernada e aba visível se comportam igual.

### 4.6 CLI `arapua agents`

| Comando | Saída |
|---|---|
| `arapua agents list` | TSV `agente<TAB>estado<TAB>arquivo` (`instalado`/`desatualizado`/`ausente`) |
| `arapua agents install [claude\|codex\|opencode\|pi\|todos]` | instala (padrão `todos`), reescreve o script e o `agents.json` |
| `arapua agents remove [claude\|codex\|opencode\|pi\|todos]` | remove só o que é nosso (comando com marcador, ou o módulo nosso) |

Não abre janela e não fala com o socket: é arquivo local, como `arapua socket`. Erro (arquivo
ilegível, JSON inválido) sai com código 1 e mensagem, sem tocar no arquivo.

## 5. Superfície

```text
SIDEBAR
ativas                      ← hoisting: precisa de você (agente aguardando/erro ou não lida)
  ▸ api · feature/x   [◗◗]  ●     ← pilha de agentes (até 3) + ponto laranja
repo
  ▸ api · feature/x   [◗◗]  ●     ← mesma linha na seção do repo (id de elemento diferente)
     claude · aguardando você    ← tooltip do badge

ABA
[claude ◗] título do terminal · ×   ← marca + estado antes do fechar

POPOVER (ponto de não lida)
┌ notificações · 3 não lidas ───────────────┐
│ ● claude   precisa de permissão   2 min  │
│ ○ test     falhou                5 min  │
│ marcar todas como lidas                  │
└──────────────────────────────────────────┘
```

- Cor por estado (só `theme`): trabalhando `accent`, aguardando `warning`, erro `danger`, ocioso
  `text_muted`, compactando `accent` esmaecido. Sem pulso/shimmer nesta fase (`02` §10 pede
  "reduzir movimento"; ficar sem animação já atende).
- `agentPresenceBadgesEnabled=false` esconde marca e ponto de agente; seção `ativas` e notificações
  continuam (o estado continua sendo rastreado).
- Para screenshot: `ARAPUA_UI_DEMO_AGENTES=1` semeia três agentes (trabalhando/aguardando/erro) e
  duas notificações não lidas, junto dos demos que já existem.

## 6. Fluxo de um sinal

```text
hook (SessionStart/Notification/Stop)
  └─ arapua-hook.sh: ps -o tty= -p $PPID → printf '\033]3008;start=claude-code;event=awaiting_input;pid=4242\033\\' > /dev/pts/3
       └─ PTY → terminal::pump: scanner (sessions::osc) vê Presenca("start=claude-code;event=awaiting_input;pid=4242")
            └─ Root::sinal → core_state::agente::interpretar_3008 → Event::SinalDeAgente
                 └─ update: badge aguardando + linha na seção ativas + notificação (dedup do OSC 9)
                      └─ save no quit flush (Tab.agents no state.json)
```

Aba hibernada: mesmo caminho, com `sessions::Watcher` no lugar do `pump`
(`Root::drain_watchers` → o mesmo `Root::sinal`).

## 7. Testes

Todos em crate sem GPUI (o `make coverage-check` conta `core-state`, `sessions`, `terminal`,
`persistence`; `crates/arapua` fica fora e o que é regra desce para essas crates).

| Crate | Testes |
|---|---|
| `sessions` | `osc`: `3008` vira `Presenca` e `7501` vira `Status`; sequência acima do teto não engole a próxima (já coberto, estender para os dois códigos) |
| `terminal` | `pump` com PTY real: `printf '\033]3008;start=claude-code;event=busy\033\\'` chega em `take_eventos`; `7501` idem; `OSC 9` e BEL continuam chegando; título continua só pelo emulador (sem evento duplicado no app) |
| `core-state` | `agente`: cada forma de `3008` (§3.1), `event`/`kind` repetido invalida, agente com id longo/não imprimível descartado, `end` remove, base64 válido/inválido, truncamento 160/1000, `7501` completo e desconhecido, transições (busy→awaiting→idle), `error` pegajoso e limpo por `busy`/`session_start`/foco, `133` encerra `working`, liveness (todos mortos remove, um vivo mantém, sem pid nunca é varrido), restaurar descarta agente inválido, `Tab.agents` ida e volta no JSON |
| `core-state` | `notificacoes`: carrinho (rico chega → OSC 9 descartado; OSC 9 dispara aos 0,5 s; após rico, OSC 9 suprimido por 0,5 s), ConEmu não é notificação, sanitização e limites, retenção 100/ilimitado por worktree e isolamento entre worktrees, lido/não lido e contagem, `ultima_nao_lida` e `IrParaNaoLida` com aba morta (erro, seleção intacta), fechar aba remove as notificações dela |
| `persistence` | `agentes`: `agents.json` ida e volta, registro ilegível descartado; `hooks`: instalar em arquivo vazio, instalar **duas vezes** é idempotente, preserva hook de terceiro, poda duplicata antiga, `remove` apaga só o nosso, JSON inválido → erro sem escrever, `estado_dos_hooks` nos três estados, `Bases::dados` com e sem `XDG_DATA_HOME` |
| `arapua` (instalador) | os quatro `Alvo` geram o comando esperado (`claude`/`codex` → `sh` com marcador; `opencode`/`pi` → módulo com `OSC 3008` e gate `ARAPUA_SURFACE_ID`); `apagar` remove o módulo e não o diretório; caminho do OpenCode escolhe `plugin/`/`plugins/` pelo que existe |
| `arapua` | `Settings`: cinco chaves de §3.6 (default, ida e volta, valor inválido cai no default, `notificationRetentionLimit` 0 = ilimitado); comando gerado para o hook contém o marcador e o script em `$XDG_DATA_HOME`; `presenca_por_estado` (função pura do badge → cor) |

Verificação manual (com screenshot): `ARAPUA_UI_DEMO_AGENTES=1 make dev` para badge, seção `ativas` e
popover; `arapua agents install` seguido do agente real numa aba (`claude`, `codex`, `opencode`, `pi`)
para ver o badge alternar e a notificação chegar; `arapua agents list` antes e depois; matar o agente
com `kill -9` e ver o badge sumir no tick; `ARAPUA_UI_DEMO_HIBERNATE=1` para confirmar que a aba
dormente ainda notifica.

## 8. Commits

| # | Commit | Conteúdo |
|---|---|---|
| 1 | `feat(sessions)` | `7501` no scanner; `terminal` passa a alimentar o scanner no `pump` e expõe `take_eventos`; testes |
| 2 | `feat(core-state)` | `agente.rs` (parser 3008/7501, presença, ack, liveness, base64), `Tab.agents`, eventos de sinal e sweep; testes |
| 3 | `feat(arapua)` | `ui/agent_badge`, marca na aba e na linha, seção `ativas`, `Root::sinal` nos dois canais, sweep de boot e tick de 30 s, demo `ARAPUA_UI_DEMO_AGENTES` |
| 4 | `feat(core-state)` | `notificacoes.rs` (fontes, carrinho 0,5 s, retenção, lido/não lido, jump), eventos novos; testes |
| 5 | `feat(arapua)` | ponto de não lida, popover, `Ctrl+Alt+U`, silenciamento da superfície focada, relógio do carrinho no laço |
| 6 | `feat(persistence)` | `agentes.rs` (transformação dos arquivos de hook, `agents.json`), `Bases::dados`; testes |
| 7 | `feat(arapua)` | script do hook, plugin do OpenCode, extensão do Pi, `arapua agents list/install/remove` no `main.rs` |
| 8 | `feat(arapua)` | cinco chaves de configuração e aplicação no despacho dos sinais |
| 9 | `docs` | este plano, `tasks.md`, `tests.md`, `AGENTS.md` (dependência `terminal → sessions`, `agents.json`, CLI `agents`), `03` §5/§6, `04` §1.1/§2.4, `docs/dev.md` (instalar hook, demo) |

Cada commit fecha com `make check` verde.

## 8.1 Estado da entrega e desvios

Feito: T501–T504. `make check` verde (306 testes) e `make coverage-check` em 87%. Os quatro agentes
instalam de verdade (`arapua agents install`), o script emite presença e notify rico com base64
conferido num PTY de mentira (`script -qec`), e a demo `ARAPUA_UI_DEMO_AGENTES=1` abre com badge,
seção `ativas` e popover. O que mudou em relação ao plano:

| Plano | O que de fato ficou | Por quê |
|---|---|---|
| Commits 1–9 separados | commits por crate/assunto (§8), alguns juntos | o `silenciar` atravessa `core-state` e `app`: separar deixaria um commit sem compilar |
| `Sinal` como payload de `Event::SinalDeAgente` | `Event::PresencaDeAgente` com os campos abertos (`agente`, `evento`, `pid`, `fim`) | o notify rico precisa do mesmo `agora`/`silenciar` da notificação; campo explícito evita invariante escondida |
| Presença de `3008` também notifica (`03` §6.1) | notificação vem de BEL, `OSC 9`, notify rico e `7501` | o hook manda os dois sinais no mesmo evento: notificar na presença duplicaria a mensagem |
| Silenciamento decidido só no `Root` | `Root` calcula e manda `silenciar: bool` no evento | sobra a regra pura em `core-state` (com teste), sem a crate de domínio conhecer foco de tela |
| Abrir item do popover sem evento próprio | `Event::AbrirNotificacao(u64)` | `IrParaNaoLida` só serve para a mais recente; o clique precisa da escolhida |
| Hover abre o popover | clique alterna (o cartão flutua fora da linha) | com o cartão ancorado à esquerda, o hover fecharia antes do mouse chegar nele |
| Marca com asset por agente | **feito**: `agent-claude/codex/opencode/pi.svg` (simple-icons + lobe-icons), usados na lista e no chip do badge | primeiro ficou a inicial; com os SVGs embutidos o chip passou a mostrar a marca |
| `Ctrl+Alt+U` para jump-to-unread | igual | Wayland não reporta `Shift` no chord (`AGENTS.md`) |
| `notificationRetentionLimit` com `0` ilimitado | igual | `RETENCAO_OPCOES` valida o valor; fora da lista cai em 200 |

## 9. Desvios em relação à spec (registrados para não virarem dívida silenciosa)

| Spec | Aqui | Por quê |
|---|---|---|
| Marca do agente com asset próprio por agente (`02` §5.5) | chip com a inicial | Não há assets de marca no repo; o estado é o que carrega informação |
| `⇧⌘U` = `Ctrl+Shift+U` para jump-to-unread | `Ctrl+Alt+U` | O Wayland não reporta `Shift` no chord (mesmo motivo que fez copiar aceitar `Ctrl+C`) |
| Notificações com retenção persistida | memória do processo | `04` §2.3 só persiste agentes; retenção por worktree vale dentro da sessão |
| Card inferior de instalação/atualização de agentes (`02` §2.5) | só `arapua agents list` | A tela de Ajustes (e o card) é T604; o estado já é reconciliado contra o disco |
| `OSC 7501` com identidade de agente | id vazio (ponto de estado) | O protocolo não manda agente |
| Notificação de sistema, som, "mover notificado ao topo" | fora | Chaves existem com default; consomem a mesma fonte de notificação quando entrarem |

## 10. Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Hook do Codex exige confiança (`/hooks`) e `hooks` habilitado | `arapua agents list` mostra `instalado` só depois de o config contar; a doc diz que o Codex pede confiança na primeira vez |
| OpenCode V1 × V2 (`plugin/` × `plugins/`) e API de evento mudando | O instalador usa o diretório que já existe e o módulo filtra por `event.type`; se a versão instalada não carregar, `agents list` continua `instalado` e a doc manda conferir o caminho |
| Pi/OpenCode escrevem `OSC` em stdout (a TUI captura?) | É o mesmo escape inerte que os hooks usam; o gate `ARAPUA_SURFACE_ID` evita escrever fora da superfície do app |
| Hook escrevendo em stdout (badge nunca acende) | O script resolve o tty do pai; teste manual com `claude` real faz parte do aceite |
| `ps`/`awk`/`base64` variando entre distros | `LC_ALL=C`, `set -f`, sem `jq`/`python`; falha do hook é silenciosa (nunca bloqueia o agente) |
| Sinais não autenticados (badge espúrio) | Texto sanitizado e truncado; pior caso é badge/notificação falsa, como na spec |
| PID reaproveitado depois do reboot | O sweep roda no boot **antes** de pintar; presença restaurada é confirmada contra `/proc` |
| Presença por SSH (sem `pid`) vira badge fantasma | Nunca é varrida (por desenho); `session_end` do hook limpa |
| `terminal → sessions`: inversão de camada | Registrada no `AGENTS.md`; `sessions` não tem dependências, então não há ciclo nem peso |
| Id de elemento repetido na seção `ativas` | `ui::sidebar::row` passa a receber o id do elemento (seção entra no id) |
| Tick de 30 s lendo `/proc` na thread de UI | Só para registros com `pid` (poucos `stat`); o boot, que é o pior caso, roda numa thread |
| `state.json` com agente gravado por versão antiga | Campo é aditivo e tolerante (`serde(default)`); versão futura continua somente leitura |
| Popover com hover piscando | Abre em 150 ms, fecha 400 ms depois de sair; o clique sempre alterna |

## 11. Fora desta fase

- O resto da T604: seções `geral`/`notificações`/`worktrees` da spec, grade de capacidades por
  agente e pastas de config customizadas na tela.
- Notificação de sistema (D-Bus/`notify-send`), som, "mover worktree notificado ao topo", contador na
  bandeja/hotkey global — fase 8.
- Inspetor de notificações completo (filtros, agrupamento por worktree, escopo) — T602.
- Os outros 7 agentes (Copilot, Grok, Hermes, Kimi, Kiro, Antigravity, Oh My Pi), pastas
  customizadas e a grade de capacidades (`03` §5.1) — depois, com o mesmo instalador (cada agente é
  uma linha na tabela de §3.4: JSON com hooks, ou módulo nosso).
- Skills `arapua-cli`/`arapua-deeplinks` nos agentes (FR-043) — junto do instalador na T604.
- Rótulos de acessibilidade e animação de shimmer (`02` §10) — fase 8.
