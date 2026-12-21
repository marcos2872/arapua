# Plataformas desktop — Windows, macOS, Linux

Um app cross-platform deve ser **nativo em comportamento** e **coerente em identidade**: seguir o
que o usuário aprendeu fora do app; padronizar o que é do produto.

## 1. O que seguir do SO vs o que padronizar no app

| Segue o SO | Padroniza no app |
|---|---|
| Modificador primário (`Ctrl` em Linux/Windows, `Command` em macOS) e ordem de escrita | Paleta, tipografia base, ícones próprios, estrutura interna dos painéis |
| Posição/ordem/comportamento dos controles de janela; menu bar no macOS | Sidebar/abas/conserto de divisores, componentes e densidade do kit |
| Ordem e default dos botões em diálogos; Esc/Enter | Atalhos específicos do domínio (documentados em menu/tooltip/paleta) |
| Tema claro/escuro do sistema, accent do usuário quando houver, alto contraste | Tom de voz, vocabulário do domínio, copy em pt-BR (ou idioma do produto) |
| Atalhos padrão de edição/arquivo/abas/navegação | Marca, personalidade visual e microinterações assinatura |
| Foco, navegação por teclado e APIs de acessibilidade | Layout de dados/telas e fluxos próprios |

Na dúvida: **familiaridade do sistema > estética do app**. Não imite o chrome de outro SO "quase
igual" — parece quebrado. Se um app desenha a própria barra de título, deve reproduzir os
comportamentos esperados (arrastar, duplo clique maximizar/restaurar, clique direito na área
vazia → menu de janela, controles com hit area ≥32 px e tooltip).

## 2. Janela, barra de título e controles

| Aspecto | Windows | macOS | Linux (GNOME/GTK e afins) |
|---|---|---|---|
| Controles | min/max/close à direita; caption buttons ~46×32; barra 32 px (48 com busca/perfil) | traffic lights à esquerda (~28 pt); toolbar integrada; estados key/inactive visíveis | header bar desenhada pelo toolkit; controles à direita por padrão; menu primário/☰ no fim ou início conforme DE |
| Título | título curto, sentence case; ícone 16 px à esquerda | título curto (<15 chars); toolbar em 3 zonas com ≤3 grupos; não repetir nome do app | título/contexto na header bar; menu primário; ações contextuais |
| Menu principal | menu bar/CommandBar com overflow; atalhos em tooltips e menus | **menu bar obrigatória** (App, File, Edit, Format, View, … Window, Help) com **todos** os comandos; indisponíveis ficam visíveis e desabilitados | ☰/menu primário + menu secundário de contexto; atalhos de teclado e diálogo de atalhos |
| Botões de diálogo | primário à direita; Cancelar à esquerda | default à direita/topo; Cancelar à esquerda/baixo; até 3 botões; nunca default destrutivo | Cancelar antes do afirmativo; Enter nunca dispara destrutivo; Esc cancela |
| Tema/materiais | Mica (base), Acrylic (flyout), Smoke (modal); accent do usuário | materiais/vibrancy; accent do app; Increase Contrast/Reduce Transparency; Liquid Glass só em controles flutuantes | superfícies opacas Adwaita; accent do sistema; alto contraste |
| Alvos | ~32 px padrão; toque 40×40 | 28×28 padrão; hit 44×44 pt em muitos controles; mínimo de tabela 20×20 | ~34–40 px em listas/controles; linhas 32–36 px é um bom meio-termo |
| Tema do sistema | claro/escuro/alto contraste | claro/escuro, Increase Contrast, Reduce Motion/Transparency | claro/escuro/alto contraste via portal/GTK |

Regras cross-platform para app com chrome própria:
- Barra de título **32–36 px** (não passar de 40 px sem motivo); área vazia arrastável; controles
  nativos ou desenhados fiéis à convenção do SO alvo; duplo clique maximiza/restaura; clique
  direito na área vazia abre menu do sistema (minimizar, maximizar, mover, fechar).
- **Nada crítico no rodapé** de janela/sidebar (usuários movem a janela para baixo da tela).
- Evite mais de ~3 grupos de controles em toolbar; ações sem rótulo têm tooltip com nome + atalho.
- Janela principal redimensionável; mínimo razoável; lembrar tamanho/posição; não abrir janela
  fora da área útil ao reconectar monitor; diálogos abrem no monitor da janela pai.
- Janela auxiliar modal só quando a tarefa exige; prefira views dentro da janela (Ajustes,
  Sobre, documentos). Preferências em `Ctrl/Cmd+,`.

## 3. Atalhos e teclado

- **Mac:** `Command` é o modificador principal (`Cmd+C/V/X/Z/A/S/W/N/Q/F/P`, `Cmd+,` Ajustes,
  `Cmd+?` ajuda, `Cmd+W` fechar aba/janela, `Cmd+Q` sair, `Cmd+H` ocultar, `Cmd+M` minimizar,
  `Cmd+Tab` apps, `Ctrl+Tab` próxima aba/grupo, `Shift+Cmd+Z` refazer, `Cmd+.` cancelar).
  Ordem de escrita dos modificadores: Control, Option, Shift, Command. Use `Option` para comandos
  menos comuns; não adicione Shift a tecla de dois caracteres (use o caractere superior).
- **Windows/Linux:** `Ctrl+C/V/X/Z/Y` (Windows) ou `Ctrl+Shift+Z` (Linux/macOS), `Ctrl+A/S/W/N/Q/F`,
  `Ctrl+,` Ajustes, `Ctrl+Tab`/`Ctrl+PageUp/Down` abas, `F1`/`?` ajuda, `F6`/Ctrl+Tab ciclar
  painéis, `Esc` cancelar, `Enter` confirmar só se seguro, `Alt+F4` fechar janela (não capture no
  Linux), `F2` renomear, `Delete` excluir com undo, `Shift+Delete` definitivo.
- **Apps que consomem teclado no conteúdo** (terminal, editor, canvas, jogo): não roube teclas de
  edição/controle do conteúdo (`Ctrl+C/V/W/T/D/Z/R/L/F`). Prefira chords de app com modificadores
  adicionais (`Ctrl+Alt+…` ou `Ctrl+Shift+…`), documente todos na paleta/tooltip/cheatsheet e
  deixe o conteúdo receber a tecla quando a ação do app não se aplica.
- **Nunca** use `Alt+letra`/`Super` como atalho global no Linux (colide com menus do DE e
  compositor); não redefina atalhos padrão; não crie atalho global de caractere único.
- Todo comando tem um caminho por teclado e aparece em menu/paleta/tooltip com o mesmo rótulo.
  Atalho não pode disparar com ação indisponível (ou é desabilitado com motivo).
- No macOS, menu bar e context menus devem existir; no Linux/Windows, menu principal e menu de
  contexto. Se a plataforma exige menu nativo, use a API nativa em vez de desenhar.

## 4. Tipografia e números de referência (desktop)

Não são lei fixa — negociáveis com o brief/design system do projeto — mas fogem do padrão quando
muito longe:

| Item | Referência |
|---|---|
| Fonte de UI | system UI ou sans única; 12–14 px típico (macOS 13 pt, Windows Body 14/Caption 12) |
| Mono | 12–14 px para código, dados, atalhos, caminhos |
| Mínimo | nunca informação essencial < 11 px (10 pt mínimo absoluto em macOS) |
| Pesos | 2–3 (400/500/600); evitar itálico em UI; sem ALL CAPS em textos |
| Linha | 1,3–1,5 em corpo; UI densa ~1,25–1,35 |
| Linha de texto | 50–75 caracteres; conteúdo de leitura limitado |
| Espaço | grade 4 px; passos 4/8/12/16/24/32/48; 8 entre controles, 12 entre áreas |
| Raio | 4–8 controles, 8–12 cartões/popovers, 12–16 modais; pill para chips/controles pequenos |
| Borda | 1 px; foco 2 px; alto contraste 2 px |
| Altura de linha/controle | 28–36 px em app de dev; 24 px é o piso de alvo WCAG (com espaçamento) |
| Ícones | 16/20/24; traço consistente 1,5–2 px; alinhamento óptico; ícone-botão com hit ≥28–32 |
| Motion | 70–150 ms feedback; 150–250 ms painel; 200–300 ms overlay; >400 ms raro |
| Tipografia de leitura | display máx ~6 rem; tracking ≥ −0,04em; escala ~1.125–1.2 |

## 5. DPI, escala e multi-monitor

- Layout em px lógicos; render nítido em 100% / 125% / 150% / 175% / 200% (Windows), 1×/2× e
  "More Space" (macOS), 1×/2× e fractional scaling Wayland (Linux).
- Fontes/SVG nítidos em qualquer escala; imagens bitmap em @2x/≥2×; nada de 1 px físico virando
  blur; testar capturas em 100/125/150/200%.
- Janela arrastada entre monitores com escalas diferentes re-renderiza na escala do destino;
  diálogos abrem no monitor da janela pai; lembrar posição relativa e restaurar em área visível.

## 6. Acessibilidade por plataforma

| Plataforma | API / ferramenta | Obrigações práticas |
|---|---|---|
| Linux | AT-SPI2 (D-Bus), Accerciser, Orca | Expor Accessible/Action/Component/Text/Value/Selection; árvore responde rápido (~800 ms); nomes/roles/estados; foco e anúncios |
| Windows | UI Automation (UIA), Accessibility Insights, Narrator/NVDA | Invoke/Value/Toggle/ExpandCollapse/Selection; conteúdo desenhado à mão precisa de elementos acessíveis equivalentes; suportar Narrator, escala de texto, high contrast |
| macOS | NSAccessibility, Accessibility Inspector, VoiceOver | role/label/value/enabled/focused/children, ações AXPress; views customizadas expõem elementos; suportar Increase Contrast, Reduce Motion/Transparency, Full Keyboard Access |

Se o toolkit não expõe árvore de acessibilidade (ex.: alguns toolkits imediatos), isso é uma
lacuna conhecida, não uma desculpa: documente, aproxime por camada de acessibilidade nativa quando
possível e mantenha nome/role/estado no modelo de cada componente desde já.

## 7. Bandeja, menus de contexto e drag & drop

- **Tray/bandeja:** opcional (Linux nem sempre suporta; macOS menu bar extra; Windows notification
  area). O app precisa funcionar sem ela; fechar a janela ≠ encerrar se houver bandeja — deixe
  isso explícito em Ajustes e ofereça "Sair".
- **Context menu:** curto, só o relevante; itens destrutivos no fim, separados; submenu ≤1 nível;
  no macOS, esconder itens indisponíveis e **não** mostrar atalhos (ficam no menu bar); em
  Windows/Linux, desabilitar com motivo ou mostrar atalho conforme convenção; sempre acessível
  por teclado (`Shift+F10`/tecla Menu) e nunca a única via para ação essencial.
- **Drag & drop:** sempre ofereça alternativa por teclado/menu para reordenar, mover entre painéis
  ou redimensionar; feedback visual de alvo válido; cancelar com Esc; não perder dados em drop
  inválido; área de arrasto de janela distinta de área de arraste de conteúdo.

## 8. Materiais e transparência

- Prefira superfícies opacas com hierarquia (fundo → superfície → overlay → modal). No máximo um
  blur/véu sutil em overlays/popovers, e só se o toolkit renderiza barato (60 fps) e se houver
  fallback opaco para Reduce Transparency/Alto Contraste.
- Scrim de modal ~40–70% de preto; sem glass decorativo em conteúdo; nunca texto sobre fundo
  translúcido sem contraste garantido.
