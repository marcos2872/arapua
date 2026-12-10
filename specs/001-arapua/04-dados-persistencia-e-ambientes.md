# 04 — Dados, persistência e ambientes

O app separa **três categorias** de estado persistido, e essa separação é deliberada:

| Categoria | Onde vive | Por quê |
|---|---|---|
| **Configuração do usuário** (editável fora do app) | `$XDG_CONFIG_HOME/arapua/*.json` e `<repo>/arapua.json` | versionável, sincronizável, diff-ável |
| **Curadoria de UI** (estado interno) | armazenamento de preferências do app (no macOS, `UserDefaults`) | interno, não é para editar à mão |
| **Sessões do terminal** | processo `zmx` (fora do app) | sobrevive ao app |

> **Estado no clone (fase 4)**: `config.json` e `routes.json` em `$XDG_CONFIG_HOME/arapua`,
> `state.json` em `$XDG_STATE_HOME/arapua` com `schemaVersion: 2` e a árvore de layout como tipo do
> domínio (`crates/persistence/src/estado.rs`, plano em [fase-4-plano.md](fase-4-plano.md)).
> `repos.json`, curadoria de sidebar e env `ARAPUA_*` das sessões ainda não existem. `agents.json`
> já é gravado pelo instalador (`arapua agents`), que também escreve o script do hook em
> `$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh`.

## 1. Layout de arquivos

### 1.1 Configuração (XDG)

Raiz: `$XDG_CONFIG_HOME/arapua` quando `XDG_CONFIG_HOME` for absoluto; senão
`~/.config/arapua`.

| Arquivo | Conteúdo | Escrito por |
|---|---|---|
| `config.json` | `GlobalSettings` **cru** (sem wrapper) | o app |
| `routes.json` | `{ "local": ["/path/..."], "remote": ["user@host:22/srv/x"], "expanded": ["/path/..."] }` — `expanded` são os repositórios **descolapsados** na sidebar | o app (lista na hora; colapso com debounce de 5 s e flush na saída) |
| `repos.json` | `{ "<repo-id>": RepositorySettings }` — fallback para repos sem `arapua.json` (notadamente remotos) | o app |
| `agents.json` | `{ "agents": [ { "agent": "claude", "path": null }, … ] }` — integrações instaladas (padrão ou pasta custom) | o app |
| `scripts.json` | `{ "scripts": [ { "id": "run", "nome": "build", "tipo": "run", "comando": "cargo build" }, … ] }` — scripts **globais** (`03` §4.1) | usuário (o app só cria o exemplo) |
| `palette.json` | `{ "recent": ["dividir-direita", …] }` — recência da command palette, teto de 40 | o app (debounce de 2 s) |
| `github.json` | `{ "contas": { "/path/do/repo": "login-do-gh" } }` — conta do GitHub por repositório (`07`); só o login, nunca o token | o app (ao escolher a conta) |
| `config.ghostty` | config do Ghostty específica do arapua (opcional, criada pelo usuário) | usuário (o app abre) |
| `.relocated` | marcador de que a migração de `~/.arapua` foi concluída | migrador |

No `$XDG_RUNTIME_DIR/arapua` (tmpfs, morre com o login) ficam o socket de controle
`pid-<pid>` (`05` §7) e a trava `instancia.lock`: **uma janela por usuário**, porque duas
instâncias dividem o `state.json` (last-writer-wins) e as sessões `app-<aba>` (o reap de uma
mataria as da outra). Trava de pid morto é assumida pelo próximo boot.

### 1.2 Por repositório

`<raiz-do-repo>/.arapua/scripts.json` — scripts **do repositório** (`03` §4.1), no lugar do
`arapua.json` da visão completa: é o arquivo que a fase 7 entregou, versionável junto do código. O
repo sobrepõe o global de mesmo `id`; arquivo ausente é "não configurado" (não é lista vazia).

`<raiz-do-repo>/arapua.json` — `RepositorySettings` (open action, base ref,
flags de cópia, forge, estratégia de merge). É a config que o usuário pode commitar.

`<raiz-do-repo>/arapuaignore` — filtro de exclusão **da cópia de arquivos na criação de
worktree** (não é lista de arquivos escondidos do inspetor; o inspetor mostra tudo menos
`.git`). Formato `.gitignore`. Três camadas, da menos para a mais específica, fundidas
nessa ordem (última vence):

| Camada | Caminho | Quem escreve |
|---|---|---|
| Global | `<config-base>/arapuaignore` | usuário |
| Base do repositório | `<base-dir-dos-worktrees>/arapuaignore` | usuário |
| Commitada | `<base-ref>:arapuaignore` (lida por `git show`) | usuário, versionada |

Regras: camadas vazias ou só com comentários são ignoradas; se **nenhuma** camada tiver
um padrão efetivo, o filtro é “ausente” e a cópia volta ao caminho sem filtro; se
**alguma** camada existir e não puder ser lida, a cópia filtrada **não acontece** (copiar
nada é preferível a vazar arquivo excluído) e o app avisa.

### 1.3 Legado e diretórios de trabalho

| Caminho | Papel |
|---|---|
| `~/.arapua/repos/<nome-do-repo>/<branch>/` | **diretório base padrão** onde os worktrees são criados |
| `~/.arapua/.backup/` | snapshot dos arquivos legados antes da migração |
| `~/.arapua/settings.json` | legado (lido uma vez pela migração) |
| `~/.arapua/sidebar.json` | legado (lido uma vez) |
| `~/.arapua/layouts.json` | legado (lido uma vez) |
| `~/.arapua/ghostty.config` | legado (lido uma vez) |

Observação: o diretório de trabalho dos worktrees continua em `~/.arapua/repos`
mesmo depois de a configuração ir para XDG. Não é um lugar de config.

### 1.4 Estado de UI (preferências)

Persistido no suite de preferências do app. Chaves (agrupadas por natureza):

**Curadoria da sidebar (blob)**
- `sidebarState` → `{ schemaVersion, sections: { <repoID>: { collapsed, buckets: {
  pinned|unpinned|archived: { items: { <worktreeID>: { archivedAt?, … } } } }, title?,
  color? } }, focusedWorktreeID? }`
  - `BucketID`: `pinned` | `unpinned` | `archived`
  - `archivedAt` só existe no bucket `archived`
- `sidebarState.corrupt` → bytes preservados quando o blob não decodifica

**Layouts de terminal (blob)**
- blob de layouts v2 (ver § 2.3), escrito incrementalmente

**Flags e preferências de view**
```
sidebarGroupPinnedRows         sidebarGroupActiveRows
sidebarNestWorktreesByBranch   sidebarSectionSort
worktreeRowHideSubtitleOnMatch
repositoryOrderIDs             worktreeOrderByRepository
archivedWorktreeIDs            archivedWorktreeDates
lastFocusedWorktreeID
commandPaletteItemRecency
codingAgentsSetupCardDismissedAt
fileExplorerBetaOnboardingDismissedAt
layoutModesOnboardingDismissedAt
lastCloneLocationPath
```

O colapso dos projetos da sidebar **não** está nesta lista: o padrão é colapsado e o que se grava
é o conjunto dos que ficaram **abertos**, em `routes.json` (`expanded`, §1.1). Guardar os
colapsados (`sidebarCollapsedRepositoryIDs`) faria a chave nascer cheia no padrão de fábrica (tudo
colapsado = todos os ids) e crescer com repositório fechado.

> No Linux, o equivalente natural é um `state.json` único em
> `$XDG_STATE_HOME/arapua/` (ou dconf). Recomendação: **um arquivo JSON único**, para
> que o clone tenha apenas 2 lugares (config + estado).

## 2. Esquemas

### 2.1 `config.json` — GlobalSettings

Campos agrupados por assunto (todos com default; ausência = default):

| Grupo | Campos |
|---|---|
| Aparência | `appearanceMode` (`system`/`light`/`dark`), `chromeTextSize` (`standard`/`large`/`extraLarge`), `appVisibility` (`dock`/`menuBar`/`dockAndMenuBar`) |
| Editor | `defaultEditorID` (`automatic` ou id de um editor) |
| Updates | `updateChannel` (`stable`/`beta`), `updatesAutomaticallyCheckForUpdates`, `updatesAutomaticallyDownloadUpdates` |
| Notificações | `inAppNotificationsEnabled`, `systemNotificationsEnabled`, `notificationSound`, `muteNotificationsForActiveSurface`, `moveNotifiedWorktreeToTop`, `notificationRetentionLimit`, `notificationScope`, `notificationsGroupedByWorktree`, `notificationsUnreadOnly`, `richAgentNotificationsEnabled` |
| Privacidade | `analyticsEnabled`, `crashReportsEnabled` |
| Forges | `githubIntegrationEnabled`, `forgeEnabledByID: { "<id>": Bool }` |
| Worktrees | `deleteBranchOnDeleteWorktree`, `mergedWorktreeAction` (`ignore`/`archive`/`delete`), `promptForWorktreeCreation`, `fetchOriginBeforeWorktreeCreation`, `defaultWorktreeBaseDirectoryPath`, `copyIgnoredOnWorktreeCreate`, `copyUntrackedOnWorktreeCreate`, `autoDeleteArchivedWorktreesAfterDays` (`null`/1/3/7/14/30), `automaticRepositoryRefreshEnabled` |
| PR | `pullRequestMergeStrategy` (`merge`/`squash`/`rebase`) |
| Terminal | `terminalThemeSyncEnabled`, `terminalBackgroundTransparencyEnabled` (tri-estado: null = default do SO), `ghosttyUserConfigMode` (`mergeAfterDefault`/`exclusive`), `terminalHibernationEnabled`, `terminateSessionsOnQuit`, `remoteSessionPersistenceEnabled`, `hoverFocusMode` (`never`/`terminals`) |
| Agentes | `agentPresenceBadgesEnabled` |
| Ações | `automatedActionPolicy` (`cliOnly`/`never`/`always`) |
| Fechar/sair | `confirmQuitMode` (`auto`/`always`/`never`), `confirmCloseTab` (`busy`/`always`/`never`), `confirmCloseSurface` (legado) |
| Atalhos | `shortcutOverrides: { "<shortcutID>": { key, modifiers, enabled } }`, `globalToggleVisibilityHotkey` |
| Scripts | `globalScripts: [ScriptDefinition]`, `openFileScript` |

### 2.2 `RepositorySettings` (`arapua.json` / `repos.json`)

```
setupScript: string        archiveScript: string     deleteScript: string
openFileScript: string     scripts: [ScriptDefinition]
runScript: string          ← legado, derivado do 1º script kind=run (só encode)
openActionID: string       ← "automatic" ou id do editor
worktreeBaseRef: string?
worktreeBaseDirectoryPath: string?
copyIgnoredOnWorktreeCreate: bool?       ← null = herda global
copyUntrackedOnWorktreeCreate: bool?
pullRequestMergeStrategy: string?
mergedWorktreeAction: string?
forgeID: string?           ← "none" desliga forge no repo
```

`ScriptDefinition`:
```
{ id: uuid, kind: "run"|"test"|"deploy"|"lint"|"format"|"custom",
  name: string, command: string,
  systemImage: string?, tintColor: "red"|…|"#RRGGBB"? }
```

### 2.3 Layouts de terminal

```
{
  schemaVersion: 2,
  worktrees: {
    "<worktreeID>": {
      panes: [ {
        id: uuid,
        tabs: [ {
          id: uuid,
          title: string,                  // reportado/gerado no momento do save
          customTitle: string?,
          icon: string?,
          tintColor: "…"?,
          content: { kind: "terminal", terminal: { workingDirectory: string?,
                                                   launch: { bypassZmx: bool }? } }
        } ],
        selectedTabID: uuid?
      } ],
      tree: <árvore binária: {leaf: paneID} | {split: {direction, ratio, left, right}}>,
      focusedPaneID: uuid?
    }
  }
}
```

Cada superfície persistida também pode carregar `agents: [ {agent, pids, activity,
source} ]` — capturado no quit para que os badges sobrevivam ao relançamento (os agentes
só emitem `session_start` uma vez por processo). O documento leva `bootId` (id do boot do kernel em
que foi gravado): presença de **outro** boot é descartada na restauração, porque o kernel recicla
os pids e o sweep de liveness (`/proc/<pid>`) passaria a responder por processos alheios — o badge
ficaria fantasma até aquele pid morrer.

Duas chaves da aba sobrevivem a um **reboot** (`03` §5.2): `cwd` (último `OSC 7`, o
diretório onde o shell reabre) e `retomada: { agente, comando }` (o comando que o hook do
agente reportou, ex.: `pi --session <id>`). O processo morre com a máquina; a aba volta com
o diretório e, quando há retomada, com a conversa do agente.

Casos de borda que o formato precisa suportar:

- worktree sem painéis (layout vazio) é válido → registro apagado;
- conteúdo hibernado mantém o snapshot anterior (não sobrescreve com vazio);
- `frozenGrid` opcional guarda o grid congelado para restaurar antes do primeiro frame.

### 2.4 `agents.json`

```
{ "agents": [ { "agent": "claude", "path": null }, { "agent": "pi", "path": "/custom/dir" } ] }
```
Registros individuais ilegíveis são descartados sem derrubar o arquivo todo.

## 3. Identificadores (contrato público)

| Tipo | Formato | Exemplos |
|---|---|---|
| `Repository.ID` | caminho absoluto (local) ou `<user@host:port><path>` (remoto) | `/home/ana/api`, `ana@box:22/srv/api` |
| `Worktree.ID` | caminho do working dir; remoto prefixado pelo host | `/home/ana/api/.worktrees/x`, `ana@box:22/srv/api/.w/x` |
| ID de pasta sintética | igual ao `Repository.ID` | `/home/ana/notes` |
| `Tab.ID`, `Pane.ID`, `Surface.ID` | UUID | — |
| `ScriptDefinition.id` | UUID | — |

Os IDs de repositório/worktree **aparecem na CLI, nos deeplinks e nas variáveis de
ambiente**, então são contrato público (e sofrem URL-encoding nos deeplinks).

## 4. Variáveis de ambiente

### 4.1 Exportadas para cada sessão de terminal

| Variável | Conteúdo |
|---|---|
| `ARAPUA_REPO_ID` | ID do repositório (deprecado, mas presente) |
| `ARAPUA_WORKTREE_ID` | ID do worktree |
| `ARAPUA_TAB_ID` | ID da aba |
| `ARAPUA_SURFACE_ID` | ID da superfície — também o **gate** de emissão de OSC de presença |
| `ARAPUA_WORKTREE_PATH` | caminho do working dir |
| `ARAPUA_ROOT_PATH` | caminho da raiz do repositório |
| `ARAPUA_SOCKET_PATH` | caminho do socket do app (usado pelos hooks; deprecado para usuários) |

### 4.2 Exportadas para scripts

| Variável | Conteúdo |
|---|---|
| `ARAPUA_SCRIPT_ID` | UUID do script |
| `ARAPUA_SCRIPT_KIND` | `run`/`test`/… |
| `ARAPUA_SCRIPT_SCOPE` | `repo`/`global` |
| `ARAPUA_BLOCKING_SCRIPT` | `1` quando é setup/archive/delete |
| `ARAPUA_FILE_PATH` | caminho do arquivo (open-file script) |
| `ARAPUA_EXIT` | exit code, quando aplicável |
| `ARAPUA_SHELL_PATH`, `ARAPUA_SHELL_PATH_FILE` | shell detectado / arquivo |
| `ARAPUA_CLI_PATH` | caminho do binário do CLI |
| `ARAPUA_LOG_ACTIONS` | liga log detalhado de dispatch |

### 4.3 Lidas do ambiente

`XDG_CONFIG_HOME` (resolução da config, só quando absoluto), `XDG_RUNTIME_DIR`
(fallback do diretório de sockets do `zmx`), `ZMX_DIR` (quando o usuário define), `HOME`,
`PATH` do login shell.

### 4.4 Variáveis que o app **impõe** na sessão

Não são sugestões — o app sobrescreve o que o shell do usuário tentar exportar:

| Variável | Por quê |
|---|---|
| `ZMX_DIR` | prende a sessão ao mesmo diretório de sockets que o *probe* de caminho validou; se o `.zshrc` reexportar outro valor, o socket estoura `sun_path` e o attach falha |
| `PATH` | prefixa o diretório do CLI empacotado, para que `arapua` dentro do terminal resolva o CLI, e não o binário do app — **neste clone não há o que prefixar**: o binário do app é o CLI (fase 5) |

Os IDs (`ARAPUA_REPO_ID`, `ARAPUA_WORKTREE_ID`) vão **percent-encoded** (conjunto
`urlPathAllowed` menos `/`), porque podem carregar caminho com espaço/acento e são o
mesmo valor que aparece no CLI e nos deeplinks. `ARAPUA_SOCKET_PATH` só é exportado
quando o socket do app existe.

## 5. Regras de robustez (copiar no clone)

1. **Decode tolerante por campo.** Um valor inválido (`tintColor` desconhecido, enum
   renomeado) derruba *aquele campo*, nunca o registro nem o arquivo.
2. **Arquivo ilegível ≠ arquivo ausente.** Se um arquivo existe mas não pode ser lido,
   o app serve o valor inicial, **não grava defaults por cima** e tenta de novo no
   próximo launch (flag "degraded").
3. **Arquivo corrompido é rotacionado** para `*.corrupt`-style antes de cair no default,
   preservando os bytes.
4. **Blob ilegível é preservado** (`sidebarState.corrupt`) antes de resetar.
5. **Escrita atômica**, preservando symlinks (se o usuário mantém a config num dotfiles
   com symlink, a escrita não quebra o link).
6. **Migração idempotente e retomável**: um marcador (`.relocated`) só é gravado ao fim;
   uma execução interrompida é refeita, não confundida com concluída.
7. **Versão de schema** explícita (`schemaVersion`), com recusa a interpretar versão
   futura (preserva o arquivo). No original, layouts escritos por uma versão mais nova
   são **servidos em modo somente-leitura**: a UI funciona, mas nada é gravado de volta
   (evita que uma versão antiga degrade o arquivo de uma nova).
8. **Registro ruim é derrubado, não o arquivo.** Ao carregar layouts: entrada sem
   `id`, id de painel/aba colidindo com outro worktree, worktree com caminho duplicado e
   registro que não decodifica são descartados e logados; o blob é reescrito sem eles.
9. **Aba hibernada não apaga o snapshot.** Persistir um layout com conteúdo ainda não
   hidratado mantém o registro anterior em vez de gravar vazio.
10. **Escrita com `fsync`.** Temporário + `sync_all` do arquivo + rename + `sync_all` do
   diretório: sem isso uma queda de energia depois do rename deixa o arquivo renomeado e vazio.
11. **Layout de worktree ausente no boot é descartado.** A restauração só espera as worktrees que
   o `git worktree list` devolveu; o que sobrou não volta (a worktree não está no disco) e é
   descartado no fim do boot — antes ficava pendente para sempre e impedia reatar/colher sessões.

## 6. Migrações existentes (mapa histórico)

| Migração | O que fez |
|---|---|
| Relocação `~/.arapua` → XDG | split de `settings.json` em `config.json` + `routes.json` + `repos.json`, pins dobrados na sidebar, backup dos arquivos antigos |
| Sidebar → blob + v2 | moveu pin/ordem/arquivamento para `sidebarState`, com `schemaVersion` |
| Layouts v1 → v2 | layout plano por aba → topologia de painéis (árvore + panes + abas) |
| IDs por path | re-chaveou repos, worktrees, settings e layouts quando o formato de ID mudou (gh-764) |
| Settings por chave → por repo | `openActionID` etc. migrados de globais para por-repositório |
| Campos renomeados | `notificationSoundEnabled` → `notificationSound`; `allowArbitraryDeeplinkInput` → `automatedActionPolicy`; `automaticallyArchiveMergedWorktrees` → `mergedWorktreeAction`; `confirmBeforeQuit` → `confirmQuitMode`; `runScript` → `scripts[]` |

Para o clone: os **defaults** e o significado semântico dos campos acima valem a pena ser
copiados; as migrações, não (não há legado a migrar num produto novo).

## 7. Ciclo de vida de persistência

| Evento | O que é gravado |
|---|---|
| Qualquer mutação de settings | o slice afetado (debounce por arquivo) |
| Mutação de curadoria da sidebar | blob `sidebarState` |
| Mutação de layout | **incremental**: só o registro do worktree alterado |
| Ao trocar de worktree | zoom de fonte da superfície focada |
| Ao sair | **flush síncrono** de todos os layouts + agentes por superfície + zoom |
| Ao abrir | layout → restaura painéis/abas → fim do boot: layouts órfãos descartados, sessões órfãs encerradas (fora da thread de UI) → cada superfície reata a sessão → verifica liveness dos agentes (só do mesmo `bootId`) |
