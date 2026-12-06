# 01 — Conceitos, domínio e arquitetura

## 1. Hierarquia do domínio

```
Repositório (Repository)                        ← git repo OU pasta comum; local OU remoto (SSH)
└── Worktree (Worktree)                         ← um working dir do git; numa pasta, o próprio diretório
    └── Layout (LayoutFeature)                  ← topologia de painéis de UM worktree
        └── Painel (Pane)                       ← folha de uma árvore binária de splits
            └── Abas (Tab)                      ← lista ordenada, uma selecionada
                └── Conteúdo (Content)          ← hoje sempre terminal
                    └── Superfície (Surface)    ← a instância de terminal (1 sessão zmx)
```

Regras que essa hierarquia carrega:

- **Um worktree tem exatamente um layout** com ≥ 1 painel. Sem abas, o worktree ainda é
  válido (nasce sem aba e ganha a primeira quando o app abre o conteúdo — ou fica
  "tab-less" se o bootstrap falhar; ver `worktreeCreationSettled`).
- **Cada painel tem sua própria lista de abas** e sua própria aba selecionada. Não existe
  "uma lista de abas por worktree": duas abas em painéis diferentes são independentes.
- **Cada aba tem um conteúdo**, e cada conteúdo tem uma superfície. O nível
  *content* existe para que o layout não saiba o que é um terminal (a regra de
  arquitetura é explícita: nada específico de terminal sobe para a camada de layout).
- **A superfície é a unidade de:** sessão persistida, foco, notificação, badge de
  agente, mute, hibernação e variáveis de ambiente exportadas para o shell.

## 2. Repositório

Um `Repository` é a coisa na sidebar, não necessariamente um repo git.

| Campo | Significado |
|---|---|
| `location` | local (URL no disco) ou remoto (`RemoteHost` + caminho). **Fonte única de verdade** para `id`, host e caminhos |
| `kind` | `.git` ou `.folder` — **classificação em tempo de execução**, pode mudar entre reloads (uma pasta vira repo se receber `git init`) |
| `name` | título na sidebar (nome do diretório; `.bare`/`.git` herdam o nome do pai) |
| `worktrees` | lista identificada de worktrees |

### 2.1 Identidade

O **ID é uma string derivada do local** (não um UUID):

- local: caminho absoluto (`/home/ana/code/api`);
- remoto: `<user@host:port><caminho>` (`ana@box:22/srv/api`).

Consequências de projeto que um clone precisa preservar:

- mover o repositório muda o ID → existe migração de chaves persistidas (ver `04`);
- dois paths iguais em hosts diferentes nunca colidem;
- um path remoto é *sintético*: nunca pode ir para APIs de sistema de arquivos;
  por isso o modelo expõe `localRootURL` (nil quando remoto) separado de `rootURL`.
- **Nunca** confie no ID como path sem checar o host.

### 2.2 Repositório-pasta (folder)

Uma pasta comum é cidadã de primeira classe. Ela ganha **um worktree sintético** cujo ID
é o próprio caminho da pasta, e a mesma UI (abas, scripts, pin, aparência), menos as
ferramentas git. Clonar de uma URL também cai aqui: o destino é uma pasta.

## 3. Worktree

| Campo | Significado |
|---|---|
| `id` | derivado do local (path local; `<host><path>` remoto) |
| `location` | host + working dir + root do repositório |
| `kind` | git ou folder |
| `name` | nome de exibição (branch, ou nome da pasta) |
| `detail` | subtítulo (ex.: nome do worktree) |
| `createdAt` | usado por auto-delete de arquivados |
| `isMissing` | entrada administrativa existe, diretório sumiu → ícone de aviso e ações bloqueadas |
| `isAttached` | `false` para detached HEAD e para worktrees-pasta → bloqueia ações que precisam de ref (`rename branch`) |
| `isMainWorktree` | working dir == raiz do repo (geometria fixa, calculada uma vez) |

O worktree principal (raiz) também aparece na lista: é um worktree como outro, marcado
como principal.

### 3.1 Estado por worktree, fora do modelo

Estado de UI e de execução vive ao lado do worktree, não dentro dele:

- **pin** (fixado no topo), **archived** (+ data de arquivamento), **ordem manual**;
- **scripts rodando** (IDs + cores), **agente por superfície**, **notificações**,
  **pull request**, **diff lines**, **nome de branch carregado**, **progresso de criação**;
- **aparência customizada**: título e cor (podem ser definidos por CLI/deeplink).

## 4. Layout: painéis, abas, conteúdo

- **Árvore de splits binária** (`SplitTree`): folhas são painéis, nós internos são
  divisões com direção (horizontal/vertical) e razão (0.1…0.9).
- **Foco** em um painel por vez; **zoom** maximiza um painel sem mudar a árvore;
  **equalize** devolve todas as razões para 50%.
- **Redimensionar** move um divisor numa direção por um valor (pontos ou razão).
- **Window mode**: um painel pode ser "destacado" para a própria janela; na árvore ele
  vira um *placeholder*. Não é persistido — ao reabrir, volta para dentro.
- **Arrastar aba**: uma aba pode ser movida para outro painel (drop no strip), para um
  painel novo (drop nas bordas = split) ou para a borda = split de largura total.
  O payload de arraste é um tipo de pasteboard privado; soltar em outro app não vaza nada.
- **Aba** carrega: id, título próprio (custom) + título reportado pelo terminal (live),
  ícone, cor de tint, conteúdo.
- **Título de aba** tem três camadas: `custom` (renomeado pelo usuário) > título
  reportado pelo programa (via escape sequence) > título gerado pelo app
  (`"<prefixo> N"`). O reportado é de alta frequência (UI de agente reescreve várias
  vezes por segundo) e só chega ao layout **uma vez**, no teardown.

## 5. Superfície: sessão vs. renderização

Duas coisas distintas, frequentemente confundidas:

| Conceito | O que é | Vive em |
|---|---|---|
| **Sessão** | processo do shell dentro do daemon `zmx`, com ID = UUID da superfície | processo externo (`zmx`) |
| **Superfície** | o objeto que renderiza e interpreta o stream, com grid, cursor, scrollback em memória | processo do app (`libghostty`) |

O app **não é pai** dos shells. Ele faz `zmx attach <uuid>`; se a sessão não existe, ela é
criada. Ao reabrir, o mesmo UUID reata. Isso é o que faz "quitar o app perde nada".

Cada superfície exporta variáveis para o shell (ver `04`), entre elas os IDs de
repositório/worktree/aba/superfície e o caminho do socket do CLI, para que comandos
rodados *dentro* do terminal apontem para a sessão certa por padrão.

### 5.1 Superfície viva, dormente e sem renderizador

Três estados, e a diferença entre eles é comportamento visível:

| Estado | Renderizador | Sessão `zmx` | O que ainda funciona |
|---|---|---|---|
| **viva** | existe (grid, cursor, scrollback em memória) | viva | tudo; eventos chegam pelo parser do `libghostty` |
| **dormente / hibernada** | liberado para economizar memória | viva | título, sino, notificações, presença e fim de comando continuam chegando: o app mantém um **cliente passivo** no socket da sessão e varre os escapes do stream (ver `05` § 2.3) |
| **sem sessão** | não existe | morta | nada; a aba mostra o estado vazio do painel |

Corolários que um clone precisa preservar:

- hibernar é **só** liberar o renderizador; matar a sessão é outra operação (fechar aba,
  encerrar tudo, sair com `terminateSessionsOnQuit`);
- uma aba hibernada ainda pode gerar notificação e ainda muda o badge de agente — por
  isso o watcher dormente é obrigatório, não um luxo;
- ao focar, o renderizador é recriado e reata à mesma sessão; o que chegou enquanto
  dormente não é reproduzido (só o que o watcher extraiu do stream).

## 6. Arquitetura em camadas (e o que preservar)

O original usa *The Composable Architecture*: um único estado de app, ações
serializáveis, reducers puros, efeitos explícitos, dependências injetadas. Para o porte,
o que importa não é a biblioteca, é o **contrato arquitetural** que ela impõe:

1. **Estado único e observável por feature**, com sub-estados compostos:
   `AppFeature` contém `agentPresence`, `repositories`, `settings`, `updates`, `license`,
   `commandPalette`, `terminals`.
2. **Toda mutação é uma ação nomeada**, com payload — nada de mutação ad-hoc de fora.
3. **Efeitos (I/O) só nos "clients"**, injetados: o reducer nunca chama `Process`,
   `URLSession` ou `FileManager` diretamente. Em teste, troca-se o client.
4. **Nenhuma notificação entre reducers.** Comunicação é por ação pai/filho ou delegate.
5. **Pós-reduce**: depois de aplicar uma ação, um hook central recalcula caches derivados
   (estrutura da sidebar, cache do menu, agregados) quando a ação declara que invalida.
6. **Observação estreita**: views observam a fatia mínima de estado (uma linha, um
   agregado), nunca o estado inteiro — senão cada tick de badge re-renderiza tudo.

### 6.1 Camadas

| Camada | Responsabilidade | Equivalente funcional no porte |
|---|---|---|
| `App/` | cenas, menu bar, comandos de menu, hotkey global, título de janela, painéis auxiliares | composição da janela + menus |
| `Features/*/Reducer` | regra de negócio e orquestração | controllers/view-models |
| `Features/*/Views` | apresentação | widgets |
| `Clients/` | I/O isolado: git, zmx, ghostty, forge, updates, fs, deeplink, notificações, lifecycle | serviços injetáveis |
| `Domain/` | modelos de valor | modelos |
| `Infrastructure/` | integração Ghostty (runtime, surface, bridge, chrome), socket de hooks | camada nativa do terminal |
| `Commands/` | menus do sistema | menus |

### 6.2 Clients existentes (o inventário de I/O)

`GitClient`, `WorkspaceClient` (abrir em editor/Finder), `FileExplorerClient` (listar,
mover, renomear, excluir, abrir, stage/unstage, descartar), `TerminalClient`, `ZmxClient`,
`ZmxSessionWatcherClient` (leitura passiva de sessão dormente), `ForgeClient` +
`GithubCLIClient`/`GitLabCLIClient`, `UpdaterClient` (Sparkle), `DeeplinkClient`,
`AppLifecycleClient`, `MemoryPressureClient`, `WorktreeInfoWatcherClient` (fs watcher),
`RepositoryPersistenceClient`, `SystemNotificationClient`, `NotificationSoundClient`,
`AgentIntegrationClient`, `CodingsAgents`/`AgentHookSocketServer`, `AnalyticsClient`,
`LicenseClient`/`LicenseService`.

## 7. Os quatro estados de atenção do agente

Base do produto. Por **(superfície, agente)**:

| Estado | Significado | Como sai |
|---|---|---|
| `busy` | turno/ferramenta rodando (a linha "shimmer") | próximo evento |
| `awaitingInput` | o agente parou esperando você (pergunta, plano, notificação) | foco na superfície → `idle` |
| `idle` | ocioso | — |
| `error` | o turno morreu | só `busy` (novo turno), `sessionStart` (restart) ou foco explícito limpam; **pegajoso** |
| `compacting` | compactando contexto (transiente) | próximo evento ou `sessionStart` |

Detalhes que mudam comportamento na UI:

- `busy` e `compacting` contam como "trabalhando" (linha animada).
- `error` e `awaitingInput` contam como "precisa de você" (pula para o topo).
- Um agente **ocioso** com badge visível ainda mantém a linha na seção Active.
- Todos os registros têm PIDs; um *sweep* periódico de liveness remove agentes mortos
  (para não deixar badge fantasma após crash).
- O estado é persistido no quit e restaurado após verificação de liveness fora da
  thread de UI.

## 8. Classificação da sidebar (hoisting)

A seção **Active** é derivada, não manual. Uma linha entra se tiver qualquer um destes
sinais: notificação não lida, agente aguardando, badge de agente, script rodando.
A ordem de severidade (mais grave primeiro):

```
errored
unread+awaiting+running
unread+awaiting
unread+agent+running
unread+agent
unread+running
awaiting+running
awaiting
agent+running
agent
running
```

E a ordenação dentro de cada seção: alfabética por branch (case-insensitive, `ID` como
desempate determinístico), com linhas com notificação não lida flutuando para o topo
quando "prioritize unread" está ligado.

**Pinned** contém tudo o que foi fixado (classificado ou não). **Active** descarta o que
não classifica.

## 9. Convenções transversais que geram comportamento visível

| Convenção do original | Efeito observável que o clone precisa reproduzir |
|---|---|
| Todo log passa por um logger central (`logger central`), nunca `print`/`os.Logger` | log estruturado por subsistema, com níveis; em release vai para o log do sistema |
| Nada de `Task.sleep` em teste; relógio injetado | debounces e timeouts testáveis (refresh, ACK do CLI, ack de confirmação) |
| Ações de menu embrulhadas em `FocusedAction` com token | menu nativo só reconstrói quando algo exibido muda (evita reconstrução a cada frame) |
| Caches derivados no pós-reduce | sidebar/palette/menu não recalculam em O(n) por render |
| Decode tolerante | um campo inválido derruba o campo, não o arquivo inteiro |
| Timeouts em todos os processos externos | `zmx` 5 s, `git`/redes com timeout, SSH com `ConnectTimeout` |

## 10. Vocabulário (para manter nomes consistentes no clone)

| Termo | Significado |
|---|---|
| **worktree** | diretório de trabalho git nesta lista (não o comando git) |
| **pane** | folha da árvore de splits; dono de uma lista de abas |
| **tab** | uma aba dentro de um painel |
| **surface** | instância de terminal = uma sessão |
| **hoisting / Active** | promoção de linhas para as seções globais do topo |
| **pinned** | fixado pelo usuário |
| **archived** | arquivado (fora do fluxo normal, com auto-delete opcional) |
| **blocking script** | script que precisa terminar antes da ação seguir (setup, archive, delete) |
| **forge** | provedor de PR/MR (GitHub, GitLab) |
