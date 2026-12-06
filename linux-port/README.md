# Agterm — mapeamento completo para reimplementação no Linux

> **Nota sobre nomes.** `Agterm` é o codinome provisório do produto Linux. Ele aparece
> nos identificadores técnicos que o produto precisa ter (binário do CLI, scheme de
> deeplink, arquivos de config, prefixo das variáveis de ambiente, diretórios). Troque o
> codinome em uma passada global quando a marca for definida; os documentos usam
> *o app*, *o original* e *o clone* para falar das três coisas distintas: o produto a
> construir, a implementação macOS de referência e o resultado do porte.

Este conjunto de documentos descreve **o que o produto faz, como se comporta e como é
montado**, como especificação de produto e de comportamento, para permitir uma
reimplementação do zero em Linux — sem reaproveitar uma linha do código Swift.

A regra de leitura é: **nada aqui depende de Swift, SwiftUI, TCA ou AppKit** para ser
entendido. Onde a implementação original usa uma API da Apple, o texto descreve o
*efeito observável* primeiro e a API só como nota. O único documento que fala de
plataforma é o `06-porte-para-linux.md`, que faz o de-para e a lista de riscos.

---

## 1. O que é o produto

Um **terminal nativo de desktop** que organiza o trabalho de vários agentes de código
(Claude Code, Codex, Copilot, OpenCode, Pi…) rodando **em paralelo**, cada um no seu
próprio *git worktree*. A janela é um centro de comando:

- uma **sidebar** com repositórios, worktrees, pinned, ativos, arquivados;
- um **painel de detalhe** com o terminal real (abas, splits, zoom);
- três **inspetores** (git/pull request, arquivos, notificações);
- um **command palette** que alcança praticamente toda ação;
- um **CLI** (`agterm`) e **deeplinks** (`agterm://`) que comandam o app de fora.

Os dois diferenciais que sustentam o resto:

1. **Sessões persistentes.** Cada superfície de terminal roda dentro do `zmx`, um daemon
   de sessão. Fechar o app, reiniciar a máquina, cair a conexão SSH: ao voltar, cada
   sessão reata exatamente onde estava, com scrollback.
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
| `agterm` | Aplicativo: cenas, agregado de estado (`AppFeature`), features, clientes, infraestrutura de terminal, menus |
| `SettingsFeature` | A janela de Ajustes (feature + views) |
| `SettingsShared` | Biblioteca compartilhada: modelos persistidos, lógica de instalação de agentes, persistência de settings, clientes de shell/notificação/analytics |
| `agterm-cli` | O binário `agterm` (swift-argument-parser) |
| `Resources/git-wt` (submódulo) | Script `wt` que lista e cria worktrees com JSON |
| `ThirdParty/ghostty` (submódulo) | `libghostty` — emulador/renderizador de terminal |
| `ThirdParty/zmx` (submódulo) | Daemon de sessão persistente |

---

## 3. Índice

| Documento | Conteúdo |
|---|---|
| [`01-conceitos-e-arquitetura.md`](01-conceitos-e-arquitetura.md) | Modelo de domínio (repositório → worktree → aba → painel → superfície), IDs, estados, arquitetura em camadas e fluxo de dados, convenções transversais |
| [`02-interface-e-aparencia.md`](02-interface-e-aparencia.md) | Layout da janela, sidebar linha a linha, toolbar, tab strip, painéis, inspetores, command palette, barra de menus, janela de Ajustes, cores, tipografia, ícones, tabela completa de atalhos |
| [`03-funcionalidades.md`](03-funcionalidades.md) | Catálogo funcional por área com as regras de comportamento (o "o quê" e o "quando") |
| [`04-dados-persistencia-e-ambientes.md`](04-dados-persistencia-e-ambientes.md) | Arquivos, esquemas JSON, chaves de estado de UI, variáveis de ambiente, migrações, tolerância a dados corrompidos |
| [`05-integracoes-e-protocolos.md`](05-integracoes-e-protocolos.md) | git/`wt`, `zmx` (argv, socket, leitura passiva de sessão dormente), Ghostty (OSC, temas, keybinds), hooks e protocolo de presença de agente, GitHub/GitLab, SSH remoto, socket do CLI, deeplinks, notificações, updater |
| [`06-porte-para-linux.md`](06-porte-para-linux.md) | Matriz de tecnologia macOS → Linux, decisões em aberto, riscos, cortes sugeridos para a v1, fases de implementação e checklist de paridade |

---

## 4. Resumo do porte (leia isto se ler só um capítulo)

1. **O terminal é a parte difícil, e ela já existe no Linux.** O Ghostty é um app
   GTK4 no Linux; o `libghostty` expõe o mesmo núcleo Zig que o Agterm usa. Um clone
   Linux pode embutir `libghostty` numa superfície GTK (equivalente ao
   `ghostty_surface_new`/`apprt`), em vez de escrever um emulador.
2. **O `zmx` já é multiplataforma.** A persistência de sessão não precisa ser
   reinventada: é um processo externo por superfície.
3. **O que precisa ser reescrito é o "centro de comando":** sidebar com agregações,
   worktrees via git, presença de agente por hooks/OSC, inspetores, palette, CLI e
   deeplinks. Isso é ~70% da complexidade *de produto* e ~50% do código.
4. **Três subsistemas concentram o risco:** (a) a integração de renderização do
   terminal e o ciclo de vida de superfícies; (b) os hooks+OSC de presença de agente;
   (c) a persistência de layout (abas/splits) casada com as sessões.
5. **O que pode ser cortado na v1 sem matar o produto:** SSH remoto, GitLab, licença,
   updater, analytics/crash reporting, suporte a ~40 editores externos, docking de
   painel em janela separada.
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
- Não cobre a landing page (`apps/agterm.sh`), que é um Worker/Next separado.
