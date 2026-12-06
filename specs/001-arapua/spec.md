# Especificação de Produto: arapua — centro de comando nativo para agentes de código

**Feature**: `001-arapua`

**Criado**: 2026-12-06

**Status**: Rascunho

**Entrada**: pedido do usuário — portar o mapeamento de origem (codinome *Agterm*, app macOS de referência, antigo `linux-port/`) para uma especificação de produto, com o desenvolvimento na stack descrita em `lib.txt` (Rust + GPUI + `libghostty`). Todo o material foi portado para esta pasta e normalizado.

---

## 1. Contexto

O **arapua** é um terminal nativo de desktop que organiza o trabalho de vários agentes de código
(Claude Code, Codex, Copilot, OpenCode, Pi, entre outros) rodando **em paralelo**, cada um no seu
próprio *git worktree*. A janela é um centro de comando: sidebar de repositórios/worktrees,
painel de terminal com abas e splits, três inspetores (git/PR, arquivos, notificações), command
palette, CLI e deeplinks.

Dois diferenciais sustentam o produto:

1. **Sessões persistentes** — cada superfície de terminal vive num daemon de sessão (`zmx`).
   Fechar o app, reiniciar a máquina ou cair o SSH não perde nada: ao voltar, cada sessão reata
   com scrollback.
2. **Presença de agente** — o app detecta qual agente está em cada painel e mostra um badge vivo
   (trabalhando / aguardando você / ocioso / erro), inclusive por SSH, porque o canal de eventos é
   o próprio stream do terminal (OSC).

**Sobre o nome**: *arapuá* (*Trigona spinipes*) é uma abelha nativa do Brasil, sem ferrão, que
trabalha em enxame — a mesma ideia do produto: muitos agentes trabalhando em paralelo sob um
único comando. O nome substitui o codinome `Agterm` do app macOS de referência em **todos** os
identificadores técnicos:

| Identificador | App de referência (`Agterm`) | arapua |
|---|---|---|
| Binário do CLI | `agterm` | `arapua` |
| Scheme de deeplink | `agterm://` | `arapua://` |
| Prefixo de variáveis de ambiente | `AGTERM_` | `ARAPUA_` |
| Configuração | `$XDG_CONFIG_HOME/agterm/` | `$XDG_CONFIG_HOME/arapua/` |
| Estado de UI | `UserDefaults` | `$XDG_STATE_HOME/arapua/state.json` |
| Base padrão de worktrees | `~/.agterm/repos/` | `~/.arapua/repos/` |
| Config por repositório | `agterm.json` / `agtermignore` | `arapua.json` / `arapuaignore` |
| Helper de worktree | `git-wt` | `arapua-wt` |

**Fonte de verdade dos detalhes**: esta especificação define *o quê* e *por quê*. O comportamento
fino (textos, geometria, formatos de arquivo, protocolos) está nos documentos de referência desta
mesma pasta, já normalizados para o nome e a stack do arapua:

| Documento | O que fixa | Seções desta spec |
|---|---|---|
| `00-visao-geral.md` | Resumo do produto, escala do original, índice, resumo do porte | §1 |
| `01-conceitos-e-arquitetura.md` | Hierarquia do domínio, IDs, estados de atenção, hoisting da sidebar, camadas | §5 (entidades), FR de sidebar/agente |
| `02-interface-e-aparencia.md` | Layout da janela, sidebar linha a linha, tab strip, inspetores, palette, cores, atalhos, acessibilidade | FR de UI, FR-048 |
| `03-funcionalidades.md` | Catálogo funcional com as regras de comportamento | §4 (todos os FR) |
| `04-dados-persistencia-e-ambientes.md` | Arquivos, esquemas, env vars, migrações, robustez | FR-044, FR-045 |
| `05-integracoes-e-protocolos.md` | git/`wt`, `zmx`, `libghostty`, hooks/OSC, forges, SSH, CLI, deeplinks | FR-025…FR-037, FR-041…FR-043 |
| `06-porte-e-stack.md` | Matriz de substituição para a stack do arapua, componentes, riscos, fases, matriz de paridade, o que não copiar | §3 (prioridades), §8 (fora de escopo), §9 (riscos) |

---

## 2. Stack de desenvolvimento

O documento de referência `06-porte-e-stack.md` já está normalizado para a stack escolhida:
UI em Rust + GPUI (ecossistema do `lib.txt`) e terminal com o **`libghostty` completo**
embutido. Nada nesta spec depende de GTK/libadwaita.

| Necessidade | Escolha | Origem |
|---|---|---|
| Linguagem / runtime | Rust (edição 2021+, toolchain estável) | `06-porte-e-stack.md` §2 |
| Framework de UI | **GPUI** (`gpui` 0.2.x + `gpui_platform`, Apache-2.0) — híbrido immediate/retained, GPU | `06-porte-e-stack.md` §2 |
| Componentes | `gpui-component` (longbridge) como base; `guise`/`gpuicn`/`adabraka-ui` só se houver lacuna real | `06-porte-e-stack.md` §2 (componentes) |
| Núcleo de terminal | **`libghostty` completo** (emulador + renderer + config + keybinds + temas), atrás da camada `ghostty.rs`; o arapua embute a superfície do Ghostty em vez de escrever um emulador | `06-porte-e-stack.md` §1 |
| Persistência de sessão | `zmx` (processo externo, um por superfície) | `05-integracoes-e-protocolos.md` §2 |
| Assíncrono | `tokio` (I/O fora da thread de UI; estado sempre na thread de UI) | `06-porte-e-stack.md` §3 (contrato) |
| Modelo de estado | store unidirecional próprio: `State` + `enum Event` + `update()` puro + `enum Command` executado por executor injetável | `06-porte-e-stack.md` §3 |
| git / forges | binários `git`, `gh`, `glab` (dependências de sistema) | `05-integracoes-e-protocolos.md` §1, §5 |
| Estrutura do projeto | Cargo workspace próprio, `gpui` 0.2 do crates.io (o template `create-gpui-app` depende do git do monorepo do Zed) | `docs/dev.md`, `Cargo.toml` |
| DX | `gpui-devtools` para inspeção de elementos/layout durante o desenvolvimento | `06-porte-e-stack.md` §2 (componentes) |

Consequências arquiteturais que vêm da troca:

- **Sem GTK**: não há `GtkListView`, `GMenu`, `GSubprocess` nem CSS do libadwaita. Listas viram
  listas GPUI com snapshots por linha; menus viram menus GPUI (declarativos); processos via
  `std::process`/`tokio::process`; temas via tokens do app.
- **Terminal é camada nativa, não surface GPUI**: a superfície do `libghostty` é composta dentro da
  janela GPUI (imagem/handle de GPU), com o arapua dirigindo input, foco, IME, resize e ciclo de
  vida. O ganho é usar o emulador maduro em vez de escrever grid/scrollback; o custo é o
  acoplamento a uma API externa e a ponte de input/IME entre GPUI e Ghostty (risco nº 1 do `06`).
- **Isolamento obrigatório**: `libghostty` (API em evolução, ver `06-porte-e-stack.md` §5 riscos
  1–2) fica atrás de **uma única camada** (`ghostty.rs`) com interface própria do app — nenhum
  widget, lista ou store conhece tipos do Ghostty.

---

## 3. Histórias de usuário

Prioridades na ordem do `06` §6 (risco primeiro, produto depois). Cada história é uma fatia
testável e demonstrável sozinha.

### História 1 — Terminal utilizável (Prioridade: P1)

Como pessoa desenvolvedora, abro o arapua e tenho um terminal nativo, rápido e correto: digito,
seleciono, copio/colo, redimensiono a janela, mudo o tema, e consigo rodar `vim`, `htop`, `less` e
um agente de código com acentuação e CJK corretos.

**Por que P1**: sem superfície de terminal sólida não existe produto — é o risco máximo.

**Teste independente**: abrir o app, rodar os 4 programas acima, alternar tema claro/escuro,
redimensionar sem artefato, digitar texto composto (acentos, dead keys, CJK).

**Cenários de aceite**:

1. **Dado** o app aberto, **quando** rodo `htop` e redimensiono a janela, **então** o grid
   re-flui sem artefato e sem perder o cursor.
2. **Dado** texto na tela, **quando** seleciono e copio, **então** o clipboard do sistema recebe
   apenas o texto selecionado (sem código de escape).
3. **Dado** o teclado em pt-BR com dead keys, **quando** digito `ação`, **então** a superfície
   recebe os caracteres corretos uma única vez.

---

### História 2 — Abas e splits (Prioridade: P1)

Como pessoa desenvolvedora, divido o painel em até 4 direções, abro várias abas por painel, movo
abas entre painéis arrastando, foco por direção e dou zoom num painel.

**Por que P1**: é o "leak de produto" da Fase 1 do `06`; sem isso o app não passa de um emulador.

**Teste independente**: criar 2 splits, 3 abas num deles, mover uma aba para o outro painel,
focar com atalho de direção, fechar painel.

**Cenários de aceite**:

1. **Dado** um painel, **quando** peço split à direita, **então** nasce um painel novo com uma aba
   nova e o foco vai para ela.
2. **Dado** 3 abas, **quando** arrasto a segunda para a borda do painel, **então** ela vira um
   split novo, na posição indicada pela borda.
3. **Dado** um painel focado, **quando** peço zoom e repito, **então** maximiza e depois restaura a
   geometria anterior (razões preservadas).

---

### História 3 — Repositórios e worktrees na sidebar (Prioridade: P2)

Adiciono repositórios (git ou pasta comum), vejo as worktrees com seus estados, crio uma worktree
com prompt (nome, base ref, upstream, destino, pin), seleciono, arquivo, deleto — com scripts
bloqueantes rodando antes e a sidebar refletindo cada mudança.

**Por que P2**: é o coração do produto depois do terminal, mas depende dele para ter valor.

**Teste independente**: adicionar repo, criar/arquivar/deletar worktree, fechar e reabrir o app e
encontrar a sidebar idêntica.

**Cenários de aceite**:

1. **Dado** um repositório git, **quando** crio uma worktree com nome já existente, **então** o app
   recusa antes de tocar no disco, com mensagem específica.
2. **Dado** uma worktree com `archive` script configurado, **quando** arquivo, **então** o app abre
   a aba `Archive Script`, espera o exit code e só então esconde a linha.
3. **Dado** uma pasta comum (sem git), **quando** adiciono, **então** ela aparece com um worktree
   sintético e as ações de git ficam ausentes (não desabilitadas com erro).

---

### História 4 — Sessões persistentes (Prioridade: P2)

Fecho o app com um `ssh` interativo rodando e, ao reabrir, encontro a mesma tela com o mesmo
scrollback; abas ocultas hibernam e continuam mudando título e gerando notificação.

**Por que P2**: é o diferencial declarado; sem ele o produto é "mais um terminal".

**Teste independente**: rodar `ssh`, quitar o app, reabrir → mesma tela; deixar uma aba oculta por
5 min e ver o título mudar.

**Cenários de aceite**:

1. **Dado** um layout com 2 painéis e 4 abas, **quando** saio e reabro, **então** abas, splits,
   foco, títulos, cwd, zoom de fonte e agentes estão iguais.
2. **Dado** uma aba hibernada, **quando** o processo nela escreve uma notificação, **então** o app
   notifica sem ter renderizador ativo.
3. **Dado** o daemon `zmx` ausente no host, **quando** abro uma aba, **então** o app degrada para
   sessão não persistente e informa isso.

---

### História 5 — Controle externo (Prioridade: P3)

Uso o CLI (`arapua tab new --input "make test"`) dentro de uma aba e o comando acerta aquele
worktree; abro `arapua://worktree/<id>/archive` de fora do app e ele arquiva.

**Por que P3**: multiplica o produto (agentes encomendam abas), mas o produto já existe sem ele.

**Teste independente**: rodar cada subcomando P0 do CLI dentro de uma sessão e de fora; abrir
deeplinks de um navegador.

**Cenários de aceite**:

1. **Dado** o foco numa aba do worktree A, **quando** rodo `arapua tab new`, **então** a aba nasce
   no worktree A (contexto por env var), e a saída em stdout é o UUID novo.
2. **Dado** política `cliOnly`, **quando** um deeplink externo pede `delete`, **então** o app pede
   confirmação em diálogo em vez de executar.
3. **Dado** `--timeout 0`, **quando** o app demora, **então** o CLI espera indefinidamente e não
   imprime timeout antes da resposta do app.

---

### História 6 — Presença de agente e notificações (Prioridade: P3)

Rodo `claude` e vejo o badge alternar trabalhando/aguardando/ocioso, a notificação chegar, e o
atalho "ir para a não lida mais recente" me levar até a superfície certa.

**Por que P3**: é o que dá a sensação de cockpit; depende de terminal + layout estáveis.

**Teste independente**: instalar a integração de 2 agentes, usar cada um e observar badge,
notificação e jump-to-unread; repetir por SSH.

**Cenários de aceite**:

1. **Dado** um agente trabalhando, **quando** ele para esperando input, **então** o badge muda em
   ≤ 1 s e a linha sobe para a seção Active.
2. **Dado** um hook rodando com stdout capturado pelo agente, **quando** emite a sequência,
   **então** a superfície recebe o sinal (o hook escreve no tty do pai, nunca em stdout).
3. **Dado** um agente morto por crash, **quando** o sweep de liveness roda, **então** o badge
   fantasma desaparece.

---

### História 7 — Conforto: palette, inspetores, scripts, ajustes (Prioridade: P4)

Uso a command palette para tudo, vejo o inspetor de arquivos com stage/unstage/discard de verdade,
rodo scripts com as env vars certas e ajusto o app numa janela de Ajustes.

**Por que P4**: paridade real; o produto funciona sem, mas não encanta.

**Teste independente**: abrir palette e executar 10 ações distintas; no inspetor fazer stage,
descartar e mover com conflito; rodar `run` e conferir `ARAPUA_WORKTREE_PATH`.

**Cenários de aceite**:

1. **Dado** a palette aberta, **quando** busco pelo atalho (`Ctrl+D`), **então** o item de split
   aparece; itens sem contexto ficam desabilitados, não ocultos.
2. **Dado** uma pasta com arquivo homônimo, **quando** movo um arquivo para lá, **então** recebo a
   escolha de conflito (substituir, manter ambos, cancelar) e a operação é atômica.
3. **Dado** um script `run` já rodando, **quando** peço para rodar de novo, **então** o app foca a
   aba existente em vez de duplicar.

---

### História 8 — Forges: PR no inspetor (Prioridade: P5)

Vejo o PR da branch do worktree com título, estado, checks e veredito de prontidão, e executo
ações (abrir, marcar pronto, merge, re-executar checks).

**Por que P5**: alto valor, baixo risco; último da fila.

**Teste independente**: com `gh` autenticado, selecionar worktree com PR e ver os dados; executar
merge.

**Cenários de aceite**:

1. **Dado** um PR com conflito, **quando** o inspetor carrega, **então** o veredito é "conflito",
   com precedência sobre checks e review.
2. **Dado** `gh` ausente, **quando** abro o inspetor, **então** o app mostra o remédio de instalação
   e não quebra a sidebar.

---

### Casos de borda

- **Layout com worktree vazio**: worktree sem painéis é estado válido; receber conteúdo recria o
  painel.
- **Worktree administrativa órfã** (`isMissing`): linha com ícone de aviso, ações bloqueadas,
  remoção disponível.
- **Detached HEAD / worktree-pasta** (`isAttached = false`): ações que exigem ref (renomear branch)
  bloqueadas com explicação.
- **Repositório remoto sintético**: caminho remoto nunca vai para API de sistema de arquivos; usar
  `localRootURL` (nulo quando remoto).
- **ID muda ao mover o repositório**: migração de chaves persistidas sem perder curadoria.
- **Arquivo de estado corrompido**: decodificação tolerante campo a campo; blob irrecuperável é
  preservado ao lado (`*.corrupt`), nunca apagado.
- **Todos os pares adjetivo-animal usados**: criação rápida falha com mensagem explícita, nunca
  repete nome nem sobrescreve.
- **Duas criações do mesmo branch em paralelo**: o nome é reservado; a segunda recusa.
- **Script bloqueante falha**: operação (arquivar/deletar) é abortada com alerta.
- **Filtro de cópia ilegível**: cópia filtrada não acontece (copiar nada é melhor que vazar
  arquivo excluído) e o app avisa.
- **Pressão de memória**: hibernação imediata; orçamento de recência encolhe para o worktree
  selecionado.
- **Aba inelegível durante a carência de hibernação**: timer é re-armado, nunca dispara com estado
  velho.
- **Escrita de clipboard (`OSC 52`/`OSC 5522`) pedida com a superfície já destruída**: descartada
  sem tocar no clipboard do sistema.
- **Git globalmente quebrado**: banner de ambiente com remédio; não marcar cada repo como quebrado.
- **Remoção em lote com falhas**: um único alerta consolidado no final.
- **Seleção mista (git + pasta)**: lote desabilitado com mensagem, não ação parcial.
- **Hook por SSH sem socket local**: presença chega sem `pid`; nunca é varrido por liveness.
- **Payload OSC forjado**: o app atribui o evento à superfície que recebeu; payload não escolhe
  worktree; texto é sanitizado e truncado.

---

## 4. Requisitos funcionais

### Terminal e sessões

- **FR-001**: O sistema DEVE renderizar superfície de terminal nativa acelerada por GPU usando o
  **`libghostty` completo** atrás da camada `ghostty.rs`, com grid, cursor, scrollback, seleção,
  copy/paste, busca e zoom de fonte.
- **FR-002**: O sistema DEVE implementar IME e texto composto corretamente (acentos, dead keys, CJK,
  ditado) na superfície — requisito de aceite da Fase 0.
- **FR-003**: Cada superfície DEVE ser uma sessão do daemon `zmx` identificada por UUID, reatada ao
  reabrir com o cwd salvo; sessão ausente DEVE ser criada, daemon ausente DEVE degradar para sessão
  não persistente com aviso.
- **FR-004**: O sistema DEVE suportar três estados de superfície (viva, hibernada, sem sessão) e,
  no estado hibernado, manter **cliente passivo** no socket da sessão para extrair título, sino,
  notificação, presença e fim de comando do stream sem renderizar.
- **FR-005**: A hibernação DEVE ocorrer após 5 minutos de aba oculta, preservando vivas as abas dos
  3 worktrees selecionados mais recentemente, com reavaliação a cada mudança de visibilidade e
  timer re-armado quando a elegibilidade muda.
- **FR-006**: O sistema DEVE aplicar o tema claro/escuro do app ao terminal (com opção de respeitar
  a config do Ghostty) e seguir o fundo reportado por `OSC 11` na cromagem da janela.
- **FR-007**: A política de clipboard DEVE ser: `OSC 52` lido sempre, escrito só com aprovação;
  `OSC 5522` (Kitty) negado enquanto não houver prompt de confirmação; escrita com superfície
  destruída descartada.

### Layout, abas e painéis

- **FR-008**: Um worktree DEVE ter exatamente um layout, modelado como árvore binária de splits
  (direção + razão 0.1–0.9), com uma lista de abas e uma aba selecionada **por painel**.
- **FR-009**: O sistema DEVE permitir nova aba (herdando o cwd da superfície focada), renomear
  inline, fechar (respeitando `confirmCloseTab`: `busy`/`always`/`never`) e reordenar por arraste.
- **FR-010**: O sistema DEVE permitir split à direita/abaixo (esquerda/acima desligados por padrão),
  foco por direção pela geometria, redimensionar, zoom e equalizar.
- **FR-011**: Arrastar aba DEVE permitir mover para outro painel, criar split na borda solta ou
  split de largura total, sem vazar o payload para outro app.
- **FR-012**: O título de aba DEVE seguir a precedência `custom` > título reportado pelo programa >
  `"<prefixo> N"`, e o título reportado DEVE ser aplicado ao layout no máximo uma vez por mudança.
- **FR-013**: Window mode DEVE destacar um painel para janela própria (não persistido; ao reabrir
  volta para a árvore).

### Repositórios e worktrees

- **FR-014**: O sistema DEVE aceitar repositórios git, pastas comuns e repositórios remotos, com ID
  derivado do local (path absoluto, ou `<user@host:porta><caminho>`), expondo `localRootURL`
  separado de `rootURL`.
- **FR-015**: Adicionar repositório DEVE ser idempotente (reabrir o mesmo caminho apenas seleciona),
  persistir a raiz mesmo quando a carga falha, e suportar N caminhos num único diálogo.
- **FR-016**: O sistema DEVE criar worktrees em dois modos (rápido com nome `<adjetivo>-<animal>`;
  com prompt de nome/base ref/upstream/fetch/destino/pin), com pré-voo de caminho e branch,
  limpeza em falha parcial, progresso por estágios na sidebar e cancelamento.
- **FR-017**: A criação DEVE respeitar a precedência de diretório base (global → override do repo →
  `~/.arapua/repos/<repo>/<branch>`), barras no nome da branch criando subpastas.
- **FR-018**: A cópia de arquivos ignorados/não rastreados DEVE poder ser filtrada por
  `arapuaignore` em três camadas (global, base do repo, commitada na base ref), com a semântica
  "tudo ou nada" descrita nos casos de borda.
- **FR-019**: O ciclo de vida de worktree DEVE cobrir pin/unpin, arquivar/desarquivar (com script
  bloqueante e data), deletar (com script bloqueante e remoção opcional da branch), auto-delete de
  arquivados após N dias, ação em PR merged (nada/arquivar/deletar, global + override por repo),
  renomear branch e aparência customizada (título + cor).
- **FR-020**: A sidebar DEVE ter as seções de repositório, linhas de worktree/pasta, pin, arquivar,
  hoisting de Active por severidade (11 níveis do `01` §8), nesting por branch quando ligado, e
  seleção múltipla restrita a um tipo (git **ou** pasta).
- **FR-021**: O histórico de seleção DEVE permitir voltar/avançar e ajustar-se quando um item é
  removido.

### Scripts

- **FR-022**: O sistema DEVE suportar os tipos `setup`, `archive`, `delete`, `open-file`,
  `run`/`test`/`deploy`/`lint`/`format` e `custom` (repo ou global), com título, ícone e cor por
  tipo, e escopo `repo + globais` com colisão de ID resolvida a favor do repo.
- **FR-023**: Cada script DEVE rodar em aba própria com as variáveis `ARAPUA_WORKTREE_PATH`,
  `ARAPUA_ROOT_PATH`, `ARAPUA_SCRIPT_ID`, `ARAPUA_SCRIPT_KIND`, `ARAPUA_SCRIPT_SCOPE`,
  `ARAPUA_BLOCKING_SCRIPT`, `ARAPUA_FILE_PATH`, `ARAPUA_EXIT`.
- **FR-024**: Scripts bloqueantes DEVEM abrir aba esperando exit code e abortar a operação em caso
  de falha; um `run` já em execução DEVE ser focado, não duplicado.

### Agentes

- **FR-025**: O sistema DEVE detectar presença de agente por OSC 3008 (protocolo hierárquico) e
  OSC 7501 (program status), atribuindo o evento à superfície que o recebeu.
- **FR-026**: Os quatro estados de atenção (`busy`, `awaitingInput`, `idle`, `error`, mais
  `compacting` transiente) DEVEM ser modelados por (superfície, agente), com `error` pegajoso até
  novo turno/`sessionStart`/foco explícito.
- **FR-027**: O sistema DEVE instalar hooks/extensões **idempotentes e podáveis** por agente
  (Claude, Codex, Copilot, Grok, Hermes, Kimi, Kiro, Antigravity, OpenCode, Pi, Oh My Pi),
  removendo só o que escreveu e preservando hooks de terceiros.
- **FR-028**: O hook DEVE escrever a sequência no tty do processo pai (nunca em stdout), com gate
  `ARAPUA_SURFACE_ID`, `--pid` apenas em host local, e payload sanitizado/truncado pelo app.
- **FR-029**: Um sweep de liveness DEVE remover registros de agentes mortos, poupando eventos sem
  `pid`.
- **FR-030**: O sistema DEVE persistir o estado de presença no quit e restaurá-lo após verificação
  de liveness fora da thread de UI.

### Notificações

- **FR-031**: O sistema DEVE aceitar as quatro fontes (BEL, `OSC 9`, notify rico via OSC 3008,
  presença awaiting/erro), sanitizar título (200 escalares) e corpo (1000), e tratar `OSC 9` em
  formato ConEmu como não-notificação.
- **FR-032**: O carrinho `OSC 9` × notify rico DEVE segurar o `OSC 9` por 0,5 s e, após um notify
  rico, suprimir `OSC 9` da mesma superfície por mais 0,5 s, com relógio injetável.
- **FR-033**: Notificação de superfície focada e visível DEVE ser silenciada (sem badge, sem som);
  retenção por worktree configurável (100/200/500/1000/ilimitado, padrão 200).
- **FR-034**: `jumpToLatestUnread` DEVE selecionar worktree/aba/superfície da não lida mais recente
  e avisar quando a superfície não existe mais.

### Forges

- **FR-035**: O sistema DEVE detectar `gh`/`glab` autenticado, permitir desligar por forge e
  sobrescrever por repositório (`forgeID`, incluindo `none`), e carregar PR/MR por branch (número,
  título, estado, autor, base←head, checks, decisão de review, fila de merge, linhas do diff,
  conflitos).
- **FR-036**: O veredito de prontidão para merge DEVE ter precedência fixa: conflito > review
  "mudanças solicitadas" > checks falhando > bloqueio do forge > mergeável > "verificando".
- **FR-037**: Ações do forge (abrir, marcar pronto, merge com estratégia, fechar, copiar URL/logs,
  re-executar checks) DEVEM ser gated por **capacidade** carregada previamente, nunca por pergunta
  ao CLI no clique; o vocabulário (PR/MR, `#`/`!`, Checks/Pipelines) vem de um objeto, e a UI não
  ramifica por forge.

### Explorador de arquivos

- **FR-038**: O inspetor DEVE enumerar por demanda em blocos (teto por pasta + "carregar mais"),
  pastas antes de arquivos, ordenação natural, links resolvidos; mostrar tudo exceto `.git`.
- **FR-039**: Operações DEVEM ser atômicas (rename/replace via nome temporário com restauração em
  falha; exclusão para a lixeira) e stage/unstage/discard DEVEM usar git real por caminho, com
  estado vindo de `status --porcelain` recarregado por evento, não por polling.

### Command palette, CLI e deeplinks

- **FR-040**: A palette DEVE buscar fuzzy sobre título, subtítulo e atalho, ordenar por recência
  persistida, executar todo o catálogo (incluindo comandos do Ghostty) e desabilitar (não ocultar)
  itens sem contexto.
- **FR-041**: O CLI `arapua` DEVE cobrir `open`, `worktree`, `tab`, `pane`, `repo`, `settings`,
  `socket`, aceitando alvo por ID ou contexto de sessão (`ARAPUA_WORKTREE_ID`, `ARAPUA_TAB_ID`,
  `ARAPUA_SURFACE_ID`), com `--background`, `--timeout` (padrão 180 s, `0` = infinito, espera
  sempre +5 s) e saída para scripts (IDs em stdout, listas em TSV).
- **FR-042**: Deeplinks `arapua://` DEVEM espelhar os comandos do CLI, com `automatedActionPolicy`
  (`cliOnly`/`never`/`always`) exigindo confirmação em diálogo (com timeout) quando não autorizado.
- **FR-043**: O app DEVE instalar o binário do CLI e uma skill (`arapua-cli`, `arapua-deeplinks`)
  nos agentes que suportam skills, para que eles saibam criar abas/splits.

### Persistência, ajustes e plataforma

- **FR-044**: A configuração DEVE viver em `$XDG_CONFIG_HOME/arapua/` (`config.json`,
  `routes.json`, `repos.json`, `agents.json`, `arapuaignore`, `config.ghostty`), a curadoria de UI
  num único `$XDG_STATE_HOME/arapua/state.json`, e a config por repositório em
  `<repo>/arapua.json`.
- **FR-045**: A decodificação DEVE ser tolerante campo a campo (campo inválido derruba o campo, não
  o arquivo) e artefatos irrecuperáveis DEVEM ser preservados ao lado (`*.corrupt`), nunca apagados.
- **FR-046**: Todo I/O externo DEVE ter timeout (`zmx` 5 s; git/redes com timeout; SSH com
  `ConnectTimeout`) e todo debounce/timeout DEVE usar relógio injetável (nada de sleep real em
  teste).
- **FR-047**: A janela de Ajustes DEVE cobrir as seções `general`, `terminal`, `notifications`,
  `worktrees`, `developer`, `shortcuts`, `updates`, `forges`, `scripts`, `repo <id>`,
  `repo <id>/scripts`, alcançáveis por CLI/deeplink (exceto `terminal`).
- **FR-048**: Todos os atalhos do `02` §9 DEVEM existir com equivalente Linux (⌘→Ctrl, ⌥→Alt),
  customizáveis, com gravação que recusa conflito com o sistema e com o atalho exibido em tooltip
  e menu; deve existir atalho global opcional para mostrar/ocultar a janela (portal
  `GlobalShortcuts` no Wayland, `XGrabKey` no X11, com fallback documentado).
- **FR-049**: O app DEVE abrir arquivos/worktrees em editores externos por uma lista curada de
  8–12 editores + comando custom (desktop entries + CLIs conhecidos), nunca um catálogo de ~40.
- **FR-050**: A interface DEVE ter rótulos de acessibilidade em linhas e badges, respeitar "reduzir
  movimento" e manter contraste nos badges de "aguardando" (AT-SPI2 quando possível).

---

## 5. Entidades-chave

- **Repository**: coisa na sidebar — git ou pasta, local ou remoto. `location` é a fonte única de
  verdade do `id`, host e caminhos; `kind` é classificado em runtime e pode mudar.
- **Worktree**: diretório de trabalho do git (ou a própria pasta). Atributos: `id`, `location`,
  `kind`, `name`, `detail`, `createdAt`, `isMissing`, `isAttached`, `isMainWorktree`.
- **Layout**: topologia de painéis de um worktree (árvore binária de splits); não conhece terminal.
- **Pane**: folha da árvore; dono de uma lista de abas e de uma seleção.
- **Tab**: aba com título custom/reportado/automático, ícone, cor de tint e um conteúdo.
- **Surface**: instância de terminal = uma sessão `zmx` + (opcionalmente) um renderizador; unidade
  de foco, notificação, badge, mute, hibernação e env vars exportadas.
- **Script**: `id`, `kind`, `scope` (repo/global), nome, ícone, cor, corpo, flag bloqueante.
- **AgentPresence**: registro por (superfície, agente) com estado de atenção, `pid`, timestamps.
- **Notification**: origem, título/corpo sanitizados, estado lido/não lido, worktree, superfície.
- **PullRequest/ForgeState**: PR/MR da branch, checks, decisão de review, mergeabilidade, fila.
- **Settings/Persistence**: `GlobalSettings` (config.json), `RepositorySettings` (arapua.json),
  estado de UI (`state.json`), layouts persistidos v2.

---

## 6. Restrições de plataforma (Linux)

- **Sem Gatekeeper/LaunchServices/Keychain/Sparkle**: segredos via `org.freedesktop.secrets`
  (libsecret) ou arquivo `0600`; abertura de arquivos via `xdg-open`/desktop entries.
- **Bandeja**: `StatusNotifierItem` (D-Bus); no GNOME puro exige extensão AppIndicator → tratar
  como **melhor esforço**, nunca bloquear feature nela.
- **Hotkey global**: portal `GlobalShortcuts` (Wayland) / `XGrabKey` (X11), sempre com fallback.
- **Tipografia**: fator próprio de escala 1.0/1.15/1.30 sobre a fonte do sistema (sem Dynamic Type).
- **Log**: `journald` ou stderr estruturado, por subsistema e com níveis, sempre pelo logger central.
- **Empacotamento**: Flatpak e/ou AppImage + pacote distro; atualização por repositório/empacotamento
  (sem updater próprio na v1).

---

## 7. Critérios de sucesso

- **SC-001**: Uma pessoa cria uma worktree com o atalho, ela aparece com progresso e abre terminal
  com o setup script — em menos de 10 s num repo médio com fetch desligado.
- **SC-002**: Fechar e reabrir o app restaura layout, títulos, cwd, zoom e agentes com **100% de
  igualdade** em 20 ciclos automatizados (propriedade: persistiu → restaurou → igual).
- **SC-003**: Uma aba hibernada continua atualizando título e gerando notificação em **100%** dos
  testes de leitura passiva (incluindo frames partidos).
- **SC-004**: O badge de agente muda em ≤ 1 s do evento real, em uso local e por SSH.
- **SC-005**: A sidebar mantém 60 fps com 200 worktrees e badges piscando (snapshots por linha,
  sem re-render global).
- **SC-006**: `arapua tab new --input "..."` dentro de uma aba cria a aba no worktree correto em
  ≥ 99% das execuções, e o UUID sai em stdout de forma parseável.
- **SC-007**: Todo comando do CLI responde dentro do `--timeout` declarado, com resposta de timeout
  do app (não do próprio CLI) quando estoura.
- **SC-008**: Os 14 itens do checklist do `06` §9 passam manualmente num build de release.
- **SC-009**: Nenhum dado do usuário é destruído em falha: operações de arquivo atômicas, lote com
  alerta consolidado, `.corrupt` preservado — verificado por teste de injeção de falha.

---

## 8. Fora de escopo (v1)

Do `06` §7 (P2) e §8:

- Gate de licença / monetização (5 worktrees grátis) — decisão de produto independente; o fluxo
  permit→criação→confirmação existe, o gate **não**.
- GitLab, merge queue, cópia de logs de CI.
- SSH remoto (beta) e persistência remota de sessão.
- Updater próprio, analytics/crash reporting, hotkey global como requisito bloqueante, bandeja
  como requisito bloqueante.
- Window mode persistido, split de largura total, histórico rico de seleção por atalho numérico.
- Catálogo de ~40 editores, i18n, docking em janela separada.
- Migrações de schema do original (não há legado a migrar).

---

## 9. Riscos herdados (do `06-porte-e-stack.md` §5) e a mitigação por stack

| # | Risco | Mitigação |
|---|---|---|
| 1 | IME/texto composto entre GPUI e a superfície do Ghostty | Fase 0 dedicada; testar CJK, acentos, dead keys, ditado; comparar com o apprt do próprio Ghostty |
| 2 | API `libghostty` instável | Fixar versão/vendorizar; isolar em `ghostty.rs` |
| 3 | Restauração inconsistente | Um único caminho de hidratação + testes de propriedade |
| 4 | Performance da sidebar | Snapshots por linha, diff por lista, throttle por frame |
| 5 | Hotkey global no Wayland | Feature opcional, fallback do compositor |
| 6 | Bandeja no GNOME | Melhor esforço; atalho/CLI como caminho principal |
| 7 | `zmx` no host remoto | Detectar e degradar para sessão não persistente |
| 8 | Enumerar editores | Lista curada + campo de comando custom |
| 9 | Cromagem seguindo o fundo do terminal | Sinal interno de "tint da janela" dirigido por `OSC 11` |
| 10 | Paridade do hook de agente | Hook escreve no tty do pai; teste de fumaça por agente, inclusive SSH |
| 11 | Leitura passiva de sessão dormente | Implementar junto da Fase 3; teste `watched == dormant` e frames partidos |
| 12 | Timing do carrinho de notificação | Relógio virtual nos testes |
| 13 | Escopo explodindo | Matriz de paridade do `06` §7 e cortes do §8 |

---

## 10. Suposições e pontos a esclarecer

**Suposições adotadas**:

- O produto é alvo **Linux desktop** (X11 + Wayland), com Rust estável; sem suporte macOS na v1.
- `git`, `gh`/`glab` e `zmx` são dependências de sistema (não são reimplementados).
- A base é um Cargo workspace (`make dev`/`make watch`), com crates separadas por camada
  (`core-state`, `ghostty`, `sessions`, `git-repo`, `layout`, `persistence`, `ui-*`, `agent-presence`,
  `control`), cada nó testável sem abrir janela.
- O material de referência (`00-…` a `06-…`) é o documento de comportamento; esta spec é o
  contrato de produto e de prioridade.

**Pontos a esclarecer antes do plano**:

1. **Estado de UI**: `state.json` único (recomendado no `04` §1.4) ou integração com GSettings?
2. **Mapeamento final de atalhos**: a tabela do `02` §9 usa ⌘/⌥/⌃ do macOS; a conversão para
   Ctrl/Alt/Shift no Linux precisa de uma tabela canônica (colisões reais: `⌘W` × `⌃W`).
3. **Licença do produto**: código aberto (o que remove FR de gate) ou comercial?
4. **Empacotamento prioritário**: Flatpak primeiro, AppImage primeiro, ou pacote distro?
5. **v1 inclui SSH remoto?** Esta spec o deixa fora; a criação de worktree via SSH também sai?
