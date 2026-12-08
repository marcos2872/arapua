# 03 — Catálogo de funcionalidades e regras de comportamento

Cada seção lista **o que existe** e **as regras que definem o comportamento correto**.
Onde há número, ele é o padrão do produto.

---

## 1. Repositórios

### 1.1 Adicionar

| Entrada | Comportamento |
|---|---|
| Abrir repositório ou pasta (`⇧⌘O`, seletor de diretório, múltipla escolha) | aceita N caminhos; cada um é classificado em git ou pasta; pastas inexistentes/ inválidas entram como falha com mensagem |
| Adicionar repositório remoto (`⇧⌘K`) | formulário `user@host[:porta]` + caminho remoto; valida conectividade antes de adicionar; depois de adicionado, dá para **editar a conexão** (servidor/porta/usuário/caminho) sem remover o repositório |
| Clonar repositório | URL remota + pasta de destino (lembra o último destino); o resultado entra como repositório-pasta/git |
| Deeplink `repo/open` / CLI `repo open` | idem, por caminho absoluto |
| Deeplink `repo/worktree-new` / CLI `repo worktree-new` | cria worktree num repo existente |

- Adicionar é **idempotente**: reabrir um caminho já listado apenas o seleciona.
- O conjunto de raízes é persistido (`routes.json`: `local` e `remote`).
- Falha de carga não remove a raiz: a linha fica visível com o erro e a opção de remover.

### 1.2 Atualização

- Refresh completo (manual `⇧⌘R` ou periódico) relista worktrees, branches, PRs, diffs.
- Um **watcher de sistema de arquivos** observa o working directory de cada worktree e
  dispara refresh quando muda algo relevante (eventos filtrados para não reagir a ruído
  como `.git` interno, arquivos ignorados etc.).
- Refresh em segundo plano é configurável (`automaticRepositoryRefreshEnabled`,
  padrão ligado) e existe para poder desligar em ambientes onde ele causa prompts de
  passphrase SSH ou rate limit de API.
- Worktrees remotos resolvem por SSH de forma assíncrona, uma linha por vez, com
  spinner e falha por repo.

### 1.3 Remover

| Alvo | Ações possíveis | Efeito no disco |
|---|---|---|
| Worktree git | Deletar | remove o diretório `.git`-administrado e, se configurado, a branch local |
| Worktree git | Arquivar | mantém o disco; esconde da lista |
| Repositório git | Remover | **só sai do app** (unlink) |
| Repositório-pasta | Remover | só sai do app, **ou** mover a pasta para a lixeira |

- Remoções em lote: agrega falhas e mostra **um** alerta consolidado no final.
- Remover o worktree selecionado re-seleciona um vizinho determinístico.

### 1.4 Bloqueio de ambiente git

Se o git estiver quebrado de forma global (ex.: licença do Xcode não aceita, binário
ausente), o app **não** mostra cada repo como "quebrado": mostra um banner de ambiente
com o remédio, e as seções ficam em estado "bloqueado".

---

## 2. Worktrees

### 2.1 Criar

Dois modos:

- **Rápido** (`promptForWorktreeCreation = false`): nome aleatório
  `<adjetivo>-<animal>` (ex.: `swift-otter`), base = branch padrão do repo.
- **Com prompt** (padrão `true`): diálogo com nome da branch (com validação de
  duplicidade em tempo real), base ref (lista de branches locais + remotos do repo),
  upstream (automático / sem upstream / ref explícita), "fetch origin antes", diretório
  de destino (nome e diretório pai, com prévia do caminho final), pin opcional.

Regras:

- **Base ref**: se a config do repo define `worktreeBaseRef`, ela vence o default.
- **Upstream**: automático (git decide), sem upstream, ou ref explícita
  (`--set-upstream-to`).
- **Diretório**: base global (`defaultWorktreeBaseDirectoryPath`) → override do repo →
  `~/.arapua/repos/<nome-do-repo>/<branch>`. Nome e diretório pai sobrescrevem o final
  do caminho; barras na branch criam subpastas.
- **Pré-voo**: checa se o caminho já existe e se a branch já existe; recusa com
  mensagem específica antes de tocar no disco; limpa o que criou se falhar no meio.
- **Cópia de arquivos**: opcionalmente copia arquivos **ignorados** e/ou **não
  rastreados** do worktree principal para o novo (só local). A cópia pode ser
  **filtrada** por um arquivo de exclusão em camadas (`arapuaignore`, ver `05` § 1.4);
  quando o filtro está ativo, quem copia é o app — não o helper `wt` — para que a
  exclusão não seja atropelada por uma cópia não filtrada.
- **Progresso**: linha provisória na sidebar com estágios
  `Lendo branches locais → Escolhendo nome → Checando modo do repositório →
  Resolvendo base ref → Fetching → Criando` e, dentro do último estágio, a última linha
  de saída do comando ou o resumo da cópia (ignorados / não rastreados).
  Cancelável (a linha some na hora; a limpeza vem quando o processo termina).
- **Nomes aleatórios**: se todos os pares adjetivo-animal já existirem, a criação rápida
  falha com mensagem explícita (não repete nome nem sobrescreve). Um nome em criação por
  outro fluxo também é reservado: o mesmo branch não pode estar em duas criações ao mesmo
  tempo.
- **Em segundo plano**: cria sem roubar a seleção.
- **Pin imediato**: opcional, na criação.
- **Ao terminar**: abre a primeira aba e roda o **setup script** (se existir) naquela
  aba.

### 2.2 Ciclo de vida

| Ação | Regra |
|---|---|
| Pin / unpin | move para o topo do bucket; ordem manual preservada |
| Arquivar | roda o **archive script** (bloqueante) antes; esconde da lista; grava data |
| Desarquivar | volta ao bucket normal |
| Auto-delete | opcional: arquivados com mais de N dias são deletados automaticamente |
| Deletar | roda o **delete script** (bloqueante) antes; remove o diretório; opcionalmente deleta a branch |
| PR merged | ação configurável: não fazer nada, arquivar, ou deletar (global + override por repo) |
| Renomear branch | reescreve o ref e atualiza o nome exibido |
| Aparência | título e cor customizados (também via CLI/deeplink) |

Arquivar/deletar rodam scripts **bloqueantes**: o app abre uma aba especial, mostra
título (`Archive Script` / `Delete Script`), ícone e cor, espera o exit code, e só então
aplica. Falha do script aborta a operação (com alerta).

### 2.3 Histórico de seleção

- Voltar/avançar (`⌃⌘←/→`) percorre a ordem em que os worktrees foram selecionados.
- Ao remover um item do meio, o histórico se ajusta sem apontar para o vazio.

### 2.4 Seleção múltipla

- `⌘`/`⇧`-clique seleciona vários; o detalhe vira um resumo agregado.
- Ações em lote: arquivar, deletar, pin/unpin. Cada alvo é processado
  independentemente; falhas agregadas num único alerta.
- **Uma seleção é só de worktrees ou só de pastas**: repositórios-pasta e worktrees git
  não compartilham ações, então misturar os dois desabilita o lote (com mensagem) em vez
  de oferecer uma ação que falharia em metade dos alvos.

---

## 3. Terminal, abas e painéis

### 3.1 Abas

- Nova aba (`⌘T`) herda o diretório de trabalho da superfície focada.
- Aba nova de um worktree recém-aberto é criada automaticamente (com setup script).
- Título: custom > reportado pelo programa > `"<prefixo> N"` (prefixo = nome do
  worktree; o número é o próximo livre considerando as abas existentes).
- Renomear (`⌃⇧R`) abre edição inline; título vazio volta ao título automático.
- Fechar (`⌘W`): pode pedir confirmação conforme `confirmCloseTab`
  (`busy` = só se houver trabalho que seria interrompido; `always`; `never`).
  "Busy" é decidido pelo terminal (processo em foreground / estado do shell), não pelo
  app.
- Fechar a última aba não fecha o worktree: o worktree fica vazio (estado válido).
- Arrastar aba: entre painéis, para um split novo, ou split de largura total.
- Reordenar abas por drag dentro do strip.
- Menu de contexto da aba: renomear, fechar, fechar outras, fechar à direita, fechar
  todas, mover para split, window mode.

### 3.2 Splits

- Split à direita (`⌘D`), abaixo (`⇧⌘D`), esquerda e acima (desligados por padrão).
- Cada split novo abre com uma aba nova (opcionalmente com comando inicial).
- Foco por direção (`⌥⌘←/→/↑/↓`), respeitando a geometria da árvore.
- Redimensionar (`⌥⇧⌘setas`) move o divisor na direção.
- Zoom (`⇧⌘↵`) maximiza o painel focado; segundo toque restaura.
- Equalizar (`⇧⌘=`) volta todas as razões a 50%.
- Fechar painel fecha todas as abas dele; se for o último, o worktree fica sem painéis
  (e recria um ao voltar a receber conteúdo).
- Window mode (`⇧⌘M`) move o painel para uma janela própria; reverter reintegra.

### 3.3 Sessões

- Cada superfície é uma sessão `zmx` identificada pelo UUID da superfície.
- Ao abrir um worktree com layout persistido: para cada superfície, reata a sessão com
  o mesmo UUID e cwd salvo.
- Hibernação (beta, ligada por padrão): uma aba oculta por **5 minutos** libera o
  renderizador; os 3 worktrees selecionados mais recentemente mantêm suas abas vivas
  independentemente do tempo. A sessão continua viva; ao focar, a superfície "acorda"
  (a UI avisa "hibernada, acordando; envie de novo em instantes" se o usuário digitar
  antes).
- Elegibilidade da hibernação é reavaliada a cada mudança de visibilidade: uma aba
  visível, já sem renderizador, com confirmação de fechamento pendente ou recém-
  selecionada não hiberna; quando fica inelegível no meio da janela de carência, o
  timer é **re-armado** (nunca dispara com estado velho).
- **Pressão de memória** do sistema é outro gatilho: a hibernação vira imediata e o
  orçamento de recência **encolhe para o worktree selecionado** — os outros voltam a ser
  candidatos na hora.
- Enquanto uma aba está hibernada, a sessão continua sendo **lida passivamente** (título,
  sino, notificação, presença, fim de comando); ver `01` § 5.1 e `05` § 2.3.
- Ao sair: salva todos os layouts (abas, splits, foco, títulos, cwd, agentes) e o zoom
  da fonte.
- "Encerrar todas as sessões" (`⌘W` no menu Janela com confirmação): mata as sessões
  zmx, local e remotas.
- Ao sair, se `terminateSessionsOnQuit`: destrói tudo em vez de persistir.

### 3.4 Busca

- Busca na superfície (`⌘F`), próxima/anterior (`⌘G`/`⇧⌘G`), usar seleção (`⌘E`).
- Os atalhos de busca são **do app**: o terminal não trata esses chords (o app gera
  `unbind` correspondentes na config do Ghostty para evitar conflito).

### 3.5 Comportamentos do terminal que o app controla

- Tema claro/escuro conforme a aparência do app (com opção de respeitar a config do
  Ghostty).
- Fundo translúcido opcional (vidro).
- A cromagem da janela segue o fundo reportado pela superfície (`OSC 11`).
- Copiar/colar: o app delega ao terminal, com três exceções de política:
  `OSC 52` (clipboard do terminal) é **lido sempre** e **escrito só com aprovação**;
  o pedido de clipboard do protocolo Kitty (`OSC 5522`) é **negado** até existir
  prompt de confirmação; e um pedido de escrita que chega com a superfície já
  desaparecida é descartado (sem tocar no clipboard do sistema).
- Zoom de fonte por worktree é lembrado entre sessões, junto com o layout.

---

## 4. Scripts

### 4.1 Tipos

| Tipo | Onde roda | Bloqueante? | Aparece no menu de scripts? |
|---|---|---|---|
| **setup** | primeira aba do worktree recém-criado | não | não |
| **archive** | aba própria ao arquivar | **sim** | não |
| **delete** | aba própria ao deletar | **sim** | não |
| **open-file** | ao abrir arquivo no explorador | não | não (é hook) |
| **run / test / deploy / lint / format** | aba própria | opcional (o `run` é o primário) | sim |
| **custom** (repositório ou global) | aba própria | não | sim |

Escopo: scripts do repositório **sobrepõem** os globais apenas em colisão de ID;
a lista final é `repo + globais` (os globais não aparecem duplicados).

Um repositório pode não configurar scripts (`nil` ≠ lista vazia): "não configurado"
significa que ainda não se sabe — não caia para os globais nesse estado.

### 4.2 Execução

- Cada script roda numa aba própria, com título = nome do script, ícone e cor do tipo
  (`run` = verde, `test` = amarelo, `deploy` = vermelho, `lint` = azul,
  `format` = teal, `custom` = roxo).
- Variáveis exportadas: `ARAPUA_WORKTREE_PATH`, `ARAPUA_ROOT_PATH`,
  `ARAPUA_SCRIPT_ID`, `ARAPUA_SCRIPT_KIND`, `ARAPUA_SCRIPT_SCOPE`,
  `ARAPUA_BLOCKING_SCRIPT`, `ARAPUA_FILE_PATH` (open-file), `ARAPUA_EXIT`.
- Rodar um script que já roda: foca a aba existente em vez de duplicar.
- Parar: envia sinal para o processo; `stopRunScript` para todos os de tipo `run`.
- Um worktree com script rodando sobe para a seção Active e mostra um ponto colorido na
  linha.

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

### 4.3 Menu de scripts (toolbar)

- Item primário: **Run** (primeiro script de kind `run`), com `⌘R`.
- Itens seguintes: cada script (rodar), e "Parar" para os que estiverem rodando.
- Rodapé: "Gerenciar scripts do repositório…" e "Gerenciar scripts globais…".
- O menu é reconstruído quando qualquer campo muda (nome, ícone, cor, lista) para não
  servir item obsoleto.

---

## 5. Agentes de código

### 5.1 Detecção e integração

Agentes suportados: Google Antigravity, Claude Code, Codex, Copilot CLI, Grok Code,
Hermes, Kimi Code, Kiro CLI, Oh My Pi, OpenCode, Pi.

A integração é **instalada por agente** (Settings → Developer → Agent Integrations) e
consiste em escrever hooks/plugins no diretório de configuração do agente:

| Agente | Mecanismo | Pasta |
|---|---|---|
| Claude | hooks em `settings.json` | `~/.claude` |
| Codex | hooks | `~/.codex` |
| Copilot | hooks | `~/.copilot` |
| Grok | hooks | `~/.grok` |
| Hermes | plugin | `~/.hermes` |
| Kimi | hooks | `~/.kimi-code` |
| Kiro | hooks (caminhos absolutos) | `~/.kiro` |
| Antigravity | hooks (irmãos de `~/.gemini`) | `~/.gemini/antigravity-cli` |
| OpenCode | plugin | `~/.config/opencode` |
| Pi | extensão | `~/.pi/agent` |
| Oh My Pi | extensão | `~/.omp/agent` |

- O instalador é **idempotente** e **podável**: remove duplicatas antigas e preserva
  hooks que não são dele (reconhecimento por "ownership" do comando).
- **Neste clone**: a fase 6 entrega quatro deles — Claude e Codex (hooks em JSON, marcador
  `arapua-managed-hook`) e OpenCode e Pi (plugin/extensão TS própria) — via
  `arapua agents list|install|remove`. Os outros sete entram com o mesmo instalador.
- Desinstalar remove apenas o que o app escreveu.
- Cada agente tem uma grade de **capacidades** que indica o que ele suporta:
  badge de atividade, badge ocioso, badge "precisa de input", detecção de erro,
  badge de compactação, notificações, skills.
- Pastas customizadas: agentes que não dependem de caminhos fixos aceitam uma pasta de
  config alternativa (o usuário aponta o agente para ela via env var própria do agente).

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
- `pid` só vai no fio quando o hook rodou no **mesmo host** (gate: `ARAPUA_SOCKET_PATH`
  presente) e o pai resolveu; ele alimenta o sweep de liveness.
- Emissão é no-op fora de uma superfície do app (gate `ARAPUA_SURFACE_ID`).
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
  (a não lida fica na dica e no popover).
- Sidebar: até 3 avatares de agente sobrepostos por linha; o estado mais urgente do
  agente vence (`erro` > `aguardando` > `concluído` > `compactando` > `trabalhando` > `ocioso`).
- Aba: marca do agente + estado.
- Card inferior: prompt de instalação quando alguma integração está ausente ou
  desatualizada.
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
- Retenção por worktree: 100/200/500/1000/ilimitado (padrão 200). Ao estourar, as mais
  antigas caem.
- "Silenciar para a superfície ativa": se a superfície que emitiu está focada e visível,
  não notifica nem toca som.
- Badge na linha: a marca do agente colorida pelo estado (o clique abre o popover);
  contador no ícone da menu bar.
- `jumpToLatestUnread` (`⇧⌘U`): vai para a notificação não lida mais recente,
  selecionando worktree/aba/superfície; se a superfície não existe mais, avisa e mantém
  a seleção.
- Som: 14 sons de sistema + 1 som próprio ("arapua Classic") + "nunca".
- Notificação de sistema (opcional): clicar nela segue o mesmo caminho de um deeplink.
- Estado lido/não lido por notificação; "marcar todas como lidas" com contagem. Entrar na
  superfície (trocar de aba, ciclar abas, focar o painel, trazer a worktree para a tela) já marca
  as notificações dela como lidas — a marca do agente volta à cor de presença.
- "Mover worktree notificado para o topo": opcional.
- Notificação gerada por aba **hibernada** é normal: quem a extrai do stream é o leitor
  passivo (`05` § 2.3), não o renderizador.

---

## 7. Pull requests / forges

### 7.1 Provedores

GitHub (`gh`) e GitLab (`glab`). A integração é detectada pelo CLI disponível e
autenticado; pode ser desligada por forge e sobrescrita por repositório
(`forgeID`, incluindo `"none"`).

### 7.2 Dados por worktree

- PR/MR associado à branch: número, título, estado (aberto, rascunho, merge, fila de
  merge, fechado, merged), autor, base ← head.
- Checks: nome, estado, link; contagem de sucesso/falha/pendente.
- Decisão de review.
- Fila de merge (GitHub) com posição/estado.
- Linhas adicionadas/removidas do diff.
- Conflitos de merge.

Atualização: por refresh periódico em segundo plano (desligável), por refresh manual, e
por refresh “atrasado” ao focar um worktree.

### 7.3 Ações

Abrir no navegador, marcar como pronto para review, merge (estratégia configurável:
merge / squash / rebase), fechar, copiar URL do job que falhou, copiar logs de CI,
re-executar jobs que falharam, abrir detalhes do check.

Ação ao detectar merge: nada / arquivar / deletar (global + override por repo).

Ações são **gated por capacidade do forge**, resolvida por repositório e carregada como
estado comparável (menus e palette habilitam/desabilitam de forma síncrona, sem
perguntar ao CLI no clique):

| Capacidade | GitHub | GitLab |
|---|---|---|
| Estratégias de merge oferecidas | merge, squash, rebase | merge, squash (o método é config do projeto; só squash é escolha por merge) |
| Busca de detalhes por seleção | não (o resumo já traz tudo) | sim (tier fino, busca detalhe ao selecionar) |
| Marcar como pronto | sim | sim |
| Re-executar checks | sim | sim |
| Copiar logs de CI | sim | **não** (o `glab` não tem equivalente) |
| Cobertura de review | completa (inclui aprovações pendentes) | parcial (campos de tier pago; “review requerido” pode aparecer como outro bloqueio) |
| Fila de merge | sim | não |

### 7.4 Prontidão para merge

Um único veredito derivado, com **precedência fixa** (o primeiro que bater vence):

1. conflito de merge (`CONFLICTING` / `DIRTY`);
2. review “mudanças solicitadas” (só a decisão autoritativa do forge; a heurística de
   “últimas reviews” nunca bloqueia);
3. checks falhando (com contagem);
4. bloqueio reportado pelo próprio forge, com o texto dele (ex.: “Not approved”);
5. `MERGEABLE` → mergeável;
6. caso contrário → **“verificando”**, nunca vermelho (o forge ainda não confirmou).

### 7.5 Vocabulário

O app troca o vocabulário conforme o forge, e a UI nunca ramifica por forge — lê um
objeto de vocabulário:

| Campo | GitHub | GitLab |
|---|---|---|
| Substantivo | Pull Request | Merge Request |
| Abreviação | PR | MR |
| Sigilo do número | `#` | `!` |
| Nome do CI | Checks | Pipelines |
| Destino do “abrir no navegador” | GitHub | GitLab (ou o host, em instância própria) |
| CLI de instalação | `gh` | `glab` |

As capacidades variam junto (merge queue e cópia de logs só GitHub).

---

## 8. Explorador de arquivos (inspetor)

Aparência e interações estão em `02` § 4.2. As regras de comportamento são:

- Enumera o diretório por demanda, em blocos (teto por pasta + “carregar mais”),
  ordenando pastas antes de arquivos e comparando nomes de forma *natural* (números em
  ordem numérica). Simbolismo de link é resolvido: um link para pasta é expandível.
- **Não** respeita `.gitignore`; mostra tudo exceto `.git`. O filtro de exclusão do
  produto (`arapuaignore`) pertence à cópia de arquivos na criação de worktree
  (`05` § 1.4), não ao inspetor.
- Duplo-clique: roda o `open-file script` com `ARAPUA_FILE_PATH`; se vazio, herda o
  script global; se ainda vazio, abre com o app padrão do sistema (e avisa quando
  nenhum app aceitou o arquivo).
- Operações de arquivo são **atômicas**: renomear e substituir passam por um nome
  temporário e só então trocam, restaurando o original em caso de falha; exclusão vai
  para a lixeira, não para `unlink`.
- *Stage*/*unstage* e descarte usam git de verdade por caminho; o estado visual vem de
  um snapshot de `status --porcelain` recarregado por evento, não por polling.
- Estado vazio e de erro com “Tentar de novo”; repositório remoto e worktree
  desaparecido mostram estado próprio (sem árvore).

---

## 9. Command palette

- Busca fuzzy sobre título e subtítulo, incluindo atalhos (buscar "⌘D" acha split).
- Recência: os últimos itens usados sobem (persistido).
- Executa qualquer item do catálogo (ver `02` § 5) e **comandos do Ghostty**, o que
  significa que keybinds do Ghostty são expostos como ações com nome.
- Itens que exigem seleção ficam desabilitados (não ocultos) quando não há contexto.

> **Neste clone (fase 7)**: entregue como acima menos os comandos do Ghostty (não há Ghostty
> embutido). O catálogo cobre worktrees, abas, painéis, inspetores, notificações, scripts e as
> seções de Configurações; `Ctrl+Alt+K` abre filtrado por worktree. **Abrir repositório não está na
> paleta**: ao lado de `abrir pasta no gerenciador` os dois ficavam ambíguos — abrir repositório é o
> `+` do cabeçalho `worktrees` da sidebar, que também abre na pasta do projeto em foco.

---

## 10. CLI e deeplinks

Ambos são a mesma superfície de controle: um deeplink é um comando, e o CLI apenas
monta e envia esse deeplink por um socket.

### 10.1 Comandos

```
arapua open
arapua worktree list|status|focus|run|stop|script list|archive|unarchive|delete|pin|unpin|appearance
arapua tab      list|focus|new|rename|send|move|close
arapua pane     list|focus|split|close|zoom|resize|equalize|window
arapua surface  list|focus|split|close        (deprecated)
arapua repo     list|open|worktree-new
arapua settings general|notifications|worktrees|developer|shortcuts|scripts|updates|forges|github|repo …
arapua socket
```

> **Neste clone (fase 5)**: entregues `open`, `tab list|new|focus|close|rename|send`,
> `pane list|focus|split|close` e `socket`. `worktree`, `repo` e `settings` entram junto da criação
> assíncrona de worktree; `surface` só imprime a substituição. O binário é o mesmo do app
> (`argv[1]` decide), então não há CLI separado para instalar. Ver
> [fase-5-plano.md](fase-5-plano.md).

Regras:

- Todo comando aceita **alvo por ID** ou usa o **contexto da sessão** (`$ARAPUA_WORKTREE_ID`,
  `$ARAPUA_TAB_ID`, `$ARAPUA_SURFACE_ID`), então rodar `arapua tab new` dentro de
  uma aba cria a aba *naquele* worktree.
- `--background` cria/executa sem roubar a seleção.
- `--timeout` controla quanto tempo o CLI espera o app confirmar; padrão **180 s**,
  `0` = esperar indefinidamente, e o CLI espera sempre **+5 s** além do orçamento do app
  para receber a resposta de timeout do app em vez de estourar a própria leitura.
- Saída pensada para scripts: IDs em stdout (percent-encoded quando viram coluna), listas
  em colunas/TSV.
- `--id <uuid>` opcional em criação (permite que um agente encomende uma aba e já saiba
  o endereço); sem ele, o UUID novo é impresso em stdout.

Flags por comando (as que mais importam para um clone):

| Comando | Flags |
|---|---|
| `worktree list` | `-f/--focused`, `--status <main,pinned,unpinned,archived>` (filtro), `--not-archived`, `--with-status` (coluna extra) |
| `worktree status` | `-w/--worktree`; devolve `status`, `archived`, `focused` |
| `worktree run`/`stop` | `-c/--script <uuid>` (omitido = script primário `run` / todos os `run`) |
| `worktree appearance` | `--title` (vazio limpa), `--color <nome\|#RRGGBB[AA]\|none>`; leitura devolve `title`, `color`, `displayTitle` |
| `tab list`/`pane list` | `-f/--focused` |
| `tab new` | `-i/--input`, `--id`, `--title`, `-p/--pane` (pane, aba ou conteúdo) |
| `tab send` | `-i/--input`: digita o texto **e dá Enter** (feito para prompt de agente) |
| `tab move` | `-d/--direction left\|right\|up\|down` |
| `pane split` | `-d h\|v`, `-i`, `--id`; imprime o UUID da aba nova |
| `pane focus` | `-p <token>` ou `-d <direção>` (um dos dois) |
| `pane resize` | `-d <direção>`, `--amount <pontos>` (padrão: um passo de atalho) **ou** `--ratio <0.1–0.9>` (participação do painel no split vizinho; substitui `--amount`) |
| `settings <seção>` | `general`, `notifications`, `worktrees`, `developer` (alias `codingAgents`), `shortcuts`, `scripts`, `updates`, `forges` (alias `github`), `repo <id> [scripts]`. Sem subcomando = abre nos Ajustes |

> As seções de UI são `general`, `terminal`, `notifications`, `worktrees`, `developer`,
> `shortcuts`, `updates`, `license`, `forges`, `scripts`, `repo <id>`, `repo <id>/scripts`.
> O deeplink aceita todas menos `terminal` (`license` incluída); o CLI aceita todas menos
> `terminal` e `license`. Manter essa diferença é opcional no clone — só não invente
> seção que a UI não tem.
| `surface …` | todo o grupo é **deprecated** e imprime a mensagem de substituição (`tab`/`pane`) |

> Uma `worktree` pode ser dada por id ou derivada do worktree focado; o CLI resolve id
> ausente consultando o app (`worktreeStatus`/`tabs`/`panes`/`scripts` como recursos de
> *query*, ver `05` § 7.2) — não por heurística local.

### 10.2 Deeplinks

`arapua://<host>/<caminho>?query`. Rotas: `open`, `help`, `settings[/<seção>]`,
`settings/repo/<id>[/scripts]`, `repo/open`, `repo/worktree-new`,
`worktree/<id>/<ação>[/<sub>]`, `activate?key=…`.

Ações de worktree: `select`, `run`, `stop`, `archive`, `unarchive`, `delete`, `pin`,
`unpin`, `appearance?title=&color=`, `script/<uuid>/run|stop`,
`tab/new|focus|rename|send|destroy|move`, `pane/focus|split|destroy|zoom|window|equalize|resize`,
`surface/...`.

### 10.3 Política de ações automatizadas

`automatedActionPolicy`: `cliOnly` (só o CLI confiável), `never`, `always`. Existe
porque um deeplink pode vir de qualquer app (ex.: link em página web) e disparar ações
destrutivas. Quando a política não autoriza, o app pede confirmação num diálogo
(que também tem timeout).

---

## 11. Atualizações

- Checagem automática e download automático configuráveis; canal `stable` / `beta`.
- "Verificar atualizações…" no menu do app.
- A checagem considera se a licença cobre a versão (updates de versões além do período
  exigem renovação).

## 12. Licença (regra comercial do original)

- **5 criações de worktree local gratuitas**; criação via SSH é ilimitada e gratuita.
- Depois disso, criar worktree local exige licença ativa que cubra a versão.
- Ativação por chave (`arapua://activate?key=…` ou campo em Settings → License), com a
  chave guardada no cofre de segredos do sistema (Keychain no original).
- Licença é **por máquina**: a ativação registra a máquina; existe “desativar esta
  máquina” (para mover a licença) e “gerenciar máquinas” no portal do fornecedor.
- O registro local é um *entitlement* assinado:
  `{ licenseID, deviceID, status: active|deactivated|revoked|transferred,
  updatesThrough: <dia>, revision, issuedAt, revocationReason }`. `updatesThrough`
  é o que autoriza baixar uma versão; `revoked`/`transferred` derrubam o gate na próxima
  checagem.
- Snapshot é cacheado: uma checagem que falha mantém o acesso em cache (“licença não
  verificável agora”), em vez de bloquear o app.
- Build de desenvolvimento não aplica o gate.

> Para o clone Linux, isso é uma decisão de produto independente — mas o *gate* está
> embutido no fluxo de criação (permit → criação → confirmação), então o fluxo precisa
> existir ou ser explicitamente removido.

## 13. Telemetria e crash reporting

- Analytics anônimo (PostHog) e crash reports (Sentry), ambos opt-out.
- Só uma **lista de nomes de evento permitidos** é enviada; um evento novo que não
  esteja na lista é descartado no cliente (evita vazamento acidental de payload).
- Mudanças exigem reinício (a sessão só abre uma vez por processo).
- Eventos de ciclo de vida são **debounced** (15 min) para não inflar contagem.

## 14. Hotkey global

- Atalho global opcional que alterna (mostra/oculta) a janela principal, com gravação de
  chord e detecção de conflito com outros apps.

## 15. Referências in-app

- Janela "Deeplink Reference" e "CLI Reference" (documentação executável dentro do app).

## 16. Skills e instalação auxiliar

- O app instala uma **skill** (`Resources/Skills/arapua-cli.md`,
  `arapua-deeplinks.md`) nos agentes que suportam skills, para que o agente saiba
  usar o CLI. É parte do produto: um agente precisa saber que pode criar abas/splits.
- O app instala o binário do CLI (`/usr/local/bin/arapua` ou link para o binário
  embutido no app).
