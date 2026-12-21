# `shape` — planejar UX/UI antes do código

Objetivo: transformar um pedido vago em um **plano de UX/UI concreto** (fluxo, estados, layout,
tokens, trade-offs) que o `design` possa implementar. **Não escreva código** neste comando (no
máximo pseudoestrutura/ASCII/wireframe textual).

## Quando usar

- Nova tela, fluxo, painel, overlay ou mudança estrutural relevante.
- Usuário ainda não decidiu abordagem ("como deveria ser?").
- Antes de `design` quando o escopo é incerto ou há trade-offs.

## Processo

1. **Leia** `PRODUCT.md` (se existir), o código/tokens/padrões vizinhos e as telas ao redor. Reuse o
   que o projeto já tem (componentes, vocabulário, navegação); não proponha um sistema paralelo.
2. **Alinhe o objetivo em 1 frase:** "o usuário está aqui para ___". Identifique a tarefa primária
   e a ação principal; diga o que fica **fora** do escopo.
3. **Pergunte só o que falta** — 2–3 perguntas por rodada, 1 rodada por padrão (máx. 2):
   usuário principal, contexto (uso diário/raro, interrupções, janela dividida), o que já existe
   que não pode quebrar, restrições de plataforma/performance/acessibilidade, preferência por
   densidade calma × compacta quando aplicável. Não pergunte valores de CSS/cores.
4. **Desenhe o fluxo e os estados:**
   - fluxo feliz passo a passo (entrada → ação → resultado);
   - estados obrigatórios: vazio (primeira vez, filtrado), carregando, erro, sucesso, cheio,
     selecionado/edicionando, limites (0/1/muitos, texto longo), permissão/indisponível;
   - onde o usuário vê status, como desfaz/confirma, como sai (Esc/Cancelar), o que persiste.
5. **Estrutura e interação:**
   - arquitetura: janela/overlay/painel/página/diálogo (justifique; prefira view na janela a modal);
   - layout: regiões, ação primária, hierarquia, densidade, o que fica visível × sob demanda;
   - navegação/teclado: atalhos, foco inicial/ordem, paleta/menu, busca;
   - padrões existentes a reutilizar vs. algo novo necessário (mínimo).
6. **Tokens/proposta visual mínima:** cite tokens existentes que cobrem; se faltar algum, proponha
   papel semântico + valor alternativo coerente (claro/escuro, contraste AA, grade de espaço,
   motion curto). Não introduza fonte/paleta nova sem necessidade/brief.
7. **Riscos e trade-offs:** lista curta (ex.: densidade × clareza, esconder × descoberta, modal ×
   painel, undo × confirmação) com recomendação.
8. **Critério de sucesso verificável:** o que deve ser verdade ao final (ex.: "ação em ≤2 cliques
   e também via atalho; teclado completo; contraste AA; nada perde estado ao fechar").

## Brief de 7 itens (saída)

1. Objetivo e fora de escopo.
2. Usuário/contexto e tarefa primária.
3. Fluxo passo a passo + estados (vazio/carregando/erro/sucesso/limites).
4. Estrutura (janela/painel/overlay), regiões e hierarquia (wireframe ASCII opcional).
5. Interação: ação primária/secundária, teclado/foco, menu/paleta, undo/confirmação.
6. Tokens/componentes: reutilizados e eventuais novos papéis (sem valores soltos).
7. Riscos/trade-offs + critério de sucesso + o que não foi decidido.

Confirme o brief com o usuário (uma pergunta objetiva) antes de seguir para `design`. Se o usuário
quiser só uma recomendação, pare no brief e não edite código.
