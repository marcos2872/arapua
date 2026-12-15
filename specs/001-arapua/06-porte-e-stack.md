# 06 — Porte para Linux: stack, decisões, riscos e fases

Este documento assume o objetivo declarado: **reimplementar do zero, sem reusar código
Swift**. Ele não tenta "traduzir" o app; ele separa o que é *produto* (copiar conceito),
o que é *processo externo* (reaproveitar binário) e o que é *plataforma* (substituir).

A stack de destino é **Rust + GPUI**, com o **núcleo VT do Ghostty** (`libghostty-vt`, pela crate
`ghostty-vt`) e o grid desenhado no GPUI — a opção B da tabela abaixo, que é o que o código faz. A
versão original deste documento recomendava GTK4/libadwaita e depois a opção A (superfície completa
do `libghostty` embutida); as duas foram descartadas na prática, e o que decidiu está em
[terminal-fidelidade.md](terminal-fidelidade.md).

---

## 1. A decisão que define o resto: onde o terminal roda

O app de referência embute o núcleo do Ghostty (`libghostty`) numa view nativa do macOS.
No Linux, com UI em GPUI, os caminhos avaliados foram:

| Caminho | Como fica | Prós | Contras |
|---|---|---|---|
| **A. Embutir `libghostty` completo numa janela GPUI** | App novo em Rust/GPUI; a superfície do Ghostty (emulador + renderer + config + keybinds + temas) é composta dentro da janela GPUI, e o arapua cuida de abas/splits/sidebar | Usa o emulador maduro e o que é mais difícil de escrever (render de grid, IME, seleção, escape sequences); Ghostty já faz exatamente isso no seu apprt Linux, então há precedente | Acoplamento a uma API externa em evolução; ponte de input/IME/foco entre GPUI e Ghostty; composição de GPU compartilhada (o apprt do Ghostty é GTK) |
| **B. Só o núcleo VT (`ghostty-vt`) + render no GPUI** (escolhido) | O arapua desenha o grid no pipeline do GPUI; usa o parser/estado do Ghostty pela crate `ghostty-vt` | Uma janela só, um pipeline só; o que é difícil (escape sequence, grade, reflow, imagens) continua no Ghostty; padrão dos terminais GPUI do ecossistema | Mais código nosso de desenho (métrica, moldura e bloco, imagens, cache de linha) e mais chance de divergência visual |
| **C. Partir do apprt GTK do Ghostty** | Fork do app GTK e adicionar camadas de produto | Reaproveita tudo de terminal | A UI seria GTK, não GPUI → descartado pela stack escolhida |
| **D. Emulador próprio ou widget de terceiros** | VTE ou similar | Simples | Perde performance e fidelidade de escape sequences; não é "um terminal muito bom" |

**Decisão: B.** A opção A exigiria compor o apprt (GTK) do Ghostty com a janela GPUI ou
compartilhar superfície de GPU entre os dois — nenhum dos dois se pagou. Com B, o
`ghostty-vt` 0.9 (com o `libghostty-vt` compilado no `build.rs`, o que exige **Zig 0.17.x**)
entrega grade, reflow, cursor, paleta, imagens do kitty gráfico, selection e o key encoder; a
crate `terminal` só converte o snapshot em desenho e devolve à PTY o que o app pediu. A
contrapartida conhecida são os detalhes de desenho que passaram a ser nossos — moldura e bloco
desenhados em `ui/box_draw.rs`, métrica medida na fonte, cache de linha — e as pendências de
fidelidade listadas em `terminal-fidelidade.md` (OSC 8 e IME ainda abertos).

---

## 2. Matriz de substituição de plataforma

| Necessidade | macOS (referência) | arapua (Rust + GPUI) |
|---|---|---|
| Janela / app | SwiftUI `App`, `NSWindow` | `gpui_platform::application()` + `App::open_window` (GPUI) |
| Criação do projeto | Xcode + SwiftPM | Cargo workspace próprio (`crates/arapua`), com `gpui` 0.2 do crates.io; `create-gpui-app` fica de lado por depender do git do monorepo do Zed |
| Layout 3 colunas | `NavigationSplitView` | `div().flex()` do GPUI (sidebar de largura arrastável, workspace, inspetor à direita) |
| Lista da sidebar | `List(.sidebar)` + seções | `div()` por linha, sem virtualização; o desenho do terminal é que tem cache por linha (`ui/terminal_view::CacheDeLinhas`) |
| Toolbar | `NSToolbar` | `div()` + `ui/kit` (botão, `icon_button`, chip) e `ui/menu` (cards ancorados) |
| Menus do app | `CommandMenu`/`CommandGroup` (NSMenu) | Menus declarativos em GPUI/DropdownMenu, reconstruídos a partir do estado; menu global do sistema via D-Bus é **melhor esforço** |
| Ícone na bandeja | `MenuBarExtra` | **StatusNotifierItem** (crate `ksni` ou D-Bus direto). No GNOME puro exige extensão AppIndicator — trate como "melhor esforço" |
| Abrir editor/arquivo | `NSWorkspace` + LaunchServices | `xdg-open` + leitura de **desktop entries** (`/usr/share/applications`, `~/.local/share/applications`) + CLIs conhecidos |
| Preferências de UI | `UserDefaults` | **um `state.json`** em `$XDG_STATE_HOME/arapua/` (serde) |
| Segredos (licença) | Keychain | libsecret (`org.freedesktop.secrets`, via `oo7`/zbus) ou arquivo com `0600` |
| Updater | Sparkle + appcast | empacotamento da distro (Flatpak/AppImage/.deb); sem updater próprio na v1 |
| Hotkey global | Carbon `RegisterEventHotKey` | portal `GlobalShortcuts` (Wayland, via `ashpd`) / `XGrabKey` (X11, via `x11rb`); sempre com fallback via keybinding do compositor |
| Crash/analytics | Sentry/PostHog SDKs | mesmos serviços têm SDK Rust/Linux (fora da v1) |
| Ícones | SF Symbols | SVGs embutidos (`include_bytes!` em `assets.rs`, rasterizados com `resvg` pelo GPUI) + marcas próprias (agentes, GitHub) |
| Tipografia escalável | Dynamic Type + fator próprio | `font-kit` para as fontes do sistema + fator próprio de 1.0/1.15/1.30 |
| Cores de sistema | `NSColor` semânticas | `theme::Palette` escura/clara, `sistema` seguindo `WindowAppearance` do GPUI; **nunca** hex fixo fora de `theme.rs` |
| Acessibilidade | `NSAccessibility` | AT-SPI2 via `accesskit` — **pendente**: o GPUI 0.2.2 não expõe API de acessibilidade (sem `accesskit` na crate), então o app hoje só tem teclado, atalhos e tooltips (`02` §11) |
| Drag & drop de abas | `NSPasteboard` + `UTType` privado | drag interno do GPUI com payload tipado — não passa pelo clipboard do sistema, então não vaza para outro app |
| Processos | `Process` | `std::process::Command` (`git`, `zmx`, `gh`), sempre em thread própria quando é I/O que trava |
| Log | `os.Logger` | fila em memória com teto (`crates/arapua/src/log.rs`), lida pela aba `dev` das Configurações e pelo stderr |
| Render de UI | Core Animation / Metal | GPUI (Blade: Vulkan/GL/Metal) |
| Emulador/render de terminal | `libghostty` embutido numa view | `ghostty-vt` (núcleo VT) atrás de `crates/terminal`, grid desenhado no GPUI (ver §1) |
| Estado assíncrono | Swift Concurrency + relógio injetado | `Instant` + instantes de vencimento guardados no `Root` (debounce à mão; os testes usam tempo injetado só nas funções puras) |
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
crates/
├── core-state ── State, Event, Command, update() puro (layout, repositórios, presença,
│                 notificações, paleta, scripts) — sem I/O, sem GPUI
├── terminal ──── PTY (portable-pty) + emulador (ghostty-vt) + input
├── sessions ──── zmx (argv, socket, leitor passivo) + scanner de OSC
├── git-repo ──── repositórios e worktrees via binário git
├── persistence ─ caminhos XDG, leitura tolerante, state.json, routes.json, scripts, agentes,
│                 github, recência da paleta
├── control ───── socket de controle, protocolo do CLI, deeplinks, política
└── arapua ────── binário: boot, Root (composição, telas, terminais), ui/*
```

Cada nó é testável **sem** a UI: o teste de "criar worktree" não abre janela, e o teste de
teclado do terminal não precisa de display. Só `crates/arapua` depende de `gpui`; nenhuma outra
camada o conhece.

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

> A numeração abaixo é a do **porte** (o que construir primeiro, risco na frente). O checklist
> vivo de tarefas usa outra escala — `tasks.md` fases 1 a 7 — e é ele que diz o que está feito.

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
**Aceite:** os atalhos de `02` §9.2 funcionando; scripts rodando com as env vars.

### Fase 7 — Conforto (entregue)

Command palette, inspetor de git e de notificações, scripts e a janela de Ajustes.
**Aceite:** paridade dos atalhos principais (`02` §9.2) e script rodando com as
`ARAPUA_SCRIPT_*`. Plano: [fase-7-plano.md](fase-7-plano.md).

### Fora do escopo

Hibernação (entregue na fase 4, não no polimento), window mode, hotkey global, menu bar/tray,
acessibilidade (AT-SPI), i18n, empacotamento e updater. Forges (`gh`/`glab`, PR e merge) também
ficaram de fora: a fase 8 foi descartada.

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
| Ajustes | tema/aparência, worktrees | todas as seções + atalhos | por repositório |
| Arquivos | árvore + abrir | stage/unstage, descartar, mover com conflito, paginação por pasta | cópia de caminho, criar arquivo/pasta |
| Extras | — | command palette | file explorer, tray, hotkey global, updates |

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
- [ ] Clico em "Run" e o script roda com `ARAPUA_WORKTREE_PATH` apontando certo.
- [ ] Alterno o tema claro/escuro e o terminal + cromagem acompanham.
- [ ] Fecho a aba com um processo rodando e o app pergunta antes.
- [ ] Toda ação que tem atalho mostra o atalho no tooltip e no menu.
- [ ] Deixo uma aba hibernar (ou forço com pressão de memória) e ela ainda muda título e
      gera notificação enquanto está dormindo.
- [ ] O título da janela mostra `repo · aba` e é o que aparece no seletor do sistema.
- [ ] Rodo um hook de agente por SSH (sem `ARAPUA_SOCKET_PATH`) e o badge aparece sem `pid`.

Se os 10 primeiros passos funcionam, o resto é refinamento; os 4 últimos são os que
costumam ficar para trás sem ninguém notar.
