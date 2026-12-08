# Fase 7 — Conforto: plano de implementação

**Tarefas**: T601–T604 de [tasks.md](tasks.md) | **Contratos**: [02 §4/§5/§7](02-interface-e-aparencia.md),
[03 §4/§6/§9](03-funcionalidades.md), [04 §1.1/§2](04-dados-persistencia-e-ambientes.md) |
**Spec**: FR-022…FR-024, FR-040, FR-047

Entrega num PR só, com os commits por assunto listados em §8.

## 0. Escopo acordado

| Pergunta | Resposta |
|---|---|
| Formato da entrega | **Um PR só**, com commits por assunto (como a fase 6) |
| Inspetor de arquivos (`03` §8, FR-038/FR-039) | **Fora**: lazygit e superfile já cobrem o uso |
| Inspetor de git/PR (`03` §7) | **Só a parte local** (branch, ahead/behind, +N/−N, conflitos). PR/checks/merge é a fase 8 (T701/T702) |
| Onde ficam os scripts | `.arapua/scripts.json` **na raiz do repositório** (versionável) + global em `$XDG_CONFIG_HOME/arapua/scripts.json`; repo sobrepõe global em colisão de id |

## 1. O que a fase entrega

| História | Aceite |
|---|---|
| 7.1 | Abro a palette com `Ctrl+Alt+P`, digito `div r`, ↵ → divide à direita. Digito `config` → abre Configurações. Sem worktree selecionada, "apagar worktree" **aparece desabilitado** |
| 7.2 | Escrevo `.arapua/scripts.json` com um `run` e um `test`; o menu mostra os dois com cor do tipo; rodar abre aba própria com `ARAPUA_SCRIPT_*`; rodar de novo **foca** a aba que já roda; "parar" mata o processo |
| 7.3 | Crio worktree pelo app: o script `setup` do repo roda na primeira aba dela, sem eu pedir |
| 7.4 | Inspetor de notificações: filtro (todas / só este worktree / só não lidas), marcar lida, remover, e o item pula para a superfície de origem |
| 7.5 | Inspetor de git: branch, ahead/behind, `+N`/`−N`, conflitos; atualiza ao trocar de worktree e a cada 3 s enquanto aberto |
| 7.6 | Configurações → `scripts` lista os scripts efetivos e o caminho de cada arquivo; Configurações → `notificações` expõe as cinco chaves que hoje só existem no JSON |

## 2. Decisões

| Assunto | Decisão | Por quê |
|---|---|---|
| Onde mora o fuzzy | `core-state::paleta` (puro) | FR-040 pede match em título/subtítulo/atalho e recência; é regra, não desenho — testável sem janela e cobre o `make coverage-check` |
| Catálogo | **gerado** no `Root` a partir do estado da tela, não uma lista fixa no `core-state` | `habilitada` depende de contexto (aba selecionada, worktree, notificação, script rodando). O domínio só ordena o que recebe |
| Recência | `$XDG_CONFIG_HOME/arapua/palette.json` (`{"recent": ["id", …]}`, teto 40) | É uso, não preferência: gravar no `config.json` reescreveria o arquivo do usuário a cada comando executado. Escrita com debounce de 2 s + flush no `Drop` (mesmo padrão da largura da sidebar) |
| Atalho da palette | `Ctrl+Alt+P`; `Ctrl+Alt+K` abre já filtrado por worktree | `02` §5 pede `⇧⌘P` e `⌘P`; o backend Wayland não reporta `Shift` no chord (`AGENTS.md`), e `Ctrl+P`/`Ctrl+K` são do shell/readline |
| Item sem contexto | desabilitado, **não oculto** | FR-040 explícito. O `Enter` em item desabilitado é no-op, sem fechar a palette |
| Itens do catálogo | só o que existe hoje | Listar "abrir PR"/"merge" (fase 8) seria anúncio, não comando. Quando a fase 8 chegar, cada item novo é uma linha no catálogo |
| Tipos de script | `setup`, `run`, `test`, `lint`, `format`, `deploy`, `custom` | FR-022 menos `archive`/`delete`/`open-file`: os três pressupõem operação bloqueante ou o explorador de arquivos, que ficaram de fora (§9) |
| Formato do `scripts.json` | `serde_json` com `serde` (como `agents.json`), não o parser manual do `config.json` | É lista de objetos com campos; o parser manual existe para poucas chaves de preferência e não escala para isso |
| Raiz dos scripts | **raiz do repositório**, não da worktree | `03` §4.1 diz "scripts do repositório". Um arquivo por trabalho faria o `setup` de uma worktree nova não existir (o `git worktree add` traz só o que está commitado) |
| Como o script roda | `<shell> -c <comando>` numa PTY comum (`Terminal::spawn_comando`) | O script precisa de tty (cor, progresso, `fzf`), das mesmas respostas de query do terminal e das `ARAPUA_*`. Um `Command::output()` perderia tudo isso |
| Aba de script × zmx | aba de script **não** entra no `zmx` nem hiberna | Script é processo curto e efêmero; reatar sessão de um script já morto não faz sentido |
| Rodar de novo | `Root::scripts_por_aba: HashMap<TabId, ScriptEmExecucao>` decide: aba viva → `Event::SelectTab`; aba morta ou ausente → `Event::RunScript` | FR-024: focar, não duplicar. "Viva" é `Terminal::encerrada() == None` |
| Parar | `kill` da PTY + `Event::CloseTab` | É o que o botão `×` já faz; "parar" só dá nome à ação |
| `setup` | disparado pelo `Root` logo depois de criar a worktree, via `Event::RunSetup` | A criação é I/O (`Command::CreateWorktree`); quem sabe que criou é o `Root`. O evento mantém o `update` puro e testável |
| Inspetor | painel à direita, **arrastável** (240–720 px, padrão 320), um de cada vez (`notificações` \| `git`) | `02` §4 pede três painéis mutuamente exclusivos e o divisor é o mesmo gesto da sidebar: sem ele, uma notificação longa não cabe |
| Estado do inspetor | `settings.inspector`: `nenhum` \| `notificacoes` \| `git`; a largura vai em `settings.inspector_width` | Persistir evita reabrir (e reajustar) a cada sessão; a largura usa o mesmo debounce de 5 s + flush no `Drop` da sidebar |
| Resumo do git | `git status --porcelain=v2 --branch -z` numa chamada | Um processo em vez de quatro (`rev-list`, dois `diff`, `status`); `-z` sobrevive a caminho com acento/espaço. `05` §1 manda o binário git ser a fonte de verdade |
| Atualização do resumo | ao trocar de worktree, ao abrir o painel e a cada 3 s **enquanto aberto** | Um `git` a cada 3 s só com o painel na tela; fechado, zero |
| Durante o `pump` | a paleta e o inspetor não tocam a PTY | São overlays/painéis sem foco de teclado do terminal; o `overlay_key` já existe para o caso da paleta |
| Configurações | duas seções novas (`notificações`, `scripts`), sem formulário de script | Editar script é editar o JSON; a seção lista o efetivo e o caminho. Um formulário inline seria uma tela nova para um arquivo de 5 linhas |

## 3. Contratos desta fase

### 3.1 `.arapua/scripts.json` e o global

```json
{
  "scripts": [
    { "id": "run", "nome": "build", "tipo": "run", "comando": "cargo build" },
    { "id": "test", "nome": "testes", "tipo": "test", "comando": "cargo test" },
    { "id": "setup", "nome": "setup", "tipo": "setup", "comando": "cargo fetch && mise install" }
  ]
}
```

| Campo | Regra |
|---|---|
| `id` | obrigatório, `[a-z0-9][a-z0-9-]{0,31}`, único dentro do arquivo |
| `nome` | 1–60 caracteres; vazio cai no `id` |
| `tipo` | um dos sete de §2; desconhecido **descarta o script** (não vira `custom`: tipo errado muda a cor e o menu) |
| `comando` | 1–4000 caracteres, obrigatório |

- Arquivo ausente = **não configurado** (`None`, distinto de lista vazia, `03` §4.1). Arquivo ilegível ou
  com script inválido = não derruba o app: os válidos entram, os inválidos são descartados e o motivo
  vai para a barra de status.
- Lista efetiva: `repo + globais`, repo **sobrepõe** o global de mesmo `id`; a ordem é a do arquivo do
  repo seguida da do global.
- Escrita (feita pelo app só para criar o exemplo em "criar script de exemplo") usa o mesmo
  `salvar` atômico de `persistence` (temporário + rename).

### 3.2 Catálogo da paleta

Categorias, na ordem em que aparecem quando não há consulta: `worktree`, `aba`, `painel`, `script`,
`configuração`, `notificação`.

| id | Título | Atalho | Habilitado quando |
|---|---|---|---|
| `ir-para-worktree` | ir para worktree… | `Ctrl+Alt+K` | sempre (a palette reabre filtrada) |
| `atualizar-worktrees` | atualizar worktrees | — | sempre |
| `novo-worktree` | novo worktree… | — | há repositório git |
| `arquivar-worktree` / `desarquivar-worktree` | arquivar/desarquivar worktree | — | há worktree selecionada |
| `apagar-worktree` | apagar worktree… | — | há worktree selecionada |
| `copiar-caminho` | copiar caminho da worktree | — | há worktree selecionada |
| `abrir-repositorio` | abrir repositório… | — | sempre |
| `nova-aba`, `fechar-aba` | nova aba / fechar aba | `Ctrl+Alt+T` / `W` | sempre / há aba |
| `dividir-direita`, `dividir-abaixo` | dividir à direita / abaixo | `Ctrl+Alt+R` / `B` | há aba |
| `proxima-aba`, `aba-anterior` | próxima aba / aba anterior | `Ctrl+Alt+PageDown`/`Up` | mais de uma aba |
| `proximo-painel`, `painel-anterior` | próximo painel / painel anterior | `Ctrl+Alt+→`/`←` | mais de um painel |
| `alargar`, `estreitar`, `aumentar-altura`, `diminuir-altura` | … | `Ctrl+Alt+]`/`[`/`=`/`-` | mais de um painel |
| `aumentar-fonte`, `diminuir-fonte` | … | `Ctrl+Alt+I`/`O` | sempre |
| `copiar-selecao`, `colar` | … | `Ctrl+Alt+C`/`V` | há seleção / sempre |
| `mostrar-sidebar` | mostrar/ocultar sidebar | `Ctrl+Alt+H` (novo) | sempre |
| `inspetor-notificacoes`, `inspetor-git` | inspetor de notificações / git | `Ctrl+Alt+N` / `Ctrl+Alt+G` (novos) | sempre |
| `ir-para-nao-lida` | ir para a não lida | `Ctrl+Alt+U` | há não lida |
| `marcar-notificacoes-lidas` | marcar notificações como lidas | — | há não lida |
| `settings:<seção>` | configurações: `<rótulo>` | `Ctrl+Alt+,` (geral) | sempre |
| `script:<id>` | rodar `<nome>` | — | há aba e script |
| `script:parar:<id>` | parar `<nome>` | — | script rodando |

Item desabilitado mostra o motivo no subtítulo ("nenhuma worktree selecionada", "sem script `run`") e
não é cinza-mudo: `text_muted` com contraste de leitura (`02` §10).

### 3.3 Ambiente do script

| Variável | Valor |
|---|---|
| `ARAPUA_SCRIPT_ID`, `ARAPUA_SCRIPT_KIND`, `ARAPUA_SCRIPT_SCOPE` | `id`, `tipo`, `repo`/`global` |
| `ARAPUA_WORKTREE_PATH`, `ARAPUA_ROOT_PATH` | worktree e raiz do repositório |
| `ARAPUA_SCRIPT_NAME` | `nome` (novo; o resto do `02` não pede) |
| `ARAPUA_TAB_ID`, `ARAPUA_SURFACE_ID`, `ARAPUA_WORKTREE_ID`, `ARAPUA_REPO_ID`, `ARAPUA_SOCKET_PATH`, `ARAPUA_CLI_PATH` | os mesmos da sessão normal (`app/controle.rs::ambiente_da_sessao`) |

`ARAPUA_FILE_PATH`, `ARAPUA_BLOCKING_SCRIPT` e `ARAPUA_EXIT` ficam fora: dependem de `open-file`,
`archive`/`delete` e de espera por código de saída (§9).

### 3.4 Resumo do git

```rust
pub struct Resumo {
    pub branch: String,      // "(detached)" quando não há
    pub ahead: u32, pub behind: u32,
    pub staged: (u32, u32),  // (linhas somadas, removidas) no índice
    pub unstaged: (u32, u32),
    pub conflitos: u16,      // entradas `u` do porcelain v2
    pub nao_rastreados: u16,
}
```

Lido em `git status --porcelain=v2 --branch -z`. Pasta sem git devolve `None` (o painel mostra
"esta pasta não é um repositório git", `02` §4.1).

### 3.5 Chaves de configuração

| Chave | Default | Efeito |
|---|---|---|
| `inspector` | `"nenhum"` | `nenhum` \| `notificacoes` \| `git` — qual painel está aberto |

As cinco chaves de agente/notificação da fase 6 ganham UI na seção `notificações` (sem chave nova).

## 4. Arquitetura

```text
crates/
├── core-state/   script.rs (modelo, merge repo+global, validação), paleta.rs (fuzzy, ranking,
│                 recência), Event/Command de script e de resumo
├── persistence/  scripts.rs (ler/salvar repo e global), recencia.rs (palette.json)
├── git-repo/     resumo(): uma chamada de `git status --porcelain=v2`
├── terminal/     spawn_comando() (script) e encerrada() (código de saída)
└── arapua/       ui/palette.rs, ui/inspector.rs, ui/settings.rs (duas seções), menu de scripts,
                  Root: catálogo, teclas da palette, painel, ticks, mapa de scripts rodando
```

Nenhuma crate de baixo conhece GPUI; `core-state` continua sem `git-repo` (o `Event` leva números, não
o tipo do git).

### 4.1 `core-state`

```rust
// script.rs
pub enum TipoScript { Setup, Run, Test, Lint, Format, Deploy, Custom }
pub struct Script { pub id: String, pub nome: String, pub tipo: TipoScript, pub comando: String }
pub fn efetivos(repo: &[Script], globais: &[Script]) -> Vec<Script>;
pub fn principal(scripts: &[Script]) -> Option<&Script>;   // primeiro `Run`
pub fn setup(scripts: &[Script]) -> Option<&Script>;

// paleta.rs
pub enum Categoria { Worktree, Aba, Painel, Script, Configuracao, Notificacao }
pub struct Item { pub id: String, pub titulo: String, pub subtitulo: Option<String>,
                  pub atalho: Option<String>, pub categoria: Categoria, pub habilitada: bool }
pub fn pontuar(consulta: &str, texto: &str) -> Option<u32>;   // subsequência + bônus de início/contíguo
pub fn ordenar(itens: &[Item], consulta: &str, recentes: &[String]) -> Vec<usize>;
pub struct Recencia { /* id → ordem de uso */ }
impl Recencia { pub fn usar(&mut self, id: &str); pub fn ids(&self) -> Vec<String>; }
```

| Evento | Efeito |
|---|---|
| `ScriptsLoaded { repository, scripts }` | guarda a lista efetiva da worktree ativa (`State::scripts`) |
| `RunScript { id }` | cria aba no painel focado (título = `nome`) e devolve `Command::RunScript`; id desconhecido é no-op |
| `RunSetup { worktree }` | igual, com o script `setup` do repo (se houver) |
| `MarcarNotificacaoLida(u64)` | uma linha do inspetor (a versão em lote continua) |

| Comando | Quem executa |
|---|---|
| `LoadScripts { repository, raiz }` | `Root`: lê os dois `scripts.json`, mescla com `efetivos`, devolve `ScriptsLoaded` |
| `RunScript { tab, comando, env }` | `Root`: `Terminal::spawn_comando` com as `ARAPUA_*` |
| `SaveRecencia` | `Root`: grava `palette.json` (debounce) |

O resumo do git **não** entra no domínio: nenhuma regra depende dele, e o painel é a única coisa que
lê. O `Root` chama `git_repo::resumo` direto (ao trocar de worktree, ao abrir o painel e no tick de
3 s), como já faz com a métrica da célula e com a aparência do sistema. O que muda o domínio é só
script.

`State::scripts` é derivado da worktree selecionada: `SelectWorktree`/`OpenRepository` emitem
`LoadScripts`. Sem worktree, lista vazia.

### 4.2 `persistence`

```rust
// scripts.rs
pub fn carregar(dir: &Path) -> Option<Vec<Script>>;        // None = arquivo ausente
pub fn globais() -> Option<Vec<Script>>;                   // $XDG_CONFIG_HOME/arapua/scripts.json
pub fn salvar(dir: &Path, scripts: &[Script]) -> io::Result<()>;      // atômico
pub fn exemplo() -> &'static str;                          // o JSON de §3.1, para "criar exemplo"

// recencia.rs
pub fn carregar() -> Recencia;
pub fn salvar(&Recencia) -> io::Result<()>;                // temporário + rename
```

Leitura tolerante campo a campo: script com campo inválido é descartado com motivo;
arquivo com JSON quebrado devolve `None` e o motivo (`05` §5.8 / FR-045).

### 4.3 `git-repo`

```rust
pub fn resumo(path: &Path) -> Result<Option<Resumo>, Error>;   // None = não é git
```

Parser do porcelain v2 (linhas `# branch.head`, `# branch.ab`, `1`/`2`/`u`/`?`), com teste contra
repositório real criado em `tempfile` (commit, arquivo modificado, arquivo no índice, conflito).

### 4.4 `terminal`

```rust
pub fn spawn_comando(cols, rows, cwd, comando: &str, envs: &[(&str, &str)]) -> Result<Self>;
pub fn encerrada(&mut self) -> Option<i32>;   // try_wait do filho
```

`spawn_comando` usa `$SHELL -c <comando>` (sem prefixo `zmx`) para o script ver o mesmo shell do
usuário (`05` §2.1). `encerrada` alimenta o "rodar de novo foca/recria" e o ícone de parado na aba.

### 4.5 `arapua/src`

| Arquivo | Mudança |
|---|---|
| `ui/palette.rs` (novo) | `palette(palette, itens, consulta, selecao, ações)` — painel centrado, lista com ícone da categoria, título, subtítulo, atalho à direita, item desabilitado sem cursor |
| `ui/inspector.rs` (novo) | `inspector(palette, aba_ativa, conteúdo, ações)`: cabeçalho com os dois chips + fechar; `notificacoes(...)` (filtros + linhas + marcar todas) e `git(...)` (branch, ahead/behind, barras de +/−, conflitos umbrella) |
| `ui/sidebar.rs` | inalterado (o inspetor é coluna à direita) |
| `ui/menu.rs` | seção `scripts`: primário "Rodar `<nome>`", cada script, "Parar" para os que rodam, rodapé "gerenciar scripts" |
| `ui/settings.rs` | seções `notificações` (cinco chaves + retenção) e `scripts` (efetivos com tipo/cor, caminho do arquivo do repo e do global, botão "criar exemplo" quando ausente) |
| `app.rs` | `Overlay::Paleta { consulta, selecao, trabalho: bool }`; catálogo `Root::itens_da_paleta`; `on_key_down` da palette no `overlay_key`; inspetor na composição (`sidebar \| workspace \| inspetor`); `scripts_por_aba`; ticks do resumo; `Ctrl+Alt+H/N/G/P/K` |
| `settings.rs` | `inspector: InspectorPref` (ida e volta + default) |
| `keymap.rs` | `Palette`, `PaletteWorktree`, `InspectorNotifications`, `InspectorGit`, `ToggleSidebar` |
| `main.rs`, `control` | inalterados (CLI de script fica para a fase 8, §11) |

### 4.6 Teclado da palette

| Tecla | Efeito |
|---|---|
| caractere / backspace | edita a consulta e recoloca a seleção em 0 |
| ↑ / ↓ | move a seleção, **pulando** itens desabilitados |
| ↵ | executa o selecionado, fecha a palette e registra a recência (desabilitado: não faz nada) |
| Esc | fecha sem executar |
| PageUp/PageDown | pula 5 itens |

Enquanto a palette está aberta, toda tecla vai para ela (o `overlay_key` já intercepta antes da PTY,
como em Configurações).

## 5. Superfície

```text
PALETTE (centrada, 560 px)
┌───────────────────────────────────────────────┐
│ ▸ div r                                       │
├───────────────────────────────────────────────┤
│ ◫ dividir à direita            Ctrl+Alt+R     │
│ ◫ dividir abaixo               Ctrl+Alt+B     │
│ ⛭ configurações: terminal                     │
├───────────────────────────────────────────────┤
│ ▸ apagar worktree…      nenhuma worktree      │  ← desabilitado, subtítulo explica
└───────────────────────────────────────────────┘

INSPETOR (direita, 320 px)
┌ notificações · git ······················· × ┐
│ [todas] [este worktree] [não lidas]          │
│ ● claude  precisa de permissão       2 min   │
│ ○ testes  falhou                     5 min   │
│ marcar todas como lidas (2)                  │
└──────────────────────────────────────────────┘
┌ git ····································· × ┐
│ feature/sidebar            ↑2 ↓0             │
│ +128 −24  índice     +7 −3  árvore           │
│ 1 conflito                                   │
└──────────────────────────────────────────────┘

MENU (seção scripts)
rodar build            (verde)
testes                 (amarelo)
───
parar build
gerenciar scripts…
```

Para screenshot: `ARAPUA_UI_DEMO_OVERLAY=paleta|inspetor`, e
`ARAPUA_UI_DEMO_SCRIPTS=1` semeia `.arapua/scripts.json` no repo de demo.

## 6. Fluxos

```text
PALETA
Ctrl+Alt+P → Root abre Overlay::Paleta
  └─ tecla → consulta muda → core_state::paleta::ordenar(itens, consulta, recentes)
       └─ ↵ no item "dividir à direita" → Root::executar_paleta → dispatch(Event::SplitRight)
            └─ Recencia::usar("dividir-direita") → SaveRecencia (debounce 2 s)

SCRIPT
menu → "rodar build" → Root::rodar_script(script)
  ├─ scripts_por_aba tem aba viva? → dispatch(Event::SelectTab(tab))
  └─ não → dispatch(Event::RunScript { id: "run" })
        └─ update: cria Tab (título "build") → Command::RunScript { tab, comando, env }
             └─ Root: Terminal::spawn_comando(<shell> -c "cargo build", ARAPUA_*)
                  └─ scripts_por_aba.insert(tab, { id: "run", tipo: Run })

SETUP
CreateWorktree → (git) → WorktreesLoaded → Root dispatch(Event::RunSetup { worktree })
  └─ update: script `setup` do repo → aba na worktree nova → Command::RunScript
```

## 7. Testes

| Crate | Testes |
|---|---|
| `core-state` | `script`: merge repo+global (id colidente vence o repo, ordem repo→globais, `None` ≠ vazio), validação de id/nome/tipo/comando, tipo desconhecido descarta, `principal` acha o primeiro `run`, `setup` acha o `setup`; `paleta`: fuzzy acha por subsequência (`dr` → "dividir à direita"), não acha fora de ordem, bônus de início de palavra, atalho conta no match, desabilitado vai para o fim sem consulta e continua visível com consulta, recência desempata e é limitada a 40; `update`: `RunScript` cria aba no painel focado com o título do script e devolve `Command::RunScript`, id desconhecido é no-op, `RunSetup` sem script não cria aba, `MarcarNotificacaoLida` marca uma só |
| `persistence` | `scripts`: ausente = `None`, JSON quebrado = `None` com motivo, script inválido descartado sem derrubar os outros, ida e volta, `salvar` atômico (arquivo antigo intacto quando a escrita falha); `recencia`: ida e volta, id repetido sobe sem duplicar, teto 40, arquivo ausente = vazio |
| `git-repo` | `resumo`: repo limpo (branch e zeros), modificado na árvore, no índice, os dois, não rastreado, conflito, ahead/behind depois de commit local, pasta sem git = `None` |
| `terminal` | `spawn_comando`: `printf` roda, saída chega na grade e `encerrada()` devolve `0`; comando que falha devolve o código; `encerrada()` é `None` com o processo vivo |
| `arapua` | `Settings`: `inspector` default `nenhum`, ida e volta, valor desconhecido cai no default; catálogo: todo item tem id único, todo atalho do catálogo existe no `keymap` (ou é `None`), item desabilitado carrega motivo |

Verificação manual com screenshot: `ARAPUA_UI_DEMO_OVERLAY=paleta make dev` (fuzzy, desabilitado,
execução), `inspetor` (notificações e git), menu de scripts com `ARAPUA_UI_DEMO_SCRIPTS=1`, rodar
`run` e `test` num repo de teste e conferir as `ARAPUA_SCRIPT_*` com `env | grep ARAPUA`, rodar de
novo e ver que foca, parar e ver o processo morto, criar worktree e ver o `setup` abrir.

## 8. Commits

| # | Commit | Conteúdo |
|---|---|---|
| 1 | `feat(core-state)` | `script.rs` e `paleta.rs` (modelo, merge, validação, fuzzy, recência), eventos e comandos novos; testes |
| 2 | `feat(persistence)` | `scripts.rs` (repo + global, escrita atômica) e `recencia.rs`; testes |
| 3 | `feat(git-repo)` | `Resumo` + `resumo()` com porcelain v2; testes com repo real |
| 4 | `feat(terminal)` | `spawn_comando` e `encerrada`; teste com PTY real |
| 5 | `feat(arapua)` | palette (overlay, catálogo, teclado, execução, recência, `Ctrl+Alt+P`/`K`) |
| 6 | `feat(arapua)` | inspetor de notificações e de git, composição de três colunas, `Ctrl+Alt+N`/`G`, chave `inspector` |
| 7 | `feat(arapua)` | scripts: menu, abas, env, parar, `setup` no worktree novo, seções `scripts`/`notificações` dos Ajustes, `Ctrl+Alt+H` |
| 8 | `docs` | este plano, `tasks.md`, `tests.md`, `AGENTS.md`, `02` §4/§5/§9, `03` §4/§6/§9, `04` §1.1/§2, `docs/dev.md` (formato do `scripts.json`, demos) |

Cada commit fecha com `make check` verde. O PR junta os oito.

## 8.1 Estado da entrega e desvios do plano

Feito: T601–T604 (menos o que a §11 lista). `make check` verde com 387 testes (core-state 108,
persistence 47, git-repo 14, terminal 59, arapua 73, control 50, sessions 36). Screenshots
conferidos: palette com consulta `di` (item desabilitado com o motivo), inspetor de git
(branch/↑↓/`+N −N`/não rastreados), inspetor de notificações (filtros, marcar lida/remover), menu com
a seção de scripts (cor por tipo) e a aba `build` imprimindo as `ARAPUA_SCRIPT_*` de um script real.

| Plano | O que de fato ficou | Por quê |
|---|---|---|
| Lista da palette com rolagem (`max_h` + `overflow_y_scroll`) | corte em `theme::PALETTE_MAX_ITENS` (9), sem rolagem | contêiner de rolagem dentro de cartão de altura automática colapsa para ~3 linhas; a paleta filtra enquanto digita, 9 bastam |
| Linha da palette com altura fixa de 28 px | altura pelo conteúdo (`py(4)`) | item com subtítulo (motivo do desabilitado) tem duas linhas e as linhas se sobrepunham |
| Resumo do git no laço de 8 ms | leitura numa thread + `try_recv` no laço | `git` leva ~10 ms e o tick é de 3 s: rodar na thread de UI derrubaria um quadro |
| `items` com `Evento` no-op para item desabilitado | `Acao::Nada` | item desabilitado nunca despacha; um evento de mentira podia executar por engano |
| Hint do menu com o chord cru (`ctrl-alt-,`) | `keymap::label` (`Ctrl+Alt+,`) | mesma forma da palette |
| Nada previa rodar script sem teclado | `ARAPUA_UI_DEMO_SCRIPT_ABERTA=1` roda o `run` no boot | é o que prova a aba e as variáveis por screenshot |
| Inspetor com largura fixa de 320 px | arrastável pelo divisor da esquerda (240–720), gravado em `inspector_width` | pedido do usuário: a notificação longa não cabia. Mesmo gesto, debounce e flush da sidebar |
| Seção de scripts no menu principal | **fora** do menu: o botão `▶ Run` da barra de título concentra tudo (esquerdo roda, direito lista local/global + adicionar/gerenciar) | pedido do usuário: o menu listava os comandos e não devia |
| Só o modal de adicionar | modal de **gerenciar** os comandos locais (editar/remover/adicionar), reaproveitando o formulário | pedido do usuário: editar e remover sem abrir o JSON |
| Ajustes → `scripts` com repo + globais | **só globais** | pedido do usuário: os locais se gerenciam no botão |
| Abrir pasta sem botão dedicado | item `abrir pasta no gerenciador` na palette (subtítulo diz qual gerenciador), comando configurável em Configurações → geral (`file_manager`), padrão `xdg-open`; comando = aba do app | pedido do usuário: nada de botão de pasta |
| Campo do gerenciador só gravava no Enter | sair da tela ou trocar de seção também grava (`close_overlay`/`Section`), como o caminho padrão | o usuário digitava `spf`, saía sem Enter e o item continuava abrindo o gerenciador do sistema |
| `abrir repositório` na paleta | saiu: abrir repositório é o `+` do cabeçalho `worktrees`, e o seletor do portal abre na pasta do projeto em foco (`ashpd` com `current_folder`) | dois itens "abrir" vizinhos confundiam, e o seletor abria na home |
| Modal de adicionar com escopo (este repositório/global) | **sem escopo**: comando criado pelo botão é sempre local; global só pela lista dos Ajustes | pedido do usuário: não dava para criar global a partir do local |
| Ajustes → scripts só de leitura | lista **editável** dos globais (editar/remover/adicionar), com o gerenciador reaproveitado | pedido do usuário |
| Clique direito no pill | corrigido: o `ClickEvent` do GPUI dispara para qualquer botão, então rodar/abrir lista se separam filtrando `mouse.down.button == Left` | o direito rodava o comando em vez de abrir o menu |
| Campos de texto sem colar | `Ctrl+V` em todos eles (paleta, modal, gerenciador, caminho e gerenciador em Ajustes, nome da worktree), sempre em uma linha | os campos são `String` + teclado; sem isso, colar um comando copiado não fazia nada |
| Campos só acrescentavam no fim | **cursor**, ←/→/Home/End, backspace e inserção na posição (`app::texto`), com o cursor piscando no meio do texto e não na borda da caixa | pedido do usuário: não dava para navegar nem corrigir o meio do comando |

## 9. Desvios em relação à spec (registrados)

| Spec | Aqui | Por quê |
|---|---|---|
| Inspetor de arquivos (`02` §4.2, `03` §8, FR-038/FR-039) | fora | lazygit e superfile já resolvem; construir árvore com drag-and-drop não serve ao fluxo de agentes |
| Inspetor de PR (`03` §7, FR-035…FR-037) | fora (fase 8) | depende de `gh`/`glab` autenticado (T701) |
| Tipos `archive`, `delete`, `open-file` e scripts bloqueantes (FR-024 parte) | fora | pressupõem arquivar/deletar com espera por código de saída e o explorador de arquivos |
| `ARAPUA_FILE_PATH`, `ARAPUA_BLOCKING_SCRIPT`, `ARAPUA_EXIT` | fora | consequência dos tipos acima |
| `⇧⌘P` / `⌘P` da palette | `Ctrl+Alt+P` / `Ctrl+Alt+K` | Wayland não reporta `Shift` no chord; `Ctrl+P`/`Ctrl+K` são do shell |
| Comandos do Ghostty como item da palette (`02` §5) | fora | não há Ghostty embutido: os "comandos do terminal" somos nós |
| CLI `arapua worktree script …` (`03` §10.1) | fora | o subcomando `worktree` ainda não existe no CLI (fase 5 entregou `tab`/`pane`); entra com a fase 8 |
| Seções `worktrees`, `updates`, `forges`, `repo <id>` dos Ajustes (FR-047) | fora | dependem de features que não existem (forges) ou de tela que não foi pedida |
| Itens "abrir PR", "merge", "copiar logs de CI" | fora | catálogo só lista o que executa (fase 8 traz os itens) |

## 10. Riscos e mitigação

| Risco | Mitigação |
|---|---|
| `palette.json` corrompido trava a palette | Leitura tolerante: arquivo ilegível = recência vazia; nunca sobrescreve o que não entendeu |
| Escrita de recência a cada comando | Debounce de 2 s + flush no `Drop`, como a largura da sidebar |
| Item de palette habilitado quando não devia (ex.: apagar sem worktree) | `habilitada` é calculada no mesmo ponto que a ação executa; item desabilitado não despacha |
| Aba de script hibernando ou reatando `zmx` | `scripts_por_aba` é consultado antes do `sessao_para`/hibernação; teste manual com script de 10 s |
| Script que não sai (servidor de dev) | "parar" mata a PTY; o mapa por aba é limpo no `CloseTab` |
| `.arapua/scripts.json` com id repetido | O segundo é descartado com motivo (validação antes de entrar no estado) |
| `git status` a cada 3 s num repo gigante | `-z` sem `--untracked-files=all` (padrão `normal`) e o tick só com o painel aberto; uma chamada por vez (a anterior termina antes de agendar) |
| `git` atrás de repo com 200 mil arquivos | O painel mostra o que veio; erro de leitura vira "tentar de novo" em vez de esvaziar |
| Fonte/medida do inspetor brigando com a grade | O inspetor é coluna de `div`; a grade mede a área dela, como já faz com a sidebar |
| Ticks a mais por quadro | O resumo do git e a recência entram no mesmo laço de 8 ms com `Instant` de vencimento, como as notificações |
| `Ctrl+Alt+H/N/G/P/K` colidindo | `keymap` recusa duplicata e aponta o dono (teste `padroes_nao_se_repetem` já cobre) |

## 11. Fora desta fase

- Inspetor de arquivos completo e o de PR/checks/merge (fase 8, T701/T702).
- Scripts bloqueantes (`archive`/`delete`), `open-file`, `ARAPUA_EXIT` e o resto da FR-024.
- CLI `arapua worktree script list|run` e deeplinks de script (fase 8, junto do subcomando `worktree`).
- Painel de arquivos arrastável, acessibilidade por rótulo em cada linha do inspetor, animação de
  abertura (`02` §10).
- Seções `worktrees`/`updates`/`forges` dos Ajustes e o card de atualização de agentes.
- Histórico de seleção (voltar/avançar) e `Select worktree ⌃1…⌃9` (`02` §6/§9).
