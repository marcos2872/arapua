# Princípios universais de UI/UX para apps desktop

Síntese das convergências entre GNOME HIG, Windows Fluent, Apple macOS HIG, NN/g, WCAG, apps
profissionais (editores, terminais, launchers, ferramentas de dados) e literatura de calm
technology, minimalismo e densidade. Aplique com julgamento ao contexto do projeto-alvo.

## 1. O trabalho em primeiro lugar

- **A interface não compete com o conteúdo.** Navegação, metadados e chrome recuam em peso,
  contraste e cor; o conteúdo/tarefa ocupa a maior área e o maior contraste.
- **Calmo por padrão, denso sob demanda.** O estado de repouso não tem banner, pulso, badge
  decorativo ou aviso promocional. Informação e ações raras aparecem quando a tarefa pede.
- **Remover antes de adicionar.** Cada elemento extra compete com os relevantes. Prefira remover
  ruído a enfatizar o essencial. Menos bordas, menos caixas, menos ícones decorativos.
- **Hierarquia em ~3 níveis visuais** (primário, conteúdo, apoio). Uma ação primária dominante por
  contexto (1–2 no máximo); o resto é secundário/ghost.
- **Espaço é hierarquia.** Agrupe por proximidade antes de contorno; mais espaço acima de um título
  que abaixo; grupos apertados, separação generosa; um só ritmo de espaçamento.
- **O default é a interface.** A maioria nunca abre Ajustes. Defaults fortes e seguros; cada opção
  exigida transfere decisão ao usuário. Ofereça "restaurar padrão".
- **Foco visual em vez de esconder tudo.** Desvanecer o que não é foco preserva contexto (painel
  inativo, parágrafo atual) sem esconder estrutura e status.

## 2. Descoberta, memória e previsibilidade

- **Reconhecer em vez de memorizar.** Comandos, atalhos, histórico, recentes, sugestões e ajuda
  contextual ficam visíveis ou a um passo previsível (menu, paleta, busca, tooltip).
- **Divulgação progressiva em até 2 níveis.** Essencial primeiro; avançado atrás de gatilho
  visível com rótulo que diga o que há ali ("Opções avançadas", "Datas e tags"). Três ou mais
  níveis de profundidade escondem e confundem: simplifique ou agrupe.
- **Memória de trabalho ≤4 itens.** Em qualquer ponto de decisão, agrupe em blocos de até 4 itens/
  opções; 5–7 empurra o limite; 8+ sobrecarga. Um menu de navegação com ≤5 destinos de topo; no
  máximo 4 irmãos visíveis por nível de sidebar; ações: 1 primária + 1–2 secundárias visíveis.
- **Toda ação escondida tem porta de entrada clara:** menu, paleta, atalho, botão "…", contexto ou
  rótulo. Nunca dependa só de hover, duplo clique, botão direito ou gesto.
- **Locais estáveis.** Mesmas ações nas mesmas posições, mesmos rótulos, mesmos ícones, mesma
  ordem de navegação. Consistência interna > criatividade local.
- **Convenções do sistema onde o usuário aprendeu:** modificadores (Ctrl/Cmd), controles de janela,
  menu bar no macOS, tema/alto contraste do SO, atalhos padrão de edição/navegação. Em dúvida,
  familiaridade do sistema > estética do app.

## 3. Controle e recuperação

- **Desfazer > confirmar.** Ação reversível pede undo discreto (toast/banner com "Desfazer" por
  4–8 s, pausando no hover/foco), não diálogo. Confirmação só para ação irreversível ou de alto
  impacto: título descrevendo o fato, corpo com a consequência, botão com verbo específico
  ("Apagar worktree", não "OK"), **default seguro (Cancelar)**, Esc cancela.
- **Confirmação repetida treina a clicar sem ler.** Não use "tem certeza?" para rotina; se o dano
  é grande, peça confirmação proporcional (ex.: re-digitar o nome do recurso).
- **Prevenir o erro antes de reportá-lo.** Desabilite com motivo; valide inline; use controles
  restritivos (seletores, limites); diferencie "desabilitado porque falta seleção" de "escondido
  porque falta permissão".
- **Saídas de emergência em todo fluxo:** Cancelar, Esc, voltar, fechar, desfazer, parar. Nenhum
  modal ou processo longo sem saída previsível.
- **Não perder trabalho:** preservar entrada em erro, pedir confirmação antes de descartar
  alterações, lembrar estado por contexto, persistir layout e preferências.
- **Não bloquear a UI em I/O.** Operação lenta roda fora da thread de UI, mostra progresso
  proporcional e não impede o resto do app; o resultado volta quando pronto.

## 4. Atenção, notificações e feedback

- **Escolha o canal certo antes de "notificar":**
  - **indicador** — pista passiva ligada a um elemento (ponto, badge de não lido, progresso);
  - **validação** — erro ligado à entrada do usuário, dizendo como corrigir;
  - **notificação** — evento de sistema, não ligado à ação imediata. Use raramente e em histórico.
- **Periferia em vez de centro.** Estado normal é silencioso; só exceção (erro, conclusão, ação
  requerida) ganha destaque. Eventos de fundo vão para histórico/indicador, agrupados por objeto,
  sem realertar o mesmo item.
- **Urgência honesta.** Não use interrupção alta para coisa banal nem marketing como notificação.
  Respeite "não perturbar"; deixe silenciar/adiar por categoria. Erro crítico não é toast de 5 s:
  é persistente e acionável.
- **Feedback proporcional ao tempo:** <100 ms nada; até ~1 s feedback discreto/geral no botão;
  ~1–10 s indicador em movimento + gerúndio ("Criando…") e bloquear clique repetido; >10 s
  progresso determinado + cancelar quando possível. Spinner em botão só para I/O real.
- **Sem nags.** Não repita pedido ignorado, não mostre o mesmo aviso de novo, não use tempo curto
  em toast com ação. Dicas contextuais sob demanda valem mais que tutorial obrigatório.

## 5. Estado, densidade e conteúdo

- **Visibilidade do estado do sistema:** item selecionado, aba ativa, alteração não salva,
  progresso, conexão, erro, modo atual. O usuário nunca deve adivinhar o que aconteceu.
- **Estados completos:** vazio de verdade, vazio por filtro, carregando, com dados, erro, sucesso,
  selecionado, foco, disabled, hover, pressed. Cada estado é visualmente distinto — nada de mesmo
  cinza para "vazio" e "carregando".
- **Vazio distingue de erro.** Vazio explica por que está vazio e oferece uma ação primária;
  erro diz o que houve e como corrigir, e permite tentar de novo. Nunca mostre empty state falso
  quando a carga falhou.
- **Densidade é escolha de sistema.** Compacto para listas/tabelas/logs/árvores; confortável para
  formulários de foco, alertas e leitura. Não misture modos na mesma hierarquia. Mais denso pede
  mais separação entre grupos, não menos.
- **Conteúdo real e hostil:** teste 0, 1, 1000 itens; nomes longos (arquivo, branch, usuário),
  texto em outro idioma, entrada inesperada (emoji, RTL, colar com quebras), operação que falha.

## 6. Plataforma e acessibilidade (resumo)

- **Segue o SO:** modificadores, posição/ordem dos controles de janela, menu bar no macOS,
  ordem de botões em diálogos, tema/accent/alto contraste, foco e atalhos de sistema.
- **Padroniza no app:** paleta, tipografia, estrutura de painéis, componentes, ícones próprios,
  atalhos específicos, voz. Nunca imite o chrome nativo de outra plataforma "quase igual".
- **Contraste:** texto ≥4,5:1; texto grande ≥3:1; ícones/controles/foco ≥3:1; em claro e escuro.
- **Foco:** anel visível ≥2 px, contraste ≥3:1, distinto de hover/seleção, não obscurecido por
  overlays/sticky; foco preso em modal; retorna ao gatilho ao fechar.
- **Teclado:** tudo operável, ordem lógica, Esc fecha, Enter/Space ativa, setas navegam listas,
  atalhos documentados e sem conflito; nunca roube atalhos de edição/texto do conteúdo focado.
- **Alvos:** piso WCAG 24×24 px (ou espaçamento equivalente); 28–32 px confortável no desktop;
  ≥40–44 px se houver toque. Área de hit pode ser maior que o ícone.
- **Sem cor como único canal:** estado/erro/seleção têm ícone, texto, forma, posição ou espessura.
- **Escala e movimento:** suportar texto ≥200% sem cortar, reflow em janela estreita, DPI 125–200%
  e monitores mistos; reduzir movimento substitui slide/scale/spring por fade curto.

## 7. Tom, copy e confiança

- Linguagem do usuário, curta e direta; nomeie ações pelo resultado; erro = o que houve + o que
  fazer; sucesso rotineiro é breve; loading honesto sem progresso inventado.
- Mesma palavra do botão até o resultado/toast. Sem jargão interno; termos do domínio inevitáveis
  ganham ajuda inline. Evite culpar o usuário; sem "Ops!" ornamental.
- Sem dark patterns: sem urgência falsa, contagem regressiva artificial, opt-in pré-marcado,
  confirmação enganosa, anúncio disfarçado de notificação, ação destrutiva com mesma cara da
  primária. Nada de anúncio/marketing dentro do fluxo de trabalho.

## 8. Minimalismo × densidade — como decidir

Minimalismo útil é **remover ruído perceptual e decisões**, não capacidade. Densidade útil é
**mostrar mais informação com hierarquia e calma**, não apertar tudo.

| Sinal | Resposta |
|---|---|
| Tela de trabalho diário, foco em conteúdo | Menos chrome; foco visual; modo foco opcional; ações secundárias sob demanda |
| Ferramenta profissional/dados, uso repetido | Densidade compacta; agrupamento forte; atalhos/paleta; progressive disclosure ≤2 níveis |
| Ação frequente na tarefa primária | Visível na primeira camada — nunca só em menu/paleta/hover |
| Ação rara, opcional ou avançada | Menu, "avançado", JSON/CLI, palette — com rótulo previsível |
| Ação destrutiva/irreversível | Visível ou nomeada claramente + proteção (undo ou confirmação específica) |
| Informação condicional a outra escolha | Disclosure condicional (aparece quando faz sentido) |
| Evento de fundo não urgente | Indicador/centro de notificações; sem popup |
| Estado essencial (erro, progresso, não salvo) | Sempre visível, mesmo em modo foco |

**Teste da calma densa:** em 3 segundos dá para dizer qual é a tarefa primária e a ação
principal? O conteúdo domina a área/contraste? Cada elemento visível ganhou o direito de estar
ali? Se sim, a densidade é calma. Se tudo compete com o mesmo peso, é ruído.

## 9. Especificidade e anti-template

UI boa parece **autorada para este produto**: vocabulário, estrutura, densidade, tipografia e
detalhes pertencem ao domínio e ao uso. Sinais de template/slop: hero-metric (número grande +
rótulo pequeno + stats), kicker/eyebrow ALL-CAPS acima de título, gradient text, glass/blur
decorativo, cards idênticos em grade como estrutura de página, sparkline/progress ring decorativo,
mono como fantasia técnica, emoji/glyph como ícone, ícones coloridos decorativos em todas as
linhas, bordas em cada célula, sombras duras deslocadas, seções numeradas 01/02/03 sem sequência
real, dark/light escolhido por categoria em vez de cena de uso, claim inventado.
A lista completa está em `reference/anti-patterns.md`.

## 10. Quando o projeto não tem sistema de design

1. Extraia os valores já usados (cores, fontes, espaçamentos, raios, durações) e agrupe em tokens
   semânticos em `DESIGN.md`/arquivo de tokens do projeto.
2. Normalize para escalas pequenas: 1–2 famílias, ≤6 tamanhos, grade de 4/8, raios limitados,
   1 acento + semânticas.
3. Corrija primeiro o que quebra uso/acessibilidade (contraste, foco, estados, alvos, teclado);
   depois hierarquia/espaço; por último personalidade.
4. Não crie um "design system paralelo" só para a skill: o código existente manda; a skill apenas
   propõe o alvo e documenta.
