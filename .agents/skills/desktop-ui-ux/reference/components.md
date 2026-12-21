# Componentes, estados e interação

Um bom app desktop é feito de **poucos componentes consistentes**, com estados completos e
anatomia previsível. Componentes novos devem compor os existentes; não recrie botão/campo/modal
a cada tela.

## 1. Contrato de componente

Todo componente interativo declara em um lugar só (kit/design system):

- **Anatomia:** partes, tamanhos, ícone/rótulo, área de hit, alinhamento.
- **Tokens:** cores, espaçamento, tipografia, raio, elevação — todos por papel semântico.
- **Estados** (veja matriz abaixo) e como cada um difere visual **e** semanticamente.
- **Teclado/foco:** como entra no Tab, setas, Enter/Space, Esc, atalhos; nome acessível e papel.
- **Conteúdo:** limites de texto (1 linha? trunca? quebra?), número mágico? estado vazio?

Regras de sistema:
- Mesmo componente para a mesma intenção em todo lugar; mesma ação com mesmo rótulo/ícone/atalho.
- Variantes por **intenção** (primary, secondary, ghost, danger), nunca por cor solta.
- Não crie variações visuais para "diferenciar" telas; diferenciação vem de hierarquia e layout.
- Componente não guarda regra de negócio nem faz I/O; recebe dados prontos e devolve eventos.
- Token by intent: erro usa token semântico de erro, ação primária usa `accent`/primary, texto
  secundário usa `text-muted` — não use "gray-400" direto no componente.

## 2. Matriz de estados

Base obrigatória (estender com `selected/checked/expanded/read-only` conforme o controle):

| Estado | O que comunicar | Pista visual (não só cor) |
|---|---|---|
| Default | disponível, em repouso | superfície/borda/tipografia normal |
| Hover | alvo sob o ponteiro | mudança sutil de fundo/borda; cursor coerente |
| Focus-visible | alvo do teclado | anel ≥2 px, contraste ≥3:1, distinto de hover/seleção |
| Active/pressed | ação em curso (mouse/tecla) | deslocamento/escurecimento rápido; feedback <100 ms |
| Disabled | existe, mas indisponível | contraste menor porém legível; motivo em tooltip/ajuda; não recebe foco |
| Loading | operação em andamento | spinner/indicador + texto no gerúndio; mantém contexto, evita clique duplo |
| Error/invalid | valor/ação inválida | ícone + mensagem + borda/realce; texto diz o que corrigir |
| Selected/checked | item escolhido | contraste + ícone/check/indicador; distintos de focus/hover |
| Expanded/collapsed | seção/árvore aberta | chevron rotacionado + estado acessível; animação curta |
| Read-only | visível, não editável | aparência próxima ao normal, sem foco; não confundir com disabled |

- Em **compacto** ainda é preciso distinguir hover/focus/selected/disabled; não comprima estados.
- Não dependa de hover para revelar a única forma de executar algo essencial: a ação também existe
  em menu/contexto/paleta/atalho e aparece quando recebe foco de teclado.
- Loading não vira "disabled genérico": mantenha o rótulo/ícone em estado ocupado e anuncie.
- Erro é persistente até ser corrigido; não é toast que desaparece.

## 3. Botões e ações

- Hierarquia: **primary** (ação mais provável, 1 por contexto; Enter quando seguro), **secondary**
  (ações de apoio), **ghost/tertiary** (baixa ênfase, ícone-botão), **danger** (destrutivo, texto
  explícito e separado).
- Rótulo com verbo específico ("Apagar worktree", "Abrir repositório"), não "OK/Sim/Continuar"
  quando há consequência. Ação que abre outro passo usa `…` no rótulo ("Exportar…").
- Altura 28–36 px (desktop), pequeno 24–28 px; área de hit ≥24×24 (ideal 32–40) inclusive para
  ícone-botão; ícone 16–20 px com padding; tooltip com nome + atalho em botões só-ícone.
- Botão de ícone precisa de **nome acessível**; ícone decorativo é oculto para AT.
- Estado `pressed` visível; clique repetido bloqueado em ação com I/O (vira spinner/gerúndio).
- Não coloque 5 botões de mesmo peso; resto em menu overflow/contexto. Destrutivo nunca ao lado de
  primário com mesmo peso, nem default de Enter.
- Ações de linha: 1–2 visíveis (a mais frequente + menu "…"); o resto em contexto/overflow; ações
  desabilitadas explicam o porquê (tooltip/ajuda).

## 4. Campos, formulários e seleção

- **Label sempre visível** (acima ou à esquerda), nunca só placeholder; placeholder é exemplo/dica.
  `id`/label associados para acessibilidade; texto de ajuda curto quando o campo não é óbvio.
- **Foco:** primeiro campo útil/obrigatório vazio; borda/anel de foco; não pule de campo em erro.
- **Validação:** inline ao sair/editar com debounce quando fizer sentido, não só no submit;
  mensagem ao lado do campo com causa + correção; preserva o valor digitado; `required` marcado.
- **Tipos de controle pelo dado:** escolha entre poucas opções → radio/segmented/select; muitas →
  busca/seletor; booleano → checkbox/switch; data → date picker com entrada digitável ou formato
  claro; número → stepper/input com limites; senha → mostrar/ocultar, sem caps-lock surprise.
- **Selects/dropdowns/menus:** navegáveis por setas, Home/End, digitação (type-ahead), Enter/Space,
  Esc fecha; indicam seleção atual; abrem sem cortar no limite da janela.
- **Checkboxes/switches:** label clicável; estado indeterminado quando aplicável; switch só para
  efeito imediato (sem "Salvar"), checkbox para seleção a confirmar.
- **Formulário:** seções com título; `<8` campos obrigatórios pode ser diálogo; longo → página ou
  seções com "mostrar mais"; colunas responsivas 1–2 (até 4 se necessário); defaults inteligentes;
  ações Salvar/Cancelar claras; aviso de alterações não salvas; nunca perder entrada em erro.
- **Editor de texto/terminal:** preservar atalhos nativos do conteúdo; seleção, copiar/colar e
  desfazer funcionam; composição IME/dead keys; colar texto multilinha em campo de uma linha vira
  uma linha quando fizer sentido.

## 5. Listas, tabelas e árvores

- Linha de lista: 1–2 linhas de texto, ícone consistente, seleção clara, hover/focus; ações
  reveladas no hover **também** acessíveis por foco/menu/contexto; alvo da linha ≥28–32 px.
- Teclado: setas cima/baixo, Home/End, PageUp/Down, Enter ativa, Espaço seleciona, type-ahead
  quando lista longa, Shift+setas seleção múltipla se houver.
- Tabela: primeira coluna legível; ordem padrão por importância; cabeçalho (e 1ª coluna se
  preciso) congelado; ordenação indicated por seta; filtros visíveis + resumo de ativos; contagem
  de itens; 1–2 ações inline; ações em lote com toolbar de seleção; virtualização para volume;
  indicar colunas ocultas; não renderizar 10 mil linhas de uma vez.
- Árvore: expandir/recolher com chevron e estado acessível; preservar expansão; indentação clara
  sem linhas decorativas demais; setas navegam e expandem; seleção e foco distintos.
- Vazio/filtrado: "Nenhum item" ≠ "Nenhum resultado para <filtro>" — ofereça limpar filtro/ação.

## 6. Abas, menus e paleta

- **Abas:** conteúdo/documentos; aba ativa inequívoca (peso/contraste/indicador, não só cor); teclado
  Ctrl+Tab/Ctrl+PageUp/Down e clique; menu de contexto (fechar, fechar outras, duplicar, renomear
  se suportado); overflow acessível; fechar aba com alterações não salvas pede confirmação/undo.
- **Menu principal:** agrupado por tarefa, itens com verbo, separadores entre grupos, itens
  indisponíveis visíveis e desabilitados (com motivo), submenu ≤1 nível, atalho à direita.
- **Context menu:** curto, só relevante; destrutivo no fim; submenu ≤1 nível; não é única via para
  ação essencial; teclado abre (Shift+F10/tecla Menu) e navega com setas/Esc.
- **Menu overflow "…":** sempre com tooltip "Mais ações"; lista ações do item/seção.
- **Command palette / busca de comandos:** campo único com foco automático; busca fuzzy (sem
  acento, casa com atalho), resultados agrupados por categoria, atalho à direita, itens
  desabilitados com **motivo no subtítulo**, recentes, seleção inicial no primeiro resultado,
  setas + Enter + Esc, vazio com sugestão. Ícone/botão visível de busca e atalho documented.
  A paleta complementa menus/UI visível — não é a única porta de entrada.

## 7. Notificações, banners, toasts e progresso

- **Indicador:** ponto/badge/ícone no elemento (não lido, estado, contagem); só para estado
  acionável/novo; sem cor como único sinal; some ao resolver.
- **Toast/snackbar:** canto inferior (respeite zona de conteúdo), 1 linha + 1 ação no máximo; 4–6 s
  (com ação 6–8 s); pausa no hover/foco; fecha manualmente; máx 3 visíveis; não cobre conteúdo
  crítico nem é o único lugar de erro crítico. Anuncie via região de status sem mover foco.
- **Banner/inline:** estado persistente/contextual (erro de carregamento, modo offline, aviso de
  configuração); não some sozinho; ação clara; uma faixa por área, sem empilhar.
- **Notificação de sistema (SO):** só evento relevante fora do app; respeite DND; agrupe/atualize
  o mesmo objeto sem realertar; nunca marketing sem opt-in.
- **Progresso:** indeterminado para <10 s (spinner + descrição curta), determinado para operação
  longa com cancelar; operação em background não bloqueia UI; spinner em botão só para I/O;
  skeleton só quando layout é conhecido e espera >~200–300 ms; sem shimmer em reduced motion.

## 8. Diálogos, confirmações e undo

- **Confirmação destrutiva:** título descrevendo o fato ("Apagar worktree"), corpo curto com
  consequência/dados afetados, botões [Cancelar] [Apagar worktree] (verbo específico, danger),
  default seguro, Esc cancela, Enter não dispara destrutivo; navegação por Tab.
- **Undo:** para ação reversível (mover, arquivar, fechar aba sem perda, remover script, limpar
  notificação), toast com "Desfazer" e tempo suficiente (6–8 s, pausa no hover/foco). Guarde o
  necessário para desfazer de verdade; se não dá para desfazer, seja pessimista (confirme/previna).
- **Dialog input:** foco no primeiro campo, validação inline, Enter envia só quando válido/seguro,
  Cancela restaura estado anterior, sem perder texto em erro.
- **Overlay acessível:** diálogo com título/descrição, foco preso, retorno de foco, clique fora
  só se não houver dados; um overlay por vez, nunca cascata.

## 9. Ícones e assets

- Ícone é para ação/objeto reconhecível, não decoração; remover ícones que não codificam nada.
- Conjunto único (mesma grade/traço/peso): 16 px em listas/barras, 20–24 px em ações principais;
  alinhamento óptico; não escalar ícone além de ~1,5× junto com texto.
- **Nunca emoji/glifo Unicode como ícone de UI**; nunca ícone só-ícone sem nome acessível/tooltip.
- Ícone em estado ativo/erro/selecionado acompanha o texto (não é o único portador de sentido).
- Ilustração só quando explica (empty state, onboarding), simples e no tom do produto; nada de
  mascote/arte decorativa competindo com tarefas.

## 10. Checklist rápido de componentes

- [ ] Existe um único componente/kit para cada padrão (botão, campo, select, lista, aba, menu,
      diálogo, toast); telas não recriam a roda.
- [ ] Todos os estados aplicáveis existem e são distintos sem cor.
- [ ] Foco visível em todo interativo; ordem de Tab lógica; Esc/Seta/Enter/Space funcionam.
- [ ] Nome acessível, papel e estado expostos na árvore de acessibilidade.
- [ ] Alvos ≥24×24 (ideal 28–32) e espaçamento entre vizinhos.
- [ ] Texto longo trunca com `…` + tooltip/valor completo; não quebra layout.
- [ ] Nenhuma ação essencial depende de hover, duplo clique ou botão direito.
- [ ] Ação destrutiva protegida (undo ou confirmação específica) e separada da primária.
- [ ] Feedback de I/O proporcional ao tempo; erro persistente e acionável; sucesso discreto.
