# Terminal com fidelidade nativa

Objetivo: o terminal do arapua se comporta como o terminal nativo do sistema, para **qualquer**
aplicação (pi, lazydocker, btop, vim, htop), não para um conjunto de casos conhecidos.

Regra de ouro: nada de lista de estilos "suportados". O que o `ghostty-vt` diz que a célula é, nós
desenhamos. O nosso código é adaptador, não emulador.

## Lacunas medidas

| Requisito | Hoje | Alvo |
|---|---|---|
| Cores 16/256/truecolor, default fg/bg | paleta xterm embutida; `Cell.fg/bg` resolvidos | idem |
| Respostas a query (DA, OSC 10/11, kitty, DECRQM, CPR) | devolvidas à PTY pelo `pump` | idem |
| bold, dim, italic, underline, blink, reverse, strikethrough, hidden | só bold | todos, lidos do emulador |
| Largura de célula (CJK, emoji, combinantes) | a largura reportada pelo emulador (2 colunas + espaçador) | idem, no desenho |
| Fallback de fonte (emoji, símbolos, nerd font) | mono do tema → Noto Color Emoji → Symbols 2 → DejaVu | idem, com o avanço forçado na coluna |
| Cursor: forma (bloco/barra/sublinhado), blink, cor | bloco, depende do app | DECSCUSR + pisca + cor do tema, sempre visível na aba focada |
| Scrollback | não existe | histórico + scroll por roda/teclado |
| Seleção, copiar/colar | não existe | seleção por célula, Ctrl+Shift+C/V + seleção primária |
| Mouse (clique, roda, arrasto) | não repassado | modos do xterm repassados ao app |
| Hyperlinks (OSC 8), clipboard (OSC 52) | não existe | repassar ao emulador |

## Decisões

1. **Render pelo `ghostty-vt`**: usar a iteração de linhas/células da crate (atributos, largura,
   cursor) em vez de extrair campo a campo no `screen.rs`. `Screen` vira adaptador fino.
2. **Paleta**: 16 cores xterm fixas em `terminal` (independentes do tema, como num terminal real)
   + `theme.rs` só para o default fg/bg. É o que faz o app escolher suas próprias cores.
3. **Fontes**: pilha de famílias em `theme.rs`; mono do sistema primeiro, emoji/símbolos depois.
   Família é configuração, não constante espalhada.
4. **Cursor**: desenhado pelo arapua quando a aba está focada, respeitando forma/pisca do app;
   a posição vem do snapshot, nunca do "último texto escrito".
5. **Scrollback**: histórico no `Screen` (limite configurável), viewport deslocável sem mexer na
   grade viva; ao digitar, volta ao fim.
6. **Seleção/cópia**: seleção linear por célula (linha/coluna), cópia em texto puro preservando
   quebras; colar envia os bytes ao shell.
7. **Mouse/OSC**: traduzir eventos de mouse para sequências xterm quando o app pedir; OSC 52 liga
   no clipboard do sistema.

## Estado

- [x] 1. Atributos completos + paleta + default fg/bg (`07a1280`)
- [x] 2. Fonte com fallback de emoji/símbolos (`e984b92`)
- [x] 3. Cursor nativo (forma, pisca, foco) (`de025de`)
- [x] 4. Scrollback e volta ao fim ao digitar (`02860b8`)
- [x] 5. Seleção, copiar e colar (`0ec8bc4`)
- [x] 6a. Mouse repassado ao app quando ele pede (`954654a`)
- [x] 6b. OSC 52: clipboard do app para o sistema (`ded7185`)
- [ ] 6c. OSC 8: hyperlinks por célula (precisa de `GridRef::hyperlink_uri`) e abrir no clique

### Fechado na revisão de protocolo (2026-12-14)

- **Respostas ao app**: o emulador entrega o que o programa pergunta como `Event::PtyWrite`
  (DA1/DA2, OSC 10/11 de cor, kitty keyboard, DECRQM, posição do cursor). Antes a fila de eventos
  só era lida para OSC 52 e **as respostas eram descartadas** — sem elas, agentes (pi, opencode,
  claude) e bibliotecas (Ink, ratatui, crossterm) concluem "terminal burro" e desligam cor e
  estilo. Agora `pump` devolve os bytes para a PTY na hora.
- **Cores do tema**: `Terminal::set_colors` alimenta o default fg/bg e o esquema escuro, para o
  OSC 10/11 reportar as cores reais da UI.
- **Paleta**: as 16 cores ANSI são as da xterm (decisão 2), não os tons do Ghostty — com a paleta
  Gruvbox o verde e o amarelo do git ficavam quase iguais.

### Fechado na revisão de render (2026-12-14)

- **Alinhamento**: a largura da célula vem de `TextSystem::advance` (não de 0,6 em chutado) e o
  desenho usa `shape_line(..., Some(largura))`, forçando cada glifo na sua coluna. Célula de
  continuação de glifo largo não é desenhada (a crate manda "do not render").
- **Desenho**: um único `canvas` pinta fundos/cursor/seleção como retângulos e o texto como
  `ShapedLine` por trecho, em vez de uma `div` por trecho (eram ~9.300 por quadro numa tela cheia).
- **Snapshot**: só as linhas que o `RenderState` marca como sujas são reconstruídas; sem mudança,
  o quadro custa ~2 µs (era ~1,3 ms).
- **Teclado, cola e mouse**: encoder do `ghostty-vt` (Alt, F1–F12, Shift+Tab, DECCKM, kitty),
  *bracketed paste* e roda repassada a quem pede mouse.
- **Pisca do cursor**: agenda no laço de leitura (530 ms), sem segundo timer.

## Ordem de execução

Cada passo fecha com teste (na crate `terminal`, quando possível) + `make check` + validação visual
por screenshot no app.

1. Atributos completos + paleta xterm + default fg/bg.
2. Pilha de fontes com fallback (emoji/ícones).
3. Cursor nativo (forma, pisca, cor, foco).
4. Scrollback e viewport.
5. Seleção, copiar e colar.
6. Mouse e hyperlinks/OSC 52.

## Critérios de pronto

- `pi`, `lazydocker`, `btop`, `vim` e `htop` desenhados sem diferença visível do terminal do sistema.
- Nenhum estilo descartado em silêncio: se o emulador reporta, o desenho mostra.
- Regressão coberta por teste para cada item acima (grade, atributos, cursor, scroll, seleção).
