# Plano de implementação: arapua — centro de comando (v1)

**Branch**: `001-arapua` | **Data**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Entrada**: `spec.md` (contrato de produto), `06-porte-e-stack.md` (stack, riscos, fases),
`01`–`05` (comportamento de referência).

## Resumo

Construir o arapua de dentro para fora, em fatias que rodam: primeiro o estado unidirecional e o
layout real de abas/splits (já com a UI do app de referência), depois repositórios/worktrees,
só então a superfície de terminal (`libghostty-vt`) e as sessões (`zmx`), e por fim as integrações
externas (CLI, deeplinks, agentes, notificações).

Cada fatia fecha com `make check` verde, app abrindo e um commit Conventional Commits.

## Contexto técnico

| Item | Decisão |
|---|---|
| Linguagem | Rust estável (edição 2024, `rust-version = 1.90`) |
| UI | `gpui` 0.2 (crates.io); componentes próprios em `ui/` sobre o kit (`ui/kit/`), sem `gpui-component` |
| Estado | store unidirecional próprio: `State` + `Event` + `update()` puro + `Command` |
| Terminal | crate `ghostty-vt` 0.9 (bindings Rust sobre o `libghostty-vt`, compilado no `build.rs` com **Zig 0.17.x**) para o emulador + PTY própria (`portable-pty`); grid desenhado no GPUI |
| Sessões | `zmx` (processo externo, empacotado por `make zmx`) |
| Persistência | JSON em `$XDG_CONFIG_HOME/arapua` e `$XDG_STATE_HOME/arapua`, parser à mão (sem serde no `config.json`) |
| Processos externos | `std::process::Command` (`git`, `zmx`, `gh`) |
| Testes | `cargo test` por crate; nenhuma regra de negócio testada através da UI |
| Alvo | Linux (Wayland e X11), Rust estável |
| Performance | 60 fps no uso (perfil `dev` com dependências otimizadas, reflow só depois do tamanho assentar); medido por `make quadro` e `make bench` |

## Verificação de constituição

Não existe `.specify/memory/constitution.md`; os portões vêm da própria spec e do
`01` §6:

1. **Nenhum I/O na UI.** I/O só em `clients`, chamado por `Command`. ✅ no plano: `core-state` não
   tem dependências de I/O.
2. **Componente de UI não guarda regra.** `ui/*` desenha e devolve eventos. ✅
3. **Toda camada testável sem janela.** ✅ `core-state` e os clients são crates sem GPUI.
4. **`theme.rs` é a única fonte de cor/medida.** ✅
5. **`unsafe` proibido no workspace** — `unsafe_code = "forbid"` no `Cargo.toml` da raiz, sem
   exceção: o FFI mora na crate externa `ghostty-vt`.

## Estrutura do projeto

```text
crates/
├── arapua/              # binário: boot, Root, ui/* (componentes sem estado)
├── core-state/          # State, Event, Command, update() puro + testes (sem I/O, sem GPUI)
├── terminal/            # PTY (portable-pty) + emulador (ghostty-vt) + input
├── sessions/            # zmx: lançar, atacar, ler sessão dormente, scanner de OSC
├── git-repo/            # repositórios e worktrees via git
├── persistence/         # config.json, state.json, routes.json, scripts.json, agents.json
└── control/             # CLI, socket, deeplinks, política
```

Regra de dependência: `arapua` conhece todas; `persistence` conhece `core-state`; `control` não
conhece `core-state` nem GPUI; **nenhuma crate de baixo conhece GPUI**.

## Contratos

### `core-state` (o que o resto consome)

```rust
pub struct State {
    pub layout: Layout,                        // painéis, abas e splits da worktree ativa
    pub layouts: HashMap<WorktreeId, Layout>,  // um layout por worktree (as não ativas)
    pub focused: Option<PaneId>,
    pub repositories: Vec<Repository>,         // worktrees, presença por aba e colapso
    pub selected_worktree: Option<WorktreeId>,
    pub last_error: Option<String>,
    pub notificacoes: Notificacoes,            // memória do processo
    pub scripts: Vec<Efetivo>,                 // scripts do repositório da worktree ativa
    // next_id: u64 — ids opacos nascem aqui
}
pub enum Event { NewTab(PaneId), CloseTab(TabId), SplitPane(PaneId, Axis), FocusPane(PaneId),
                 ToggleCollapsed(RepoId), RestoreCollapsed { open: Vec<PathBuf> }, /* … */ }
pub enum Command { LoadWorktrees { .. }, CreateWorktree { .. }, RemoveWorktree { .. },
                   LoadScripts { .. }, /* … */ }
pub fn update(state: &mut State, event: Event) -> Vec<Command>;
```

- IDs opacos por newtype (`PaneId`, `TabId`, `WorktreeId`…), gerados no `update`, nunca na UI.
- `update` é puro: mesma entrada → mesmo estado; efeitos saem como `Command`.
- O layout é árvore binária de splits; folha = painel com lista de abas e aba selecionada.

### UI

Um arquivo por componente em `crates/arapua/src/ui/` (`title_bar`, `sidebar`, `tab_strip`,
`tab`, `terminal_view`, `dialog`, `menu`, `about`, `settings`, `palette`, `inspector`,
`status_bar`, `tooltip`, `agent_badge`, `notifications`, `run_button`, `script_dialog`,
`script_manager`) e os primitivos reutilizáveis em `ui/kit/` (botão, campo, modal, lista, chip,
seção, segmentado, stepper, galeria). Cada componente é uma função que devolve elemento (ou uma
struct com `render`), recebendo dados prontos e callbacks; nunca lê o `State` diretamente.

### Emulador e PTY (`crates/terminal`)

`Terminal::spawn(cols, rows, cwd)` / `spawn_comando`, `pump`, `grid() -> Grid` (células, cursor,
quebra de linha, imagens, seleção), `resize`, `key`/`paste`, `scroll` e `mouse`. Quase nenhum tipo
do `ghostty-vt` sai da crate: as exceções são o evento de mouse
(`ghostty_vt::mouse::Action`/`Button`) e os mods de teclado, que atravessam a fronteira em
`Terminal::mouse`/`KeyChord`.

## Fases de entrega

| # | Entrega | História da spec | Critério de saída |
|---|---|---|---|
| 1 | `core-state` + layout de abas/splits na UI | H2 (P1) | criar/fechar/selecionar aba, dividir, focar por direção; testes do `update` |
| 2 | Sidebar com repositórios e worktrees (dados de mentira → git) | H3 (P2) | adicionar repo, criar worktree, pin/arquivar na UI |
| 3 | Superfície de terminal (`ghostty-vt` + desenho no GPUI) | H1 (P1) | `vim`/`htop`/agente rodando numa aba |
| 4 | Sessões `zmx` + restauração de layout | H4 (P2) | fechar/reabrir app mantém tudo |
| 5 | CLI + deeplinks | H5 (P3) | `arapua tab new` cria aba no worktree certo |
| 6 | Presença de agente + notificações | H6 (P3) | badge alterna com agente real |
| 7 | Palette, inspetores, scripts, Ajustes | H7 (P4) | paridade dos atalhos principais |

As fases 1 a 7 estão entregues (checklist e o que sobrou de cada uma em
[tasks.md](tasks.md)); os planos detalhados das fases 4 a 7 ficaram em `fase-*-plano.md`.

## Riscos (o que se confirmou)

- **Layout recursivo em GPUI**: resolvido com `flex` e razões por nó; `gpui-component` não entrou
  em nenhuma dependência.
- **`ghostty-vt`**: a crate compila o `libghostty-vt` no `build.rs` — exige **Zig 0.17.x** no
  `PATH` (`make deps`), e é o que impede `cargo build` num ambiente sem Zig.
- **Estado no `Root`**: o `State` do domínio continua no `Root` (que despacha `Event` e executa
  `Command`); o que é de tela (overlay, terminal vivo, seleção, larguras) mora no `Root` e **não**
  no `core-state`.
- **60 fps**: o perfil `dev` otimiza as dependências e o reflow do terminal espera o tamanho
  assentar (`docs/desempenho.md`); sem isso um quadro vazio custava ~25 ms.
