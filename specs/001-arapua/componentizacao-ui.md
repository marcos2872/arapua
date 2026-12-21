# Componentização da UI

Plano de refactor com aprovação do usuário: **kit em `crates/arapua/src/ui/kit/`**, **medidas
padronizadas** (aceita diferença de pixel), **um PR só** e **overlay de demonstração**
(`ARAPUA_UI_DEMO_OVERLAY=kit`).

## 1. Diagnóstico

`crates/arapua/src/ui/` tem 23 arquivos e **6.415 linhas**; `app.rs` sozinho tem 6.588 e
`ui/settings.rs` 1.634. O problema não é tamanho: é que o **mesmo desenho** foi reescrito de 4 a 8
vezes, cada vez com uma medida um pouco diferente. Os números de hoje:

| Peça | Cópias | Medidas divergentes |
|---|---|---|
| Botão com rótulo | 10 | altura **24** (`script_dialog`), **26** (`choice`, `step_button`), **28** (`dialog`, `about`, `settings`), **30** (`run_button`); padding `px_3` vs `SPACE_M`; hover `opacity(.9)` vs `surface_hover` |
| Botão só de ícone | 5 | `ui/icon_button.rs` (16 px de ícone) + cópias locais em `settings.rs` e desenho próprio em `sidebar`/`tab`/`notifications` |
| Campo de texto com cursor | 3 | `settings::field` (mono, 360 px), `script_dialog::campo_de_texto` (destaque de borda), `palette` (cursor inline) — os três reimplementam `antes / cursor / depois` |
| Camada modal (fundo + cartão) | 6 | `dialog` (380), `script_dialog` (`OVERLAY_CARD_WIDTH`), `script_manager`, `about`, `palette`, `menu` (ancorado); `backdrop` existe **duas vezes** (`menu.rs:439`, `palette.rs:240`) |
| Linha de lista clicável | 10 | `menu::item` (30), `dialog::opcao` (24), `palette::linha_da_palette`, `sidebar::row`, `tab`, `script_manager::lista`, `inspector` (notificação e git), `notifications` (popover), `settings::agent_row` |
| Rótulo de seção / dica / vazio | 12 | `settings::section_title`, `script_dialog::grupo`, `sidebar::section_header`/`bucket_label`/`empty_state`, "nada encontrado" (palette), "nenhuma notificação" (inspector), "nenhum comando global" (manager), "nenhum repositório" (sidebar) |
| Chip / selo | 6 | `ui/chip.rs`, chip de escolha do tipo (`script_dialog::chip`), filtros do inspetor (botão com fundo), tag do gerenciador, badge de agente, contadores |
| Grupos de escolha | 4 | `settings::segmented`+`choice`+`choice_disabled`, chips do tipo, filtros do inspetor, abas do inspetor |

Consequência prática: um ajuste de altura ou de hover exige tocar em 5 arquivos, o mesmo botão parece
diferente em telas vizinhas, e não há como provar que "está tudo igual" sem screenshot de tudo.

## 2. Mapa: o que existe cru e onde vira componente

`kit` = `crates/arapua/src/ui/kit/`. Os números de linha são os de hoje (`main`, `c284bd8`).

### 2.1 `kit::button` — botão com rótulo

| Onde | Uso hoje | Vira |
|---|---|---|
| `ui/dialog.rs:150` | `text_button` primário/secundário do diálogo | `Button` variantes `Primary`/`Secondary` |
| `ui/about.rs:118` | `text_button` (cópia do de cima, só primário) | idem |
| `ui/script_dialog.rs:203,218` | cancelar / confirmar (24 px) | `Button` `Secondary`/`Primary` tamanho `Sm` |
| `ui/settings.rs:1400` | `choice` (selecionado = accent) | `Button` variante `Selected` |
| `ui/settings.rs:1366` | `choice_disabled` | `Button::disabled` |
| `ui/settings.rs:1498` | `step_button` (− / +) | `Button` variante `Quiet`, tamanho `Square` |
| `ui/settings.rs:404-434` | atalho / padrão / restaurar todos | `Button` `Quiet`/`Selected` |
| `ui/run_button.rs:37` | pill `▶ Run` (ícone + rótulo + chevron, dois botões do mouse) | `Button` com `leading`/`trailing` e `on_right_click` |
| `ui/inspector.rs:532` | `acao_texto` (marcar lida, remover) | `Button` variante `Ghost`/`Danger` |
| `ui/notifications.rs:75` | ações do popover | idem |
| `ui/menu.rs:487` | `item` do menu | `kit::list::row` (com ícone + atalho) |

```rust
// ui/kit/button.rs
pub enum Variante { Primary, Secondary, Quiet, Selected, Danger }
pub enum Tamanho { Sm, Md, Square }        // 24 / 28 / 28x28

pub fn button(palette: &Palette, id: impl Into<ElementId>, label: impl Into<SharedString>)
    -> Button;
pub struct Button { /* .variant(), .size(), .leading(IconName), .trailing(IconName),
                       .disabled(bool), .hint(&'static str), .on_click(..), .on_right_click(..) */ }
impl Button { pub fn render(self) -> Stateful<Div>; }
```

`Button` também absorve as duas fontes de `disabled` de hoje (cinza e sem cursor) e a `hint`
(tooltip) que hoje só o `icon_button` tem.

### 2.2 `kit::icon_button` — botão só de ícone

Move `ui/icon_button.rs` (as três funções) para `kit::icon_button`, ganhando `size` (`Md` 28,
`Sm` 24) e `ativo: bool` (fundo aceso). Apaga a cópia local de `ui/settings.rs:1593`; `tab.rs`
(fechar), `sidebar.rs` (⋯), `notifications.rs` e `inspector.rs` (trilho, recarregar) passam a usar.

### 2.3 `kit::field` — campo de texto

```rust
pub struct Campo<'a> {
    pub valor: &'a str,
    pub dica: &'a str,              // placeholder
    pub caret: Option<usize>,       // None = só leitura/desfocado
    pub focado: bool,
    pub cursor: bool,               // fase do pisca (vem do Root)
    pub mono: bool,
    pub largura: Option<f32>,       // None = flex_1
}
pub fn field(palette: &Palette, id: impl Into<ElementId>, campo: Campo<'_>, on_click: ..) -> Stateful<Div>;
```

Substitui `settings.rs:1531` (caminho), `script_dialog.rs:246` (nome/comando) e o trecho inline de
`palette.rs:55-78` (consulta). A lógica de edição continua em `app/texto.rs` (pura, testada); o
componente só desenha `antes | cursor | depois`, placeholder, borda de foco e `overflow_hidden`.

### 2.4 `kit::modal` — camada e cartão

```rust
pub enum Ancoragem { Centro, Topo, Ponto { left: f32, top: f32 }, Direita }
pub fn backdrop(id: impl Into<ElementId>, on_close: impl Fn(..)) -> Stateful<Div>;
pub fn card(palette: &Palette, largura: f32, ancoragem: Ancoragem) -> Div;   // occlude + borda + sombra
pub fn cabecalho(palette: &Palette, titulo: &str, icone: Option<(IconName, u32)>, on_close: ..) -> Div;
pub fn rodape(palette: &Palette, dica: Option<&str>, acoes: Vec<AnyElement>) -> Div;
```

Substitui os seis blocos de hoje: `dialog.rs:56` (centrado, 380), `script_dialog.rs:126`
(centrado, `OVERLAY_CARD_WIDTH`), `script_manager.rs:83` (centrado + cabeçalho com ícone e ×),
`about.rs:36`, `palette.rs:107` (topo, 560) e `menu.rs:439/457` (ancorado, `MENU_WIDTH`). As duas
cópias de `backdrop` somem. `about`/`settings` deixam de repetir `rgba(0x0000_00B0)` — vira
`theme::OVERLAY_SCRIM`.

**Não** entra no `modal`: o `occlude`/`stop_propagation` do mousedown da barra de título (é do
`title_bar`, não do cartão).

### 2.5 `kit::list` — linha, lista e vazio

```rust
pub struct Linha<'a> {
    pub id: String,                 // sempre único (dono no id quando repetido)
    pub titulo: &'a str,
    pub detalhe: Option<&'a str>,   // subtítulo/hint
    pub atalho: Option<&'a str>,    // "Ctrl+Alt+P"
    pub icone: Option<(IconName, u32)>,
    pub estado: EstadoDaLinha,      // Normal | Selecionada | Desabilitada (com motivo) | Perigo
    pub altura: Option<f32>,
}
pub fn row(palette: &Palette, linha: Linha<'_>, on_click: impl Fn(..)) -> Stateful<Div>;
pub fn lista(id: impl Into<ElementId>, altura_max: Option<f32>) -> Stateful<Div>;  // overflow_y_scroll
pub fn vazio(palette: &Palette, texto: &str) -> impl IntoElement;
```

Absorve `menu::item`, `dialog::opcao`, `palette::linha_da_palette`, `sidebar::row`,
`script_manager::lista`, `inspector` (notificação e linha de git), `notifications` (popover) e
`settings::agent_row`. `estado: Desabilitada` mostra o motivo no subtítulo (paleta) e mata o clique.

### 2.6 `kit::chip` — chip, selo e filtro

```rust
pub fn chip(palette: &Palette, icone: IconName, texto: impl Into<SharedString>) -> impl IntoElement; // título
pub fn selo(palette: &Palette, texto: impl Into<SharedString>, cor: u32) -> impl IntoElement; // tag do tipo
pub fn filtro(palette, id, rotulo, ativo, on_click) -> Stateful<Div>;  // chip de escolha ligado/desligado
```

Migra `ui/chip.rs` (vira `kit::chip::chip`), os chips de tipo do `script_dialog`, os filtros do
inspetor e o "este worktree"/"não lidas".

### 2.7 `kit::segmented` e `kit::stepper`

- `segmented(id)` + `opcao(...)` generalizam `settings.rs:1390/1400/1366` e as abas do inspetor.
- `stepper(palette, id, valor, no_min, no_max, on_menos, on_mais)` vira genérico (hoje é amarrado às
  duas fontes por `key_more`).

### 2.8 `kit::section` — rótulo de seção e dica

`titulo(palette, texto)`, `rotulo(palette, texto)` (pequeno, muted, acima de um controle),
`dica(palette, texto)` e `separador(palette)`. Substitui `settings::section_title`,
`script_dialog::grupo`, `sidebar::section_header`/`bucket_label`/`separator` e os `div().text_xs()`
com `text_muted` espalhados.

### 2.9 O que **não** entra no kit

| Fica fora | Por quê |
|---|---|
| `ui/terminal_view.rs`, `ui/box_draw.rs` | pintura da grade do terminal, não componente de app |
| `title_bar.rs`, `tab_strip.rs`, `status_bar.rs` | usam o kit, mas o arranjo é da janela |
| `app.rs` (composição, `Root`, `Event`/`Command`) | o kit não conhece estado nem evento |
| `app/texto.rs` | edição de texto pura, testada; o `field` só desenha |

## 3. Medidas padronizadas (tokens novos em `theme.rs`)

| Token | Valor | Substitui |
|---|---|---|
| `CONTROL_HEIGHT` | **28** | 24 (script_dialog), 26 (choice/step), 30 (menu item), 28 |
| `CONTROL_SM` | **24** | chip de filtro, botão `Sm` |
| `LIST_ROW_HEIGHT` | **30** | 30 (menu), 24 (dialog opcao), livre |
| `RADIUS_SM` | **4** | 6 (identidade anterior) |
| `SPACE_XS/S/M/L` | **4 / 8 / 12 / 16** | `px(2)`, `px(4)`, `px_1`, `px_2`, `SPACE_S`, `SPACE_M` |
| `BORDER` | **1** | `border_1()` implícito |
| `OVERLAY_SCRIM` | `rgba(0x0000_00B0)` | literal repetido em 4 arquivos |
| `CARD_WIDTH` | **420** | 380 (dialog) / 420 (`OVERLAY_CARD_WIDTH`) |
| `LABEL_WIDTH` | **200** | `px(200.0)` do `settings::row` e da nav |

O terminal (`TERMINAL_*`, `SIDEBAR_*`, `INSPECTOR_*`) não muda.

## 4. Fases (um PR, commits por fase)

Cada fase termina com `make check` verde e um screenshot de conferência.

1. **F1 — kit e tokens.** `theme.rs` (tokens da §3), `ui/kit/{mod,button,icon_button,field,chip,list,modal,section,segmented,stepper}.rs`;
   overlay `ARAPUA_UI_DEMO_OVERLAY=kit`. Migrar `dialog.rs`, `about.rs`, `menu.rs` (some a `backdrop`
   duplicada) e `ui/icon_button.rs` (vira re-export).
2. **F2 — modais e formulários.** `script_dialog` (2 campos + chips de tipo + rodapé), `script_manager`
   (cabeçalho/rodapé/lista), `palette` (campo + lista + rodapé de atalho), `notifications` (popover),
   `inspector` (cabeçalho, filtros, linhas, ações).
3. **F3 — telas grandes.** `settings.rs` (nav, `row`, `choice`→`segmented`, `stepper`, `field`,
   `palette_preview`, seção de atalhos), `sidebar.rs` (`row`, `section_header`, `bucket_label`,
   `empty_state`), `run_button.rs` (vira `kit::button` com `leading`/`trailing`), `tab.rs`,
   `title_bar.rs`, `status_bar.rs`.
4. **F4 — resto do `app.rs`.** Os 15 `div()` do `Root` (workspace, divisor, aviso de erro, tela de
   worktree vazia) passam a usar os tokens e os componentes de vazio/erro.
5. **F5 — docs e prova.** `docs/dev.md` (demo `kit`), `AGENTS.md` (regra do kit), `02` (§
   componentes), `tests.md`; screenshots de `kit`, `settings`, `comandos`, `paleta`, `inspetor`,
   `notificacoes` nos dois temas.

## 5. Regras do kit (entram no `AGENTS.md`)

- Componente do kit **não** lê `State`, não guarda regra, não abre processo; recebe dados prontos e
  devolve elemento (ou `Stateful<Div>` para o caso de precisar de `tooltip`/`track_focus`).
- Toda cor vem de `Palette`, toda medida de `theme::`. Medida solta (`px(28)`) dentro do kit é bug.
- Id **sempre** parametrizado e único (id do dono embutido quando repetido).
- Texto de UI em pt-BR, com minúscula inicial (como o resto do app).
- Novo visual: primeiro variante no kit; só desenha à mão se for impossível expressar com o que já
  existe (e aí o motivo vai em comentário).

## 6. Testes

O kit é desenho, então o teste é onde há regra pura:

- `kit::button::cores(palette, variante, desabilitado)` → par (fundo, texto): 4 variantes × 2 estados
  × tema escuro/claro.
- `kit::list::alinhamento(estado)` → se mostra subtítulo/atalho e se responde a clique.
- `kit::segmented`/`kit::stepper` → pontas desabilitadas no limite.
- Token invariante: `CONTROL_HEIGHT > CONTROL_SM` e todo token de espaço é múltiplo de 2 (teste
  barato que pega medida solta nova).
- Overlay `kit`: smoke em `make dev` (screenshot), não em `make test`.

## 7. Riscos e como cortar

| Risco | Mitigação |
|---|---|
| Diferença de pixel quebra a conferência visual | screenshots antes/depois por tela nos dois temas, na fase em que a tela é migrada |
| `Stateful<Div>` encadeado quebra depois do `.render()` | a API devolve `Stateful<Div>` e a migração é 1:1; quando o chamador precisa de `tooltip`, o kit já aplica |
| Ids repetidos ao migrar listas | id do dono no `Linha.id`; o `make check` + screenshot do menu/lista pegam o clique errado |
| `settings.rs` é 1.634 linhas | migrar seção por seção (`geral`, `terminal`, `agentes`, `notificações`, `scripts`, `atalhos`, `dev`), um commit por grupo |
| Refactor virar redesenho | nenhuma tela ganha recurso novo neste PR; só o `kit` entra |

## 8. Fora de escopo

- `crates/arapua-ui` (crate separada) — decisão: fica em `ui/kit/` dentro de `arapua`.
- Estado de componente (hover/foco próprio) — o app continua dono do estado.
- Tema de terceiros / tokens em arquivo — `theme.rs` segue como única fonte.
- Redesenho das telas (sidebar, inspetor, paleta) — já entregues nas fases anteriores.

## 9. O que foi entregue

Tudo entrou num PR só, como combinado. O que mudou em relação ao plano:

| Item | Plano | Entregue |
|---|---|---|
| `kit::button` | 5 variantes, 3 tamanhos, `trailing`/`hint`/`on_right_click` | 6 variantes (`Ghost` entrou pelos links/× de modal), 3 tamanhos; `trailing`, `hint` e `on_right_click` **não** existem: ninguém usava, e o pill do `Run` continua com desenho próprio |
| `kit::modal` | `scrim` + `backdrop` + `card` + cabeçalho + rodapé | `veu` (diálogo que não fecha no clique de fora), `backdrop` (menu/paleta/popover) e `card` com `Ancoragem::{Centro,Ponto}`; `scrim` ficou de fora (nenhum uso) |
| `kit::list` | `row` com 4 estados | 5 estados (`Focada` cobre a seleção de teclado da paleta) + `pequena`, `detalhe_abaixo`, `divisor`, `vazio`, `lista` |
| `tab.rs`, `title_bar.rs`, `status_bar.rs`, `run_button.rs` | migrar para o kit | continuam com o desenho próprio: são a moldura da janela, não peças repetidas. Ganharam só tokens |
| `app.rs` (F4) | trocar os `div()` crus | já usavam token e o vazio/erro são peças únicas; nada a trocar |
| `MENU_WIDTH` | 220 | **264**: o rótulo do atalho passou a ser `Ctrl+Alt+P` (fase 7) e o menu de 220 cortava "paleta de comando…". Conferido no screenshot |
| Botão desabilitado | texto em `border` | **`text_muted`**: com `border` o rótulo sumia (os "off" da galeria apareciam como caixa vazia) |

Arquivos: `ui/kit/{mod,button,icon_button,field,modal,list,chip,section,segmented,stepper,gallery}.rs`;
saíram `ui/chip.rs` e `ui/icon_button.rs`; `theme.rs` ganhou os tokens da §3. Galeria em
`ARAPUA_UI_DEMO_OVERLAY=kit`. Testes: 6 novos (473 no workspace em `main`).
