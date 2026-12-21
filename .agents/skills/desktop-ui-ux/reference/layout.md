# Layout, shell de janela e espaço

Escolha a estrutura pelo **trabalho** (quem usa, por quanto tempo, quantos objetos), não para
"caber tudo". Depois ajuste hierarquia, ritmo e densidade.

## 1. Arquitetura da janela

Padrões recorrentes em apps desktop:

```text
Janela primária
├── Barra de título / toolbar (32–36 px)   app/contexto · ações globais · controles de janela
├── [Sidebar opcional] 180–320 px padrão, ≤2 níveis, colapsável, largura lembrada
├── Área principal
│   ├── Abas do documento/painel (tabs do conteúdo, não ações)
│   └── Conteúdo (canvas, terminal, editor, lista, detalhe, formulário)
├── [Inspetor/painel auxiliar opcional] à direita, redimensionável, um painel por vez
└── Barra de status (20–26 px)  estado à esquerda · métricas/indicador à direita
```

- **Uma janela primária com views** é preferível a várias janelas; Ajustes, Sobre e detalhes
  podem abrir dentro da janela (ou janela auxiliar modal quando a plataforma/tarefa pedir).
- **Sidebar:** navegação de alto nível, **≤2 níveis** (ex.: repositório → worktree; projeto →
  documento). Cabeçalho com título + ação primária (`+`); rodapé sem ação crítica; itens de
  1–2 linhas com ícone consistente; seleção por contraste + indicador (não só cor); colapsável e
  largura persistida; filtro/busca no topo quando a lista cresce.
- **Abas:** para conteúdo/documentos/painéis alternáveis. Barra separada da área de arrasto da
  janela quando a barra de título é própria. Aba ativa clara; ações do strip (`+`, split, etc.) no
  final; fechar só na hover/ativa mas com alvo ≥24 px e também no menu de contexto/atalho.
  Menu de contexto em aba: duplicar, renomear (quando suportado), fechar, fechar outras, mover
  para painel/outra janela. Evite overflow invisível: scroller horizontal ou menu de abas.
- **Painéis/docks:** se o app tem mais de um painel útil (navegação, terminal, saída/log,
  propriedades), permita posicionar/ocultar por atalho e menu, lembrando o estado. Painéis
  auxiliares não competem com o conteúdo: largura mínima/máxima, divisor com área de hit ≥8–12 px
  e ajuste por teclado (setas com foco no divisor).
- **Splits:** divisor fino visual, hit area generosa; foco no painel por clique/atalho; painel
  focado com indicador sutil; zoom de painel (maximizar/restaurar) e equalizar são baratos e úteis;
  nunca refluir conteúdo caro a cada pixel de arrasto (espere o tamanho assentar).
- **Barra de status:** discreta, 1 linha, não é lixeira de erros; mensagem temporária + estado
  persistente; erro pode aparecer aqui, mas erro crítico também é persistente/anunciado.
- **Paleta de comandos, busca, menus:** overlays/popovers; foco preso/retornado; um overlay por vez.

## 2. Layout de dados e detalhe

- **Master-detail / lista + objeto:** lista para encontrar/comparar/agir; objeto com cabeçalho que
  responde "o que é isso?" em 2 segundos. Preserve seleção/contexto ao voltar; filtros visíveis e
  com estado explícito; colunas na ordem de importância; ação principal no detalhe.
- **Painel lateral/inspetor não modal:** para inspeção/edição de propriedades mantendo a lista
  visível; largura mínima; não coloque a finalização do fluxo principal no painel lateral.
- **Formulários:** seções com título; colunas 1–2 em desktop (não uma coluna infinita); labels no
  topo ou à esquerda de forma consistente (nunca placeholder como label); obrigatórios marcados;
  foco inicial no primeiro campo obrigatório vazio; validação inline com causa + correção; campos
  raros em "opções avançadas"; ações de salvar/cancelar claras/ancoradas.
- **Tabelas e árvores:** primeira coluna = identificador legível; cabeçalho congelado; filtros
  visíveis + chips/resumo de filtros ativos; 1–2 ações inline por linha + overflow; colunas
  ocultáveis com indicação de quantas estão ocultas; virtualizar listas grandes.

## 3. Hierarquia, ritmo e espaço

- **Tese espacial antes de editar:** o que deve dominar a tela? Onde o olho começa? Quais grupos
  formam uma unidade? Sem isso, qualquer ajuste de padding é chute.
- **Squint test:** desfoque a visão (ou reduza a um thumbnail). Ainda se distinguem ação primária,
  grupos e ordem de leitura? Se tudo vira um bloco uniforme, a hierarquia falhou.
- **Proximidade antes de contorno:** agrupe com espaço; use contorno/fundo só quando necessário.
  Nunca cards dentro de cards; cada linha/cartão não precisa de caixa.
- **Escala de espaço única:** base 4 (4, 8, 12, 16, 24, 32, 48). Mais espaço acima de títulos que
  abaixo; grupos relacionados apertados; seções generosamente separadas.
- **Um foco por tela:** 1 ação primária; 1–2 secundárias visíveis; resto em menu/overflow/paleta.
  Evite dois botões coloridos competindo; destrutivo separado no fim.
- **Alinhamento óptico > centralização cega:** texto à esquerda; ícones em coluna; números
  tabulares em tabelas; padding consistente entre painéis e bordas (nada encostando na borda).
- **Largura de leitura:** conteúdo textual com medida de 50–75 caracteres; em monitores largos,
  coluna centralizada ou largura máxima; grades de painéis podem ocupar a largura toda.
- **Densidade:** linhas 28–36 px, controles 28–36 px, padding horizontal 8–12 px em listas;
  seções densas podem ter respiro entre grupos. Não misture compacto e confortável na mesma tela.

## 4. Overlays, diálogos e popovers

- **Modal/diálogo** só para: ação irreversível/alto impacto, decisão obrigatória para continuar,
  formulário curto autocontido, erro crítico. Não use para tarefa longa, consulta, marketing ou
  confirmação de rotina. **Nunca modal em cascata.**
- **Popover/menu/flyout:** conteúdo curto e transitório; um por vez; fecha com Esc/clique fora;
  ancora no gatilho com seta/posição; não excede ~1/3 da janela quando possível; não usa para
  warning/erro persistente (use banner/diálogo).
- **Camada:** scrim escuro ~40–70% atrás do modal; popover com borda + sombra leve; tudo que é
  flutuante escapa do clip do container pai (deferred/anchored/popover do toolkit).
- **Foco:** ao abrir, foco vai para o primeiro controle útil; preso dentro do modal (Tab cicla);
  Esc fecha/cancela; clique fora fecha só se não houver dados/risco; ao fechar, foco volta ao
  controle que abriu; não anuncie/abra popup roubando foco de evento assíncrono.
- **Botões:** até 3; ação afirmativa com verbo específico à direita em Windows/Linux (Cancelar
  antes) e default seguro no macOS (Cancelar à esquerda/baixo); Enter só confirma ação não
  destrutiva; destrutivo em estilo danger e nunca default.

## 5. Redimensionamento e janela

- Defina largura/altura mínima realista (conteúdo continua operável) e máximo útil; layout adapta:
  sidebar colapsa/vira overlay abaixo de certo limiar; inspetor sobrepõe ou fecha; painéis
  empilham; controles da barra passam para overflow; tabelas ganham scroll horizontal ou colunas
  menos prioritárias.
- Lembre tamanho, posição, largura de painéis, painéis abertos/visibilidade e divisões por
  contexto (por workspace/projeto se fizer sentido). Restaure com segurança se a tela mudou.
- Áreas arrastáveis: barra de título e espaços vazios do chrome; nunca arraste janela por cima de
  controle interativo.
- Teste em tamanhos: mínimo, padrão 1280×800, 1440×900, 1920×1080, maximizado, tela dividida
  (metade/terços), monitor vertical se o app for de texto, DPI 100–200%.

## 6. Anti-padrões de layout

- Chrome obeso: título + toolbar + tabs + subtoolbar + status + sidebars competindo; conteúdo com
  menos da metade da área.
- Toolbar lotada / icon soup; labels e ícones duplicando a mesma informação.
- Sidebar profunda (3+ níveis), itens só-ícone sem rótulo/tooltip, ações destrutivas no rodapé.
- Cards idênticos em grade como estrutura principal; cards dentro de cards; bordas em toda célula.
- Formulário gigante em uma tela, wizard obrigatório para tarefa repetida, modal em cascata.
- Esconder painel/status sem atalho nem menu (recall); esconder ação frequente em hover/paleta.
- Tudo com o mesmo peso (mesma cor/fundo/tamanho de fonte): ausência de hierarquia.
- Espaço em branco decorativo empurrando conteúdo útil para longe; ou densidade sem agrupamento.
- Layout que quebra/corta em janela mínima, fonte 200% ou texto longo; janela não redimensionável
  sem necessidade.
