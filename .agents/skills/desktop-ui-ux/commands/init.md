# `init` — capturar contexto do produto (`PRODUCT.md`)

Objetivo: registrar fatos duráveis do produto para orientar os próximos comandos. Não é redesign
nem auditoria; **não escreva código de UI** aqui.

## Quando usar

- Projeto novo na skill, sem `PRODUCT.md` ou com contexto desatualizado.
- Antes de `shape`/`design` quando não está claro quem usa, para quê, em quais plataformas.
- Quando o usuário disser "teach"/"ensinar o projeto".

## Processo

1. **Leia primeiro o que já existe:** README, docs, package/manifesto, `DESIGN.md`, tokens/tema,
   telas/rotas e testes. Não pergunte o que o repositório já responde.
2. **Entreviste só as lacunas materiais** — no máximo **3 rodadas**, 2–4 perguntas por rodada (se o
   usuário não responder, siga com a melhor leitura do código e marque como inferência). Nunca
   pergunte estética, cores ou tipografia neste comando.
   Cubra: propósito/trabalho principal; usuários e contexto de uso (uso diário? sessão longa?
   interrupções? expertise?); plataformas alvo e formato (desktop nativo? multi-plataforma? DPI/
   multi-monitor?); capacidades e restrições; compromissos de marca que não podem se perder;
   acessibilidade/inclusão (nível alvo, teclado, leitor de tela, escala, i18n); evidências
   disponíveis (screenshots, métricas, feedback, testes).
3. **Escreva `PRODUCT.md`** na raiz do projeto usando `templates/PRODUCT.md`:
   - fatos em linguagem direta; rotule inferências (`(inferido do código)`) e evidências;
   - nada de marketing, nada de decisão de design ainda;
   - se algo não se aplica, escreva explicitamente (ex.: "sem suporte a toque").
4. **Confirme com o usuário** um resumo curto (plataforma, usuários, propósito, 3–5 princípios) e
   mostre o caminho gravado. Gate de conclusão: só depois disso ofereça `shape`/`design`.

## Regras

- Não substitua o `PRODUCT.md` existente sem perguntar; se já houver, proponha atualização pontual
  (diff) e preserve o que o usuário escreveu.
- Não crie `DESIGN.md` durante `init`; isso é `document`.
- Não invente usuários, métricas ou princípios; se faltar evidência, pergunte ou deixe lacuna
  explícita.
- Nada de wiki/README novo além do `PRODUCT.md`; não mexa em código.

## Saída

`PRODUCT.md` criado/atualizado + resumo de 5–10 linhas + lacunas restantes. Ofereça o próximo
comando natural (`shape` para planejar, `document` para design system se já existe código de UI).
