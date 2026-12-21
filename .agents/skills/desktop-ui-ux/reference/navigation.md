# Navegação, teclado, foco e busca

O usuário deve saber onde está, como voltar, o que pode fazer agora e como fazer sem o mouse.
Navegação é reconhecimento + atalhos + locais estáveis.

## 1. Estrutura de navegação

- **Sidebar/rail** para destinos/locais (projetos, repositórios, caixas, contas): ≤2 níveis,
  colapsável, cabeçalho com título + ação primária, item ativo claro (contraste/indicador, não só
  cor), estado (badge/ponto) só para atenção acionável, rodapé sem ação crítica.
- **Abas** para documentos/conteúdo/painéis alternáveis; não use abas para ações de comando;
  overflow acessível; menu de contexto; preservar histórico/posição por aba quando possível.
- **Painéis/docks** para ferramentas auxiliares (terminal, saída, propriedades): posição/visibilidade
  lembradas; atalhos de foco/toggle; foco do painel visível.
- **Breadcrumb/trilha** quando a profundidade >2 ou o detalhe herda contexto da coleção; título do
  contexto atual no cabeçalho/janela (não só o nome do app).
- **Wayfinding:** estado ativo na navegação, título da tela/painel, foco inicial previsível, voltar
  restaura seleção/scroll/filtro, nada de navegação só-ícone sem rótulo/tooltip.
- **Profundidade máxima 2 níveis** na navegação principal; mais que isso vire busca/paleta/seções.

## 2. Teclado e foco

- **Tudo operável só com teclado.** Tab/Shift+Tab percorre controles na ordem visual/lógica;
  listas/árvores/grids usam setas; Home/End; PageUp/Down; Espaço alterna/ativa; Enter confirma/
  abre; Esc fecha/cancela overlay, popover, menu, busca; F6 (ou atalho equivalente) cicla regiões
  (sidebar → barra → abas → conteúdo → inspetor); Shift+F10/tecla Menu abre contexto.
- **Ordem de foco** segue leitura (topo→baixo, esquerda→direita; espelha em RTL). Não coloque texto
  estático no tab order; elementos desabilitados não recebem foco; itens virtualizados mantêm o
  foco visível e montado.
- **Indicador de foco** ≥2 px, contraste ≥3:1, offset 1–2 px, distinto de hover/seleção, nunca
  removido sem substituto. Foco aparece em qualquer navegação por teclado e, quando possível, no
  clique de acordo com a plataforma.
- **Overlays:** ao abrir, foco vai para o primeiro controle útil (ou para o diálogo); foco preso
  (Tab cicla dentro); Esc fecha; ao fechar, foco volta ao gatilho. Não roube foco para notificação
  assíncrona; anuncie via status/live region.
- **Captura de atalho** (quando houver): suspenda bindings durante a captura para a combinação não
  executar a ação; cancele com Esc; valide conflito e mostre o dono; restaure sempre.
- **Nunca roube teclas do conteúdo focado:** campo de texto usa Ctrl/Cmd+C/V/X/Z/A; terminal/editor
  recebe suas teclas. Ações de app que colidem usam modificadores adicionais (ex.: Ctrl+Alt+… ou
  Ctrl+Shift+…) e só disparam quando aplicáveis. Ação indisponível → tecla segue para o conteúdo.
- **Atalhos padrão** (respeitar por plataforma): ver `reference/platform.md`. Atalhos customizados
  ficam num registro único (nome, rótulo, chord, ação), são remapeáveis, sem conflito e aparece na
  UI (menu, tooltip, paleta, cheatsheet).

## 3. Command palette

- **Anatomia:** overlay centrado, campo com foco automático, busca fuzzy (sem acento, casa título,
  subtítulo, categoria e atalho), lista agrupada por categoria, item com ícone/título/subtítulo/
  atalho à direita, seleção inicial no primeiro resultado, navegação setas/Home/End, Enter executa,
  Esc fecha, clique executa.
- **Itens desabilitados aparecem com o motivo** no subtítulo (nunca escondidos sem explicação);
  ações sem contexto ficam claras (ex.: "Nenhuma aba selecionada").
- **Recentes/frequência** ordenam após o match; ordem estável e explicável (não "ranking mágico"
  que muda a cada abertura).
- **Nomes consistentes** com menus/botões/atalhos; toda ação de menu importante tem item na paleta;
  a paleta também busca lugares/arquivos/configurações quando fizer sentido.
- **Portas de entrada:** botão/ícone de busca visível + atalho documentado + dica na primeira vez +
  estado vazio com sugestões. A paleta **não** é a única forma de achar ação essencial.
- **UI de busca local** (`Ctrl/Cmd+F`): barra/popover com foco, Enter próximo, Shift+Enter anterior,
  contagem, Esc fecha e restaura seleção; destaque de resultado com contraste AA; opção "buscar em
  tudo" se fizer sentido.

## 4. Menus e context menus

- **Menu principal:** todos os comandos do app acessíveis (no macOS via menu bar nativo, no
  Linux/Windows via menu principal/☰); agrupados por tarefa; itens com verbo; atalhos à direita;
  indisponíveis visíveis e desabilitados (com motivo/ajuda); submenu ≤1 nível; `…` quando abre
  diálogo; itens de toggle alternam rótulo (Mostrar/Ocultar).
- **Context menu:** curto e relevante ao alvo; destrutivo separado no fim; sem atalhos no macOS
  (ficam no menu bar) e com atalho conforme convenção em Windows/Linux; abrir por teclado; clicar
  com botão direito não deve roubar seleção/edição do conteúdo sem motivo.
- **Overflow "…":** sempre presente quando há ações secundárias; tooltip explícito; não esconda a
  ação primária intacta no overflow.
- **Barra de ferramentas/header:** grupos lógicos (≤3), ícones essenciais com tooltip + atalho,
  overflow para o resto, área vazia arrastável na barra de título; nada de ações destrutivas
  soltas ao lado de primárias.

## 5. Ajustes e preferências

- Acessíveis por `Ctrl/Cmd+,` e menu; dentro da janela (tela/overlay) ou janela própria conforme
  plataforma; busca interna quando houver muitas opções; seções nomeadas pelo trabalho/domínio.
- Cada opção: label claro, descrição curta do efeito, valor atual, valor padrão/restaurar. Escopo
  visível (app vs projeto/workspace) quando houver.
- **Defaults fortes e seguros**; o usuário comum nunca precisa abrir Ajustes para a tarefa
  principal. Config avançada em JSON/arquivo/CLI como válvula: sincronizada com a UI, validada,
  documentada, com "abrir arquivo" e mensagens de erro amigáveis.
- Mudanças aplicam sem reiniciar quando possível; nada de preferência escondida/duplicada em duas
  telas com nomes diferentes; migração de formato automática; opções perigosas explicadas e
  reversíveis. Tema do sistema, reduzir movimento, tamanho de fonte e acessibilidade ficam fáceis
  de achar.

## 6. Busca e filtros

- Filtros ativos sempre visíveis (chips/resumo) com "limpar"; o conteúdo corresponde ao filtro
  exibido (sem estado "dirty"); busca abrange todas as colunas relevantes, não só visíveis;
  placeholder com exemplo do que é buscável.
- Resultados: mostrar contagem, vazio com sugestão de corrigir filtro, carregamento incremental
  para listas grandes, preservar busca/filtro ao voltar do detalhe.
- Não exija sintaxe avançada para o caso comum; se houver sintaxe, ofereça ajuda/autocomplete.

## 7. Anti-padrões

- Navegação de 3+ níveis, menus profundos, hamburger escondendo navegação principal em desktop,
  ações essenciais só em hover/botão direito/paleta.
- Atalhos que roubam o conteúdo focado ou atalhos globais de caractere único; conflito sem aviso;
  atalho sem correspondente visível na UI.
- Ordem de foco ilógica, foco invisível, foco preso fora do modal, foco roubado por evento
  assíncrono, Tab chegando em texto não interativo.
- Paleta com nomes diferentes do menu, ranking instável, itens indisponíveis sem motivo,
  depender só da paleta para descobrir comandos.
- Ajustes duplicados, opção sem default/restauração, configuração obrigatória para usar o básico,
  mudança que exige reiniciar sem aviso.
- Filtro escondido que deixa o usuário pensar que está vendo tudo; busca que não limpa ao fechar.

## 8. Checklist

- [ ] Toda ação importante tem caminho visual + teclado; atalho registrado sem conflito, exibido
      em menu/tooltip/paleta, sem roubar teclas do conteúdo.
- [ ] Ordem de foco lógica; foco visível e não obscurecido; modal prende e devolve foco; Esc fecha.
- [ ] Paleta com busca fuzzy, categorias, atalhos visíveis, itens desabilitados com motivo e
      recentes; botão/atalho de entrada visível.
- [ ] Menus completos/agrupados, indisponíveis explicados, submenu ≤1 nível, `…` onde abre passo.
- [ ] Ajustes pesquisáveis (se grandes), defaults seguros, escopo claro, config texto validada e
      sincronizada, reset disponível.
- [ ] Wayfinding: contexto atual visível, ativo na navegação, voltar restaura seleção/scroll/filtro.
- [ ] Sidebar ≤2 níveis, colapsável, largura lembrada, sem ação crítica no rodapé.
- [ ] Filtros/busca com estado visível, limpar, contagem e vazio útil; conteúdo fiel ao filtro.
