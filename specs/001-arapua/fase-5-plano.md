# Fase 5 — Controle externo: plano de implementação

**Tarefas**: T401–T403 de [tasks.md](tasks.md) | **Contratos**: [03 §10](03-funcionalidades.md),
[04 §4](04-dados-persistencia-e-ambientes.md), [05 §7](05-integracoes-e-protocolos.md) |
**Spec**: FR-041, FR-042, História 5

Entrega num PR só, com os commits por assunto listados em §9.

## 1. O que a fase entrega

| História | Aceite |
|---|---|
| 5.1 | `arapua tab new --input "make test"` roda dentro de uma aba e a aba nova nasce no **worktree daquela sessão** (contexto por `ARAPUA_*`); stdout é o id da aba nova |
| 5.2 | `arapua://worktree/<caminho>/delete` aberto de fora (navegador) com a política padrão `cliOnly` **pede confirmação** em diálogo em vez de apagar |
| 5.3 | `--timeout 0` espera indefinidamente; em qualquer caso o CLI só desiste **depois** do orçamento do app (+5 s), nunca antes |

Fora das três tarefas, mas necessário para que elas funcionem: as sessões passam a receber as
variáveis `ARAPUA_*` (04 §4.1) — a fase 4 deixou isso explicitamente para cá, porque sem elas o
"contexto por env var" não existe.

## 2. Decisões

| Assunto | Decisão | Por quê |
|---|---|---|
| Binário do CLI | **Um binário só**: `main()` despacha por `argv[1]` — subcomando ou URL `arapua://` vira modo CLI (sem tocar no GPUI) e sai; sem argumento abre a janela | O workspace já tem o bin `arapua`; um segundo bin com o mesmo nome nem compila no mesmo `target/debug`. Um binário dispensa Makefile, PATH e instalação, e `arapua` dentro da aba já é o CLI |
| Id público de worktree | **o caminho percent-encoded** (`/home/ana/api` → `%2Fhome%2Fana%2Fapi`) | É o que o `04` §3 já diz, e é estável entre execuções — o `WorktreeId` numérico é do processo e morreria com o app |
| Id público de aba/painel | número decimal (`TabId`/`PaneId` são `u64` persistidos no `state.json`) | O original usa UUID; aqui não existe UUID (`01` §3). Desvio registrado em §9.2 |
| Diretório do socket | `$XDG_RUNTIME_DIR/arapua/`; fallback `/tmp/arapua-<uid>` (uid de `metadata("/proc/self").uid()`, sem `libc`) | Já é `0700` do sistema, some no logout e não precisa de uid no caso normal. O `05` §7.1 manda `/tmp`; o runtime dir é a mesma ideia com menos superfície |
| JSON do fio | `serde_json` no `crates/control` | O protocolo é contrato público (`05` §12, item 7) e terceiros podem falar nele: parser à mão só criaria borda de escape e profundidade. Já está no `Cargo.lock` |
| Escopo do CLI (T402) | `open`, `tab`, `pane`, `socket` | T402 ao pé da letra. `worktree`/`repo`/`settings` só quando a criação assíncrona de worktree (ACK adiado) entrar no escopo — ver §11 |
| Escopo do deeplink (T403) | o mesmo conjunto **+** `worktree/<id>/select|archive|unarchive|pin|unpin|delete` e `settings` | Os eventos já existem (`T106`, `T253`); sem eles o cenário 2 da História 5 não teria como ser demonstrado |
| ACK | imediato, depois de o evento ser aplicado | Nenhuma operação desta fase é assíncrona. O watchdog de 180 s do app só serve para ACK adiado (`worktree-new`), que fica fora (§11) |
| Política | chave `automatedActionPolicy` em `config.json` (`cliOnly` padrão), **sem** linha na tela de Configurações | A seção de Ajustes é da fase 7 (T604); a chave é contrato (`04` §4) e já nasce com o default certo |
| Parser de argv | à mão, dentro de `crates/control` | 4 subcomandos e 8 flags não justificam `clap` (regra "não adicionar dependência") |

## 3. Contratos desta fase

### 3.1 Socket

| Item | Valor |
|---|---|
| Diretório | `$XDG_RUNTIME_DIR/arapua/` → `/tmp/arapua-<uid>/`, criado com `0700` |
| Arquivo | `pid-<pid do app>` (um socket por instância) |
| Limite | `sun_path` (108) − 2 de margem: caminho acima disso **desliga** o socket com `warn`, o app segue sem controle externo |
| Limpeza | no boot, todo `pid-<n>` cujo `/proc/<n>` não existe é removido; o `Drop` do servidor remove o próprio arquivo |
| Dono escolhido pelo CLI | `$ARAPUA_SOCKET_PATH` → `--socket <caminho>` → o `pid-*` **mais recente** (mtime) que aceita `connect` |
| Sem instância | `open` (e URL) lançam o app (`current_exe()`), o resto sai com erro 1 e a mensagem "nenhuma instância do arapua rodando" |
| Framing | uma linha JSON por conexão: pedido → resposta → fecha. Linha acima de 64 KiB ou conexão ociosa acima de 5 s é descartada |

```jsonc
// pedido (socket)
{ "deeplink": "arapua://worktree/%2Fhome%2Fana%2Fapi/tab/new?input=ls" }
{ "query": "tabs", "params": { "worktree": "%2Fhome%2Fana%2Fapi" } }

// resposta (mesma conexão)
{ "ok": true, "id": 7 }
{ "ok": true, "tabs": [ { "id": 3, "pane": 1, "focused": true, "title": "bash" } ] }
{ "ok": false, "error": "aba 9 não existe" }
```

Recursos de *query* desta fase (subconjunto do `05` §7.2): `worktrees` (id = caminho
percent-encoded, `status` `main|pinned|archived|unpinned`, `focused`), `tabs` (params
`worktree` opcional; `id`, `pane`, `focused`, `title`) e `panes` (id, `focused`, `tabs`).
Chave desconhecida é ignorada; recurso desconhecido é erro com mensagem (nunca silêncio).

### 3.2 Timeouts

| Lado | Orçamento |
|---|---|
| CLI | `--timeout <s>`, padrão 180, `0` = sem timeout; a leitura do socket usa **timeout + 5 s** |
| App | leitura do pedido: 5 s. Resposta: imediata (adquirida no laço de 8 ms) |

### 3.3 Política de ações automatizadas

`automatedActionPolicy`: `cliOnly` (padrão) | `never` | `always`. Só `ApagarWorktree` é
**sensível** (destrói dados fora do app); fechar aba/painel não é (a sessão do `zmx` continua).

| Política | origem `cli` | origem `deeplink` |
|---|---|---|
| `cliOnly` | executa | sensível → **diálogo**; resto executa |
| `never` | sensível → **diálogo** | sensível → **diálogo** |
| `always` | executa | executa |

A origem **não vem do fio**: é decidida por quem recebe o pedido — conexão no socket é `cli`,
`argv[1] == arapua://…` é `deeplink`. As duas desembocam no mesmo `Root::executar`.

O diálogo é o `Overlay::Dialog` que já existe (`ask_delete`), com timeout: sem resposta em 180 s
o pedido morre, como qualquer outro ACK não concluído.

## 4. Arquitetura

```text
crates/
├── control/          novo: protocolo, socket, servidor, cliente/CLI, parser de deeplink, política
├── arapua/           main: despacho por argv; Root: servidor, drenagem, Pedido→Event, env das sessões
│                     settings: automatedActionPolicy
├── terminal/         spawn_with passa env para a PTY
└── core-state/       intocado (nenhum evento novo)
Makefile              .desktop com %u + MimeType + xdg-mime default
```

Regra mantida: **`control` não conhece GPUI e não conhece `core-state`** — ele fala `Pedido`,
`Resposta` e `Politica`; a tradução para `Event` mora em `crates/arapua/src/app.rs`.

### 4.1 `crates/control`

```rust
// socket.rs
pub fn diretorio() -> Option<PathBuf>;          // XDG_RUNTIME_DIR/arapua → /tmp/arapua-<uid>
pub fn caminho(pid: u32) -> Option<PathBuf>;    // None quando passa do limite de sun_path
pub fn limpar_mortos(dir: &Path);

// proto.rs — pedido, resposta, consultas
pub enum Pedido { Consulta(Consulta), Acao { acao: Acao, origem: Origem } }
pub enum Origem { Cli, Deeplink }
pub enum Acao {
    AbrirJanela { worktree: Option<PathBuf> },
    NovaAba { alvo: Option<u64>, titulo: Option<String>, entrada: Option<String>, fundo: bool },
    FocarAba(u64), FecharAba(u64), RenomearAba { aba: u64, titulo: String },
    EnviarTexto { aba: u64, texto: String },
    DividirPainel { painel: u64, eixo: Eixo }, FocarPainel(u64), FecharPainel(u64),
    SelecionarWorktree(PathBuf), ArquivarWorktree { caminho: PathBuf, arquivada: bool },
    FixarWorktree(PathBuf), ApagarWorktree(PathBuf),
    AbrirConfiguracoes { secao: Option<String> },
}
pub enum Resposta { Ok { id: Option<u64> }, Consulta(…), Erro(String) }

// servidor.rs
pub struct Servidor { /* listener + thread + canal */ }
impl Servidor {
    pub fn iniciar() -> Result<Self, Erro>;
    pub fn caminho(&self) -> &Path;
    pub fn receber(&self) -> Option<Pendente>;   // try_recv, chamado pelo laço de 8 ms
}
pub struct Pendente { pub pedido: Pedido, pub responder: SyncSender<Resposta> }

// deeplink.rs
pub fn parse(url: &str) -> Result<Acao, Erro>;   // + percent-decode de ids

// cli.rs
pub enum Saida { Codigo(i32), AbrirApp { url: Option<String> } }
pub fn executar(argv: &[String]) -> Saida;       // imprime em stdout, devolve o que fazer
pub fn e_comando(argv: &[String]) -> bool;       // usado pelo main

// politica.rs
pub enum Politica { CliOnly, Never, Always }
pub fn decidir(politica: Politica, origem: Origem, acao: &Acao) -> Permissao;
pub enum Permissao { Executa, Confirma, Recusa }
```

O servidor aceita conexão numa thread e delega cada conexão a outra (uma linha por conexão). O
`SyncSender<Resposta>` deixa a app responder de dentro do laço da UI sem bloquear; a thread da
conexão espera 185 s e fecha. `Drop` do `Servidor` remove o arquivo do socket.

### 4.2 `main.rs`: despacho por argv

```rust
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if control::cli::e_comando(&args) {
        match control::cli::executar(&args) {
            Saida::Codigo(codigo) => std::process::exit(codigo),
            Saida::AbrirApp { url } => app::abrir_janela(url),  // spawn do current_exe, com a URL
        }
    }
    gpui::Application::new().with_assets(app::assets()).run(app::open);
}
```

- `tab`/`pane`/`socket` **sempre** entram no modo CLI (sem instância, erro 1).
- `open` e `arapua://…` tentam o socket; sem instância, abrem a janela (é o que faz o clique no
  navegador funcionar com o app fechado).
- URL passada ao app novo chega por `argv`; `Root::new` guarda `pending_deeplink` e o despacha no
  fim do boot (depois do `Event::Restore`/`routes.json`, quando já existe painel para receber aba).

### 4.3 `Root`: receber e executar

```rust
// campos novos
control: Option<control::Servidor>,
window: Option<gpui::AnyWindowHandle>,   // para `open` ativar a janela
pending_deeplink: Option<String>,

// no laço de 8 ms, junto de `pump_terminals`:
self.atender_controle(cx);
```

`atender_controle` drena `Servidor::receber()`, chama `executar(pedido)` e responde pelo canal.
`executar` é a única tradução `Acao` → `core_state::Event`:

| Ação | O que acontece |
|---|---|
| `AbrirJanela` | seleciona a worktree (se dada) e `AnyWindowHandle::update(… window.activate_window())` |
| `NovaAba` | resolve o painel: `alvo` (painel ou aba) → `$ARAPUA_TAB_ID` → foco; se for de outra worktree, `SelectWorktree` antes; `NewTab` → lê `pane.selected` → `SetTabTitle`/`EnviarTexto` |
| `FocarAba` / `FecharAba` / `RenomearAba` | `SelectTab` / `CloseTab` / `SetTabTitle` |
| `EnviarTexto` | `terminal_for(aba)` (acorda hibernada) → `paste(texto)` + `\r` |
| `DividirPainel` | `SplitPane(painel, eixo)` → id da aba nova por `pane.selected` |
| `FocarPainel` / `FecharPainel` | `FocusPane` / `CloseTab` da aba selecionada do painel |
| `SelecionarWorktree` / `Fixar` / `Arquivar` | `SelectWorktree` / `TogglePin` / `SetArchived` |
| `ApagarWorktree` | passa antes por `decidir(...)`: `Confirma` chama `ask_delete`, senão `DeleteWorktree` |
| `AbrirConfiguracoes` | `open_settings` e `Overlay::Settings { section }` (seção desconhecida → general) |

`fundo: true` devolve o foco e a aba selecionada ao que estavam depois do `NewTab`.

Nada disso cria evento novo em `core-state`; ids novos saem de `pane.selected` (como hoje o app já
descobre a aba que acabou de nascer).

### 4.4 Variáveis de ambiente nas sessões

`terminal::Terminal::spawn_with` e `Session::spawn_with` ganham `envs: &[(&str, &str)]`
(`CommandBuilder::env`), preenchidas por `Root::terminal_for`:

| Variável | Valor |
|---|---|
| `ARAPUA_REPO_ID` | caminho do repositório, percent-encoded |
| `ARAPUA_WORKTREE_ID` | caminho da worktree, percent-encoded |
| `ARAPUA_WORKTREE_PATH` | caminho da worktree |
| `ARAPUA_ROOT_PATH` | raiz do repositório |
| `ARAPUA_TAB_ID`, `ARAPUA_SURFACE_ID` | o número da aba (aqui aba **é** a superfície) |
| `ARAPUA_SOCKET_PATH` | caminho do socket do app (só quando ele existe) |
| `ARAPUA_CLI_PATH` | `std::env::current_exe()` |

Não entra nesta fase: `ARAPUA_SCRIPT_*` (não há scripts), `ARAPUA_FILE_PATH`, `ARAPUA_EXIT`, e o
prefixo de `PATH` do `04` §4.4 — com binário único não existe "diretório do CLI" para prefixar
(§9.2). `ZMX_DIR` continua sem ser imposto (herdado da fase 4).

## 5. Superfície do CLI

| Comando | Flags | Saída |
|---|---|---|
| `arapua open` | `--worktree <id>` | nada (ativa a janela) |
| `arapua socket` | — | caminho do socket |
| `arapua tab list` | `-f/--focused`, `--worktree <id>` | TSV `id<TAB>focused<TAB>title` |
| `arapua tab new` | `-i/--input`, `--title`, `-p/--pane <painel\|aba>`, `--background`, `--worktree <id>` | id da aba nova |
| `arapua tab focus <id>` | — | nada |
| `arapua tab close <id>` | — | nada |
| `arapua tab rename <id>` | `--title <t>` | nada |
| `arapua tab send <id>` | `-i/--input <texto>` (digita e dá Enter) | nada |
| `arapua pane list` | `-f/--focused`, `--worktree <id>` | TSV `id<TAB>focused<TAB>abas` |
| `arapua pane focus` | `-p <id>` **ou** `-d next\|prev\|left\|right\|up\|down` | nada |
| `arapua pane split` | `-p <painel>`, `-d h\|v`, `-i/--input` | id da aba nova |
| `arapua pane close` | `-p <id>` | nada |
| globais | `--timeout <s>`, `--socket <caminho>` | — |
| `arapua surface …` | grupo inteiro | imprime a substituição (`tab`/`pane`) e sai com 2 |

- Sem `<id>`/`-p`, o alvo vem do contexto: `$ARAPUA_TAB_ID` → aba focada (query). Aba sem
  worktree: `NovaAba` aceita aba de outra worktree e troca a seleção antes (cenário 5.1).
- `-d` é **ordem de leitura**, não geometria: `next`/`right`/`down` → `CycleFocus(Next)`,
  `prev`/`left`/`up` → `CycleFocus(Previous)` — é o que o app tem (`Direction::Next|Previous`).
- `--id` na criação fica de fora: o id novo já sai em stdout, e um id escolhido por fora colidiria
  com o contador do `state.json`.

## 6. Deeplinks

`arapua://<rota>`. Rotas desta fase:

| Rota | Ação |
|---|---|
| `open` | `AbrirJanela` |
| `settings[/<seção>]` | `AbrirConfiguracoes` |
| `worktree/<caminho>/select\|archive\|unarchive\|pin\|unpin\|delete` | ações de worktree |
| `worktree/<caminho>/tab/new?input=&title=&pane=&background=true` | `NovaAba` |
| `worktree/<caminho>/tab/<id>/focus\|send?input=&rename?title=&close` | ações de aba |
| `worktree/<caminho>/pane/<id>/focus\|close`, `…/pane/split?direction=h\|v&input=` | ações de painel |

- `<caminho>` e valores em query vão percent-encoded (`/` inclusive); rota ou parâmetro inválido
  devolve erro com mensagem, nunca é descartado em silêncio (FR-042).
- `?background=true` e `?timeout=<s>` são lidos da query, como no `05` §7.2.
- `help`, `activate`, `repo/*`, `worktree/…/script/*`, `surface/*`: fora desta fase.

Registro no sistema (`make desktop`, que o `make release` já chama):

```
Exec=<target/release/arapua> %u
MimeType=x-scheme-handler/arapua;
# + xdg-mime default arapua.desktop x-scheme-handler/arapua
```

## 7. Fluxo de um pedido

```text
arapua tab new -i "make test"
  └─ cli: argv → Acao::NovaAba, escolhe o dono vivo, connect, escreve 1 linha
       └─ servidor: thread aceita, lê a linha, manda Pendente para a UI, espera 185 s
            └─ Root::atender_controle (laço de 8 ms) → executar → NewTab + EnviarTexto
                 └─ responder.send(Resposta::Ok { id }) → CLI imprime "7" e sai 0
```

URL vinda do navegador: o `.desktop` chama `arapua arapua://…`: com instância viva o caminho é o
mesmo acima, com origem `Deeplink` (política); sem instância, o app sobe e despacha no fim do boot.

## 8. Testes (todos em crate sem GPUI)

| Crate | Testes |
|---|---|
| `control` | deeplink: cada rota, id com espaço/acento/`/`, rota e parâmetro inválidos; percent-encode ida e volta; `diretorio` com e sem `XDG_RUNTIME_DIR`; caminho acima de `sun_path` → `None`; `limpar_mortos` apaga socket de pid morto e mantém o vivo; pedido/resposta ida e volta; JSON inválido e linha sem `\n` → erro; conexão que some antes da resposta não derruba o servidor; servidor de mentira em `tempfile` com duas conexões; CLI: cada subcomando vira o `Acao` certo, flag desconhecida → uso + código 2, `surface` → mensagem de substituição, `--timeout 0` sem read timeout, TSV de `tab list`/`pane list`; escolha do dono (mais novo ganha, socket morto pulado, nenhum → `SemInstancia`); matriz completa de `politica` (3 políticas × 2 origens) |
| `terminal` | `spawn_with` com env: sessão com `ARAPUA_TAB_ID=7` responde `7` a `echo $ARAPUA_TAB_ID` (reusa o `read_until` de `pty.rs`) |
| `arapua` | `Settings`: `automatedActionPolicy` ida e volta, valor desconhecido cai em `cliOnly`, chave ausente usa o default; `envs_da_aba` (função pura) com percent-encoding dos caminhos |

`crates/control` entra na métrica do `make coverage-check` (portão de 80%, só `crates/arapua` fica
de fora): caminho de erro (JSON torto, socket longo, timeout, sem instância) também precisa de
teste, não só o caminho feliz.

Verificação manual: `arapua tab new -i "echo oi"` dentro de uma aba abre a aba no mesmo worktree;
`arapua tab list` de outro terminal lista; clique num `arapua://worktree/…/delete` de teste pede
confirmação; `make release` + `xdg-mime query default x-scheme-handler/arapua` responde
`arapua.desktop`.

## 9. Commits

| # | Commit | Conteúdo |
|---|---|---|
| 1 | `feat(control)` | crate, diretório do socket, `sun_path`, limpeza de pid morto, protocolo (pedido/resposta/queries), deeplink + percent-encoding, política, testes |
| 2 | `feat(control)` | servidor + cliente e o CLI (`open`, `tab`, `pane`, `socket`), escolha do dono vivo, `--timeout`, TSV/ids, testes |
| 3 | `feat(arapua)` | despacho por argv no `main.rs`, `open`/URL sem instância, deeplink pendente no boot |
| 4 | `feat(arapua)` | servidor no `Root`, drenagem no laço de 8 ms, `Acao`→`Event`, queries, `--background`, confirmação por política |
| 5 | `feat(arapua)` | `ARAPUA_*` nas sessões (`terminal::spawn_with` com env, pty, `terminal_for`), testes |
| 6 | `feat(arapua)` | `automatedActionPolicy` no `config.json` + aplicação no despacho, testes |
| 7 | `build(desktop)` | `Exec=… %u`, `MimeType=x-scheme-handler/arapua`, `xdg-mime default` |
| 8 | `docs` | este plano, `tasks.md`, `tests.md`, `AGENTS.md` (crate nova, CLI, env), `03` §10/`04` §4/`05` §7, `docs/dev.md` (usar o CLI, registrar o scheme) |

Cada commit fecha com `make check` verde.

## 9.1 Estado da entrega e desvios

Feito: T401–T403, com o CLI e o deeplink validados à mão contra o app rodando (`socket`,
`tab list/new/rename/close/send`, `pane list/split/focus`, `--background`, `settings/atalhos`,
erro de worktree desconhecida). O que mudou em relação ao plano:

| Plano | O que de fato ficou | Por quê |
|---|---|---|
| Commits 1 e 2 separados (protocolo × servidor/CLI) | um commit `feat(control)` | o `lib.rs` exporta os dois lados; separar deixaria o commit 1 sem compilar |
| Origem decidida pelo receptor | origem vai no fio (`"origin": "cli"\|"deeplink"`) | o binário é um só: uma URL do navegador chega como modo CLI. A barreira real é o diretório `0700` do socket, como no original |
| `Permissao { Executa, Confirma, Recusa }` | `Executa \| Confirma` | nada é recusado por política; `never` significa "sempre pergunta" |
| `pane focus -d` mapeado direto | entra `Acao::CiclarFoco` | o app só tem `Direction::Next\|Previous`; o CLI aceita as seis palavras e alterna a ordem de leitura |
| `NovaAba` sem worktree | `NovaAba { worktree }`, e a rota aceita as duas formas (`worktree/<id>/tab/new` e `tab/new`) | ids de aba são globais, mas só a rota aninhada diz em **qual** worktree a aba nasce |
| URL de boot passada em `argv` | ambiente `ARAPUA_DEEPLINK` no processo novo | em `argv`, a URL seria modo CLI e o `arapua open` entraria em laço abrindo processos |
| `arapua --flag-desconhecida` abriria a janela | qualquer flag entra no modo CLI e imprime o uso (saída 2) | abrir uma janela por engano é pior que um erro de uso (aconteceu no teste) |
| `?timeout=` na URL | não é lido | o ACK é imediato; o orçamento é do CLI (`--timeout`) |
| `tab send` com `write` cru | `paste` do emulador + `\r` | respeita o bracketed paste de quem está na aba (agente, TUI) e manda um Enter só |

## 9.2 Desvios em relação à spec (registrados para não virarem dívida silenciosa)

| Spec | Aqui | Por quê |
|---|---|---|
| ids de aba/painel são UUID | número decimal | `TabId`/`PaneId` são `u64` desde a fase 1 (`01` §3); trocar por UUID agora mexeria no `state.json` sem ganho |
| `Worktree.ID` = caminho | igual | é o mesmo do `04` §3 e o que já é chave do `state.json` |
| socket em `/tmp/arapua-<uid>` | `$XDG_RUNTIME_DIR/arapua` com fallback `/tmp` | já é `0700` do sistema; evita uid no caso normal |
| `PATH` prefixado com o diretório do CLI (`04` §4.4) | não existe diretório do CLI | binário único: `arapua` é o app e o CLI. `ARAPUA_CLI_PATH` aponta o `current_exe` |
| watchdog de ACK de 180 s no app | não entra | só serve para ACK adiado, e nada nesta fase é assíncrono |
| `--id` na criação de aba | fora | o id novo sai em stdout; id escolhido por fora colidiria com o contador |
| instalação do CLI e das skills (`FR-043`) | fora | com binário único não há o que instalar; as skills andam junto dos instaladores de agente (fase 6) |
| superfície `surface …` | mensagem de substituição, sai 2 | deprecated na spec; aqui só o aviso |

## 10. Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Qualquer app abrindo `arapua://delete` | política `cliOnly` (padrão) → diálogo; socket em diretório `0700` |
| Duas instâncias do app (dev + release) | um socket por pid; CLI pega o mais recente, `--socket`/`ARAPUA_SOCKET_PATH` escolhem explicitamente |
| `arapua` sem argumento dentro de uma aba abre uma janela nova | comportamento igual ao de hoje; a doc do CLI (`docs/dev.md` e a skill) ensina `arapua open` |
| Caminho do socket acima de `sun_path` | socket desligado com `warn`; CLI responde "sem instância"; o app funciona normalmente |
| `tab send` num TUI que mudou o modo de colagem | `paste` do emulador respeita o modo; `\r` como Enter, um Enter só |
| `ARAPUA_*` fixados na criação da sessão | no reattach o shell mantém o ambiente antigo; documentado (a sessão não muda de worktree nem de aba) |
| Cliente que morre no meio do pedido | thread da conexão tem timeout e o `SyncSender` falha sem pânico; `Drop` remove o socket |
| Cobertura | `control` tem teste de cada caminho de erro, como no §8 |

## 11. Fora desta fase

- `arapua worktree|repo|settings …` (resto do FR-041) e o ACK adiado que `worktree-new` exige.
- Rotas `arapua://repo/*`, `worktree/…/script/*`, `surface/*`, `help`, `activate`.
- Notificações, presença/OSC e o `pid` que o hook manda (fase 6).
- Instaladores de skill/hook nos agentes (fase 6) e a tela de Ajustes com a política (fase 7).
- SSH remoto nos ids e no socket; hotkey global; updater e analytics.
