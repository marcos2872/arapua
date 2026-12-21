# `adapt` — janela, DPI, multi-monitor e plataformas

Objetivo: fazer o layout e o comportamento funcionarem em tamanhos de janela, escalas, monitores e
plataformas diferentes, sem fórmulas "web responsivo" transplantadas. Leia `reference/platform.md`,
`reference/layout.md` e `reference/accessibility.md`.

## Processo

1. **Levante os cenários:** SOs alvo e convenções (controles de janela, modificadores, menu, ordem
   de botões); tamanhos mínimos/estado típico (metade de tela, 1280×800, 1440×900, 1920×1080,
   maximizado, monitor vertical); DPI 100–200% e monitores mistos; escala de fonte 100–200%;
   RTL/pseudolocale se produto internacional.
2. **Defina limites e regra de reflow:** largura/altura mínima operável; quando sidebar colapsa/
   vira overlay; quando inspetor fecha/sobrepõe; quando painéis empilham; quando toolbar vai para
   overflow; quando tabela rola horizontalmente ou esconde colunas; truncamento com `…` + tooltip.
3. **Janela e sistema:** redimensionável; lembrar tamanho/posição/larguras/visibilidade por
   contexto; restaurar sem sair da área visível; diálogo no monitor pai; controles/hit ≥32 px;
   duplo clique maximiza; área arrastável; menu de janela no clique direito; não imitar chrome de
   outro SO; atalhos/ordem de botões conforme plataforma (ver `reference/platform.md`).
4. **DPI/multi-monitor:** px lógicos + render nítido em escala; imagens @2x/SVG; janela arrastada
   entre monitores re-renderiza; fontes/ícones nítidos em 125/150/175/200%; fractional scaling
   Wayland; não posicionar fora da tela ao desconectar monitor.
5. **Texto e acessibilidade:** suportar texto 200% e fonte do SO sem sobreposição/corte; alturas
   acomodam; reflow em janela estreita (~320–480 px de conteúdo útil); testar com títulos longos.
6. **RTL/i18n:** layout lógico start/end; espelhar ícones direcionais (não logos/checks); não
   concatenar frases; plural/declinação; +30–40% de comprimento; datas/números por locale; IME.
7. **Verifique de verdade:** capture a janela nos tamanhos/escalas disponíveis, nos dois temas, com
   conteúdo hostil (nomes longos, 0/1/muitos); troque monitor/DPI se possível; rode teclado/foco;
   declare plataformas que não testou.

## Regras

- Não use breakpoints de página web como regra; a unidade é janela/painel/DPI/texto.
- Não sacrifique acessibilidade (alvos, contraste, foco) para caber; não oculte ação primária em
  janela pequena (pode ir para menu/overflow, nunca sumir).
- Não desligue redimensionamento da janela principal; não crie layout separado por plataforma sem
  necessidade — convenção onde precisa, identidade compartilhada.

## Saída

Cenários verificados (tamanho/DPI/tema/plataforma), regras de reflow/limites definidas, arquivos
alterados, e o que não foi verificado (ex.: macOS/Windows sem máquina).
