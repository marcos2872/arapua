# `critique` — revisão de design com rubrica

Objetivo: avaliar a **experiência/design** de uma tela, fluxo ou app com nota Nielsen (0–4) e
achados priorizados. Por padrão **não edite código**; entregue o relatório e proponha comandos de
correção. Para auditoria técnica, use `audit`.

## Antes de começar

1. Leia `reference/critique-rubric.md` (heurísticas, âncoras, carga cognitiva, personas, template).
2. Inspecione o alvo de verdade: código das telas/componentes, tokens/copy, e **rode o app ou leia
   screenshots** em estados reais (vazio, com dados, erro, carregando, janela estreita/larga,
   claro/escuro) quando possível. Leia `PRODUCT.md`/`DESIGN.md` se houver.
3. Rode as evidências objetivas disponíveis: `scripts/uiux inventory`, `scan`, `contrast` (quando
   houver tokens), busca de atalhos/rotas de foco/estados no código. Registre o que rodou.
4. Monte as duas avaliações quando houver subagente/ferramentas:
   - **A — Design review** (leitura + observação, heurísticas, carga, personas, especificidade);
   - **B — Evidência objetiva** (scripts/capturas/checklists; não julga estética).
   A termina antes de B entrar na síntese. Se rodar inline, abra com
   `Method: single-context` e diga o que não foi possível verificar (sem runtime, sem plataforma,
   sem leitor de tela). Nunca invente uma verificação renderizada.

## Sequência da avaliação

1. **Specificity Verdict primeiro:** é autorado para este produto/domínio ou um template
   intercambiável por qualquer app da categoria? Cite evidências específicas.
2. **Design Health Score:** pontue as 10 heurísticas de 0 a 4 com âncoras; `n/a` só com motivo;
   total e banda por porcentagem. Toda heurística <4 cita quais achados sobem o próximo ponto.
3. **Carga cognitiva:** 8 itens; conte falhas (0–1 baixa, 2–3 moderada, 4+ crítica); aponte
   decisões com >4 opções/ambiguidade de memória.
4. **Personas:** escolha 2–3 (Alex, Jordan, Sam, Riley, Casey) + 1–2 específicas de `PRODUCT.md`
   se houver usuários reais; passe cada uma pela ação primária e cite red flags exatos.
5. **Achados:** cada defeito como `F1, F2…` com severidade P0–P3, heurística, local
   (`arquivo:linha` ou tela/estado), o que está errado, por que importa e correção concreta com
   valor/estado esperado. Sem agrupar defeitos distintos; sem cap artificial.
6. **Síntese:** 2–3 forças específicas; 3–5 problemas prioritários; observações menores; 2–4
   perguntas provocativas e concretas.

## Regras de honestidade

- Não suavize ("considere explorar" não é correção); não invente métricas nem diga "testei" se
  não testou; falsos positivos de script são marcados como tal após verificação no código.
- Se o design está forte, diga isso e mantenha o relatório curto; não crie achados para preencher
  grade.
- Scores de A e evidências de B devem ser reconciliados: se discordam, explique por quê.
- "Se um usuário abriria suporte, é ao menos P1." P0 se bloqueia tarefa ou falha a11y grave/perda
  de dados.

## Relatório

Use o template de `reference/critique-rubric.md` (§6): header `Method/Target/Scope`, Design Health
Score, Specificity Verdict, Overall Impression, What's Working, Priority Issues (What/Where/Why/
Fix/Ref), Persona Red Flags, Cognitive Load, Minor Observations, All Findings, Questions to
Consider, Run Notes. Se houver relatório anterior no projeto, adicione `Since Last Run` após
entregar o atual, sem alterar notas do run.

## Fechamento

Depois do relatório, ofereça 2–4 perguntas objetivas com opções (ex.: corrigir só P0/P1 vs. todos;
priorizar por área) e monte **Recommended Actions** mapeando cada issue a um comando:
`layout`, `typeset`, `color`, `motion`, `clarify`, `calm`, `dense`, `navigate`, `accessibility`,
`onboard`, `adapt`, `harden`, `optimize`, `polish`. Encerrar com `polish` se houver correções.
Não aplique correções até o usuário confirmar.
