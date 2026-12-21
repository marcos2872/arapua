# `clarify` — linguagem de interface (UX writing)

Objetivo: melhorar rótulos, títulos, mensagens, erros, vazios, confirmações, toasts, tooltips e
ajuda para que o usuário entenda e aja. Leia `reference/copy.md`.

## Quando usar

- Textos genéricos/confusos ("OK", "Algo deu errado", "Nenhum dado"), jargão interno, mistura de
  idiomas/capitalização, botão que não diz o que faz, toast e botão com nomes diferentes.
- Erro sem causa/correção; confirmação destrutiva vaga; loading genérico.
- Primeiro uso/empty states ruins, ajuda inexistente ou escondida.

## Processo

1. **Inventarie os textos do escopo** a partir do código/strings (procure labels, botões, títulos,
   erros, toasts, confirmações, vazios, tooltips, placeholders, help). Verifique também o que está
   duplicado/inconsistente entre telas.
2. **Mapeie o vocabulário do domínio** já existente no app/PRODUCT.md e escolha um termo por
   conceito (ex.: "worktree", "projeto", "aba"); elimine sinônimos para a mesma coisa e jargão
   interno exposto.
3. **Reescreva por função:**
   - **Botão/ação:** verbo + objeto específico ("Salvar alterações", "Apagar worktree"); `…` quando
     abre outro passo; nada de "OK/Sim/Continuar" com consequência.
   - **Título/aba:** substantivo curto do domínio; primeira palavra carrega informação.
   - **Campo:** label visível descrevendo o dado; ajuda curta só se necessário; placeholder é
     exemplo.
   - **Erro:** o que falhou + por que (se útil) + como corrigir, específico e junto à causa;
     preserva trabalho; sem stack trace/código cru/culpa; tom calmo.
   - **Confirmação destrutiva:** título com o fato, corpo com a consequência/dados afetados,
     botão com verbo específico, Cancelar claro; default seguro.
   - **Toast/sucesso:** curto, passado, específico; com ação ("Desfazer") e tempo suficiente.
   - **Loading:** gerúndio específico do que está acontecendo; sem progresso inventado.
   - **Vazio:** 5 tipos (primeira vez, limpo, filtro, permissão, erro) com título + 1–2 frases +
     uma ação principal.
   - **Banner/notificação:** estado persistente, causa e ação; sem marketing/urgência falsa.
   - **Ajuda:** focada em tarefa, curta, pesquisável; tooltip com nome + atalho.
4. **Consistência:** mesma palavra no botão → diálogo → toast → ajuda; uma capitalização por guia
   (sentence case em frases; rótulos seguem o guia do produto); um idioma; `…` (não `...`); sem ALL
   CAPS/emoji/exclamações/buzzwords.
5. **Localização e acessibilidade:** chaves com placeholders nomeados, plural/concordância, frases
   completas (+30–40%); textos essenciais legíveis (≥11–12 px, contraste AA), não truncados sem
   acesso completo; erro/status anunciado a leitores de tela.
6. **Verifique no contexto:** leia o fluxo como usuário (entrada → ação → resultado → erro); cheque
   contraste/tamanho/truncamento em 200% e com pseudolocale quando possível; rode busca por
   `...`, "OK", "Error", "Algo deu errado", "Tem certeza" no escopo.

## Regras

- Não invente capacidades/claims; descreva o que o app realmente faz.
- Não reescreva rótulos que o usuário conhece/usa por sinônimo novo sem motivo; não mude nomes de
  domínio/branding sem confirmação.
- Se o texto depende de uma mudança de componente/estado (ex.: precisa de toast com undo), diga e
  proponha a mudança via `design`/`calm`, sem mascarar o problema só com copy.
- Tom calmo e direto; sem humor em erro/perda de dados; sem culpar o usuário.

## Saída

Tabela antes/depois dos textos alterados (arquivo:linha quando houver), vocabulário escolhido,
estados/erros cobertos, e o que ficou pendente por depender de UI/comportamento. Se houver
verificação executada (busca de padrões, contraste, 200%), cite.
