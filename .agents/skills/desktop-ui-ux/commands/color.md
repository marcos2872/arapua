# `color` — cor, temas e contraste (alias `colorize`)

Objetivo: garantir que a cor seja um sistema semântico, com contraste AA, temas claro/escuro
completos e identidade contida. Leia `reference/color.md`, `reference/design-tokens.md` e
`reference/anti-patterns.md`.

## Processo

1. **Inventarie tokens/cores:** arquivo de tokens/tema, literais de cor em componentes
   (`scripts/uiux scan`), pares usados (texto/superfície, muted/surface-hover, danger/surface,
   on-accent/accent, foco, borda, seleção), temas existentes (claro/escuro/sistema/alto contraste).
2. **Verifique o contraste real:** rode `scripts/uiux contrast --tokens <arquivo>` com pares
   configurados ou `--fg/--bg`; cubra **todos os temas e estados** (default/hover/focus/disabled/
   seleção). Texto ≥4,5:1; grande ≥3:1; UI/ícones/foco ≥3:1. Não estime no olho.
3. **Estruture papéis semânticos** se faltar: `bg/surface/surface-hover/border/text/text-muted/
   text-disabled/accent/on-accent/focus-ring/selection/danger/warning/success/info/scrim`. Um
   nome por intenção; tema troca o valor, componente usa o papel. Corrija literais soltos (ou
   configure exceções documentadas para o arquivo de tokens).
4. **Disciplina de acento:** 1 acento (talvez 1 secundária) para ação primária/seleção/foco/estado
   ativo; fora disso, neutro. Remova acento/ícones coloridos decorativos, cards coloridos, fundos
   saturados competindo com conteúdo. Semânticas só para status, sempre com ícone/texto/forma.
5. **Temas:** desenhe claro e escuro (não inverta); superfícies em camadas (≤4 níveis); texto
   desabilitado/placeholder legível; imagens/SVGs adaptáveis; tema do sistema como default/opção;
   troca sem reiniciar/flash. Alto contraste/Increase Contrast e Reduce Transparency com fallback.
6. **Daltonismo:** estados/erros/seleção/diff/status combinam cor + forma/ícone/texto; evite
   vermelho/verde como único par; simule (protanopia/deuteranopia/tritanopia) nas telas críticas.
7. **Evite slop:** gradient text, glass/glow decorativo, sombra dura deslocada, paleta paralela,
   sombra+borda decorativas; elevação = borda ou sombra coerente; scrim de modal ~40–70%.
8. **Verifique:** app/screenshot claro/escuro/alto contraste; contraste calculado novamente após
   mudanças; foco visível; scripts sem literais críticos; estados hover/focus/danger testados.

## Regras

- Não troque a identidade/paleta global sem pedido/brief; se só um componente está errado, use o
  token correto em vez de criar cor nova.
- Não use cor como único sinal; não "resolva" contraste escurecendo tudo e perdendo hierarquia;
  não use cinza claro como minimalismo.
- Não altere tokens sem atualizar usos e `DESIGN.md` (se existir). Não introduza tema novo sem
  testar ambos.

## Saída

Pares/temas verificados (com números), tokens criados/corrigidos (arquivo), literais removidos,
decisões de acento/estado, verificação claro/escuro/alto contraste e o que não foi verificado.
