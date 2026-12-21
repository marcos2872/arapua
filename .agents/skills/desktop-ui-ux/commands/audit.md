# `audit` — auditoria técnica (a11y, desempenho, tokens, plataforma, integridade)

Objetivo: medir e documentar a saúde técnica/estrutural da UI com 5 dimensões (0–4 cada, total
/20) e achados P0–P3. Por padrão **não corrija**: audite, localize, recomende. Para experiência/
hierarquia use `critique`.

## Antes de começar

1. Leia `reference/audit-checks.md` (dimensões, matriz estático/runtime/manual, checklists,
   template) e carregue as referências específicas conforme suspeita (`accessibility`,
   `performance`, `color`, `platform`, `edge-cases`, `anti-patterns`).
2. Inventarie o alvo: plataformas/framework, arquivos de UI/tema/atalhos/persistência, docs de
   design, scripts/testes existentes.
3. Rode os scripts do projeto quando houver código/tokens:
   `scripts/uiux inventory`, `scripts/uiux scan`, `scripts/uiux contrast --tokens ...`,
   `scripts/uiux tokens --file ...`. Anote escopo, configuração e o que foi ignorado/apontado como
   falso positivo.
4. Se houver runtime acessível, teste o app de verdade: janela mínima/padrão/maximizada, claro/
   escuro/alto contraste, DPI 100–200%, reduced motion, teclado, profiler de quadro; ferramenta
   de a11y da plataforma quando disponível. Se não houver, declare explicitamente.

## Avaliação das 5 dimensões (0–4)

1. **Acessibilidade:** contraste AA em ambos os temas/estados; foco/ordem/trap/retorno; fluxo 100%
   teclado; alvos ≥24 (ideal 28–32); nomes/roles/estados/ações na API nativa; escala 200%; reduced
   motion; cor não é único canal; erros/status anunciados.
2. **Desempenho:** I/O fora da thread de UI; frame budget 60 fps; latência de input; listas
   grandes virtualizadas; backpressure/limites; loading proporcional; boot; ocioso não redesenha.
3. **Temas e tokens:** fonte única, tokens semânticos, sem literais soltos (ou exceções
   documentadas), claro/escuro completos/contraste, estados tokenizados, alto contraste.
4. **Adaptação e plataforma:** janela redimensionável/mínima; painéis/abas adaptam; DPI/multi-
   monitor; convenções do SO (atalhos, controles, menu, botões de diálogo, tema); RTL/pseudo;
   não imitar chrome de outro SO.
5. **Integridade de implementação:** kit/componentes consistentes; estados completos; copy
   consistente; docs/DESIGN batem com o código; sem drift/slop/dark patterns; exceções rastreadas.

Score: 0 ausente/quebrado; 1 problemas grandes; 2 parcial com lacunas significativas; 3 bom com
lacunas menores; 4 excelente (WCAG AA amplo, sistema coerente, medido). Use bandas por %:
18–20 Excellent, 14–17 Good, 10–13 Acceptable, 6–9 Poor, 0–5 Critical.

## Achados e evidência

- Cada achado: `[P?] título`, `Location` (`arquivo:linha`/componente), `Category`, `Impact`,
  `Standard` (WCAG SC / convenção/princípio), `Fix` concreto (com valor/estado) e comando sugerido.
- Some padrões sistêmicos (ex.: "18 literais de cor em 7 arquivos", "foco ausente em todo o kit",
  "alvos <24 px na toolbar") e nomeie achados positivos a preservar.
- Não reporte achado de script sem verificar no código; não reporte "ausência de problema" como
  problema; não invente nota/número sem medir (cite o script/medição).
- P0 bloqueia tarefa/falha a11y grave/perda de dados; P1 fricção real/WCAG AA violado/convenção
  quebrada; P2 incômodo com contorno; P3 polimento. Se abriria suporte → ≥P1.

## Relatório

Use o template de `reference/audit-checks.md` (§5): Audit Health Score (`??/20`), Executive
Summary, Detailed Findings by Severity (P0/P1/P2/P3), Systemic Patterns, Positive Findings,
Recommended Actions (comandos em ordem, terminando em `polish` se houver correções), Run Notes /
Not Verified.

## Fechamento

- Ofereça os próximos comandos por prioridade (`accessibility`, `optimize`, `color`, `adapt`,
  `harden`, `polish`…), sem executá-los sem confirmação.
- Se o usuário pedir para corrigir, faça em lotes por severidade/dimensão, atualize testes/scripts
  e rode a auditoria no escopo corrigido para confirmar a redução de achados.
