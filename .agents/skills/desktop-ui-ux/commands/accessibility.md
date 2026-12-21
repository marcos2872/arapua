# `accessibility` — passe profundo de acessibilidade (alias `a11y`)

Objetivo: levar a tela/fluxo a **WCAG 2.2 AA + acessibilidade nativa** na prática, com evidência.
Leia `reference/accessibility.md`, `reference/audit-checks.md` e `reference/copy.md`.

## Processo

1. **Escopo e alvo:** liste telas/fluxos/componentes; plataformas e toolkit; o que o toolkit
   expõe de acessibilidade (árvore nativa? nomes/roles? foco?). Defina o nível alvo (AA).
2. **Contraste:** rode `scripts/uiux contrast --tokens ...` ou calcule por tokens; cubra texto,
   texto grande, ícones/controles/foco, placeholder/desabilitado, e **todos os estados/temas**
   (hover, focus, seleção, danger, surface-hover). Corrija tokens, não telas isoladas.
3. **Teclado/foco:** teste/inspecione jornada só com teclado: Tab/Shift+Tab lógico, setas em
   listas/árvores, Home/End, Espaço/Enter, Esc, `Ctrl/Cmd+F`, `Ctrl/Cmd+,`, `F6`/regiões, `Shift+F10`.
   Foco visível (≥2 px/3:1) e não obscurecido; overlay prende e devolve foco; foco inicial seguro;
   nenhum controle essencial só em hover/drag/duplo clique; drag com alternativa (2.5.7); atalhos
   não disparam durante IME nem roubam conteúdo; sem armadilha fora de modal; sem atalho global de
   caractere único sem off/remap.
4. **Alvos:** ≥24×24 (piso 2.5.8) ou espaçamento equivalente; preferir 28–32 desktop; ícone-botão
   com hit generoso; divisores com hit invisível ≥8–12 px; espaçamento entre vizinhos.
5. **Semântica/AT:** para cada controle: nome curto, papel, valor, estado, ação; decoração oculta;
   campos com label; listas/abas/menus com itens; texto estático fora do tab order; regiões/
   título da janela contextualizados; modais com título/descrição/estado modal; listas virtualizadas
   com contagem/posição; mudanças anunciadas sem mover foco; terminal/não-live-region.
   Se o toolkit não tem árvore nativa, documente como lacuna e proponha camada/ponte (ex.:
   AccessKit/APIs nativas) mantendo nome/role/estado no modelo desde já.
6. **Texto, escala e adaptação:** 200% de texto sem corte/sobreposição; reflow em janela estreita
   (~320 px de conteúdo); espaçamento de texto; alturas de controle acomodam fonte; DPI 100–200%;
   RTL/pseudolocale (+30–40%); IME/dead keys/ABNT2; nenhuma imagem de texto; contraste de estado.
7. **Cor não é único canal:** estado/erro/seleção/diff/agente com ícone/forma/texto; simule
   daltonismo nas telas críticas; foco/seleção distintos.
8. **Movimento, transparência, alto contraste:** reduced motion (fade/corte, feedback mantido),
   nada >3 flashes/s, auto-update/rotação >5 s pausável; high contrast/Increase Contrast (bordas
   2 px, sem depender de sombra/blur); reduce transparency com fallback opaco.
9. **Erros e status:** erro em texto, específico, com sugestão, junto à causa, preserva trabalho;
   foco no campo em erro; status/toast/erro anunciados sem roubar foco; erro crítico persistente e
   alcançável por teclado; confirmação/undo acessíveis; nada de time limit essencial sem extensão.
10. **Verifique de verdade:** listas/checklists; testes estáticos (contraste, alvos, strings, foco
    nas definições); runtime quando possível (Accerciser/UIA/Accessibility Inspector; E2E teclado;
    capturas claro/escuro/high contrast/DPI/reduced motion); manual obrigatório para declarar
    acessível (jornada só teclado, leitor de tela Orca/Narrator/NVDA/VoiceOver, zoom 200–400%,
    daltonismo, IME/RTL, erros). Declare o que não foi verificado.

## Regras

- Não "resolva" removendo foco/contraste/estado; não use `outline: none` sem substituto; não
  dependa de cor; não substitua texto por tooltip; não bloqueie teclado em campo de texto.
- Corrija na fonte (tokens/componentes/kit) quando o problema se repete; não só na tela mostrada.
- Não afirme conformidade AA sem cobrir os critérios aplicáveis e declarar limitações de teste.

## Saída

Checklist preenchido (o que passa, o que não, com arquivo:linha), achados P0–P3 com fix concreto,
o que foi medido/executado × não verificado, e Definition of Done atualizada para o escopo.
