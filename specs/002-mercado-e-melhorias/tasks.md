# Tarefas: arapua — mercado, lacunas e melhorias (spec 002)

**Spec**: [spec.md](spec.md) | **Contrato base**: [../001-arapua/spec.md](../001-arapua/spec.md)

Marcação: `[x]` feito, `[~]` em andamento, `[ ]` pendente. Cada tarefa fecha com `make check`
verde. Teste novo entra em `specs/001-arapua/tests.md`; UI é validada com `ARAPUA_UI_DEMO_*` ou
função pura testável. Nada aqui pode criar painel permanente na área de trabalho: recurso novo vive
em paleta, overlay sob demanda, atalho ou Configurações.

## Fase 8 — Onda 1: terminal e conforto (sem UI nova)

- [x] **T701** Busca no terminal (`Ctrl+Alt+S`, atalho `search` em `Shortcut::ALL`) com destaque,
  próximo/anterior e navegação no scrollback; `Esc` fecha e devolve o foco à grade; sem busca na
  saída do shell (procura no buffer do emulador). Feito com `ghostty_vt::search::Search`
  (scrollback + viewport), barra flutuante e `Screen::search_*` testado; configurável e sem
  roubar `Ctrl+F` de readline/TUIs.
- [x] **T702** Notificação do sistema via freedesktop (`org.freedesktop.Notifications`) por D-Bus
  direto (`zbus`), com som opcional, silenciar superfície/aba, "não perturbe" e fallback silencioso
  quando não há D-Bus; chaves novas em Configurações → notificações e teste de ida e volta no
  `config.json`.
- [x] **T703** Fallback de presença de agente: quando não houver hook/OSC, usar processo em
  foreground e título da aba (regras puras em `core-state::agente`, leitura fora da thread de UI);
  não degradar a precisão de quem já emite OSC 3008/7501.
- [x] **T704** OSC 8: expor `GridRef::hyperlink_uri` no `Grid`, desenhar sublinhado/estado e abrir
  no clique com validação de esquema; atualizar `terminal-fidelidade.md`.
- [~] **T705** IME/composição de texto no terminal: spike mínimo no GPUI + implementação do caminho
  escolhido; se o GPUI não expuser o necessário, registrar o bloqueio e a alternativa em
  `terminal-fidelidade.md` em vez de deixar meia implementação. Spike feito: GPUI 0.2.2 não expõe
  eventos de composição/IME (`KeyDownEvent`/`KeyUpEvent` só têm `key_char`); bloqueio e caminho
  (API upstream ou ponte Wayland/X11) registrados em `terminal-fidelidade.md` §IME.
- [x] **T706** `Ctrl+Alt+1…9` para saltar para as worktrees visíveis (índice na dica/tooltip e na
  paleta); registrar em `Shortcut::ALL` e recusar conflito como os demais atalhos. Feito com
  `Shortcut::Worktree1…9` (`worktree_1…worktree_9`), configurável como os demais e sem roubar
  `Ctrl+1…9` do terminal; a paleta mostra o chord nas nove primeiras worktrees.
- [~] **T707** QoL de abas e painéis: renomear aba inline, arrastar/reordenar abas, mover aba entre
  painéis, menu de contexto da aba (renomear, fechar, fechar outras) e fechar só no hover.
  Parcial: `×` só aparece na aba selecionada/no hover; renomear inline, drag/reorder, mover entre
  painéis e menu de contexto ficam pendentes.
- [x] **T708** Zoom de painel: maximizar/restaurar um split preservando as razões; atalho e item de
  paleta; distinto do zoom de fonte (`Ctrl+Alt+I/O`).
- [x] **T709** Worktree nova herda arquivos locais ignorados do checkout principal (`.env`,
  `.envrc`, configs locais), nunca arquivos não rastreados; padrões configuráveis por repositório
  (`.arapua/arapuaignore` ou chave equivalente) e opção em Configurações.
- [x] **T710** Criar worktree a partir de tarefa: campo opcional de prompt no diálogo de nova
  worktree, escolha de preset de agente e início do agente já na primeira aba; nome da branch
  derivado localmente/editável (sem LLM).
- [x] **T711** Paridade de CLI e deeplinks: subcomandos `worktree` (list/new/archive/delete),
  `repo` (list/add/remove) e `settings` (abrir seção) com rotas equivalentes em `arapua://`,
  respeitando `automated_action_policy`.
- [x] **T712** Temas e tipografia do terminal: 8–12 paletas curadas com preview em Configurações e
  escolha de família de fonte persistida em `config.json`; manter `xterm` como default.
- [x] **T713** Modo foco: atalho/paleta esconde sidebar, tab strip e barra de status e expande o
  terminal; repetir restaura. Estado de sessão (não grava no disco) ou chave própria em
  `config.json` se for útil entre boots — decidir no teste.
- [~] **T714** Polimento minimalista da sidebar e abas: seleção com acento fino, ações no hover/`⋯`,
  agente como ponto/anel pequeno, aba ativa discreta, `×` no hover e hoist opcional de quem espera
  você (sem seção nova); atualizar `02-interface-e-aparencia.md`. Parcial: acento fino na linha
  selecionada, anel discreto no agente e `×` no hover feitos; hoist opcional e atualização do
  documento de interface ficam pendentes.
- [ ] **T715** Passe visual de consistência: spacing/radii/contraste do kit, foco de teclado
  visível, toasts, empty states, tema claro, transições de 120–180 ms e opção "reduzir movimento";
  conferir com screenshots de `ARAPUA_UI_DEMO_*`.
- [x] **T716** Empacotamento Linux: targets `make` para `.deb`, RPM, AppImage e Flatpak (e receita
  AUR), usando o `make release` atual; reaproveitar a instalação de desktop/ícone já existente e
  documentar em `docs/dev.md`. Feito (`package-deb`, `package-rpm`, `package-appimage`,
  `package-flatpak`, `packages`), com manifest Flatpak, `PKGBUILD` AUR e seção em `docs/dev.md`;
  os artefatos não foram gerados nesta máquina (ferramentas de pacote ausentes).

## Fase 9 — Onda 2: atenção, revisão e fluxo de agentes

- [x] **T721** Overlay "Atenção": lista única dos agentes/superfícies esperando o usuário, ordenada
  por tempo de espera, com salto por `Enter`, marcar como lido e fechar com `Esc`; atalho registrado
  em `Shortcut::ALL` e item de paleta; sem painel fixo. Feito em `core-state::atencao` (fila pura,
  eventos `FocarSuperficie`/`MarcarAtencaoLida`), overlay `ui/attention`, `Ctrl+Alt+A` e item da
  paleta; `m` marca lido sem sair.
- [x] **T722** Overlay "Revisão" (leitura): para a worktree ativa, lista de arquivos alterados e
  diff por arquivo/hunk (working tree + staged), aberto por paleta/atalho e fechado com `Esc`;
  leitura do git fora da thread de UI. Feito com `git-repo::{alteracoes, diff_do_arquivo}`, overlay
  `ui/review`, threads de leitura no tick de 8 ms, `Ctrl+Alt+E` e item da paleta; diff separa
  staged/árvore e mostra não rastreado como adicionado.
- [x] **T723** Revisão (ações): stage/unstage, commit com mensagem, descartar alterações com
  confirmação e abrir no `lazygit`/gerenciador configurado quando o usuário preferir; operações
  destrutivas respeitam `automated_action_policy`. Feito com `git-repo::{preparar_arquivo,
  despreparar_arquivo, descartar_arquivo, commit}`, ações na thread de UI fora do quadro; descarte
  sempre confirma (diálogo de perigo; `g` prefere `lazygit` ou usa o gerenciador configurado).
- [x] **T724** Checkpoints de worktree: snapshot barato antes de rodar agente/script (refs ocultas
  ou equivalente sem tocar HEAD/index), listar/restaurar/descartar checkpoint; testes em
  `git-repo` com repositório real e `tempfile`. Feito com índice temporário + `commit-tree` em
  `refs/arapua/checkpoints/<worktree>/…`, overlay `ui/checkpoints` (salvar/restaurar/descartar com
  confirmação), paleta e snapshot automático antes de script/agente.
- [x] **T725** Broadcast: enviar um texto a todos os agentes vivos do worktree/projeto (ou todos da
  janela) com confirmação e relatório por alvo; disponível na paleta e no CLI, sem botão fixo na
  barra. Feito com overlay `ui/broadcast` em três etapas (editar/confirmar/relatório), itens de
  paleta para worktree e todos, e `arapua broadcast -i <texto> [--all]` + deeplink `broadcast`
  (sensível para a política; relatório por alvo na UI e erro detalhado no CLI).
- [x] **T726** Presets de agente: detectar binários instalados (Claude, Codex, OpenCode, Pi, Amp…),
  abrir agente em nova aba a partir da paleta/menu com preset configurável em Configurações;
  reutilizar o caminho de sessão/hook existente. Feito: detecção no `PATH` + pastas próprias,
  inclui `amp`, itens `agente-*` na paleta, item "abrir agente" no menu (paleta filtrada),
  `defaultAgent` em Configurações → agentes e reutilização de `abrir_agente_na_aba`/`zmx`.
- [x] **T727** Auto-arquivo/prune de worktrees: opção em Configurações para arquivar ou apagar após
  N dias sem atividade ou após branch integrada; nunca apagar sem confirmação/política explícita e
  preservar layout até o arquivamento. Feito com opções `autoArchiveDays`, `autoArchiveMerged` e
  `autoPruneDays` em Configurações → geral; avaliação assíncrona por último commit e branch
  integrada; arquivamento preserva layout/abas e o prune só abre confirmação (nunca apaga sozinho).
- [x] **T728** Tray opcional (StatusNotifierItem): ícone com contagem de quem espera você, clique
  abre/joga para a janela, menu mínimo; desligado por padrão em Configurações; degradar sem erro
  quando não houver tray. Feito com `zbus` (StatusNotifierItem + DBusMenu mínimos: Abrir, Atenção,
  Sair), ícone ARGB32 âmbar, atualização de título/contagem e falha silenciosa sem D-Bus/watcher;
  `trayEnabled` desligado por padrão.

## Fase 10 — Onda 3: sob demanda

- [x] **T731** Busca e retomada de sessões: indexar conversas dos agentes por projeto e retomar uma
  conversa; handover entre agentes diferentes fica como spike separado. Feito com
  `persistence::conversas` (Pi/Claude/Codex JSONL + OpenCode via `sqlite3` local, cache
  `conversas.json`), itens `conversa` na paleta filtrados pelo projeto, varredura em thread e
  retomada `pi --session`/`claude --resume`/`codex resume`/`opencode --session` pelo mesmo argv
  validado (`Event::SetTabRetomada`); handover entre agentes diferentes não foi implementado
  (spike separado).
- [x] **T732** Uso de tokens/limites: leitura opcional do uso/contexto dos agentes com chip em
  Configurações ou barra de status (desligado por padrão); sem envio de dados para fora. Feito
  com `showTokenUsage` (padrão falso), leitura local do último usage (Pi/Claude/Codex/OpenCode)
  em thread a cada 5 s, atualização imediata ao trocar de aba/agente (descarta leitura da aba
  antiga), fallback do OpenCode pela sessão mais recente do diretório da worktree, janela de
  contexto do Pi via `models-store.json` e chip `tokens:` na barra de status; nenhum dado sai da
  máquina.
- [x] **T733** Skills e MCP por agente em Configurações → agentes: instalar/listar/remover skills e
  servidores MCP conhecidos por agente, idempotente e com dry-run. Feito com
  `persistence::extras` (skill `arapua` e servidor MCP `arapua = arapua mcp` nos quatro agentes,
  marca de ownership no JSON/TOML, conflito de terceiro recusado sem tocar no arquivo), botões em
  Configurações → agentes e `arapua agents skill|mcp list|install|remove [agente] [--dry-run]`;
  a skill embutida ensina também o agendamento pelo CLI/MCP.
- [~] **T734** Múltiplas contas de agente por projeto: diretório de configuração/env por conta,
  escolhida ao abrir a aba, como o GitHub por projeto já faz; nunca guardar credenciais no app.
  Descartado por decisão de produto: a única conta por projeto é a do GitHub (`07`), que já atende;
  a implementação de contas de agente foi removida.
- [x] **T735** Agendamento simples: rodar script ou enviar prompt em horário/gatilho (ex.: script
  falhou), com fila e cancelamento visíveis; não copiar "Overlord"/regras complexas. Feito com
  `core-state::agenda` puro e `agenda.json` (fila persistida), Configurações → agenda com dois
  selects na mesma linha (projeto e worktree/branch; o segundo fica travado na branch padrão
  quando o projeto só tem a principal), ação script/prompt,
  gatilho por atraso ou após falha de script do projeto, executar agora e cancelar; fila verificada
  a cada segundo e falha detectada pelo código de saída do script. Também no CLI/MCP:
  `arapua agenda list|add|cancel` e ferramentas `arapua_agenda_*` (instruções na skill embutida).
- [x] **T736** SSH remoto (spike): validar `zmx` remoto, túnel multiplexado e leitura de OSC sobre
  SSH; só implementar se o custo couber depois do loop local. Spike registrado em
  `t736-ssh-remoto.md`: arquitetura mínima, limites de git/arquivos locais e decisão de adiar a
  implementação (sem host remoto neste ambiente; nenhum código SSH entrou).
- [x] **T737** MCP local fino sobre o CLI/socket existente, se houver demanda de agentes controlando
  o arapua; sem duplicar comandos nem expor I/O arbitrário. Feito `arapua mcp` (JSON-RPC 2.0 por
  stdio) com ferramentas que só mapeiam para subcomandos existentes (`repo list`, `worktree list`,
  `tab list/new/send`, `pane list`, `broadcast`, `agenda list/add/cancel`, `settings`), sem
  shell/argv arbitrário; coberto por testes puros de protocolo e mapeamento, e instalável pela
  skill/MCP de T733.

## Fora de escopo (não copiar agora)

Kanban/task board, editor e árvore de arquivos embutidos, chat com LLM, nuvem/celular, relay de
celular, mesh entre agentes, analytics/crash reporting, catálogo de editores externos, inspetor de
forge/PR/CI (no máximo status somente leitura via `gh` atrás de Configurações, decisão futura),
updater próprio (pacotes Linux cobrem).
