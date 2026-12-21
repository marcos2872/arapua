# `delight` — personalidade sem ruído

Objetivo: dar caráter/memória ao produto em pontos específicos, sem virar decoração nem competir
com o trabalho. Leia `reference/minimalism.md`, `reference/motion.md` e `reference/anti-patterns.md`.

## Quando usar

- O app funciona, é limpo, mas parece "sem alma"/genérico; o usuário pede personalidade, um detalhe
  de marca ou momento memorável.
- Nunca como desculpa para adicionar ruído, animação infinita ou cor decorativa.

## Processo

1. **Defina a tese em 1 frase** (ex.: "precisão silenciosa com feedback físico sutil"; "calor
   editorial em estados vazios, nada no conteúdo"). Ela precisa caber no produto/domínio, não ser
   enfeite genérico.
2. **Escolha 1–2 momentos específicos:** resultado de uma ação importante (ex.: criar/concluir),
   transição de entrada de um painel, estado vazio de primeira vez, som/feedback opcional, detalhe
   de tipografia/ícone próprio, ilustração geométrica simples que explica. Não espalhe pelo app.
3. **Material e vocabulário:** use o que o sistema já tem (tokens, fontes, raios, ícones,
   movimento) e amplifique; **não** introduza paleta/fonte/componente novo sem brief. Prefira
   detalhe funcional (micro-feedback de progresso/sucesso, empty state com voz própria, transição
   direcional que explica origem).
4. **Contenção:** o momento é curto (≤300–500 ms raro), interrompível, não bloqueia, não repete, e
   funciona com reduced motion (fade/corte). Sucesso é proporcional; erro lidera com problema +
   recuperação, nunca com confete. Som só opt-in.
5. **Acessibilidade:** contraste/redução de movimento/foco/teclado preservados; animação não é
   único sinal; nada pisca/loop; não usar emoji/glifo como ícone.
6. **Verifique:** o momento funciona em claro/escuro, 60 fps, reduced motion, 200% texto,
   interrompido; não atrapalha quem usa todo dia (repetição vira atrito); não inflou o código/UI.

## Regras

- Se remover o detalhe não faz falta para a tarefa, ele só vale se for coerente e barato; se compete
  com o conteúdo, remova.
- Sem efeitos decorativos genéricos (confete, glow, bounce, parallax, mascote em todo lugar,
  "novidade!"); sem copy motivacional/buzzword; sem hero-metric/kicker/gradient text.
- Respeite o brief: se o produto pede sobriedade, personalidade vem de precisão e micro-detalhes,
  não de espetáculo.

## Saída

Tese + os momentos escolhidos (o que muda, onde, duração/comportamento), arquivos, verificação
(reduced motion, temas, 60 fps) e o que ficou de fora deliberadamente.
