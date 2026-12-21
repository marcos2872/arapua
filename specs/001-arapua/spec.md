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
| `05-integracoes-e-protocolos.md` | git/`wt`, `zmx`, `libghostty`, hooks/OSC, GitHub (conta), SSH, CLI, deeplinks | FR-025…FR-034, FR-041…FR-043 |
| `06-porte-e-stack.md` | Matriz de substituição para a stack do arapua, componentes, riscos, fases, matriz de paridade, o que não copiar | §3 (prioridades), §8 (fora de escopo), §9 (riscos) |

---

## 2. Stack de desenvolvimento

O documento de referência `06-porte-e-stack.md` está normalizado para a stack **que o código usa**
(é o que está no `Cargo.toml` da raiz e de cada crate):

| Necessidade | Escolha | Origem |
|---|---|---|
| Linguagem / runtime | Rust estável, edição 2024, `rust-version = 1.90` | `Cargo.toml` |
| Framework de UI | **GPUI** (`gpui` 0.2.x, Apache-2.0) — híbrido immediate/retained, GPU | `06-porte-e-stack.md` §2 |
| Componentes | kit próprio em `crates/arapua/src/ui/kit/` (botão, campo, modal, lista, chip, seção, segmentado, stepper). **`gpui-component` não entrou** | `componentizacao-ui.md` |
| Núcleo de terminal | **`ghostty-vt` 0.9** (núcleo VT do Ghostty, com o `libghostty-vt` compilado no `build.rs` — exige Zig 0.17.x) atrás de `crates/terminal`; o grid é desenhado no GPUI | `06-porte-e-stack.md` §1, `terminal-fidelidade.md` |
| PTY | `portable-pty` (crate própria nossa por cima) | `crates/terminal/src/pty.rs` |
| Persistência de sessão | `zmx` (processo externo, um por superfície) | `05-integracoes-e-protocolos.md` §2 |
| Assíncrono | threads + canais (`std::thread`, `mpsc`) e o laço de 8 ms da UI; **sem `tokio`** | `06-porte-e-stack.md` §2 |
| Modelo de estado | store unidirecional próprio: `State` + `enum Event` + `update()` puro + `enum Command` executado pelo `Root` | `06-porte-e-stack.md` §3 |
| git / GitHub | binários `git`, `gh` (dependências de sistema) | `05-integracoes-e-protocolos.md` §1, §5 |
| Estrutura do projeto | Cargo workspace próprio com sete crates (ver `plan.md`), `gpui` 0.2 do crates.io (o template `create-gpui-app` depende do git do monorepo do Zed) | `docs/dev.md`, `Cargo.toml` |
| JSON | `serde`/`serde_json` nos arquivos de estado; `config.json` tem parser à mão | `04-dados-persistencia-e-ambientes.md` §1 |

Consequências arquiteturais que vêm da escolha:

- **Sem GTK**: não há `GtkListView`, `GMenu`, `GSubprocess` nem CSS do libadwaita. Listas e menus
  são `div()` do GPUI; processos são `std::process::Command` numa thread quando o I/O trava.
- **Terminal é nucleo VT + desenho nosso**: o `ghostty-vt` interpreta a escape sequence e mantém a
  grade; a crate `terminal` converte o snapshot e o `ui/terminal_view` desenha no GPUI (moldura e
  bloco em `ui/box_draw.rs`). O que é difícil continua no Ghostty; o custo é o detalhe de desenho
  ser nosso (métrica, imagens, cache de linha) e as pendências de `terminal-fidelidade.md`.
- **Isolamento obrigatório**: tipos do `ghostty-vt` só aparecem na fronteira de `crates/terminal`
  (o evento de mouse e os mods de teclado) — nenhum widget, lista ou store os conhece.
- **`unsafe` proibido no workspace** (`unsafe_code = "forbid"`): o FFI mora na crate externa.

---

## 3. Histórias de usuário

Prioridades na ordem do `06` §6 (risco primeiro, produto depois). Cada história é uma fatia
testável e demonstrável sozinha.

### História 1 — Terminal utilizável (Prioridade: P1)

Como pessoa desenvolvedora, abro o arapua e tenho um terminal nativo, rápido e correto: digito,
seleciono, copio/colo, redimensiono a janela, mudo o tema, e consigo rodar `vim`, `htop`, `less` e
um agente de código com acentuação correta (CJK depende do IME do sistema, que ainda não existe no
app).

**Por que P1**: sem superfície de terminal sólida não existe produto — é o risco máximo.

**Teste independente**: abrir o app, rodar os 4 programas acima, alternar tema claro/escuro,
redimensionar sem artefato, digitar texto com acento e dead key em pt-BR.

**Cenários de aceite**:

1. **Dado** o app aberto, **quando** rodo `htop` e redimensiono a janela, **então** o grid
   re-flui sem artefato e sem perder o cursor.
2. **Dado** texto na tela, **quando** seleciono e copio, **então** o clipboard do sistema recebe
   apenas o texto selecionado (sem código de escape).
3. **Dado** o teclado em pt-BR com dead keys, **quando** digito `ação`, **então** a superfície
   recebe os caracteres corretos uma única vez.

---

### História 2 — Abas e splits (Prioridade: P1)

Como pessoa desenvolvedora, divido o painel à direita e abaixo, abro várias abas por painel, movo
o foco por direção e dou zoom num painel.

**Por que P1**: é o "leak de produto" da Fase 1 do `06`; sem isso o app não passa de um emulador.

**Teste independente**: criar 2 splits, 3 abas num deles, focar com atalho de direção, fechar aba
e fechar painel (fechando a última aba dele).

**Cenários de aceite**:

1. **Dado** um painel, **quando** peço split à direita, **então** nasce um painel novo com uma aba
   nova e o foco vai para ela.
2. **Dado** 3 abas num painel, **quando** fecho a aba selecionada, **então** a vizinha assume e o
   layout não se reorganiza à toa. (Arrastar aba entre painéis não existe.)
3. **Dado** um painel focado, **quando** peço zoom e repito, **então** maximiza e depois restaura a
   geometria anterior (razões preservadas).

---

### História 3 — Repositórios e worktrees na sidebar (Prioridade: P2)

Adiciono repositórios (git ou pasta comum), vejo as worktrees com seus estados, crio uma worktree
pelo diálogo (nome e base) ou no modo rápido, seleciono, arquivo, deleto — e a sidebar reflete cada
mudança.

**Por que P2**: é o coração do produto depois do terminal, mas depende dele para ter valor.

**Teste independente**: adicionar repo, criar/arquivar/deletar worktree, fechar e reabrir o app e
encontrar a sidebar idêntica.

**Cenários de aceite**:

1. **Dado** um repositório git, **quando** crio uma worktree com nome já existente, **então** o app
   recusa antes de tocar no disco, com mensagem específica.
2. **Dado** uma worktree listada, **quando** arquivo, **então** a linha vai para a seção arquivadas
   com a data e o layout dela continua no disco (script bloqueante não existe).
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

Uso a command palette para tudo, vejo o inspetor de git (branch, ahead/behind, diffs) e o de
notificações, rodo scripts com as env vars certas e ajusto o app numa janela de Ajustes.

**Por que P4**: paridade real; o produto funciona sem, mas não encanta.

**Teste independente**: abrir palette e executar 10 ações distintas; conferir branch e diffs no
inspetor de git; rodar um script e conferir `ARAPUA_WORKTREE_PATH`.

**Cenários de aceite**:

1. **Dado** a palette aberta, **quando** busco pelo atalho (`Ctrl+D`), **então** o item de split
   aparece; itens sem contexto ficam desabilitados, não ocultos.
2. **Dado** uma worktree com alterações, **quando** abro o inspetor de git, **então** vejo branch,
   ahead/behind e `+N/−N` do índice e da árvore, lidos sem travar a janela.
3. **Dado** um script `run` já rodando, **quando** peço para rodar de novo, **então** o app foca a
   aba existente em vez de duplicar.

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

- **FR-001**: O sistema DEVE renderizar a grade do terminal acelerada por GPU, com o **núcleo VT do
  Ghostty** (`ghostty-vt`) interpretando a escape sequence e o desenho no GPUI: grid, cursor,
  scrollback, seleção (ancorada no texto), copy/paste e zoom de fonte. **Busca (find) e IME não
  existem** (`terminal-fidelidade.md`).
- **FR-002**: Texto composto DEVE funcionar no que o encoder do `ghostty-vt` cobre — acento e tecla
  morta viram o caractere do layout. **IME de composição (CJK, ditado) não está implementado**
  (`terminal-fidelidade.md` item 12).
- **FR-003**: Cada aba DEVE ser uma sessão do daemon `zmx` chamada `app-<id da aba>`, reatada ao
  reabrir com o cwd salvo (`OSC 7`) e o comando de retomada do agente (`OSC 3008`); sessão ausente
  DEVE ser criada, daemon ausente DEVE degradar para sessão não persistente com aviso na barra.
- **FR-004**: O sistema DEVE suportar três estados de superfície (viva, hibernada, sem sessão) e,
  no estado hibernado, manter **cliente passivo** no socket da sessão para extrair título, sino,
  notificação, presença e fim de comando do stream sem renderizar.
- **FR-005**: A hibernação DEVE ocorrer após 5 minutos de aba oculta (`ARAPUA_HIBERNATE_MS` encurta
  para testar), preservando vivas as abas dos 3 worktrees selecionados mais recentemente.
- **FR-006**: O sistema DEVE aplicar o tema claro/escuro do app ao terminal (a paleta de 16 cores
  vem de `terminal_theme`, não da config do Ghostty). **A cromagem da janela não segue `OSC 11`**:
  não existe tint de janela.
- **FR-007**: A política de clipboard é: `OSC 52` escrito pela aba vai para o clipboard do sistema;
  o arapua **não lê** o clipboard por OSC e `OSC 5522` (Kitty) não é tratado.

### Layout, abas e painéis

- **FR-008**: Um worktree DEVE ter exatamente um layout, modelado como árvore binária de splits
  (direção + razão presa em 0.1–0.9), com uma lista de abas e uma aba selecionada **por painel**.
- **FR-009**: O sistema DEVE permitir nova aba (herdando o cwd da superfície focada) e fechar a aba.
  **Renomear inline, reordenar por arraste e `confirmCloseTab` não existem**: fechar aba é imediato.
- **FR-010**: O sistema DEVE permitir split à direita e abaixo, foco por direção, redimensionar por
  atalho e zoom. **Equalizar e split para a esquerda/acima não existem.**
- **FR-011**: **Não existe** arrastar aba entre painéis nem drop em borda; a árvore só muda por
  atalho (`Ctrl+Alt+R`/`Ctrl+Alt+B`) e por fechar a última aba de um split.
- **FR-012**: O título de aba segue `custom` > título reportado pelo programa (`OSC 2`) >
  `"<prefixo> N"`, e o título reportado é aplicado ao layout uma vez por mudança.
- **FR-013**: **Window mode não existe**: o painel só ocupa tudo pelo zoom da árvore.

### Repositórios e worktrees

- **FR-014**: O sistema DEVE aceitar repositórios git e pastas comuns, sempre **locais**: o id é do
  processo e o caminho é a identidade. **Repositório remoto (SSH) não existe.**
- **FR-015**: Adicionar repositório DEVE ser idempotente (reabrir o mesmo caminho apenas relê as
  worktrees) e a lista é a de `routes.json`.
- **FR-016**: O sistema DEVE criar worktree em dois caminhos: rápido (nome `<adjetivo>-<animal>`,
  base = branch padrão) e pelo diálogo, que escolhe **nome e base** entre as branches locais e
  remotas. **Pré-voo de caminho, limpeza em falha parcial, progresso por estágios e cancelamento
  não existem**; o destino é sempre o padrão.
- **FR-017**: A criação DEVE usar `~/.arapua/repos/<repo>/<branch>`, com barras no nome da branch
  criando subpastas. **Não há precedência configurável de diretório base nem override por repo.**
- **FR-018**: A criação DEVE copiar do checkout principal apenas arquivos locais **ignorados pelo
git** que casam com os padrões (`.env`, `.env.*`, `.envrc`, configs locais e linhas extras de
`.arapua/arapuaignore`); arquivos não rastreados não ignorados nunca são copiados e o arquivo já
existente no destino não é sobrescrito (`copyLocalFilesEnabled`, padrão ligado).
- **FR-019**: O ciclo de vida cobre pin/unpin, arquivar/desarquivar (com data), deletar (com
  confirmação), reabrir a sessão e a conta do GitHub do projeto. **Não existem**: script bloqueante
  no arquivar/deletar, auto-delete por dias, ação em PR merged, renomear branch, título/cor por
  worktree.
- **FR-020**: A sidebar tem repositórios (colapsáveis, lembrados por caminho), seções fixadas e
  arquivadas e badges por agente; o que pede atenção aparece na própria linha, sem hoist duplicado.
  **Nesting por branch, troca de ordenação e seleção múltipla não existem.**
- **FR-021**: **Não existe** histórico de seleção (voltar/avançar). O que existe é a lista das 3
  worktrees recentes, usada pela hibernação.

### Scripts

- **FR-022**: O sistema DEVE suportar os tipos `setup`, `run`, `test`, `lint`, `format`, `deploy` e
  `custom` (repo ou global), com cor por tipo, e escopo `repo + globais` com colisão de id resolvida
  a favor do repo. **`archive`, `delete` e `open-file` não existem** (dependeriam do inspetor de
  arquivos e da operação com espera).
- **FR-023**: Cada script DEVE rodar em aba própria com `ARAPUA_SCRIPT_ID`, `ARAPUA_SCRIPT_KIND`,
  `ARAPUA_SCRIPT_SCOPE`, `ARAPUA_SCRIPT_NAME` e as `ARAPUA_*` da sessão
  (`ARAPUA_WORKTREE_PATH`, `ARAPUA_ROOT_PATH`, `ARAPUA_TAB_ID`, `ARAPUA_SOCKET_PATH`…).
  **`ARAPUA_BLOCKING_SCRIPT`, `ARAPUA_FILE_PATH` e `ARAPUA_EXIT` não existem.**
- **FR-024**: Um script já em execução DEVE ser focado, não duplicado; parar mata a PTY e fecha a
  aba. **Script bloqueante (aba esperando exit code) não existe.**

### Agentes

- **FR-025**: O sistema DEVE detectar presença de agente por OSC 3008 (protocolo hierárquico) e
  OSC 7501 (program status), atribuindo o evento à superfície que o recebeu.
- **FR-026**: Os quatro estados de atenção (`busy`, `awaitingInput`, `idle`, `error`, mais
  `compacting` transiente) DEVEM ser modelados por (superfície, agente), com `error` pegajoso até
  novo turno/`sessionStart`/foco explícito.
- **FR-027**: O sistema DEVE instalar hooks/extensões **idempotentes e podáveis** por agente —
  **quatro**: Claude e Codex (JSON de hooks, podável pelo marcador `arapua-managed-hook`),
  OpenCode e Pi (módulo/extensão nossa) —, removendo só o que escreveu e preservando hooks de
  terceiros. Os outros agentes do produto de referência não têm instalador.
- **FR-028**: O hook DEVE escrever a sequência no tty do processo pai (nunca em stdout), com gate
  `ARAPUA_SURFACE_ID`, `--pid` apenas em host local, e payload sanitizado/truncado pelo app.
- **FR-029**: Um sweep de liveness DEVE remover registros de agentes mortos, poupando eventos sem
  `pid`.
- **FR-030**: O sistema DEVE persistir o estado de presença no quit e restaurá-lo após verificação
  de liveness fora da thread de UI.

### Notificações

- **FR-031**: O sistema DEVE aceitar as quatro fontes (BEL, `OSC 9`, notify rico via OSC 3008,
  presença aguardando/erro), sanitizar título (200 escalares) e corpo (1000), e tratar `OSC 9` em
  formato ConEmu como não-notificação. As notificações são **in-app** (memória do processo): não há
  notificação de sistema nem som.
- **FR-032**: O carrinho `OSC 9` × notify rico DEVE segurar o `OSC 9` por 0,5 s e, após um notify
  rico, suprimir `OSC 9` da mesma superfície por mais 0,5 s, com relógio injetável.
- **FR-033**: Notificação de superfície focada e visível DEVE ser silenciada (sem badge, sem
  entrada); retenção por worktree configurável (100/200/500/1000/ilimitado, padrão 200).
- **FR-034**: `jumpToLatestUnread` DEVE selecionar worktree/aba/superfície da não lida mais recente
  e avisar quando a superfície não existe mais.

### Explorador de arquivos

**Fora do escopo**: não há inspetor de arquivos (lazygit e superfile cobrem o uso). Os dois FRs
que o descreviam foram retirados junto com a fase 8 — a numeração seguinte não desceu, para não
reescrever as referências espalhadas pelo `specs/` (FR-038 e FR-039 não existem).

### Command palette, CLI e deeplinks

- **FR-040**: A palette DEVE buscar fuzzy sobre título, subtítulo e atalho, ordenar por recência
  persistida, executar todo o catálogo (incluindo comandos do Ghostty) e desabilitar (não ocultar)
  itens sem contexto.
- **FR-041**: O CLI `arapua` cobre `open`, `socket`, `tab` (`list|new|focus|close|rename|send`),
  `pane` (`list|focus|split|close`), `surface`, `agent` e `help`, aceitando alvo por id ou pelo
  contexto da sessão (`ARAPUA_WORKTREE_ID`, `ARAPUA_TAB_ID`, `ARAPUA_SURFACE_ID`), com
  `--timeout` e saída em texto/TSV para scripts. **`worktree`, `repo` e `settings` não existem
  ainda.**
- **FR-042**: Deeplinks `arapua://` DEVEM espelhar os comandos do CLI, com `automatedActionPolicy`
  (`cliOnly`/`never`/`always`) exigindo confirmação em diálogo (com timeout) quando não autorizado.
- **FR-043**: O app é **um binário só** (janela e CLI), então não há binário a instalar; a
  integração com os agentes é o hook de presença (`arapua agents install`). **Não há skill
  (`arapua-cli`/`arapua-deeplinks`) instalada nos agentes.**

### Persistência, ajustes e plataforma

- **FR-044**: A configuração DEVE viver em `$XDG_CONFIG_HOME/arapua/` (`config.json`,
  `routes.json`, `agents.json`, `github.json`, `palette.json`, `agenda.json`, `conversas.json`,
  `scripts.json`) e os scripts do repositório em `<repo>/.arapua/scripts.json` (e
  `.arapua/arapuaignore` para os padrões locais); o estado de UI e os layouts ficam num único
  `$XDG_STATE_HOME/arapua/state.json`. `repos.json` e `arapua.json` (config por repositório)
  **não existem**.
- **FR-045**: A decodificação DEVE ser tolerante campo a campo (campo inválido derruba o campo, não
  o arquivo) e artefatos irrecuperáveis DEVEM ser preservados ao lado (`*.corrupt`), nunca apagados.
- **FR-046**: Todo I/O externo que pode travar DEVE ter timeout (`zmx` 5 s; `git` nos comandos
  que a UI espera) e todo debounce/timeout DEVE ser testável sem sleep real — o vencimento entra
  por parâmetro (`Event::LiberarPendentes { agora }`, `proxima_gravacao`).
- **FR-047**: A janela de Ajustes DEVE cobrir as seções `geral`, `atalhos`, `terminal`,
  `notificações`, `agentes`, `scripts` e `dev` (as chaves de cada uma em `04` §1.5). As seções
  `worktrees`, `updates` e `forges` **não existem**: dependiam de features que não entraram, e
  forge saiu com a fase 8.
- **FR-048**: Os atalhos do app DEVEM ser todos `Ctrl+Alt+…` (o backend Wayland não reporta
  `Shift` no chord e assim não se rouba `Ctrl+T`/`Ctrl+D` do shell), customizáveis em
  Configurações → atalhos, com recusa de conflito e o atalho exibido em menu e tooltip (`02`
  §9.2). Atalho **global** de mostrar/ocultar a janela **não existe** (fora do escopo).
- **FR-049**: O app DEVE abrir a pasta/worktree no gerenciador de arquivos configurado
  (`file_manager` no `config.json`, com `xdg-open` como padrão) — não há catálogo de editores.
- **FR-050**: A interface DEVE manter contraste nos badges de "aguardando" e nos estados da linha
  (as cores saem de `theme::Palette`, nunca hex solto). Rótulos AT-SPI2 e "reduzir movimento" **não
  foram implementados**.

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

- **SC-001**: Uma pessoa cria uma worktree (`+` do repositório ou `Ctrl+Alt+N`), ela aparece na
  sidebar e abre terminal com o setup script — em menos de 10 s num repo médio com fetch desligado.
- **SC-002**: Fechar e reabrir o app restaura layout, títulos, cwd, zoom e agentes com **100% de
  igualdade** em 20 ciclos automatizados (propriedade: persistiu → restaurou → igual).
- **SC-003**: Uma aba hibernada continua atualizando título e gerando notificação em **100%** dos
  testes de leitura passiva (incluindo frames partidos).
- **SC-004**: O badge de agente muda em ≤ 1 s do evento real, em uso local e por SSH.
- **SC-005**: 60 fps no uso normal, com a sidebar de dezenas de worktrees e o terminal rolando
  (`docs/desempenho.md`: os números de referência saem de `make quadro` e `make bench`). A sidebar
  não é virtualizada: quem teria linha virtual são as listas grandes, e não é o caso hoje.
- **SC-006**: `arapua tab new --input "..."` dentro de uma aba cria a aba no worktree correto em
  ≥ 99% das execuções, e o UUID sai em stdout de forma parseável.
- **SC-007**: Todo comando do CLI responde dentro do `--timeout` declarado, com resposta de timeout
  do app (não do próprio CLI) quando estoura.
- **SC-008**: Os itens aplicáveis do checklist do `06` §9 passam manualmente num build de release
  (os de forge e de inspetor de arquivos saíram com eles).
- **SC-009**: Nenhum dado do usuário é destruído em falha: escrita atômica dos JSON de estado e
  `*.corrupt` preservado na leitura tolerante — verificado por teste (`persistence`).

---

## 8. Fora de escopo (v1)

Do `06` §7 (P2) e §8:

- Gate de licença / monetização (5 worktrees grátis) — decisão de produto independente; o fluxo
  permit→criação→confirmação existe, o gate **não**.
- **Forges** (`gh`/`glab`, PR/MR com checks, veredito de prontidão e ações de merge) e o inspetor de
  PR: a fase 8 foi descartada. O que existe de GitHub é a **conta por projeto** (`07`), que é env
  para a PTY, não leitura de PR.
- Inspetor de arquivos (`03` §8, FR-038/FR-039): fora — lazygit e superfile cobrem.
- SSH remoto (beta) e persistência remota de sessão.
- Updater próprio, analytics/crash reporting, hotkey global como requisito bloqueante, bandeja
  como requisito bloqueante.
- Window mode persistido, split de largura total, histórico rico de seleção por atalho numérico.
- Catálogo de ~40 editores, i18n, docking em janela separada.
- Migrações de schema do original (não há legado a migrar).
- IME (composição de texto) e OSC 8 (hyperlink por célula) seguem abertos no terminal
  (`terminal-fidelidade.md`).

---

## 9. Riscos herdados (do `06-porte-e-stack.md` §5) e a mitigação por stack

| # | Risco | Como está no código |
|---|---|---|
| 1 | IME/texto composto na grade | **Aberto**: o encoder do `ghostty-vt` cobre acento e tecla morta, mas não há IME de composição (`terminal-fidelidade.md` item 12) |
| 2 | API do emulador instável | Fixada na crate `ghostty-vt` 0.9 e isolada em `crates/terminal`; atualizar é subir a versão no `Cargo.toml` |
| 3 | Restauração inconsistente | Um caminho só (`persisted` por caminho de worktree) e `bootId` para descartar presença de outro boot; testes em `persistence`/`core-state` |
| 4 | Performance da sidebar/quadro | Perfil `dev` com dependências otimizadas, reflow só depois do tamanho assentar, cache de linha e `ARAPUA_PROFILE`/`make quadro` para medir |
| 5–6 | Hotkey global e bandeja | Fora do escopo: nada no código |
| 7 | `zmx` ausente (host remoto) | `sessions::disponivel()` — sem o binário a aba abre sem persistir e a barra avisa |
| 8 | Enumerar editores | Fora do escopo: o `file_manager` é um comando só (padrão `xdg-open`) |
| 9 | Cromagem seguindo o fundo do terminal | Fora do escopo |
| 10 | Paridade do hook de agente | Hook escreve no tty do pai; instaladores idempotentes com marcador, retomada por `OSC 3008` |
| 11 | Leitura passiva de sessão dormente | `sessions::passivo` + varredura de OSC, usados pela aba viva e pela dormente; testes em `sessions` |
| 12 | Timing do carrinho de notificação | `Event::LiberarPendentes { agora }` — o tempo entra no evento, então o teste é determinístico |
| 13 | Escopo explodindo | Fase 8 (forges) descartada e o inspetor de arquivos fora (§8 acima) |

---

## 10. Suposições e pontos a esclarecer

**Suposições adotadas**:

- O produto é alvo **Linux desktop** (X11 + Wayland), com Rust estável; sem suporte macOS na v1.
- `git`, `gh` e `zmx` são dependências de sistema (não são reimplementados).
- A base é um Cargo workspace (`make dev`/`make watch`) com sete crates — `arapua`, `core-state`,
  `terminal`, `sessions`, `git-repo`, `persistence` e `control` — e cada nó é testável sem abrir
  janela.
- O material de referência (`00-…` a `06-…`) é o documento de comportamento; esta spec é o
  contrato de produto e de prioridade.

**Pontos que ficaram decididos no código** (antes eram perguntas):

1. **Estado de UI**: `state.json` único em `$XDG_STATE_HOME/arapua`, sem GSettings.
2. **Atalhos**: todos `Ctrl+Alt+…` (o backend Wayland não reporta `Shift` no chord), customizáveis
   em Configurações → atalhos, com o atalho exibido em menu e tooltip (`02` §9.2).
3. **Licença**: `MIT OR Apache-2.0` (o gate de licença não existe).
4. **Empacotamento**: `make release` instala binário, `.desktop` e ícone em `~/.local/share`; pacote
   de distro/Flatpak não é decisão desta versão.
5. **SSH remoto**: fora da v1 — o repositório é sempre um caminho local.
