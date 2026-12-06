# Plano de implementação: arapua — centro de comando (v1)

**Branch**: `001-arapua` | **Data**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Entrada**: `spec.md` (contrato de produto), `06-porte-e-stack.md` (stack, riscos, fases),
`01`–`05` (comportamento de referência).

## Resumo

Construir o arapua de dentro para fora, em fatias que rodam: primeiro o estado unidirecional e o
layout real de abas/splits (já com a UI do app de referência), depois repositórios/worktrees,
só então a superfície de terminal (`libghostty-vt` do sistema) e as sessões (`zmx`), e por fim as
integrações externas (CLI, deeplinks, agentes, forges).

Cada fatia fecha com `make check` verde, app abrindo e um commit Conventional Commits.

## Contexto técnico

| Item | Decisão |
|---|---|
| Linguagem | Rust estável (edição 2024, `rust-version = 1.90`) |
| UI | `gpui` 0.2 (crates.io) + `gpui-component` quando precisar de widget pronto |
| Estado | store unidirecional próprio: `State` + `Event` + `update()` puro + `Command` |
| Terminal | `libghostty-vt.so.0` do sistema (Ghostty 1.4.0 do copr); bindings FFI gerados dos headers do upstream; grid desenhado no GPUI |
| Sessões | `zmx` (processo externo) — fase posterior |
| Persistência | JSON em `$XDG_CONFIG_HOME/arapua` e `$XDG_STATE_HOME/arapua` |
| Processos externos | `tokio::process` (`git`, `gh`, `glab`, `zmx`) |
| Testes | `cargo test` por crate; nenhuma regra de negócio testada através da UI |
| Alvo | Linux (Wayland e X11), Rust estável |
| Performance | 60 fps com 200 linhas de sidebar e badges piscando |

## Verificação de constituição

Não existe `.specify/memory/constitution.md`; os portões vêm da própria spec e do
`01` §6:

1. **Nenhum I/O na UI.** I/O só em `clients`, chamado por `Command`. ✅ no plano: `core-state` não
   tem dependências de I/O.
2. **Componente de UI não guarda regra.** `ui/*` desenha e devolve eventos. ✅
3. **Toda camada testável sem janela.** ✅ `core-state` e os clients são crates sem GPUI.
4. **`theme.rs` é a única fonte de cor/medida.** ✅
5. **`unsafe` proibido no workspace** — exceto na crate de FFI (`crates/ghostty`), que é a única
   com `unsafe_code = "allow"`, com o motivo documentado no `lib.rs`. ⚠️ exceção registrada.

## Estrutura do projeto

```text
crates/
├── core-state/          # State, Event, Command, update() puro + testes (sem I/O, sem GPUI)
├── arapua/              # binário: boot, Root, ui/* (componentes sem estado)
└── (próximas)
    ghostty/             # FFI do libghostty-vt atrás de interface própria (única com unsafe)
    sessions/            # zmx: lançar, atacar, ler sessão dormente
    git-repo/            # repositórios e worktrees via git
    persistence/         # config.json, state.json, layouts
    control/             # CLI, socket, deeplinks
```

Regra de dependência: `arapua → core-state` apenas; nenhuma crate de baixo conhece GPUI.

## Contratos

### `core-state` (o que o resto consome)

```rust
pub struct State { pub layout: Layout, /* worktrees, prs, presença… */ }
pub enum Event { NewTab(PaneId), CloseTab(TabId), SelectTab(TabId), SplitPane(PaneId, Axis),
                 FocusPane(PaneId), FocusNextTab, /* … */ }
pub enum Command { /* I/O a executar; vazio enquanto não há integração */ }
pub fn update(state: &mut State, event: Event) -> Vec<Command>;
```

- IDs opacos por newtype (`PaneId`, `TabId`, `WorktreeId`…), gerados no `update`, nunca na UI.
- `update` é puro: mesma entrada → mesmo estado; efeitos saem como `Command`.
- O layout é árvore binária de splits; folha = painel com lista de abas e aba selecionada.

### UI

```rust
pub fn title_bar(props: TitleBarProps, on_menu: impl Fn(&ClickEvent, &mut Window, &mut App))
pub fn sidebar(props: SidebarProps) -> impl IntoElement
pub fn tab_strip(props: TabStripProps) -> impl IntoElement
pub fn pane_header(...) / split_tree(...)
```

Componentes recebem dados prontos e callbacks; nunca leem o `State` diretamente.

### FFI (`crates/ghostty`, fase posterior)

`Terminal::spawn(cols, rows, cwd)`, `feed`/`pump`, `grid() -> Grid` (células, cursor, quebra de
linha), `resize`, `key`/`paste` e `mouse`. Quase nenhum tipo do Ghostty sai da crate: a exceção é
o evento de mouse (`mouse::Action`/`mouse::Button`), que atravessa a fronteira em `Terminal::mouse`.

## Fases de entrega

| # | Entrega | História da spec | Critério de saída |
|---|---|---|---|
| 1 | `core-state` + layout de abas/splits na UI | H2 (P1) | criar/fechar/selecionar aba, dividir, focar por direção; testes do `update` |
| 2 | Sidebar com repositórios e worktrees (dados de mentira → git) | H3 (P2) | adicionar repo, criar worktree, pin/arquivar na UI |
| 3 | Superfície de terminal (`libghostty-vt`) | H1 (P1) | `vim`/`htop`/agente rodando numa aba |
| 4 | Sessões `zmx` + restauração de layout | H4 (P2) | fechar/reabrir app mantém tudo |
| 5 | CLI + deeplinks | H5 (P3) | `arapua tab new` cria aba no worktree certo |
| 6 | Presença de agente + notificações | H6 (P3) | badge alterna com agente real |
| 7 | Palette, inspetores, scripts, Ajustes | H7 (P4) | paridade dos atalhos principais |
| 8 | Forges (`gh`) | H8 (P5) | PR com checks no inspetor |

Fase 1 é o que começa agora; as demais entram em `tasks.md` uma tarefa por vez.

## Riscos desta fase

- **Layout recursivo em GPUI**: a árvore de splits exige compor elementos de tamanhos diferentes;
  se `flex` com razões não der conta, cai para `gpui-component` (`Resizable`) — ainda dentro do
  plano.
- **`libghostty-vt` sem headers**: os bindings saem dos headers do ghostty 1.4.0 (upstream) ou de
  `bindgen` sobre uma cópia vendorizada; se a ABI divergir da `.so` do copr, a alternativa é
  vendorizar o Ghostty e compilar o `libghostty` completo (exige `zig`).
- **Estado no `Root` antes do store**: enquanto a fase 1 não fecha, o `Root` guarda `State` e
  despacha eventos; ao entrar `persistence`, o `State` passa a vir do disco.
