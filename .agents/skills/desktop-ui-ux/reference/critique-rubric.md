# Rubrica de critique (revisão de design)

`critique` avalia **experiência e design** de uma superfície/fluxo: hierarquia, clareza, carga
cognitiva, heurísticas, personas. Não é auditoria técnica de código (para isso use `audit`).

## 1. Método e evidência

1. **Leia o alvo** (código das telas/componentes, tokens, copy, docs) e, se possível, veja o app
   rodando/screenshots em estados reais (vazio, com dados, erro, janela estreita/larga, claro/escuro).
2. **Duas avaliações independentes quando houver como delegar:**
   - **A — Design review:** leitura + observação como diretor de design; heurísticas, carga
     cognitiva, especificidade, personas.
   - **B — Evidência objetiva:** scripts (`uiux inventory/scan/contrast`), capturas, árvore de
     a11y, checklist estático; não julga estética.
   - **A termina antes de B entrar na síntese**; o relatório sintetiza (não concaten uma lista).
   - Se não houver subagente/ferramenta, rode A inline com o banner
     `⚠️ DEGRADED: single-context (<motivo>)`. Sem app rodando, cobertura só de código/fixtures:
     diga exatamente o que não foi visto.
3. **Especificidade primeiro:** o design parece autorado para este produto ou intercambiável por
   qualquer app da categoria? Registre antes de olhar a nota/checklists.
4. **Sem suavizar:** nomeie elementos exatos, impacto no usuário, correção concreta com valor/estado
   esperado. Nunca "considere explorar". Nada de elogio de enfeite: 2–3 forças específicas bastam.
5. **Não invente números:** se não mediu, não diga "p95" ou "contraste 3,2". Se calculou por
   tokens, diga a fonte.

## 2. Escala e severidade

**Heurísticas de Nielsen — 0 a 4** (4 = genuinamente excelente; a maioria das interfaces reais fica
entre 20 e 32/40):

| Faixa | % | Banda | Significado |
|---|---|---|---|
| 36–40 | ≥90% | Excellent | Só polimento menor; pronto para entregar |
| 28–35 | 70%+ | Good | Base sólida; endereçar áreas fracas |
| 20–27 | 50%+ | Acceptable | Melhorias significativas antes de agradar usuários |
| 12–19 | 30%+ | Poor | Overhaul grande; experiência central quebrada |
| 0–11 | <30% | Critical | Precisa redesenho; inutilizável no estado atual |

- Heurística genuinamente inaplicável pode ser `n/a` com uma linha de motivo; total máximo =
  4 × quantas foram pontuadas (ex.: `24/32`), banda pela porcentagem; registre `na_heuristics`.
- Pontue honestamente; não infle para parecer generoso nem piore para parecer rigoroso.

**Severidade dos achados:**
- **P0 — Blocking:** impede completar a tarefa; falha de acessibilidade grave (foco invisível,
  inoperável por teclado, contraste abaixo do mínimo em texto/controle, perda de dados); corrija já.
- **P1 — Major:** dificuldade/confusão significativa; convenção de desktop quebrada, falta de
  estado essencial (erro/loading), dois primários competindo, destrutivo sem proteção; antes de
  release.
- **P2 — Minor:** incômodo com contorno; inconsistência pequena; componente fora do kit; ritmo.
- **P3 — Polish:** detalhe de acabamento sem impacto real; se houver tempo.
- Regra: **se o usuário abriria suporte, é ao menos P1.**

## 3. As 10 heurísticas de Nielsen (paráfrase; crédito: Jakob Nielsen, NN/g)

| # | Heurística | Checar em desktop | 4 = excelente |
|---|---|---|---|
| 1 | **Visibilidade do estado** | Loading/progresso, confirmação de ação, localização atual, validação inline, item ativo, não salvo | Toda ação confirma; progresso/estado sempre visível |
| 2 | **Linguagem do mundo real** | Termos do domínio, ordem natural, ícones/metáforas reconhecíveis, jargão explicado | Fala a língua do usuário; nada alienígena |
| 3 | **Controle e liberdade** | Undo/redo, cancelar, fechar, Esc, voltar seguro, limpar filtro/seleção, escapar de processo longo | Controle total: undo/cancel/escape em tudo |
| 4 | **Consistência e padrões** | Mesmos nomes/ícones/ações/posições; convenção de plataforma; componentes/estilo coesos | Sistema totalmente coeso e previsível |
| 5 | **Prevenção de erro** | Ação destrutiva protegida, restrições de entrada, defaults seguros, labels claros, rascunho/autosave | Erros quase impossíveis por design |
| 6 | **Reconhecer > lembrar** | Opções visíveis ou recuperáveis; recentes; ajuda contextual; rótulos em ícones; atalhos visíveis | Tudo descobrível; sem memorização obrigatória |
| 7 | **Flexibilidade e eficiência** | Atalhos, paleta, bulk, menus de contexto, personalização, caminhos múltiplos sem complicar o básico | Altamente eficiente para experts e acessível a novatos |
| 8 | **Estética e minimalismo** | Só o necessário em cada passo; hierarquia; ruído removido; foco no conteúdo | Cada elemento merece seu pixel |
| 9 | **Reconhecer/diagnosticar/recuperar erro** | Mensagem específica, linguagem simples, sugestão de correção, exibe perto da causa, preserva trabalho | Aponta o problema, corrige junto, preserva o trabalho |
| 10 | **Ajuda e documentação** | Ajuda pesquisável, contextual, focada em tarefa, concisa, acessível sem sair do contexto | Ajuda certa no momento certo |

Âncoras por nota (aplicam-se a todas): **0** ausente/quebrado; **1** raro/obscuro; **2** parcial com
lacunas grandes; **3** bom com lacunas menores; **4** genuinamente excelente. Liste os achados que
ganham o próximo ponto (`F3, F7 → 3`), P0/P1 primeiro.

## 4. Carga cognitiva

Três tipos: intrínseca (a tarefa — estruture com passos, templates, defaults), extrínseca (design
ruim — elimine: navegação confusa, rótulos ruins, ruído, inconsistência, passos extras), germânica
(aprendizado — apoie com progressive disclosure, padrões consistentes, feedback correto).

**Checklist de 8 itens** (0–1 falha = baixa; 2–3 = moderada, endereçar logo; 4+ = alta/crítica):
- [ ] Foco único: tarefa primária sem elementos competindo.
- [ ] Chunking: informação em grupos digeríveis (≤4 itens por grupo).
- [ ] Agrupamento visual: relacionados juntos por proximidade/contorno/fundo.
- [ ] Hierarquia: imediatamente claro o que é mais importante.
- [ ] Uma coisa por vez: uma decisão antes da próxima.
- [ ] Escolhas mínimas: ≤4 opções visíveis em cada ponto de decisão.
- [ ] Memória de trabalho: não exige lembrar de outra tela para agir aqui.
- [ ] Progressive disclosure: complexidade só quando o usuário precisa.

**Memória de trabalho (≤4):** ≤4 itens manejável; 5–7 no limite (agrupe/divulgue); 8+ sobrecarga.
Viola­ções comuns: parede de opções; ponte de memória; navegação escondida (sem mapa mental);
barreira de jargão; piso de ruído visual (tudo com mesmo peso); padrão inconsistente; demanda
multi-tarefa; troca de contexto (telas/modais para uma decisão).

## 5. Personas desktop (2–3 por review)

Percorra a **ação primária** com cada persona e cite elementos/interações exatos que falham.

1. **Alex — Power user impaciente.** Atalhos, paleta, bulk, sem tutorial. Perguntas: completa a
   tarefa em <60 s? atalhos existem e são descobríveis? onboarding/tour pode ser pulado? Esc fecha
   modal? há caminho expert? Red flags: tutorial obrigatório, sem teclado, confirmação redundante,
   fluxos um-a-um onde lote urgiria, animação/passos lentos não puláveis.
2. **Jordan — Iniciante confuso.** Lê tudo, hesita, interpreta literalmente. Perguntas: primeira
   ação óbvia em 5 s? ícones têm rótulo/tooltip? há ajuda contextual? terminologia explicada?
   voltar/desfazer claros? Red flags: navegação só-ícone, jargão sem explicação, nenhuma ajuda,
   próximo passo ambíguo, nenhuma confirmação de sucesso.
3. **Sam — Usuário com necessidades de acessibilidade.** Teclado/leitor de tela, baixa visão,
   motora/cognitiva. Perguntas: fluxo completo só teclado? foco visível em tudo? nomes/roles nos
   controles? contraste 4,5:1/3:1? anúncio de mudanças (loading/erro/sucesso)? 200% texto?
   reduced motion? Red flags: clique sem teclado, foco invisível, só cor, campo/botão sem label,
   tempo curto sem extensão, componente custom quebrando leitor de tela.
4. **Riley — Stress tester metódico.** Casos de borda e entradas hostis. Perguntas: 0/1/1000 itens,
   texto longo, emoji/RTL/colar? erro recupera ou quebra UI? estado preservado ao sair/voltar/
   reiniciar/reabrir? operação repetida/concorrente? Red flags: feature que falha em silêncio,
   erro expõe detalhe técnico ou trava, empty state inútil, perda de dados, comportamento
   inconsistente entre ações similares.
5. **Casey — Interrompido/sessão longa.** Trabalha em janela dividida, alterna apps, usa laptop/
   touchpad, pausa e volta. Perguntas: estado preservado ao trocar de janela/aba e voltar? layout/
   sessões/scroll restaurados? ações primárias em alcance razoável? funciona em janela pequena/
   metade da tela? toasts/notificações respeitam quem está no meio de uma ação? Red flags: perder
   progresso/seleção ao retomar, diálogo que bloqueia consulta, alvos minúsculos, auto-dismiss de
   mensagem importante, notificação que rouba foco.

Seleção: app/dashboard/ferramenta → Alex+Sam; onboarding/primeiro uso → Jordan+Sam(+Casey);
formulários/ajustes → Jordan+Sam+Casey; dados densos/power tool → Alex+Sam+Riley; diálogos/micro
fluxos → Jordan+Riley. Se `PRODUCT.md` descrever usuários reais, derive 1–2 personas específicas
sem inventar detalhes.

## 6. Template de relatório

```markdown
## Design critique: <superfície>
Method: single-context (A: inline)           [ou: dual-agent A/B; ou design review only sem runtime]
Target: <arquivo/tela/fluxo/flag>
Scope: <o que foi lido/executado/observado; o que não foi verificado>

### Design Health Score
| # | Heurística | Nota | Achado-chave / próximo ponto |
|---|---|---|---|
| 1 | Visibilidade do estado | ? | ... |
...
| **Total** | | **??/[máx]** | **[Banda]** |

### Specificity Verdict
<autorado para este produto ou template intercambiável? evidência>

### Overall Impression
<2–3 frases: tese/o que funciona/o que mais pesa>

### What's Working
- <2–3 forças específicas>

### Priority Issues (P0–P3)
- **[F1 · P1] <What>** — Where: `path:line` (ou tela/estado) — Why: <impacto no usuário> —
  Fix: <correção concreta com número/estado> — Ref: <heurística/WCAG/HIG/princípio>

### Persona Red Flags
- **Alex:** ...
- **Sam:** ...

### Cognitive Load
<contagem de falhas nos 8 itens; violações e pontos com >4 opções>

### Minor Observations
- ...

### All Findings
| ID | P | H | Where | What | Fix |
|---|---|---|---|---|---|
| F1 | P1 | 6 | path:line | ... | ... |

### Questions to Consider
- <2–4 perguntas provocativas e concretas>

### Run Notes
<o que foi medido/rodado/observado; o que não foi verificado (sem display, sem leitor de tela,
sem plataforma); scripts usados e achados ignorados como falso positivo>
```

Se houver rodada anterior salva, adicione **Since Last Run** com cada achado anterior
`fixed / partly fixed / still open / unchecked` após entregar o relatório atual (não altere as notas
atuais). Não persista relatório sem pedido; se o projeto guardar relatórios, salve em local
combinado e mostre o caminho.

## 7. Regras de escrita

- Todo defeito é um achado próprio (`F1…`), com severidade, heurística, local, problema e correção;
  sem agrupar achados distintos e sem cap artificial.
- Para cada heurística <4, diga quais achados sobem o próximo ponto.
- Priorize P0/P1 no topo (3–5 itens); o resto fica na tabela completa.
- Evite: adjetivos vagos, recomendação sem número/estado, elogio genérico, falsos positivos sem
  verificar, achado sem impacto no usuário.
- Se o design está forte, diga isso e mantenha o relatório curto.
