# Densidade e ferramentas profissionais

Apps de trabalho (editores, terminais, ERPs, dashboards, ferramentas de dados) precisam de
**muita informação sem parecer pesados**. Densidade e calma não são opostas: calma vem de
hierarquia, agrupamento e espaço seletivo; "ERP feio" vem de excesso de ruído sem hierarquia.

## 1. Fundamentos

- **Progressive disclosure:** essencial primeiro, secundário sob demanda; corte certo entre
  primário/secundário e gatilho com information scent; **máximo 2 níveis** (3+ derruba usabilidade).
- **Staged disclosure/wizard:** para processo raro, linear, com dependências entre etapas; nunca
  para tarefa repetida (ofereça formulário/tabela/atalho).
- **Tesler's Law:** complexidade é conservada; esconder sem automatizar/default só empurra o
  custo ao usuário.
- **Heurística 8:** cada elemento extra compete com os relevantes; remover é mais eficaz que
  enfatizar.
- **Defaults opinativos:** "o default é a interface"; escolha um caminho principal e faça-o
  excelente; simple first, powerful later; purpose-built em vez de "flexível para tudo".
- **Featural gate:** antes de adicionar feature/controle, pergunte: serve ao caminho principal? o
  usuário engajado precisa ou é nicho? pode ser plugin/extensão/atalho/avançado? dá para entregar
  sem novo controle na tela principal? Feature creep e dashboard-itis são falhas de produto.
- **Densidade é do app/usuário, não do widget:** compacto ou confortável por aplicação; não misture
  modos na mesma hierarquia; mais denso pede mais espaço entre grupos, não menos.

## 2. Compacto × confortável

| Sinal | Compacto | Confortável |
|---|---|---|
| Entrada | Mouse + teclado | Toque/híbrido, uso ocasional |
| Volume | Muitas linhas/colunas, comparação | Poucos itens, foco em um registro |
| Usuário | Recorrente, treinado, power user | Novato, ocasional, onboarding |
| Tarefa | Monitorar, escanear, filtrar, agir em lote | Preencher, decidir, ler, confirmar |
| Conteúdo | Tabelas, listas, árvores, logs, calendários | Formulários, diálogos, alertas, tarefas focadas |

- Default desktop de trabalho: compacto bem-feito (linhas 28–36 px, controles 28–32 px), com opção
  de confortável se o app tiver uso misto. Não densifique date pickers, alertas, diálogos e
  tarefas focadas. Teste cada componente nos modos suportados e mantenha alvos mínimos.
- Use tokens de densidade (altura/padding) em vez de números por componente.

## 3. Padrões estruturais

- **Lista/coleção + objeto (master-detail / List Report + Object Page):** coleção para buscar,
  comparar e agir; objeto com cabeçalho que responde "o que é isso?" em 2 s, seções com âncoras/
  abas para blocos independentes, ações de finalização claras. Preserve seleção/filtro/scroll ao
  voltar; transição não perde contexto.
- **Inspetor/painel lateral não modal:** inspeção/edição de propriedades mantendo a lista visível;
  largura mínima/redimensionável; não coloque finalização do fluxo principal no painel lateral.
- **Menu de contexto/overflow:** 1–2 ações inline + "…"; ações raras/destrutivas no menu; botão
  direito é acelerador, não caminho principal; nunca hover-only.
- **Paleta de comandos/busca global:** ver `reference/navigation.md`; poder sem toolbar; não
  substitui navegação primária nem é única porta para ação essencial.
- **Painéis/abas/workspaces:** divida por trabalho nomeado pelo usuário ("Editar", "Revisar",
  "Saída"), não por estrutura interna; preserve estado ao trocar; abas para 2–3 visões relacionadas
  (mais que isso → select/navegação lateral); não duplique o mesmo fluxo em dois lugares.
- **Filtros e busca:** barra/resumo visível, chips de filtros ativos, "limpar tudo", busca em todas
  as colunas relevantes, estado do filtro corresponde ao conteúdo, filtro obrigatório com default
  ou aviso; filtros avançados sob demanda.
- **Colunas configuráveis/visões salvas:** default com colunas essenciais; ocultar/reordenar fácil
  (sem depender só de drag); indicar quantas colunas estão ocultas; variantes só com caso de uso
  forte; não faça o usuário "administrar" a tabela.
- **Tabelas/árvores/listas:** ver `reference/components.md`; volumes grandes → virtualização/lazy
  load, contagem/total, cabeçalho congelado, ações em lote com toolbar de seleção.
- **Formulários/registros:** seções com títulos; colunas 1–2 em desktop (até 4 se necessário);
  labels consistentes no topo/à esquerda; obrigatórios marcados; foco no primeiro obrigatório
  vazio; defaults inteligentes; validação inline com causa+correção; "mostrar mais" para campos
  raros; `<8` obrigatórios pode ser diálogo; formulário longo vira página/seções; ações
  salvar/cancelar claras; aviso de alterações não salvas; recuperar contexto ao voltar.
- **Modais/diálogos:** só para decisão curta, obrigatória ou irreversível; nunca cascata; nunca
  marketing/upsell/informação passiva; se exige consulta/decisão complexa → painel/página; se é
  reversível → undo.
- **Acordeões:** só quando poucos tópicos são necessários por vez e seções independentes; permita
  abrir vários; preserve estado; não use quando a maioria precisa de tudo.
- **Menu de navegação:** profundidade ≤2 níveis; nomes do domínio; breadcrumb/busca/atalhos.
- **Expert mode/JSON/CLI:** segunda interface para o mesmo modelo; validação, defaults e docs;
  não obrigue o usuário a usá-la no caminho comum; "abrir em texto" para transparência; nunca
  duas telas para a mesma opção com nomes diferentes.
- **Estados:** vazio instrutivo, loading progressivo/skeleton, erro com causa+ação; distintos entre
  si; ajuda contextual no ponto de uso (tooltip/dica curta) em vez de manual.

## 4. Onde cada coisa vive (roteamento)

| Ação/opção | Primário | Alternativa | Evitar |
|---|---|---|---|
| Principal da tela | Botão primário visível | Atalho | Esconder em menu |
| Secundária frequente | Toolbar/ícone com tooltip | Menu | 5 botões iguais |
| Ação de item | 1–2 inline + overflow | Contexto | Hover-only |
| Rara/destrutiva | Menu + proteção (undo/confirmação) | Contexto | Botão primário |
| Configuração | Ajustes (busca simples) | JSON/CLI avançado | Tela principal |
| Avançado/condicional | "Avançado"/disclosure condicional | Segundo nível | Primeiro nível |
| Navegação | Sidebar/abas | Paleta/busca | Menu profundo |
| Referência/ajuda | Painel/popover contextual | Docs pesquisável | Modal bloqueante |
| Feedback de sistema | Indicador/centro de notificações | Toast discreto | Popup por evento |
| Evento crítico | Banner/inline persistente + anúncio | Diálogo | Toast que some |

## 5. Checklists de decisão

**Precisa estar visível agora?**
1. Precisa para iniciar a tarefa principal? 2. A tarefa falha sem isso? 3. É diário/semanal? 4. É
condicional? 5. É perigoso/irreversível? 6. É autoexplicativo?
→ Sim a (1)/(2)/(3): primeira camada. Sim a (4): disclosure condicional. Sim a (5): visível ou
nomeado claramente + proteção. Resto: secundário com porta nomeada.

**Pode ir para menu/paleta/contexto/avançado?**
- Ação do item sob seleção, secundária → contexto/overflow.
- Frequente para experts → atalho + menu + paleta (não só atalho).
- Global e buscável → paleta/busca.
- Parâmetro raro/técnico → avançado/JSON/CLI.
- Principal da tela → botão visível. Destrutiva → menu/contexto + proteção.
- Essencial para iniciantes → visível, não escondida.

**Qual é a ação primária?** Escreva "o usuário está aqui para ___"; escolha o único botão/ação
principal; decida onde vive (cabeçalho, toolbar da coleção, rodapé sticky, linha); as outras são
inferiores (ghost/overflow); estado desabilitado explica o motivo; resultado tem feedback/undo.
Teste dos 5 segundos: alguém aberto na tela sabe o que faz e qual é a ação principal?

**O que pode ser automático/default?** Padrão seguro para 80%; preencher pelo contexto e destacar
que é editável; lembrar escolhas; validar/corrigir em vez de perguntar; inferir e oferecer com um
clique; adiar decisão (rascunho); default reversível; não automatizar caso perigoso.
Cada configuração que você deixa de exigir é uma decisão de design, não ausência.

**Revisão de tela densa (pré-commit):**
- [ ] Uma ação primária clara; caminho de leitura título→contexto→conteúdo→ações.
- [ ] Agrupamento por proximidade/espaço; seções não dependem só de linhas.
- [ ] Cada coluna/campo visível ganhou o direito de estar ali (frequência, papel, custo de erro).
- [ ] Raro está em "mostrar mais"/menu/settings com rótulo que diz o que há; usuário sabe que há
      conteúdo oculto/filtros/colunas ocultas.
- [ ] Nenhum controle essencial depende de hover, drag ou botão direito.
- [ ] Estados vazio/carregando/erro/com dados/selecionado/filtrado existem e são distintos.
- [ ] Uma cor de acento; status com cor + ícone/texto; ícones só quando codificam algo.
- [ ] Linha com 1–2 ações visíveis; resto no menu; uma primária por área.
- [ ] Tokens de espaço/tipografia; funciona em janela estreita e nos modos de densidade suportados.
- [ ] Sem modal em cascata; copy claro, verbo no rótulo; nada repetindo o cabeçalho/navegação.

**Tabela/coleção:** primeira coluna legível; ordem por importância; cabeçalho congelado; filtros
visíveis + ativos; busca em todas as colunas; ocultar/reordenar fácil + indicar ocultas; 1–2 ações
inline + overflow; seleção em lote + toolbar; contagem; vazio instrutivo; virtualização; filtro
corresponde ao conteúdo; >~200 itens → página/coleção com filtros.

**Formulário:** título/subtítulo identificam objeto e modo; seções claras; obrigatórios marcados e
foco inicial; labels no topo/à esquerda (nunca placeholder); colunas responsivas; ajuda contextual;
validação inline com correção; "mostrar mais" para raros; defaults inteligentes; ações claras;
aviso de não salvo/rascunho; contexto recuperado ao voltar.

**Modal/overlay:** crítico/obrigatório/irreversível? um nível só? decisão curta? saída clara sem
perder trabalho? botão primário certo (destrutivo com verbo explícito)? não é marketing/informação
passiva? se reversível, prefira undo; conteúdo de fundo não necessário? wizard mostra progresso e
permite voltar.

**Ajustes/avançado:** o usuário comum nunca precisa abrir settings; simples na UI, avançado em
JSON/CLI validado; cada opção com label, descrição e escopo; default seguro + restaurar; persistem;
nenhuma opção duplicada com nomes diferentes; opções perigosas separadas e reversíveis; expert mode
só adiciona poder.

**Notificações:** mecanismo certo (indicador/validação/notificação); passiva não interrompe; erro
crítico persiste; uma faixa por área; badge só para não lido/pendente e some ao resolver; centro de
notificações + DND; sucesso discreto; erro tem ação; cor de status com texto/ícone.

## 6. Anti-padrões de excesso (e correção)

| Anti-padrão | Correção |
|---|---|
| Dashboard-itis (muitos KPIs/cards/gráficos sem pergunta) | Um dashboard por pergunta; 3–5 métricas; contexto/comparação; detalhe sob demanda; remover gráfico decorativo |
| Feature creep / "só falta isso" | Gate de admissão; plugin/extensão; modo básico × expert; poda periódica |
| Toolbar cheia / icon soup | 1 primária + 2–4 secundárias; resto em overflow; agrupar; texto para ação de domínio |
| Wizard obrigatório para tarefa recorrente | Caminho direto (form/tabela/atalho); wizard só para raro/novato |
| Modal em cascata | Painel/página; única modal com etapas; nunca modal de modal |
| Confirmação para tudo | Só destrutivo/irreversível; undo/rascunho/prevenção; inline para ação pequena |
| Excesso de notificações/badges | Centro + agrupamento + DND; indicador só quando estado novo; badge só não lido |
| Cores saturadas competindo | Superfície neutra; um acento; semântica com ícone/texto; tipografia/espaço para hierarquia |
| Ícones/ilustrações decorativas | Remover ícone sem função; sem ícone repetido em toda linha; ilustração só para explicar |
| Inconsistência de componentes | Biblioteca única + tokens + revisão de consistência + mesmos nomes |
| Menus profundos (3+ níveis) | ≤2 níveis; breadcrumb; busca/paleta; agrupar por tarefa do usuário |
| Formulário gigante | Seções + disclosure + colunas + avançado recolhido; `<8` obrigatórios → diálogo |
| Filtros escondidos/sem estado | Barra visível + resumo + chips ativos; conteúdo fiel ao filtro |
| Tabela com 25 colunas "porque existem" | Default por importância; ocultar/reordenar; indicar ocultas; variantes |
| Configuração como produto ("usuário vira admin") | Defaults opinativos; settings em 2 níveis; JSON como válvula; migração automática |
| Empty/loading ambíguo | Texto instrutivo; skeleton; progresso com etapa >10 s; distinguir erro de vazio |
| Depender de hover/drag para ação essencial | Ação visível + menu/teclado; drag com alternativa |
| Tooltip como única documentação | Rótulos visíveis + ajuda pesquisável; tooltip complementar |
| Densidade em componente focado (date picker minúsculo) | Densidade só em listas/tabelas/formulários longos; controles focados confortáveis |
| Misturar compacto e confortável | Fator de densidade no app/usuário + tokens; QA nos dois modos |
| Cores de status excessivas/inconsistentes | Uma semântica consistente; ícone + texto; cor só para exceção |
