# 02 — Interface e aparência

> Convenções: `⌘` Command, `⌥` Option/Alt, `⌃` Control, `⇧` Shift.
> No porte para Linux, o mapeamento natural é `⌘` → `Ctrl`, `⌥` → `Alt`,
> mantendo `⌃` como `Ctrl` só onde não colidir (ver `06`).

## 1. Janela principal

Estrutura: **divisão em três colunas**, com a coluna do meio sempre visível.

```
┌───────────────────────────┬──────────────────────────────────────────────────────┬─────────────────┐
│ SIDEBAR                   │ DETALHE                                              │ INSPETOR        │
│ 220 … 260 … 320 px        │ toolbar (unificada, fundo oculto, sem título)        │ 280…320…480 px  │
│                           │ ┌──────────────────────────────────────────────────┐ │ (opcional)      │
│  [Pinned]                 │ │ tab strip do painel                              │ │                 │
│  [Active]                 │ ├──────────────────────────────────────────────────┤ │  git | files |  │
│  ▸ repo A                 │ │                                                  │ │  notifications  │
│  ▸ repo B                 │ │            superfície de terminal                │ │                 │
│  ▸ pasta C                │ │      (splits: cada painel com seu strip)          │ │                 │
│  ▸ repo com erro          │ │                                                  │ │                 │
│  [card inferior]          │ └──────────────────────────────────────────────────┘ │                 │
└───────────────────────────┴──────────────────────────────────────────────────────┴─────────────────┘
```

- A sidebar pode ser colapsada (`⌘[` ou botão da toolbar), levando a janela a
  "somente detalhe". O estado não é persistido entre execuções.
- A largura da sidebar é arrastável no divisor (180–520 px) e **persiste** em
  `config.json` (`sidebar_width`): o arrasto para, 5 s depois a largura é gravada, e o
  próximo boot abre com ela. Fechar o app antes disso também grava (flush na saída).
- O inspetor é uma coluna à direita, alternável por três botões e por atalhos. Um único
  inspetor é exibido por vez: abrir `files` fecha `git`.
- A janela **não** tem barra de título textual: o título fica no eixo da toolbar.
- Tabbing automático de janelas está desligado; cada worktree não é uma janela do sistema.
- Estado: enquanto o carregamento inicial de repositórios não termina, a UI fica
  desabilitada (evita cliques em estado vazio).

### 1.1 Toolbar

| Posição | Conteúdo | Comportamento |
|---|---|---|
| esquerda (menu) | **Menu** (☰): Sobre, Configurações (`Ctrl+,`) e mostrar/ocultar sidebar | popover ancorado no botão; `Esc` e clique fora fecham |
| esquerda (navegação) | **Voltar / Avançar** no histórico de worktrees | sempre visível, inclusive durante carregamento |
| esquerda (navegação) | **Título**: nome da branch + subtítulo (repo · host) | colorido; título/subtítulo customizáveis; rendering sem fundo compartilhado |
| meio | espaçador flexível | — |
| direita | **Menu Abrir** (ícone do editor padrão + chevron) | clique = abre no editor padrão; menu = escolher entre editores instalados + "Revelar no gerenciador de arquivos" |
| direita | espaçador fixo | — |
| direita | **Menu Scripts** (ícone de play) | rodar/parar scripts (repo + globais), gerenciar scripts |
| direita | **arquivos** | alterna inspetor de arquivos |
| direita | **git** | alterna inspetor de git/PR; mostra contagem de checks/estado do PR |
| direita | **sino** | alterna inspetor de notificações; indica não lidas |

Detalhes visuais:

- O fundo da toolbar é oculto: o conteúdo do terminal "passa por trás" do vidro.
- Os três botões da direita usam um **pill translúcido** derivado da cor de fundo do
  terminal (não da cor de destaque do sistema), para não virar um bloco sólido.
- A toolbar entra em **modo esqueleto** (placeholders cinzas) quando não há worktree
  selecionado e ainda está carregando.
- Tooltips em todos os botões, sempre com o atalho: `"Abrir no Zed (⌘O)"`.

### 1.2 Estados do detalhe

| Situação | O que aparece |
|---|---|
| Sem seleção | placeholder central com dica: adicionar repositório / criar worktree |
| Repositório com falha de carregamento | linha de erro + botão "Tentar de novo" (e remover) |
| Worktree carregando | esqueleto de toolbar + texto de progresso |
| Placeholder em espera | mensagem central girando a cada ~1,8 s (26 textos curtos, começa num índice aleatório) com shimmer: é o que o usuário vê enquanto o primeiro layout hidrata. O tom bem-humorado é parte do produto — no clone, troque os textos, mantenha o mecanismo |
| Worktree válido | terminal + toolbar real |
| Worktree com diretório sumido | banner de aviso (caminho em mono, selecionável) + “Delete Worktree…”; abas abertas continuam rodando, **criar** terminal fica desabilitado até o diretório voltar |
| Tela de arquivadas | lista agrupada por repositório (com collapse), seleção múltipla e “Delete Selected”; desarquivar/deletar por linha; vazio: “Archive worktrees to keep them out of the main list.” |
| Seleção múltipla | resumo agregado (quantos worktrees, branches, PRs, status) |
| Toast de status | faixa flutuante no rodapé do detalhe: em andamento (spinner), sucesso (✓), info (i) |

### 1.3 Título da janela

A barra de título não aparece (a toolbar é unificada), mas o **título da janela existe** e
é o que o gerenciador de janelas, o seletor de janelas e a acessibilidade leem:

| Seleção | Título |
|---|---|
| worktree | `<repositório> · <título da aba focada>`; sem aba, só `<repositório>` |
| tela de arquivadas | `Archive` |
| repositório com falha | `<repositório> · Unavailable` |
| nada selecionado | nome do app |

Regras para o porte:

- o título é **derivado**, nunca editado pelo usuário: sai do mesmo `TabTitle` da aba
  focada (ver `04` § 2.3), então acompanha o título reportado pelo programa;
- o segmento da aba usa o título **ao vivo** da aba focada, não o persistido;
- um clone no Linux deve publicar esse mesmo texto no título da janela GPUI (via
  `set_window_title`/equivalente da plataforma), senão listas de janelas mostram “sem título”.

## 2. Sidebar

### 2.1 Estrutura de seções (ordem de renderização)

1. **Pinned** (global, "hoist"): todas as linhas fixadas de todos os repositórios.
2. **Seções de repositório** — uma por repositório git, na ordem manual (drag) ou
   alfabética (View → Sort).
3. **Seções de pasta** — uma por repositório-pasta (linha única).
4. **Repositórios com falha** — com cor de erro e ações (tentar de novo / remover).
5. **Repositórios bloqueados pelo ambiente** — git quebrado (ex.: licença não aceita):
   linha de aviso, não removível; o card inferior carrega o remédio.
6. **Placeholder** (lista vazia).

Quando não há repositórios, o placeholder oferece **Adicionar repositório** como ação principal e
ocupa o lugar do `+` do cabeçalho; com projetos na lista, o `+` volta ao cabeçalho e tem tooltip.

A seção 1 pode ser desligada (`Group Pinned Rows` no menu View); desligada, as linhas
fixadas permanecem na seção do seu repositório. **Não existe seção "ativas"**: a linha
nunca é duplicada, e o que precisa de você aparece na própria linha (marca do agente,
badge de script).

### 2.2 Header de repositório

```
[chevron] Nome do repositório  [contagem]                  [⋯ menu] [+]
 ┆  linha
 ┆  linha
```

- Chevron expande/colapsa a seção; o cabeçalho inteiro é o alvo do clique. **O padrão é
  colapsado** e o app lembra só o que ficou aberto: na próxima abertura os projetos que estavam
  descolapsados voltam abertos e o resto recolhe. O conjunto gravado é o dos abertos, por caminho,
  em `routes.json` (`expanded`, `04` §1.1); a gravação espera 5 s parada (mesmo timer da largura da
  sidebar) e fechar o app antes disso grava também — um clique por engano no chevron não vira o
  estado da próxima abertura. Repositório aberto pelo `+` (ou por `ARAPUA_REPO`) entra
  descolapsado, e vários podem ficar abertos ao mesmo tempo (não é acordeão).
- O nome usa a cor de texto cheia e as linhas ficam indentadas sob uma guia vertical: é o
  que separa dois projetos vizinhos na lista (sem isso, com muitos repositórios, tudo vira
  a mesma lista cinza). Um divisor fino fecha o grupo.
- A contagem é o total de worktrees do projeto (todos os buckets).
- Cor = tint customizado do repositório (usado também na linha e na aba).
- `· host` + glifo de Wi-Fi quando o repositório é remoto.
- Menu `⋯`: no 0.1.0, `nova worktree` e `remover repositório` (destrutivo em vermelho);
  abrir repositório, settings do repo, aparência e arquivadas entram depois.
- `+`: novo worktree naquele repositório.
- Quando a seção está colapsada, o header mostra um resumo dos sinais agregados
  (`+3 pinned, +2 active`).

### 2.3 Linha (worktree ou pasta)

```
Título (branch ou título custom)                        [badges]  [⋯]  [⌃1]
Subtítulo (nome da pasta, só quando difere do título)
```

- **Título** é a branch: o cabeçalho do grupo já diz o repositório, então a worktree
  principal fica numa linha só (`main`), sem repetir `repo / main`.
- **Subtítulo** só existe quando a pasta difere do título (`fix/pty` com pasta `wt-fix-pty`)
  e ganha `· arquivada` quando for o caso.
- **Ações da linha vão para o `⋯`**: fixar/desafixar, arquivar/desarquivar, copiar caminho e
  apagar (vermelho). O card abre ancorado na altura do clique, com o mesmo desenho do menu
  principal (`ui/menu.rs`); `Esc` e clique fora fecham. Três ícones por linha faziam a lista
  de projetos virar uma grade de botões.

- **Ícone**: pasta; para git, o glifo do PR quando existe (aberto / rascunho / merge /
  fila de merge / fechado), senão um glifo de branch; triângulo de aviso quando o
  diretório sumiu.
- **Título customizado** vence a branch; em modo "nested by branch", mostra só o sufixo
  depois do header do grupo (ex.: `a` em vez de `feature/tools/a`).
- **Badges (direita)**: marcas dos agentes (até 3, uma por agente, com sobreposição),
  pontos coloridos de scripts rodando, contagem/hint de atalho `⌃n` para os 9 primeiros.
  **Não há ponto de não lida no badge**: a cor é só o estado; a não lida aparece na dica e
  no popover.
- **Cor da marca é só a presença**: trabalhando/compactando (azul), aguardando você
  (amarelo), terminou o turno (verde), erro (vermelho), ocioso (cinza). O verde/amarelo/
  vermelho duram até você olhar a superfície (o registro guarda o estado de origem e volta a
  cinza). O `OSC 7501` chega sem id de agente e não tem marca para colorir: só nesse caso a
  linha mostra o ponto de não lida.
- A marca é também o **alvo do popover**: o clique alterna o popover com as notificações
  daquela worktree. Cada item tem os mesmos comandos do inspetor.
- Entrar na superfície (trocar de aba, focar o painel) marca as notificações dela como lidas e
  reconhece o estado: o verde/amarelo/vermelho voltam à cor de presença sem precisar clicar
  na linha da sidebar.
- Pontos de script com **mais de uma cor** ciclam entre as cores dos scripts rodando (com
  “reduzir movimento” ligado, viram um ponto estático).
- **Indentação**: 14 px por nível de aninhamento de branch.
- **Insets**: vertical 6, trailing 4; o slot do ícone é sempre 16 px de largura para
  alinhar títulos de linhas e de headers de grupo.

### 2.4 Aninhamento por branch

Opcional (`Nest Worktrees by Branch`). Regras:

- a branch é dividida em `/`; componentes vazios consecutivos são descartados;
- um prefixo só vira header de grupo quando cobre **2 ou mais** folhas (prefixo com
  filho único não gera header inútil);
- cadeias de um único filho são **colapsadas** num header só (`feature/tools`);
- dentro do grupo, a ordem é alfabética (o drag-and-drop manual fica suspenso);
- ao desligar, a ordem manual anterior volta intacta;
- o header de grupo colapsado agrega indicadores (notificação, cores de scripts,
  até 3 agentes).

### 2.5 Card inferior (um por vez, por prioridade)

1. **Erro de ambiente do git** (bloqueante — vence tudo).
2. **Prompt de instalação/atualização de integrações de agente**.
3. **Novidades**: anúncio de "layout modes".
4. **Novidades**: anúncio do File Explorer (beta).
5. Nada.

Cada card é dispensável e o "dispensado em" é persistido.

### 2.6 Interações da sidebar

- Clique seleciona (e foca o terminal); `⌘`/`⇧`-clique seleciona múltiplos.
- Setas navegam; `⌃⌘↑/↓` selecionam anterior/próximo.
- `⌃1`…`⌃9`, `⌃0` = 10ª linha: seletores rápidos, atribuídos na ordem renderizada.
- Drag-and-drop: reordena repositórios, reordena linhas dentro do bucket (pinned /
  unpinned), move linha entre buckets (pin/unpin pelo drag).
- Menu de contexto da linha (`⋯`): pin/unpin, copiar caminho, arquivar, deletar. Selecionar,
  abrir no editor, revelar, scripts, renomear branch e abrir PR entram depois.
- Linha em criação (worktree pendente) tem menu próprio: pin/unpin, copiar caminho e
  **Cancelar criação** (remove os arquivos e a branch que ela criou).
- Repositório remoto tem **Editar conexão…** (servidor, porta, usuário, caminho) alí onde
  a linha não tem header de seção (pasta remota) ou no menu `⋯` da seção.

## 3. Painel de terminal

### 3.1 Tab strip (por painel)

- Altura fixa (`TerminalTabBarMetrics.barHeight`), sem fundo próprio (o tint da janela
  aparece).
- Abas de **largura fixa**, separadas por divisores finos, em um scroller horizontal com
  **fade nas bordas** quando transborda.
- A aba ativa recebe o realce; abas de painéis não focados ficam desaturadas.
- Acessórios no final do strip: botão **sair do zoom** (só quando o painel está
  ampliado) e o menu **"+"**, que carrega: nova aba, split em 4 direções, equalizar,
  zoom e window mode. Tudo desabilitado quando o painel não tem aba viva.
- **Drop target**: arrastar uma aba sobre o corpo do strip a acrescenta ao final; sobre
  as bordas cria um split (inclusive split de largura total quando a borda é do split
  pai).
- Renomear aba: campo inline no próprio strip (o estado "editando" é do layout, para
  sobreviver a reconstruções).

### 3.2 Aba

```
[ícone] Título · [badge de agente] [dot de tint] [×]
```

- O título anima ("shimmer") quando o conteúdo está ocupado e o agente trabalhando.
- Progresso reportado pelo programa (`OSC 9;4`) pinta o indicador da aba: azul (indeterminado
  ou determinado), vermelho em erro, laranja em pausa; sem progresso, usa o tint ou
  `secondary`.
- O badge do agente é o mesmo glifo da sidebar (marca do agente + estado).
- O `×` só aparece no hover/selecionada.
- Cor de tint opcional (scripts, lifecycles).

### 3.3 Splits

- Divisores finos, com cor de destaque sutil derivada do tema do terminal.
- Foco no painel: clique; ou hover (se "focus panes on hover" = Terminals); ou atalhos.
- Painel focado tem o strip e o divisor destacados.
- Zoom: um painel ocupa tudo, os outros ficam "por baixo" (a árvore não muda).
- Window mode: o painel sai para uma janela própria; na árvore aparece um placeholder
  com botão de "trazer de volta". Não persiste entre execuções.

### 3.4 Mouse

- Arrastar sobre a grade seleciona; `Ctrl+Shift+C` / `Ctrl+Shift+V` copiam e colam (o `Ctrl+C`
  também copia quando há seleção; sem seleção continua sendo `SIGINT`). A seleção está presa ao
  texto: rolar (roda ou histórico) leva o destaque com o conteúdo, e o que sai da tela continua
  sendo o que se copia; a parte visível do destaque é cortada na borda.
- Com TUI pedindo mouse (`?1000h`…, como `lazygit` e `htop`), o clique e a roda vão para o app da
  aba e o ponteiro sobre a grade é a seta; **Shift fura** — shift+arrastar e shift+roda voltam a
  ser seleção e histórico locais.
- **Botão direito abre o card de contexto no ponteiro**:

  ```
  ┌───────────────────────────────────┐
  │ ⧉  copiar             Ctrl+Shift+C │  ← desabilitado sem seleção desta aba
  ├───────────────────────────────────┤
  │ ▤  colar              Ctrl+Shift+V │  ← desabilitado sem texto no clipboard
  └───────────────────────────────────┘
  ```

  O painel clicado recebe o foco (a seleção não é limpa: copiar é o motivo do clique), "copiar"
  só habilita quando a seleção é da aba **desse** painel, e "colar" só quando há texto no
  clipboard — item sem contexto fica apagado, não escondido. Item desabilitado é exatamente o que
  não faria nada. `Esc` e o clique fora fecham sem escrever nada na PTY; nenhum atalho muda.
- Com TUI pedindo mouse o card ganha do app (como no Ghostty); **Shift+botão direito** continua
  indo para o app da aba, a mesma válvula do arrasto e da roda.

### 3.5 Barra de busca (Find)

Sobreposta no topo do painel de terminal; campo de busca + navegação anterior/próximo +
contagem + botão fechar; `⌘F`, `⌘G`, `⇧⌘G`, `⌘E` (usar seleção).

## 1.1 Barra de título

> **Neste clone (fase 7)**: à direita, antes dos controles da janela, fica o botão de rodar comando
> (`▶ <nome do primário>`, ou `+ criar comando` quando não há nenhum). Esquerdo roda, direito abre a
> lista (`03` §4.3).

## 4. Inspetor

Três painéis mutuamente exclusivos.

> **Neste clone (fase 7)**: dois painéis — `notificações` (`Ctrl+Alt+N`) e `git` (`Ctrl+Alt+G`),
> à direita, um de cada vez. O divisor da esquerda arrasta a largura (240–720 px, padrão 320) e ela
> é gravada em `inspector_width` com o mesmo debounce da sidebar; a chave `inspector` guarda qual
> painel estava aberto. O
> painel de **arquivos** não existe: lazygit e superfile cobrem. O de **PR/checks** entra com a fase
> 8 (depende de `gh`/`glab`). O `git` mostra branch, ahead/behind, `+N/−N` do índice e da árvore e
> conflitos, relendo numa thread a cada 3 s com o painel aberto. O de notificações tem os filtros
> (`este worktree`, `não lidas`), marcar lida/remover por linha e "marcar todas".

Quando a largura restante não comporta o inspetor, sua largura atual e uma área de terminal de
360 px, ele abre como painel sobreposto à direita. O fundo escurecido fecha o painel ao receber
clique; o botão `×` também fecha. O inspetor volta à coluna normal quando há espaço suficiente.
Nesse modo, sua largura visual é limitada a 420 px e a 80% da janela, sem alterar a largura salva.

### 4.1 Git / Pull request

- Header: `Pull Request` (ou `Merge Request`) + link "Open in Browser ↗".
- Vazio: "Esta pasta não é um repositório git" (folder) / "Este worktree não tem
  <PR> aberto" / "Verificando…" com spinner.
- Conteúdo:
  - estatísticas `+N` (verde) `-N` (vermelho) de linhas alteradas;
  - decisão de review (`Aprovado`, `Mudanças solicitadas`, `Pendente`);
  - aviso de **conflitos de merge**;
  - título e metadados do PR (autor, base ← head, estado);
  - **checks**: lista com nome, estado (sucesso, falha, em andamento, esperado,
    pulado) e link para detalhes;
  - **fila de merge** (GitHub merge queue): posição/estado;
  - **ações**: abrir no navegador, marcar como pronto, merge (com estratégia),
    fechar, copiar URL do job que falhou, copiar logs de CI, re-executar jobs, abrir
    detalhes do check que falhou.

### 4.2 Arquivos

- Árvore (outline) do worktree, com estado git por arquivo (adicionado, modificado,
  deletado, renomeado, não rastreado, conflito) e cor por estado. O estado é lido em
  **dois eixos** (índice × árvore de trabalho): um arquivo pode estar sujo nos dois, e o
  sinal primário da linha é o lado do índice (o toque em “Stage” dobra o delta restante
  no índice; sem delta não staged, o mesmo toque desfaz o stage).
- Carrega **por diretório e em blocos**: cada pasta lista até um teto de entradas e
  mostra “carregar mais” quando houver excedente; a árvore só expande o que o usuário
  abriu. Não filtra por `.gitignore` (mostra tudo, menos `.git`); a filtragem é
  responsabilidade do filtro de cópia de worktree (ver `05` § 1.4).
- **Ações de arquivo** (menu de contexto): Abrir, Abrir com… (lista de editores + editor resolvido), Quick Look, Revelar, Renomear, Copiar (arquivo), Copiar caminho absoluto, Copiar caminho relativo, Colar (em pasta ou na pasta do arquivo), Mover para a lixeira…, Nova pasta / Novo arquivo (criando já em modo rename inline), **Stage Changes** / **Unstage Changes**, **Discard Changes…** (só arquivo rastreado; um arquivo novo é descartado pela lixeira). Arrastar e soltar entre pastas também funciona.- Drag-and-drop com conflito de nome: o app verifica colisões antes e pede decisão —
  manter os dois (nome com sufixo ` copy`), substituir (escrita atômica “stage →
  replace”, para que uma falha não corrompa o destino) ou mesclar diretórios.
- Duplo-clique: roda o *open-file script* (se configurado) ou abre com o app padrão.
- Atualiza ao ativar o app, em varredura periódica por *mtime* das pastas expandidas, e
  por botão de atualizar (errar a leitura mostra “Tentar de novo”, não apaga a árvore).
- Cresce para 480 px quando o usuário arrasta.

> **Neste clone (fase 7)**: 240–720 px, padrão 320, gravado em `inspector_width`.
- Funciona apenas em worktree local: repositório remoto e worktree desaparecido têm
  estado próprio (sem árvore).

### 4.3 Notificações

- Header: `Notifications` + menu de filtros.
- Filtros: escopo (`Todas` / `Só este worktree`), `Só não lidas`, `Agrupar por worktree`.
- Linhas: título, corpo, hora relativa; estado lido/não lido; menu por item
  (abrir a superfície de origem, copiar a notificação, marcar como lida, remover) e um
  item “mais ações” quando o menu fica cheio.
- Ações em lote no header: **marcar todas como lidas** (com contagem) e alternar entre
  “todas” e “só este worktree”, que mostra “divisão de notificações de outros worktrees”
  quando o filtro esconde algo.
- Ao selecionar uma notificação, o app **pula** para o worktree/aba/superfície que a
  gerou.
- Retenção por worktree (100/200/500/1000/ilimitado).

## 5. Command palette

Overlay centrado sobre a janela (não é janela separada), com painel translúcido.

- Campo de busca com fuzzy match sobre título e subtítulo.
- Resultados agrupados por categoria, com ícone, título, subtítulo e atalho à direita.
- Ordenação: match > recência de uso (persistida).
- Itens disponíveis (catálogo completo):
  - selecionar worktree (todos);
  - novo worktree · arquivar · deletar · renomear branch · personalizar aparência
    (repo/worktree) · ver arquivadas · atualizar worktrees;
  - abrir repositório · adicionar repositório remoto · **clonar repositório**;
  - abrir settings · verificar atualizações;
  - abrir PR · marcar pronto · merge · fechar · copiar URL do job · copiar logs de CI ·
    re-executar jobs · abrir check que falhou;
  - rodar script (cada script de repo + global) · parar script;
  - comandos de layout: novo tab, fechar tab, splitar em 4 direções, focar split em 4
    direções, redimensionar em 4 direções, zoom, equalizar;
  - alternar window mode;
  - **comandos do próprio Ghostty** (keybinds da config), listados e executáveis;
  - (debug) disparar toasts de teste.
- Teclado: ↑/↓ navega, ↵ executa, Esc fecha; abre com `⇧⌘P` ("Command Palette") ou
  `⌘P` ("Go to Worktree", que abre já filtrado por worktrees).

> **Neste clone (fase 7)**: entre os itens está `abrir pasta no gerenciador` (usa o comando de
> Configurações → geral). `Ctrl+Alt+P` abre a palette (Wayland não reporta `Shift` no chord) e
> `Ctrl+Alt+K` abre já filtrada por worktree. O catálogo é gerado do estado da tela: só o que existe
> hoje, item sem contexto **desabilitado com o motivo** no subtítulo. A recência fica em
> `palette.json` e a lista mostra 9 itens por vez (filtra enquanto digita, sem rolagem). Fuzzy é
> sem acento e casa com o atalho (`ctrl+alt+r` acha o split); "comandos do Ghostty" ficam de fora —
> os comandos do terminal são os nossos.

## 6. Menu bar do sistema (macOS)

Menus, na ordem:

| Menu | Itens |
|---|---|
| **arapua** | Sobre, Ajustes… `⌘,`, Verificar atualizações… `⌘U`, Serviços, Ocultar, Sair `⌘Q` |
| **Arquivo** | Novo worktree… `⌘N`, Abrir repositório ou pasta `⇧⌘O`, Adicionar repositório remoto… `⇧⌘K`, Clonar repositório… `⌥⇧⌘O`, Confirmar ação `⌘↵` |
| **Editar** | padrão do sistema, mais Buscar/Buscar próximo/anterior/Usar seleção `⌘F/⌘G/⇧⌘G/⌘E` |
| **Exibir** | Alternar sidebar `⌘[`, Revelar na sidebar `⇧⌘E`, Expandir/Colapsar tudo `⌃⌘]`/`⌃⌘[`, alternar cada inspetor, agrupar pinned/active, aninhar por branch, ordenar (manual/por nome), ocultar subtítulo |
| **Worktrees** | Novo, Abrir, Revelar, Abrir PR, Personalizar aparência, Atualizar, Arquivadas, Arquivar, Deletar, Rodar/Parar script, Ir para não lida, Selecionar próximo/anterior, Voltar/Avançar no histórico, Selecionar worktree ⌃1…⌃9 |
| **Janela** | Fechar aba `⌘W`, Encerrar todas as sessões…, Fechar janela, Nova aba de terminal `⌘T`, Renomear aba, splits, focar/resize, zoom, equalizar, window mode, selecionar aba ⌘1…⌘9, próxima/anterior `⌃Tab`/`⌃⇧Tab` |
| **Ajuda** | referências de deeplink e CLI |

### 6.1 Ícone na menu bar (bandeja)

Popover (estilo janela, não menu nativo) porque precisa mostrar pontos, badges e diffs:

- Label do ícone: glifo do app + contador de não lidas.
- Se não há nada: "No Sessions Need Attention".
- Seções por motivo (aguardando, erro, não lida…), cada uma com header e ponto colorido.
- Linhas com título, repo, badges de agente e contagem de não lidas; clique seleciona o
  worktree.
- Rodapé: "Marcar todas como lidas".

Visibilidade configurável: Dock, menu bar, ou ambos (nunca nenhum).

## 7. Configurações

Implementado como **tela cheia dentro da janela** (`Ctrl+,` ou menu ☰ → Configurações), não como
janela separada: header com voltar, conteúdo na coluna da esquerda e a **navegação das seções à
direita** (escolha do projeto). Cada linha é `rótulo | controle`, com a dica curta embaixo, e
mostra de 1 em 1 as seções.

A navegação agrupa as seções existentes sob **Preferências**, **Automação** e **Desenvolvimento**;
os grupos organizam a lista sem ocultar opções.

```
┌───────────────────────────────────────────────────────────────┐
│ ←  configurações                                              │
├──────────────────────────────────────────┬────────────────────┤
│ terminal                                 │ geral              │
│ ──────────────────────────────────────── │ terminal      ←    │
│                                          │ dev                │
│ tema do terminal   ▢ xterm  ■■■■■■■■■■■■■■■■  + - texto        │
│                    ▢ tomorrow ■■■■■■■■■■■■■■■■  + - texto       │
│                    ▢ solarized ■■■■■■■■■■■■■■■  + - texto      │
│ fonte do terminal  [− 13 px +]                                │
│ caminho padrão     [ /home/marcos ]                           │
└──────────────────────────────────────────┴────────────────────┘
```

| Seção | Campo | Controle |
|---|---|---|
| geral | idioma | `em breve` (desabilitado) |
| geral | tema | segmentado: escuro / claro / sistema (segue o SO) |
| geral | fonte da interface | stepper 12–20 px: escala barra, sidebar e esta tela (o terminal tem fonte própria) |
| geral | abrir pasta com | `padrão do sistema` (`xdg-open`) ou `comando` (ex.: `superfile`), que roda numa aba do app com o caminho como argumento |
| scripts | arquivo global + lista | os comandos **globais** com `editar`, `remover` e `adicionar` (os do repositório se gerenciam no botão `Run`) |
| terminal | tema do terminal | **cartões com preview** (nome + as 16 cores + um `+ `verde / `- `vermelho sintéticos), um por paleta: xterm / tomorrow / solarized (ver 8.2) |
| terminal | fonte do terminal | stepper 9–22 px, o mesmo valor de `Ctrl+=` / `Ctrl+-` |
| terminal | caminho padrão | campo de texto: onde o shell abre quando não há worktree (`vazio = home`) |
| dev | mostrar fps | segmentado não / sim: fps e tempo de quadro na barra de status (ver 7.1) |
| dev | registro | filtro segmentado (todos / erro / aviso / info / debug) + `limpar` + lista rolável, uma linha por evento |

Regras:

- Toda escolha vale na hora e é gravada em `~/.config/arapua/config.json`
  (`$XDG_CONFIG_HOME` quando existe); arquivo ausente ou inválido cai no default, com aviso na
  barra de status.
- `Esc` sai da edição do campo; `Esc` de novo (ou `←`) volta ao workspace.
- O menu também abre o **Sobre**: nome, versão, descrição e links do repositório
  (`repository` do `Cargo.toml`).

Ainda pendente desta seção (ver `tasks.md`): janela separada, notificações, worktrees,
shortcuts, scripts, developer, forges, updates, licença e as configurações por repositório.

### 7.1 Seção `dev`

Ferramentas de desenvolvimento, dentro do próprio app (antes só dava para medir com screenshot):

- **mostrar fps** (`show_fps`, desligado por padrão) acrescenta à direita da barra de status
  `75 fps · 13.3 ms`, verde a partir de 55 fps, âmbar a partir de 30 e vermelho abaixo disso. A
  média é uma EMA do intervalo entre quadros **de uso**: só entra quadro acontecido até 300 ms
  depois de atividade (tecla, mouse, saída de PTY). Parado, o app desenha de propósito só quando
  algo muda — a barra mostra `ocioso` em vez de um número baixo e falso; nunca medido, `medindo…`.
  Acima da taxa da tela (75 Hz aqui) significa folga: quadros gerados a mais são agrupados num
  único `present`.
- **registro**: fila em memória com as últimas 1000 linhas, carimbo `mm:ss.mmm`,
  nível e mensagem, filtrada por nível. Acompanha o fim da lista (é um `tail -f`) e `limpar`
  esvazia. Todo erro que chega ao `State` entra como `erro`; abrir terminal, salvar configuração e
  redimensionar a PTY entram como `info`/`debug`.
- **quadro lento**: quando um quadro passa de 16,7 ms, o registro ganha uma linha `debug` com a
  quebra por etapa — `árvore` (montagem dos elementos, inclui o snapshot do grid), `prepaint`
  (formatação dos trechos), `texto` (pintura dos glifos), `pump` (leitura das PTYs) e `resize`
  (reflow do emulador). É o que aponta o gargalo sem profiler.

A medição também sai no stderr com `ARAPUA_PROFILE=1`, e `ARAPUA_UI_DEMO_RESIZE=1` divide o painel
e arrasta o divisor sozinho — juntos medem o pior caso de redimensionamento sem tocar no mouse
(receita em `docs/dev.md`, seção 2.1).

## 8. Cores, temas e tipografia

### 7.2 Barra de status

Uma linha de 24 px no rodapé: mensagem à esquerda (erro em primeiro lugar, senão o resumo
`em desenvolvimento · N painel(is) · N worktree(s)`) e, **quando `dev → mostrar fps` está ligado**,
`64 fps · 15.5 ms` à direita, na cor do estado (verde ≥ 55 fps, âmbar ≥ 30, vermelho abaixo).

### 8.1 Regra de cor

- **Nenhuma cor hardcoded nos componentes**: todo desenho recebe uma `theme::Palette` (escura ou
  clara, escolhida em runtime), e o tint de repo/script/aba vem da paleta semântica de
  `RepositoryColor`: `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, ou hex
  `#RRGGBB[AA]`.
- Os hex fixos do produto são as duas variantes da `Palette` (UI + default fg/bg do terminal) e as
  paletas de 16 cores do terminal.

### 8.2 Temas de terminal embutidos

Três paletas de 16 cores ANSI selecionáveis em Configurações → terminal (`terminal::palette`):
`xterm` (default, as cores clássicas), `tomorrow` (o padrão do Ghostty) e `solarized` (Solarized
Dark). As posições 16–255 seguem a fórmula do Ghostty. O default fg/bg/cursor e a seleção vêm da
`Palette` da UI, então tema claro dá terminal claro.

> Tabela de referência do produto (ainda não implementada como "tema arapua"):

| | arapua Dark | arapua Light |
|---|---|---|
| fundo | `#1e1e1e` | `#ffffff` |
| texto | `#ffffff` | `#000000` |
| cursor | `#9d9d9d` | `#9d9d9d` |
| texto do cursor | `#1e1e1e` | `#ffffff` |
| seleção | `#3f638b` / texto `#ffffff` | `#b3d7ff` / texto `#000000` |
| paleta 0..7 | `#000000 #ff4245 #30d158 #ffd600 #0091ff #db34f2 #3cd3fe #ffffff` | `#000000 #ff383c #34c759 #ffcc00 #0088ff #cb30e0 #00c0e8 #ffffff` |
| paleta 8..15 | `#98989d #ff676a #59da79 #ffde33 #33a7ff #ff375f #00d2e0 #ffffff` | `#8e8e93 #ff5f63 #5cd27a #ffd633 #339fff #ff2d55 #00c3d0 #ffffff` |

Regras:

- O tema do terminal acompanha a aparência do app (claro/escuro), salvo se o usuário
  desligar o sync — aí vale a config do Ghostty.
- Transparência opcional (vidro/blur) só se aplica ao tema arapua.
- **A cromagem da janela acompanha o fundo do terminal** (mudança de background por
  escape sequence `OSC 11` re-tinta toolbar, divisores e o tint do inspetor; a
  aparência da janela também muda se o fundo ficar claro/escuro).

### 8.3 Tipografia

- Texto da UI usa a fonte do sistema com Dynamic Type; nada de tamanho fixo.
- O app chrome escala por um fator global: `1.0` / `1.15` / `1.30` (não afeta o
  terminal, que tem fonte própria).
- Fonte monoespaçada em: campos de comando de script, caminhos, diffs, contadores.

### 8.4 Ícones

- UI: SF Symbols (equivalente no arapua: conjunto SVG próprio, estilo simbólico, com
  mapeamento 1:1 dos ícones usados na referência).
- Marcas de agente: assets próprios por agente (antigravity, claude, codex, copilot,
  grok, hermes, kimi, kiro, omp, opencode, pi).
- Marcas de forge: GitHub, GitLab.
- Assets de estado git: branch, merge, fila de merge, PR (aberto, rascunho, fechado),
  default.
- Ícone do app: pacote `.icon` com variantes claro/escuro/tingido.

## 9. Tabela de atalhos padrão

A tabela abaixo é o alvo do produto (base macOS). **O que já existe** está em
`crates/arapua/src/keymap.rs` — a adaptação para Linux é ⌘→Ctrl e ⌥→Alt — e é editável em
Configurações → `atalhos`: a tela captura a combinação, recusa chord sem Ctrl/Alt, recusa chord
que já é de outro atalho (mostrando o dono), volta ao padrão por linha e de uma vez, e grava em
`shortcut.<nome>` no `config.json`. Os atalhos trocados aparecem no menu e nos tooltips.

Todo atalho do app é `Ctrl+Alt+…` — três teclas. Assim ele não depende de `Shift` (o backend
Wayland não o reporta no chord com segurança) e não rouba do shell `Ctrl+T`, `Ctrl+D`, `Ctrl+W`
ou `Ctrl+-`.

| Atalho | Ação | Customizável |
|---|---|---|
| `⇧⌘P` | Command Palette | sim |
| `⌘P` | Ir para worktree (switcher) | sim |
| `⌘,` | Ajustes | sim |
| `⌘U` | Verificar atualizações | sim |
| `⇧⌘0` | Mostrar janela principal | sim |
| `⌘[` | Alternar sidebar | sim |
| `⇧⌘E` | Revelar na sidebar | sim |
| `⌃⌘]` / `⌃⌘[` | Expandir / colapsar todos os grupos | sim |
| `⌘N` | Novo worktree | sim |
| `⇧⌘R` | Atualizar worktrees | sim |
| `⌃⌘A` | Worktrees arquivadas | sim |
| `⌘⌫` | Arquivar worktree | sim |
| `⇧⌘⌫` | Deletar worktree | sim |
| `⌘↵` | Confirmar ação pendente | sim |
| `⌃⌘R` | Personalizar aparência | sim (desligado) |
| `⌃⌘↓` / `⌃⌘↑` | Próximo / anterior worktree | sim |
| `⌃⌘←` / `⌃⌘→` | Voltar / avançar no histórico | sim |
| `⌃1` … `⌃9`, `⌃0` | Selecionar worktree por slot | sim |
| `⌘1` … `⌘9` | Selecionar aba | sim |
| `⌃⇧Tab` / `⌃Tab` | Aba anterior / próxima | sim |
| `⌘O` | Abrir worktree no editor | sim |
| `⌥⌘R` | Revelar no gerenciador de arquivos | sim |
| `⇧⌘O` | Abrir repositório/pasta | sim |
| `⇧⌘K` | Adicionar repositório remoto | sim |
| `⌥⇧⌘O` | Clonar repositório | sim (desligado) |
| `⌃⌘G` | Abrir pull request | sim |
| `⇧⌘C` | Copiar caminho | sim |
| `⌘R` | Rodar script | sim |
| `⌘.` | Parar script | sim |
| `⌃⇧R` | Renomear aba | sim |
| `⇧⌘M` | Toggle window mode | sim |
| `⌘T` | Nova aba de terminal | sim |
| `⌘W` | Fechar aba | **não** (fixo do sistema) |
| `⌘D` / `⇧⌘D` | Split à direita / abaixo | sim |
| `⌥⌘D` / `⌥⇧⌘D` | Split à esquerda / acima | sim (desligados) |
| `⌥⌘←/→/↑/↓` | Focar split | sim |
| `⌥⇧⌘←/→/↑/↓` | Redimensionar painel | sim |
| `⇧⌘↵` | Toggle zoom do split | sim |
| `⇧⌘=` | Equalizar splits | sim (desligado) |
| `⇧⌘U` | Ir para a não lida mais recente | sim |
| `⌥⌘G` / `⌥⌘F` / `⌥⌘N` | Inspetor PR / arquivos / notificações | sim |
| `⌘F` / `⌘G` / `⇧⌘G` / `⌘E` | Buscar / próximo / anterior / usar seleção | sim |

O gravador recusa `⌘W` para qualquer outra ação e valida conflitos com o sistema.

## 10. Acessibilidade

- Dynamic Type em tudo; escala global opcional (ver 8.3).
- Rótulos de acessibilidade em linhas e badges (ex.: "repo · worktree, aguardando você,
  2 não lidas").
- `Reduce Motion` desliga animações de shimmer e transições de card.
- Contraste: badges de "aguardando" invertem o contraste para se destacarem.
- Toda ação com atalho tem tooltip com o atalho.
