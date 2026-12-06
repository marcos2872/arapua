# AGENTS.md

Guia para agentes que trabalham neste repositório. Tudo aqui foi conferido no `Makefile`,
`Cargo.toml` e nos arquivos citados. O CI (`.github/workflows/ci.yml`) roda exatamente o
`make check` em push para `main` e em PRs.

## Comandos

Nenhum comando é inventado: os alvos abaixo existem no `Makefile` da raiz (rode `make help` para
a lista viva).

| Comando | O que faz |
|---|---|
| `make dev` | compila e roda o app (`cargo run -p arapua`) |
| `make watch` | modo dev com hot reload via `cargo-watch` (`-w crates -w Cargo.toml`); reinicia o processo, não é hot-swap de código |
| `make build` / `make release` | compila o binário em debug / otimizado |
| `make fmt` | `cargo fmt --all` |
| `make fmt-check` | `cargo fmt --all -- --check` |
| `make lint` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `make test` | `cargo test --workspace` |
| `make check` | `fmt-check` + `lint` + `test` — é o portão antes de commitar |
| `make deps` | confere via `pkg-config` fontconfig, freetype, wayland, xkbcommon, x11 e exige **Zig 0.17.x** no `PATH` |
| `make coverage` | `cargo llvm-cov --workspace --summary-only` (precisa de `cargo-llvm-cov` + `llvm-tools-preview`) |
| `make clean` | `cargo clean` |

Testes individualizados:

```sh
cargo test -p core-state            # regras de estado (33 testes)
cargo test -p git-repo              # leitura de worktrees com git real (8)
cargo test -p terminal              # PTY + grade + teclado (40)
cargo test -p arapua                # métrica da grade, tema, configuração e Sobre (23)
```

Variáveis de desenvolvimento usadas pelo binário:

```sh
ARAPUA_REPO=/caminho/repo make dev        # abre repositórios no boot (separados por ':')
ARAPUA_UI_DEMO=1 make dev                 # worktree/branch de mentira na barra de título
ARAPUA_UI_DEMO_DIALOG=1 ARAPUA_REPO=...   # abre o diálogo de apagar para inspeção
ARAPUA_UI_DEMO_OVERLAY=menu|about|settings|terminal   # abre a camada de UI para screenshot
```

Pré-requisitos de sistema, pacotes do Fedora e problemas conhecidos (incluindo o patch do
`xattr` e a exigência do Zig 0.17) estão em `docs/dev.md`.

## Arquitetura

Cargo workspace com quatro crates (`Cargo.toml` → `members`):

```text
crates/
├── arapua/       binário: boot, Root (composição e laço Event→Command→Event), ui/*
├── core-state/   State, Event, Command, update() puro — sem I/O, sem GPUI
├── git-repo/     repositórios e worktrees via binário git (leitura e mutação)
└── terminal/     PTY (portable-pty) + emulador libghostty-vt (crate ghostty-vt) + input
vendor/xattr/     patch local de dependência transitiva do GPUI ([patch.crates-io])
```

Regra de dependência: `arapua` conhece as outras três; **nenhuma crate de baixo conhece GPUI**.

Fluxo de dados (contrato de `specs/001-arapua/plan.md`):

```text
Event ──► update(&mut State, Event) -> Vec<Command> ──► Root executa o I/O ──► Event(s)
```

- Toda mutação é um `Event` nomeado com payload; `update` é puro.
- I/O vive em `Command` (`LoadWorktrees`, `CreateWorktree`, `RemoveWorktree`) e é executado em
  `Root::run` — quando os clients existirem, cada `Command` vira uma chamada injetável.
- Componentes em `crates/arapua/src/ui/*` desenham e recebem callbacks; não guardam regra.

Modelo de domínio (detalhado em `specs/001-arapua/01-conceitos-e-arquitetura.md`):

```text
Repositório → Worktree → Layout (árvore binária de splits) → Pane → Tab → superfície de terminal
```

Cada worktree tem **o seu layout** (`State::layouts`) e, portanto, as suas abas e sessões de
terminal; trocar a worktree selecionada troca o layout ativo.

Documentação de produto/comportamento vive em `specs/001-arapua/` (`spec.md`, `plan.md`,
`tasks.md`, `tests.md` e os documentos de referência `00`–`06`). O mapa de cobertura de testes
fica em `specs/001-arapua/tests.md`.

## Convenções

- **Formatação e lint**: `rustfmt` padrão; lints do workspace em `Cargo.toml`
  (`unsafe_code = "forbid"`, `clippy::all` como warning, que `make lint` promove a erro).
  Nunca commitar com `make check` vermelho.
- **`unsafe` é proibido no workspace**. Qualquer FFI futuro deve ficar isolado numa crate própria
  com justificativa no `lib.rs` (exceção prevista em `specs/001-arapua/plan.md`).
- **Cores e medidas**: sempre de `crates/arapua/src/theme.rs`. Nada de hex ou `px` solto nos
  componentes.
- **Componentes de UI**: função que devolve elemento (ou struct com `render`), recebendo dados
  prontos e callbacks; nada de I/O nem de leitura direta do `State`.
- **Id de elemento**: sempre único. Botões repetidos por painel/linha usam o id do dono
  (`format!("pane-new-tab-{}", pane_id.get())`) — id fixo em elementos repetidos faz o clique cair
  no primeiro (`ElementId` compartilhado).
- **Texto longo em coluna**: `flex_1` + `min_w(px(0.))` + `truncate` + `whitespace_nowrap` no texto
  e `flex_none` no grupo de ações, senão os botões saem da área visível.
- **Ícone SVG** só pinta se o próprio elemento tiver cor de texto resolvida: `ui::icon(name, size,
  color)` aplica a cor no `svg()`, não no pai.
- **Idioma**: nomes de código em inglês, domínio e comentários em português; mensagens de UI em
  pt-BR.
- **Commits**: Conventional Commits em português (`tipo(escopo): resumo no presente`), corpo
  explicando o porquê; um commit por assunto. Guia de contribuição em `CONTRIBUTING.md`.
- **Testes**: regra de negócio mora em `core-state`/`git-repo`/`terminal` e tem teste lá; UI é
  validada no app. Testes de git e de PTY usam `tempfile` e shell reais.
- **Antes de mudar comportamento**, confira o documento correspondente em `specs/001-arapua/`:
  ele é o contrato de produto, não só referência.

## Memória do projeto

- Memória de longo prazo via ai-memory (MCP `ai-memory`): consulte com `memory_query` antes de responder sobre histórico/decisões; grave com `memory_write_page` só quando o usuário pedir explicitamente.
- Preferências que valem em todos os projetos → `memory_write_page` com `scope: "profile"`; fatos globais → `scope: "global"`.
- Handoffs: `memory_handoff_begin` ao encerrar; `memory_handoff_list`/`memory_handoff_accept` ao retomar.
