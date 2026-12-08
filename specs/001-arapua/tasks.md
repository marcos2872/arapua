# Tarefas: arapua — v1 (fase 1 em execução)

**Spec**: [spec.md](spec.md) | **Plano**: [plan.md](plan.md)

Marcação: `[x]` feito, `[~]` em andamento, `[ ]` pendente. Cada tarefa fecha com `make check`
verde.

## Fase 1 — Estado e layout de abas/splits

- [x] **T001** Criar `crates/core-state` no workspace (sem I/O, sem GPUI)
- [x] **T002** IDs opacos (`PaneId`, `TabId`) e árvore binária de splits (`Layout`, `Axis`, `Pane`)
- [x] **T003** `Event`/`Command`/`update` do layout: nova aba, fechar, selecionar, dividir, focar
- [x] **T004** Testes do `update`: vizinho ao fechar, painel vazio é válido, foco determinístico
- [x] **T005** `ui/tab_strip` e `ui/tab`: abas com título, botão `+`, fechar, aba selecionada
- [x] **T006** `ui/pane` + `ui/split_tree`: render recursivo por razão, foco por direção
- [x] **T007** Ligar o `Root` ao `core-state` (despachar eventos e `cx.notify`)
- [x] **T008** Atalhos: nova aba, fechar aba, split vertical/horizontal, foco por direção
  (Ctrl+T/W/D, Ctrl+Shift+D, Ctrl+Tab, Ctrl+Alt+←/→; a troca em runtime está em T257 e a
  captura foi validada por screenshot, não por injetor de teclado)

## Fase 2 — Repositórios e worktrees

- [x] **T101** `ui/sidebar` com seções (pinned, ativas, arquivadas) e linhas por worktree
  (hoisting de Active por notificação/agente fica na fase 6, porque depende deles)
- [x] **T102** `crates/git-repo`: listar worktrees e branches via `git worktree list --porcelain`
- [x] **T103** Adicionar repositório por caminho; classificar git × pasta
- [x] **T104** `Event`/`Command` de repositório e worktree no `core-state`
- [~] **T105** Criar worktree (rápido e com prompt) + linha de progresso
  (modo rápido pronto: `<adjetivo>-<animal>`, base = branch padrão, em `~/.arapua/repos/<repo>/`;
  o diálogo já escolhe a base numa lista de branches locais + remotas do repositório — a padrão no
  topo, `↑`/`↓` ou clique; faltam validação de duplicidade em tempo real, upstream, fetch, destino
  e a linha de progresso por estágios)
- [x] **T106** Pin, arquivar, deletar com confirmação

## Fase 3 — Superfície de terminal

- [x] **T201** `crates/ghostty`: bindings FFI do `libghostty-vt` atrás de `Terminal`/`Snapshot`
- [x] **T202** PTY própria + `fork`/`exec` do shell, ligada ao `feed` do VT
- [x] **T203** Render do grid no GPUI (glifos, cores por célula, cursor)
  (canvas único: métrica medida na fonte, avanço forçado por coluna, largura de glifo do emulador,
  cursor com forma e pisca)
- [~] **T204** Teclado, seleção, copy/paste, scroll, IME
  (key encoder do ghostty, seleção, scroll, bracketed paste; falta IME)
- [x] **T205** Aba com conteúdo de terminal no lugar do placeholder

## Fase 3.5 — Menu e Configurações

- [x] **T251** Menu principal (☰): popover com Sobre, Configurações (`Ctrl+,`) e sidebar
- [x] **T252** Sobre: nome, versão, descrição e links do `repository` do `Cargo.toml`
- [x] **T253** Tela de Configurações: nav à direita, seções geral/terminal, aplicação ao vivo
- [x] **T254** Tema em runtime: `theme::Palette` escura/clara + `sistema` seguindo a janela
- [x] **T255** Paletas do terminal (xterm/tomorrow/solarized) e `Terminal::set_palette`
- [x] **T256** Persistência em `~/.config/arapua/config.json` (parser tolerante, escrita atômica)
- [x] **T257** Aba `atalhos`: os 17 atalhos em tabela, captura da combinação, recusa de conflito,
  reset por linha e geral, persistido em `shortcut.<nome>` no `config.json`
- [ ] **T258** Idioma da interface (linha existe, desabilitada)

## Fase 3.6 — Desempenho e ferramentas de `dev`

- [x] **T261** Perfil de `dev` com dependências em `opt-level = 3` (quadro de 25 ms para 13,3 ms)
- [x] **T262** Reflow coalescido: `RESIZE_SETTLE` de 60 ms, sem reflow enquanto o divisor anda
- [x] **T263** Aba `dev`: liga/desliga fps na barra de status e registro com filtro por nível
- [x] **T264** Log `quadro lento` com a quebra por etapa (árvore, prepaint, texto, pump, resize)
- [x] **T265** `ARAPUA_PROFILE=1` e `ARAPUA_UI_DEMO_RESIZE=1` para medir o pior caso sem mouse

## Fase 4 — Sessões e persistência

Plano detalhado (contratos do `zmx` verificados, schema do `state.json`, testes e commits):
[fase-4-plano.md](fase-4-plano.md).

- [x] **T301** `crates/sessions`: attach/cria sessão `zmx`, timeout de 5 s (`make zmx` empacota o
  release 1.0.2 com sha256; sem ele a aba abre e a barra avisa que não persiste)
- [x] **T302** `crates/persistence`: `config.json`, `state.json`, layouts v2 (decodificação tolerante)
  (caminhos XDG, escrita atômica, `*.corrupt`, `schemaVersion` futura em somente leitura)
- [x] **T303** Restaurar layout no boot e salvar no quit
  (`routes.json` reabre os repositórios; gravação com debounce de 300 ms e teto de 2 s, flush no
  `Drop`; identidade por caminho, não por id de worktree)
- [x] **T304** Leitor passivo de sessão dormente (título, sino, presença)
  (socket + frames do `zmx`, varredura de OSC, hibernação de 5 min preservando as 3 worktrees
  recentes; presença/`OSC 3008` só é capturada, o modelo de badge é da fase 6)

## Fase 5 — Controle externo

Plano detalhado (protocolo do socket, rotas de deeplink, política e env das sessões):
[fase-5-plano.md](fase-5-plano.md).

- [x] **T401** `crates/control`: socket local + protocolo do CLI
  (diretório em `$XDG_RUNTIME_DIR/arapua` com `pid-<pid>`, linha JSON por conexão, queries
  `worktrees`/`tabs`/`panes`, cliente e servidor sem GPUI; socket de pid morto é limpo no boot)
- [x] **T402** Binário `arapua` (`open`, `tab`, `pane`) com contexto por env var
  (binário único com despacho por `argv`: `tab list|new|focus|close|rename|send`,
  `pane list|focus|split|close`, `socket`; alvo por id ou pelos `ARAPUA_*` que a sessão recebe)
- [x] **T403** Handler de `arapua://` com `automatedActionPolicy`
  (rotas de worktree/aba/painel/settings; `cliOnly`|`never`|`always` no `config.json`; `make
  desktop` registra `x-scheme-handler/arapua` com `xdg-mime`)

## Fase 6 — Agentes e notificações

Plano detalhado (gramática do `OSC 3008`/`7501`, carrinho das notificações, arquivos de hook e
commits): [fase-6-plano.md](fase-6-plano.md).

- [x] **T501** Scanner de OSC 3008/7501 no stream; modelo de presença
  (`sessions::osc` lê `7501`; o `pump` do terminal passa os mesmos bytes pelo scanner; interpretação,
  transições, `error` pegajoso e liveness em `core-state::agente`; `Tab.agents` no `state.json`)
- [x] **T502** Badges na sidebar e na aba; sweep de liveness
  (`ui/agent_badge`: chip com a inicial + cor do estado; seção `ativas` com hoisting; sweep no boot
  numa thread + tick de 30 s sobre `/proc`)
- [x] **T503** Instaladores idempotentes (Claude, Codex, OpenCode, Pi)
  (`arapua agents list|install|remove`: hook JSON podável por marcador em Claude/Codex e módulo
  TS próprio em OpenCode/Pi; script emissor em `$XDG_DATA_HOME/arapua/hooks`, marcador
  `arapua-managed-hook`, registro em `agents.json`)
- [x] **T504** Notificações in-app, retenção, jump-to-unread
  (`core-state::notificacoes`: quatro fontes, carrinho do `OSC 9` de 0,5 s, retenção por worktree,
  lido/não lido; ponto na linha + popover; `Ctrl+Alt+U`; notificações são memória do processo)

## Fase 7 — Conforto

Plano detalhado: [fase-7-plano.md](fase-7-plano.md).

- [x] **T601** Command palette (fuzzy, recência, itens desabilitados sem contexto)
  (`core-state::paleta`: match sem acento, bônus de início de palavra, atalho na busca, recência
  persistida em `palette.json`; catálogo montado pelo `Root` com o contexto da tela; `Ctrl+Alt+P`,
  `Ctrl+Alt+K` já filtrado por worktree)
- [x] **T602** Inspetores (git/PR, arquivos, notificações)
  (painel à direita de 320 px com `notificações` — filtros, marcar lida, remover, pular — e `git`
  local: branch, ahead/behind, `+N/−N` do índice e da árvore, conflitos; leitura do git em thread a
  cada 3 s. **Arquivos** fica fora: lazygit e superfile cobrem. **PR** é a fase 8)
- [x] **T603** Scripts (setup, run, archive, delete) com env vars
  (`.arapua/scripts.json` na raiz do repo + global em `$XDG_CONFIG_HOME/arapua/scripts.json`, repo
  vence em colisão de id; tipos `setup`/`run`/`test`/`lint`/`format`/`deploy`/`custom`; aba própria
  com `ARAPUA_SCRIPT_*`, rodar de novo foca, parar mata a PTY, `setup` automático na worktree nova.
  `archive`/`delete`/`open-file` e o bloqueio por exit code ficam para quando existir o explorador e
  a operação de arquivar/deletar com espera)
- [x] **T604** Janela de Ajustes (atalhos customizáveis já entregues em T257)
  (seções `notificações` — as cinco chaves que só existiam no JSON — e `scripts`; seção `agentes` veio
  na fase 6. `worktrees`/`updates`/`forges` continuam fora: dependem de features que não existem)

## Fase 8 — Forges

- [ ] **T701** `gh`/`glab`: PR por branch, checks, veredito de prontidão
- [ ] **T702** Ações de merge gated por capacidade
