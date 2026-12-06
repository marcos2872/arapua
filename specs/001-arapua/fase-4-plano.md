# Fase 4 — Sessões e persistência: plano de implementação

**Tarefas**: T301–T304 de [tasks.md](tasks.md) | **Contratos**: [04](04-dados-persistencia-e-ambientes.md),
[05 §2](05-integracoes-e-protocolos.md) | **Spec**: FR-003, FR-004, FR-005, FR-044, FR-045, FR-046

Entrega num PR só, com os commits por assunto listados em §8.

## 1. O que a fase entrega

| História | Aceite |
|---|---|
| 4.1 | Layout de 2 painéis e 4 abas sobrevive a sair e reabrir: abas, splits, foco, títulos, cwd e zoom iguais |
| 4.2 | Aba oculta 5 min hiberna (larga o renderizador) e continua viva: título e sino chegam sem tela |
| 4.3 | Sem `zmx` no host, a aba abre como sessão não persistente e o app avisa (nada quebra) |

## 2. Decisões

| Assunto | Decisão | Por quê |
|---|---|---|
| `zmx` | **Empacotar o release 1.0.2** (`zmx-1.0.2-linux-x86_64.tar.gz`, sha256 verificado) em `~/.local/share/arapua/bin/zmx` via `make deps` | Compilar da fonte puxa `ghostty` e `translate_c` por git (≈20 min, rede instável, cache Zig de 1 GB) para chegar no **mesmo** binário. Zig 0.17 continua exigido pelo `make deps`, mas não por esta fase. Alvo alternativo `make zmx-source` fica documentado para quem quiser compilar |
| JSON | `serde` + `serde_json` (derive em `core-state`, I/O em `persistence`) | Layout é árvore recursiva: parser à mão custaria ~300 linhas e muitos testes de borda. Ambos já estão no `Cargo.lock`/cache local (sem download novo) |
| Entrega | Um PR (`fase-4-sessoes-e-persistencia`) | Pedido |
| Hibernação | Entra (FR-005, 5 min), com as 3 worktrees mais recentes preservadas | É o que dá uso ao leitor passivo |
| Leitor passivo | Socket Unix direto, em processo (não `zmx tail`) | `zmx tail` passa o payload por `stripAnsi` e mata justamente os OSC que precisamos |
| Id de sessão | `app-<tabid:016x>` (TabId persistido) | Estável entre execuções; o UUID da superfície do original não existe aqui |
| Salvar | A cada mutação de layout, coalescido a 300 ms + flush ao fechar a janela | Um `state.json` reescrito por tecla de resize seria I/O no caminho do arrasto |

## 3. Contratos verificados nesta máquina (zmx 1.0.2)

| Item | Valor confirmado |
|---|---|
| Pacote | `zmx-1.0.2-linux-x86_64.tar.gz`, sha256 `2b749b04da1f09a60d08b296b0cb530408f45673bd1e26d6c004b7d96d36f4dd` (o `.sha256` publicado traz caminho do `.zig-cache`; comparar só o hash) |
| Socket dir | `$ZMX_DIR` → `$XDG_RUNTIME_DIR/zmx` → `$TMPDIR/zmx-<uid>`; aqui `/run/user/1000/zmx` |
| Arquivo do socket | `<socket dir>/<nome-da-sessão>` (nome literal, sem transformação) |
| Attach | `zmx attach <nome> [cmd...]`; cwd da sessão = cwd do processo cliente; `session "x" created` vai para **stderr**; replay da tela vai para stdout |
| Listar | `zmx ls` → uma linha por sessão, campos `name=…  pid=…  clients=…  created=…  cwd=…` separados por tab (parser tolerante); `zmx ls --short` → só nomes |
| Matar | `zmx kill <nome>... [--force]`, exit 0 |
| Leitor passivo | conectar em `<dir>/<nome>`, enviar 8 bytes `[23, 1, 0, 0, 0, 0, 0, 0]` (`Tail`), só então receber frames |
| Frame | cabeçalho `tag: u8 | protocol_version: u8 | reservado: u16 | len: u32 LE` + payload cru |
| Tags usadas | `Output = 1` (só tráfego vivo, sem replay), `Init = 7` (não enviamos: replay desperdiçado), `Tail = 23` |
| Desync | `len > 1 MiB` = conexão desalinhada → derrubar e reconectar; tag desconhecida = ignorar |

Protocolo tem `protocol_version`: diferente de `1` → o watcher recusa e cai em `sem sessão` (nunca
interpreta frame de versão estranha).

## 4. Arquitetura

```text
crates/
├── sessions/     novo: argv do zmx, aviso de disponibilidade, kill/ls com timeout,
│                 leitor passivo (socket + frames) e varredura de OSC
├── persistence/  novo: caminhos XDG, leitura tolerante, escrita atômica, state.json,
│                 routes.json, rotação *.corrupt, recusa de schemaVersion futura
├── core-state/   + serde derive nos tipos de layout, Event::Restore, Command::SaveState
├── terminal/     + spawn com argv prefixado (zmx), + pwd() (OSC 7 do ghostty-vt)
└── arapua/       Root: restaurar no boot, salvar coalescido, ciclo viva/dormente/sem sessão
```

Regra mantida: `sessions` e `persistence` não conhecem GPUI; `core-state` continua sem I/O
(`Command::SaveState` sai como pedido, quem grava é o `Root`).

### 4.1 `crates/sessions`

```rust
pub struct Sessions;                      // API sem estado global

impl Sessions {
    pub fn binario() -> Option<PathBuf>;  // $ARAPUA_ZMX → ~/.local/share/arapua/bin/zmx → PATH
    pub fn disponivel() -> bool;          // existe, é executável e == 0 no `--version`
    pub fn args_attach(tab: u64) -> Vec<OsString>;   // ["attach", "app-…", <shell…>]
    pub fn kill(tab: u64) -> Result<(), Erro>;       // timeout 5 s, depois kill do filho
    pub fn listar() -> Result<Vec<Sessao>, Erro>;    // parser tolerante de `zmx ls`
}

pub struct Watcher { /* thread + canal */ }
impl Watcher {
    pub fn abrir(tab: u64) -> Result<Self, Erro>;   // socket + Tail + leitura
    pub fn eventos(&self) -> Receiver<Evento>;      // Título(String) | Sino | Presenca(..) | Fim
}
```

- Timeout sem dependência nova: `try_wait` a cada 20 ms até 5 s, então `kill()` do filho (FR-046).
- Reconexão do watcher com backoff exponencial e teto de tentativas (§2.3, item 7 do `05`).
- Varredura de OSC: BEL ou `ST`, teto de 8 KiB por sequência, códigos `0`/`2` (título), `7` (cwd),
  `9`, `3008`, `7501`, `133`. O modelo de presença é da fase 6 — aqui só título, sino e cwd.

`Settings` (config.json, com `shortcuts` agora) continua onde está: `state.json` e `routes.json` são
desta crate. `persistence` também passa a servir o `settings.rs` na escrita atômica e nos caminhos.

### 4.2 `crates/persistence`

```rust
pub fn base_config() -> Option<PathBuf>;   // XDG_CONFIG_HOME (só absoluto) → ~/.config/arapua
pub fn base_state()  -> Option<PathBuf>;   // XDG_STATE_HOME (só absoluto) → ~/.local/state/arapua
pub fn ler<T: DeserializeOwned>(caminho: &Path) -> Leitura<T>;  // Ok | Ausente | Ilegivel | Corrompido
pub fn escrever_atomico(caminho: &Path, texto: &str) -> io::Result<()>;  // tmp + rename, segue symlink
pub fn rotacionar(caminho: &Path);         // *.corrupt com bytes preservados
```

`Leitura::Ilegivel` (arquivo existe e não lê) **não** grava default por cima: marca estado degradado
e tenta de novo no próximo boot (04 §5.2). `schemaVersion` maior que o conhecido → modo somente
leitura (recusa gravar, 04 §5.7).

### 4.3 `state.json` (schema 2)

```json
{
  "schemaVersion": 2,
  "worktreeSelecionada": "/home/ana/api/.worktrees/x",
  "raiz":         { "tree": { … }, "foco": 3 },
  "porWorktree":  { "/home/ana/api/.worktrees/x": { "tree": { … }, "foco": 5, "zoom": 13.0 } }
}
```

`tree` (recursivo, espelha `core-state::Layout`, com ids numéricos):

```json
{ "pane":  { "id": 1, "abas": [ { "id": 2, "titulo": "bash", "cwd": "/home/ana/api" } ], "selecionada": 2 } }
{ "split": { "eixo": "horizontal", "razao": 0.5, "primeiro": { … }, "segundo": { … } } }
```

Tolerância: `#[serde(default)]` em todo campo; registro que não decodifica, painel/aba com id
duplicado ou worktree com caminho repetido é **descartado e logado**, o resto do arquivo fica
(04 §5.8). Layout vazio é válido (o registro do worktree é apagado).

`routes.json` (04 §1.1): `{ "local": ["/caminho", …] }` — os repositórios abertos, para o boot
reabrir a sidebar sem `ARAPUA_REPO`.

### 4.4 `Root`: três estados de superfície

| Estado | Renderizador | Sessão no daemon | Como entra | Como sai |
|---|---|---|---|---|
| **viva** | `terminal::Terminal` (attach cliente + PTY) | viva | aba visível | hiberna, fecha aba, ou app sai |
| **dormente** | nenhum | viva (só o shell) | 5 min oculta (FR-005) | un-hibernar, fechar aba |
| **sem sessão** | `terminal::Terminal` (shell local) | não existe | `zmx` ausente/instável | fecha aba |

Hibernação avaliada no laço de poll a cada 30 s (`HIBERNATE_TICK`), elegível quando: a aba não é a
selecionada do painel **ou** o worktree não é o selecionado, e o worktree dela não está entre as 3
worktrees tocadas mais recentemente. Sem `zmx`, hibernação fica desligada (hibernar mataria o shell).

Ao hibernar: `terminals.remove(tab)` (fecha o cliente, o shell continua no daemon) e
`Watcher::abrir(tab)`. Ao acordar: watcher fechado **antes** do spawn, e o `Terminal` novo reata
(`zmx attach` reenvia a tela). Estado observado enquanto dormente (título/sino/cwd) entra no
`core-state` por evento, igual ao caminho da aba viva.

## 5. Fluxo de boot

```text
Settings::load (config.json)  ─┐
persistence::ler(state.json)  ─┼─► Root::new ─► Event::RepositoriosRestaurados(routes.json)
                               │                     └► Command::LoadWorktrees (git-repo, já existe)
                               └─► Event::RestaurarLayouts(state.json)
                                                         └► State::layouts + layout ativo + foco
                                                             └► render abre aba → terminal_for → attach
```

- `Event::RestaurarLayout { worktree: Option<WorktreeId>, tree, foco, zoom }` reconstrói a árvore e
  garante `next_id` **acima** do maior id restaurado (senão a próxima aba colide — teste dedicado).
- Worktree que sumiu do disco: registro descartado com log `warn`, app abre normal.
- `zoom`: hoje o zoom é global (`Ctrl+=`), não por superfície; restaurar é reaplicar o último valor
  em `Settings::font_size` — sem campo novo em `state.json` nesta fase (o `zoom` por superfície fica
  registrado como pendência da fase 7 com a fonte).

## 6. Fluxo de save

1. Todo `Event` que muda layout/título/cwd devolve `Command::SaveState`.
2. `Root::run` só marca `pending_save = true` e `save_due = agora + 300 ms`.
3. Laço de poll (8 ms) grava quando vence; erro de escrita vira `warn` no registro e reagenda.
4. Fechar a janela → flush síncrono antes de soltar os terminais.
5. Aba dormente não apaga o snapshot: o registro do worktree é gravado com o que está no `State`
   (título e cwd atualizados pelo watcher), nunca vazio.

## 7. Testes (todos em crate sem GPUI)

| Crate | Testes |
|---|---|
| `persistence` | ida e volta de layout com split aninhado; arquivo corrompido → `.corrupt` + default; campo inválido derruba só o registro; `schemaVersion` futura recusa gravar; escrita atômica preserva symlink; arquivo ilegível não é sobrescrito |
| `sessions` | argv de attach; `listar` com linha de versão nova (coluna extra); frame partido em dois reads; `len` acima do teto derruba; tag desconhecida ignorada; `protocol_version` diferente recusa; OSC com BEL e com `ST`; OSC acima de 8 KiB descartado sem engolir a próxima; watcher contra socket de mentira em `tempfile`; `kill` estoura o timeout e mata o filho |
| `core-state` | `RestaurarLayout` reconstrói árvore/foco/abas; `next_id` acima do maior id restaurado; registro com id duplicado é recusado; layout vazio é válido; mutação devolve `SaveState` |
| `terminal` | `pwd()` lê OSC 7 depois do feed |

As duas crates novas entram na métrica de `make coverage-check` (portão de 80% nas crates de
domínio, sem o binário): caminho de erro (arquivo ilegível, frame desalinhado, timeout de kill)
também precisa de teste — não só o caminho feliz.

Verificação manual: screenshot do app reaberto com layout de 2 painéis e `zmx ls` listando `app-…`.

## 8. Commits

| # | Commit | Conteúdo |
|---|---|---|
| 1 | `feat(persistence)` | crate, caminhos XDG, escrita atômica, rotação, testes |
| 2 | `feat(sessions)` | crate, argv/`disponivel`/`kill`/`listar`, frames, watcher, scanner de OSC, testes |
| 3 | `feat(core-state)` | serde derive, `Event::RestaurarLayout`, `Command::SaveState`, testes |
| 4 | `feat(arapua)` | restaurar no boot + `routes.json` + salvar coalescido (T302/T303) |
| 5 | `feat(arapua)` | attach do `zmx` por aba, degradação sem `zmx`, `make deps` empacotando 1.0.2 (T301) |
| 6 | `feat(arapua)` | hibernação + leitor passivo (T304) |
| 7 | `docs` | `tasks.md`, `tests.md`, `AGENTS.md`, `04`/`05`, `docs/dev.md` (como instalar o zmx) |

Cada commit fecha com `make check` verde.

## 9. Riscos e mitigação

| Risco | Mitigação |
|---|---|
| Reattach entrega tela de outro tamanho | `Terminal::resize` enviado no primeiro quadro do pane, como hoje |
| Ids colidindo depois de restaurar | `next_id` = maior id persistido + 1, com teste |
| Hibernar perde seleção de texto e rolagem local | Documentado: scrollback vem do replay do `zmx`; seleção é descartada |
| `zmx` de versão futura muda o frame | `protocol_version` != 1 → sessão não persistente + `warn` no registro |
| Salvar durante hibernação gravando vazio | Regra 9 do `04`: grava o registro existente, nunca zera |
| Socket em caminho longo (> 106 bytes) | Checagem de `sun_path` no boot como no `05` §2: acima do limite, desliga o wrapping e avisa |

## 9.1 Estado da entrega

Feito: T301–T304. Desvios do plano original, decididos durante a implementação:

| Plano | O que de fato ficou | Por quê |
|---|---|---|
| Persistir `cwd` por aba | **não persistido** | a sessão do `zmx` guarda o `cwd` do shell; sem `zmx` a aba abre no diretório da worktree. Guardar o caminho só valeria para semear sessão nova |
| Foco por worktree no arquivo | foco só do layout ativo | `select_worktree` já joga o foco no primeiro painel a cada troca, então persistir por worktree seria prometer o que a sessão não faz |
| `zoom` por superfície | já é `font_size` global em `config.json` | o zoom ainda não é por painel (fase 7) |
| Empacotar `zmx` | release 1.0.2 com sha256 | compilar puxaria ghostty por git para o mesmo binário |
| Estado com `id` de worktree | chave é o **caminho** | id é do processo (`04` §3) |
| Hibernação "5 min oculta" | + regra das 3 worktrees recentes (FR-005) | na prática uma máquina com 1 worktree nunca hiberna: é o que a spec pede |

## 10. Fora desta fase

- Env `ARAPUA_*` nas sessões e o `PATH` do CLI (fase 5, junto do socket de controle) — o wrapping
  do `zmx` já deixa o lugar pronto.
- Modelo de presença de agente e badges (`OSC 3008`/`7501` além de título/sino) — fase 6.
- Hibernação de worktree remoto, SSH e persistência remota.
- `arapua.json` por repositório, `agents.json`, `frozenGrid`, window mode.
