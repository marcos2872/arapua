# 05 — Integrações e protocolos

Este é o documento mais "de engenharia": descreve cada fronteira externa do app e o
contrato que ela precisa cumprir. É onde se decide o que reimplementar, o que reaproveitar
como processo e o que cortar.

---

## 1. git

Tudo é feito por **subprocesso** (`git` e um helper `wt`), nunca por biblioteca de git.
Consequências: o usuário precisa de `git` no `PATH` (via login shell), e todo erro é
classificável por saída.

### 1.1 Operações usadas

| Operação | Comando/estratégia |
|---|---|
| Descobrir raiz / common dir | `rev-parse --show-toplevel`, `rev-parse --git-common-dir` |
| Listar worktrees | helper `wt ls --json` (inclui o principal e o caminho administrativo) |
| Raiz a partir de um worktree | helper `wt root` |
| Criar worktree | helper `wt add …` (ver 1.2) |
| Remover worktree | `git worktree remove` + `git worktree prune` |
| Listar branches | `for-each-ref` com formatação fixa; `branch --list` |
| Criar/renomear branch | `branch`, `branch -m`, `branch --set-upstream-to`, `branch --unset-upstream` |
| Validar nome de branch | `check-ref-format` |
| Fetch | `fetch` (com remote específico quando aplicável) |
| Status do working dir | `status --porcelain` |
| Arquivos não rastreados/ignorados | `ls-files --others --exclude-standard` (+ variante de ignorados) |
| Diffstat | `diff --shortstat` / `diff --numstat` para contagem por arquivo |
| Estado de arquivo no explorador | `status --porcelain` + `ls-files --staged` |
| Descartar alterações / restaurar | `restore`, `reset` |
| Identidade do remote | `remote --get-url`, `ls-remote` |
| Verificar repo | heurística por filesystem: `.git` presente, ou `HEAD`+`objects`+`refs` na raiz |

Notas de robustez que o clone deve manter:

- Rodar git em `LC_ALL=C` quando o parse depende do texto.
- Aumentar o `PATH` com o do usuário quando a operação cria worktree (smudge filters
  como `git-lfs` precisam estar visíveis).
- Fallback para **login shell** quando o `PATH` do processo é insuficiente (comum em app
  GUI no macOS; no Linux, com `systemd`/desktop launch, o mesmo problema existe).
- Desligar locks opcionais (`--no-optional-locks`) em operações de leitura para não
  competir com o usuário.
- Tratar worktree com diretório sumido (entrada administrativa órfã) sem quebrar a lista.

### 1.2 Criação de worktree (helper `wt`)

O `wt` é um script (submódulo `Resources/arapua-wt`) invocado no formato:

```
wt --base-dir <dir> sw [--copy-ignored] [--copy-untracked] [--from <base-ref>]
                     [--path <destino>] [--verbose] <nome>
```

- Saída **em stream**: linhas de progresso e, ao final, JSON com o worktree criado. O app
  converte isso nos estágios exibidos na sidebar.
- `--copy-ignored` / `--copy-untracked` copiam do worktree principal.
- Um override de diretório troca a colocação padrão (`base/<branch>`).

> Para o clone: isso pode ser substituído por `git worktree add` + uma cópia própria de
> arquivos ignorados/não rastreados. O `wt` existe porque resolve *worktrees* de repos
> com layout `.bare` e mantém JSON estável.

### 1.3 Avaliação de ambiente

Antes de listar, o app testa o git (`--version` + um probe). Se falhar, entra no modo
"ambiente bloqueado" descrito em `03` § 1.4.

### 1.4 Cópia de arquivos filtrada (`arapuaignore`)

Quando a criação de worktree copia arquivos ignorados/não rastreados, um filtro em três
camadas pode governar a cópia (detalhe das camadas em `04` § 1.2). Contrato de
comportamento:

- as camadas são fundidas **nesta ordem** (global → base do repositório → commitada no
  `baseRef`), de forma que a mais específica vence; o resultado é um blob único em
  sintaxe `.gitignore`;
- a filtragem usa `git ls-files` **sem** `--exclude-standard` e **com**
  `--exclude-from <blob temporário>`: só os padrões do filtro valem, nunca o
  `.gitignore` do repositório;
- sem nenhum padrão efetivo → filtro ausente → a cópia volta ao caminho normal do
  helper (que copia sem filtro);
- camada existente e ilegível → **não copia nada** (falha segura) e informa o usuário;
- com filtro ativo, o helper `wt` é chamado **sem** `--copy-ignored`/`--copy-untracked`
  e o app copia os sobreviventes depois que o worktree existe, reportando contagem por
  categoria na linha de progresso.

---

## 2. Sessões persistentes (`zmx`)

- **Uma sessão por superfície**, nomeada por um id estável derivado do UUID da superfície
  (prefixo curto + UUID minúsculo, ex.: `app-<uuid>`); o id é a chave de reattach entre
  execuções.
- A superfície é lançada com o shell real envolvido por `zmx attach <id>`: o `zmx`
  cria a sessão se não existir, ou reata. O shell continua sendo o shell do usuário
  (integração de prompt, etc.), porque o wrapping é só argv adicional.
- Comandos explícitos (scripts) são embrulhados em `/bin/sh -c "<cmd>"` e também passam
  pelo `zmx`.
- Teardown: `zmx kill <uuid>`, com timeout curto (5 s) para nunca travar o fechamento.
  Quando a superfície também tem sessão no host remoto, a ordem é **remota primeiro,
  local depois**: o `ssh` do kill remoto reaproveita o ControlMaster que a sessão local
  mantém aberto; inverter a ordem derruba o mux antes de conseguir matar o lado remoto.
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
| worktree local, comando explícito (script, `--input`) | string de comando: `'<zmx>' attach <id> /bin/sh -c '<cmd>'` |
| worktree local, `zmx` indisponível ou caminho de socket estourado | comando do usuário **sem** wrapping (sessão não persiste) |
| worktree remoto | script de **reconexão**: uma sessão `zmx` *local* embrulha um loop de `ssh`; quando o host tem `zmx` e a persistência remota está ligada, o script exporta o id da superfície e entra na sessão `zmx` do host (login shell), com fallback para execução normal se o `attach` falhar |

A leitura da PTY roda numa thread com fila **limitada** (64 blocos de 8 KiB): cheia, ela para de
ler, o buffer da PTY enche e o programa espera — é o *backpressure* que um terminal de verdade tem.
Sem teto, um `yes` produz mais rápido do que o `pump` consome e a memória do app cresce sem limite.

Detalhes que mudam o resultado:

- **scripts bloqueantes** (setup/archive/delete) rodam com `bypassZmx`: o app precisa do
  exit code e da saída sem ciclo de vida de daemon, e **não** injeta a integração de
  shell do terminal (o próprio runner emite `OSC 133`/`OSC 7`);
- no remoto, o comando padrão (sem comando do usuário) é “entra no diretório do projeto e
  executa o shell de login”, com o `cd` falhando em silêncio para que um caminho velho
  ainda deixe o usuário num shell utilizável;
- reconexão remota usa a lista de sessões do host (`zmx list --short`) para distinguir
  “sessão ainda existe, reata” de “sessão morreu durante a queda, fecha o painel com
  aviso” — e **nunca** reexecuta o comando do usuário (um `run` de uma vez não se duplica);
- o worktree recém-aberto abre a primeira aba e roda o **setup script** nela.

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

## 3. Renderização do terminal (Ghostty / `libghostty`)

O app não implementa emulador: ele embute o núcleo Zig do Ghostty.

### 3.1 Ciclo de vida por superfície

1. criar superfície com tamanho em pixels e escala;
2. configurar (tema, fonte, opacidade, `command`, `command-wrapper`);
3. alimentar eventos de teclado/ponteiro/IME/resize/foco;
4. receber callbacks: título, pwd, bell, clipboard, notificação, progresso, cores
   (`OSC 10/11/12`), status de programa (`OSC 7501`), contexto (`OSC 3008`);
5. destruir (com a sessão sobrevivendo no `zmx`).

### 3.2 Escape sequences que o app trata

| OSC | Uso no app |
|---|---|
| `7` | diretório atual (título/aba, restauração) |
| `9` | notificação de desktop do programa (deduplicada com a notificação rica) |
| `10/11/12` | cor de foreground/fundo/cursor → `11` re-tinge a cromagem da janela |
| `52` | clipboard: leitura sempre permitida; escrita sujeita a confirmação |
| `5522` | clipboard no protocolo Kitty: **negado** (ainda não há prompt de confirmação) — a negação é silenciosa para o programa e logada pelo app |
| `133` | fim de comando do shell → encerra estados `working`/`blocked` reportados por `OSC 7501`; usado também pelos runners de script bloqueante |
| `3008` | **presença de agente + notificação rica** (hierarchical context signal padronizado; ver § 4) |
| `7501` | **program status** de agentes que falam o protocolo nativamente |
| `9;4` | progresso de tarefa (coalescido, aplica o último valor) |
| `8` | hyperlinks |

### 3.3 Configuração do terminal

- Config embutida no app, gerada em runtime, contendo keybinds que o app reserva
  (busca, troca de aba, etc.) como `unbind`, para o app controlar esses chords.
- Config do usuário: `~/.config/ghostty/config` (lida normalmente) + opcionalmente
  `$XDG_CONFIG_HOME/arapua/config.ghostty`, aplicada **depois** (merge) ou **no lugar**
  da padrão (`ghosttyUserConfigMode`).
- Tema: dois temas embutidos (arapua Dark/Light) sincronizados com a aparência do app;
  se o sync está desligado, vale o tema do config do Ghostty.
- Fonte: herda o tamanho do config; zoom por superfície é lembrado.

---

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
   na lista de retomáveis (`pi`, `claude`, `codex`, `opencode`), tiver até 256 bytes e nenhum
   metacaractere de shell — ele vira **argv** no boot (nenhum shell interpreta nada), e o `OSC
   3008` vem de dentro do terminal (`core-state::agente::retomada_valida`). Como o comando é
   lido do `state.json` na volta, ele é validado **de novo** ali (`retomada_argv`): arquivo
   editado à mão não escolhe o que roda.

Um clone que apenas imprime o escape em stdout vê o badge nunca acender: o agente
engole a saída.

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

## 5. Forges (GitHub / GitLab)

### 5.1 Detecção

- Presença e autenticação do CLI: `gh auth status --json`, `glab auth status`.
- Identidade do remote: `gh repo view --json owner,name,url` (ou equivalente GitLab) para
  mapear o repo ao host.
- Capabilities por forge: quais ações existem (merge queue só GitHub, por exemplo).

### 5.2 Leitura

- PRs por branch: via CLI (`gh pr ... --json ...`) e via **GraphQL** quando a CLI não
  expõe o campo (ex.: detalhes de checks, review decision, merge queue).
- Checks: `gh pr checks`/GraphQL → estado normalizado (sucesso, falha, em andamento,
  esperado, pulado) com precedência definida.
- Run de workflow mais recente por branch: `gh run list --branch <b> --limit 1 --json …`.
- **Tolerância a schema do GraphQL**: se a consulta falha porque o servidor não conhece
  um campo (instância própria, versão antiga, campo de tier pago), o app reconhece o
  erro de campo e **refaz a busca sem aquele campo**, em vez de tratar como falha geral.
  É o que permite suportar GitHub/GitLab self-managed sem matriz de versões.
- **Motivos de bloqueio do forge** são preservados como texto quando não há tradução
  (ex.: GitLab `jira_association_missing` → “Missing Jira association”); o app não
  inventa semântica para o que não conhece.
- Robustez: o parser tolera stdout com ruído antes do JSON e distingue "sem JSON" (vazio)
  de "JSON inválido" (versão incompatível da CLI) — as duas viram mensagens diferentes.
- Detecta CLI **desatualizada** separadamente de CLI ausente (a mensagem diz qual é o
  caso e o que fazer).

### 5.2.1 Dois níveis de leitura

- **Resumo por linha** (sidebar): estado, título, contagem de checks por estado, decisão
  de review, diff — o mínimo para a lista e o badge.
- **Detalhe por seleção**: só forges com `providesDetailTier` (GitLab) buscam dados
  adicionais ao selecionar; GitHub já traz tudo no resumo. O detalhe tem sua própria
  falha (não derruba o resumo, mostra aviso no inspetor).

### 5.3 Escrita

Merge (estratégia), marcar pronto, fechar, re-executar jobs.

### 5.4 Atualização e ritmo

- Refresh em segundo plano por repo (desligável), com refresh "atrasado" ao focar.
- Rate limit de API é motivo explícito para o usuário desligar o refresh automático.

---

## 6. SSH remoto (beta)

### 6.1 Conexão multiplexada

Todas as operações (`git`, `zmx`, terminal) compartilham **uma** conexão SSH:

```
-o ControlMaster=auto
-o ControlPath=~/.ssh/arapua-%C     (%C = hash estável de user+host+porta)
-o ControlPersist=10m
-o ServerAliveInterval=5 -o ServerAliveCountMax=3
```

- Probes de fundo: `BatchMode=yes`, `ConnectTimeout=10` (falham rápido, sem prompt).
- Terminal interativo: `ConnectTimeout=30`, sem `BatchMode` (permite senha/2FA na
  primeira conexão); o `zmx` do host é reusado quando existe, então a sessão sobrevive a
  queda de conexão e a retomada é por reconexão.

### 6.2 O que muda no remoto

- Caminhos são sintéticos (`file://` sobre o path remoto) — nunca usar API de filesystem.
- Explorador de arquivos, revelar no gerenciador, copiar arquivos ignorados/não
  rastreados e "abrir no editor local" têm suporte reduzido.
- IDs são prefixados pelo host.
- Criação de worktree remota é **gratuita** na política de licença do original.

---

## 7. CLI e socket de controle

### 7.1 Descoberta do app

- Diretório: `/tmp/arapua-<uid>/` (permissão `0700`), um socket por processo:
  `pid-<pid>`. **Neste clone**: `$XDG_RUNTIME_DIR/arapua/` (já é `0700` do sistema) e
  `/tmp/arapua-<uid>/` só como fallback, quando não há `XDG_RUNTIME_DIR`.
- O CLI lista os sockets, descarta os de processos mortos (probe `kill(pid,0)` com `ESRCH`;
  neste clone, a existência de `/proc/<pid>`, sem `libc`) e escolhe o dono vivo — o mais recente
  por `mtime`, com `--socket` e `ARAPUA_SOCKET_PATH` para escolher explicitamente.
- `ARAPUA_SOCKET_PATH` também é exportado nas sessões, mas está deprecado como API
  pública.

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

Recursos de *query* (usados pelo CLI para resolver alvos e listar):

| Recurso | Params | Devolve |
|---|---|---|
| `repos` | — | ids de repositório |
| `worktrees` | — | id, `status` (`main`/`pinned`/`unpinned`/`archived`), `focused` |
| `tabs` | `worktreeID` | ids de aba + `focused` |
| `panes` | `worktreeID` | ids de painel + `focused` |
| `scripts` | `worktreeID` | ids/nomes de script + quais estão rodando |
| `worktreeStatus` | `worktreeID` | `status`, `archived`, `focused` |
| `worktreeAppearance` | `worktreeID` | `title` (vazio = sem override), `color`, `displayTitle` |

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

| Canal | Uso |
|---|---|
| In-app | lista no inspetor + badge na sidebar + popover da bandeja |
| Sistema | notificação nativa opcional, com som opcional; clique roteia como deeplink |
| Som | 15 sons de sistema + 1 som próprio, ou nenhum |

- Deduplicação: notificação rica (via OSC 3008) **segura** a OSC 9 do mesmo evento por
  0,5 s e a substitui; depois de um notify rico, OSC 9 da mesma superfície é suprimido
  por mais 0,5 s. OSC 9 em formato ConEmu não é notificação.
- Notificações de `7501` são limitadas a 3 s por superfície e só para o registro raiz.
- Silenciamento por superfície focada.
- Sanitização obrigatória (nada de control chars de um agente chegando à UI do SO).
- Notificação pode vir de uma aba **hibernada**: o leitor passivo (§ 2.3) é o canal.

---

## 9. Atualizações

- Framework de update in-app consultando um feed assinado (appcast), com canal
  `stable`/`beta`.
- Elegibilidade por licença (updates além do período exigem renovação).
- No Linux, esse é o item mais “substituível”: Flatpak/AppImage/distro package, ou um
  updater próprio (ex.: feed JSON + verificação de assinatura).

---

## 10. Analytics e crash reporting

- Eventos de produto anônimos + crash reports, opt-out.
- Debounce de eventos de ciclo de vida (15 min) para não inflar.
- Ambos só inicializam uma vez por processo (mudanças exigem restart).

---

## 11. Hotkey global

- Registro de atalho global (no macOS via API de hotkey do sistema) que mostra/oculta a
  janela; detecção de conflito e gravação de chord.
- No Linux: portal `org.freedesktop.portal.GlobalShortcuts` (Wayland) ou grabs do X11;
  é uma fonte conhecida de atrito no Wayland — planeje um fallback (ex.: keybinding do
  compositor chamando `arapua open`).

---

## 12. Superfícies de controle expostas a terceiros (contrato público)

Ao reimplementar, estes são os contratos que agentes e usuários vão depender:

1. `arapua` CLI — nome de subcomandos, flags e formato de saída.
2. `arapua://` deeplinks — rotas e query params.
3. Variáveis de ambiente nas sessões e scripts.
4. Formato dos arquivos de config (`config.json`, `routes.json`, `repos.json`,
   `arapua.json`) e das camadas de `arapuaignore`.
5. Hooks/OSC de presença (para quem escrever integração de agente), incluindo a forma
   como o hook escreve no tty do agente.
6. Os dois arquivos de skill (`arapua-cli.md`, `arapua-deeplinks.md`) que ensinam
   agentes a usar o app.
7. Os recursos de *query* do socket (§ 7.2) — é o contrato que o próprio CLI usa; um
   agente pode falar o mesmo protocolo.
8. O contrato do daemon de sessão (§ 2.3): socket por sessão, framing de IPC e entrega de
   `Output` a mais de um cliente (o que permite a leitura passiva).

> O que **não** é contrato público: formato interno dos blobs de estado de UI, esquema de
> layouts (versão `schemaVersion` existe, mas nenhum consumidor externo deve lê-lo) e o
> conteúdo exato dos arquivos de hook (apenas a semântica e o marcador de ownership).
