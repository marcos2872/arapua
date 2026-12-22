# 05 — Integrações e protocolos

Este é o documento mais "de engenharia": descreve cada fronteira externa do app e o
contrato que ela precisa cumprir. É onde se decide o que reimplementar, o que reaproveitar
como processo e o que cortar.

---

## 1. git

Tudo é feito por **subprocesso** (`std::process::Command` em `crates/git-repo`), nunca por
biblioteca de git: o usuário precisa de `git` no `PATH` e todo erro é classificável por saída.

### 1.1 Operações usadas

| Operação | Comando | Onde |
|---|---|---|
| Classificar repositório × pasta | `rev-parse --is-inside-work-tree` (`true` = git; erro = pasta) | `git_repo::classify` |
| Branch padrão (base da worktree nova) | `symbolic-ref --short refs/remotes/origin/HEAD`; sem `origin/HEAD`, `rev-parse --abbrev-ref HEAD` | `git_repo::default_branch` |
| Listar worktrees | `git worktree list --porcelain` | `git_repo::worktrees` |
| Listar branches (base do diálogo) | `for-each-ref --format=…` (locais e remotas) | `git_repo::branches` |
| Criar worktree | `git worktree add <destino> -b <branch> <base>` | `git_repo::create_worktree` |
| Remover worktree | `git worktree remove --force <caminho>` (+ `git branch -D` quando pedido) | `git_repo::remove_worktree` |
| Resumo do inspetor | `git status --porcelain=v2 --branch -z` + `diff --numstat` e `--cached` | `git_repo::resumo` |

Notas de robustez que estão no código:

- `git worktree list` que **falha** vira aviso, nunca lista vazia — lista vazia apagaria os
  layouts e mataria as sessões do repositório.
- O resumo do inspetor roda **numa thread** a cada 3 s com o painel aberto: `git status` na thread
  de UI derrubaria um quadro.
- Caminho que sumiu do disco é descartado (repositório e worktree).

### 1.2 Criação de worktree

Não há helper externo (`wt`): o app chama `git worktree add` direto e calcula o destino em
`~/.arapua/repos/<nome-do-repo>/<branch>`. Os dois caminhos de criação:

- **rápido**: nome aleatório `<adjetivo>-<animal>` e base = branch padrão do repositório;
- **diálogo**: nome digitado e base escolhida numa lista das branches locais e remotas (a padrão
  no topo; `↑`/`↓` ou clique para trocar).

**Não existem**: override de diretório base, upstream/fetch, progresso por estágios e pré-voo de
branch. A cópia de arquivos locais ignorados do checkout principal (padrões padrão + linhas de
`.arapua/arapuaignore`) existe e é controlada por `copyLocalFilesEnabled` (`03` §2.1); arquivos
não rastreados não ignorados nunca são copiados.

## 2. Sessões persistentes (`zmx`)

- **Uma sessão por aba**, nomeada `app-<id da aba em hex>` (ex.: `app-0000000000000001`,
  `sessions::nome`); o nome é a chave de reattach entre execuções.
- A aba é lançada com o shell real envolvido por `zmx attach <nome>`: o `zmx` cria a sessão se não
  existir, ou reata. O shell continua sendo o shell do usuário, porque o wrapping é argv adicional,
  sem string de shell no meio.
- **Scripts não passam pelo `zmx`**: rodam em PTY própria (`Terminal::spawn_comando`) com `$SHELL
  -c`, porque o app precisa do exit code e a aba do script não deve hibernar nem sobreviver ao app.
- Teardown: `zmx kill <nome>` com timeout curto (5 s) para nunca travar o fechamento; o kill roda
  numa thread quando vem de uma ação da UI.
- Listagem/limpeza: `zmx ls` alimenta um *reaper* que remove sessões órfãs que não
  pertencem a nenhum layout. A saída é tabular (id, dir, contagem de clientes) e
  precisa de parser tolerante: versões diferentes do daemon acrescentam colunas.
- `ZMX_DIR` é respeitado, e o app **exporta** o valor que validou (ver `04` § 4.4). O
  diretório de sockets é resolvido em cascata: `ZMX_DIR` → `XDG_RUNTIME_DIR/zmx` →
  `TMPDIR/zmx-<uid>` → `/tmp/zmx-<uid>` (mesma cascata do daemon, inclusive o corte de
  `/` no final, senão kill e shell podem cair em diretórios diferentes).
- O caminho completo (`dir + "/" + id`) é comparado com o limite de
  `sockaddr_un.sun_path` menos uma margem (104−2 no macOS, 108−2 no Linux); acima disso
  o app **desliga** o wrapping (sessão não persiste) em vez de falhar silenciosamente.
  A checagem acontece no início do processo; se ela falhar, o *kill* de sessões antigas
  continua funcionando (o que não pode acontecer é *criar* uma sessão sem persistência).
- Hibernação reaproveita a mesma sessão: liberar o renderizador não mata o processo.

### 2.1 Como a superfície é lançada

Três formatos de launch, decididos antes de criar a superfície:

| Caso | Como o processo do shell é montado |
|---|---|
| worktree local, `zmx` disponível, superfície interativa | **argv extra** preposto ao shell que o terminal resolve: `[zmx, attach, <id>]` + argv do shell. Não há string de shell nem `--`: o terminal embrulha o argv já resolvido, então o shell do usuário continua sendo o shell real |
| worktree local, aba com comando de retomada (`OSC 3008`) | `[zmx, attach, <nome>]` + **argv do agente** (`pi --session <id>`): sem shell no meio, e o `zmx` só usa esse argv na **criação** da sessão |
| script (setup/run/…) | **sem** wrapping: `$SHELL -c '<comando>'` em PTY própria |
| worktree local, `zmx` indisponível ou caminho de socket estourado | comando do usuário **sem** wrapping (sessão não persiste; a barra avisa) |
| worktree remoto | **não existe** (SSH está fora do escopo) |

A leitura da PTY roda numa thread com fila **limitada** (64 blocos de 8 KiB): cheia, ela para de
ler, o buffer da PTY enche e o programa espera — é o *backpressure* que um terminal de verdade tem.
Sem teto, um `yes` produz mais rápido do que o `pump` consome e a memória do app cresce sem limite.

Detalhes que mudam o resultado:

- a aba de script tem `ARAPUA_SCRIPT_*` no ambiente, não usa `zmx` e não hiberna; rodar de novo
  foca a aba existente e parar mata a PTY;
- o worktree recém-criado abre a primeira aba e roda o **`setup`** nela (prazo de 5 s no laço de
  8 ms).

### 2.2 Diretório de sockets e attach

- O socket de uma sessão é `<dir de sockets do zmx>/<session-id>`; o `session-id` deriva
  do UUID da superfície e é a chave de reattach.
- O attach é **idempotente**: se a sessão existe, `attach` reata; se não, cria. Por isso
  o app nunca “consulta antes” para decidir se roda o setup script — um `attach` a uma
  sessão existente apenas entrega o input.
- O attach **nasce no diretório da aba** (`OSC 7`, quando ele ainda existe; senão a raiz da
  worktree). Quem emite o `OSC 7` é a integração de prompt do shell — `make shell` instala o bloco
  no `~/.zshrc`/`~/.bashrc`; sem ela o shell nunca reporta o diretório e a aba cai na worktree.
  Quando há comando de retomada, o argv do attach termina nele (`zmx attach <sessão> pi --session
  <id>`, `03` §5.2) — **sem shell no meio**: o agente é o processo da sessão (e o da PTY, quando
  não há `zmx`). O `zmx` só usa o argv **na criação** da sessão, então o mesmo `attach` que reata
  a sessão viva (restart do app) não roda nada duas vezes.
- O attach **nasce no tamanho do painel**, nunca num 80×24 fixo: o primeiro cliente vira
  *leader* e o `zmx` reflui a própria tela e a PTY para o tamanho dele **antes** de
  serializar o snapshot (medido no `zmx` 1.0.2, `loop.zig`: `resizeTerm` antes do
  `serializeTerminalState`). Anexar em 80×24 reflui a tela restaurada para 80 colunas —
  e quem só repinta no `SIGWINCH` do *segundo* resize, ou que só imprime histórico (o pi
  é assim), fica com a tela cortada até a próxima saída. O tamanho sai de `pane_bounds` +
  `grid_size`; num painel ainda não medido cai em 80×24 e o primeiro
  `apply_pending_sizes` acerta.

### 2.3 Leitura passiva de sessão dormente

Este é o mecanismo que faz uma aba hibernada continuar viva. Sem ele, hibernar apagaria
sino/notificação/badge até o usuário focar a aba — regressão visível.

Contrato:

1. para cada superfície **dormente** existe um cliente **passivo** conectado no socket da
   sessão; o conjunto observado é exatamente o conjunto de superfícies dormentes
   (`watched == dormant`), reconciliado a cada mudança de visibilidade;
2. o cliente **não** envia `.Init` — recebe `Output` sem replay de tela; é um leitor de
   stream, não um segundo renderizador (não mantém grid nem cursor);
3. o stream é decodificado em **frames**: cabeçalho de 8 bytes (`tag` em 1 byte, `protocol_version`
   em 1 byte, `reservado` `u16`, comprimento `u32` little-endian) + payload; versão diferente de `1`
   derruba a conexão em vez de virar lixo. **Medido no `zmx` 1.0.2**: o cliente manda 8 bytes
   `[23, 1, 0, 0, 0, 0, 0, 0]` (`Tail`) e só então recebe `Output` (tag `1`) sem replay de tela. Chunks chegam
   partidos arbitrariamente; um comprimento acima de 1 MiB é desync e derruba a conexão;
   tags desconhecidas são ignoradas (só `Output` importa);
4. o payload passa por um **scanner de OSC incremental** (terminador BEL ou `ST`, máximo
   8 KiB por sequência; acima disso a sequência é descartada sem engolir a próxima);
5. só os códigos que importam sem renderizador são repassados: `9` (notificação),
   `3008` (presença/notify), `7501` (program status), `133` (fim de comando), `0`/`2`
   (título da aba). O resto é descartado;
6. o scanner decodifica a sequência por conta própria, porque o parser do emulador não
   está no caminho — inclusive a regra de id de contexto do `OSC 3008` (`start=`/`end=`,
   id de 1 a 64 bytes ASCII imprimível);
7. reconexão com backoff exponencial e orçamento de falhas: um daemon vivo nunca estoura;
   um socket que sumiu faz o watcher desistir em vez de girar para sempre;
8. fechar uma aba exige **parar o watcher antes do kill**, senão o kill fecha o socket
   debaixo do leitor;
9. o conjunto de sessões vivas (`zmx ls --short`) é lido **no fim do boot** e numa thread: é
   processo externo com teto de 5 s, e a janela não pode ficar em branco esperando o daemon. O
   resultado volta para o laço de 8 ms, que abre os watchers; a colheita das sessões `app-*` que
   não pertencem a nenhuma aba do layout acontece na mesma passada. **Uma aba oculta só passa a ser
   acompanhada se o boot chegou ao fim** — por isso o descarte dos layouts órfãos (`04` §5.11) não
   pode depender de todas as worktrees do arquivo terem aparecido.

Requisitos do lado do daemon para o clone: o socket da sessão é um stream Unix, aceita
mais de um cliente e entrega o `Output` para todos — é o que permite ler sem renderizar.

**Não use `zmx tail` para isso**: o subcomando passa o payload por `stripAnsi` e come justamente as
sequências OSC que o leitor precisa. O caminho é o socket direto (`crates/sessions/src/passivo.rs`).

Para o porte: `zmx` é um binário externo multiplataforma; basta empacotá-lo e reproduzir
este contrato de argv e de socket.

---

## 3. Renderização do terminal (`ghostty-vt`)

O app não implementa emulador: usa o **núcleo VT do Ghostty** pela crate `ghostty-vt` (o
`libghostty-vt` é compilado no `build.rs`, o que exige Zig 0.17.x) e desenha a grade no GPUI. O que
o emulador dá: parse de escape sequence, grade com reflow, cursor, paleta, imagens do kitty gráfico,
seleção ancorada no texto e o encoder de teclado/mouse/paste. O que é nosso: métrica da célula
medida na fonte, moldura e bloco (`ui/box_draw.rs`), cache de linha e as imagens por textura do GPUI.

### 3.1 Ciclo de vida por aba

1. o `Root` cria o `terminal::Terminal` da aba sob demanda (`terminal_for`), já no tamanho medido do
   painel (80×24 só enquanto o painel não foi medido);
2. a PTY sobe com `portable-pty` (shell do usuário, ou `zmx attach` — §2.1);
3. o laço de 8 ms drena a PTY com teto por `pump` (`PUMP_BUDGET`) e alimenta o emulador;
4. respostas de query (DA, `OSC 4/10/11`, kitty, CPR) voltam na hora para a PTY; `OSC 52` sai pelo
   clipboard do app;
5. ao hibernar/fechar a aba, o `Terminal` é descartado e a sessão do `zmx` continua viva.

### 3.2 Escape sequences que o app trata

| OSC | Uso no app |
|---|---|
| `7` | diretório atual (cwd da aba, diretório do próximo attach) |
| `9` | notificação do programa (carrinho de 0,5 s, §8) |
| `10/11/12` | cores de foreground/fundo/cursor — o app **responde** à query; a cromagem da janela não segue o `OSC 11` |
| `52` | clipboard: o app escreve no clipboard do sistema o que a aba pedir; **não** lê |
| `133` | início/fim de comando do shell (`sessions::osc`) |
| `3008` | **presença de agente + notificação rica** (§4) |
| `7501` | **program status** de agentes que falam o protocolo nativamente |
| `9;4` | progresso de tarefa (pintado na aba) |
| `8` | hyperlinks: lidos pelo emulador, mas **não** há clique para abrir (pendência em `terminal-fidelidade.md`) |
| `5522` | kitty clipboard: **não tratado** |

### 3.3 Configuração do terminal

- **Não há config do Ghostty**: nada de `~/.config/ghostty/config` nem `config.ghostty`
  (`ghosttyUserConfigMode` não existe). Keybinds são do app (`keymap.rs`).
- Tema: `terminal_theme` escolhe a paleta de 16 cores (`terminal::palette`); o app aplica
  foreground/fundo/cursor do `theme::Palette` (`Terminal::set_colors`).
- Fonte: `font_size` no `config.json`, com `Ctrl+Alt+I`/`Ctrl+Alt+O` e limites de 9 a 22.
- Fonte da grade: `JetBrainsMono Nerd Font` (instalada por `make fonte`), com fallback.

## 4. Presença de agente

### 4.1 Eventos

`session_start`, `session_end`, `busy`, `awaiting_input`, `done`, `idle`, `error`,
`compacting`.

- `done` = o turno terminou com resultado (verde até você olhar). Quem instala pelo
  hook usa `done` no `Stop` (Claude/Codex), no `agent_settled` sem aborto (Pi) e no
  `session.execution.succeeded` (OpenCode).
- `idle` = ocioso ou turno abortado/interrompido (cinza). Hook antigo instalado continua
  mandando `idle` e fica cinza até reinstalar (os Ajustes mostram “desatualizado”,
  porque o texto do comando muda).
- `compacting` e `busy` pintam a mesma coisa (azul): é o agente trabalhando.

### 4.2 Transporte

**Principal (funciona por SSH): OSC 3008 no stream do terminal.**

O `OSC 3008` é o *hierarchical context signal* (padrão de contexto, como os demais `OSC`
numéricos): em terminais que não o implementam ele é inerte, sem efeito colateral.

```
ESC ] 3008 ; <start|end>=<agente> [ ; <metadata> ] ST
  presença: event=<evento>[;pid=<pid>]
  notifica: kind=notify;title=<base64>;body=<base64>
```

- `<agente>` é o id do agente (`claude-code`, `codex`, `pi`, `omp`, `opencode`, …),
  entre 1 e 64 bytes ASCII imprimível. O app atribui o evento à **superfície que
  recebeu**; nenhum id de superfície/no worktree viaja no fio.
- `pid` só quando o hook roda no mesmo host (gate: `ARAPUA_SOCKET_PATH` presente) e o
  processo pai resolveu; serve ao sweep de liveness.
- Emissão é um **no-op fora de uma superfície do app** (gate `ARAPUA_SURFACE_ID`).
- `event`/`kind` duplicados invalidam o metadata; evento desconhecido é descartado.
- Sinais não são autenticados: o pior caso é um badge/notificação espúria; texto é
  sanitizado e truncado do lado do app.

**Alternativo: OSC 7501** para agentes que reportam status nativamente:

```
estados: idle | done | working | blocked | error | clear
```

- O recorde de `program_status` é substituído inteiro a cada reporte; `clear` ou o retorno
  do prompt encerra o recorde.
- `done` vira concluído (verde); `idle` vira ocioso (cinza, sem notificação).
- Focar a superfície "reconhece" o que pedia você — `blocked`, `done` e `error` voltam a
  ocioso (cinza); `working` continua azul, porque olhar não interrompe o trabalho. O programa
  continua bloqueado até reportar outra coisa — por isso o estado de origem é guardado.
- Notificação derivada de `7501` só existe para o registro **raiz**, em mudança para
  `done`/`blocked`/`error`, com rate limit de 3 s por superfície e corpo que depende do
  tipo de bloqueio (`permission`, `question`, `auth`).

### 4.2.1 Como o hook emite (armadilha clássica)

O hook roda **sem terminal controlador** e com stdout capturado pelo agente. Portanto:

1. resolve o tty do processo pai: `ps -o tty= -p $PPID` (um `??` do `ps` precisa de
   `set -f`, senão vira glob), com fallback `/dev/tty`; um pai `0`/`1` é descartado;
2. escreve o `OSC 3008` **nesse dispositivo** (`printf … > /dev/ttys00N`), não em stdout;
3. no caminho de notificação, lê o JSON do hook do stdin **uma vez** e extrai
   título/corpo com um `awk` portável (`LC_ALL=C`, para que os limites sejam em bytes) e
   base64 padrão — sem `jq`/`python`, para funcionar num host SSH cru. O mesmo JSON traz o
   `session_id` do Claude, que vira o `retomar=` da presença (abaixo); o `cat` só roda quando o
   stdin é um pipe (`[ ! -t 0 ]`), senão a invocação manual do hook (stdin de terminal) travaria
   — e ler sob `timeout 1` segurava todo `session_start` do Claude por um segundo;
4. no `session_start`, o hook manda `retomar=<base64 do comando>` — `pi --session <id>`,
   `claude --resume <id>`. É o que sobrevive a um reboot: o processo morre com a máquina, a
   conversa não. O comando é aceito só se o binário for o **próprio** agente, o agente estiver
   na lista de retomáveis (`pi`, `claude`, `codex`, `opencode`), tiver até 256 bytes, a forma
   exata de retomada (`--session`/`--resume`/`resume` + id seguro) e nenhum metacaractere de
   shell — ele vira **argv** no boot (nenhum shell interpreta nada), e o `OSC 3008` vem de dentro
   do terminal (`core-state::agente::retomada_valida`). Flags extras são recusadas. Como o comando
   é lido do `state.json` na volta, ele é validado **de novo** ali (`retomada_argv`): arquivo
   editado à mão não escolhe o que roda.

Um clone que apenas imprime o escape em stdout vê o badge nunca acender: o agente
engole a saída.

No Pi o módulo roda dentro da TUI e tem o stdout da aba, então emite ali (não há hook): `ui_prompt_start`/`ui_prompt_end` cobrem a pergunta, `message_end` + `agent_settled` distinguem `error` de `done`, e um heartbeat de 5 s reemite só a presença atual para o app convergir depois de perda de stream (app fechado, hibernação, reconexão do leitor passivo). O app deduplica estado repetido, então o heartbeat não gera notificação nem reacende badge reconhecido.

### 4.3 Instalação dos hooks

- Cada agente tem um instalador próprio, que escreve em JSON/arquivo específico do agente
  (ex.: `~/.claude/settings.json` → `hooks.SessionStart`…).
- Cada comando instalado termina com um marcador de ownership
  (`# arapua-managed-hook`), usado para: (a) reconhecer o que é nosso, (b) podar
  duplicatas de versões antigas, (c) remover só o nosso na desinstalação.
- Timeout do hook: **2 s** (é só emitir um OSC).
- Estado de instalação é reconciliado contra o disco a cada abertura dos Ajustes
  (instalado / desatualizado / ausente).
- Alguns agentes recebem plugin/extensão completa (OpenCode, Pi, Oh My Pi, Hermes) em vez
  de hooks pontuais.

### 4.4 Liveness

- Sweep periódico: para cada registro com `pids` conhecidos, verifica se o processo existe
  (`kill(pid, 0)`); `ESRCH` = morto → remove o badge.
- Registros sem `pid` (SSH) nunca são varridos (não há como saber).
- Ao restaurar o app, o sweep roda **fora da main thread** antes de pintar badges.

---

## 5. GitHub: conta por projeto

Não há integração de forge (PR, checks, merge): a fase 8 foi descartada. O que existe é a **conta do
GitHub por repositório** (`crates/arapua/src/github.rs` + `persistence::github`), documentada em
[07-github-por-projeto.md](07-github-por-projeto.md):

- o chip da barra de título lista as contas do `gh` (`gh api user`, `gh auth status`) e fixa a conta
  do **repositório** em `github.json` (chave = raiz do repo, valor = login; **nunca o token**);
- a conta vai por **env** para a PTY (`GH_TOKEN` + `GIT_AUTHOR_*`/`GIT_COMMITTER_*`), não por
  `gh auth switch`, que é global: `gh` e o credential helper do git respeitam `GH_TOKEN`, então
  push/PR e autor do commit seguem a conta;
- só aba nova (ou pane) pega a troca: sessão viva e retomada do `zmx` mantêm a env da criação, e
  remote SSH não consulta token.

`glab`/GitLab, leitura de PR, checks e merge **não existem**.

---

## 6. SSH remoto

**Fora do escopo**: repositório, worktree e sessão são sempre locais. Não há `ControlMaster`,
caminho sintético de arquivo, id prefixado por host nem persistência remota de sessão.

---

## 7. CLI e socket de controle

### 7.1 Descoberta do app

- Diretório: `/tmp/arapua-<uid>/` (permissão `0700`), um socket por processo:
  `pid-<pid>`. **Neste clone**: `$XDG_RUNTIME_DIR/arapua/` (já é `0700` do sistema) e
  `/tmp/arapua-<uid>/` só como fallback, quando não há `XDG_RUNTIME_DIR`.
- O CLI lista os sockets, descarta os de processos mortos (probe `kill(pid,0)` com `ESRCH`;
  neste clone, a existência de `/proc/<pid>`, sem `libc`) e escolhe o dono vivo — o mais recente
  por `mtime`, com `--socket` e `ARAPUA_SOCKET_PATH` para escolher explicitamente.
- `ARAPUA_SOCKET_PATH` também é exportado nas sessões (é o que o hook usa para saber que está
  dentro do app).

### 7.2 Protocolo

Mensagens JSON de uma linha por conexão:

```jsonc
{ "deeplink": "arapua://worktree/<id>/tab/new?input=ls&background=true" }
{ "query": "worktrees" }
{ "query": "tabs", "params": { "worktreeID": "<id>" } }
```

Resposta na mesma conexão: JSON com `ok` e/ou payload. O app pode **adiar** o ACK até a
operação estar observavelmente concluída (ex.: aba criada), com **watchdog** de timeout
(padrão 180 s, sobrescrito por `timeout` no deeplink) para nunca vazar o fd.

Recursos de *query* (`control::Consulta`) — **seis**:

| Recurso | Params | Devolve |
|---|---|---|
| `repos` | — | repositórios/pastas abertos (id, nome, tipo, quantidade de worktrees) |
| `worktrees` | — | repositórios e worktrees abertos (caminho, branch, principal) |
| `tabs` | `worktree` (caminho, opcional) | ids de aba + foco |
| `panes` | `worktree` (caminho, opcional) | ids de painel + foco |
| `agenda` | — | fila de agendamentos pendente (id, nome, worktree, ação, quando) |
| `agents` | `worktree` (caminho, opcional; sem = todas) | agentes por aba: worktree, aba, foco, título, agente, estado de presença e últimas linhas da tela |

`scripts`, `worktreeStatus` e `worktreeAppearance` não existem.

Duas convenções do fio: ids em colunas de texto vão **percent-encoded** (mesmo conjunto
dos env vars, `urlPathAllowed` sem `/`), e os nomes das chaves vivem duplicados nos dois
lados (o CLI não compartilha módulo com o app para permanecer sem dependências) — um
clone deve manter essa tabela como contrato versionado.

### 7.3 Regras do despacho

- Um deeplink é idempotente quando possível e sempre devolve sucesso/falha explícitos.
- Erros de validação (branch inexistente, cor inválida) voltam como erro com mensagem,
  não como drop silencioso.
- A política de ações automatizadas decide se pergunta antes de ações destrutivas.

---

## 8. Notificações

| Canal | Existe? |
|---|---|
| In-app (inspetor + popover da linha + badge na aba) | sim (`core-state::notificacoes`) |
| Notificação do sistema | sim por D-Bus direto (`org.freedesktop.Notifications`, `systemNotificationsEnabled`, padrão ligado) |
| Som | opcional (`notificationSoundEnabled`, padrão desligado; `canberra-gtk-play`/`paplay`) |

- "Não perturbe" (`doNotDisturb`) silencia notificação de desktop e som; o silenciamento da
  superfície/aba também vale para eles (notificação silenciada nem entra na fila).
- O som e a notificação saem em thread própria com espera do processo (`status`), sem zumbis.

- Quatro fontes: `BEL`, `OSC 9`, notify rico do `OSC 3008` e presença aguardando/erro.
- Deduplicação: o `OSC 9` fica num carrinho de 0,5 s (`Event::LiberarPendentes { agora }`); um
  notify rico o substitui, e depois dele o `OSC 9` da mesma aba é suprimido por mais 0,5 s.
  `OSC 9` em formato ConEmu não é notificação.
- Silenciamento da superfície focada e visível (`muteNotificationsForActiveSurface`).
- Sanitização: título com 200 escalares, corpo com 1000 (nada de control char de agente na UI).
- Retenção por worktree (`notificationRetentionLimit`, padrão 200).
- Notificação pode vir de uma aba **hibernada**: o leitor passivo (§2.3) é o canal.
- Entrar na superfície marca as notificações dela como lidas.

## 9. Atualizações

**Não existe updater.** O app não consulta feed nem instala versão: `make release` compila e
instala binário, `.desktop` e ícone.

## 10. Analytics e crash reporting

**Não existem**: nada de evento de produto nem crash report sai do app.

## 11. Hotkey global

**Não existe**: nenhum atalho global de mostrar/ocultar. `arapua open` (CLI) ou o keybinding do
compositor são o caminho.

---

## 12. Superfícies de controle expostas a terceiros (contrato público)

Ao reimplementar, estes são os contratos que agentes e usuários vão depender:

1. `arapua` CLI — nome de subcomandos, flags e formato de saída.
2. `arapua://` deeplinks — rotas e query params.
3. Variáveis de ambiente nas sessões e scripts.
4. Formato dos arquivos de config (`config.json`, `routes.json`, `state.json`,
   `agents.json`, `github.json`, `palette.json`, `agenda.json`, `conversas.json`) e do
   `scripts.json` por repositório e `.arapua/arapuaignore`.
5. Hooks/OSC de presença (para quem escrever integração de agente), incluindo a forma
   como o hook escreve no tty do agente.
7. Os recursos de *query* do socket (§ 7.2) — é o contrato que o próprio CLI usa; um
   agente pode falar o mesmo protocolo.
8. O contrato do daemon de sessão (§ 2.3): socket por sessão, framing de IPC e entrega de
   `Output` a mais de um cliente (o que permite a leitura passiva).
9. Subcomandos do CLI além da base (`repo list|add|remove`, `worktree list|new|select|archive|
   unarchive|pin|unpin|delete`, `agent list|report`, `broadcast -i`, `agenda list|add|cancel`,
   `settings [seção]`, `arapua agents skill|mcp list|install|remove`) e as rotas equivalentes em
   `arapua://` (`repo/<id>/add|remove`, `worktree/<id>/new`, `worktree/<id>/agenda`,
   `agenda/cancel/<id>`, `settings[/seção]`).
10. Servidor MCP local por stdio (`arapua mcp`, JSON-RPC 2.0) com as ferramentas `arapua_*`
    que só mapeiam para os subcomandos do CLI (sem shell/argv arbitrário), inclusive
    `arapua_worktree_new` (cria worktree e, com `prompt`, abre o agente padrão com ele),
    `arapua_worktree_delete` (remove worktree/branch pelo caminho ou id) e `arapua_agents`
    (presença + últimas linhas da tela por aba).

> O que **não** é contrato público: o esquema do `state.json` (`schemaVersion` existe, mas nenhum
> consumidor externo deve lê-lo) e o conteúdo exato dos arquivos de hook (apenas a semântica e o
> marcador `arapua-managed-hook`).
