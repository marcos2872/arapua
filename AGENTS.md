# AGENTS.md

Guia para agentes que trabalham neste repositório. Tudo aqui foi conferido no `Makefile`,
`Cargo.toml`, no código de `crates/` e em `specs/001-arapua/`. O CI (`.github/workflows/ci.yml`)
roda o `make check` (`fmt-check` + `clippy -D warnings` + testes) e o `make coverage-check` (80% de
linhas nas crates de domínio) em push para `main` e em PRs.

**Estado**: `0.1.0`, em desenvolvimento inicial. Já existe a janela inteira — sidebar de
repositórios/worktrees, splits e abas, terminal real (PTY + Ghostty), menu, Sobre, Configurações e
tema claro/escuro. O que falta está em `specs/001-arapua/tasks.md`; o que foi entregue no terminal
está em `specs/001-arapua/terminal-fidelidade.md`.

## Comandos

Nenhum comando é inventado: os alvos abaixo existem no `Makefile` da raiz (rode `make help` para
a lista viva).

| Comando | O que faz |
|---|---|
| `make dev` | compila e roda o app (`cargo run -p arapua`) |
| `make watch` | modo dev com hot reload via `cargo-watch` (`-w crates -w Cargo.toml`); reinicia o processo, não é hot-swap de código |
| `make build` / `make release` | compila o binário em debug / otimizado; o `release` também instala o `~/.local/share/applications/arapua.desktop`, o ícone em `hicolor` (é o que dá ícone à janela no Wayland — o compositor resolve pelo `app_id`, o GPUI não expõe ícone) e a integração de prompt |
| `make shell` | escreve o bloco `# >>> arapua: diretório do shell (OSC 7) >>>` no rc do shell (`~/.zshrc`, `~/.bashrc` ou `~/.profile`), idempotente: é o `precmd` que emite `OSC 7` — sem ele a aba não sabe o diretório e reabre na raiz da worktree |
| `make fmt` | `cargo fmt --all` |
| `make fmt-check` | `cargo fmt --all -- --check` |
| `make lint` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `make test` | `cargo test --workspace` |
| `make check` | `fmt-check` + `lint` + `test` — é o portão antes de commitar |
| `make bench` | mede o caminho quente das crates de domínio em `release` (testes `#[ignore]`: emulador, scanner OSC, `state.json`, `update`); não precisa de display e roda no CI |
| `make quadro` | mede o quadro real do app com uma TUI sintética (`tools/desempenho/`), p50/p90/p99 por etapa; precisa de display (`QUADRO_ARGS="--cenario 1..4"`) |
| `make deps` | confere via `pkg-config` fontconfig, freetype, wayland, xkbcommon, x11, exige **Zig 0.17.x** no `PATH` e instala o `zmx` e a fonte (`fonte`) |
| `make fonte` | instala a `JetBrainsMono Nerd Font` 3.5.1 (`.tar.xz` do nerd-fonts com sha256 conferido) em `~/.local/share/fonts` + `fc-cache`; sem ela toda TUI moderna sai sem ícone |
| `make zmx` | empacota o `zmx` 1.0.2 (release com sha256 conferido) em `~/.local/share/arapua/bin/zmx`; é o daemon das sessões persistentes |
| `make coverage` | `cargo llvm-cov --workspace --summary-only` (precisa de `cargo-llvm-cov` + `llvm-tools-preview`) |
| `make coverage-check` | mesmo comando, mas falha abaixo de 80% de linhas e ignora `crates/arapua/src` (UI não roda sem display) — é o portão do job `coverage` no CI |
| `make clean` | `cargo clean` |

Testes individualizados (`make test` roda os 510):

```sh
cargo test -p control               # socket, protocolo, deeplinks, CLI, política, trava (57)
cargo test -p core-state            # estado, layout, eventos, presença, notificações, nomes (143)
cargo test -p git-repo              # worktrees com git real (16)
cargo test -p persistence           # XDG, leitura tolerante, state.json, routes.json, hooks (64)
cargo test -p sessions              # zmx, frames do socket, OSC (38)
cargo test -p terminal              # PTY, grade, paleta, teclado, seleção, scanner (74)
cargo test -p arapua                # métrica da grade, tema, config, atalhos, instalador (118)
```

Cada teste por nome está mapeado em `specs/001-arapua/tests.md`.

Variáveis de desenvolvimento usadas pelo binário:

```sh
ARAPUA_REPO=/caminho/repo make dev        # abre repositórios no boot (separados por ':')
ARAPUA_UI_DEMO=1 make dev                 # worktree/branch de mentira na barra de título
ARAPUA_UI_DEMO_DIALOG=1 ARAPUA_REPO=...   # abre o diálogo de apagar para inspeção
ARAPUA_UI_DEMO_RESIZE=1 make dev          # divide o painel e arrasta o divisor sozinho
ARAPUA_PROFILE=1 make dev                 # tempo de cada quadro no stderr
ARAPUA_UI_DEMO_OVERLAY=menu|about|settings|terminal|dev|shortcuts|linha|repo|card-terminal|paleta|inspetor|notificacoes
ARAPUA_UI_DEMO_AGENTES=1 make dev         # três agentes de mentira + não lidas (badge, ponto, popover)
ARAPUA_UI_DEMO_SCRIPTS=1 make dev         # cria .arapua/scripts.json de exemplo no repo aberto
ARAPUA_UI_DEMO_SCRIPT_ABERTA=1 make dev   # roda o script `run` sem teclado (aba + ARAPUA_SCRIPT_*)
ARAPUA_REDUCE_MOTION=1 make dev             # spinner parado (respeita reduzir movimento)
```

Pré-requisitos de sistema, pacotes do Fedora e problemas conhecidos (incluindo o patch do
`xattr` e a exigência do Zig 0.17) estão em `docs/dev.md`.

**60 fps é requisito, não meta.** `dev` compila as dependências com `opt-level = 3`
(`[profile.dev.package."*"]` no `Cargo.toml`): sem isso o GPUI em modo depuração gasta ~25 ms por
quadro mesmo com a tela vazia. E o reflow do terminal só acontece depois que o tamanho assenta
(`RESIZE_SETTLE`) — um reflow por coluna do arrasto derruba para ~21 fps. A aba `dev` das
configurações mostra o fps (de uso; `ocioso` quando parado) e registra `quadro lento` com a quebra
por etapa. Para medir: `make quadro` (quadro real, com TUI sintética) e `make bench` (crates de
domínio) — números de referência e armadilhas em `docs/desempenho.md`; receita completa em
`docs/dev.md` (2.1).

## Arquitetura

Cargo workspace com sete crates (`Cargo.toml` → `members`):

```text
crates/
├── arapua/       binário: boot, Root (composição, laço Event→Command→Event, telas), ui/*
├── control/      socket de controle, protocolo do CLI, deeplinks arpua://, política
├── core-state/   State, Event, Command, update() puro — sem I/O, sem GPUI
├── git-repo/     repositórios e worktrees via binário git (leitura e mutação)
├── persistence/  caminhos XDG, leitura tolerante, escrita atômica, state.json, routes.json
├── sessions/     zmx (argv, timeout, kill/ls) + leitor passivo do socket + varredura de OSC
└── terminal/     PTY (portable-pty) + emulador libghostty-vt (crate ghostty-vt) + input
vendor/xattr/     patch local de dependência transitiva do GPUI ([patch.crates-io])
```

Regra de dependência: `arapua` conhece todas; `persistence` conhece `core-state` (o layout gravado é
o tipo do domínio); `control` não conhece `core-state` nem GPUI (fala `Pedido`/`Resposta` e é o
`Root` que traduz em `Event`); **nenhuma crate de baixo conhece GPUI**.

Mapa de `crates/arapua/src` (um arquivo por assunto, nada de `mod.rs` gordo):

| Arquivo | Papel |
|---|---|
| `main.rs` | despacho por `argv`: subcomando/URL é o CLI (`control::cli`), sem argumento é a janela; boot do `Application` |
| `app.rs` | `Root`: dono do `State`, das telas, dos terminais e dos arrastos (≈1,8 mil linhas; o resto do módulo está em `app/`) |
| `app/controle.rs` | filho de `app`: atende o socket, traduz `control::Acao` → `core_state::Event` e monta o env `ARAPUA_*` das sessões |
| `app/*.rs` | filhos de `app`: `eventos` (teclado, atalhos, scripts), `sessao` (PTY, presença, hibernação), `telas` (menu, Sobre, Configurações, diálogos, sidebar, layout), `render` (quadro), `paleta`, `acoes`, `integracoes` (scripts, git, GitHub, trabalhos), `superficie` (desenho do terminal, mouse e seleção), `gravador` (escrita de arquivos fora da thread de UI), `views` (views filhas em cache: sidebar, workspace, inspetor) e `texto` (edição de campo) |
| `agente.rs` | instalador dos agentes (`arapua agents`): script `sh`, plugin do OpenCode, extensão do Pi e o merge nos JSON de hook |
| `actions.rs` | ações de teclado (`actions!` do GPUI), sem payload |
| `keymap.rs` | registro dos atalhos: nome, rótulo, chord padrão, `apply`/`resolve` |
| `settings.rs` | preferências: leitura/escrita do JSON (sem serde) e limites de cada valor |
| `about.rs` | dados do Sobre, vindos do `Cargo.toml` (`CARGO_PKG_*`) |
| `theme.rs` | `Palette` escura/clara, medidas e pilha de fontes — única fonte de cor e medida |
| `assets.rs` | `AssetSource` que serve os SVGs embutidos (`assets/icons/*.svg`) |
| `ui/` | um componente por arquivo: `title_bar`, `sidebar`, `tab_strip`, `tab`, `terminal_view`, `dialog`, `menu`, `about`, `settings`, `palette`, `inspector`, `status_bar`, `tooltip`, `agent_badge`, `notifications`; `ui/kit/` tem os primitivos reutilizáveis (botão, campo, modal, lista, chip, seção, segmentado, stepper, galeria) |

Fluxo de dados (contrato de `specs/001-arapua/plan.md`):

```text
Event ──► update(&mut State, Event) -> Vec<Command> ──► Root::run executa o I/O ──► Event(s)
```

- Toda mutação de domínio é um `Event` nomeado com payload; `update` é puro.
- I/O vive em `Command` (`LoadWorktrees`, `CreateWorktree`, `RemoveWorktree`) e é executado em
  `Root::run`, que chama `git_repo::{worktrees, create_worktree, remove_worktree}` e devolve o
  `Event` de resultado (erro de integração vira `State::last_error`). Abrir repositório e montar o
  diálogo de worktree nova usam `git_repo::{classify, default_branch}`.
- Componentes em `crates/arapua/src/ui/*` desenham e recebem callbacks/dados prontos; não guardam
  regra nem leem o `State`. Interação volta como enum de ação do componente (ex.:
  `SettingsAction`, `MenuAction`).
- `core-state` **não** sabe de: preferências, overlay aberto, terminal vivo, seleção de texto,
  largura da sidebar, arrasto de divisor. Isso é estado de tela e mora no `Root`.

Modelo de domínio (detalhado em `specs/001-arapua/01-conceitos-e-arquitetura.md`):

```text
Repositório → Worktree → Layout (árvore binária de splits) → Pane → Tab → superfície de terminal
```

Cada worktree tem **o seu layout** (`State::layouts`) e, portanto, as suas abas e sessões de
terminal; trocar a worktree selecionada troca o layout ativo.

## Telas, terminal e configuração

- **Camadas modais** (`Root::overlay`): confirmação (`Dialog`), menu principal, Sobre e
  Configurações. Configurações ocupa o lugar do workspace; as outras flutuam por cima, com camada
  transparente de tela cheia atrás (clique fora fecha). Tecla com overlay aberto vai para
  `Root::overlay_key`, nunca para a PTY.
- **Terminais**: um `terminal::Terminal` por `TabId`, criado sob demanda em `Root::terminal_for`.
  A leitura da PTY usa fila **limitada** (64 × 8 KiB): cheia, a thread para de ler e o programa
  espera — backpressure de terminal, não memória crescendo com `yes`.
  O laço de leitura da PTY roda a cada `POLL_INTERVAL_MS` (8 ms — é a latência da digitação) e a
  pisca do cursor a cada `BLINK_INTERVAL_MS` (530 ms, ritmo do Ghostty).
- **Terminal é adaptador, não emulador**: quem interpreta escape sequence é o `ghostty-vt`; aqui só
  se converte o snapshot (`terminal::Grid`) em desenho, e se devolve à PTY o que o app pediu — o
  `pump` reescreve as respostas de query (DA, OSC 4/10/11, kitty, CPR), o OSC 52 e o bracketed paste
  saem pelo próprio `Terminal`. O mouse da grade vai ao app da aba quando ele pede (`?1000h`…), em
  pixels da célula, **e Shift fura**: shift+arrastar/roda é seleção e histórico locais, como no
  Ghostty; com mouse ligado o ponteiro ali é a seta, sem mouse é I-beam. O **botão direito** abre o
  card de contexto (copiar/colar) no ponteiro, por `Overlay::MenuDoTerminal` — com TUI pedindo
  mouse o card ganha, e shift+botão direito continua indo para o app da aba. As decisões e o que
  ainda falta estão em `specs/001-arapua/terminal-fidelidade.md`.
- **Moldura e bloco não passam pela fonte**: `─│┌┼╔═║▀▄█▌░▒▓` (`U+2500`–`U+259F`) saem da
  `ShapedLine` e viram retângulo na célula inteira em `ui/box_draw.rs`. O glifo da fonte não cobre a
  célula (a linha é 1,4× a fonte), então desenhar de fonte deixava a vertical com fresta entre uma
  linha e a seguinte — moldura de TUI tracejada. Diagonal `╱╲╳` fica na fonte. Fonte e fallback
  estão em `theme.rs` (`JetBrainsMono Nerd Font`, instalada pelo `make fonte`).
- **Campos de texto do app** (paleta, modal de comando, gerenciador, caminho e gerenciador em
  Ajustes, nome da worktree): são `String` + teclado, então **colar é nosso** —
  `Root::colagem` lê a área de transferência no `Ctrl+V` e `normalizar_colagem` deixa tudo em uma
  linha (quebra de linha e tab viram espaço; senão o comando colado sai truncado). Campo novo de
  texto tem de passar por aí. O cursor do campo pisca junto do terminal (`blink_on`, 530 ms):
  `refresh_blink` também redesenha com `Root::campo_de_texto_aberto`. Não é `String::push_str`:
  `app::texto` (puro) move o cursor por **caractere** e insere/apaga na posição — os handlers usam
  `texto::{recuar, avancar, inserir, apagar}` com `Root::caret`, um cursor só (o foco é de um campo
  por vez; trocar de campo joga para o fim). O componente desenha `[antes][cursor][depois]`.
- **Command palette** (`overlay` + `ui/palette.rs`): `Ctrl+Alt+P` abre, `Ctrl+Alt+K` abre filtrada
  por worktree. O catálogo é montado no `Root::itens_da_paleta` (só o que existe, item sem contexto
  **desabilitado com o motivo** no subtítulo); a busca, a ordem e a recência são puras em
  `core-state::paleta` (fuzzy sem acento, atalho também casa, recência em `palette.json` com
  debounce de 2 s). Tecla com a palette aberta vai para `Root::paleta_key`, nunca para a PTY.
- **Abrir repositório** não é item da paleta (ficava ambíguo com "abrir pasta no gerenciador"): é o
  `+` do cabeçalho `worktrees`, que abre o seletor do portal **na pasta do projeto em foco**
  (`ashpd` com `current_folder`; o `prompt_for_paths` do GPUI não expõe isso). Colar/caminho do
  seletor não é nosso.
- **Inspetor** (`ui/inspector.rs`): coluna à direita com divisor arrastável (240–720 px, padrão 320;
  `inspector_width` no `config.json`, mesmo debounce de 5 s + flush no `Drop` da sidebar), um painel
  por vez (`notificações` | `git`), chave `inspector` guardando qual estava aberto. O resumo do git (`git-repo::resumo`, uma chamada de
  `git status --porcelain=v2` + dois `diff --numstat`) é lido **numa thread** a cada 3 s com o painel
  aberto — `git` na thread de UI derrubaria um quadro. Painel de arquivos não existe (lazygit e
  superfile cobrem) e o de PR/checks também não: a fase 8 (forges) foi descartada.
- **Botão de rodar comando** (`ui/run_button.rs`, na barra de título): esquerdo roda o primário
  **do repositório** (`Root::comando_do_botao`: primeiro `run` local, senão o primeiro local; sem
  nenhum, abre o modal — global nunca roda pelo esquerdo, senão o rótulo "criar comando" mentiria),
  direito abre `ui/menu.rs::menu_de_scripts` com as seções `deste repositório` e
  `globais` + adicionar/gerenciar. A lista é a do repositório da **worktree em foco** (`LoadScripts`
  em `SelectWorktree` **e** `WorktreesLoaded`, e relida ao abrir o menu). `ClickEvent` do GPUI
  dispara para qualquer botão — por isso o `on_click` do pill filtra `mouse.down.button == Left`,
  senão o direito também rodaria o comando. O **menu principal não lista scripts**. Sem comando, o
  botão vira `+ criar comando`. O gerenciar (`ui/script_manager.rs`) lista os do arquivo do escopo
  (`Repo` ou `Global`) para editar/remover/adicionar, reaproveitando o formulário de
  `ui/script_dialog.rs` (`persistence::scripts::{adicionar, atualizar, remover}`); comando criado
  pelo botão é sempre local (o modal não oferece escopo). Ajustes → `scripts` é a lista editável dos
  **globais** (editar/remover/adicionar), e fechar o gerenciador aberto por lá volta para a tela.
- **Scripts** (`core-state::script` + `persistence::scripts`): `.arapua/scripts.json` na **raiz do
  repositório** (não por worktree) + global em `$XDG_CONFIG_HOME/arapua/scripts.json`; repo
  sobrepõe o global de mesmo `id`. Cada script roda em `$SHELL -c` numa PTY própria
  (`Terminal::spawn_comando`), sem `zmx` e sem hibernação, com `ARAPUA_SCRIPT_ID/KIND/SCOPE/NAME` +
  as `ARAPUA_*` da sessão. `Root::scripts_por_aba` (+ `scripts_encerrados`) é o que faz "rodar de
  novo" focar em vez de duplicar; "parar" mata a PTY e fecha a aba. O `setup` roda sozinho na
  primeira aba da worktree criada pelo app (`setup_pendente` no laço de 8 ms, prazo de 5 s).
- **Conta do GitHub por projeto** (`persistence::github` + `crates/arapua/src/github.rs`): o chip da
  barra de título (ícone do GitHub + login; apagado quando é a conta ativa do `gh`) fixa a conta do
  **repositório** em `github.json` (chave = raiz do repo, valor = login; nunca o token). A conta vai
  **por env** para a PTY (`GH_TOKEN` + `GIT_AUTHOR_*`/`GIT_COMMITTER_*`, montados em
  `ambiente_da_aba`), não pelo `gh auth switch` — que é global: `gh` e o credential helper do git
  respeitam `GH_TOKEN`, então push/PR e autor do commit seguem a conta. Só aba nova (ou pane) pega a
  troca: sessão viva e retomada do `zmx` mantêm a env da criação, e remote SSH não consulta token.
  Detalhes em `specs/001-arapua/07-github-por-projeto.md`.
- **Configuração em disco**: JSON plano em `$XDG_CONFIG_HOME/arapua/config.json` (ou
  `~/.config/arapua/config.json`), com `theme` (`system`/`dark`/`light` no arquivo; `escuro`/`claro`/
  `sistema` são os rótulos da tela), `terminal_theme`,
  `font_size`, `app_font_size`, `sidebar_width`, `inspector`, `inspector_width`, `file_manager`,
  `default_path`, `show_fps` e uma chave
  `shortcut.<nome>` por atalho. Sem serde de propósito: são poucas chaves e o
  parser é tolerante — arquivo ausente, inválido ou com chave desconhecida cai no default sem
  derrubar o app. Chave nova = campo + default + escrita + teste de ida e volta.
- **Tema**: `Settings::theme` escolhe `theme::Palette::DARK`/`LIGHT`; `sistema` acompanha
  `WindowAppearance` por assinatura. Componentes recebem `&Palette`, nunca hex solto.
- **Controle externo**: o mesmo binário é o CLI. `argv[1]` decide o modo — `open`/`tab`/`pane`/
  `socket`/`surface`, URL `arapua://` ou qualquer flag vão para `control::cli` (sem tocar no GPUI);
  sem argumento abre a janela. O CLI monta um deeplink e o manda pelo socket
  `$XDG_RUNTIME_DIR/arapua/pid-<pid>`; o `Root` drena no laço de 8 ms (`atender_controle`) e
  responde na mesma conexão. Um pedido que não cabe numa URL não cabe no CLI.
- **Agentes e notificações (fase 6)**: presença vem do stream (`OSC 3008`/`OSC 7501`) lido pelo
  mesmo scanner da aba dormente; o modelo mora em `core-state::agente` (por aba, `Tab.agents` no
  `state.json`, gravado no flush do quit — e, na volta, **registro sem `pid` é descartado**: sem pid
  não há sweep, e o badge ficaria fantasma para sempre) e as notificações em `core-state::notificacoes` (memória do
  processo: quatro fontes, carrinho de 0,5 s entre `OSC 9` e notify rico, retenção por worktree,
  lido/não lido). `Root::sinal` é a única tradução `sessions::Evento` → `Event`, usada pela aba viva
  e pela dormente. Badge e popover ficam em `ui/agent_badge` e `ui/notifications`.
  Duas regras de produto: **entrar na superfície marca as notificações dela como lidas** (foi o
  `SelectTab`/`SelectWorktree` que registrou, `update` é quem decide) e o badge é **um por agente**
  (`agente::resumo` escolhe o estado mais urgente), nunca um por aba.
- **Hooks de agente**: a mesma instalação aparece em Configurações → `agentes` (seção
  `Section::Agentes`), com estado por agente e botão de instalar/desinstalar; `arapua agents
  list|install|remove` (em `main.rs`, antes do GPUI) escreve o
  script em `$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh` e instala em Claude/Codex (JSON com hooks,
  podável pelo marcador `arapua-managed-hook`) e em OpenCode/Pi (módulo TS nosso). O hook escreve no
  **tty do processo pai**, nunca em stdout. No `session_start` ele manda também
  `retomar=<base64>` (`pi --session <id>`, `claude --resume <id>`): é o que faz a **conversa**
  voltar depois de um reboot — o processo não volta (sessão é processo; o socket do `zmx` vive em
  `/run`, que é tmpfs). O comando é validado em `core-state::agente` (binário do próprio agente,
  allowlist, sem metacaractere de shell) e vira **argv** do `zmx attach` (`zmx attach <sessão> pi
  --session <id>`), que só usa argv na **criação** da sessão. **Nenhum shell é intermediário**: o
  agente é o processo da PTY, e quando ele sai a aba fica com o último quadro (não sobra um shell,
  como antes do `fix/pendencias-17-18-19`).
- **Uma janela por usuário**: o boot pega `$XDG_RUNTIME_DIR/arapua/instancia.lock` (`control::socket::travar_instancia`);
  com outra instância viva, entrega o pedido (`AbrirJanela`/deeplink) e sai. Duas dividiriam o
  `state.json` (last-writer-wins) e as sessões `app-<aba>` (o reap de uma colheria as da outra).
- **Boot**: a restauração de layout acaba no fim da lista de repositórios (`Root::concluir_restauracao`),
  não quando as worktrees do arquivo aparecem — pendente que sobra é descartado, senão uma worktree
  apagada por fora deixava `zmx` com sessões órfãs e nenhum leitor passivo nas abas ocultas para
  sempre. `zmx ls`/`kill` rodam numa thread e o resultado entra no laço de 8 ms (a janela não
  congela); `git worktree list` que falha vira aviso, nunca `WorktreesLoaded` vazio (que apagaria os
  layouts e mataria as sessões do repositório).
- **Aba guarda `cwd` e `retomada`** no `state.json`: o `cwd` vem do `OSC 7` (já lido pelo scanner;
  `Root::sinal` traduz) e a `retomada` do `OSC 3008`. O documento leva `bootId` (id do boot do
  kernel): presença de agente de outro boot é descartada, porque o kernel recicla pids e o sweep
  (`/proc/<pid>`) responderia por processos alheios. Os dois entram na assinatura do layout, então
  mudar de diretório já agenda a gravação; o spawn usa `diretorio_da_aba`/`retomada_da_aba` (com a
  chave `resumeSessions` para desligar, em Configurações → **agentes**). Como a `retomada` agora vem
  do disco, `retomada_da_aba` valida de novo (`agente::retomada_argv`): arquivo editado à mão não
  escolhe o que roda no boot.
- **Sessão recebe `ARAPUA_*`** (`terminal_for` → `app/controle.rs::ambiente_da_sessao`):
  `ARAPUA_TAB_ID`, `ARAPUA_SURFACE_ID`, `ARAPUA_WORKTREE_ID` (caminho percent-encoded),
  `ARAPUA_WORKTREE_PATH`, `ARAPUA_REPO_ID`, `ARAPUA_ROOT_PATH`, `ARAPUA_SOCKET_PATH`,
  `ARAPUA_CLI_PATH`. É o contexto que faz `arapua tab new` acertar o worktree da aba.
- **Política de ação automatizada**: `settings.automated_action_policy` (padrão `cliOnly`) decide se
  a ação sensível (`control::sensivel`: apagar worktree e digitar texto numa PTY) pergunta antes.
  Origem `cli` é a conexão no socket; `deeplink` é URL vinda de fora.

## Convenções

- **Formatação e lint**: `rustfmt` padrão; lints do workspace em `Cargo.toml`
  (`unsafe_code = "forbid"`, `missing_debug_implementations` e `clippy::all` como warning, que
  `make lint` promove a erro). Nunca commitar com `make check` vermelho.
- **`unsafe` é proibido no workspace**. Qualquer FFI futuro deve ficar isolado numa crate própria
  com justificativa no `lib.rs` (exceção prevista em `specs/001-arapua/plan.md`).
- **Cores e medidas**: sempre de `crates/arapua/src/theme.rs` (`Palette` + constantes). Nada de hex
  ou `px` solto nos componentes.
- **Componentes de UI**: função que devolve elemento (ou struct com `render`), recebendo dados
  prontos e callbacks; nada de I/O nem de leitura direta do `State`.
- **Kit** (`crates/arapua/src/ui/kit/`): botão, campo, modal, lista, chip, seção, segmentado e
  stepper moram lá e são a única fonte desses desenhos. Tela nova usa o kit; medida e cor vêm de
  `theme`/`Palette`, `px` ou hex solto num componente é bug. Visual novo = variante no kit
  (`specs/001-arapua/componentizacao-ui.md`).
- **Ação de teclado**: declarar em `actions.rs` (macro `actions!`), registrar o atalho em
  `Shortcut::ALL` (`keymap.rs`: nome estável, rótulo, chord padrão, binding) e tratar o `on_action`
  no `Root`. `keymap::label` é a forma que a UI mostra (`Ctrl+Alt+P`, `Ctrl+Alt+→`). Chord que resolve em `keymap::resolve` não vaza para o shell — trocar a lista de
  atalhos não exige mexer em `app.rs`. Chord precisa de Ctrl **e** Alt (o padrão é sempre
  `Ctrl+Alt+…`, três teclas: não rouba `Ctrl+T`/`Ctrl+D` do shell); conflito é recusado com o nome
  do dono.
- **Captura de atalho**: `start_capture` zera os bindings (`clear_key_bindings`) porque o keymap do
  GPUI dispara **antes** do `on_key_down` — sem isso a combinação apertada executaria a ação. Todo
  caminho de saída (commit, Esc, reset, fechar a tela) passa por `end_capture`, que reaplica.
- O backend Wayland **não reporta `Shift`** no chord: não conte com `ctrl-shift-*` chegando como
  tal (por isso copiar aceita `Ctrl+Shift+C` e `Ctrl+C` com seleção).
- **Id de elemento**: sempre único. Botões repetidos por painel/linha usam o id do dono
  (`format!("pane-new-tab-{}", pane_id.get())`) — id fixo em elementos repetidos faz o clique cair
  no primeiro (`ElementId` compartilhado).
- **Texto longo em coluna**: `flex_1` + `min_w(px(0.))` + `truncate` + `whitespace_nowrap` no texto
  e `flex_none` no grupo de ações, senão os botões saem da área visível.
- **Marca de agente**: `assets/icons/agent-*.svg` (origem e licença em `assets/icons/LEIA-ME.md`),
  exposta por `IconName::do_agente(id)`; agente sem arquivo cai no chip com a inicial.
- **Ícone SVG** só pinta se o próprio elemento tiver cor de texto resolvida: `ui::icon(name, size,
  color)` aplica a cor no `svg()`, não no pai.
- **Idioma**: nomes de código em inglês, domínio e comentários em português; mensagens de UI em
  pt-BR.
- **Commits**: Conventional Commits em português (`tipo(escopo): resumo no presente`), corpo
  explicando o porquê; um commit por assunto. Guia de contribuição em `CONTRIBUTING.md`.
- **Testes**: regra de negócio mora em `core-state`/`git-repo`/`terminal` e tem teste lá; UI é
  validada no app (screenshot com `ARAPUA_UI_DEMO_*`) ou por função pura testável (métrica, blend,
  parser de configuração). Testes de git e de PTY usam `tempfile` e shell reais. Ao criar teste,
  registre-o na tabela de `specs/001-arapua/tests.md`.
- **Antes de mudar comportamento**, confira o documento correspondente em `specs/001-arapua/`
  (`02` interface, `03` funcionalidades, `04` dados, `05` integrações, `terminal-fidelidade`
  terminal): ele é o contrato de produto, não só referência.
- **Dependências**: GPUI e `ghostty-vt` são a stack (ver `specs/001-arapua/06-porte-e-stack.md`);
  não reescreva emulador de terminal nem widget que o GPUI já tem. Não mexa em `vendor/xattr/` sem
  subir a versão do `xattr` que o `gpui_http_client` puxa.

## Memória do projeto

- Memória de longo prazo via ai-memory (MCP `ai-memory`): consulte com `memory_query` antes de responder sobre histórico/decisões; grave com `memory_write_page` só quando o usuário pedir explicitamente.
- Preferências que valem em todos os projetos → `memory_write_page` com `scope: "profile"`; fatos globais → `scope: "global"`.
- Handoffs: `memory_handoff_begin` ao encerrar; `memory_handoff_list`/`memory_handoff_accept` ao retomar.
