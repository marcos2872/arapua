# arapua — referência de produto e comportamento

> **Nota sobre nomes.** *arapua* (*Trigona spinipes*, abelha nativa do Brasil sem ferrão) é o
> nome definitivo do produto. Substituiu o codinome `Agterm` do app macOS de referência em
> todos os identificadores técnicos (binário do CLI, scheme de deeplink, arquivos de config,
> prefixo das variáveis de ambiente, diretórios). Se algum `agterm` escapar em um documento,
> é bug de porte. Os documentos usam *o app de referência* para a implementação macOS e
> *o arapua* para o produto a construir.

Este conjunto de documentos descreve **o que o produto faz, como se comporta e como é
montado**, como especificação de produto e de comportamento, para permitir uma
reimplementação do zero em **Rust + GPUI** — sem reaproveitar uma linha do código Swift.

A regra de leitura é: **nada aqui depende de Swift, SwiftUI, TCA ou AppKit** para ser
entendido. Onde a implementação de referência usa uma API da Apple, o texto descreve o
*efeito observável* primeiro e a API só como nota. O documento de plataforma é o
`06-porte-e-stack.md`, que faz o de-para (macOS → Rust/GPUI/libghostty) e a lista de riscos.

---

## 1. O que é o produto

Um **terminal nativo de desktop** que organiza o trabalho de vários agentes de código
(Claude Code, Codex, Copilot, OpenCode, Pi…) rodando **em paralelo**, cada um no seu
próprio *git worktree*. A janela é um centro de comando:

- uma **sidebar** com repositórios, worktrees, pinned, ativos, arquivados;
- um **painel de detalhe** com o terminal real (abas, splits, zoom);
- dois **inspetores** (git e notificações) — arquivos e PR não entraram;
- um **command palette** que alcança praticamente toda ação;
- um **CLI** (`arapua`) e **deeplinks** (`arapua://`) que comandam o app de fora.

Os dois diferenciais que sustentam o resto:

1. **Sessões persistentes.** Cada superfície de terminal roda dentro do `zmx`, um daemon
   de sessão. Fechar o app ou cair a conexão SSH: ao voltar, cada sessão reata exatamente
   onde estava, com scrollback. Reiniciar a máquina mata os processos (sessão = processo):
   o que volta é a **aba** — no mesmo diretório e, quando o agente reportou o comando de
   retomada, com a conversa dele (`pi --session`, `claude --resume`) —, não o processo.
2. **Presença de agente.** O app detecta qual agente está em cada painel e mostra um
   badge vivo — trabalhando, aguardando você, ocioso, com erro — inclusive por SSH,
   porque o canal de eventos é o próprio stream do terminal (OSC).

---

## 2. Escala do código original

| Medida | Valor |
|---|---|
| Arquivos Swift (app + settings + CLI) | 383 |
| Linhas Swift | ~90.600 |
| Maiores reducers/gerentes | `RepositoriesFeature` (7.330 linhas), `AppFeature` (4.052), `WorktreeTerminalManager` (2.338), `CommandPaletteFeature` (1.814), `GitClient` (1.788) |
| Testes | ~150 arquivos de teste |

Alvos (targets) do projeto:

| Alvo | Papel |
|---|---|
| `arapua` | Aplicativo: cenas, agregado de estado (`AppFeature`), features, clientes, infraestrutura de terminal, menus |
| `SettingsFeature` | A janela de Ajustes (feature + views) |
| `SettingsShared` | Biblioteca compartilhada: modelos persistidos, lógica de instalação de agentes, persistência de settings, clientes de shell/notificação/analytics |
| `arapua-cli` | O binário `arapua` (swift-argument-parser) |
| `Resources/arapua-wt` (submódulo) | Script `wt` que lista e cria worktrees com JSON |
| `ThirdParty/ghostty` (submódulo) | `libghostty` — emulador/renderizador de terminal |
| `ThirdParty/zmx` (submódulo) | Daemon de sessão persistente |

---

## 3. Índice

| Documento | Conteúdo |
|---|---|
| [`spec.md`](spec.md) | **Contrato de produto**: histórias priorizadas, casos de borda, FR-001…FR-034 e FR-040…FR-050 (FR-035…FR-039 saíram com forges e o inspetor de arquivos), entidades, critérios de sucesso, fora de escopo, riscos |
| [`01-conceitos-e-arquitetura.md`](01-conceitos-e-arquitetura.md) | Modelo de domínio (repositório → worktree → aba → painel → superfície), IDs, estados, arquitetura em camadas e fluxo de dados, convenções transversais |
| [`02-interface-e-aparencia.md`](02-interface-e-aparencia.md) | Layout da janela, sidebar linha a linha, toolbar, tab strip, painéis, inspetores, command palette, barra de menus, janela de Ajustes, cores, tipografia, ícones, tabela completa de atalhos |
| [`03-funcionalidades.md`](03-funcionalidades.md) | Catálogo funcional por área com as regras de comportamento (o "o quê" e o "quando") |
| [`04-dados-persistencia-e-ambientes.md`](04-dados-persistencia-e-ambientes.md) | Arquivos, esquemas JSON, chaves de estado de UI, variáveis de ambiente, migrações, tolerância a dados corrompidos |
| [`05-integracoes-e-protocolos.md`](05-integracoes-e-protocolos.md) | git/`wt`, `zmx` (argv, socket, leitura passiva de sessão dormente), Ghostty (OSC, temas, keybinds), hooks e protocolo de presença de agente, GitHub/GitLab, SSH remoto, socket do CLI, deeplinks, notificações, updater |
| [`06-porte-e-stack.md`](06-porte-e-stack.md) | Decisão de terminal (núcleo VT do Ghostty + desenho no GPUI), matriz de tecnologia macOS → Rust/GPUI, modelagem de estado, componentes, riscos, fases, matriz de paridade, o que não copiar e checklist de paridade |

---

## 4. Resumo do porte (leia isto se ler só um capítulo)

1. **O terminal é a parte difícil, e ela já existe.** O núcleo VT do `libghostty` (mesmo núcleo
   Zig do Ghostty) entra pela crate `ghostty-vt`; o arapua desenha a grade na janela GPUI em vez de
   escrever um emulador.
2. **O `zmx` já é multiplataforma.** A persistência de sessão não precisa ser
   reinventada: é um processo externo por superfície.
3. **O que precisa ser reescrito é o "centro de comando":** sidebar com agregações,
   worktrees via git, presença de agente por hooks/OSC, inspetores, palette, CLI e
   deeplinks. Isso é ~70% da complexidade *de produto* e ~50% do código.
4. **Três subsistemas concentram o risco:** (a) a integração de renderização do
   terminal e o ciclo de vida de superfícies; (b) os hooks+OSC de presença de agente;
   (c) a persistência de layout (abas/splits) casada com as sessões.
5. **O que ficou de fora da v1** (cortado e registrado em `spec.md` §8): SSH remoto, forges
   (GitHub/GitLab: PR, checks, merge), inspetor de arquivos, licença, updater, analytics/crash
   reporting, catálogo de ~40 editores externos, docking de painel em janela separada.
6. **Duas peças silenciosas sustentam a sensação de produto** e são fáceis de esquecer
   no plano: (a) a *leitura passiva das sessões dormentes* — a aba hibernada continua
   alimentando título, sino e presença porque o app segue escutando o socket do daemon
   sem renderizar; (b) o *inspetor de arquivos com git de verdade* — stage/unstage,
   descartar, mover com resolução de conflito, paginação por diretório.

---

## 5. O que este mapeamento não é

- Não é um guia de build do projeto original (isso está em `AGENTS.md` e no `README.md`
  da raiz).
- Não propõe código. O `06` propõe *stack* e fases, não implementação.
- Não cobre a landing page (`apps/arapua.sh`), que é um Worker/Next separado.
