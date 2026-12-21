# Movimento e transições

Movimento existe para **explicar mudança**: de onde veio, para onde foi, o que mudou de estado.
Se não explica, é decoração — e decoração compete com o trabalho. Movimento é curto, interrompível
e respeita reduzir movimento.

## 1. Onde movimento ganha seu lugar

- Feedback de interação: hover/press/focus (rápido, quase imperceptível).
- Entrada/saída de superfícies: popover, menu, painel, sidebar, toast, overlay/modal.
- Mudança espacial: item que abre em detalhe, painel que expande/recolhe, aba que troca de painel.
- Confirmação/atenção: pulso de "salvo", shake de validação (evitar se dramático), progresso.
- Carregamento: spinner/barra/skeleton honestos (não fingir progresso).

**Não use movimento** para: loops decorativos, pulso infinito, parallax/zoom em conteúdo de
trabalho, animar texto linha a linha em app Operate, bounce/elastic em controles, reflow caro a
cada quadro (ex.: terminal/editor refluindo durante arrasto — espere assentar), cobrir conteúdo
com tooltip animado, ou chamar atenção para coisas que o usuário não pediu.

## 2. Duração e easing

| Movimento | Duração | Easing |
|---|---|---|
| Hover, press, foco | 70–150 ms | ease-out / standard; feedback em <100 ms |
| Chip, toggle, tooltip, popover | 120–200 ms | ease-out (`cubic-bezier(0.2,0,0,1)` ou `(0.16,1,0.3,1)`) |
| Painel/sidebar/drawer | 150–250 ms | ease-out na entrada; saída ~0,75× da entrada |
| Overlay/modal/paleta | 150–300 ms | entrada ease-out, saída ease-in |
| Grande expansão/transição de layout | 250–400 ms | ease-in-out/emphasized |
| Momento assinatura (raro) | ~300–600 ms | coreografado, uma vez, não em interação frequente |
| Spinner | rotação contínua (~800 ms/volta) | linear; nunca em ação instantânea |
| Reduced motion | 0 ms ou fade ~80–120 ms | linear; corte/fade no lugar de slide/scale/spring |

Regras:
- **Nada >400 ms** em UI de trabalho sem motivo forte; interação frequente deve ser instantânea ou
  quase (hover/press ≤100 ms).
- Saída mais rápida que entrada; animar opacidade/transform (compositor) em vez de layout/width/
  height quando o toolkit permitir; nunca bloquear interação durante animação.
- Não anime foco (ou ≤80 ms); foco precisa aparecer imediatamente.
- UI de arrasto (splitter/sidebar) acompanha o ponteiro 1:1, sem suavização atrasada.
- Um **momento assinatura** no máximo (ex.: painel que desliza do ponto de origem); o resto é
  contido e consistente. Mesmo tipo de mudança = mesma duração/easing em todo o app.

## 3. Choreografia

- Movimento direcional: painel que abre da direita vem da direita; popover vem do gatilho; toast
  entra pelo canto onde vive. Consistência cria entendimento.
- Movimento compartilhado (connected): item da lista vira o cabeçalho do detalhe quando o toolkit
  permitir; se não, fade curto + manutenção de contexto.
- Evite animar listas grandes/terminal; se precisar, só opacidade no contêiner.
- `prefers-reduced-motion`/setting do SO ou opção no app: substituir slide/scale/spring por fade
  curto ou corte; **não** remover feedback essencial (progresso continua visível; estado final
  aparece); desligar shimmer/skeleton animado, auto-scroll, cursor piscando opcional, pulso de
  notificação. Não use "mata tudo com 0.01ms" se isso apagar feedback útil; teste com a opção
  ligada em todas as telas.

## 4. Carregamento, skeletons e estado

- <100 ms: sem indicador; até ~1 s: feedback discreto (cursor/estado do botão); 1–10 s: spinner/
  indicador indeterminado + gerúndio ("Abrindo…") e bloquear clique repetido; >10 s: progresso
  determinado/cancelar ou etapas.
- Skeleton só quando o layout é conhecido e a espera passa de ~200–300 ms; combinar com texto de
  estado acessível; sem shimmer em reduced motion.
- Operação em background não bloqueia a UI; o indicador fica local ao contexto (botão/painel), não
  um overlay global.
- Não invente porcentagem; se não há progresso real, use indeterminado.

## 5. Desempenho e movimento

- 60 fps é o alvo (16,6 ms/frame; 8,3 ms para 120 Hz). Animação que derruba frames não é "suave":
  simplifique ou corte.
- Animar só propriedades baratas para o toolkit (opacidade/transform); medir com ferramenta de
  perfil do projeto; não fazer I/O/parsing na thread de UI.
- Respeitar refresh rate/DPI; não assumir 16 ms fixo; animação por tempo, não por quadro.
- Pausar animações fora da tela/janela oculta ou minimizada.

## 6. Anti-padrões

- Bounce/elastic, shake excessivo, pulso infinito, shimmer em tudo, parallax, transição longa
  (>400 ms) em abrir painel/aba, fade idêntico em todos os elementos.
- Spinner para ação instantânea; skeleton que "pisca" quando os dados chegam em 50 ms.
- Animar largura/altura/posição de listas densas; reflow de terminal/editor durante resize.
- Ignorar reduced motion; bloqueio de interação durante transição; animação como única pista de
  que algo mudou.
- Movimento decorativo competindo com conteúdo ou usado para esconder lentidão.

## 7. Checklist

- [ ] Cada transição explica uma mudança espacial/estado; não há animação decorativa.
- [ ] Feedback <100 ms; painéis 150–250 ms; overlay ≤300 ms; nada >400 ms sem justificativa.
- [ ] Easing consistente; saída mais rápida que entrada; mesmas transições em contextos iguais.
- [ ] Arrasto 1:1; foco imediato; interação não bloqueada durante animação.
- [ ] Reduced motion respeitado (fade/corte, feedback essencial mantido) e testado.
- [ ] Loading proporcional ao tempo; sem spinner instantâneo/skeleton piscando; progresso honesto.
- [ ] 60 fps medido nas animações principais; sem I/O na thread de UI.
- [ ] Um único momento de assinatura, se houver; resto discreto.
