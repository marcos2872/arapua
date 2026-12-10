# 01 — Conceitos, domínio e arquitetura

## 1. Hierarquia do domínio

```
Repositório (Repository)                        ← git repo OU pasta comum, sempre local
└── Worktree (Worktree)                         ← um working dir do git; numa pasta, o próprio diretório
    └── Layout (Layout)                         ← topologia de painéis de UM worktree
        └── Painel (Pane)                       ← folha de uma árvore binária de splits
            └── Abas (Tab)                      ← lista ordenada, uma selecionada
                └── Superfície                   ← a instância de terminal (1 sessão zmx + 1 Terminal)
```

Regras que essa hierarquia carrega:

- **Um worktree tem exatamente um layout** com ≥ 1 painel e ≥ 1 aba: o layout sempre nasce com
  uma aba (não existe worktree "tab-less").
- **Cada painel tem sua própria lista de abas** e sua própria aba selecionada. Não existe
  "uma lista de abas por worktree": duas abas em painéis diferentes são independentes.
- **A aba aponta para uma superfície** e o layout não sabe o que é um terminal: `core-state`
  guarda ids (`TabId`, `PaneId`) e o `Root` é quem tem o `terminal::Terminal` de cada aba
  (`Root::terminals`, criado sob demanda). Nada específico de terminal sobe para o domínio.
- **A aba/superfície é a unidade de:** sessão persistida (uma por aba, nome `app-<id>`), foco,
  notificação, badge de agente, hibernação e variáveis de ambiente exportadas para o shell.

## 2. Repositório

Um `Repository` é a coisa na sidebar, não necessariamente um repo git.

| Campo | Significado |
|---|---|
| `id` | `RepoId` opaco, **do processo** (newtype sobre `u64`, gerado no `update`) |
| `path` | caminho no disco — é a **identidade gravada** (`routes.json`, `state.json`) |
| `kind` | `Git` ou `Folder` — **classificação em tempo de execução** (`git_repo::classify`), pode mudar entre boots (uma pasta vira repo se receber `git init`) |
| `name` | título na sidebar (nome do diretório) |
| `worktrees` | lista de worktrees do repositório |
| `collapsed` | seção recolhida na sidebar (lembrado em `routes.json` por caminho) |

### 2.1 Identidade

- **Id de domínio (`RepoId`, `WorktreeId`, `TabId`, `PaneId`) é do processo**: opaco, gerado no
  `update`, nunca gravado. Referência estável entre execuções é o **caminho** (worktree) — é por
  isso que `state.json` e `routes.json` são chaveados por caminho.
- Só existe repositório **local**: o caminho absoluto é o que abre, lista worktrees e reabre no
  boot. Repositório remoto (SSH) não existe no código.

### 2.2 Repositório-pasta (folder)

Uma pasta comum é cidadã de primeira classe: ela ganha **um worktree** com o caminho da pasta e a
mesma UI (abas, scripts, pin, arquivar), menos as ferramentas git — criar worktree, por exemplo, só
aparece para `kind == Git`.

## 3. Worktree

| Campo | Significado |
|---|---|
| `id` | `WorktreeId` opaco, do processo |
| `path` | diretório da worktree — a identidade gravada |
| `name` | nome de exibição (branch, ou nome da pasta) |
| `branch` | branch, quando existe (`None` = HEAD destacado) |
| `is_main` | working dir == raiz do repositório |
| `pinned` | fixada no topo da sidebar |
| `archived` | fora do fluxo normal (vai para a seção arquivadas) |

O subtítulo da linha é derivado (`Worktree::detail`: a branch, ou "HEAD destacado"). O worktree
principal também aparece na lista, marcado como principal; o que não existe é
`createdAt`/`isMissing`/`isAttached` — worktree apagada por fora simplesmente não volta do git.

### 3.1 Estado por worktree, fora do modelo

Estado de UI e de execução vive ao lado do worktree, não dentro dele:

- **pin** e **archived** (moram no próprio `Worktree` e são de **sessão**: somem no próximo boot,
  ver `04` §1.4);
- **scripts rodando** (`Root::scripts_por_aba`, id da aba + tipo), **agente por aba**
  (`Tab.agents`, gravado no `state.json`), **notificações** (`core-state::notificacoes`, memória do
  processo), **resumo do git** (`git_repo::resumo`, cache de 3 s no inspetor);
- **não existe**: ordem manual, pull request, diff lines, progresso de criação, título/cor por
  worktree.

## 4. Layout: painéis, abas, conteúdo

- **Árvore de splits binária** (`SplitTree`): folhas são painéis, nós internos são
  divisões com direção (horizontal/vertical) e razão (0.1…0.9).
- **Foco** em um painel por vez; **split** só à direita e abaixo. **Zoom de painel e equalizar não
  existem** — "zoom" no app é o tamanho da fonte do terminal.
- **Redimensionar** move um divisor por um delta de razão (`Event::AdjustSplit`, preso em
  0.1–0.9), por atalho (`Ctrl+Alt+]`/`[`/`=`/`-`) e pelo arrasto do divisor.
- **Aba** carrega: id, título, lista de agentes (por aba, no `state.json`).
- **Título de aba**: o reportado pelo programa (`OSC 2`) ou `"terminal N"`. O reportado chega ao
  layout por `Event::SetTabTitle` (o `rename` do CLI também usa esse evento); não há título
  customizado separado.
- **Não existe**: window mode, arrastar aba entre painéis, split na borda, cor de tint por aba.

## 5. Superfície: sessão vs. renderização

Duas coisas distintas, frequentemente confundidas:

| Conceito | O que é | Vive em |
|---|---|---|
| **Sessão** | processo do shell dentro do daemon `zmx`, nomeada `app-<id da aba>` | processo externo (`zmx`) |
| **Superfície** | o objeto que renderiza e interpreta o stream, com grid, cursor, scrollback em memória | processo do app (`terminal::Terminal`) |

O app **não é pai** dos shells. Ele faz `zmx attach app-<id>`; se a sessão não existe, ela é
criada. Ao reabrir, o mesmo nome reata. Isso é o que faz "quitar o app perde nada". O comando de
retomada do agente (`pi --session …`, `claude --resume …`) entra como argv do `zmx attach` — só na
criação da sessão.

Cada superfície exporta variáveis para o shell (ver `04`), entre elas os IDs de
repositório/worktree/aba/superfície e o caminho do socket do CLI, para que comandos
rodados *dentro* do terminal apontem para a sessão certa por padrão.

### 5.1 Superfície viva, dormente e sem renderizador

Três estados, e a diferença entre eles é comportamento visível:

| Estado | Renderizador | Sessão `zmx` | O que ainda funciona |
|---|---|---|---|
| **viva** | existe (grid, cursor, scrollback em memória) | viva | tudo; eventos chegam pelo parser do `ghostty-vt` |
| **dormente / hibernada** | liberado para economizar memória | viva | título, sino, notificações, presença e fim de comando continuam chegando: o app mantém um **cliente passivo** no socket da sessão e varre os escapes do stream sem emulador (ver `05` § 2.3) |
| **sem sessão** | não existe | morta | nada; a aba mostra o estado vazio do painel |

Corolários que um clone precisa preservar:

- hibernar é **só** liberar o `Terminal` (a PTY do `zmx attach` sai, a sessão no daemon fica);
  matar a sessão é outra operação (fechar aba, parar script, remover repositório);
- uma aba hibernada ainda pode gerar notificação e ainda muda o badge de agente — por
  isso o watcher dormente é obrigatório, não um luxo;
- ao focar, o renderizador é recriado e reata à mesma sessão; o que chegou enquanto
  dormente não é reproduzido (só o que o watcher extraiu do stream).

## 6. Arquitetura em camadas (e o que preservar)

O original usa *The Composable Architecture*: um único estado de app, ações
serializáveis, reducers puros, efeitos explícitos, dependências injetadas. Para o porte,
o que importa não é a biblioteca, é o **contrato arquitetural** que ela impõe:

1. **Estado único e observável**, com sub-estados compostos: `core_state::State` tem `layout`,
   `layouts` (um por worktree), `repositories`, `selected_worktree`, `focused`, `notificacoes`,
   `scripts` e `last_error`. O que é de tela (overlay, terminais vivos, seleção, larguras, recência
   da palette) mora no `Root`.
2. **Toda mutação é uma ação nomeada**, com payload — nada de mutação ad-hoc de fora.
3. **Efeitos (I/O) só nos "clients"**: `update` é puro e devolve `Command`; quem executa é o
   `Root::run` (git, zmx, scripts). Em teste, o `update` roda sem tocar em disco.
4. **Nenhuma notificação entre reducers.** Comunicação é por ação pai/filho ou delegate.
5. **Pós-`dispatch`**: o `Root` faz o que depende do estado+janela — restaurar layouts
   pendentes, gravar `routes.json`, esquecer terminais de abas fechadas, atualizar o contexto da
   barra de título.
6. **Observação estreita**: o que redesenha a cada 8 ms é só o laço de leitura (cursor, título,
   badges); o desenho do terminal tem cache por linha (`ui/terminal_view::CacheDeLinhas`), então
   um tick de badge não re-shapeia a grade.

### 6.1 Camadas

| Camada | Responsabilidade | No arapua |
|---|---|---|
| `App/` | cenas, menus, título de janela, painéis auxiliares | `crates/arapua` (`Root`, `ui/*`) |
| `Features/*/Reducer` | regra de negócio e orquestração | `core-state` (`Event` → `update` → `Command`) |
| `Features/*/Views` | apresentação | `crates/arapua/src/ui/*` e `ui/kit/*` |
| `Clients/` | I/O isolado | `git-repo`, `sessions`, `terminal`, `persistence`, `control` |
| `Domain/` | modelos de valor | `core-state` (`repo`, `layout`, `agente`, `notificacoes`, `paleta`, `script`) |

### 6.2 Clients existentes (o inventário de I/O)

O que o app de referência chama de client, aqui está assim:

| Client (referência) | No arapua |
|---|---|
| `GitClient`, `WorktreeInfoWatcherClient` | `git-repo` (`worktrees`, `create_worktree`, `remove_worktree`, `resumo` por `git status`) |
| `ZmxClient`, `ZmxSessionWatcherClient` | `sessions` (`client` do `zmx`, `passivo` no socket, `osc`) |
| `TerminalClient`, integração Ghostty | `terminal` (PTY + `ghostty-vt`) |
| `WorkspaceClient` | `file_manager`/`xdg-open` e o seletor do portal (`ashpd`) |
| `RepositoryPersistenceClient`, preferências | `persistence` (`state.json`, `routes.json`, `config.json`, `agents.json`, `github.json`, `palette.json`, scripts) |
| `DeeplinkClient`, CLI | `control` (`socket`, `proto`, `deeplink`, `cli`, `politica`) |
| `AgentIntegrationClient` | `arapua/src/agente.rs` (instaladores) + `github.rs` (conta do `gh`) |
| `SystemNotificationClient`, `NotificationSoundClient` | **não existem**: a notificação é in-app (`core-state::notificacoes`), sem som e sem notificação de sistema |
| `FileExplorerClient` | **não existe** (lazygit/superfile cobrem) |
| `ForgeClient`, `UpdaterClient`, `AnalyticsClient`, `LicenseClient` | **não existem** (fora do escopo) |

## 7. Os quatro estados de atenção do agente

Base do produto. Por **(aba, agente)** — `Tab.agents`, gravado no `state.json`:

| Estado (`Presenca`) | Significado | Como sai |
|---|---|---|
| `Trabalhando` | turno/ferramenta rodando | próximo evento |
| `Aguardando` | o agente parou esperando você | foco na aba → `Ocioso`, ou próximo evento |
| `Ocioso` | nada pendente | — |
| `Concluido` | terminou o turno e o resultado ainda não foi visto | foco na aba |
| `Erro` | o turno morreu | só `Trabalhando` (novo turno), `session_start` ou foco explícito limpam; **pegajoso** |
| `Compactando` | compactando contexto (transiente) | próximo evento ou `session_start` |

A urgência (`agente::urgencia`) ordena o badge de cada agente: `Erro` > `Aguardando` >
`Concluido` > `Compactando` > `Trabalhando` > `Ocioso`.

Detalhes que mudam comportamento na UI:

- Só `Erro`, `Aguardando` e `Concluido` contam como "precisa de você"; o que precisa de você
  aparece na própria linha (marca do agente + ponto de não lidas), sem duplicar a worktree.
- Um agente **ocioso** com badge visível ainda mantém a linha na seção do repositório.
- Todos os registros têm PIDs; um *sweep* periódico de liveness remove agentes mortos
  (para não deixar badge fantasma após crash).
- O estado é persistido no quit e restaurado após verificação de liveness fora da
  thread de UI.

## 8. Classificação da sidebar

A worktree aparece **uma vez**, na seção do seu repositório. O que pede atenção — agente em
`Erro`/`Aguardando`/`Concluido` ou notificação não lida — aparece na própria linha: marca por
agente e ponto agregado com contagem (`02` §2.3). Não há seção derivada `ativas`, nem `hoisting`
por presença ou notificação: duplicar a linha duplicava alvo de clique e badge.

O badge é **um por agente**: `agente::resumo` agrupa por (agente, origem) e fica com o estado mais
urgente. A ordem dentro de cada seção é a de entrada (worktree principal primeiro); arquivadas vão
para o próprio grupo, e **pin vence arquivado** (`Worktree::bucket`).

**Pinned** contém tudo o que foi fixado. Ordenação por "prioritize unread", severidade composta
de 11 níveis e separação por branch **não existem**.

## 9. Convenções transversais que geram comportamento visível

| Convenção | Como está no arapua |
|---|---|
| Todo log passa por um logger central, nunca `print` | `arapua/src/log.rs`: fila em memória com teto de 1000 linhas, filtro por nível na aba `dev` e espelho no stderr |
| Nada de `sleep` em teste; tempo vem por parâmetro | `proxima_gravacao`, `Event::LiberarPendentes { agora }`, `Instant` guardados no `Root` |
| Ação de teclado declarada num lugar só | `actions!` em `actions.rs`, atalho em `keymap::Shortcut::ALL`; chord resolve em `keymap::resolve` e não vaza para o shell |
| Cor e medida num lugar só | `theme.rs` (`Palette` + constantes); componente que escreve `px`/hex solto é bug |
| Id de elemento único | id do dono no id do elemento (`pane-new-tab-<pane>`); repetido com id fixo faz o clique cair no primeiro |
| Decode tolerante | `persistence`: campo inválido derruba o campo, arquivo corrompido vira `*.corrupt` |
| Timeout em processo externo | `zmx` com teto de 5 s; `git`/`gh` em thread quando o I/O trava |

## 10. Vocabulário (para manter nomes consistentes no clone)

| Termo | Significado |
|---|---|
| **worktree** | diretório de trabalho git nesta lista (não o comando git) |
| **pane** | folha da árvore de splits; dono de uma lista de abas |
| **tab** | uma aba dentro de um painel |
| **surface** | instância de terminal = uma sessão |
| **pinned** | fixado pelo usuário |
| **archived** | arquivado (fora do fluxo normal) |
| **retomada** | comando que reabre a conversa do agente (`pi --session …`), vindo do `OSC 3008` |
| **dormente** | aba oculta que perdeu o `Terminal` mas mantém o leitor passivo da sessão |
