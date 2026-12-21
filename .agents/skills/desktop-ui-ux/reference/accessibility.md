# Acessibilidade para apps desktop

Alvo padrão: **WCAG 2.2 AA**, aplicado a app desktop (janela/view = página, anúncio via API
nativa) **mais** a árvore de acessibilidade da plataforma. WCAG não substitui AT-SPI2/UIA/
NSAccessibility; ambos são necessários.

## 1. Contraste e percepção

- Texto normal ≥4,5:1; texto grande (≥18 pt ou 14 pt negrito) ≥3:1; ícones/controles/gráficos
  essenciais ≥3:1; indicador de foco com mudança ≥3:1. Testar claro, escuro e alto contraste.
- Cor nunca é o único meio (WCAG 1.4.1, 1.4.11): estado/erro/seleção/status/diff têm ícone,
  texto, forma ou espessura. Simular daltonismo nas telas críticas.
- Texto sobre imagem/gradiente/terminal precisa de fundo sólido/scrim garantindo contraste.
- Placeholder e texto desabilitado continuam legíveis; não use "cinza claro minimalista" como
  texto de corpo.

## 2. Teclado, foco e ordem

- **Tudo operável por teclado** (2.1.1): navegação, ações, menus, abas, diálogos, listas, drag
  alternativo (2.5.7), redimensionar painéis. Sem armadilha de teclado (2.1.2) — exceção legítima:
  foco preso em modal, com saída por Esc/botão.
- **Foco visível** (2.4.7) e **não obscurecido** (2.4.11): anel ≥2 px, contraste ≥3:1, nunca
  removido sem substituto; não coberto por tooltips/sticky/overlays.
- **Ordem lógica** (2.4.3): segue leitura visual; listas usam setas; foco inicial no primeiro
  campo útil; retorno de foco ao gatilho ao fechar overlay; foco não fica em elemento oculto.
- **Atalhos:** nenhum atalho global de caractere único sem opção de desligar/remapear ou só com
  foco (2.1.4); atalhos padrão de edição preservados; durante IME/composição não disparar atalhos;
  atalho de ação indisponível não consome a tecla (deixa o conteúdo receber).
- **Drag & drop:** alternativa por teclado/menu (2.5.7); ação no up-event (2.5.2); cancelar com
  Esc; nunca perder dados em drop inválido.

## 3. Alvos e ponteiro

- Piso WCAG 2.2 AA: **24×24 px** (ou espaçamento em círculo de 24 px que não sobreponha outro
  alvo); confortável no desktop 28–32 px; ≥40–44 px se houver toque. Área de hit invisível pode ser
  maior que o ícone (ex.: divisor de split com hit 8–12 px).
- Espaçamento entre alvos vizinhos ≥4–8 px; ações destrutivas longe de ações frequentes.
- Cursor coerente: I-beam em texto, seta em controles, resize em divisores, pointer apenas se a
  plataforma usar; não dependa de hover para revelar a única ação.

## 4. Texto, escala e adaptação

- Texto escalável até **200%** (1.4.4) sem perda de conteúdo/função; layout reflui em janela
  estreita (~320 px de conteúdo, 1.4.10); suportar espaçamento de texto ampliado (1.4.12) sem
  sobreposição.
- Tamanhos relativos/escala semântica em vez de px fixo por componente; alturas de controle
  acomodam fonte maior; truncar com `…` + tooltip só onde é aceitável, nunca em erro/ajuda/ação.
- DPI 100–200% e monitores com escalas diferentes; ícones/fontes nítidos; multi-monitor e
  reconexão não deixam janela fora da tela.
- RTL/i18n: usar start/end, espelhar ícones direcionais (não logos/checkmarks), não concatenar
  frases, plural/declinação por regra, formatação de data/número/moeda por locale, pseudolocale
  (+30–40% de comprimento), IME/dead keys/ABNT2 funcionando sem disparar atalhos indevidos.
- Sem imagens de texto (1.4.5); texto essencial não fica em canvas/imagem sem equivalente.

## 5. Semântica e árvore de acessibilidade

| Plataforma | API | O que expor |
|---|---|---|
| Linux | AT-SPI2 (D-Bus) | Accessible (nome, descrição, papel/estado), Action (ações), Component (bounds, foco), Text/Value/Selection/Table quando aplicável; responder rápido (~800 ms); eventos de mudança |
| Windows | UI Automation (UIA) | Properties (Name, AutomationId, IsEnabled, IsKeyboardFocusable, BoundingRectangle) + control patterns (Invoke, Value, Toggle, ExpandCollapse, Selection, RangeValue, Text, Window) |
| macOS | NSAccessibility | role, label, value, enabled, focused, children, ações (AXPress etc.), notificações de mudança; views customizadas expõem elementos |

Contrato mínimo por tela:
- Todo controle interativo tem **nome curto e descritivo** (botão só-ícone: "Nova aba", "Fechar
  aba", "Alternar sidebar"); campo tem label; listas/abas/menus têm papel e itens.
- Papel, valor e estados (habilitado, focado, selecionado, marcado, expandido, modal, ocupado)
  refletem a UI real; decoração é oculta.
- Texto estático não entra no tab order; não use campo editável como texto estático.
- Regiões da janela (sidebar, conteúdo, painel) têm rótulo; título da janela/diálogo descreve o
  propósito/contexto (2.4.2); não fique só no nome do app.
- Ações expostas funcionam via teclado/AT (mesmo handler); bounds corretos em DPI/scroll.
- Mudanças importantes (loading, erro, sucesso, toast, título) são anunciadas **sem mover foco**
  (4.1.3); terminal/área de fluxo não é live region que inunda o leitor.
- Modais: expõem título/descrição e estado modal; foco preso; retorno ao gatilho.
- Listas virtualizadas expõem contagem/posição; item focado não some; se sumir, foco vai ao
  vizinho lógico.

Se o toolkit não tem árvore de acessibilidade nativa, trate como lacuna bloqueante conhecida:
documente, adicione camada/ponte (ex.: AccessKit/APIs nativas) ou ao menos mantenha o modelo de
nome/role/estado pronto para ligar; nunca considere "só visual" como resolvido.

## 6. Erros, status e recuperação

- Erro identificado em texto (3.3.1), com sugestão de correção (3.3.3), perto da causa; labels e
  instruções claras (3.3.2); preservar entrada; foco vai ao campo em erro.
- Ações críticas: confirmação proporcional/undo; não exigir reentrada de dados já fornecidos
  (3.3.7); autenticação acessível (3.3.8).
- Mensagens de status/toasts anunciadas por API/região de status; erro crítico persiste e é
  alcançável por teclado (não some em 5 s).
- Nada de time limit essencial sem opção de estender (2.2.1); auto-atualização/rotação >5 s pode
  ser pausada/parada (2.2.2); nada piscando >3×/s (2.3.1); movimento desligável/reduzido (2.3.3).

## 7. Movimento, transparência e contraste do sistema

- Respeitar **reduzir movimento** do SO e/ou opção no app: substituir slide/scale/spring/parallax
  por fade curto ou corte, mantendo feedback e estado final; desligar shimmer, auto-scroll, loops
  decorativos; nunca "desligar tudo" removendo feedback essencial.
- **Alto contraste/Increase Contrast/forced colors:** cores e variáveis do sistema quando possível;
  bordas 2 px em superfícies transitórias; não depender de sombra/blur; testar temas.
- **Reduce Transparency:** fallback opaco para blur/materiais.
- **Texto/bold:** suportar escala de texto do SO; não desabilitar escalonamento global; fonte
  cresce sem cortar layout.

## 8. Validação — o que dá para automatizar × manual

Estático/unitário (rode sempre que possível):
- contraste de tokens/pares em claro/escuro e estados (script `contrast`);
- literais de cor/px fora da grade, tamanhos mínimos de alvo/tipografia (script `scan` + revisão);
- registro de atalhos sem conflito, presença de atalho em menus/paleta;
- componentes/kit com estados declarados; strings externalizadas/plural; ausência de emoji como
  ícone; presença de rótulo de a11y nas definições de componentes;
- testes de layout com fonte máxima/200% e janela mínima (quando houver harness).

Runtime/ferramentas (quando houver display/plataforma):
- inspectores de a11y: Accerciser/AT-SPI2, Accessibility Insights/UIA, Accessibility Inspector/
  VoiceOver; verificar nome/role/estado/ação/foco por tela;
- E2E de teclado: Tab/Shift+Tab/Enter/Esc/setas; ordem, trap em modal, retorno de foco, drag
  alternativo;
- capturas em claro/escuro/alto contraste, DPI 100–200%, reduced motion ligado.

Manual (obrigatório para declarar "acessível"):
- jornada primária só com teclado; leitor de tela (Orca/Narrator/NVDA/VoiceOver) em telas/fluxos
  críticos; zoom/texto 200–400%; alto contraste; reduced motion; daltonismo; IME/RTL; erros e
  recuperação; tooltips/popovers dispensáveis e hoverable.

## 9. Definition of Done de acessibilidade (por tela/componente)

- [ ] Nome, papel, valor, estados e ações expostos na árvore de a11y; decoração oculta.
- [ ] 100% operável por teclado; ordem lógica; foco visível 2 px/3:1 e não obscurecido; retorno.
- [ ] Contraste AA (4,5:1 texto / 3:1 grande/UI/foco) nos dois temas e estados.
- [ ] Alvos ≥24×24 (preferir 28–32) com espaçamento; ícone-botão com nome + tooltip.
- [ ] Sem cor como único canal; status com ícone/texto/forma.
- [ ] Texto 200%, janela estreita e pseudolocale sem corte/sobreposição; RTL se suportado.
- [ ] Reduced motion, alto contraste e (se houver transparência) reduce transparency respeitados.
- [ ] I/O fora da thread de UI; loading com feedback; erros acionáveis, anunciados e persistentes.
- [ ] Atalhos sem conflito, sem roubar conteúdo focado; documentados em menu/tooltip/paleta.
- [ ] O que não foi verificado (leitor de tela/plataforma) está declarado no relatório.

## 10. Anti-padrões

- `outline: none`/foco removido; foco só por mudança sutil de cor; elemento `div/span` clicável
  sem papel/ação de teclado; botão só-ícone sem nome.
- Contraste só no default; ícone cinza claro; borda invisível como fronteira de campo.
- Modal sem trap/retorno de foco; Esc não fecha; clique fora descarta dados; overlay em cascata.
- Alvo 14–16 px sem área invisível; ações só no hover; drag sem alternativa; duplo clique
  obrigatório.
- Toast de erro que some; notificação que rouba foco; texto que corta em 200%; layout que quebra em
  janela mínima; RTL espelhando logo/checkmark.
- Motion ignorando reduced motion; flash >3×/s; animação bloqueando leitura/interação.
