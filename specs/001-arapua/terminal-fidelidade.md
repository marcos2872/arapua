# Terminal com fidelidade nativa

Objetivo: o terminal do arapua se comporta como o terminal nativo do sistema, para **qualquer**
aplicação (pi, lazydocker, btop, vim, htop), não para um conjunto de casos conhecidos.

Regra de ouro: nada de lista de estilos "suportados". O que o `ghostty-vt` diz que a célula é, nós
desenhamos. O nosso código é adaptador, não emulador.

## Situação medida

O que já fecha com o terminal nativo, e o que ainda não. "Fechado" aqui quer dizer que o
emulador reporta e o desenho mostra — nenhum estilo descartado em silêncio.

| Requisito | Situação |
|---|---|
| Cores 16/256/truecolor, default fg/bg | fechado: `Cell.fg/bg` resolvidos; 16 cores xterm fixas (decisão 2) |
| Respostas a query (DA1/DA2, OSC 4/10/11, kitty, DECRQM, CPR) | fechado: `pump` devolve o `PtyWrite` à PTY |
| bold, dim, italic, underline, reverse, strikethrough, hidden | fechado |
| Estilo do sublinhado (SGR 4:1..4:5: reto, duplo, ondulado, pontilhado, tracejado) | fechado no grid; o desenho mostra reto e ondulado (o GPUI só tem esses dois) |
| blink de **texto** (SGR 5) | fechado: apaga o glifo na fase escura do pisca do cursor (530 ms), fundo não pisca |
| Largura de célula (CJK, emoji, combinantes) | fechado: 2 colunas + espaçador, que não é desenhado |
| Alinhamento da grade | fechado: métrica medida na fonte e avanço forçado por coluna |
| Moldura e bloco (`U+2500`–`U+259F`: `─│┌┼╔═║`, `▀▄█▌░▒▓`) | fechado: desenhados pelo app (`ui/box_draw.rs`), não pela fonte |
| Fallback de fonte (emoji, símbolos, nerd font) | fechado: JetBrainsMono Nerd Font (instalada por `make fonte`) → JetBrains Mono → Noto Color Emoji → DejaVu |
| Cursor: forma (bloco/barra/sublinhado/vazado), pisca, cor, foco | fechado (DECSCUSR + pisca de 530 ms) |
| Scrollback | fechado: viewport deslocável e volta ao fim ao digitar |
| Seleção, copiar/colar | fechado por célula + Ctrl+Shift+C/V + *bracketed paste*; **seleção primária falta** |
| Mouse (clique, arrasto, roda) | fechado: repassado ao app quando ele pede |
| Teclado | fechado: encoder da crate (Alt, F1–F12, Shift+Tab, Ctrl+Espaço, DECCKM, kitty); Ctrl+letra cai no byte de controle quando o app liga o kitty e o encoder devolve vazio; tecla morta em composição não escreve o palpite ASCII do keycode físico (o `~` do ABNT2 não vira `'`) |
| OSC 52 (clipboard) | fechado |
| OSC 8 (hyperlinks por célula) | fechado: `Cell.link` via `GridRef::hyperlink_uri`, desenho em cor/underline e Ctrl+clique abre com esquema permitido (`http`/`https`/`mailto`/`file`) |
| Imagens do app (kitty gráfico: PNG e RGB/RGBA cru, três camadas de `z`, placeholder unicode) | fechado no protocolo básico: o `Grid` leva as placements e o `terminal_view` pinta; **falta** animação e sixel |
| IME / composição de texto | bloqueado: GPUI 0.2.2 só entrega `KeyDownEvent`/`KeyUpEvent` com `key_char` (sem evento de composição/IME); falta API upstream ou ponte nativa (ver §IME) |

### IME (T705, aberto)

O spike do GPUI 0.2.2 não encontrou evento de composição/IME na API pública: `on_key_down` recebe
apenas `Keystroke { key, key_char, modifiers }`; teclas mortas e layouts ABNT2 já chegam pelo
`key_char`, mas a janela de composição de IME (CJK, etc.) não é exposta nem há hook de
`preedit`/commit no `gpui`. Implementar um IME falso só no terminal divergiria da janela e do
foco de campo. Caminho escolhido: **aguardar API de IME no GPUI ou uma ponte nativa (Wayland
`text-input-v3`/X11 XIM) numa crate isolada** (FFI fora do workspace, `unsafe` proibido aqui).
Nada de implementação parcial: o app continua com `TERM=xterm-256color`, dead keys pt-BR
funcionando via `key_char`, e a lacuna fica registrada aqui e em `02` §11.

## Decisões

1. **Render pelo `ghostty-vt`**: usar a iteração de linhas/células da crate (atributos, largura,
   cursor) em vez de extrair campo a campo no `screen.rs`. `Screen` vira adaptador fino.
2. **Paleta**: 16 cores xterm fixas em `terminal` (independentes do tema, como num terminal real)
   + `theme.rs` só para o default fg/bg. É o que faz o app escolher suas próprias cores.
3. **Fontes**: pilha de famílias em `theme.rs`; mono do sistema primeiro, emoji/símbolos depois.
   Família é configuração, não constante espalhada. O padrão é a **JetBrainsMono Nerd Font**: sem
   os ícones dentro da fonte, TUI moderna (superfile, lazygit, nvim) sai sem ícone nenhum — o app
   não desenha ícone, quem resolve o glifo é o fontconfig.
8. **Moldura e bloco**: `U+2500`–`U+259F` não vão para a `ShapedLine`; viram retângulo na célula
   inteira. O glifo de fonte não cobre a célula (a altura da linha é 1,4× a fonte), então a
   vertical saía com fresta entre uma linha e a seguinte — moldura de TUI tracejada. O traço vai
   do centro até a borda com meia espessura de sobra, o que fecha o canto; pesado é 2,5× o leve;
   duplo são dois traços paralelos; tracejado corta em três riscos medidos na célula (meio-traço
   da esquerda + meio da direita não viram seis riscos). Diagonal `╱╲╳` fica na fonte e canto
   arredondado sai em ângulo reto (`shortcut:` em `box_draw.rs`).
4. **Cursor**: desenhado pelo arapua quando a aba está focada, respeitando forma/pisca do app;
   a posição vem do snapshot, nunca do "último texto escrito".
5. **Scrollback**: histórico no `Screen` (limite configurável), viewport deslocável sem mexer na
   grade viva; ao digitar, volta ao fim.
6. **Seleção/cópia**: seleção linear por célula (linha/coluna), cópia em texto puro preservando
   quebras; colar envia os bytes ao shell. A seleção é **ancorada no texto**, não na viewport: as
   pontas são referências rastreadas do emulador (`TrackedGridRef`), então rolar, reflow do resize
   e poda do histórico levam o destaque junto com o conteúdo, e o texto copiado é o que estava
   marcado mesmo que ele tenha saído da tela (antes o destaque ficava parado enquanto o texto
   passava por ele, e copiar pegava o que estivesse embaixo). O texto sai de
   `format_selection_alloc` (plain, `unwrap` e `trim`), não do snapshot da viewport. Trocar de tela
   (`vim`, `less`) ou perder a referência na poda abandona a seleção.
7. **Mouse/OSC**: traduzir eventos de mouse para sequências xterm quando o app pedir. A grade
   trabalha em célula (0-based) e o encoder quer pixel da superfície: a posição vai no centro da
   célula em pixels, clampada na última (fora da grade o evento é descartado). A célula vai em
   **pixel inteiro** — o `EncoderSize` só aceita `u32` e a célula medida é fracionária (8,5 ×
   18,2), então sem arredondar o clique derivava ~1 coluna a cada 16 (coluna 100 chegava como 107).
   **Shift não repassa**: arrasto, roda e botão direito voltam a ser seleção, histórico e clique
   do app da aba, como no Ghostty. O botão direito sem Shift abre o card de contexto (copiar e
   colar) no ponteiro, mesmo com o app pedindo mouse.
   Com o app pedindo mouse, o ponteiro sobre a grade é a **seta** (o que está lá é UI dele); sem
   mouse é **I-beam**, porque a interação da grade passa a ser selecionar texto. OSC 52 liga no
   clipboard do sistema.
9. **Imagens do app**: o emulador já guarda o que chega em `APC _G` (kitty gráfico); o arapua só
   desenha o que ele guardou. A lista do quadro sai do **estado de render** do emulador
   (`ImageIterator`), não do armazenamento: é ela que resolve os *placeholders unicode*
   (`U+10EEEE`, o que o superfile usa — uma faixa da imagem por linha de células), o
   deslocamento dentro da célula e o recorte de cada faixa. O snapshot (`Grid::images`) leva id,
   geração dos pixels, célula, deslocamento, destino em pixels, recorte e camada (`z`); o desenho
   usa textura do GPUI (`paint_image`) nas três camadas — atrás do fundo, entre fundo e texto, e
   por cima do texto (o padrão do protocolo). Consequências que ficaram no código:
   - os pixels são copiados **uma vez por `(id, geração)`** (`collect_images`): o emulador
     invalida a imagem a cada `vt_write`, e reler dezenas de MB por quadro derrubaria o desenho;
   - o `RenderImage` também fica em cache, por aba, geração e recorte: o GPUI indexa o sprite
     atlas pelo id da textura, então recriá-la a cada quadro reenviaria a imagem (e a prévia do
     gerenciador muda de imagem o tempo todo). O recorte entra na chave porque o placeholder
     unicode chega fatiado — uma textura por linha de células;
   - a expulsão do atlas é **LRU por uso e por bytes**: 256 texturas ou 128 MB de RGBA, o que
     vier primeiro, sempre a mais antiga — e a textura pedida agora **nunca** sai (senão uma
     imagem grande sozinha na tela seria recriada e reenviada a cada quadro). As outras do mesmo
     quadro ainda são evictáveis: um quadro com imagens somando mais que o orçamento volta a
     fazer churn (`shortcut:` em `expulsar`). Contar só texturas não bastava: um print 2059×1406
     ocupa 11,6 MB de pixels no atlas;
   - aba fechada devolve as texturas dela (`TerminalImages::podar`) — chamado quando uma aba
     fecha (`forget_closed_terminals`), não a cada quadro, que seria alocar o conjunto de abas a
     60 fps. Sem isso, cada arquivo navegado com prévia deixaria a textura na GPU até a expulsão
     por orçamento;
   - a célula do placeholder **não** vira glifo (`cell_of` limpa o `U+10EEEE` e os diacríticos).
     Sem isso a prévia da TUI vira uma parede de `@`;
   - o armazenamento de imagem sobe para 320 MB por tela, o mesmo default do Ghostty: com os
     10 MB da crate um print de tela 2059×1406 em RGBA (11,6 MB) era recusado em silêncio;
   - RGBA → **BGRA** por pixel, porque é o que o `paint_image` espera (o `img.rs` do GPUI faz o
     mesmo swap ao carregar arquivo);
   - a sessão exporta `TERM_PROGRAM=ghostty`: superfile, yazi, chafa e o TUI do pi só escolhem o
     kitty gráfico quando reconhecem o terminal pelo nome — eles **não perguntam antes** (o yazi
     até tenta o probe `APC _G a=q`, mas os outros não). `TERM_PROGRAM_VERSION` é a versão do
     `libghostty-vt` em uso (`terminal::versao_do_emulador`), não a do arapua: quem gateia
     recurso por versão vê uma versão coerente com o que o emulador implementa. `TERM` continua
     `xterm-256color`: trocar para `xterm-ghostty` exigiria instalar o terminfo, senão o app cai
     em `dumb`;
   - o `kind` do placement (`fixed`/`virtual`/relativa) não é consultado: a geometria vem do
     estado de render já resolvida, a mesma que o renderer do Ghostty usa. Filtrar por `kind`
     perderia as relativas, que o `kitten icat` usa;
   - `shortcut:` imagem parcialmente fora da tela é cortada pelo `overflow_hidden` do painel
     (o recorte do programa é respeitado; o da viewport é o clip). Trocar quando a escala
     fracionária do Wayland exigir textura em pixel de dispositivo.
   **Sixel não entra**: o `libghostty-vt` não tem parser de sixel (só a capability no DA1) e a API
   de imagens é read-only, então sixel exigiria parser próprio e um modelo de placement paralelo.

## Estado

- [x] 1. Atributos completos + paleta xterm + default fg/bg (`07a1280`, paleta xterm em `84818a3`)
- [x] 2. Fonte com fallback de emoji/símbolos (`e984b92`)
- [x] 3. Cursor nativo: forma, pisca e foco (`de025de`; pisca no laço de leitura em `0f0deb7`)
- [x] 4. Scrollback e volta ao fim ao digitar (`02860b8`)
- [x] 5. Seleção, copiar e colar (`0ec8bc4`; *bracketed paste* em `0f0deb7`)
- [x] 6a. Mouse repassado ao app: clique, arrasto e roda (`954654a`; roda em `0f0deb7`)
- [x] 6b. OSC 52: clipboard do app para o sistema (`ded7185`)
- [x] 7. Respostas a query do app (DA1/DA2, OSC 4/10/11, kitty, DECRQM, CPR) e cores do tema
  (`84818a3`)
- [x] 8. Render fiel: métrica medida na fonte, avanço forçado por coluna, espaçador de glifo
  largo, desenho em `canvas` e snapshot incremental (`0f0deb7`)
- [x] 9. Teclado pelo encoder da crate: Alt, F1–F12, Shift+Tab, Ctrl+Espaço, DECCKM, kitty
  (`0f0deb7`)
- [x] 10. Ciclo de vida: aba fechada derruba o shell, falha de PTY vira mensagem, `pump` com teto
  por tick, resize igual não refaz trabalho (`0f0deb7`)
- [x] 11. OSC 8: hyperlinks por célula (`Cell.link` via `GridRef::hyperlink_uri`, cor/underline e Ctrl+clique com esquema permitido)
- [ ] 12. IME (composição de texto) — bloqueado em T705: ver §IME; depende de API do GPUI ou ponte nativa
- [x] 15. Menu de contexto no botão direito: copiar (só a seleção da aba do painel) e colar no
  painel clicado, itens desabilitados sem contexto; Shift+botão direito vai para o app da aba
- [x] 13. Moldura e bloco desenhados pelo app, sublinhado com estilo (SGR 4:x) e pisca de texto
  (SGR 5): `ui/box_draw.rs` + `terminal::Underline`
- [x] 14. Imagens do app: kitty gráfico (PNG e RGB/RGBA cru) desenhado nas três camadas de `z`,
  com cache de pixels por geração e de textura por aba (LRU por bytes, liberado ao fechar a aba);
  `TERM_PROGRAM`/`TERM_PROGRAM_VERSION` na sessão

## Como validar à mão (é o que os testes não pegam)

```sh
make dev
chafa -f kitty ~/uma-foto.png          # uma imagem, camada padrão
kitten icat ~/uma-foto.png             # PNG (decodificador da crate)
superfile                              # placeholder unicode: uma textura por linha
yazi                                   # relativa: prévia no painel
# com duas prévias grandes lado a lado, `ARAPUA_PROFILE=1 make dev` não pode registrar
# "quadro lento" (o atlas não pode entrar em churn)
```

## Revisão de 2026-12-14: o que estava errado e por quê

- **Respostas ao app (o que travava agente).** O emulador entrega o que o programa pergunta como
  `Event::PtyWrite` — DA1/DA2, OSC 4/10/11, kitty keyboard, DECRQM, posição do cursor — mas a fila
  de eventos só era lida para OSC 52 e **as respostas eram descartadas**. Sem resposta, agentes
  (pi, opencode, claude) e bibliotecas (Ink, ratatui, crossterm) concluem "terminal burro" e
  desligam cor, estilo e cursor. Agora `pump` escreve a resposta na PTY na hora, e `set_colors`
  alimenta o OSC 10/11 com as cores da UI.
- **Paleta.** As 16 cores ANSI passaram a ser as da xterm (decisão 2). Com a paleta do Ghostty
  (Gruvbox) o verde e o amarelo do `git diff` saíam quase iguais — parecia "sem cor".
- **Alinhamento.** A largura da célula vem de `TextSystem::advance` (não de 0,6 em chutado) e o
  desenho usa `shape_line(..., Some(largura))`, forçando cada glifo na sua coluna. Célula de
  continuação de glifo largo não é desenhada (a crate manda "do not render").
- **Desenho.** Um único `canvas` pinta fundos/cursor/seleção como retângulos e o texto como
  `ShapedLine` por trecho, em vez de uma `div` por trecho (eram ~9.300 por quadro numa tela cheia).
- **Snapshot.** Só as linhas que o `RenderState` marca como sujas são reconstruídas: sem mudança,
  um quadro custa ~2 µs (era ~1,3 ms).
- **Latência e ciclo de vida.** Poll de 8 ms (era 30), pisca agendada no próprio laço, `pump` com
  teto por tick, aba fechada derruba o shell e falha de PTY vira mensagem em vez de panic.

## Ordem de execução

Cada passo fecha com teste (na crate `terminal`, quando possível) + `make check` + validação visual
por screenshot no app.

1. Atributos completos + paleta xterm + default fg/bg.
2. Pilha de fontes com fallback (emoji/ícones).
3. Cursor nativo (forma, pisca, cor, foco).
4. Scrollback e viewport.
5. Seleção, copiar e colar.
6. Mouse e hyperlinks/OSC 52.
7. Respostas a query do app e cores do tema (sem isso nenhum agente liga cor).
8. Render fiel (métrica da célula, glifo largo, canvas, snapshot incremental).
9. Teclado pelo encoder da crate.

## Critérios de pronto

- `pi`, `lazydocker`, `btop`, `vim` e `htop` desenhados sem diferença visível do terminal do sistema.
- Nenhum estilo descartado em silêncio: se o emulador reporta, o desenho mostra.
- Regressão coberta por teste para cada item acima (grade, atributos, cursor, scroll, seleção,
  respostas de query).
- Um app que pergunta capabilities (DA1, OSC 10/11, kitty) recebe resposta e escolhe o próprio
  tema — vale para qualquer agente, não para uma lista de casos conhecidos.
- 16 cores ANSI iguais às da xterm: um `git diff` mostra verde e vermelho, não dois tons de
  amarelo.
