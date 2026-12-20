# Especificação: arapua — mercado, lacunas e melhorias (spec 002)

**Feature**: `002-mercado-e-melhorias`

**Criado**: 2026-12-20

**Status**: Rascunho

**Entrada**: pesquisa de mercado pedida pelo usuário — apps de terminal multiagente
(Supacode, Conch, muxel, maiTerm, Unterm, Sidecar, entre outros), cruzada com o estado real da
spec 001. Foco: **100% Linux**, workspace minimalista, poder em Configurações e em overlays sob
demanda.

**Relação com a 001**: esta spec não substitui o contrato de `specs/001-arapua/spec.md`; ela
registra lacunas de mercado e um backlog. Onde houver conflito, a 001 prevalece até que uma tarefa
específica desta spec atualize o documento correspondente (na mesma mudança). Cortes da v1
(forges, inspetor de arquivos, SSH, licença, updater, analytics/crash) continuam cortados, salvo
tarefa explícita em contrário.

---

## 1. Objetivo

Responder: o que os concorrentes têm que o arapua não tem, o que vale implementar sem encher a
área de trabalho, e como deixar a UI mais bonita mantendo a identidade minimalista atual.

O arapua já está à frente em três pontos que quase nenhum concorrente combina:

1. terminal GPU nativo no Linux (GPUI + `ghostty-vt`);
2. sessões persistentes por superfície via `zmx`;
3. presença de agente lida do stream (OSC/hooks), com CLI e deeplinks.

A lacuna principal não é o terminal: é o **loop de acompanhar, revisar e entregar o trabalho dos
agentes**.

## 2. Mercado pesquisado

### 2.1 Famílias

| Família | Produtos | Observação para o arapua |
|---|---|---|
| GUI nativo de worktrees | Supacode (macOS, referência), Conductor (macOS), cmux (macOS), muxel (GPUI; Linux/macOS/Windows), Emdash, Superset | muxel é a referência mais próxima de stack e distribuição Linux |
| TUI/orquestrador de terminal | Conch (Linux), Sidecar, trix, corral, umux, Claude Squad | muita força em fila de atenção, broadcast e revisão; pouca UI nativa |
| Terminal + runtime de agentes | maiTerm (Linux), Unterm (Linux), Paseo, Happy Coder | capacidade alta, densidade visual alta — referência de recurso, não de layout |

Notas de plataforma e estado:

- **Supacode** é macOS-only e usa a mesma dupla `libghostty` + `zmx`; é a origem conceitual da 001.
- **cmux** e **Conductor** são macOS-only.
- **Crystal** foi descontinuado; **Vibe Kanban** ficou órfão.
- **Linux é o espaço mais aberto** — os concorrentes Linux mais fortes são muxel, Conch, maiTerm,
  Unterm e Sidecar.
- Não foi localizado app de terminal multiagente chamado "Caramba"; provavelmente o usuário se
  referia a Conch, Crystal ou Conductor. Manter a ressalva no início da execução da spec.

### 2.2 Fontes principais

- Supacode — https://github.com/supabitapp/supacode e https://docs.supacode.sh/
- muxel — https://muxel.sh/
- Conch — https://amitgb14.github.io/conch/
- maiTerm — https://maiterm.dev/
- Unterm — https://github.com/zhitongblog/unterm
- Sidecar — https://sidecar.haplab.com/
- Matriz de orquestração — https://tomrochette.com/agents/orchestration-feature-matrix/

## 3. Matriz de lacunas

Prioridades: **P0** = base que qualquer concorrente já tem; **P1** = fecha o loop de trabalho sem
virar painel; **P2** = valor sob demanda, só depois de P0/P1; **Fora** = não copiar agora.

| Lacuna no arapua | Padrão no mercado | Recomendação | Tarefas |
|---|---|---|---|
| Sem busca no terminal | todos | `Ctrl+F` com destaque e navegação no scrollback | T701 |
| Só notificação in-app | Supacode, Conch, muxel, maiTerm | notificação do sistema (freedesktop/D-Bus), som opcional, silenciar aba e não perturbe | T702 |
| Presença depende de hook/OSC | Conch usa hook → tela → processo; Unterm OSC + processo | fallback por processo em foreground e título da aba | T703 |
| OSC 8 ausente | terminais nativos | hyperlink clicável por célula | T704 |
| IME ausente | terminais nativos | composição de texto para CJK/layouts | T705 |
| Sem salto rápido entre worktrees | Supacode, muxel | `Ctrl+1…9` para worktrees visíveis | T706 |
| Abas cruas | muxel, Supacode, maiTerm | renomear inline, arrastar/reordenar, mover entre painéis, menu de contexto | T707 |
| Sem zoom de painel | Supacode, muxel | maximizar/restaurar split; hoje só existe zoom de fonte | T708 |
| Worktree nova não herda arquivos locais | Conch | copiar arquivos ignorados do checkout principal (`.env`, `.envrc`, configs locais), nunca não rastreados | T709 |
| Criar worktree não inicia tarefa | Conch, Supacode, Emdash | campo opcional de prompt + agente escolhido já na primeira aba | T710 |
| CLI incompleto | Conch, Unterm | paridade `worktree`, `repo`, `settings` no CLI e deeplinks | T711 |
| 3 paletas de terminal e família fixa | muxel (~22 temas), Sidecar (21) | 8–12 paletas curadas com preview e família de fonte configurável | T712 |
| Sem modo foco | desktop/terminal | esconder sidebar, tab strip e barra de status mantendo o terminal | T713 |
| Sidebar/abas com peso visual maior que o necessário | Supacode, cmux, muxel | polimento minimalista: seleção sutil, ações no hover, ponto/anel de agente, aba ativa discreta | T714 |
| Overlays e movimento sem padrão | — | padronizar spacing, foco, transições curtas, toasts e empty states | T715 |
| Sem pacote Linux | muxel, Unterm, maiTerm | `.deb`/RPM/AppImage/Flatpak e AUR | T716 |
| Sem fila única de quem espera você | Conch `!`, muxel `Ctrl+Shift+A`, Unterm Inbox, maiTerm Loom | overlay "Atenção" ordenado por tempo de espera + atalho | T721 |
| Só resumo git, sem diff/commit | Supacode, Conch, muxel, Sidecar, Unterm | overlay "Revisão" sob demanda: diff, stage, commit, descarte | T722, T723 |
| Sem checkpoint/rollback | Unterm, Conch | snapshot barato por worktree antes de agente/script | T724 |
| Sem broadcast | muxel, Conch, Sidecar | enviar prompt a todos os agentes do worktree/projeto | T725 |
| Sem presets de agente | muxel, Conch, maiTerm | menu/paleta "abrir agente" detectando binários instalados | T726 |
| Sem auto-arquivo/prune | Supacode | arquivar/apagar após dias sem atividade ou branch integrada, configurável | T727 |
| Sem tray | muxel | ícone opcional (StatusNotifierItem) com contagem de quem espera | T728 |
| Sem busca/handover de sessões | Conch, maiTerm | buscar conversas do projeto e retomar; handover entre agentes é spike | T731 |
| Sem uso de tokens/limites | Conch, Unterm | opcional em Configurações/barra de status | T732 |
| Sem gestor de skills/MCP | Conch, maiTerm, Unterm | estender Configurações → agentes com skills/MCP por agente | T733 |
| Uma conta de agente por máquina | maiTerm | contas por projeto, como já é feito com GitHub | T734 |
| Scripts sem agendamento | muxel, maiTerm | agendar script/prompt e gatilhos simples | T735 |
| SSH remoto fora de escopo | Supacode, Conch, muxel, maiTerm | só depois do loop local redondo; spike primeiro | T736 |
| Sem superfície para agentes controlarem o app | Unterm MCP | MCP fino sobre o CLI local, se houver demanda | T737 |

### 3.1 Não copiar agora

Kanban/task board, editor e árvore de arquivos embutidos, chat com LLM dentro do app, nuvem/celular,
relay/SSH de celular, mesh entre agentes, analytics/crash reporting, catálogo de editores externos,
mergulho em forges (PR/CI/merge). PR/CI pode voltar no máximo como status somente leitura via `gh`,
atrás de Configurações, sem criar inspetor de forge.

## 4. Direção visual (minimalismo)

Manter a identidade atual: fundo quase preto, âmbar como acento, barra de título própria, terminal
como centro e command palette como entrada universal. A regra é **revelar sob demanda**, não
redesenhar para parecer maiTerm/Unterm.

1. **Workspace em três zonas**: barra de título fina, sidebar, terminal. Tudo novo vira overlay
   (paleta, "Atenção", "Revisão") ou mora em Configurações; nada de segunda sidebar ou painel fixo.
2. **Modo foco**: esconde sidebar, tab strip e barra de status; outro atalho restaura.
3. **Sidebar calma**: seleção com acento fino à esquerda; ações só no hover/`⋯`; agente como ponto
   ou anel pequeno, não chip colorido em cada linha; quem espera você pode subir ao topo com
   separador discreto, sem seção nova cheia de botões.
4. **Abas compactas**: só a ativa com destaque; `×` no hover/selecionada; ponto de estado pequeno;
   arrastar/reordenar sem alça visível.
5. **Movimento discreto**: transições de 120–180 ms em overlays e hover; pulso lento só em
   "aguardando você"; respeitar "reduzir movimento" em Configurações.
6. **Estados vazios e foco**: ação principal + dica de atalho; foco de teclado consistente; toasts
   no canto inferior, sem empilhar.
7. **Configurações pode ser rica**: tema/fonte, notificações e não perturbe, presets de agente,
   comportamento de worktree (auto-arquivo, copiar arquivos locais, setup), automação, atalhos,
   integrações.
8. **Tipografia e cor**: uma família de UI + monoespaçado do terminal; escala consistente; âmbar só
   em ação primária/seleção; cores semânticas só para estado; tema claro com o mesmo cuidado do
   escuro.

Referências visuais: sidebar do Supacode (hoist/pin/arquivo), anéis de atenção do cmux, curadoria
de temas do Sidecar, tray/dashboard minimalista do muxel. maiTerm e Unterm são referência de
capacidade, não de densidade.

## 5. Decisões de escopo

- **Linux primeiro e único**: notificações via D-Bus do freedesktop, tray via StatusNotifierItem,
  empacotamento Linux; nada específico de macOS/Windows.
- **Padrão minimalista no workspace**: recurso novo só entra se couber em paleta, overlay sob
  demanda, atalho ou Configurações.
- **Sem quebrar a 001**: `core-state` continua puro, I/O em `Command`/`Root`, sem GPUI nas crates de
  baixo, `unsafe` proibido, cores/medidas só de `theme.rs`.
- **Cada tarefa fecha com `make check` verde** e, quando criar teste, o teste é registrado em
  `specs/001-arapua/tests.md`; UI validada com `ARAPUA_UI_DEMO_*` ou função pura testável.
- **Ordem**: Onda 1 (barato, alto impacto, sem UI nova), Onda 2 (loop de revisão/atenção), Onda 3
  (sob demanda). Detalhamento em [tasks.md](tasks.md).

## 6. Riscos

- **Vira suíte pesada**: qualquer tarefa da Onda 2/3 que peça painel permanente deve ser recusada
  ou repensada como overlay/paleta/Configurações.
- **IME no GPUI** pode exigir spike próprio; não prometer prazo antes de validar.
- **Notificação/tray** dependem do ambiente desktop (D-Bus/portal); sempre prever degradação
  silenciosa quando o serviço não existe.
- **Revisão/diff** é a maior tentação de reimplementar IDE; o escopo é revisar e fechar o trabalho
  do agente, delegando edição/arquivos ao `lazygit`/editor quando fizer sentido.
- **Auto-arquivo/prune** mexe em trabalho do usuário: exige confirmação ou política explícita
  (semelhante a `automated_action_policy`).
