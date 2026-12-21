# 02 — Interface e aparência

> Convenções: `⌘` Command, `⌥` Option/Alt, `⌃` Control, `⇧` Shift — usados **só** ao citar o
> produto de referência (macOS). O que existe no arapua está descrito com os chords `Ctrl+Alt+…`
> de verdade (`§9.2`).

## 1. Janela principal

Estrutura: **duas colunas fixas e o detalhe no meio**, com o inspetor opcional à direita.

```
┌───────────────────────┬──────────────────────────────────────────────┬────────────────┐
│ SIDEBAR               │ barra de título: ☰ arapua [worktree] [branch] │ INSPETOR       │
│ 180 … 260 … 520 px    │ ┌──────────────────────────────────────────┐ │ 240…320…720 px │
│                       │ │ tab strip do painel                       │ │ (opcional)     │
│  ▾ repo A             │ │                                          │ │  git |         │
│    main               │ │            grade do terminal             │ │  notificações  │
│  ▸ repo B             │ │      (splits: cada painel com seu strip)  │ │                │
│  ▸ pasta C            │ │                                          │ │                │
│                       │ └──────────────────────────────────────────┘ │                │
└───────────────────────┴──────────────────────────────────────────────┴────────────────┘
```

- A sidebar pode ser escondida (`Ctrl+Alt+H` ou ☰ → ocultar sidebar), levando a janela a
  "somente detalhe". O estado é de sessão (`Root::sidebar_visible`), não vai para o disco.
- A largura da sidebar é arrastável no divisor (180–520 px, padrão 260) e **persiste** em
  `config.json` (`sidebar_width`): o arrasto para, 5 s depois a largura é gravada, e o próximo
  boot abre com ela. Fechar o app antes disso também grava (flush na saída).
- O inspetor é uma coluna à direita, aberto por atalho (`Ctrl+Alt+G`/`Ctrl+Alt+N`), pelo menu ☰
  (notificações) ou pela paleta. Um inspetor por vez: no topo do painel há dois chips
  (`notificações`, `git`) que trocam, e um `×` fecha. A largura persiste em `inspector_width`.
- A janela tem barra de título **própria** (`ui/title_bar.rs`), com minimize/maximizar/fechar
  desenhados pelo app.
- Não existe estado global de "carregando" desabilitando a UI: cada repositório entra na sidebar
  quando o git responde.

### 1.1 Barra de título

| Posição | Conteúdo | Comportamento |
|---|---|---|
| esquerda | ☰ | abre o menu principal (Sobre, Configurações, paleta, notificações, sidebar) |
| esquerda | `arapua` + chips do worktree e da branch | o worktree só aparece com um selecionado |
| direita | chip da conta do GitHub | abre a lista de contas do projeto (`07`); some sem repositório |
| direita | botão de rodar comando | esquerdo roda o primário do repositório, direito abre o menu de scripts |
| direita | minimizar / maximizar / fechar | desenhados pelo app (`IconName::Minimize`…) |

Detalhes:

- Arrastar a barra move a janela; duplo clique maximiza (os botões consomem o `mousedown` antes).
- Tooltips em todos os botões, sempre com o atalho quando existe.
- **Não existem**: botão de voltar/avançar no histórico, menu "abrir no editor", contagem de checks
  no botão de git, pill translúcido e modo esqueleto.

### 1.2 Estados do detalhe

| Situação | O que aparece |
|---|---|
| Sem seleção | painel vazio com mensagem central |
| Repositório que não é git | worktree-pasta, sem as ações de git |
| Worktree válido | terminal + tab strip |
| Worktree com diretório sumido | não existe: worktree fora do disco não volta do `git worktree list` |
| Toast de status | a **barra de status** no rodapé (erro em primeiro lugar) |

### 1.3 Título da janela

O título publicado no gerenciador de janelas é fixo: `arapua` (`app_id` = `arapua`, que é o que dá
ícone e agrupamento no Wayland). O contexto (worktree/branch) é desenhado na barra de título, não
no título da janela.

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
Título (branch ou nome da pasta)                    [marcas de agente]  [⋯]
Subtítulo (nome da pasta, só quando difere do título)
```

- **Título**: a branch (`Worktree::detail`); numa pasta, o nome dela. A worktree principal fica
  numa linha só (`main`), sem repetir o repositório.
- **Título segue o disco**: o `git checkout` roda no terminal, então a branch é relida de
  `.git/HEAD` a cada 1 s (`Root::refresh_branches`) e a linha (e o chip da barra de título)
  acompanham. A lista de worktrees em si continua vindo do git em `WorktreesLoaded`.
- **Subtítulo** só existe quando a pasta difere do título, e ganha a marca de arquivada.
- **Ações da linha vão para o `⋯`**: fixar/desafixar, arquivar/desarquivar, copiar caminho e
  apagar (vermelho). O card abre ancorado na altura do clique (`ui/menu.rs`); `Esc` e clique fora
  fecham.
- **Ícone**: pasta ou glifo de branch. Não há glifo de PR (não há forge).
- **Marcas (direita)**: até 3 marcas de agente, **uma por agente** (`agente::resumo` escolhe o
  estado mais urgente), com a cor do estado: trabalhando/compactando (azul), aguardando você
  (amarelo), terminou o turno (verde), erro (vermelho), ocioso (cinza). A cor da marca é só a
  presença: a não lida entra na dica da marca.
- A marca é o **alvo do popover**: o clique alterna o popover com as notificações daquela
  worktree. Ele abre **ancorado na base da janela**, à direita da sidebar, para não cobrir o
  prompt da aba enquanto você lê. As não lidas da worktree — com ou sem agente (sino, `OSC 9`,
  status de programa) — ganham um **ponto agregado com contagem** ao lado das marcas, também
  clicável.
- **Badge com a inicial** quando o agente não tem SVG (`IconName::do_agente`).
- Entrar na superfície (trocar de aba, focar o painel) marca as notificações dela como lidas.
- **Não existem**: tint/cor por linha, título customizado, pontos de script na linha,
  indicação de slot `Ctrl+n`, indentação por aninhamento.

### 2.4 Aninhamento por branch

**Não existe.** As linhas ficam na ordem em que o git devolveu (a principal primeiro), sem
agrupamento por prefixo de branch, sem drag-and-drop para reordenar e sem ordenação
alternativa.

### 2.5 Card inferior

**Não existe**: a sidebar termina nas linhas dos repositórios.

### 2.6 Interações da sidebar

- Clique numa linha seleciona a worktree e foca o terminal dela; clique no header do repositório
  expande/colapsa.
- `⋯` do header: `nova worktree` (só git) e `remover repositório` (vermelho). `+` do header: novo
  worktree naquele repositório.
- `⋯` da linha: fixar/desafixar, arquivar/desarquivar, copiar caminho, apagar (vermelho).
- A marca do agente (até 3 por linha) abre o popover de notificações da worktree; o ponto
  agregado aparece quando há qualquer não lida, inclusive a de agente.
- **Não existem**: seleção múltipla, ↑↓ dentro da sidebar (o ciclo é `Ctrl+Alt+↑/↓`: ↑ anterior,
  ↓ próxima, sem foco na lista), drag-and-drop de reordenação, linha em criação com menu próprio,
  conexão remota e "editar conexão". O salto rápido é `Ctrl+Alt+1…9` (`worktree_1…worktree_9`,
  configurável como qualquer atalho), com o chord mostrado na paleta.

## 3. Painel de terminal

### 3.1 Tab strip (por painel)

- Altura fixa, sem fundo próprio.
- Abas de largura fixa, em scroller horizontal quando transborda.
- A aba ativa recebe o realce; abas de painéis não focados ficam desaturadas.
- Acessórios no final do strip: botão de **nova aba** (`+`), dividir à direita, dividir abaixo e
  o botão do inspetor. Só aparecem no painel focado; os demais painéis os revelam ao receber foco
  (os atalhos e a paleta continuam valendo).
- Não há renomear aba inline, nem arrastar aba para reordenar, nem drop na borda para criar
  split.

### 3.2 Aba

```
[ícone] Título · [badge de agente] [×]
```

- Título: reportado pelo programa (`OSC 2`) ou `terminal N` (o `arapua tab rename` escreve no mesmo
  campo).
- Progresso reportado pelo programa (`OSC 9;4`) pinta o indicador da aba: azul (indeterminado ou
  determinado), vermelho em erro, laranja em pausa.
- O badge do agente é o mesmo glifo da sidebar (marca do agente + estado).
- Só a aba selecionada do painel focado recebe o sublinhado âmbar; no painel sem foco a seleção
  fica no fundo da superfície e no texto principal.
- O `×` só aparece no hover/selecionada.
- **Não existem**: shimmer de ocupado, cor de tint por aba, renomear inline (o nome vem do CLI e do
  `OSC 2`).

### 3.3 Splits

- Divisores finos; arrastar move o divisor (razão presa em 0.1–0.9) e a viewport só reflui depois
  que o tamanho assenta (`RESIZE_SETTLE`).
- Foco no painel: clique ou atalho de direção (`Ctrl+Alt+←/→`). Não há "focar no hover".
- Painel focado tem o strip e o divisor destacados.
- **Não existem**: zoom de painel (maximizar um split), window mode, equalizar, split à
  esquerda/acima. "Zoom" no app é o tamanho da fonte do terminal (`Ctrl+Alt+I`/`O`).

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

Barra flutuante no canto superior direito do painel focado, aberta por `Ctrl+Alt+S` (`search`,
configurável) ou item da paleta; digita, `↵`/`⇧↵` navegam, `Esc` fecha e limpa os destaques de
todos os terminais. A busca cobre scrollback + viewport (`ghostty_vt::search::Search`). Não
rouba `Ctrl+F`/`Ctrl+G` do shell e das TUIs.

## 4. Inspetor

**Dois** painéis mutuamente exclusivos (`InspectorPref`): `notificações` (`Ctrl+Alt+N`) e `git`
(`Ctrl+Alt+G`), à direita, um de cada vez. O divisor da esquerda arrasta a largura (240–720 px,
padrão 320) e ela é gravada em `inspector_width` com o mesmo debounce da sidebar; a chave
`inspector` guarda qual painel estava aberto (ou `nenhum`).

O painel de **arquivos** não existe (lazygit e superfile cobrem) e o de **PR/checks** também não:
a fase 8 foi descartada, e o único GitHub do app é a conta por projeto (`07`).

Quando a largura restante não comporta o inspetor, sua largura atual e uma área de terminal de
360 px, ele abre como painel sobreposto à direita. O fundo escurecido fecha o painel ao receber
clique; o botão `×` também fecha. O inspetor volta à coluna normal quando há espaço suficiente.
Nesse modo, sua largura visual é limitada a 420 px e a 80% da janela, sem alterar a largura salva.

### 4.1 Git

- Header: nome do painel + botão de atualizar (relê agora, sem esperar o ciclo de 3 s).
- Conteúdo: branch, ahead/behind do remoto, `+N/−N` do índice e da árvore de trabalho e aviso de
  conflito. A leitura é `git status --porcelain=v2` + dois `diff --numstat` (`git_repo::resumo`),
  **numa thread** a cada 3 s com o painel aberto — `git` na thread de UI derrubaria um quadro.
- Vazio: "sem worktree selecionada" / repositório que não é git.
- **Não existe** nada de PR/MR: título, autor, avaliação, checks, fila de merge, ações de merge,
  copiar logs de CI.

### 4.2 Arquivos

**Fora do escopo.** Não há árvore de arquivos, stage/unstage, descarte, renomear, mover com
conflito nem Open With: lazygit e superfile cobrem esse uso. A referência fica registrada em
`FR-038`/`FR-039` do `spec.md` (retirados).

### 4.3 Notificações

- Header: `Notifications` + menu de filtros.
- Filtros: escopo (`Todas` / `Só este worktree`), `Só não lidas`, `Agrupar por worktree`.
- Linhas: título, corpo, hora relativa; estado lido/não lido; ações por linha: pular para a
  superfície de origem, marcar como lida e remover.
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
- Catálogo: **só o que existe hoje**, montado pelo `Root::itens_da_paleta` com o contexto da tela —
  item sem contexto aparece **desabilitado com o motivo** no subtítulo (nunca escondido):
  selecionar/selecionar próxima worktree, nova aba, fechar aba, dividir à direita/abaixo, focar
  painel por direção, redimensionar, zoom de fonte, rodar/parar cada script do repositório, abrir
  pasta no gerenciador configurado, Ajustes, inspetores, sidebar.
- Teclado: ↑/↓ navega, ↵ executa, Esc fecha. `Ctrl+Alt+P` abre a palette e `Ctrl+Alt+K` abre já
  filtrada por worktree.
- Fuzzy sem acento, casa também com o atalho (`ctrl+alt+r` acha o split); ordenação por match e
  depois recência (`palette.json`, debounce de 2 s); a lista mostra 9 itens por vez e filtra
  enquanto digita.
- **Não existem** no catálogo: comandos do Ghostty, PR/merge/checks, clonar repositório,
  repositório remoto, equalizar, window mode, verificar atualizações.

## 6. Menu bar do sistema e bandeja

**Não existem** no arapua: o menu do app é o card do ☰ na barra de título (`ui/menu.rs`), e não há
ícone de bandeja (`StatusNotifierItem`), nem popover de bandeja, nem variante "Dock/menu bar". A
referência (menus macOS, menu bar extra) fica na história do documento.

- O ☰ abre: Sobre, Configurações, paleta de comandos, inspetor de notificações e
  mostrar/ocultar sidebar.
- As não lidas aparecem no ponto agregado da linha e no popover da worktree, não numa bandeja.

## 7. Configurações

Implementado como **tela cheia dentro da janela** (`Ctrl+Alt+,` ou menu ☰ → Configurações), não
como janela separada: header com voltar, **navegação das seções à esquerda** (200 px, superfície
própria) e conteúdo na coluna da direita com largura máxima de leitura de 840 px. Cada linha é
`rótulo | controle`, com a dica curta embaixo.

As oito seções (`ui::settings::Section`), na ordem da navegação: `geral`, `atalhos`, `terminal`,
`notificações`, `agentes`, `scripts`, `agenda` e `dev`.

A navegação agrupa as seções existentes sob **Preferências**, **Automação** e **Desenvolvimento**;
os grupos organizam a lista sem ocultar opções.

```
┌───────────────────────────────────────────────────────────────┐
│ ←  configurações                                              │
├────────────────────┬──────────────────────────────────────────┤
│ geral              │ terminal                                 │
│ terminal           │ ──────────────────────────────────────── │
│ dev                │                                          │
│                    │ tema do terminal   ▢ xterm  ████████████  + - texto
│                    │                    ▢ tomorrow ████████████  + - texto
│                    │ fonte do terminal  [− 13 px +]            │
│                    │ caminho padrão     [ /home/marcos ]        │
└────────────────────┴──────────────────────────────────────────┘
```

| Seção | Campo | Controle |
|---|---|---|
| geral | idioma | `em breve` (desabilitado; a interface é pt-BR) |
| geral | tema | segmentado: escuro / claro / sistema (segue o SO) |
| geral | fonte da interface | stepper 12–20 px: escala barra, sidebar e esta tela (o terminal tem fonte própria) |
| geral | abrir pasta com | `padrão do sistema` (`xdg-open`) ou `comando` (ex.: `superfile`), que roda numa aba do app com o caminho como argumento |
| scripts | arquivo global + lista | os comandos **globais** com `editar`, `remover` e `adicionar` (os do repositório se gerenciam no botão `Run`) |
| terminal | tema do terminal | **cartões com preview** (nome + as 16 cores + um `+` verde / `-` vermelho sintéticos), um por paleta: `xterm` / `tomorrow` / `solarized-dark` (ver 8.2) |
| terminal | fonte do terminal | stepper 9–22 px, o mesmo valor de `Ctrl+Alt+I` / `Ctrl+Alt+O` |
| atalhos | tabela dos 39 atalhos | captura da combinação, recusa de conflito (com o dono), reset por linha e geral |
| notificações | chaves de `03` §6.2 + sistema/som/não perturbe | segmentados: badges, in-app, silenciar superfície ativa, rico, retenção, notificação do sistema, som, não perturbe |
| agenda | agendamentos simples | dois selects (projeto e worktree/branch), lista cancelável/executável agora, formulário script/prompt e gatilho por horário/falha |
| agentes | integração por agente | estado (instalado/desatualizado/ausente) e botão de instalar/remover |
| agentes | `resumeSessions` | reabre o agente com o comando do `OSC 3008` |
| terminal | caminho padrão | campo de texto: onde o shell abre quando não há worktree (`vazio = home`) |
| dev | mostrar fps | segmentado não / sim: fps e tempo de quadro na barra de status (ver 7.1) |
| dev | registro | filtro segmentado (todos / erro / aviso / info / debug) + `limpar` + lista rolável, uma linha por evento |

Regras:

- Toda escolha vale na hora e é gravada em `$XDG_CONFIG_HOME/arapua/config.json` (ou
  `~/.config/arapua/config.json`); arquivo ausente ou inválido cai no default **daquela chave**, com
  aviso na barra de status.
- `Esc` sai da edição do campo; `Esc` de novo (ou `←`) volta ao workspace.
- O menu também abre o **Sobre**: nome, versão, descrição e links do repositório
  (`repository` do `Cargo.toml`).

Seções que **não existem**: janela separada, `worktrees`, `updates`, `forges`, licença e
configuração por repositório. As que existem e estão na tabela: `geral`, `atalhos`, `terminal`,
`notificações`, `agentes`, `scripts`, `agenda` e `dev` (nomes aceitos pelo CLI e deeplink
`settings <seção>`, via `ui::settings::Section::do_nome`).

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

Uma linha de 24 px no rodapé: mensagem à esquerda (erro em primeiro lugar, depois a confirmação
temporária de criar/remover worktree por 4 s, senão o resumo `N painel(is) · N worktree(s)`) e,
**quando `dev → mostrar fps` está ligado**,
`64 fps · 15.5 ms` à direita, na cor do estado (verde ≥ 55 fps, âmbar ≥ 30, vermelho abaixo).

### 8.1 Regra de cor

- **Nenhuma cor hardcoded nos componentes**: todo desenho recebe uma `theme::Palette` (escura ou
  clara, escolhida em runtime). O amarelo, o azul e o vermelho de marca vêm de constantes da
  `Palette` (`accent`, `info`, `danger`, `warning`, `success`) — não há `RepositoryColor` nem cor
  por repositório/aba.
- Os hex fixos do produto são as duas variantes da `Palette` (UI + default fg/bg do terminal) e as
  paletas de 16 cores do terminal.

### 8.2 Temas de terminal embutidos

Paletas de 16 cores ANSI selecionáveis em Configurações → terminal (`terminal::palette`):
`xterm` (default, as cores clássicas), `tomorrow` (o padrão do Ghostty) e `solarized-dark`
(`terminal_theme` guarda esse nome no `config.json`). As posições 16–255 seguem a fórmula do Ghostty. O default fg/bg/cursor e a seleção vêm da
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

Regras (o que existe):

- O tema do terminal segue a aparência do app: tema claro dá terminal claro (o fundo da grade vem
  da `Palette`, e as 16 cores da paleta escolhida são aplicadas no emulador).
- **Não existem**: transparência/blur, sync com a config do Ghostty e cromagem da janela seguindo o
  `OSC 11`.

### 8.3 Tipografia

- Texto da UI na fonte do sistema, no tamanho de `app_font_size` (12–20 px, padrão 16); o terminal
  tem fonte própria (`font_size`, 9–22 px, padrão 13).
- Fonte monoespaçada em: campos de comando de script, caminhos e contadores.
- **Não existe** escala 1.0/1.15/1.30 (Dynamic Type): o tamanho é um número só.

### 8.4 Ícones

- UI: SVGs embutidos (`assets/icons/*.svg`, `IconName`), com origem e licença em
  `assets/icons/LEIA-ME.md` — `info`, `cog`, chevrons, `copy`, `clipboard`, `play`, `pin`,
  `archive`, `trash`, `split-*`, `close`, `menu`, `ellipsis`, `external-link`, `worktree`,
  `branch`, `github`; o spinner de carregamento (`spinner`, giro de 800 ms).
- Marcas de agente: **quatro** assets (`claude`, `codex`, `opencode`, `pi`); agente sem SVG cai no
  chip com a inicial.
- Ícone do app: `branding/arapua-icon.svg` (e `arapua-mark.svg`), instalado em
  `hicolor/scalable/apps/arapua.svg` por `make release` — é o que dá ícone à janela no Wayland, pelo
  `app_id`.
- **Não existem**: ícones de estado de git/PR, marcas de GitLab e pacote `.icon`.

## 9. Atalhos

### 9.1 A tabela do produto de referência (alvo, base macOS)

Mantida como referência do que o produto original tinha. **A coluna "existe" não vale mais**: o
que o arapua tem é a tabela de 9.2, e o resto não foi implementado (busca, window mode, equalizar,
histórico, slots `⌃1…⌃9`, abrir PR, menu bar do sistema).

| Atalho (macOS) | Ação |
|---|---|
| `⇧⌘P` | Command Palette |
| `⌘P` | Ir para worktree |
| `⌘,` | Ajustes |
| `⌘U` / `⇧⌘0` | Verificar atualizações / mostrar janela |
| `⌘[` / `⇧⌘E` | Alternar sidebar / revelar na sidebar |
| `⌘N` / `⇧⌘R` | Novo worktree / atualizar worktrees |
| `⌃⌘A` / `⌘⌫` / `⇧⌘⌫` | Arquivadas / arquivar / deletar |
| `⌃⌘↓` / `⌃⌘↑` | Próximo / anterior worktree |
| `⌃⌘←` / `⌃⌘→` | Voltar / avançar no histórico |
| `⌃1…⌃9`, `⌃0` | Worktree por slot |
| `⌘1…⌘9` | Aba por slot |
| `⌃⇧Tab` / `⌃Tab` | Aba anterior / próxima |
| `⌘O` / `⌥⌘R` / `⇧⌘O` | Abrir no editor / revelar / abrir repositório |
| `⌃⌘G` | Abrir pull request |
| `⇧⌘C` / `⌘R` / `⌘.` | Copiar caminho / rodar script / parar script |
| `⌃⇧R` / `⇧⌘M` | Renomear aba / window mode |
| `⌘T` / `⌘W` / `⌘D` / `⇧⌘D` | Aba, fechar, split à direita, split abaixo |
| `⌥⌘←/→/↑/↓` | Focar split |
| `⇧⌘↵` / `⇧⌘=` | Zoom do split / equalizar |
| `⇧⌘U` | Ir para a não lida |
| `⌥⌘G` / `⌥⌘F` / `⌥⌘N` | Inspetor de PR / arquivos / notificações |
| `⌘F` / `⌘G` / `⇧⌘G` / `⌘E` | Buscar / próximo / anterior / usar seleção |

### 9.2 O que existe (`keymap::Shortcut::ALL`, 39 atalhos)

Todo atalho é `Ctrl+Alt+…` — três teclas. Assim não depende de `Shift` (o backend Wayland não o
reporta no chord com segurança) e não rouba do shell `Ctrl+T`, `Ctrl+D`, `Ctrl+W` ou `Ctrl+-`.
Todos são editáveis em Configurações → `atalhos`: a tela captura a combinação, recusa chord sem
Ctrl **e** Alt, recusa chord que já é de outro atalho (mostrando o dono), volta ao padrão por linha
e de uma vez, e grava em `shortcut.<nome>` no `config.json`.

| Atalho | Nome no arquivo | Ação |
|---|---|---|
| `Ctrl+Alt+T` | `new_tab` | nova aba |
| `Ctrl+Alt+W` | `close_tab` | fechar aba |
| `Ctrl+Alt+R` | `split_right` | dividir à direita |
| `Ctrl+Alt+B` | `split_down` | dividir abaixo |
| `Ctrl+Alt+PageDown` / `Ctrl+Alt+PageUp` | `next_tab` / `previous_tab` | próxima / aba anterior |
| `Ctrl+Alt+→` / `Ctrl+Alt+←` | `next_pane` / `previous_pane` | próximo / painel anterior |
| `Ctrl+Alt+↓` / `Ctrl+Alt+↑` | `next_worktree` / `previous_worktree` | próxima / worktree anterior (não arquivada) |
| `Ctrl+Alt+]` / `Ctrl+Alt+[` | `grow_width` / `shrink_width` | alargar / estreitar painel |
| `Ctrl+Alt+=` / `Ctrl+Alt+-` | `grow_height` / `shrink_height` | aumentar / diminuir altura |
| `Ctrl+Alt+I` / `Ctrl+Alt+O` | `zoom_in` / `zoom_out` | fonte do terminal |
| `Ctrl+Alt+C` / `Ctrl+Alt+V` | `copy_selection` / `paste_clipboard` | copiar seleção / colar |
| `Ctrl+Alt+,` | `open_settings` | Ajustes |
| `Ctrl+Alt+U` | `jump_to_latest_unread` | ir para a não lida |
| `Ctrl+Alt+P` | `palette` | paleta de comandos |
| `Ctrl+Alt+K` | `palette_worktree` | ir para worktree |
| `Ctrl+Alt+H` | `toggle_sidebar` | mostrar/ocultar sidebar |
| `Ctrl+Alt+N` / `Ctrl+Alt+G` | `inspector_notifications` / `inspector_git` | inspetores |
| `Ctrl+Alt+Z` | `toggle_pane_zoom` | maximizar/restaurar painel focado |
| `Ctrl+Alt+F` | `toggle_focus_mode` | modo foco (esconde sidebar/abas/status) |
| `Ctrl+Alt+A` | `attention` | fila de atenção (quem espera você) |
| `Ctrl+Alt+E` | `review` | revisão da worktree (diff/stage/commit) |
| `Ctrl+Alt+S` | `search` | busca no terminal focado |
| `Ctrl+Alt+1…9` | `worktree_1…worktree_9` | saltar para a worktree visível na posição |

Além deles, o terminal aceita `Ctrl+Shift+C`/`Ctrl+Shift+V` (copiar/colar do terminal, fixos e não
rebindáveis) e `Ctrl+C` copia quando há seleção — sem seleção continua sendo `SIGINT`. `Ctrl+F` e
`Ctrl+1…9` **não** são capturados: seguem para a PTY (readline, vim, less…).

## 10. Feedback de carregamento

- Botão que dispara I/O lento troca o ícone por um **spinner** (arco girando, `assets/icons/spinner.svg`),
  bloqueia clique repetido e mostra o verbo no gerúndio (`Apagando…`, `Criando…`, `Abrindo…`,
  `atualizando…`).
- I/O lento de git sai da thread de UI: apagar/criar worktree e listar branches rodam em thread e o
  laço de 8 ms recolhe o resultado (`Root::trabalhos`). O diálogo de confirmação fica aberto até o
  fim e mostra o erro em vermelho quando o git recusa.
- Onde aparece: confirmação de apagar worktree; confirmação de nova worktree; `+` de abrir
  repositório (sidebar e estado vazio) enquanto o portal/`classify` roda; `+` de nova worktree no
  cabeçalho do repositório enquanto lê as branches; chip e card da conta do GitHub (lendo contas ou
  aplicando a escolhida); botão `atualizar` do inspetor de git.
- Ações rápidas/sem espera não ganham spinner: abrir aba, rodar script, instalar/remover agente,
  gerenciar scripts, marcar notificações e copiar/colar.

## 11. Acessibilidade

O que existe:

- Todo botão com atalho tem **tooltip com o atalho** (`Ctrl+Alt+T`, …), gerado do `keymap`.
- `app_font_size` (12–20 px) escala barra, sidebar e telas; a fonte do terminal é separada.
- Contraste vem só de `theme::Palette` (badges e estados de linha usam `text_muted`,
  `accent`, `info`, `warning`, `danger`, `success`).

**Não existem**: rótulos AT-SPI2 por linha/badge, `Reduce Motion`, escala 1.0/1.15/1.30 e
"Dynamic Type".
