# 06 — Porte para Linux: stack, decisões, riscos e fases

Este documento assume o objetivo declarado: **reimplementar do zero, sem reusar código
Swift**. Ele não tenta "traduzir" o app; ele separa o que é *produto* (copiar conceito),
o que é *processo externo* (reaproveitar binário) e o que é *plataforma* (substituir).

A stack de destino é **Rust + GPUI**, com **`libghostty` completo** como terminal (o
levantamento que embasou a escolha já está incorporado a este documento). A versão original deste documento recomendava GTK4/libadwaita;
esta versão substitui aquela decisão e mantém o resto (riscos, fases, matriz de paridade).

---

## 1. A decisão que define o resto: onde o terminal roda

O app de referência embute o núcleo do Ghostty (`libghostty`) numa view nativa do macOS.
No Linux, com UI em GPUI, os caminhos avaliados foram:

| Caminho | Como fica | Prós | Contras |
|---|---|---|---|
| **A. Embutir `libghostty` completo numa janela GPUI** (escolhido) | App novo em Rust/GPUI; a superfície do Ghostty (emulador + renderer + config + keybinds + temas) é composta dentro da janela GPUI, e o arapua cuida de abas/splits/sidebar | Usa o emulador maduro e o que é mais difícil de escrever (render de grid, IME, seleção, escape sequences); Ghostty já faz exatamente isso no seu apprt Linux, então há precedente | Acoplamento a uma API externa em evolução; ponte de input/IME/foco entre GPUI e Ghostty; composição de GPU compartilhada |
| **B. Só o núcleo VT (`libghostty-vt`) + render no GPUI** | O arapua desenha o grid no pipeline do GPUI; usa o parser/estado do Ghostty | Mais controle visual; padrão de terminais GPUI do ecossistema (termy, tty7, shellwing, Shepherd) | Mais código nosso (grid, cursor, seleção, scrollback, ligaduras, IME) e mais chance de divergência visual |
| **C. Partir do apprt GTK do Ghostty** | Fork do app GTK e adicionar camadas de produto | Reaproveita tudo de terminal | A UI seria GTK, não GPUI → descartado pela stack escolhida |
| **D. Emulador próprio ou widget de terceiros** | VTE ou similar | Simples | Perde performance e fidelidade de escape sequences; não é "um terminal muito bom" |

**Decisão:** A. B fica como plano de contingência documentado (se a API de superfície do
`libghostty` se mostrar impraticável para embutir num app GPUI, o núcleo VT já é a mesma
base e a Fase 0 continua válida com outro renderizador).

> Verificação necessária antes da fase 0: como compor a superfície do `libghostty` dentro de
> uma janela GPUI — superfície de GPU compartilhada, janela-filha nativa (X11/Wayland subsurface)
> ou textura intermediária — e como encaminhar input, foco e IME nos dois sentidos. A
> implementação de referência embute essa API numa camada própria (`GhosttyKit`), o que mostra
> que ela é suficiente, mas muda com frequência: **fixe uma versão**.

---

## 2. Matriz de substituição de plataforma

| Necessidade | macOS (referência) | arapua (Rust + GPUI) |
|---|---|---|
| Janela / app | SwiftUI `App`, `NSWindow` | `gpui_platform::application()` + `App::open_window` (GPUI) |
| Criação do projeto | Xcode + SwiftPM | Cargo workspace próprio (`crates/arapua`), com `gpui` 0.2 do crates.io; `create-gpui-app` fica de lado por depender do git do monorepo do Zed |
| Layout 3 colunas | `NavigationSplitView` | `div().flex()` do GPUI + `Resizable`/`Sidebar` do `gpui-component` |
| Lista da sidebar | `List(.sidebar)` + seções | Lista virtualizada do `gpui-component` com **snapshot por linha** (`Entity` própria, `cx.notify()` só na linha que mudou) |
| Toolbar | `NSToolbar` | `h_flex` + `Button`/`IconButton`/`DropdownMenu` do `gpui-component` |
| Menus do app | `CommandMenu`/`CommandGroup` (NSMenu) | Menus declarativos em GPUI/DropdownMenu, reconstruídos a partir do estado; menu global do sistema via D-Bus é **melhor esforço** |
| Ícone na bandeja | `MenuBarExtra` | **StatusNotifierItem** (crate `ksni` ou D-Bus direto). No GNOME puro exige extensão AppIndicator — trate como "melhor esforço" |
| Abrir editor/arquivo | `NSWorkspace` + LaunchServices | `xdg-open` + leitura de **desktop entries** (`/usr/share/applications`, `~/.local/share/applications`) + CLIs conhecidos |
| Preferências de UI | `UserDefaults` | **um `state.json`** em `$XDG_STATE_HOME/arapua/` (serde) |
| Segredos (licença) | Keychain | libsecret (`org.freedesktop.secrets`, via `oo7`/zbus) ou arquivo com `0600` |
| Updater | Sparkle + appcast | empacotamento da distro (Flatpak/AppImage/.deb); sem updater próprio na v1 |
| Hotkey global | Carbon `RegisterEventHotKey` | portal `GlobalShortcuts` (Wayland, via `ashpd`) / `XGrabKey` (X11, via `x11rb`); sempre com fallback via keybinding do compositor |
| Log | `os.Logger` | `tracing` por subsistema (`tracing-subscriber`); journald (`tracing-journald`) ou stderr JSON |
| Crash/analytics | Sentry/PostHog SDKs | mesmos serviços têm SDK Rust/Linux (fora da v1) |
| Ícones | SF Symbols | SVGs embutidos (assets GPUI, rasterizados com `resvg`) + marcas próprias (agentes, forges, git) |
| Tipografia escalável | Dynamic Type + fator próprio | `font-kit` para as fontes do sistema + fator próprio de 1.0/1.15/1.30 |
| Cores de sistema | `NSColor` semânticas | tokens de tema do app (base `gpui-component`) seguindo claro/escuro do sistema (`org.freedesktop.portal.Settings`); **nunca** hex fixo fora dos temas do terminal |
| Acessibilidade | `NSAccessibility` | AT-SPI2 via `accesskit` (o GPUI já expõe nós de acessibilidade) |
| Drag & drop de abas | `NSPasteboard` + `UTType` privado | drag interno do GPUI com payload tipado — não passa pelo clipboard do sistema, então não vaza para outro app |
| Watcher de arquivos | `DispatchSource`/FSEvents | `notify` (inotify) com debounce |
| Processos | `Process` | `tokio::process` com login shell |
| Render de UI | Core Animation / Metal | GPUI (Blade: Vulkan/GL/Metal) |
| Emulador/render de terminal | `libghostty` embutido numa view | `libghostty` completo embutido atrás de `ghostty.rs` (ver §1) |
| Estado assíncrono | Swift Concurrency + relógio injetado | `tokio` + **relógio injetável** (trait `Clock`) para testar debounces |
| Estado observável | TCA (`@ObservableState`, reducers, effects) | store unidirecional próprio: `State` imutável + `Event` + `update()` puro + commands (`enum Command`) executados por um executor |

### 2.1 Sobre "não reusar código": o que ainda assim vale reaproveitar

Reaproveitar **processos** não é reaproveitar código do app:

- `zmx` — daemon de sessão (o produto depende dele; sem ele, a feature principal some).
- `git` / `gh` / `glab` — dependências de sistema, como no original.
- `libghostty` — biblioteca do Ghostty (produto diferente; é *a* escolha de terminal).
- Os dois arquivos de skill (`arapua-cli.md`, `arapua-deeplinks.md`) — podem ser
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

Se a stack for Rust (é a escolha): `enum Event` + `fn update(&mut State, Event) -> Vec<Command>`;
render por diff em lista virtualizada do GPUI, com um `Entity` de snapshot por linha.
Os três nomes de camada do app de referência (`Features/*/Reducer`, `Views`, `Clients`) viram,
no arapua, `core-state` (estado + `update`), `ui-*` (entities GPUI) e `clients` (I/O injetável).

---

## 4. Componentes a construir (ordem de dependência)

```
core-state ─┬─ ghostty (camada do libghostty: superfície, input, IME, temas)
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
As crates de UI dependem de `gpui` + `gpui-component`; nenhuma outra camada conhece GPUI.

---

## 5. Riscos (ordenados por probabilidade × dano)

| # | Risco | Por quê | Mitigação |
|---|---|---|---|
| 1 | **IME/texto composto na superfície** | A ponte de input entre GPUI e a superfície do Ghostty é o ponto mais frágil de qualquer terminal embutido | Fase 0 dedicada; testar CJK, acentos, dead keys, ditado; comparar com o apprt do Ghostty |
| 2 | **API do libghostty instável** | Em evolução | Fixar versão/vendorizar; isolar em UMA camada (`ghostty.rs`) com interface própria |
| 3 | **Restauração de sessão inconsistente** | Layout + zmx + liveness de agente + ordem de eventos | Um único caminho de "hidratar" com testes de propriedade (persistiu → restaurou → igual) |
| 4 | **Performance da sidebar** | N linhas × alta frequência de sinais | Snapshots por linha, list model com diff, throttle por frame |
| 5 | **Hotkey global no Wayland** | Portal varia por compositor | Feature opcional; documentar alternativa por keybinding do compositor |
| 6 | **Ícone de bandeja no GNOME** | Requer extensão | Não bloquear features nele; oferecer atalho/CLI como caminho principal |
| 7 | **`zmx` no host remoto** | Pode não existir | Detectar e degradar para sessão não persistente (como o original faz) |
| 8 | **Enumerar editores** | Não há LaunchServices | Lista conservadora + desktop entries + campo manual de comando |
| 9 | **Tema/cromagem seguindo o fundo do terminal** | Exige propagar `OSC 11` para os tokens de tema da janela | API interna de "tint da janela" dirigida por sinal (é um recurso pequeno e de grande efeito) |
| 10 | **Paridade do hook de agente** | O hook escreve no tty do agente, não em stdout, e usa só `ps`/`awk`/`base64`; um clone que imprime em stdout não acende badge nenhum | Testar cada instalador num agente real, por SSH inclusive; um teste de fumaça que verifica a sequência chegando na superfície |
| 11 | **Leitura passiva de sessão dormente** | Exige socket multiusuário no daemon de sessão, framing binário e scanner de OSC próprio; errar isso quebra notificação de aba hibernada | Implementar cedo (junto da fase 3), com teste de propriedade `watched == dormant` e teste de frames partidos |
| 12 | **Timing do carrinho de notificação** | O `OSC 9` segurado por 0,5 s existe para o notify rico ganhar a corrida; timing precisa de relógio injetado | Testes com relógio virtual; nunca `sleep` real |
| 13 | **Escopo exploding** | O original tem ~90k linhas | Seguir a matriz de paridade (§ 7) e cortar o que está marcado P2 |

---

## 6. Fases (com critério de aceite)

### Fase 0 — Terminal de pé (risco máximo primeiro)

Janela GPUI com **uma** superfície `libghostty` (camada `ghostty.rs`); redimensionamento, scroll,
seleção, copiar/colar, IME, fontes, tema claro/escuro.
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
`arapua://`.
**Aceite:** `arapua tab new` dentro de uma aba cria aba no worktree certo; deeplink de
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
| `FocusedAction`/token de menu | é uma correção para um bug de AppKit; no GPUI os menus são reconstruídos a partir do estado |
| Migrações de schema do original | não há legado |
| Analytics/crash na v1 | adicione depois (opt-in) |

---

## 9. Checklist de "é um produto completo?" (para validar a paridade)

- [ ] Crio um worktree com `Ctrl+N`, ele aparece na sidebar com progresso e abre terminal.
- [ ] Divido em 2 painéis, abro 3 abas em um deles, fecho o app, reabro: tudo igual.
- [ ] Rodo `claude`, vejo o badge alternar trabalhando/aguardando/ocioso; a notificação
      chega e `⇧⌘U`-equivalente me leva até ela.
- [ ] `arapua tab new --input "make test"` dentro do terminal cria a aba naquele worktree.
- [ ] `arapua://worktree/<id>/archive` de fora do app arquiva o worktree.
- [ ] O PR da branch aparece no inspetor com checks e botão de merge.
- [ ] Clico em "Run" e o script roda com `ARAPUA_WORKTREE_PATH` apontando certo.
- [ ] Alterno o tema claro/escuro e o terminal + cromagem acompanham.
- [ ] Fecho a aba com um processo rodando e o app pergunta antes.
- [ ] Toda ação que tem atalho mostra o atalho no tooltip e no menu.
- [ ] Deixo uma aba hibernar (ou forço com pressão de memória) e ela ainda muda título e
      gera notificação enquanto está dormindo.
- [ ] No inspetor de arquivos, faço stage, descarto alteração e movo um arquivo para uma
      pasta que já tem outro de mesmo nome (recebo a escolha de conflito).
- [ ] O título da janela mostra `repo · aba` e é o que aparece no seletor do sistema.
- [ ] Rodo um hook de agente por SSH (sem `ARAPUA_SOCKET_PATH`) e o badge aparece sem `pid`.

Se os 10 primeiros passos funcionam, o resto é refinamento; os 4 últimos são os que
costumam ficar para trás sem ninguém notar.
