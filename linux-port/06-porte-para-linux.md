# 06 — Porte para Linux: stack, decisões, riscos e fases

Este documento assume o objetivo declarado: **reimplementar do zero, sem reusar código
Swift**. Ele não tenta "traduzir" o app; ele separa o que é *produto* (copiar conceito),
o que é *processo externo* (reaproveitar binário) e o que é *plataforma* (substituir).

---

## 1. A decisão que define o resto: onde o terminal roda

O app original embute o núcleo do Ghostty (`libghostty`) numa view nativa do macOS.
No Linux, existem três caminhos:

| Caminho | Como fica | Prós | Contras |
|---|---|---|---|
| **A. Embutir `libghostty` numa app GTK4 própria** (recomendado) | Um app novo, GTK4/libadwaita, com uma `GtkGLArea` renderizando a superfície do Ghostty e o app cuidando de abas/splits/sidebar | Controle total da UX; usa o mesmo emulador maduro; Ghostty já faz exatamente isso no Linux (seu apprt GTK), então há precedente de código | Precisa da API de superfície do libghostty (em evolução) e de trabalho de IME/foco/scroll |
| **B. Partir do app Ghostty (Linux) e adicionar as camadas de produto** | Fork do apprt GTK + abas/splits existentes; adiciona worktrees, sidebar, presença, CLI | Reaproveita o que é mais difícil (render + IME + config + keybinds + temas) e já tem abas/splits | Acoplamento ao upstream; conflitos de merge; o "produto" fica dentro de um app que tem outra proposta |
| **C. Emulador próprio ou widget de terceiros** | Usar VTE (GTK) ou similar | Simples de integrar | Perde performance e fidelidade de escape sequences; VTE não é um emulador moderno equivalente |

**Recomendação:** A como alvo final, B como protótipo de risco (descobrir em duas semanas
o que dói em IME/foco/render antes de comprometer a arquitetura). Não escolha C: o valor
do produto depende de um terminal muito bom.

> Verificação necessária antes da fase 0: qual é o estado atual da API pública de
> `libghostty` para embutir (criação de superfície, callbacks de evento, input). A
> implementação de referência já a embute numa camada própria (`GhosttyKit`), o que mostra
> que a API é suficiente, mas ela muda com frequência. Fixe uma versão.

---

## 2. Matriz de substituição de plataforma

| Necessidade | macOS (original) | Linux (equivalente) |
|---|---|---|
| Janela / app | SwiftUI `App`, `NSWindow` | `GtkApplication` + `AdwApplicationWindow` |
| Layout 3 colunas | `NavigationSplitView` | `AdwNavigationSplitView` (ou `GtkPaned` + `AdwOverlaySplitView`) |
| Lista da sidebar | `List(.sidebar)` + seções | `GtkListBox`/`GtkColumnView` com `AdwPreferencesGroup`; ou `GtkListView` + `GtkSelectionModel` |
| Toolbar | `NSToolbar` | `AdwHeaderBar` + `GtkMenuButton`/`GtkBox` |
| Menus do app | `CommandMenu`/`CommandGroup` (NSMenu) | `GtkPopoverMenuBar` + `GMenu`/`GAction` |
| Ícone na bandeja | `MenuBarExtra` | **StatusNotifierItem** (via libayatana-appindicator ou D-Bus direto). No GNOME puro exige extensão AppIndicator — trate como "melhor esforço" |
| Abrir editor/arquivo | `NSWorkspace` + LaunchServices | `GIO AppInfo`/`gtk_show_uri`/`xdg-open`; enumerar editores por **desktop entries** (`/usr/share/applications`, `~/.local/share/applications`) + CLIs conhecidos |
| Preferências de UI | `UserDefaults` | **recomendado: um `state.json`** em `$XDG_STATE_HOME/agterm/`; alternativa dconf/GSettings (pior para testar e para empacotar) |
| Segredos (licença) | Keychain | libsecret (`org.freedesktop.secrets`) ou arquivo com `0600` |
| Updater | Sparkle + appcast | Flatpak/AppImage, ou feed JSON assinado próprio |
| Hotkey global | Carbon `RegisterEventHotKey` | Portal `GlobalShortcuts` (Wayland) / `XGrabKey` (X11); sempre com fallback via keybinding do compositor |
| Log | `os.Logger` | journald (sd-journal) ou stderr estruturado |
| Crash/analytics | Sentry/PostHog SDKs | mesmos serviços têm SDK Linux |
| Ícones | SF Symbols | símbolos Adwaita/Breeze + SVGs próprios para marcas (agentes, forges, git) |
| Tipografia escalável | Dynamic Type + fator próprio | `GtkSettings:gtk-font-name` + CSS com `rem`/escala; mantenha o fator próprio de 1.0/1.15/1.30 |
| Cores de sistema | `NSColor` semânticas | `AdwStyleManager` + variáveis CSS do libadwaita; **nunca** hex fixo fora dos temas do terminal |
| Acessibilidade | `NSAccessibility` | AT-SPI2 (`GtkAccessible`) |
| Drag & drop de abas | `NSPasteboard` + `UTType` privado | `GdkClipboard` com MIME próprio (`application/x-agterm-tab`) |
| Watcher de arquivos | `DispatchSource`/FSEvents | inotify (`gio` `GFileMonitor`), com debounce |
| Processos | `Process` | `GSubprocess` (ou `std::process`) com login shell |
| Estado assíncrono | Swift Concurrency + relógio injetado | tokio/async-std ou `GMainContext`; **relógio injetável** para testar debounces |
| Estado observável | TCA (`@ObservableState`, reducers, effects) | um store unidirecional próprio: `State` imutável + `Event` + `update()` puro + commands (`enum Command`) executados por um executor |

### 2.1 Sobre "não reusar código": o que ainda assim vale reaproveitar

Reaproveitar **processos** não é reaproveitar código do app:

- `zmx` — daemon de sessão (o produto depende dele; sem ele, a feature principal some).
- `git` / `gh` / `glab` — dependências de sistema, como no original.
- `libghostty` — biblioteca do Ghostty (produto diferente; é *a* escolha de terminal).
- Os dois arquivos de skill (`agterm-cli.md`, `agterm-deeplinks.md`) — podem ser
  reescritos, mas o *conteúdo* (contrato do CLI) deve ser preservado.

---

## 3. Modelagem de estado recomendada (equivalente ao TCA, sem o peso)

```
State  ──(Event)──►  update(state, event) -> (State, [Command])
                                   │
                                   └─► executor roda Command (I/O), devolve Event(s)
```

Regras que valem copiar porque são o que mantém o app previsível:

1. Toda mutação é um `Event` nomeado com payload.
2. `Command` é serializável e injetável (em teste, executor falso).
3. Nada de callback de I/O escrevendo direto no widget: sempre evento → estado → render.
4. Um "post-update" recalcula derivados declarados (estrutura da sidebar, cache de menu).
5. Observação por linha: cada linha da sidebar observa só o seu snapshot; mudança de
   badge não notifica as outras linhas.
6. Fronteiras de concorrência explícitas: I/O em pool, estado na thread da UI.

Se a stack for Rust: `enum Event` + `fn update(&mut State, Event) -> Vec<Command>`; render
por diff em `GtkListView` com `gio::ListStore` de snapshots. Se for Python (PyGObject):
o mesmo modelo, com `asyncio` para I/O. Se for C++/Qt: idem com `QAbstractItemModel`.

---

## 4. Componentes a construir (ordem de dependência)

```
core-state ─┬─ terminal-surface (libghostty)
            ├─ sessions (zmx)
            ├─ git-repo (git + worktrees)
            ├─ layout (split tree, tabs)
            └─ persistence (config + state + layouts)
                        │
        ┌───────────────┴───────────────┐
   ui-sidebar                      ui-detail (tabs/splits)
   ui-inspectors                   ui-palette
   ui-settings                     ui-menus/tray
                        │
                 agent-presence (OSC + hooks)
                        │
                 cli + socket + deeplinks
                        │
                 forge (gh/glab)
```

Cada nó deve ser testável **sem** a UI: o teste de "criar worktree" não abre janela.

---

## 5. Riscos (ordenados por probabilidade × dano)

| # | Risco | Por quê | Mitigação |
|---|---|---|---|
| 1 | **IME/texto composto na superfície** | GTK IM + superfície GL própria é o ponto mais frágil de qualquer terminal GTK | Fase 0 dedicada; testar CJK, acentos, dead keys, ditado; comparar com o apprt do Ghostty |
| 2 | **API do libghostty instável** | Em evolução | Fixar versão/vendorizar; isolar em UMA camada (`ghostty.rs`) com interface própria |
| 3 | **Restauração de sessão inconsistente** | Layout + zmx + liveness de agente + ordem de eventos | Um único caminho de "hidratar" com testes de propriedade (persistiu → restaurou → igual) |
| 4 | **Performance da sidebar** | N linhas × alta frequência de sinais | Snapshots por linha, list model com diff, throttle por frame |
| 5 | **Hotkey global no Wayland** | Portal varia por compositor | Feature opcional; documentar alternativa por keybinding do compositor |
| 6 | **Ícone de bandeja no GNOME** | Requer extensão | Não bloquear features nele; oferecer atalho/CLI como caminho principal |
| 7 | **`zmx` no host remoto** | Pode não existir | Detectar e degradar para sessão não persistente (como o original faz) |
| 8 | **Enumerar editores** | Não há LaunchServices | Lista conservadora + desktop entries + campo manual de comando |
| 9 | **Tema/cromagem seguindo o fundo do terminal** | Exige propagar `OSC 11` para o CSS | API interna de "tint da janela" dirigida por sinal (é um recurso pequeno e de grande efeito) |
| 10 | **Paridade do hook de agente** | O hook escreve no tty do agente, não em stdout, e usa só `ps`/`awk`/`base64`; um clone que imprime em stdout não acende badge nenhum | Testar cada instalador num agente real, por SSH inclusive; um teste de fumaça que verifica a sequência chegando na superfície |
| 11 | **Leitura passiva de sessão dormente** | Exige socket multiusuário no daemon de sessão, framing binário e scanner de OSC próprio; errar isso quebra notificação de aba hibernada | Implementar cedo (junto da fase 3), com teste de propriedade `watched == dormant` e teste de frames partidos |
| 12 | **Timing do carrinho de notificação** | O `OSC 9` segurado por 0,5 s existe para o notify rico ganhar a corrida; timing precisa de relógio injetado | Testes com relógio virtual; nunca `sleep` real |
| 13 | **Escopo exploding** | O original tem ~90k linhas | Seguir a matriz de paridade (§ 7) e cortar o que está marcado P2 |

---

## 6. Fases (com critério de aceite)

### Fase 0 — Terminal de pé (risco máximo primeiro)

Janela GTK4 com **uma** superfície libghostty; redimensionamento, scroll, seleção, copiar/
colar, IME, fontes, tema claro/escuro.
**Aceite:** rodar `vim`, `htop`, `less` e um agente de código; acentuação e CJK corretos;
resize sem artefatos.

### Fase 1 — Abas, splits e leak de produto

Tab strip por painel, árvore de splits, foco, zoom, resize, equalize, atalhos.
**Aceite:** `Ctrl+T`, `Ctrl+D`, foco por direção, fechar aba e painel; sem regressão de
render.

### Fase 2 — Repositórios e worktrees

Sidebar (seções, linhas, badges básicos), adicionar repo/pasta, listar worktrees, criar,
selecionar, deletar; persistência mínima (roots + sidebar).
**Aceite:** criar worktree por diálogo e por atalho; deletar com script opcional;
reiniciar o app e a sidebar estar igual.

### Fase 3 — Sessões persistentes

Integração `zmx`, snapshot de layout v2, flush no quit, restore no boot, **leitor passivo
por superfície dormente** (`05` § 2.3) e hibernação com janela de carência.
**Aceite:** rodar um `ssh` interativo, fechar o app, reabrir → mesma tela, mesmo
scrollback; e uma aba hibernada ainda atualiza título/notificação.

### Fase 4 — Controle externo

CLI (`open`, `worktree`, `tab`, `pane`, `repo`), socket, env vars nas sessões, handler de
`agterm://`.
**Aceite:** `agterm tab new` dentro de uma aba cria aba no worktree certo; deeplink de
fora do app funciona.

### Fase 5 — Agentes

OSC 7501 + OSC 3008; instaladores de hook para 2 agentes (Claude, Codex) primeiro;
badges na sidebar/aba; notificações in-app + retenção + jump-to-unread.
**Aceite:** badge alterna busy/awaiting/idle com uso real do agente; notificação chega e
clicar leva à superfície.

### Fase 6 — Conforto

Command palette, inspetores (arquivos, notificações, git), scripts (setup/archive/delete/
run/…), janela de ajustes, atalhos customizáveis.
**Aceite:** paridade com `02` § 9 nos atalhos principais; scripts rodando com as env vars.

### Fase 7 — Forges

`gh`/`glab`, PR por branch, checks, ações de merge.
**Aceite:** PR, checks e merge aparecem e funcionam.

### Fase 8 — Polimento

Hibernação, window mode, hotkey global, menu bar/tray, acessibilidade, i18n, empacotamento
(Flatpak? AUR? .deb+AppImage), updater.

---

## 7. Matriz de paridade (o que é P0/P1/P2)

| Área | P0 (sem isso não é o produto) | P1 (paridade real) | P2 (depois) |
|---|---|---|---|
| Terminal | superfície, scroll, seleção, copy/paste, resize, tema | busca, zoom de fonte, hibernação | window mode |
| Abas/splits | criar/fechar/selecionar, splits 2 direções, foco | resize, equalize, zoom, drag de aba, rename inline | split de largura total |
| Sidebar | seções repo, linhas, seleção, pin, arquivar | Active/Pinned hoisting, nesting por branch, sort, cores/títulos, multi-seleção | atalhos ⌃1..⌃9 |
| Worktrees | criar (prompt), deletar, selecionar, listar | copiar ignorados/untracked, base ref/upstream, progresso, arquivar + scripts, auto-delete, merged action | histórico voltar/avançar |
| Sessões | zmx + restore de layout | flush no quit, reaper, hibernate, **leitor passivo de dormente**, orçamento de socket | persistência remota |
| Scripts | setup + run | archive/delete bloqueantes, tipos, ícone/cor, globais, open-file | menu de scripts rico |
| Agentes | detecção por OSC 7501 | hooks instaláveis, badges, notificações ricas, liveness | 11 agentes, pastas custom, grade de capacidades |
| Notificações | in-app + badge | sistema, som, retenção, mute, jump-to-unread, carrinho OSC 9 × notify rico | mover notificado ao topo |
| CLI/deeplinks | `open`, `worktree`, `tab`, `pane` | resto do catálogo, query, ACK adiado | `settings` por seção |
| PR/forge | — | GitHub (estado + checks + merge) | GitLab, merge queue, copiar logs |
| Ajustes | tema/aparência, worktrees | todas as seções + atalhos | por repositório |
| Arquivos | árvore + abrir | stage/unstage, descartar, mover com conflito, paginação por pasta | cópia de caminho, criar arquivo/pasta |
| Extras | — | file explorer, command palette | tray, hotkey global, updates |

---

## 8. O que **não** copiar

| Item | Motivo |
|---|---|
| Gate de licença (5 worktrees grátis) | decisão comercial do original; se o produto for livre, isso é atrito puro |
| Dock / política de ativação do macOS | não existe equivalente; vira visibilidade de janela |
| Sparkle | troque por empacotamento da distro |
| Catálogo de ~40 editores via LaunchServices | mantenha 8–12 + "comando custom" |
| Maquinaria de TCA (macros, dependências, `@Shared`) | copie o *contrato* (evento/efeito), não o framework |
| `FocusedAction`/token de menu | é uma correção para um bug de AppKit; no GTK menus são declarativos |
| Migrações de schema do original | não há legado |
| Analytics/crash na v1 | adicione depois (opt-in) |

---

## 9. Checklist de "é um produto completo?" (para validar a paridade)

- [ ] Crio um worktree com `Ctrl+N`, ele aparece na sidebar com progresso e abre terminal.
- [ ] Divido em 2 painéis, abro 3 abas em um deles, fecho o app, reabro: tudo igual.
- [ ] Rodo `claude`, vejo o badge alternar trabalhando/aguardando/ocioso; a notificação
      chega e `⇧⌘U`-equivalente me leva até ela.
- [ ] `agterm tab new --input "make test"` dentro do terminal cria a aba naquele worktree.
- [ ] `agterm://worktree/<id>/archive` de fora do app arquiva o worktree.
- [ ] O PR da branch aparece no inspetor com checks e botão de merge.
- [ ] Clico em "Run" e o script roda com `AGTERM_WORKTREE_PATH` apontando certo.
- [ ] Alterno o tema claro/escuro e o terminal + cromagem acompanham.
- [ ] Fecho a aba com um processo rodando e o app pergunta antes.
- [ ] Toda ação que tem atalho mostra o atalho no tooltip e no menu.
- [ ] Deixo uma aba hibernar (ou forço com pressão de memória) e ela ainda muda título e
      gera notificação enquanto está dormindo.
- [ ] No inspetor de arquivos, faço stage, descarto alteração e movo um arquivo para uma
      pasta que já tem outro de mesmo nome (recebo a escolha de conflito).
- [ ] O título da janela mostra `repo · aba` e é o que aparece no seletor do sistema.
- [ ] Rodo um hook de agente por SSH (sem `AGTERM_SOCKET_PATH`) e o badge aparece sem `pid`.

Se os 10 primeiros passos funcionam, o resto é refinamento; os 4 últimos são os que
costumam ficar para trás sem ninguém notar.
