---
name: arapua
description: Centro de comando nativo para agentes de código em paralelo
colors:
  hive-black: "#0E0E10"
  hive-surface: "#161618"
  hive-surface-hover: "#1F1F23"
  hive-border: "#6A6A76"
  shell-text: "#E6E6E9"
  shell-muted: "#8A8A93"
  honey-amber: "#F2A33C"
  terminal-void: "#0A0A0C"
  terminal-ink: "#D8D8DC"
  terminal-selection: "#3A4A6B"
  alarm-red: "#EC565B"
  caution-gold: "#E5A50A"
  signal-green: "#46A758"
  agent-blue: "#4C8DFF"
typography:
  terminal:
    fontFamily: "JetBrainsMono Nerd Font, JetBrains Mono, Noto Color Emoji, Symbols Nerd Font Mono, DejaVu Sans Mono"
    fontSize: "13px"
    lineHeight: 1.4
rounded:
  hairline: "2px"
  micro: "3px"
  sm: "6px"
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
    backgroundColor: "{colors.hive-surface-hover}"
    textColor: "{colors.shell-text}"
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 12px"
  button-quiet:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-text}"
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
    rounded: "{rounded.sm}"
    height: "28px"
    padding: "0 8px"
  list-row:
    textColor: "{colors.shell-text}"
    rounded: "{rounded.sm}"
    height: "30px"
    padding: "0 8px"
  list-row-selected:
    backgroundColor: "{colors.honey-amber}"
    textColor: "{colors.hive-black}"
    rounded: "{rounded.sm}"
    height: "30px"
  tab-selected:
    backgroundColor: "{colors.hive-surface}"
    textColor: "{colors.shell-text}"
    padding: "0 12px"
---

# Design System: arapua

## Overview

**Creative North Star: "A Colmeia de Comando"**

O arapua parece uma colmeia vista de dentro: uma carapaça quase preta, células de favo separadas
por linhas de 1 px e o âmbar do mel marcando onde está o foco, a escolha e o cursor. Nada é
decorativo. A janela é um instrumento de trabalho — um terminal nativo em GPU (Rust + GPUI) que
organiza vários agentes de código em paralelo — e a interface recua para deixar o conteúdo do
terminal ocupar o centro.

Este é um sistema **Operate**: a pessoa está executando uma tarefa, não sendo persuadida. A
ambição aparece como precisão e contenção, nunca como espetáculo. O tema escuro é o da marca (o
mesmo `#0E0E10` do ícone); o claro é uma variante completa com os mesmos papéis e o âmbar
escurecido para manter contraste. A superfície é sempre plana: separação vem de borda fina e
camada tonal, não de sombra ou gradiente.

O sistema é expresso em Rust, não em CSS: `crates/arapua/src/theme.rs` é a única fonte de cor e
medida (`Palette` + constantes), e `crates/arapua/src/ui/kit/` é a única fonte dos desenhos de
componente. Os tokens deste documento espelham esses valores.

**Key Characteristics:**
- Escuro primeiro; âmbar como único acento, reservado a sinal.
- Bordas de 1 px e raio de 6 px; zero gradiente, zero ornamento.
- Camadas tonais (`background` → `surface` → `surface_hover`) no lugar de sombra.
- Tipografia pequena e uniforme: 14 px de corpo, 12 px de rótulo, mono no terminal e em campos técnicos.
- O terminal é o conteúdo; todo o resto é cromo quieto.

## Colors

Uma paleta de ferramenta noturna: neutros quentes quase pretos e um âmbar de mel que carrega toda a
intenção.

### Primary
- **Âmbar de Mel** (`{colors.honey-amber}`): o acento da marca. Foco de campo, seleção de lista,
  aba ativa (borda superior), cursor do terminal, botão primário, badge e destaque de paleta. Nunca
  é fundo de área grande.

### Neutral
- **Carapaça da Colmeia** (`{colors.hive-black}`): fundo da janela e texto sobre o âmbar.
- **Superfície do Favo** (`{colors.hive-surface}`): painéis, sidebar, barra de título, cartões modais.
- **Favo sob o Ponteiro** (`{colors.hive-surface-hover}`): hover de botões, linhas e chips; fundo de
  botão secundário.
- **Linha do Favo** (`{colors.hive-border}`): borda de 1 px entre regiões, divisores e contorno de
  cartões.
- **Textura da Cera** (`{colors.shell-text}`): texto principal.
- **Pólen Apagado** (`{colors.shell-muted}`): rótulos, texto secundário, estado vazio, ícones em repouso.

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
**The Honey Is a Signal Rule.** Âmbar só aparece quando há foco, seleção, cursor ou destaque. Se
não há sinal, não há âmbar.

**The One Palette Rule.** Toda cor sai de `Palette`; hex solto em componente é bug. A variante
clara usa os mesmos papéis (âmbar `#8F5A00`, fundo `#F4F4F7`, superfície branca) — o âmbar claro é
mais escuro para passar AA como texto nos três fundos.

## Typography

**Body / UI Fonts:** sans do sistema, herdada do GPUI (o app não fixa família de UI); a escala é em
`rem`, com base configurável (16 px padrão, 12–20), então 14 px de corpo e 12 px de rótulo são
proporcionais à preferência da pessoa.

**Label-Mono Fonts:** `JetBrainsMono Nerd Font` com fallback para `JetBrains Mono`, emoji e símbolos
(o terminal e campos de caminho/comando). É a mono que o Ghostty usa aqui; sem os fallbacks, ícone
de TUI e logo de agente viram buraco.

A tipografia é um instrumento, não uma voz: sem display, sem negrito ou itálico na UI (peso e estilo
existem só no conteúdo do terminal, como atributos de célula). Hierarquia se faz por tamanho,
cor e espaço.

### Hierarchy
- **Title** (14 px, texto principal): títulos de seção, cabeçalhos de cartão, nome de aba, linhas de lista.
- **Body** (14 px, texto principal): conteúdo padrão de botão, campo e linha.
- **Label** (12 px, texto apagado): rótulo de controle, detalhe de linha, atalho, rodapé de modal.
- **Micro** (9–10 px): inicial do agente na marca de 14 px, contagem de notificação, ícone dentro de chip.
- **Terminal** (mono 13 px, altura de linha 1,4): a grade; 0,6 em de avanço por célula na estimativa.

## Layout

Janela de três colunas: sidebar fixa, detalhe elástico e inspetor opcional.

- **Barra de título** 40 px; **strip de abas** 34 px; **barra de status** 24 px; **divisor de split** 4 px.
- **Sidebar** 180–520 px, padrão 260, arrastável e persistida em `config.json`.
- **Inspetor** 240–720 px, padrão 320; flutua sobre o workspace estreito (máx. 420) quando sobram menos de 360 px para o terminal.
- **Paleta de comandos** 560 px de largura, no máximo 9 itens; **menu principal** 264 px; **cartão modal** 420 px; **lista de bases do diálogo de worktree** rola além de 112 px; **coluna de navegação de Configurações** 200 px.
- **Ritmo de espaço** 4 / 8 / 12 / 16 px (`XS`, `S`, `M`, `L`), sempre par; padding de terminal 8 px.
- **Caixas de controle**: 24 px (pequeno), 28 px (padrão), 30 px (linha de lista), 28 px (botão quadrado de ícone); ícone 16 px, 13 px dentro de chip.
- Layout é flexbox do GPUI (sem grid, sem CSS): colunas com `flex_1` + `min_w(0)` + `truncate` para texto longo, e `flex_none` no grupo de ações.

## Elevation & Depth

Plano por padrão, com profundidade tonal. A hierarquia de camadas é só de cor:

1. `{colors.hive-black}` — fundo da janela e do terminal.
2. `{colors.hive-surface}` — painéis, cartões, barras.
3. `{colors.hive-surface-hover}` — o que está sob o ponteiro.

Overlays usam o véu `rgba(0,0,0,0.69)` (`OVERLAY_SCRIM`) atrás de diálogos; a paleta de comandos e
o popover do menu flutuam com `shadow_lg` do GPUI. Não existe vocabulário próprio de sombra: nada
de elevação falsa em botão, cartão ou linha.

**Shadow Vocabulary**
- `shadow_lg` (GPUI): só em camada flutuante sem véu (paleta de comandos).

**The Flat Cell Rule.** Se um elemento precisa parecer mais importante, muda a cor ou a borda; não
ganha sombra.

## Shapes

- **Raio padrão 6 px** (`RADIUS_SM`): botões, chips, campos, linhas de lista, cartões modais, abas de fechar.
- **Micro-raios 3 px e 2 px**: marcas minúsculas e detalhes de texto.
- **Pílula** (`rounded_full`): marca de agente de 14 px (raio = metade) e pontos de estado.
- **Bordas de 1 px** são a linguagem: contorno de cartão, separador, contorno de botão, borda superior da aba ativa.
- **Molduras do terminal não usam a fonte**: `U+2500`–`U+259F` são desenhados como retângulo de célula inteira (`ui/box_draw.rs`), com traço de 1 px; diagonais ficam na fonte.
- Formas são contidas: nada de cartão dentro de cartão, nada de raio grande.

## Components

**Botões.** A única fonte é `kit/button.rs`; seis variantes (`primary`, `secondary`, `quiet`,
`selected`, `danger`, `ghost`) e três tamanhos (`sm` 24, `md` 28, `square` 28×28). Fundo, texto e
borda vêm da variante; o rótulo entra sempre (no quadrado, o próprio sinal `−`, `+`, `×`). Hover:
as variantes preenchidas escurecem (opacidade 0,9), `quiet`/`ghost` trocam para `surface_hover` com
texto principal. Desabilitado: superfície, texto apagado e borda. Carregando: spinner no lugar do
ícone e clique bloqueado.

**Botão de ícone.** Quadrado de 28 px, só ícone de 16 px, hover com fundo `surface_hover` e texto
principal; com dica (tooltip) e variante de carregamento. Consome o `mousedown` para a barra de
título não arrastar a janela.

**Chip e selo.** Chip discreto: ícone de 13 px + texto de 12 px em `shell-muted`. Selo: texto de
12 px na cor pedida, com borda de 1 px e padding 4 px. Filtro: ligado usa fundo `surface_hover` e
texto âmbar; desligado, fundo de superfície e texto apagado.

**Campo de texto.** Caixa de 28 px, raio 6, fundo do tema, borda `hive-border` em repouso e âmbar
quando focado; dica em texto apagado quando vazio. O cursor é uma barra de 1×14 px que pisca em
530 ms, a mesma fase do cursor do terminal. Texto longo trunca na borda.

**Linha de lista.** 30 px de altura, padding 8, raio 6, texto de 14 (ou 12 na compacta). Estados:
normal, focada (`surface_hover`), selecionada (fundo âmbar, texto na cor do fundo), desabilitada
(texto apagado) e perigo (texto vermelho). Detalhe e atalho à direita em 12 px; detalhe pode ir
abaixo do título (linha cresce 8 px).

**Modal.** Véu `rgba(0,0,0,0.69)` para diálogo que não fecha no clique de fora; `backdrop`
transparente que fecha para menus e paleta. Cartão `hive-surface` com borda de 1 px e raio 6;
cabeçalho com título de 14 px e `×` ghost; rodapé com dica de 12 px à esquerda e ações à direita.

**Segmented e stepper.** Grupo de escolha exclusiva em botões `quiet`/`selected` de 24 px; stepper
`[−] valor [+]` com pontas desabilitadas no limite e valor de 56 px.

**Abas.** Altura cheia do strip de 34 px, padding horizontal 12, texto de 14. Selecionada: fundo
`hive-surface`, texto principal e borda superior âmbar de 1 px; as demais: fundo da janela, texto
apagado, borda `hive-border`. Fechar é um alvo de 24 px (ícone de 10 px) com raio 6.

**Barra de título.** 40 px, fundo de superfície, borda inferior de 1 px. À esquerda menu e nome;
chips de worktree/branch e conta do GitHub no meio/direita; controles de janela de 28 px. Arrasta a
janela; duplo clique maximiza.

**Terminal.** Fundo `terminal_void`, padding 8, mono 13 px com altura de linha 1,4. Cursor é bloco
âmbar (texto na cor do fundo quando sob ele); seleção usa `terminal-selection`. A grade é o conteúdo
da janela: ocupa todo o resto depois da barra de título, strip e status.

**Barra de status.** 24 px, texto de 12 px apagado, borda superior de 1 px; mensagem truncada à
esquerda e medição de quadro colorida à direita (verde na meta, âmbar/vermelho fora).

**Marca de agente.** Círculo de 14 px, cor = estado de presença (ocioso apagado, trabalhando azul,
aguardando ouro, concluído verde, erro vermelho), inicial de 9 px ou ícone de 10 px na cor do fundo.
Um por agente, nunca um por aba.

**Inspetor e paleta.** Coluna à direita com divisor arrastável e chip de troca de painel; paleta de
560 px com linhas de lista e dica de atalho, filtrada em tempo real.

## Do's and Don'ts

### Do:
- **Do** tirar toda cor e medida de `theme.rs` (`Palette` + constantes); componente recebe `&Palette`.
- **Do** usar o kit para todo desenho repetido (botão, campo, modal, lista, chip, seção, segmentado, stepper).
- **Do** manter borda de 1 px, raio de 6 px e camada tonal como linguagem de separação.
- **Do** reservar o âmbar para foco, seleção, cursor e destaque.
- **Do** truncar texto longo com `flex_1` + `min_w(0)` + `truncate` + `whitespace_nowrap` e `flex_none` no grupo de ações.
- **Do** dar id único a elemento repetido, com o id do dono embutido (`pane-new-tab-{pane_id}`).
- **Do** desenhar moldura de terminal como retângulo de célula (`U+2500`–`U+259F`), não como glifo.
- **Do** escrever a UI em pt-BR e os identificadores de código em inglês.

### Don't:
- **Don't** usar hex ou `px` solto num componente; se o valor não existe no tema, ele não existe.
- **Don't** criar um botão, chip ou modal de uma tela só: variante nova entra no kit.
- **Don't** usar gradiente, sombra em elemento estático, raio grande ou cartão dentro de cartão.
- **Don't** preencher área grande com âmbar nem usar acento como decoração.
- **Don't** duplicar a mesma linha numa seção "ativas": o estado vive na própria linha.
- **Don't** misturar família de fonte: sans do sistema na UI, mono do terminal só no terminal e em campos técnicos.
- **Don't** redesenhar o emulador: quem interpreta escape sequence é o `ghostty-vt`; aqui só se converte o snapshot.
