# `onboard` — primeiro uso, empty states e ajuda

Objetivo: fazer o usuário novo entender o app e realizar a primeira ação rápido, e fazer todo
vazio/erro/ajuda conduzir ao próximo passo sem ruído. Leia `reference/onboarding.md` e
`reference/copy.md`.

## Processo

1. **Mapeie o primeiro uso real:** como o usuário chega (primeira execução? abre arquivo/pasta?),
   qual é o "aha" e a primeira ação; o que existe hoje (tela inicial, tour, tooltips, docs).
2. **Tela/estado de primeira execução:** ação primária única óbvia + 1–2 alternativas + uma frase
   do que acontece; sem carrossel/modal obrigatório; sem pedir tema/fonte/preferências antes de
   usar; detectar/importar configuração quando possível; skip sempre funciona.
3. **Onboarding ativo (se necessário):** checklist curto (2–4 itens) pulável que desaparece ao
   concluir; ou tour opcional de 3–7 passos orientado à tarefa (não apresentação de features);
   lembrar que foi pulado/concluído; nunca repetir.
4. **Empty states tipados:** primeira vez (o que é, por que importa, 1 ação primária),
   limpo pelo usuário, filtro/busca sem resultado (limpar/ajustar), permissão/contexto, erro
   (distinto de vazio!). Ícone/ilustração pequena opcional; título curto + 1–2 frases; uma ação
   principal em botão; sem 3 CTAs competindo; sem marketing; em painel secundário pode ser 1 linha.
5. **Ajuda contextual:** tooltip com nome+atalho; hint curto em campo/conceito não óbvio; link "saiba
   mais"; cheatsheet de atalhos (`F1`/`?`/menu); Ajustes acessível. Docs pesquisável, por tarefa,
   escaneável, alcançável de dentro do app.
6. **Dicas de feature:** contextuais no momento em que fazem sentido, dismissíveis, não repetir;
   feature avançada via progressive disclosure; nada de "novidade!" persistente/badge decorativo.
7. **Verifique:** simule primeira execução (limpe estado/config em sandbox), estados vazios,
   filtro sem resultado, erro de carga, janela mínima, 200% texto, claro/escuro, teclado/foco e
   contraste; leia em voz alta como usuário novo (3–5 s para achar a ação).

## Regras

- Não adicione tour/tutorial/popup como reação a feature nova; prefira UX óbvia + dica contextual.
- Não esconda a única ação atrás de ilustração; não use empty state enquanto carrega ou quando
  falhou; não faça marketing/upsell em vazio/onboarding.
- Textos curtos, específicos, localizáveis; preserve privacidade (sem telemetria obrigatória).
- Se o produto já tem um onboarding funcional, refine em vez de substituir.

## Saída

Mudanças por estado/fluxo (arquivos), copy final, como o estado foi simulado/testado, o que não
foi verificado; se houver métrica/aha definido, diga qual é.
