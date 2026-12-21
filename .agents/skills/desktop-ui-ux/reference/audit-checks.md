# Auditoria técnica e checklists (audit)

`audit` é uma **auditoria técnica e documental** — não uma crítica de gosto. Por padrão **não
corrige**: mede, aponta localização exata e recomenda. (Se o usuário pedir para corrigir junto,
separe claramente achado × correção e rode a verificação de novo depois.)

## 1. Dimensões (0–4 cada; total /20)

| # | Dimensão | O que avaliar | 0 | 4 |
|---|---|---|---|---|
| 1 | **Acessibilidade** | Contraste (ambos os temas/estados), foco visível/ordem/trap, teclado completo, alvos ≥24 (ideal 28–32), nomes/roles/estados na API nativa, escala de texto/zoom 200%, reduced motion, cor não é único canal, erros anunciados | Inacessível; falha WCAG A; sem teclado/foco | WCAG 2.2 AA amplo; árvore de a11y completa; fluxo 100% teclado; reduced motion |
| 2 | **Desempenho** | I/O fora da thread de UI, frame budget (60 fps), latência de input, listas virtualizadas, backpressure/limites, carregamento proporcional, boot, sem trabalho ocioso | Trava em operações comuns; layout thrash; memória sem limite | Medido e enxuto; 60 fps nas interações; loading proporcional |
| 3 | **Temas e tokens** | Fonte única de tokens/tema, sem literais soltos (ou exceções documentadas), claro/escuro completos/contraste, estados tokenizados, alto contraste/reduced transparency, tokens semânticos | Tudo hardcoded; dark quebrado | Tokens completos; sem literais; ambos os temas first-class |
| 4 | **Adaptação e plataforma** | Janela redimensionável/mínima, painéis/abas adaptam, DPI 125–200%, multi-monitor, convenções do SO (atalhos, controles de janela, menus, ordem de botões), RTL/pseudolocale, superfícies nativas | Desktop-only quebrado; janela fixa/inutilizável | Adapta a janelas/DPI/RTL; segue convenções do SO sem imitar outro |
| 5 | **Integridade de implementação** | Componentização/kit, consistência de padrões, estados completos, sem drift/dívida silenciosa, copy consistente, docs/DESIGN batem com código, acessibilidade das definições, ausência de dark patterns/slop | Produto costurado/drift sistêmico | Sistema coerente, intencional e específico do produto |

**Bandas (porcentagem do máximo):** 18–20 Excellent (≥90%); 14–17 Good (70%+); 10–13 Acceptable
(50%+); 6–9 Poor (30%+); 0–5 Critical (<30%). Use % se alguma dimensão for `n/a` (raro; só com
motivo explícito, ex.: sem UI de dados).

**Severidade:** P0 bloqueia tarefa/falha a11y grave/perda de dados; P1 fricção real/WCAG AA
violado/convenção quebrada; P2 incômodo com contorno; P3 polimento. Se o usuário abriria suporte,
é ao menos P1.

## 2. Fontes de evidência

- **Código:** componentes, tokens/tema, copy, keymap/atalhos, persistência, threads, chamadas de
  I/O, estilos/layout.
- **Scripts:** `uiux inventory` (mapa), `uiux scan` (literais/px/motion/emoji/copy), `uiux contrast`
  (pares WCAG), `uiux tokens` (formato, grade, alvos).
- **Runtime (quando possível):** app rodando em janela mínima/padrão/maximizada, claro/escuro,
  DPI 100–200%, reduced motion, teclado; capturas; profiler; ferramenta de a11y (Accerciser/UIA/
  Accessibility Inspector).
- **Manual:** leitor de tela, zoom 200–400%, alto contraste, daltonismo, IME/dead keys, RTL/pseudo,
  retomada após suspender, falhas de I/O.

Declare no relatório o que foi estático × runtime × manual × não verificado. Não marque como
verificado o que só foi lido.

## 3. Matriz de validação

| Verificação | Estático/CI | Runtime/ferramenta | Manual |
|---|---|---|---|
| Contraste de tokens/pares | `uiux contrast` (todos os temas/estados) | capturas claro/escuro/high contrast | daltonismo, baixa visão |
| Literais de cor/px, fontes, durações, emoji, copy | `uiux scan` | — | — |
| Alvos/hit area | constantes/tokens + revisão de código | inspeção com bound rectangle | toque/ponteiro |
| Foco/teclado/ordem/trap/retorno | inventário de handlers/rotas de foco | E2E de teclado/keymap | jornada só teclado |
| Árvore a11y | definições de nome/role/estado | Accerciser/UIA/Accessibility Inspector | leitor de tela (Orca/NVDA/Narrator/VoiceOver) |
| Escala de texto/200%, janela mínima, DPI | testes de layout/snapshot (se houver) | capturas 100/125/150/200% | zoom, multi-monitor |
| Reduced motion | flag/presença de checagem | rodar com preferência ligada | todas as telas |
| Performance | revisão de I/O na thread, virtualização, filas | profiler/frame p50/p90/p99/latência | pior cenário realista |
| Erros/i18n/conteúdo hostil | testes de erro/validação/plural | — | IME, RTL, 0/1/muitos, falhas |
| Atalhos | conflitos, registro único, presença em menu/paleta | — | descobrir/executar sem mouse |
| Design system/docs | `uiux scan` + diff DESIGN×código | — | revisão de consistência |

## 4. Checklists

### 4.1 Acessibilidade (WCAG 2.2 AA + nativo)
- [ ] Texto ≥4,5:1, grande ≥3:1, UI/ícones/foco ≥3:1 em claro e escuro e todos os estados.
- [ ] Indicador de foco visível (≥2 px/3:1), não obscurecido, distinto de hover/seleção.
- [ ] Fluxo principal 100% por teclado (2.1.1), sem armadilha (2.1.2), ordem lógica (2.4.3).
- [ ] Sem atalho global de caractere único sem off/remap (2.1.4); drag com alternativa (2.5.7);
      action no up-event (2.5.2).
- [ ] Alvos ≥24×24 ou espaçamento equivalente (2.5.8); ícone-botão ≥28–32 visual/hit.
- [ ] Nome/role/valor/estado/ação na API de a11y; decoração oculta; selo de título/região.
- [ ] Erro em texto (3.3.1), com sugestão (3.3.3), labels/instruções (3.3.2), sem reentrada
      redundante (3.3.7); status anunciado sem mover foco (4.1.3).
- [ ] Texto 200% (1.4.4), reflow em janela estreita (1.4.10), text spacing (1.4.12), sem imagem de
      texto (1.4.5).
- [ ] Movimento ≤3 flashes/s, desligável/reduzível (2.3.3); auto-update/rotação >5 s pode parar
      (2.2.2); sem time limit crítico (2.2.1).
- [ ] Tooltip/popover hoverable, dispensável, persistente (1.4.13); cor não é único canal (1.4.1).
- [ ] Tema/alto contraste/reduced transparency suportados; RTL/pseudo quando aplicável.
- [ ] Modal prende foco, Esc fecha, título/descrição, retorno ao gatilho; foco não roubado por
      evento assíncrono; item virtualizado focado permanece.

### 4.2 Teclado e foco
- [ ] Toda ação importante tem atalho/caminho por teclado; atalhos registrados em fonte única, sem
      conflito, remapeáveis, exibidos em menu/tooltip/paleta; não roubam conteúdo focado.
- [ ] Tab/Shift+Tab lógico; setas em listas/árvores/grids; Home/End; Espaço alterna; Enter ativa;
      Esc fecha; Ctrl/Cmd+F busca; Ctrl/Cmd+, Ajustes; F6/equivalente cicla regiões; Shift+F10
      abre contexto.
- [ ] Foco inicial previsível em diálogo; trap; retorno ao gatilho; foco visível em todo estado.
- [ ] Elementos desabilitados fora do tab order (mas visíveis); nada de texto estático no tab order.
- [ ] Captura de atalho limpa bindings e restaura; conflito mostra o dono; Esc cancela captura.

### 4.3 Conformidade de plataforma
- [ ] Controles de janela conforme o SO (posição/ordem/comportamento); barra própria 32–40 px com
      área arrastável, duplo clique, menu de contexto da barra; janela redimensionável/mínima.
- [ ] Modificadores corretos (Cmd no macOS, Ctrl em Windows/Linux); atalhos padrão preservados;
      menu principal/menu bar com todos os comandos (plataforma que exige); indisponíveis
      visíveis/desabilitados.
- [ ] Ordem/default de botões de diálogo conforme plataforma; Esc cancela; Enter não confirma
      destrutivo.
- [ ] Tema/accent/alto contraste/reduced motion/respeito à preferência do SO; não imita chrome de
      outro SO "quase igual".
- [ ] Tray/bandeja opcional não é única via; fechar ≠ sair documentado; instância única/lock.
- [ ] DPI 100–200%/fractional; multi-monitor; diálogos no monitor pai; nunca janela fora da tela.

### 4.4 Componentes e estados
- [ ] Kit/fonte única para botão, campo, select, lista, aba, menu, diálogo, toast, tooltip.
- [ ] Todo interativo tem default/hover/focus/active/disabled/loading/error (e selected/checked/
      expanded/read-only quando aplicável), distintos sem cor.
- [ ] Nada essencial só em hover/duplo clique/botão direito; ações de linha 1–2 + overflow.
- [ ] Nome acessível em ícone-botão; tooltip com nome + atalho; ícone decorativo oculto.
- [ ] Formulários: label visível, obrigatórios, foco inicial, validação inline, preserva entrada,
      ações claras.
- [ ] Listas/tabelas: primeira coluna legível, cabeçalho congelado, filtros visíveis/estado,
      virtualização, contagem, vazio/filtrado distintos.
- [ ] Diálogos: até 3 botões, verbo específico, default seguro, foco preso/retornado, Esc.
- [ ] Toasts: 1 linha + 1 ação, 4–6 s (ação 6–8 s), pausa hover/foco, fecha manual, não cobre
      conteúdo crítico, anuncia sem mover foco; erro crítico não é toast.

### 4.5 Layout, tipografia, cor, motion
- [ ] Hierarquia em ~3 níveis; uma ação primária por contexto; squint test passa.
- [ ] Grid de espaço único (4/8/12/16/24/32/48); mais espaço acima de título; sem caixa desnecessária.
- [ ] Tipografia: ≤2 famílias, ≤6 tamanhos, ≤3 pesos; corpo 12–14; nada essencial <11; medida
      50–75ch; truncamento `…` + completo; números tabulares; 200% sem corte.
- [ ] Cor: tokens semânticos; sem literais fora de tokens; acento restrito; status com ícone/texto;
      contraste AA; dark/light desenhados; alto contraste; sem glass/glow/gradiente decorativo.
- [ ] Motion: 70–150 feedback, 150–250 painel, 200–300 overlay, ≤400; saída mais rápida; um
      momento assinatura; reduced motion testado; sem loop decorativo.
- [ ] Loading: <100 ms nada; 1–10 s indicador/gerúndio; >10 s progresso/cancelar; skeleton só
      quando layout conhecido; operação em background não bloqueia.

### 4.6 Copy e conteúdo
- [ ] Rótulo de ação nomeia resultado; mesmo termo do botão até toast; `…` correto; sem ALL CAPS/
      emoji/jargão/marketing.
- [ ] Erro: o que houve + como corrigir, sem culpar, sem stack trace; preserva trabalho.
- [ ] Vazio: 5 tipos distinguidos; ação principal clara; não finge vazio em erro/loading.
- [ ] Localização: strings externalizadas (se multi-idioma), placeholder/plural, +40%, RTL.
- [ ] Conteúdo hostil: 0/1/muitos, nomes longos, emoji/RTL, colagem normalizada.

### 4.7 Performance e edge cases
- [ ] Sem I/O/cálculo pesado na thread de UI; operações longas com feedback e cancelamento possível.
- [ ] 60 fps medido nos cenários pesados; resize/reflow espera assentar; ocioso não redesenha.
- [ ] Listas grandes virtualizadas; filas/buffers limitados com backpressure; boot rápido.
- [ ] Config/arquivo corrompido cai em default com aviso; escrita atômica; falha parcial preserva
      estado; erro de entrada não derruba; sem perda de dados em quit/cancelamento.
- [ ] Suspender/retomar, trocar de janela/aba, redimensionar, minimizar: estado preservado.
- [ ] Tooltip/popover/toast/drag/atalho têm Esc/cancelamento; IME/dead keys não disparam atalhos.

### 4.8 Design system e integridade
- [ ] `PRODUCT.md`/`DESIGN.md` (se existirem) refletem o código real; exceções/dívida documentadas.
- [ ] Componentes extraídos com critério (3+ usos iguais); sem duplicações divergentes.
- [ ] `uiux scan`/`contrast`/`tokens` sem P0/P1 não tratados; achados confirmados no código.
- [ ] Nenhum dark pattern/slop (marketing, urgência falsa, opt-in, template genérico, emoji-ícone).

## 5. Template de relatório de audit

```markdown
## Audit: <alvo>
Method: static + source review [ + runtime/manual: <o que> ]
Scope: <arquivos/telas/estados/plataformas; o que não foi verificado>

### Audit Health Score
| # | Dimensão | Nota | Achado-chave |
|---|---|---|---|
| 1 | Acessibilidade | ? | ... |
| 2 | Desempenho | ? | ... |
| 3 | Temas e tokens | ? | ... |
| 4 | Adaptação e plataforma | ? | ... |
| 5 | Integridade de implementação | ? | ... |
| **Total** | | **??/20** | **[Banda]** |

### Executive Summary
<2–4 frases: banda, contagem P0/P1/P2/P3, top 3–5 issues, próximos passos>

### Detailed Findings by Severity
#### P0 — Blocking
- **[P0] Título** — Location: `path:line` — Category: <dimensão> — Impact: <...> — Standard:
  <WCAG/HIG/princípio> — Fix: <concreto> — Command sugerido: `<comando>`
#### P1 — Major
...
#### P2 — Minor
...
#### P3 — Polish
...

### Systemic Patterns
- <ex.: 18 literais de cor em 7 arquivos; alvos <24 px em toda a toolbar; estados de foco ausentes
  no kit>

### Positive Findings
- <o que está funcionando e deve ser mantido/replicado>

### Recommended Actions
1. `<comando>` — <por quê, escopo, issue IDs>
2. `<comando>` — ...
(terminar em `polish` se houver correções)

### Run Notes / Not Verified
<scripts usados, dados/estados exercitados, o que ficou de fora (sem display, sem leitor de tela,
sem plataforma, sem runtime)>
```

## 6. Definition of Done (por tela/fluxo)

- [ ] Zero P0/P1 abertos no escopo; P2/P3 registrados com prazo/plano.
- [ ] Checklist de acessibilidade 4.1 aplicável completo; o que não deu para validar está declarado.
- [ ] Contraste/tokens rodados (claro/escuro/estados); `scan` sem literais críticos não configurados.
- [ ] Teclado completo, foco visível/retornado, Esc/Enter/setas corretos.
- [ ] Estados completos (vazio/loading/erro/cheio/selecionado), copy revisada, conteúdo hostil ok.
- [ ] Janela mínima/padrão/maximizada, 200% texto, reduced motion, DPI/monitor testados ou
      explicitamente não verificados.
- [ ] Desempenho: sem bloqueio de UI, 60 fps medido nos cenários pesados (quando houver ferramenta).
- [ ] `DESIGN.md`/docs atualizados se o sistema mudou; testes registrados no projeto.
