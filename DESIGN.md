---
name: arapua
description: Centro de comando nativo para agentes de código em paralelo
colors:
  hive-black: "#0E1013"
  hive-surface: "#15181D"
  hive-surface-hover: "#1E232A"
  hive-accent-soft: "#382E22"
  hive-border: "#646E7A"
  hive-divider: "#2C323B"
  shell-text: "#E8ECEF"
  shell-muted: "#A0A9B3"
  honey-amber: "#F2A33C"
  terminal-void: "#0A0C0F"
  terminal-ink: "#DDE2E7"
  terminal-selection: "#344A66"
  alarm-red: "#F05A60"
  caution-gold: "#E6B24A"
  signal-green: "#58B96D"
  agent-blue: "#5DA0FF"
typography:
  terminal:
    fontFamily: "JetBrainsMono Nerd Font, JetBrains Mono, Noto Color Emoji, Symbols Nerd Font Mono, DejaVu Sans Mono"
    fontSize: "13px"
    lineHeight: 1.4
  technical:
    fontFamily: "JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono"
    fontSize: "12px"
rounded:
  hairline: "2px"
  sm: "4px"
  pill: "999px"
spacing:
  xs: "4px"
  s: "8px"
  m: "12px"
  l: "16px"
components:
  button-primary:
    backgroundColor: "{colors.honey-amber}"
    textColor: "{colors.hive-black}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-secondary:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-text}"
    border: "{colors.hive-border}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-quiet:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-text}"
    border: "{colors.hive-border}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-ghost:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-muted}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-danger:
    backgroundColor: "{colors.alarm-red}"
    textColor: "{colors.hive-black}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-sm:
    rounded: "{rounded.sm}"
    height: "24px"
    padding: "0 8px"
  field:
    backgroundColor: "{colors.hive-black}"
    textColor: "{colors.shell-text}"
    border: "{colors.hive-border}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 8px"
  list-row:
    textColor: "{colors.shell-text}"
    rounded: "{rounded.sm}"
    height: "30px"
    padding: "0 8px"
  list-row-selected:
    backgroundColor: "{colors.hive-accent-soft}"
    textColor: "{colors.honey-amber}"
    border-left: "2px solid {colors.honey-amber}"
    rounded: "{rounded.sm}"
    height: "30px"
  tab-selected:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-text}"
    border-bottom: "2px solid {colors.honey-amber}"
    padding: "0 12px"
---

# Design System: arapua

## Overview

**Creative North Star: "Estação de Comando"**

O arapua é uma estação de observação noturna: superfícies de grafite frio, linhas de 1 px, cantos
quase retos (4 px), trilhos âmbar de 2 px marcando o que está ativo e tipografia mono para o que é
técnico — branch, atalho, contagem, versão e barra de status. O âmbar continua sendo o único
acento, mas ganha um fundo tênue (`accent_soft`) para seleção em vez de preencher linhas inteiras.

A janela é um instrumento de trabalho: um terminal nativo em GPU (Rust + GPUI) que organiza vários
agentes de código em paralelo em worktrees de git. O terminal é o conteúdo; todo o resto é cromo
quieto, preciso e escaneável. O tema escuro é o principal (grafite frio sobre quase preto); o tema
claro é papel frio com o mesmo vocabulário e o âmbar escurecido para passar AA. O sistema é
**Operate**: sem espetáculo, sem gradiente, sem sombra decorativa.

O sistema é expresso em Rust, não em CSS: `crates/arapua/src/theme.rs` é a única fonte de cor e
medida (`Palette` + constantes), e `crates/arapua/src/ui/kit/` é a única fonte dos desenhos de
componente. Os tokens deste documento espelham esses valores.

**Key Characteristics:**
- Grafite frio no escuro e papel frio no claro; âmbar como único acento e sinal.
- Raio padrão 4 px; controle com borda 3:1 e separação estrutural numa linha de 1 px mais discreta (`divider`).
- Trilhos âmbar de 2 px para seleção/foco; divisores arrastáveis quase invisíveis em repouso.
- Camadas tonais (`background` → `surface` → `surface_hover`) e `accent_soft` para seleção.
- UI sans em 14/12 px; mono em 12 px para contexto técnico: breadcrumb, atalhos, contagens, versão e status.
- O terminal é o conteúdo; o chrome recua e não compete com a grade.

## Colors

Uma paleta de instrumento noturno: neutros frios (grafite/papel) e um âmbar de mel que carrega
toda a intenção.

### Primary
- **Âmbar de Mel** (`{colors.honey-amber}`): o acento da marca. Ícone e trilho de contexto ativo,
  borda de foco, trilho de seleção, cursor do terminal, botão primário e destaque de paleta. Nunca
  é fundo de área grande.
- **Fundo de Acento** (`{colors.hive-accent-soft}`): versão tênue do âmbar para fundo de linha
  selecionada, item ativo de navegação e opção escolhida. É onde o acento deixa de ser só contorno.

### Neutral
- **Carapaça da Estação** (`{colors.hive-black}`): fundo da janela e texto sobre o âmbar.
- **Superfície do Painel** (`{colors.hive-surface}`): painéis, sidebar, barra de título, cartões.
- **Painel sob o Ponteiro** (`{colors.hive-surface-hover}`): hover de botões, linhas e chips.
- **Linha do Painel** (`{colors.hive-border}`): contorno de controle (botão, campo, cartão, chip
  ativo); contraste mínimo 3:1 sobre os três fundos.
- **Linha Estrutural** (`{colors.hive-divider}`): separação entre seções, painéis, linhas de lista,
  abas e status; mais discreta que a borda de controle para não competir com o conteúdo.
- **Texto Principal** (`{colors.shell-text}`): texto de interface e títulos.
- **Texto Apagado** (`{colors.shell-muted}`): rótulos, texto secundário, estado vazio, ícones em repouso.

### Tertiary
- **Alarme** (`{colors.alarm-red}`): falha, ação destrutiva, erro de agente.
- **Cautela** (`{colors.caution-gold}`): atenção, agente aguardando, fps abaixo da meta.
- **Sinal** (`{colors.signal-green}`): confirmação, sucesso, agente concluído.
- **Rastro de Agente** (`{colors.agent-blue}`): agente trabalhando/compactando.

### Terminal
- **Vazio do Terminal** (`{colors.terminal-void}`) e **Tinta do Terminal** (`{colors.terminal-ink}`):
  fundo e frente padrão da grade.
- **Seleção** (`{colors.terminal-selection}`): fundo do texto selecionado; o cursor usa o âmbar.
- As 16 cores ANSI vêm do tema do terminal (`terminal_theme`), não desta paleta.

### Named Rules
**The Honey Is a Signal Rule.** Âmbar (cheio ou trilho) só aparece quando há foco, seleção, cursor
ou destaque. Se não há sinal, não há âmbar.

**The One Palette Rule.** Toda cor sai de `Palette`; hex solto em componente é bug. A variante
clara usa os mesmos papéis (âmbar `#8A5600`, fundo `#F2F3F5`, superfície `#FFFFFF`, acento tênue
`#EFE7DB`) e passa AA nos três fundos; o âmbar claro é escuro o bastante para texto.

## Typography

**Body / UI Fonts:** sans do sistema, herdada do GPUI; a escala é em `rem`, com base configurável
(16 px padrão, 12–20), então 14 px de corpo e 12 px de rótulo são proporcionais à preferência.

**Technical Mono:** `JetBrainsMono Nerd Font` com fallback para `JetBrains Mono` (e fallbacks de
símbolos/emoji no terminal). É usada no terminal, campos técnicos, breadcrumb da barra de título
(worktree/branch/conta), chips técnicos, atalhos de menu, contagens, versão, rodapés de modal
(dicas de teclado), barra de status e registro. A mono é telemetria, não decoração: não vira texto
de corpo.

A tipografia é um instrumento, não uma voz: sem display, sem negrito ou itálico na UI. Hierarquia
se faz por tamanho, cor, mono×sans e espaço.

### Hierarchy
- **Title** (14 px, texto principal): títulos de seção, cabeçalhos de cartão, nome de aba, linhas de lista.
- **Body** (14 px, texto principal): conteúdo padrão de botão, campo e linha.
- **Label** (12 px, texto apagado): rótulo de controle, detalhe de linha, rodapé de modal.
- **Technical** (mono 12 px): breadcrumb, atalhos, contagens, versão, dica de teclado, status.
- **Micro** (9–10 px): inicial do agente na marca de 14 px, contagem de notificação.
- **Terminal** (mono 13 px, altura de linha 1,4): a grade; 0,6 em de avanço por célula na estimativa.

## Layout

Janela de três colunas: sidebar fixa, detalhe elástico e inspetor opcional.

- **Barra de título** 40 px; **strip de abas** 34 px; **barra de status** 24 px; **divisor de split/sidebar** com área de hit de 6 px e linha visível de 1 px (hover mostra alça de três pontos).
- **Sidebar** 180–520 px, padrão 260, arrastável e persistida em `config.json`.
- **Inspetor** 240–720 px, padrão 320; flutua sobre o workspace estreito (máx. 420) quando sobram menos de 360 px para o terminal.
- **Paleta de comandos** 560 px, no máximo 9 itens; **menu principal** 264 px; **cartão modal** 420 px; **lista de bases do diálogo de worktree** rola além de 112 px.
- **Configurações** ocupa a janela: navegação de seções à **esquerda** (200 px, superfície própria, linhas entre grupos de ponta a ponta dentro do padding) e conteúdo à direita com largura máxima de leitura de 840 px; as linhas entre linhas de configuração atravessam toda a largura útil da tela. O registro em `dev` tem altura mínima de 560 px.
- **Ritmo de espaço** 4 / 8 / 12 / 16 px (`XS`, `S`, `M`, `L`), sempre par; padding do terminal 8 px.
- **Caixas de controle**: 24 px (pequeno), 28 px (padrão), 30 px (linha de lista), 28 px (botão quadrado de ícone); ícone 16 px, 13 px dentro de chip.
- Layout é flexbox do GPUI (sem grid, sem CSS): colunas com `flex_1` + `min_w(0)` + `truncate` para texto longo, e `flex_none` no grupo de ações.

## Elevation & Depth

Plano por padrão, com profundidade tonal. A hierarquia de camadas é só de cor:

1. `{colors.hive-black}` — fundo da janela.
2. `{colors.hive-surface}` — painéis, cartões, barras e navegação de Configurações.
3. `{colors.hive-surface-hover}` — o que está sob o ponteiro.
4. `{colors.hive-accent-soft}` — o que está selecionado/ativo, com o trilho âmbar por cima.

Overlays usam o véu `rgba(0,0,0,0.69)` (`OVERLAY_SCRIM`) atrás de diálogos; menus, paleta e
inspetor sobreposto usam `shadow_lg` do GPUI quando flutuam sem véu. Não existe vocabulário próprio
de sombra: nada de elevação falsa em botão, cartão ou linha.

**The Flat Cell Rule.** Se um elemento precisa parecer mais importante, muda a cor, ganha um trilho
âmbar de 2 px ou uma linha de 1 px; não ganha sombra.

## Shapes

- **Raio padrão 4 px** (`RADIUS_SM`): botões, chips, campos, linhas de lista, cartões modais e abas de fechar. A geometria é quase reta, de instrumento.
- **Micro-raios 2 px**: marcas minúsculas, amostras de cor e o trilho âmbar arredondado.
- **Trilho âmbar de 2 px**: linguagem de seleção e foco — worktree selecionada, item ativo de Configurações, linha selecionada de lista/paleta, título de modal/seção, aba ativa (como sublinhado de 2 px).
- **Bordas de 1 px** continuam sendo a fronteira: contorno de cartão, separador, contorno de botão.
- **Círculo** (`rounded_full`): marca de agente de 14 px e pontos de estado; é a única forma arredondada recorrente.
- **Molduras do terminal não usam a fonte**: `U+2500`–`U+259F` são desenhados como retângulo de célula inteira (`ui/box_draw.rs`), com traço de 1 px; diagonais ficam na fonte.
- Formas são contidas: nada de cartão dentro de cartão, nada de raio grande, nada de pílula em botão.

## Components

**Botões.** A única fonte é `kit/button.rs`; seis variantes (`primary`, `secondary`, `quiet`,
`selected`, `danger`, `ghost`) e três tamanhos (`sm` 24, `md` 28, `square` 28×28), todos com raio
4 px. `primary` é âmbar sólido com texto do fundo; `selected` é fundo `accent_soft`, texto e borda
âmbar; `secondary` é superfície com borda `border`; `quiet` é superfície com borda; `ghost` é texto
apagado sem caixa; `danger` é vermelho sólido com texto do fundo. Hover: preenchidos/selected
escurecem (opacidade 0,9); `secondary`/`quiet`/`ghost` trocam para `surface_hover` com texto
principal. Desabilitado: superfície, texto apagado e borda. Carregando: spinner no lugar do ícone e
clique bloqueado. Foco de teclado: borda de 2 px na cor do texto (ou âmbar em campos).

**Botão de ícone.** Quadrado de 28 px, só ícone de 16 px, raio 4, hover com fundo `surface_hover`
e texto principal; com dica (tooltip) e variante de carregamento. Consome o `mousedown` para a
barra de título não arrastar a janela.

**Chip e selo.** Chip discreto: ícone de 13 px + texto de 12 px em `shell-muted`. Chip técnico:
mesma anatomia em mono 12 px para worktree/branch/conta, sempre em `shell-muted` (contexto não é
sinal). Selo: texto de 12 px na cor pedida, com borda de 1 px e padding 4 px. Filtro:
ligado usa fundo `accent_soft`, borda e texto âmbar; desligado, superfície e texto apagado; hover
troca fundo e sobe o texto.

**Campo de texto.** Caixa de 28 px, raio 4, fundo do tema, borda `border` em repouso e âmbar de 2 px
quando focado; dica em texto apagado quando vazio. O cursor é uma barra de 1×14 px que pisca em
530 ms, a mesma fase do cursor do terminal. Texto longo trunca na borda.

**Linha de lista.** 30 px de altura, padding 8, raio 4, texto de 14 (ou 12 na compacta). Estados:
normal, focada (`surface_hover`), selecionada (`accent_soft` + texto âmbar + trilho âmbar de 2 px à
esquerda), desabilitada (texto apagado) e perigo (texto vermelho). Detalhe e atalho à direita em
12 px; atalho em mono; detalhe pode ir abaixo do título (linha cresce 8 px).

**Modal.** Véu `rgba(0,0,0,0.69)` para diálogo que não fecha no clique de fora; `backdrop`
transparente que fecha para menus e paleta. Cartão `surface` com borda de 1 px e raio 4; cabeçalho
com trilho âmbar + título de 14 px + `×` ghost; rodapé com dica de teclado em mono 12 px à esquerda
e ações à direita (dica curta para não truncar). Diálogo destrutivo mostra Cancelar focado por
padrão; Enter/Space confirmam apenas o botão focado.

**Segmented e stepper.** Grupo de escolha exclusiva em botões `quiet`/`selected` de 24 px (o
escolhido em `accent_soft` com borda âmbar); stepper `[−] valor [+]` com pontas desabilitadas no
limite e valor de 56 px.

**Abas.** Altura cheia do strip de 34 px, padding horizontal 12, texto de 14. Selecionada no painel
focado: fundo `surface`, texto principal e **sublinhado âmbar de 2 px** na base; selecionada em
painel sem foco: fundo `surface`, texto principal e base sem acento; as demais: fundo da janela,
texto apagado, base sem destaque; hover sobe o texto. Os acessórios do strip (`+`, dividir à
direita, dividir abaixo) aparecem só no painel focado; os demais painéis ganham-nos ao receber foco
(atalhos e paleta continuam valendo). Fechar é um alvo de 24 px (ícone de 10 px) com raio 4.

**Barra de título.** 40 px, fundo de superfície, borda inferior de 1 px. À esquerda menu e nome;
no meio um **breadcrumb técnico em mono** com ícone de worktree, separador `/`, worktree e branch
(ambos neutros, sem âmbar); à direita chip de conta em mono, botão de rodar (split retangular de
26 px com seta de 24 px; o ícone de play é neutro e só o ponto verde indica execução), e controles
de janela de 28 px. Arrasta a janela; duplo clique maximiza.

**Sidebar.** Fundo `surface` com borda direita de 1 px; cabeçalho `worktrees` em mono 12 px e `+`.
Cabeçalhos de repositório têm hover e contagem em mono; worktree selecionada usa `accent_soft`,
texto principal e trilho âmbar de 2 px à esquerda; o ponto de não lidas é um círculo contornado em
ouro de cautela com a contagem; ações (`⋯`, `+`) ficam sempre visíveis.

**Configurações.** Navegação à esquerda (200 px, fundo `surface`, grupos em mono, item ativo em
`accent_soft` + borda âmbar); conteúdo à direita com largura máxima de 840 px; título da seção com
trilho âmbar e linha de 1 px; linhas `rótulo | controle` com dica embaixo; Tab/Enter/Esc navegam.

**Terminal.** Fundo `terminal_void`, padding 8, mono 13 px com altura de linha 1,4. Cursor é bloco
âmbar (texto na cor do fundo quando sob ele); seleção usa `terminal-selection`. O painel focado tem
contorno âmbar de 1 px. A grade é o conteúdo da janela: ocupa todo o resto depois da barra de
título, strip e status.

**Barra de status.** 24 px, fundo `surface`, mono 12 px apagado, borda superior de 1 px; mensagem
truncada à esquerda e medição de uso/fps colorida à direita. A faixa de erro global usa trilho
vermelho de 2 px à esquerda, texto completo, `copiar` e `fechar`.

**Marca de agente.** Círculo de 14 px, cor = estado de presença (ocioso apagado, trabalhando azul,
aguardando ouro, concluído verde, erro vermelho), inicial de 9 px ou ícone de 10 px na cor do fundo.
Um por agente, nunca um por aba.

**Inspetor e paleta.** Coluna à direita com divisor arrastável e filtros de troca de painel em chips
(superfície com borda); paleta de 560 px com campos e linhas de lista, atalhos em mono, filtrada em
tempo real.

**Divisor arrastável.** Entre sidebar/workspace, painéis de split e workspace/inspetor: linha
estrutural de 1 px dentro de uma área de hit de 6 px; no hover a área acende em `accent_soft`,
o cursor vira redimensionar e aparece uma alça de três pontos âmbar (em coluna no divisor vertical,
em linha no horizontal). Arrastar mantém o comportamento de redimensionar de antes.

## Do's and Don'ts

### Do:
- **Do** tirar toda cor e medida de `theme.rs` (`Palette` + constantes); componente recebe `&Palette`.
- **Do** usar o kit para todo desenho repetido (botão, campo, modal, lista, chip, seção, segmentado, stepper).
- **Do** manter borda de 1 px, raio de 4 px, trilho âmbar de 2 px e camada tonal como linguagem de seleção/separação; use `divider` para linhas estruturais e `border` para controles.
- **Do** deixar linhas estruturais atravessarem toda a largura útil (com padding), mesmo quando o conteúdo para antes.
- **Do** reservar o âmbar para foco, seleção, cursor e destaque — cheio no primário, tênue (`accent_soft`) no selecionado.
- **Do** usar mono para informação técnica (branch, atalho, contagem, versão, status, dica de teclado) e sans para prosa/controles.
- **Do** truncar texto longo com `flex_1` + `min_w(0)` + `truncate` + `whitespace_nowrap` e `flex_none` no grupo de ações.
- **Do** dar id único a elemento repetido, com o id do dono embutido (`pane-new-tab-{pane_id}`).
- **Do** desenhar moldura de terminal como retângulo de célula (`U+2500`–`U+259F`), não como glifo.
- **Do** escrever a UI em pt-BR e os identificadores de código em inglês.

### Don't:
- **Don't** usar hex ou `px` solto num componente; se o valor não existe no tema, ele não existe.
- **Don't** criar um botão, chip ou modal de uma tela só: variante nova entra no kit.
- **Don't** usar gradiente, sombra em elemento estático, raio grande, pílula em botão ou cartão dentro de cartão.
- **Don't** preencher área grande com âmbar nem usar acento como decoração.
- **Don't** duplicar a mesma linha numa seção "ativas": o estado vive na própria linha.
- **Don't** usar mono como prosa ou fantasia: só contexto técnico.
- **Don't** redesenhar o emulador: quem interpreta escape sequence é o `ghostty-vt`; aqui só se converte o snapshot.
