# `dense` — densidade em apps profissionais e dados

Objetivo: acomodar mais informação e ações com **calma** — hierarquia, agrupamento, progressive
disclosure e densidade consistente — sem virar "ERP pesado". Leia `reference/density.md` e
`reference/components.md` (tabelas, formulários, menus).

## Quando usar

- App/ferramenta com muitas linhas, colunas, campos, filtros, comandos; power users.
- "Tem muita coisa, mas precisa"; telas que cresceram por acúmulo; tabelas/formulários gigantes;
  toolbar cheia; filtros escondidos; configurações virando produto.
- Ajustar densidade compacta × confortável, list report/object page, inspector, colunas.

## Processo

1. **Entenda a tarefa primária de cada tela** (buscar/comparar/agir? editar um registro? monitorar?).
   Escreva 1 frase; escolha a ação primária e o que é frequente × raro (verifique com o código/
   uso real, não intuição).
2. **Roteie cada ação/opção** com o mapa de `reference/density.md` §4: principal visível; secundária
   frequente em toolbar/menu; item 1–2 inline + overflow; rara/destrutiva em menu + proteção;
   config em Ajustes (+ JSON/CLI avançado); avançado em "Opções avançadas"/condicional; navegação
   em sidebar/abas (+ paleta); feedback em indicador/centro; erro crítico em banner/inline.
3. **Corte o que não tem dono:** remova colunas/campos/ações que ninguém pediu, duplicados,
   ícones decorativos, thresholds "porque sim", dashboards sem pergunta; aplique o feature gate
   (caminho principal? engajamento? plugin/atalho/avançado?).
4. **Escolha a densidade do app:** compacto bem-feito para desktop de trabalho (linhas 28–36 px,
   controles 28–32, padding 8–12) ou confortável se uso misto/toque; nunca misture modos na mesma
   tela; tokens de densidade; não densifique date picker/diálogo/alerta.
5. **Estrutura de dados:**
   - list/collection + object/detail: primeira coluna legível, ordem por importância, cabeçalho
     congelado, filtros visíveis + chips ativos, busca em todas as colunas, contagem, virtualização
     para volume, 1–2 ações inline + overflow, seleção em lote + toolbar, colunas ocultas
     indicadas, vazio/filtrado distintos;
   - inspector/painel lateral para propriedades sem bloquear a lista (não para finalizar fluxo);
   - formulários: seções com título, 1–2 colunas (até 4 se necessário), labels consistentes no
     topo/à esquerda, obrigatórios marcados e foco inicial, validação inline com causa+correção,
     "mostrar mais" para raros, `<8` obrigatórios pode ser diálogo, defaults inteligentes, ações
     claras/âncoradas, aviso de não salvo, contexto recuperado ao voltar.
6. **Progressive disclosure ≤2 níveis:** o frequente fica visível; o resto tem gatilho com rótulo
   concreto ("Opções avançadas", "Filtros avançados", "Datas e tags"); o usuário sabe que há
   conteúdo oculto/colunas ocultas/filtros ativos. Wizard só para processo raro/linear; nunca para
   tarefa recorrente.
7. **Modais e notificações:** modal só para decisão curta/obrigatória/irreversível; sem cascata;
   reversível → undo; notificação só para evento de sistema, passiva agrupada, erro crítico
   persistente; indicador só para estado novo/acionável; sem confirmação para rotina.
8. **Defaults e settings:** default opinativo bom para 80%; o usuário comum nunca precisa abrir
   Ajustes; opções simples na UI com busca quando muitas, avançado em JSON/CLI validado e
   sincronizado; escopo claro; restaurar padrão; nada duplicado com nomes diferentes.
9. **Verifique em dados hostis:** 0/1/1000 linhas, nomes longos, filtro sem resultado, erro de
   carga, janela mínima, fonte 200%, teclado completo (setas/Home/End/Enter/Esc/Shift+F10), foco
   visível, contraste AA. Rode `scripts/uiux scan` se houver literais soltos.

## Regras

- Não adicione features/controles para "aproveitar" o espaço; densidade não é desculpa para
  esconder o essencial nem para alvo pequeno/sem espaçamento.
- Não misture compacto e confortável; não crie variantes de layout sem caso de uso forte.
- Tabela/formulário não viram "tudo visível de uma vez" — use seções, filtros e avançado.
- Preserve consistência de componentes/tokens; correção sistêmica > patch por tela.

## Saída

Resumo do roteamento (o que ficou visível/overflow/avançado/removido), mudanças em tabelas/form/
toolbar/filtros/settings (arquivos), resultados de verificação (dados hostis, teclado, janela
mínima, scripts), e o que ficou para depois. Evite relatório longo: liste decisões e evidências.
