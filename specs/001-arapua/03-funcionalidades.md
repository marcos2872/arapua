# 03 — Catálogo de funcionalidades e regras de comportamento

Cada seção lista **o que existe** e **as regras que definem o comportamento correto**.
Onde há número, ele é o padrão do produto.

---

## 1. Repositórios

### 1.1 Adicionar

| Entrada | Comportamento |
|---|---|
| `+` do cabeçalho `worktrees` | abre o seletor do portal (`ashpd`, na pasta do projeto em foco) e aceita mais de um caminho; cada um é classificado em git ou pasta |
| `ARAPUA_REPO=/a:/b make dev` | atalho de desenvolvimento: abre os caminhos do env no boot |
| Deeplink/CLI | não existe rota de abrir repositório (só `open` da janela) |

- Adicionar é **idempotente**: reabrir um caminho já listado apenas relê as worktrees.
- A lista é persistida em `routes.json` (`local`), na ordem em que entrou, mais `expanded` (quais
  estavam descolapsados).
- Caminho que sumiu do disco é descartado no boot com aviso.

### 1.2 Atualização

- `git worktree list` é lido ao abrir o repositório e ao criar/remover worktree. **Não há refresh
  periódico nem watcher de filesystem**; o botão de atualizar existe no inspetor de git (relê o
  resumo).
- Falha do git num repositório vira aviso na barra de status — nunca lista vazia (lista vazia
  apagaria os layouts e mataria as sessões do repositório).

### 1.3 Remover

| Alvo | Ações | Efeito no disco |
|---|---|---|
| Worktree git | Deletar | `git worktree remove` + `prune` |
| Worktree git | Arquivar | mantém o disco; esconde da lista (de sessão) |
| Repositório | Remover | **só sai do app**, com confirmação |

Remover o repositório ou a worktree selecionada re-seleciona uma vizinha determinística.

### 1.4 Ambiente git

Não há banner de bloqueio global: cada repositório que falha ganha a mensagem de erro do git na
barra de status, e o resto da janela continua utilizável.

## 2. Worktrees

### 2.1 Criar

Dois caminhos no código:

- **rápido** (`Event::CreateWorktree` com nome gerado): nome aleatório `<adjetivo>-<animal>`,
  base = branch padrão do repositório (`git_repo::default_branch`), destino
  `~/.arapua/repos/<nome-do-repo>/<branch>`;
- **diálogo** (o `+` do repositório): nome da branch digitado e **base** escolhida numa lista das
  branches locais e remotas do repositório (a padrão no topo; `↑`/`↓` ou clique). O nome não tem
  validação em tempo real — a falha do git volta como mensagem. O campo abre com a sugestão
  `<adjetivo>-<animal>` e o cursor no fim dela; a **primeira tecla troca a sugestão inteira**
  (ela é ponto de partida, não texto a emendar), e o `▏` desenhado é o cursor de verdade.

Regras que existem:

- barras no nome da branch criam subpastas no destino;
- ao terminar, o app abre a primeira aba e roda o **`setup`** nela (prazo de 5 s);
- copia do checkout principal os arquivos locais **ignorados pelo git** que casam com os padrões
  (`.env`, `.env.*`, `.envrc`, `.claude/settings.local.json`, `.codex/config.toml` + linhas de
  `.arapua/arapuaignore`); arquivos não rastreados não ignorados nunca entram e o destino já
  existente não é sobrescrito (`copyLocalFilesEnabled`, padrão ligado);
- o que falha vira `State::last_error` (mensagem na barra de status), nunca um estado pela metade.

**Não existem**: `promptForWorktreeCreation`, pré-voo de caminho/branch, upstream, fetch,
diretório base configurável ou override por repo, linha de progresso por estágios, cancelamento,
pin imediato e reserva de nome em criação.

### 2.2 Ciclo de vida

| Ação | Regra (o que existe) |
|---|---|
| Pin / unpin | move para a seção fixadas; é de sessão |
| Arquivar / desarquivar | vai para a seção arquivadas e volta; é de sessão |
| Deletar | confirmação em diálogo e `git worktree remove --force`; erro vira aviso |
| Remover repositório | confirmação; tira o repositório da sidebar e de `routes.json` |
| Conta do GitHub | escolhida por projeto e aplicada por env nas abas novas (`07`) |

**Não existem**: script bloqueante no arquivar/deletar, auto-delete por dias, ação em PR merged,
renomear branch, título/cor por worktree, data de arquivamento.

### 2.3 Histórico de seleção

**Não existe.** Não há voltar/avançar entre worktrees.

### 2.4 Seleção múltipla

**Não existe.** Uma worktree selecionada por vez.

## 3. Terminal, abas e painéis

### 3.1 Abas

- Nova aba (`Ctrl+Alt+T`) nasce no diretório da aba focada (o `cwd` do `OSC 7`, quando ainda
  existe) e reata/cria a sessão `zmx` dela.
- Título: reportado pelo programa (`OSC 2`) ou `terminal N`; `arapua tab rename -t` escreve no
  mesmo campo.
- Fechar (`Ctrl+Alt+W`) é imediato: **não** há `confirmCloseTab` nem detecção de "processo em
  foreground".
- Fechar a última aba de um painel colapsa o split (o irmão assume); fechar a última aba do
  último painel deixa a worktree com um painel vazio ("painel vazio"), que é um estado válido.
- **Não existem**: renomear inline, arrastar aba, reordenar, menu de contexto da aba, window mode.

### 3.2 Splits

- Split à direita (`Ctrl+Alt+R`) e abaixo (`Ctrl+Alt+B`); o split novo abre com uma aba nova.
- Foco por direção (`Ctrl+Alt+←/→`).
- Redimensionar (`Ctrl+Alt+]`/`[`/`=`/`-`) move o divisor; o arrasto do divisor também, com
  reflow só depois do tamanho assentar.
- **Não existem**: zoom de painel (maximizar um split), split à esquerda/acima, equalizar,
  window mode. O "zoom" do app é só o tamanho da fonte do terminal (`Ctrl+Alt+I`/`O`).

### 3.3 Sessões

- Uma sessão `zmx` por aba (`app-<id>`), criada no primeiro `attach` e reatada ao reabrir (`05`
  §2.1).
- **Hibernação**: aba oculta por 5 min (`HIBERNATE_AFTER`, encurtável por `ARAPUA_HIBERNATE_MS`)
  perde o `Terminal` (renderizador) e a sessão continua viva no daemon; as abas dos **3 worktrees
  selecionados mais recentemente** não hibernam (`Root::worktrees_recentes`). Só abas com `zmx`
  hibernam: scripts e abas de TUI/gerenciador (`spawn_comando`) ficam vivas. O leitor passivo
  (`sessions::passivo`) segue extraindo título, sino, notificação, presença e fim de comando.
- Ao focar/digitar numa aba hibernada, o `Terminal` é recriado (`terminal_for`) e reata à mesma
  sessão do `zmx`; não há aviso de "acordando" — a tecla já vai para o novo terminal.
- **Sem** gatilho por pressão de memória, sem "encerrar todas as sessões" e sem
  `terminateSessionsOnQuit`: fechar a janela preserva as sessões.
- Ao sair: grava o `state.json` (abas, splits, foco, títulos, `cwd`, `retomada`, presença) e o
  tamanho da fonte.
- No boot: o layout da worktree selecionada entra na hora; os das outras esperam o
  `git worktree list`. No fim, os pendentes órfãos são descartados e as sessões `app-*` que não
  pertencem a nenhuma aba são encerradas numa thread.

### 3.4 Busca

Barra flutuante no painel focado, aberta por `Ctrl+Alt+S` (`search` em `Shortcut::ALL`, editável)
ou pela paleta; busca no scrollback + viewport com `ghostty_vt::search::Search`, destaque dos
matches, `↵`/`⇧↵` navegam, `Esc` fecha e limpa os destaques de todos os terminais. `Ctrl+F` e
`Ctrl+G` não são capturados e seguem para a PTY.

### 3.5 Comportamentos do terminal que o app controla

- Tema claro/escuro conforme a aparência do app e paleta de 16 cores de `terminal_theme`; **não**
  lê a config do Ghostty.
- Sem transparência/blur e sem cromagem seguindo `OSC 11`.
- Clipboard: o app escreve no clipboard do sistema o que a aba pedir por `OSC 52`; **não lê** por
  `OSC 52` e não trata `OSC 5522` (kitty).
- Zoom de fonte é global (`font_size` no `config.json`), não por worktree.
- Moldura e bloco (`─│┌┼╔═║▀▄█▌░▒▓`) não passam pela fonte: viram retângulo na célula inteira
  (`ui/box_draw.rs`), senão a linha da TUI sai tracejada.

## 4. Scripts

### 4.1 Tipos

| Tipo | Onde roda | Aparece na lista? |
|---|---|---|
| **setup** | primeira aba da worktree recém-criada pelo app (automático, prazo de 5 s) | não |
| **run** | aba própria; é o primário do botão de rodar | sim |
| **test / lint / format / deploy / custom** | aba própria | sim |

**Não existem**: `archive`, `delete`, `open-file` e script bloqueante.

Escopo: scripts do repositório **sobrepõem** os globais apenas em colisão de ID;
a lista final é `repo + globais` (os globais não aparecem duplicados).

Um repositório pode não configurar scripts (`nil` ≠ lista vazia): "não configurado"
significa que ainda não se sabe — não caia para os globais nesse estado.

### 4.2 Execução

- Cada script roda em `$SHELL -c <comando>` numa aba própria, com título = nome do script e cor
  do tipo (`run` = verde, `test` = amarelo, `deploy` = vermelho, `lint` = azul, `format` = teal,
  `custom` = roxo).
- Variáveis exportadas: as `ARAPUA_*` da sessão (`ARAPUA_WORKTREE_PATH`, `ARAPUA_ROOT_PATH`,
  `ARAPUA_TAB_ID`, `ARAPUA_SOCKET_PATH`…) mais `ARAPUA_SCRIPT_ID`, `ARAPUA_SCRIPT_NAME`,
  `ARAPUA_SCRIPT_KIND`, `ARAPUA_SCRIPT_SCOPE`.
- Rodar um script que já roda: foca a aba existente em vez de duplicar.
- Parar: mata a PTY e fecha a aba.
- **Não existe** ponto de script na linha da sidebar nem hoisting por script rodando.

> **Neste clone (fase 7)**: o botão fica no **canto direito da barra de título** e carrega os
> comandos do repositório da **worktree em foco** (relidos ao trocar de worktree e ao abrir a lista).
> Clique esquerdo roda o comando **do projeto**: o primeiro `run` do repositório, senão o primeiro
> comando do repositório; sem nenhum comando local, abre o modal de adicionar (o rótulo é
> `+ criar comando` e é isso que o clique faz). Global **não** roda pelo clique esquerdo — ele
> aparece na lista do clique direito, junto com os locais (`deste repositório` / `globais`), seguida
> de `adicionar comando…` e `gerenciar scripts…`. O gerenciar abre um modal com todos os comandos
> **locais** para editar (nome, comando, tipo) ou remover, mais o adicionar. Comando criado pelo
> botão é **sempre do repositório** — o modal nem oferece escopo; global só em Configurações →
> scripts, que é uma lista editável dos globais (editar/remover/adicionar). O **menu principal não
> lista scripts** — a lista mora no botão, para não ter duas telas do mesmo arquivo.
>
> Os scripts moram em `.arapua/scripts.json` **na raiz do repositório**
> (versionável) e em `$XDG_CONFIG_HOME/arapua/scripts.json` (globais); o repo sobrepõe o global de
> mesmo `id`. Tipos entregues: `setup`, `run`, `test`, `lint`, `format`, `deploy`, `custom` —
> `archive`, `delete`, `open-file` e o bloqueio por exit code (`FR-024`) esperam a operação de
> arquivar/deletar com espera e o explorador de arquivos. `ARAPUA_FILE_PATH`,
> `ARAPUA_BLOCKING_SCRIPT` e `ARAPUA_EXIT` não são exportadas por isso. O `setup` roda sozinho na
> primeira aba da worktree criada pelo app. Cada script roda em `$SHELL -c <comando>` numa aba
> própria (sem `zmx`, sem hibernação) com `ARAPUA_SCRIPT_ID/KIND/SCOPE/NAME` + as `ARAPUA_*` da
> sessão; rodar de novo **foca** a aba se o processo ainda está vivo, e "parar" mata a PTY e fecha a
> aba. O menu de scripts fica no menu principal (`rodar <nome>` / `parar <nome>` + "gerenciar
> scripts…"), reconstruído a cada abertura.

### 4.3 Botão de rodar comando (barra de título)

- Rótulo: `▶ <nome do primário>` ou `+ criar comando` quando o repositório não tem comando.
- Clique **esquerdo** roda o comando **do repositório** (primeiro `run` local, senão o primeiro
  local); sem nenhum local, abre o modal de criar (o rótulo promete isso). Global nunca roda pelo
  esquerdo.
- Clique **direito** abre a lista: seções `deste repositório` e `globais`, `rodar <nome>` /
  `parar <nome>`, `adicionar comando…` e `gerenciar scripts…`.
- O menu é reconstruído a cada abertura (relê os arquivos), então não serve item obsoleto. O
  `on_click` do pill filtra `mouse.down.button == Left`, senão o direito também rodaria.

---

## 5. Agentes de código

### 5.1 Detecção e integração

Agentes com instalador: **quatro** — Claude, Codex, OpenCode e Pi (`agente::AGENTES`).

| Agente | Mecanismo | Arquivo |
|---|---|---|
| Claude | hooks em JSON, podáveis pelo marcador `arapua-managed-hook` | `~/.claude/settings.json` |
| Codex | idem | `~/.codex/config.toml`/hooks |
| OpenCode | extensão TS nossa | pasta de plugins do agente |
| Pi | extensão TS nossa | pasta de extensões do agente |

- O instalador é **idempotente e podável**: remove duplicatas antigas e preserva hooks de
  terceiros (reconhecimento pelo marcador).
- O script emissor fica em `$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh` e o registro em
  `agents.json`.
- `arapua agents list|install|remove` no CLI e a seção `agentes` de Configurações fazem o mesmo.
- Estado de instalação (`instalado` / `desatualizado` / `ausente`) é reconciliado contra o disco a
  cada abertura da seção.
- **Não existem**: os outros sete agentes do produto de referência (Copilot, Grok, Hermes, Kimi,
  Kiro, Antigravity, Oh My Pi), pastas customizadas e a grade de capacidades.

### 5.2 Canal de eventos

Um canal principal, com uma variante de transporte:

- **OSC no stream do terminal** — o hook (ou o próprio agente) escreve uma sequência de
  escape **diretamente no tty do agente**; o terminal a interpreta. Funciona por SSH,
  porque vai no stream da sessão.
- O **socket local do app** continua existindo, mas só carrega o protocolo do **CLI**
  (`05` § 7); presença e notificação não passam mais por ele.

Detalhe que muda o comportamento de qualquer clone: hooks rodam **sem terminal
controlador** e com stdout capturado pelo agente, então o hook **não imprime para
stdout** — ele resolve o tty do processo pai (`ps -o tty= -p $PPID`) e faz `printf`
naquele dispositivo. Sem isso, a sequência é engolida pelo agente e o badge nunca liga.

Formato do sinal de presença (**OSC 3008**, um protocolo padronizado de “hierarchical
context signal”, não um escape privado):

```
ESC ] 3008 ; <start|end>=<agente> [ ; <metadata> ] ST
  metadata de presença: event=<evento>[;pid=<pid>][;retomar=<base64>]
  metadata de notifica : kind=notify;title=<base64>;body=<base64>
```

Regras do formato:

- `<agente>` é o id do agente (1–64 bytes ASCII imprimível); o app **atribui o evento à
  superfície que recebeu**, não a um id vindo na mensagem — payload não consegue forjar
  outro worktree.
- `event` ∈ `session_start`, `session_end`, `busy`, `awaiting_input`, `done`, `idle`,
  `error`, `compacting`. `done` é "terminou o turno" (verde até você olhar); `idle` é
  ociosidade ou turno abortado (cinza). Evento desconhecido é descartado;
  `event`/`kind` repetidos no metadata invalidam a mensagem (não vale o “último ganha”).
- `pid` só vai no fio quando o hook rodou no **mesmo host** e o pai resolveu; ele alimenta o
  sweep de liveness. No hook shell o gate é `ARAPUA_SOCKET_PATH`; no módulo do Pi, que roda na
  aba local do app, o `process.pid` vai sempre que `ARAPUA_SURFACE_ID` está presente.
- Emissão é no-op fora de uma superfície do app (gate `ARAPUA_SURFACE_ID`).
- **Ciclo de vida do módulo do Pi:** `agent_start` → `busy`; `ui_prompt_start` →
  `awaiting_input` (com notify rico carregando o título da pergunta); **`ui_prompt_end`**
  devolve para `busy` (run ativo) ou `idle` (fora de run) — sem isso a pergunta deixa o badge
  preso em “aguardando” reconhecido enquanto o agente trabalha; `message_end` guarda o erro do
  último turno e `agent_settled` emite `error` (falha), `idle` (abortado) ou `done`;
  `compaction_start`/`compaction_end` viram `compacting`/`busy` ou `idle`.
- **Heartbeat:** o módulo do Pi reemite o estado atual (só presença, sem notify rico) a cada
  5 s. O app ignora estado repetido (não notifica nem reacende o badge reconhecido), então uma
  transição perdida por app fechado, hibernação ou troca do leitor passivo converge sozinha.
- `retomar` (base64) é o comando que reabre a conversa do agente depois de um reboot:
  `pi --session <id>` no `session_start` do Pi, `claude --resume <id>` no `SessionStart`
  do Claude. Fica na aba (persistido no `state.json`) e é o argv do `zmx attach` na volta.
  Só é aceito quando o binário é o **próprio** agente, ele está na lista de retomáveis
  (`pi`, `claude`, `codex`, `opencode`), o comando tem até 256 bytes e nenhum metacaractere
  de shell — ele vira **argv** (`pi --session <id>`, sem `sh -c` no meio), e o sinal vem de
  dentro do terminal. Na volta o comando é validado de novo, porque agora ele vem do disco.
- Sinais não são autenticados: o pior caso é um badge/notificação espúria (texto é
  sanitizado e cortado do lado do app) ou um comando de retomada do próprio agente.
- Origem que fala o protocolo nativamente reporta presença por **OSC 7501** (program
  status): `idle`, `done`, `working`, `blocked`, `error`, `clear` — ver `05` § 4.2.

Notificação rica: o mesmo OSC 3008 carrega `kind=notify;title=<b64>;body=<b64>`.
O corpo é extraído do JSON do hook (`message`, `last_assistant_message`,
`assistant_response`, nessa ordem), truncado (~1000 bytes) para caber no buffer do
terminal; título ~160 bytes. Base64 padrão é usado porque não contém `;` nem `%`,
então o payload é seguro para o `printf` e para o parser.

### 5.3 Badges

- Uma cor por estado, sem exceção: ocioso (cinza), trabalhando e compactando (azul),
  aguardando você (amarelo, o `ask` do agente), terminou o turno (verde), erro (vermelho).
- O verde/amarelo/vermelho valem enquanto o estado não foi **reconhecido**; entrar na
  superfície reconhece e a marca volta a cinza (azul de trabalhando não depende do foco). O
  registro continua guardando o estado de origem (o `7501` segue bloqueado até reportar outra
  coisa).
- O chip do agente mostra **só** o estado; não existe ponto nem anel de não lida na marca
  (a não lida fica na dica, no ponto agregado da linha e no popover).
- Sidebar: até 3 marcas por linha, **uma por agente**; o estado mais urgente vence
  (`erro` > `aguardando` > `concluído` > `compactando` > `trabalhando` > `ocioso`).
- Aba: marca do agente + estado.
- Não há card inferior de instalação (a seção `agentes` de Configurações faz esse papel).
- Desligáveis: `agentPresenceBadgesEnabled`.
- Um agente morre sem avisar → o **sweep de liveness** remove o registro (checa `pid`s;
  evento sem pid nunca é varrido).

---

## 6. Notificações

### 6.1 Fontes

| Fonte | Origem |
|---|---|
| **Bell** do terminal (BEL) | shell/programa |
| **OSC 9** (notificação de desktop do agente) | agente |
| **Notify rico** (OSC 3008 `kind=notify`) | hooks instalados |
| **Presença** (aguardando input / concluído / erro) | hooks ou OSC 7501 |

### 6.2 Regras

- Título e corpo são **sanitizados** (sem caracteres de controle) e limitados em
  tamanho: título 200 escalares, corpo 1000; quebra de linha e tab viram espaço.
- **Carrinho de mão entre o OSC 9 do agente e o notify rico:** o OSC 9 é **segurado por
  0,5 s** esperando um notify rico do mesmo evento; se o rico chega, o OSC 9 é
  descartado; se não chega, o OSC 9 dispara. Depois de um notify rico, OSC 9 da mesma
  superfície é suprimido por mais 0,5 s. O OSC 9 em formato ConEmu (primeiro campo
  numérico 1–12) não é notificação e é descartado.
- **OSC 7501** só notifica em **mudança de estado do registro raiz** para `done`,
  `blocked` ou `error`, no máximo uma vez a cada 3 s por superfície; `blocked` ganha
  corpo conforme o tipo (`permission`, `question`, `auth`). Repetir o mesmo estado não
  notifica de novo.
- **Presença (`concluído`/`aguardando`/`erro`)** entra no mesmo carrinho de 0,5 s do `OSC 9`:
  o notify rico do mesmo evento substitui (com o corpo real); se o rico não chegar (ou estiver
  desligado), fica o aviso de presença (“terminou o turno”, “aguardando você”, “programa com
  erro”). Estado repetido (heartbeat, reenvio de `ui_prompt_start`) não notifica de novo.
- Retenção por worktree: 100/200/500/1000/ilimitado (padrão 200). Ao estourar, as mais
  antigas caem.
- "Silenciar para a superfície ativa": se a superfície que emitiu está focada e visível,
  não notifica nem toca som.
- Badge na linha: a marca do agente colorida pelo estado (o clique abre o popover); as não lidas
  da worktree, com ou sem agente, viram um **ponto agregado com contagem** (também clicável).
  Não há contador de bandeja.
- `jumpToLatestUnread` (`Ctrl+Alt+U`): vai para a notificação não lida mais recente,
  selecionando worktree/aba/superfície; se a superfície não existe mais, avisa e mantém
  a seleção.
- **Sem som** e **sem notificação de sistema**: a notificação é só in-app.
- Estado lido/não lido por notificação; "marcar todas como lidas" com contagem. Entrar na
  superfície (trocar de aba, focar o painel) marca as notificações dela como lidas — a marca do
  agente volta à cor de presença.
- **Não existe** "mover worktree notificado para o topo".
- Notificação gerada por aba **hibernada** é normal: quem a extrai do stream é o leitor
  passivo (`05` § 2.3), não o renderizador.

---

## 7. Pull requests / forges

**Fora do escopo** (a fase 8 foi descartada): não há PR/MR, checks, fila de merge, veredito de
prontidão nem ações de merge. O que existe de GitHub é a **conta por projeto** — detalhada em
[07-github-por-projeto.md](07-github-por-projeto.md) e no `05` §5: o chip da barra de título lê as
contas do `gh`, grava a escolha em `github.json` (só o login) e aplica por env (`GH_TOKEN` +
`GIT_AUTHOR_*`/`GIT_COMMITTER_*`) nas abas novas do repositório.

## 8. Explorador de arquivos (inspetor)

**Fora do escopo**: não existe inspetor de arquivos (lazygit e superfile cobrem). O inspetor de
git mostra o resumo local (branch, ahead/behind, `+N/−N`, conflitos) — `02` §4.1.

## 9. Command palette

- Busca fuzzy sem acento sobre título e subtítulo, incluindo o atalho (buscar `ctrl+alt+r` acha o
  split).
- Recência: os últimos itens usados sobem (`palette.json`, teto de 40, debounce de 2 s).
- Executa o catálogo do `Root::itens_da_paleta`; itens que exigem contexto ficam **desabilitados
  com o motivo** (não ocultos).
- `Ctrl+Alt+P` abre; `Ctrl+Alt+K` abre já filtrado por worktree.
- **Não existem**: comandos do Ghostty (não há Ghostty embutido) e "abrir repositório" (ficava
  ambíguo com "abrir pasta no gerenciador"; abrir repositório é o `+` do cabeçalho da sidebar).

---

## 10. CLI e deeplinks

Ambos são a mesma superfície de controle: um deeplink é um comando, e o CLI apenas
monta e envia esse deeplink por um socket.

### 10.1 Comandos

Entregues (`control::cli`): `open`, `socket`, `surface` (substituição), `agent` (atualização/
integração), `help`, e

| Comando | Subcomandos e flags |
|---|---|
| `tab` | `list` (`-f` só a focada), `new` (`-i/--input`, `--id`, `--title`, `-p`), `focus` (aba, `-p` painel ou `-d` direção), `close`, `rename -t`, `send -i` (digita e dá Enter) |
| `pane` | `list` (`-f`), `focus` (`-p` ou `-d`), `split` (`-d h\|v`, `-i`, `--id`), `close` |

- Todo comando aceita **alvo por id** ou usa o **contexto da sessão** (`ARAPUA_WORKTREE_ID`,
  `ARAPUA_TAB_ID`, `ARAPUA_SURFACE_ID`): `arapua tab new` dentro de uma aba cria naquele worktree.
- `--timeout` (`0` = infinito) e saída em texto/TSV para scripts.
- **Não existem** `worktree`, `repo` e `settings` (nem as flags de aparência/status de worktree).
- O binário é o mesmo do app (`argv[1]` decide o modo), então não há CLI separado para instalar.

### 10.2 Deeplinks

`arapua://<host>/<caminho>?query`, com rotas de **worktree, aba, painel e settings** (o
`control::deeplink` faz ida e volta com percent-encoding de id). O CLI monta o deeplink e manda
pelo socket `$XDG_RUNTIME_DIR/arapua/pid-<pid>`; o `Root` drena no laço de 8 ms e responde na mesma
conexão. Um pedido que não cabe numa URL não cabe no CLI.

**Não existem** rotas de `repo`/`worktree-new`, de aparência e de script.

### 10.3 Política de ações automatizadas

`automatedActionPolicy` (`cliOnly` padrão, `never`, `always`): a ação **sensível** —
apagar worktree e **digitar texto na PTY** (`send`/`new`/`split` com `input`) — pede confirmação em
diálogo quando a política não autoriza. Existe porque um deeplink pode vir de qualquer app: um
link num navegador não pode executar comandos no shell sem o usuário confirmar.

## 11. Atualizações

**Não existe**: nenhum canal, checagem ou download.

## 12. Licença

**Não existe**: o projeto é `MIT OR Apache-2.0`, sem gate de worktrees.

## 13. Telemetria e crash reporting

**Não existem**: nada sai do app.

## 14. Hotkey global

**Não existe**: nenhum atalho global (o caminho é `arapua open` ou o keybinding do compositor).

## 15. Referências in-app

**Não existem** telas de referência de deeplink/CLI: a ajuda é o `arapua help` no terminal.

## 16. Skills e instalação auxiliar

O instalador de agente (`arapua agents install`) escreve o hook de presença. Além dele,
`arapua agents skill|mcp list|install|remove [agente] [--dry-run]` e Configurações → `agentes`
instalam/removem a skill `arapua` e o servidor MCP local `arapua` (`arapua mcp`) nos quatro
agentes (`claude`, `codex`, `opencode`, `pi`), com marca de ownership (`ARAPUA_MANAGED`/comentário
no TOML) e sem tocar em servidores de terceiros; conflito de nome que não é nosso é recusado.
