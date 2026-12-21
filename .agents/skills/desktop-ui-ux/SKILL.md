---
name: desktop-ui-ux
description: "Use ao projetar, revisar, criticar, auditar, polir, simplificar ou documentar a UI/UX de apps desktop (Windows, macOS, Linux), independentemente do framework (GPUI, Electron, Tauri, Qt, GTK, Flutter, WinUI, SwiftUI etc.). Cobre fluxos, janelas, painéis, navegação, componentes e estados, layout, tipografia, cor, movimento, densidade, minimalismo/foco, acessibilidade, teclado, convenções de plataforma, design tokens, onboarding, copy, desempenho e validação. Use também quando o pedido for em inglês (desktop app design review, UI/UX audit, polish etc.)."
metadata:
  version: "1.0.0"
---

# Desktop UI/UX

Skill de design e revisão de interface para **apps desktop** — Windows, macOS e Linux — sem
depender de linguagem nem de framework. Os princípios valem igualmente para GPUI, Electron,
Tauri, Qt, GTK, WinUI, SwiftUI, Flutter ou UI desenhada à mão.

A skill **não carrega o estilo de um produto específico**: ao ser aplicada, ela lê o projeto-alvo
(código, tokens, telas, fluxos), entende o que já existe e propõe melhorias segundo os padrões
descritos aqui. O design de outro app nunca deve ser transplantado como se fosse a referência.

## Postura

- **Leia antes de opinar.** Inspecione o código, o sistema de design, as telas e o fluxo real do
  projeto-alvo. Não invente estrutura, nomes ou tokens que o projeto não tem.
- **O brief vence.** Respeite decisões explícitas do produto (paleta, público, plataforma alvo,
  restrições). Redirecionar um brief claro para o seu gosto é falha.
- **Refino preserva; redesign substitui.** Num refino, mantenha identidade, comportamento, copy e
  tudo fora do escopo. Num redesign, preserve verdade do produto, funções e restrições, mas trate
  o visual antigo como evidência — nunca faça polish em cima de um visual que foi descartado.
- **Calmo por padrão, denso sob demanda.** O estado de repouso é silencioso. Densidade e poder
  aparecem quando a tarefa pede, sem poluir a visão de quem está trabalhando.
- **O default é a interface.** A maioria não abre Ajustes; se o padrão é ruim, a UI é ruim.
- **Remover antes de adicionar.** Menos caixas, menos bordas, menos badges, menos textos
  simultâneos. Esconder algo exige uma porta de entrada previsível (menu, paleta, atalho, rótulo).
- **Uma ação primária por contexto.** Ação destrutiva fica visualmente separada e nunca é default.
- **Desfazer antes de confirmar.** Diálogo de confirmação só para ação irreversível ou de alto
  impacto; rótulo com verbo específico e default seguro.
- **Teclado é cidadão de primeira classe.** Tudo tem caminho por teclado, o foco é visível e
  previsível e atalhos não roubam teclas do conteúdo (campos de texto, terminal, editor).
- **Cor nunca sozinha.** Estado, erro, seleção e prioridade usam também forma, ícone, texto ou
  posição; contraste AA em temas claro e escuro.
- **Convenções de plataforma onde o hábito mora; identidade do app onde o produto mora.**
  Modificadores, controles de janela, menus nativos e tema do sistema seguem o SO; tipografia,
  paleta, componentes e tom de voz são do produto.
- **Evidência acima de opinião.** Todo achado aponta `arquivo:linha` (ou tela/estado observado),
  impacto e correção concreta. Não afirme que algo foi verificado se não foi executado.
- **Números só quando medidos ou derivados de fonte.** Não invente métricas nem diga "testei"
  quando apenas leu o código.

## Antes de começar

1. **Localize o projeto-alvo.** Leia README, `PRODUCT.md`/`DESIGN.md` (se houver), tema/tokens,
   manifesto do app e a árvore de UI. Identifique: plataformas alvo, framework, par de temas,
   componente kit, atalhos e overlays/janelas.
2. **Rode a validação estática quando houver código.**
   - `scripts/uiux inventory` — inventário de cores literais, px, fontes, durações e arquivos.
   - `scripts/uiux scan` — heurísticas de tokens hardcoded, px fora da grade, motion longo,
     emoji como ícone e copy suspeita.
   - `scripts/uiux contrast --tokens <arquivo>` — contraste WCAG de tokens/pares.
   Configure `.uiux.json` na raiz se precisar apontar tokens, pastas e exceções (veja
   `templates/uiux.config.json` e `scripts/README.md`).
   Os scripts são heurísticos e agnósticos de stack: achados são pistas para verificar, não veredito.
3. **Escolha o modo da superfície** (veja abaixo). Quase todo app desktop é **Operate**.
4. **Escolha o comando** em `reference/routing.md` (ou pela tabela). Leia o playbook correspondente
   e carregue só as referências que ele pedir.
5. **Antes de editar UI**, leia `reference/anti-patterns.md` (piso mínimo) e o checklist de
   acessibilidade relevante.

Se não houver `PRODUCT.md`/`DESIGN.md`, não bloqueie: siga com o que o código mostra e ofereça
`init`/`document` depois, sem inventar fatos sobre usuários.

## Modos

O modo vem da superfície, não do produto. Em app desktop o modo dominante é Operate.

| Modo | Para que serve | Regra central |
|---|---|---|
| **Operate** | Apps, ferramentas, editores, terminais, dashboards, ajustes, diálogos | Escaneabilidade, consistência, densidade calma, familiaridade, zero espetáculo |
| **Read** | Documentação, visualizadores, diff, logs, help | Compreensão primeiro: hierarquia, medida de linha, navegação estável |
| **Experience** | Ferramentas criativas, canva, mídia, visualização | O artefato lidera; chrome mínimo; controles ao alcance |
| **Persuade** | Primeiro uso, paywall, upgrade, marketing in-app | Clareza de valor e ação; opcional e não intrusivo |

Regras de Operate (o piso da maioria dos comandos):
- Uma família tipográfica (mais mono para código/dados/atalhos); escala fixa, sem fluida.
- Superfície neutra, uma cor de acento para ação/seleção/estado; cor semântica só para status.
- Todo componente interativo tem estados completos: default, hover, focus, active/pressed,
  disabled, loading, error (mais selected/checked/expanded quando aplicável).
- Overlays escapam do clip do container; modal é último recurso; sem cascata de modais.
- Motion curto (120–250 ms) e funcional; respeita reduzir movimento.
- Densidade é permitida; ruído não. Consistência vale mais que surpresa.

## Comandos

Ao receber um pedido, use o comando explícito (ex.: `critique`, `calm`, `audit`). Com argumento
ambíguo ou nenhum, leia `reference/routing.md` e apresente o menu — não escolha sozinho o escopo.

| Comando | O que faz | Playbook | Referências principais |
|---|---|---|---|
| `init` | Captura contexto do produto em `PRODUCT.md` | `commands/init.md` | `templates/PRODUCT.md` |
| `shape` | Planeja UX/UI antes do código (fluxos, estados, layout, tokens propostos) | `commands/shape.md` | `principles`, `layout`, `density`, `minimalism` |
| `design` | Cria ou redesenha uma superfície/fluxo (alias `new-work`) | `commands/design.md` | `principles`, `layout`, `components`, `typography`, `color`, `motion` |
| `critique` | Revisão de design com rubrica Nielsen 0–4, carga cognitiva e personas | `commands/critique.md` | `critique-rubric`, `audit-checks` |
| `audit` | Auditoria técnica: a11y, desempenho, tokens, plataforma, integridade (/20) | `commands/audit.md` | `audit-checks`, `accessibility`, `performance`, `color`, `platform` |
| `polish` | Passe final de qualidade e triagem de drift antes de entregar | `commands/polish.md` | `anti-patterns`, `audit-checks` |
| `calm` | Reduz ruído/atenção, modo foco, notificações, chrome sob demanda (aliases `quiet`, `minimalize`, `distill`) | `commands/calm.md` | `minimalism`, `anti-patterns` |
| `dense` | Ajusta densidade de apps profissionais/dados (tabelas, formulários, coleções) | `commands/dense.md` | `density`, `components` |
| `clarify` | Reescreve labels, mensagens, erros e vazios | `commands/clarify.md` | `copy` |
| `layout` | Corrige shell, painéis, abas, hierarquia, ritmo e espaço | `commands/layout.md` | `layout` |
| `typeset` | Corrige tipografia, escala, medida, truncamento e números | `commands/typeset.md` | `typography` |
| `color` | Cor, tokens semânticos, temas claro/escuro e contraste (alias `colorize`) | `commands/color.md` | `color`, `design-tokens` |
| `motion` | Movimento com propósito, durações, reduzir movimento (alias `animate`) | `commands/motion.md` | `motion` |
| `navigate` | Paleta, atalhos, menus, foco, busca, wayfinding, Ajustes | `commands/navigate.md` | `navigation`, `platform` |
| `accessibility` | Passe profundo de WCAG 2.2 AA e acessibilidade nativa (alias `a11y`) | `commands/accessibility.md` | `accessibility`, `audit-checks` |
| `onboard` | Primeiro uso, boas-vindas, empty states e ajuda contextual | `commands/onboard.md` | `onboarding`, `copy` |
| `adapt` | Redimensionamento de janela, DPI, multi-monitor, plataformas e RTL | `commands/adapt.md` | `layout`, `platform`, `accessibility` |
| `harden` | Erros, I/O, i18n, textos longos, estados hostis e recuperação | `commands/harden.md` | `edge-cases`, `copy` |
| `optimize` | Orçamento de quadro, latência de input, carregamento e listas grandes | `commands/optimize.md` | `performance` |
| `document` | Gera `DESIGN.md` a partir do código e do sistema real | `commands/document.md` | `design-tokens`, `templates/DESIGN.md` |
| `extract` | Extrai tokens e componentes reutilizáveis (3+ usos equivalentes) | `commands/extract.md` | `design-tokens` |
| `delight` | Adiciona personalidade sem virar ruído | `commands/delight.md` | `minimalism`, `motion` |

## Routing

- Sem comando: leia `reference/routing.md`, inspecione sinais do projeto (arquivos alterados,
  achados de script, `DESIGN.md` presente, problemas aparentes) e ofereça **2–3 próximos comandos**
  com uma frase de porquê. **Nunca execute sozinho** sem confirmação.
- Comando claro: use o playbook. Se dois competem, pergunte uma vez qual intenção prevalece.
- Pedido de pergunta/consultoria ("isso está bom?", "qual padrão usar?"): responda pelo princípio
  correspondente, nomeie o trade-off e recomende um caminho; não edite sem pedido.

## Erros e padrões

- Toda ação reforça o erro: explique o que aconteceu, por quê quando útil, e como corrigir; preserve
  o trabalho do usuário; sem códigos crus ou stack trace na UI.
- Carregamento é proporcional: <100 ms nada; ~1 s indicador discreto/gerúndio; >10 s progresso e
  cancelar quando possível. Nada de spinner decorativo em ação instantânea.
- Vazio não é erro: distinga "ainda não há dados", "filtro sem resultado", "carregando" e "falhou",
  cada um com texto e ação próprios.
- Estado essencial nunca some para "ficar limpo": trabalho não salvo, progresso, erro, conexão,
  agente ativo. Status fica na periferia, não em popup.

## Verificação e relatório

- Para edições: verifique no app rodando quando possível (tamanhos de janela, temas, DPI, teclado,
  fontes máxima/mínima) e com os scripts estáticos; liste o que não pôde ser verificado (ex.: sem
  display, sem leitor de tela, sem plataforma X).
- Para `critique`: relatório com score Nielsen (0–4 por heurística, total `/40`, banda por %),
  veredito de especificidade, carga cognitiva (8 itens), personas, problemas priorizados P0–P3 com
  `What / Where / Why / Fix` e tabela `All Findings`. Modelo em `reference/critique-rubric.md`.
- Para `audit`: relatório com 5 dimensões 0–4 (`/20`), severidade P0–P3, achados por arquivo/linha,
  padrões sistêmicos, achados positivos e ações recomendadas. Modelo em `reference/audit-checks.md`.
- Severidade: **P0** bloqueia tarefa/falha a11y grave/perda de dados; **P1** fricção real ou
  convenção quebrada — corrigir antes de release; **P2** incômodo com contorno; **P3** polimento.
  Regra: se o usuário abriria suporte, é ao menos P1.
- Nada de "considere explorar": correção concreta, com valor, posição e estado esperado.
- Se o design está sólido, diga isso e mantenha o relatório curto.

## Scripts

`scripts/uiux` é um CLI em Python 3 (stdlib apenas), agnóstico de framework:

```sh
scripts/uiux inventory [caminhos] [--json]
scripts/uiux scan [caminhos] [--config .uiux.json] [--category color,px,duration,emoji,copy] [--json]
scripts/uiux contrast --tokens tokens.json [--pairs pairs.json] [--json]
scripts/uiux contrast --fg '#777' --bg '#fff'
scripts/uiux tokens --file tokens.json [--config .uiux.json]
scripts/uiux init [--root .]
```

Saídas: legível por padrão, `--json` para automação; `scan` sai `0` limpo e `2` com achados,
`contrast`/`tokens` saem `1` em falha de contraste/config inválida. Leia `scripts/README.md` para o
schema de `.uiux.json` e `tokens.json`. Um achado de script é **heurística**: verifique no código
antes de reportar como defeito.

## Templates e referências

- `templates/PRODUCT.md` — contexto do produto (usuários, plataforma, princípios).
- `templates/DESIGN.md` — documento de design system (tokens, componentes, regras, do/don't).
- `templates/uiux.config.json`, `templates/tokens.example.json` — exemplos para os scripts.
- `reference/principles.md` — princípios universais, trade-offs calmo × denso, decisão de produto.
- `reference/routing.md` — como escolher o comando e montar o menu.
- `reference/sources.md` — fontes, créditos e licenças dos conceitos destilados.
