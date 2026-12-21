# `calm` — reduzir ruído e disputa por atenção (aliases `quiet`, `minimalize`, `distill`)

Objetivo: deixar a interface mais calma sem perder função nem descoberta. Remova ruído visual e
de atenção; esconder só o que tem porta de entrada clara. Leia `reference/minimalism.md` e
`reference/anti-patterns.md`.

## Quando usar

- "Tem coisa demais", "está poluído/barulhento", "distrai", "parece cansativo".
- Muitas notificações/badges/banners, chrome acumulado, toolbar lotada, tela de repouso agitada.
- Quer um modo foco/chrome sob demanda ou reduzir interrupções.

## Processo

1. **Fotografe o estado de repouso** (app rodando ou código/screenshot): conte elementos que
   competem por atenção — barras, badges, banners, cores de acento, ícones coloridos, textos
   simultâneos, motion, notificações, ações visíveis.
2. **Defina a tarefa primária** e a ação principal da tela. O que o usuário faz 90% do tempo?
   Tudo que não serve a isso é candidato a sair da primeira camada.
3. **Aplique as 7 perguntas de esconder** (`reference/minimalism.md` §3): tarefa principal agora?
   falha sem? diário/semanal? condicional? perigoso? autoexplicativo? está escondido com revelação
   simples/confiável? Classifique cada elemento: visível / periferia / sob demanda / remover.
4. **Remova/adia por categoria (sem quebrar descoberta):**
   - chrome redundante (barra/subtoolbar duplicando ação, título repetindo app, separador/borda
     desnecessária, caixa em volta de cada linha/card dentro de card);
   - badges/ícones/cores decorativas ou que viraram padrão (badge só para estado novo/não lido;
     ícone só quando codifica algo; acento só em ação/seleção/foco/status);
   - banners/avisos permanentes sem ação ou que repetem o que já está visível; marketing/novidade
     dentro do fluxo (remover; opt-in se existir);
   - ações secundárias/raras → menu "…"/contexto/paleta/atalho/avançado, mantendo ao menos uma
     porta visível ou atalho descoberto; ação frequente nunca escondida;
   - status importante (não salvo, progresso, erro, conexão) não some: vai para a periferia
     (barra de status/indicador), não para popup;
   - notificações: indicador > toast > popup; agrupar/atualizar em vez de multiplicar; DND/silenciar
     e centro com histórico; erro crítico persistente; confirmação só para irreversível (resto:
     undo);
   - motion decorativo/loop → remover; feedback curto e funcional (≤250 ms) fica;
   - texto/ajuda redundante → tooltip/ajuda contextual; copy curta e direta.
5. **Se o pedido for modo foco:** opção explícita (menu + atalho), esconder painéis/barras
   auxiliares e opcionalmente centralizar conteúdo; lembrar preferência; saída óbvia (mesmo
   atalho/Esc duplo/botão); status vital continua visível ou reaparece ao tentar sair; nada de
   sequestrar o usuário nem esconder a única ação primária.
6. **Reconstrua hierarquia com tipo/espaço antes de caixas:** título/seção/conteúdo claros, um
   acento, mais espaço acima de títulos, agrupamento por proximidade. Não troque ruído por vazio
   decorativo que empurra conteúdo útil.
7. **Verifique descoberta e acessibilidade:** toda ação escondida ainda existe em menu/paleta/
   atalho/contexto e funciona por teclado; foco visível; contraste AA mantido no conteúdo ativo
   (não "desfoque" abaixo do acessível); nenhuma informação essencial só na periferia sem rota.
8. **Verifique o resultado:** em 3 s dá para dizer tarefa primária/ação principal? O estado de
   repouso está silencioso? Teste teclado, janela mínima, claro/escuro.

## Regras

- Não esconda funcionalidade crítica nem ação frequente só para "limpar"; não crie mais modos do
  que o necessário; não remova estados/feedback essenciais.
- Não confunda "menos elementos" com "menos contraste": legibilidade AA é piso.
- Preserve o que está funcionando; mudanças cirúrgicas, sem redesign de identidade.
- Undo em vez de mais confirmação; nada de popup para substituir indicador.

## Saída

Antes/depois resumido: elementos removidos/agrupados/movidos para sob demanda (com onde reabrir),
como a descoberta foi preservada, o que ficou visível (status essencial), verificação (teclado,
3 s, contraste). Aponte o que não foi possível verificar.
