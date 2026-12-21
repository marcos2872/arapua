# `motion` — movimento com propósito (alias `animate`)

Objetivo: fazer mudanças de estado espaciais e feedback claros com movimento curto, funcional e
respeitoso de "reduzir movimento". Leia `reference/motion.md` e `reference/performance.md`.

## Processo

1. **Inventarie o movimento atual:** transições/animações do escopo (código + tokens), duração,
   easing, o que dispara, se bloqueia interação, se tem guarda de reduced motion. Rode
   `scripts/uiux scan` para durações >400 ms.
2. **Liste só o que merece movimento:** feedback (hover/press/foco), entrada/saída de popover/
   painel/sidebar/toast/overlay, mudança espacial (expansão/colapso/detalhe), estado de carregamento.
   Remova loops decorativos, bounce/elastic, parallax, shimmer global, animação de texto/listas
   grandes e reflow caro (terminal/editor reflow só depois de assentar).
3. **Defina tempos/easing:** feedback 70–150 ms (≤100 ms em hover/press); popover/menu 120–200;
   painel/sidebar 150–250; overlay/modal 150–300; >400 ms só excepcional. Ease-out na entrada,
   saída ~0,75× mais rápida; mesmo tipo de transição com mesmo par em todo o app. Foco não anima
   (ou ≤80 ms). Arrasto de divisor/sidebar 1:1 sem atraso.
4. **Choreografia:** direção consistente com origem (popover vem do gatilho; painel da direita vem
   da direita; toast do canto onde vive); no máximo **um** momento assinatura; animar opacidade/
   transform (barato) em vez de layout; não bloquear interação; interrompível/cancelável.
5. **Loading:** 0–100 ms sem indicador; 1–10 s spinner/indicador + gerúndio; >10 s progresso
   determinado/cancelar; skeleton só com layout conhecido e espera >~200–300 ms; spinner em botão
   só para I/O; nada de spinner instantâneo/skeleton piscando; progresso honesto.
6. **Reduced motion:** ler preferência do SO e/ou opção no app; substituir slide/scale/spring/parallax
   por fade curto ou corte; desligar shimmer/auto-scroll/loops/pulso; **manter** feedback essencial
   e estado final; testar com a preferência ligada em todas as telas. Não execute "kill global" que
   apague feedback útil.
7. **Performance:** meça quadro nos cenários com animação (60 fps = 16,6 ms; 120 Hz = 8,3 ms); nada
   de trabalho/I/O na thread de UI; pause off-screen/minimizado; se derrubar frames, simplifique.
8. **Verifique:** app rodando (ou capturas/filmstrip), reduzir movimento ligado/desligado, interação
   durante a transição, foco imediato, arrasto 1:1, durações dentro da faixa.

## Regras

- Movimento nunca é único portador de significado nem esconde lentidão; se não explica a mudança,
  remova.
- Não anime interação frequente de forma lenta; não adicione animação a pedido de "deixar mais
  vivo" sem função.
- Não quebre acessibilidade/60 fps para "fluidez"; prefira corte/fade a animação cara.

## Saída

Tabela curta transição → duração/easing (antes/depois), o que foi removido, como reduced motion foi
tratado, medição/verificação executada e o que não foi verificado.
