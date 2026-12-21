# 04 — Dados, persistência e ambientes

O app separa **três categorias** de estado persistido, e essa separação é deliberada:

| Categoria | Onde vive | Por quê |
|---|---|---|
| **Configuração do usuário** (editável fora do app) | `$XDG_CONFIG_HOME/arapua/*.json` e `<repo>/.arapua/scripts.json` | versionável, sincronizável, diff-ável |
| **Estado de uso** (layout, abas, presença) | `$XDG_STATE_HOME/arapua/state.json` | interno, muda sozinho a cada sessão |
| **Sessões do terminal** | processo `zmx` (fora do app) | sobrevive ao app |

> **Onde está cada coisa**: `config.json` e `routes.json` em `$XDG_CONFIG_HOME/arapua`,
> `state.json` em `$XDG_STATE_HOME/arapua` com `schemaVersion: 2` e a árvore de layout como tipo do
> domínio (`crates/persistence/src/estado.rs`, plano em [fase-4-plano.md](fase-4-plano.md)).
> `agents.json` é gravado pelo instalador (`arapua agents`), que também escreve o script do hook em
> `$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh`. **Não existem** `repos.json`, `arapua.json` nem
> `arapuaignore`.

## 1. Layout de arquivos

### 1.1 Configuração (XDG)

Raiz: `$XDG_CONFIG_HOME/arapua` quando `XDG_CONFIG_HOME` for absoluto; senão
`~/.config/arapua`.

| Arquivo | Conteúdo | Escrito por |
|---|---|---|
| `config.json` | preferências cruas, sem wrapper (§2.1) | o app |
| `routes.json` | `{ "local": ["/path/..."], "expanded": ["/path/..."] }` — os repositórios abertos, em ordem, e quais estavam **descolapsados** | o app (lista na hora; colapso 5 s depois do clique e no flush da saída) |
| `agents.json` | `{ "agents": [ { "agent": "claude", "path": null }, … ] }` — integrações instaladas (padrão ou pasta custom) | o app |
| `scripts.json` | `{ "scripts": [ { "id": "run", "nome": "build", "tipo": "run", "comando": "cargo build" }, … ] }` — scripts **globais** (`03` §4.1) | usuário (o app só cria o exemplo) |
| `palette.json` | `{ "recent": ["dividir-direita", …] }` — recência da command palette, teto de 40 | o app (debounce de 2 s) |
| `github.json` | `{ "contas": { "/path/do/repo": "login-do-gh" } }` — conta do GitHub por repositório (`07`); só o login, nunca o token | o app (ao escolher a conta) |
| `agenda.json` | `{ "itens": [ … ] }` — fila de agendamentos simples (script/prompt, por horário ou após falha de script) | o app |
| `conversas.json` | `{ "conversas": [ … ] }` — cache do índice de conversas dos agentes (Pi/Claude/Codex/OpenCode); a fonte é o arquivo/banco do agente | o app (a cada 5 min) |

No `$XDG_RUNTIME_DIR/arapua` (tmpfs, morre com o login) ficam o socket de controle
`pid-<pid>` (`05` §7) e a trava `instancia.lock`: **uma janela por usuário**, porque duas
instâncias dividem o `state.json` (last-writer-wins) e as sessões `app-<aba>` (o reap de uma
mataria as da outra). Trava de pid morto é assumida pelo próximo boot.

### 1.2 Por repositório

`<raiz-do-repo>/.arapua/scripts.json` — scripts **do repositório** (`03` §4.1), no lugar do
`arapua.json` da visão completa: é o arquivo que a fase 7 entregou, versionável junto do código. O
repo sobrepõe o global de mesmo `id`; arquivo ausente é "não configurado" (não é lista vazia).

**Não existe** `<raiz-do-repo>/arapua.json` (config por repositório). `<raiz-do-repo>/.arapua/arapuaignore`
existe como lista de padrões extras (um por linha, `#` comentário) de arquivos locais ignorados
copiados do checkout principal para a worktree nova (além dos padrões `.env`, `.env.*`, `.envrc`,
`.claude/settings.local.json`, `.codex/config.toml`; controlado por `copyLocalFilesEnabled`).

### 1.3 Diretórios de trabalho

| Caminho | Papel |
|---|---|
| `~/.arapua/repos/<nome-do-repo>/<branch>/` | **diretório base padrão** onde as worktrees são criadas |

Não há legado a migrar: o app nasceu em XDG e nunca leu `~/.arapua/settings.json`,
`sidebar.json`, `layouts.json` nem `ghostty.config`. O diretório de trabalho continua em
`~/.arapua/repos` mesmo com a configuração em XDG — é lugar de código, não de config.

### 1.4 Estado de UI

Não há "suite de preferências": o estado de tela mora em dois arquivos JSON.

| O quê | Onde |
|---|---|
| Layouts (por worktree, chave = caminho), worktree selecionada, foco, `bootId`, `cwd` e `retomada` de cada aba, presença de agente por aba | `state.json` (§2.3) |
| Repositórios da sidebar, em ordem, e o conjunto **descolapsado** (chave `expanded`) | `routes.json` (§1.1) |
| Larguras da sidebar/inspetor, inspetor aberto, tema, fonte | `config.json` (§2.1) |
| Recência da command palette (teto de 40) | `palette.json` |
| Integrações de agente instaladas | `agents.json` |
| Conta do GitHub por repositório (só o login) | `github.json` |

Não existe blob de curadoria da sidebar (`sidebarState`), nem as flags de view do produto de
referência (`sidebarNestWorktreesByBranch`, `sidebarSectionSort`, `repositoryOrderIDs`,
`worktreeOrderByRepository`, `lastFocusedWorktreeID`, `archivedWorktreeDates`…). **Pin e
arquivamento são de sessão**: somem a cada boot. O que sobrevive é o layout, o `cwd` e a
`retomada` de cada aba, a presença de agente e o colapso. O colapso é gravado como o conjunto dos que ficaram
**abertos** (`expanded`), porque guardar os colapsados faria a chave nascer cheia no padrão de
fábrica — e o padrão é colapsado.

## 2. Esquemas

### 2.1 `config.json` — preferências

JSON plano, uma chave por linha, escrito **à mão** (sem serde) e lido com parser tolerante: chave
desconhecida ou inválida cai no default **daquela** chave. Espelho exato em
`crates/arapua/src/settings.rs` (`to_json`/`parse`):

| Chave | Valores | Padrão |
|---|---|---|
| `theme` | `system`/`dark`/`light` (a tela mostra `sistema`/`escuro`/`claro`) | `system` |
| `terminal_theme` | nome de `terminal::palette::Theme` (xterm, tomorrow, solarized, dracula, gruvbox-dark, nord, one-dark, catppuccin-mocha, tokyo-night, kanagawa) | xterm |
| `terminal_font` | família de fonte do terminal; `null` = padrão do tema | `null` |
| `font_size` | 9–22 | 13 |
| `app_font_size` | 12–20 | 16 |
| `sidebar_width` | 180–520 | 260 |
| `inspector` | `nenhum`/`notificacoes`/`git` | `nenhum` |
| `inspector_width` | 240–720 | 320 |
| `file_manager` | comando; `null` = `xdg-open` | `null` |
| `default_path` | diretório do shell sem worktree | `null` |
| `show_fps` | `true`/`false` | `false` |
| `resumeSessions` | reabre o agente com o comando do `OSC 3008` | `true` |
| `automatedActionPolicy` | `cliOnly`/`never`/`always` | `cliOnly` |
| `agentPresenceBadgesEnabled` | marca/ponto de agente na sidebar e na aba | `true` |
| `inAppNotificationsEnabled` | coleta notificação in-app | `true` |
| `muteNotificationsForActiveSurface` | silencia a superfície focada e visível | `true` |
| `richAgentNotificationsEnabled` | aceita o notify rico do `OSC 3008` | `true` |
| `notificationRetentionLimit` | 100/200/500/1000/0 (ilimitado) | 200 |
| `systemNotificationsEnabled` | notificação via `org.freedesktop.Notifications` | `true` |
| `notificationSoundEnabled` | som junto da notificação | `false` |
| `doNotDisturb` | silencia notificação de desktop e som | `false` |
| `copyLocalFilesEnabled` | copia arquivos locais ignorados para worktree nova | `true` |
| `defaultAgent` | agente preferido para abrir/prompt; `null` = primeiro instalado | `null` |
| `autoArchiveDays` | 0/7/14/30/60 dias sem commit para arquivar worktree | `0` |
| `autoArchiveMerged` | arquiva worktree com branch já integrada na padrão | `false` |
| `autoPruneDays` | 0/30/60/90 dias para pedir confirmação de apagar arquivada | `0` |
| `trayEnabled` | tray StatusNotifierItem | `false` |
| `showTokenUsage` | chip de tokens/contexto na barra de status | `false` |
| `shortcut.<nome>` | chord (`ctrl-alt-t`, …) por atalho de `keymap::Shortcut::ALL` | ver `02` §9.2 |

**Não existem** neste arquivo: aparência de cromo, canal de update, analytics/crash, forge,
estratégia de merge, política de fechar aba, atalho global, tema sincronizado com o Ghostty,
transparência do terminal, `hoverFocusMode`. Tudo isso ficou fora do escopo.

### 2.2 Configuração por repositório

**Não existe.** O app não lê `<repo>/arapua.json` nem `repos.json`. O que é por repositório está
nos arquivos de escopo: scripts em `<repo>/.arapua/scripts.json` (§1.2) e conta do GitHub em
`github.json` (§1.1).

### 2.3 `state.json` — layouts e abas

O layout gravado é **o tipo do domínio** (`core_state::Layout`), serializado por serde: nada de
formato paralelo. Documento (`crates/persistence/src/estado.rs`):

```json
{
  "schemaVersion": 2,
  "bootId": "…",
  "selectedWorktree": "/caminho/da/worktree",
  "root": { "layout": { … }, "focused": 3 },
  "worktrees": {
    "/caminho/da/worktree": {
      "layout": {
        "pane": { "id": 1, "tabs": [
          { "id": 2,
            "title": "terminal 1",
            "cwd": "/caminho/onde/o/shell/estava",
            "retomada": { "agente": "pi", "comando": "pi --session 01a2" },
            "agents": [ { "…": "presença por agente" } ] }
        ], "selected": 2 },
        "split": { "axis": "horizontal", "ratio": 0.5,
                   "first": { … }, "second": { … } }
      },
      "focused": 1
    }
  }
}
```

- `schemaVersion` maior que o conhecido deixa o arquivo **somente leitura** (aviso, nada é
  regravado).
- `bootId` (id do boot do kernel) invalida presença de outro boot: o kernel recicla pids e o sweep
  de `/proc` responderia por processos alheios.
- `title` é o último título conhecido (`OSC 2` ou `terminal N`); não existe título "custom".
- `cwd` vem do `OSC 7` e `retomada` do `OSC 3008`; é o que faz a aba voltar no diretório certo e a
  conversa do agente voltar **depois de um reboot** (o processo não volta: sessão é processo).
- Registro sem `pid` é descartado na volta (sem pid não há sweep, e o badge ficaria fantasma).

## 3. Identificadores (contrato público)

| Tipo | Formato | Exemplos |
|---|---|---|
| `RepoId`, `WorktreeId`, `TabId`, `PaneId` | `u64` opaco, **do processo** (newtype) | `7`, `42` |
| `WorktreeId` na CLI | id numérico, ou o caminho quando o alvo é worktree | `arapua tab new --worktree /tmp/api` |
| Chave de persistência | **caminho absoluto** (worktree e repositório) | `/home/ana/api`, `/home/ana/api/.worktrees/x` |
| `Script.id` | string curta escolhida pelo usuário (`run`, `build`, …) | `run` |

Não há UUID: id de domínio nasce no `update`, não é gravado e muda a cada execução. O que é
contrato público entre execuções — `routes.json`, `state.json`, `ARAPUA_*` das sessões — usa o
**caminho**, percent-encoded quando vai para env, CLI ou deeplink.

## 4. Variáveis de ambiente

### 4.1 Exportadas para cada sessão de terminal

(`crates/arapua/src/app/controle.rs::ambiente_da_sessao`)

| Variável | Conteúdo |
|---|---|
| `ARAPUA_TAB_ID` | id da aba |
| `ARAPUA_SURFACE_ID` | id da superfície — também o **gate** de emissão de OSC de presença |
| `ARAPUA_REPO_ID` | caminho da raiz do repositório, percent-encoded |
| `ARAPUA_WORKTREE_ID` | caminho da worktree, percent-encoded |
| `ARAPUA_WORKTREE_PATH` | caminho da worktree |
| `ARAPUA_ROOT_PATH` | caminho da raiz do repositório |
| `ARAPUA_SOCKET_PATH` | caminho do socket do app, quando o servidor subiu |
| `ARAPUA_CLI_PATH` | caminho do binário (é o próprio app: janela e CLI) |
| `TERM_PROGRAM` / `TERM_PROGRAM_VERSION` | `ghostty` + versão do emulador (é o que faz TUI usar kitty gráfico) |
| `GH_TOKEN`, `GIT_AUTHOR_*`, `GIT_COMMITTER_*` | só quando o repositório tem conta do GitHub fixada (`07`) |

### 4.2 Exportadas para scripts

(`Root::spawn_script`) as mesmas de 4.1, mais:

| Variável | Conteúdo |
|---|---|
| `ARAPUA_SCRIPT_ID` | id do script |
| `ARAPUA_SCRIPT_NAME` | nome exibido |
| `ARAPUA_SCRIPT_KIND` | `setup`/`run`/`test`/`lint`/`format`/`deploy`/`custom` |
| `ARAPUA_SCRIPT_SCOPE` | `repo`/`global` |

**Não existem**: `ARAPUA_BLOCKING_SCRIPT`, `ARAPUA_FILE_PATH`, `ARAPUA_EXIT`,
`ARAPUA_SHELL_PATH`, `ARAPUA_LOG_ACTIONS`.

### 4.3 Lidas do ambiente

`XDG_CONFIG_HOME` e `XDG_STATE_HOME` (só quando absolutos), `XDG_RUNTIME_DIR` (socket do app e
fallback do diretório de sockets do `zmx`), `ZMX_DIR`, `SHELL`, `HOME`, `PATH`, `ARAPUA_ZMX`
(binário do empacotamento), `ARAPUA_HIBERNATE_MS` e as `ARAPUA_UI_DEMO_*`/`ARAPUA_REPO`/
`ARAPUA_PROFILE` de desenvolvimento.

### 4.4 Variáveis que o app **impõe** na sessão

| Variável | Por quê |
|---|---|
| `TERM_PROGRAM`/`TERM_PROGRAM_VERSION` | identifica o emulador; sem isso TUI não usa kitty gráfico |
| `GH_TOKEN` + `GIT_AUTHOR_*`/`GIT_COMMITTER_*` | a conta do GitHub do projeto segue por env, não por `gh auth switch` (que é global) |

O diretório de sockets do `zmx` **não** é imposto: ele sai de `ZMX_DIR` → `XDG_RUNTIME_DIR/zmx` →
o que o daemon relatar, na ordem (`sessions::socket_dir`).

## 5. Regras de robustez

Cada regra abaixo está no código — não é intenção:

1. **Decode tolerante por campo** (`serde(default)` por campo e `deserialize_with` para registro
   ruim): um valor inválido derruba o campo, não o arquivo.
2. **Arquivo ilegível ≠ arquivo ausente**: serve o valor inicial, avisa e **não grava por cima**
   (`Leitura::Ilegivel`).
3. **Arquivo corrompido é rotacionado** para `<nome>.corrupt` (`.corrupt.1`, `.corrupt.2`…)
   preservando os bytes, antes de cair no default.
4. **Escrita atômica e à prova de symlink**: temporário + `sync_all` + rename + `sync_all` do
   diretório, resolvendo o destino real antes (dotfiles com symlink continuam symlink).
5. **Versão de schema**: `schemaVersion` maior que a conhecida deixa o `state.json` **somente
   leitura** — a UI funciona e nada é regravado.
6. **Registro ruim é derrubado, não o arquivo**: layout que não decodifica, worktree com caminho
   duplicado e registro sem `pid` são descartados (com aviso), e o blob é reescrito sem eles.
7. **Aba hibernada não apaga o snapshot**: o layout é parte do estado do domínio, então o que está
   gravado continua; hibernar mexe no terminal vivo, não no `state.json`.
8. **Layout de worktree ausente no boot é descartado.** A restauração só espera as worktrees que o
   `git worktree list` devolveu; o que sobra é descartado no fim do boot (`concluir_restauracao`),
   senão ficaria pendente para sempre e impediria reatar/colher sessões.

Não há migrações de dados: o único legado (`~/.arapua`) nunca foi lido por este app.

## 6. Migrações

**Não existem.** O app nasceu em XDG (`$XDG_CONFIG_HOME/arapua`,
`$XDG_STATE_HOME/arapua`) e o `state.json` já é `schemaVersion: 2` desde a primeira gravação. A
tabela histórica que este documento trazia era migração do produto de referência (blob de sidebar,
layouts v1→v2, IDs por path) e não se aplica.

## 7. Ciclo de vida de persistência

| Evento | O que é gravado |
|---|---|
| Mutação de layout, título, cwd, `retomada`, presença de agente | `state.json` inteiro, com **debounce de 300 ms e teto de 2 s** (`SAVE_DEBOUNCE`/`SAVE_MAX_DELAY`); o arquivo todo, não um registro |
| Abertura/fechamento de repositório | `routes.json` na hora |
| Colapso de projeto na sidebar | `routes.json` 5 s depois do clique (flush no `Drop`) |
| Largura da sidebar/inspetor | `config.json` 5 s depois do arrasto (flush no `Drop`) |
| Toda preferência da tela de Configurações | `config.json` na hora |
| Escolha da conta do GitHub | `github.json` na hora; recência da palette em `palette.json` com debounce de 2 s |
| Ao sair | **flush síncrono**: largura da sidebar e do inspetor, `routes.json` e (se sujo) `state.json` |
| Ao abrir | `state.json` → layout raiz restaurado na hora, os das worktrees quando o git responde → fim do boot: pendentes órfãos descartados, sessões órfãs encerradas numa thread → cada aba reata a sessão → sweep de liveness só do mesmo `bootId` |
