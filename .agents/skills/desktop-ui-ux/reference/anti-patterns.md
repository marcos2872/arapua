# Piso mínimo e anti-padrões (ler antes de editar UI)

Este é o piso mecânico e de direção. Leia antes de qualquer edição de UI, mesmo pequena. Um brief
explícito vence defaults criativos; **bans** (marcados) não são reabertos sem decisão explícita do
usuário. Onde houver dúvida entre "refinado" e "marcante para o produto", siga o brief.

## 1. Piso de verificação (checar em cada lote de mudança)

- **Contraste:** texto/placeholder ≥4,5:1; texto grande ≥3:1; ícones/controles/foco ≥3:1; nos dois
  temas e estados (hover/focus/disabled/seleção/superfícies coloridas — tinte texto secundário a
  partir da matiz/foreground, nunca cinza sobre cor).
- **Espaço:** grupos apertados, separação generosa; mais espaço acima de heading que abaixo; um só
  ritmo; nada encostando na borda.
- **Tipografia:** medida de prosa 50–75ch; display contido; tracking ≥−0,04em; hierarquia em
  degraus claros; truncar com `…` + acesso ao texto completo; testar com copy real e 200%.
- **Profundidade/elevação:** sombra suave com offset/blur; borda **ou** sombra, não as duas como
  decoração; halo colorido de offset zero é decoração; máx. 3–4 níveis.
- **Estados:** hover, focus, active, disabled, loading, error, vazio, selecionado, expandido —
  distintos sem depender só de cor; foco visível e não obscurecido.
- **Superfícies nativas:** seleção de texto, cursor, scrollbar, foco, underline e numerais
  tabulares seguem o tema (não deixe default destoando).
- **Copy:** linguagem do produto; controles nomeiam a ação; erros nomeiam problema + recuperação.
- **Cobertura:** todo requisito do brief presente e encontrável em segundos.
- **Movimento:** curto, funcional, um momento assinatura no máximo; reduced motion com alternativa
  intencional (não corte global que apague feedback).
- **Interação:** nada essencial dependendo de hover/duplo clique/botão direito; teclado completo.

## 2. Recusas de categoria (defaults; bans onde indicado)

**Cenários/templates**
- Grids de cards ícone+título+texto como estrutura de página; **cards dentro de cards são sempre
  errados**.
- Hero-metric (número grande + rótulo pequeno + stats de apoio + acento) como estrutura.
- **Kicker/eyebrow acima de heading (BAN — deletar o rótulo)**; números de seção 01/02/03 a menos
  que a sequência carregue informação real.
- Modal para tarefa que não precisa de interrupção/foco protegido; modal em cascata.
- Tela de dashboards com KPIs decorativos sem pergunta/decisão correspondente.

**Superfícies/estilo**
- Gradient text (use peso/tamanho); glass/blur decorativo; sombra dura deslocada fora de mundo
  neobrutalista; barra de um lado de caixa arredondada (side stripe) como decoração.
- Sparkline/progress ring/retângulo arredondado com sombra no lugar de conteúdo real.
- Mono como fantasia técnica (fora de código/dados/atalhos).
- Glifos Unicode/emoji no lugar de ícones (desenhe/use biblioteca de ícones consistente);
  ícones/ilustrações decorativas sem função; ilustração fake em SVG quando o brief pede imagem real
  (ilustração geométrica/diagrama ok).
- Máscara geométrica aproximando recorte orgânico de imagem; texturas/listras decorativas sem o
  assunto do produto embaixo.
- Light/dark escolhido por categoria em vez da cena real de uso; tema do sistema ignorado sem
  motivo.
- **Símbolos de ódio/militarismo como ornamento (BAN)**; claims/configurações inventadas (rotular
  dados ilustrativos honestamente).
- Firmar elevação em borda + sombra larga ao mesmo tempo; tracking <−0,04em.

**UI de trabalho**
- Chrome obeso, toolbar lotada, tudo com mesmo peso; icon soup; ações raras no mesmo nível das
  frequentes.
- Confirmação para ação reversível ("tem certeza?" treina clicar sem ler); default destrutivo;
  botão "OK/Sim" para consequência.
- Notificação/toast/popup para todo evento; urgência falsa; badge decorativo; banner promocional
  constante; marketing dentro do fluxo.
- Empty state gigante com 3 CTAs ou empty state falso para erro/carregamento; tour obrigatório
  longo; tutorial que não pode ser pulado.
- Ação essencial só em hover/botão direito/gesto/paleta/sem descrição; ícone só-ícone sem
  tooltip/nome acessível.
- Menu profundo (3+ níveis); wizard para tarefa recorrente; formulário gigante de uma vez; filtros
  escondidos sem estado visível; tabela com 25 colunas "porque existem".
- Modos demais sem sinalização; esconder status essencial para parecer limpo; configuração como
  desculpa para default ruim.
- Texto 9–10 px essencial; cinza claro sobre branco como "minimalismo"; ALL CAPS/itálico em UI;
  borda fina quase invisível como única fronteira de controle.
- Movimento decorativo/loop/bounce/parallax; animação longa; ignorar reduced motion.
- Elemento clicável sem teclado/papel acessível; foco removido; alvo <24 px (ou sem espaçamento);
  cor como único portador de estado; erro só por borda vermelha; diff só por cor.
- Copy genérica ("Algo deu errado"), culpar o usuário, tom de marketing, `...` em vez de `…`,
  mesmo conceito com nomes diferentes.

## 3. Tells de UI "gerada/template" (evitar sem brief)

- Creme + serifa + terracota; near-black + neon saturado; broadsheet/serifada + itálico + mono;
  tinta saturada + caixas pretas; paleta de "startup" roxo-azul com gradiente.
- Seções idênticas com eyebrow + título grande + grid de 3 cards + CTA; métricas grandes com
  rótulo minúsculo; selos "AI-powered"/"novidade" sem função.
- Ícones coloridos iguais em toda linha; bordas arredondadas em tudo; sombras suaves em todo card;
  botões pills em toda parte.
- Excesso de microcopy motivacional, emojis, exclamações, buzzwords e claims vazios.
- Layout intercambiável: se trocar o nome do produto, a tela serviria para qualquer categoria — falta
  especificidade (vocabulário, estrutura, densidade, detalhe do domínio).

## 4. Antes de "melhorar" para adivinhar

- Não adicione seção, card, badge, banner, animação ou "dica" só para parecer mais rico; remover
  é melhoria válida.
- Não redesenhe identidade fora do escopo num refino; não faça polish de visual que o brief
  descartou.
- Não introduza fonte/paleta/componente novo sem pedido/brief; amplifique o vocabulário que o
  sistema já tem.
- Quando o design já está forte, proteja-o: mude o mínimo necessário e mantenha o relatório curto.
