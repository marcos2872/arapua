# `typeset` — tipografia e ícones

Objetivo: melhorar hierarquia, legibilidade, escala, truncamento e consistência tipográfica, sem
trocar a identidade do produto. Leia `reference/typography.md` e `reference/anti-patterns.md`.

## Processo

1. **Inventarie o que existe:** tokens/constantes de fonte, famílias, tamanhos, pesos, alturas de
   linha, medidas, truncamentos e uso de mono no escopo; confira tokens vs. literais soltos
   (scripts `inventory`/`scan`).
2. **Defina o sistema se não houver:** ≤2 famílias (UI + mono), ≤6 tamanhos nomeados por papel
   (`caption` 11–12, `body` 13–14, `body-strong`, `title` 16–20, `display` 24–32), ≤3 pesos
   (400/500/600), line-height 1,35–1,5 corpo / 1,2–1,35 UI densa, escala ~1.125–1.2, medida de
   texto 50–75ch. Use tokens existentes quando houver; crie papel novo só se faltar.
3. **Hierarquia:** máximo ~3 níveis competindo; combine tamanho+peso+contraste+espaço; mais espaço
   acima de título que abaixo; títulos curtos e claros; texto de apoio em contraste AA (nunca cinza
   claro ilegível).
4. **Corpo/UI:** corpo 12–14 px; nenhum texto essencial <11 px (não use 9–10 px para conteúdo);
   evite itálico/ALL CAPS em UI; sentence case consistente; labels/botões com peso adequado (não
   fracos demais); medir com copy real e em 200% de escala.
5. **Tratamento de texto:** truncar só onde aceitável com `…` + tooltip/valor completo; nunca
   cortar erro/ajuda/ação — quebre linha ou cresça; títulos balanceados quando possível; evitar
   palavra órfã em botão/aba; números tabulares em tabelas/contadores; datas/números/moeda via
   locale; mono para código/dados/atalhos, não como decoração.
6. **Ícones:** um conjunto, grade/traço consistentes, 16/20/24; ícone-botão com nome acessível +
   tooltip; decorativo oculto de AT; nenhum emoji/glifo como ícone; não pintar ícones decorativos
   com cores sem significado.
7. **Acessibilidade:** contraste dos textos (inclusive placeholder/desabilitado) nos dois temas;
   escala 200% sem corte/sobreposição; alturas de controle acomodam fonte maior; fallback para
   CJK/emoji; textos localizáveis com +30–40%.
8. **Verifique:** app/screenshot claro/escuro, 200%, janela mínima; squint test; truncamento e
   tooltip; scripts de literais; confira que nenhum componente usa tamanho fora da escala.

## Regras

- Não introduza fonte decorativa/nova família sem brief; não mude a voz tipográfica global num
  pedido pontual.
- Não resolva layout apertado diminuindo fonte abaixo do mínimo; não substitua contraste por peso
  fraco.
- Preserve tokens existentes; se normalizar escala, atualize todos os usos e documente.

## Saída

Sistema/valores usados, arquivos/tokens alterados, truncamentos/medidas corrigidos, verificação
(200%, contraste, claro/escuro) e o que não foi verificado.
