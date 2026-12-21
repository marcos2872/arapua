# Routing — escolher o comando certo

Use quando o pedido não nomeia um comando, ou quando dois comandos parecem caber.
**Não execute nada antes de confirmar** se o pedido era só uma pergunta/menu.

## 1. Leia os sinais do projeto

Antes de recomendar, olhe (sem modificar nada):

- arquivos de UI alterados recentemente e o escopo do pedido;
- existe `PRODUCT.md`? `DESIGN.md`? tokens/tema central? kit de componentes?
- resultado de `scripts/uiux inventory` / `scan` e de `contrast` (quando houver tokens);
- problemas visíveis no código/screenshots: hex solto, estados faltando, foco, contraste, texto
  pequeno, tela lotada, ações escondidas, notificações intrusivas, janela sem mínimo, etc.;
- se há rodada anterior de `critique`/`audit` (relatório salvo no repositório) e o que ficou aberto.

## 2. Menu por intenção

Com nenhum argumento, apresente um menu curto (agrupado por intenção) com **2–3 comandos
recomendados primeiro** e uma frase de motivo. Nunca escolha o escopo sozinho nem rode um comando
sem confirmação.

| O usuário quer… | Comando primário | Comandos de apoio |
|---|---|---|
| Registrar contexto do produto (usuários, plataforma, princípios) | `init` | — (`init` grava `PRODUCT.md`) |
| Planejar uma tela/fluxo novo antes de codar | `shape` | `design`, `dense`, `calm` |
| Criar ou redesenhar uma superfície | `design` | `layout`, `typeset`, `color`, `motion` |
| Saber se a UI está boa (nota + problemas) | `critique` | `clarify`, `calm`, `dense`, `layout`, `typeset`, `color`, `motion` |
| Auditoria técnica (a11y, performance, tokens, plataforma) | `audit` | `accessibility`, `optimize`, `color`, `adapt` |
| Passe final antes de entregar | `polish` | `critique`, `audit` |
| "Está poluído / barulhento / distraindo" | `calm` | `layout`, `clarify`, `motion` |
| "Muita coisa / difícil achar / dados densos" | `dense` | `layout`, `navigate`, `clarify` |
| Textos, rótulos, erros e vazios ruins | `clarify` | `reference/copy.md`, `onboard` |
| Layout, painéis, abas, hierarquia, espaço | `layout` | `adapt`, `dense`, `calm` |
| Tipografia, escala, truncamento | `typeset` | `layout`, `color` |
| Cor, tema claro/escuro, contraste, tokens | `color` | `audit`, `document` |
| Animação/transição | `motion` | `optimize` |
| Teclado, paleta, menus, foco, Ajustes, busca | `navigate` | `accessibility`, `platform` |
| Acessibilidade profunda | `accessibility` | `audit`, `hardening` → `harden` |
| Primeiro uso, empty state, ajuda | `onboard` | `clarify`, `calm` |
| Janela pequena/grande, DPI, multi-monitor, outra plataforma | `adapt` | `layout`, `platform` |
| Casos extremos, erros, i18n, perda de dados | `harden` | `edge-cases` (referência), `optimize` |
| Lentidão, travamento, quadros, listas grandes | `optimize` | `performance` |
| Documentar o design system atual | `document` | `extract`, `design-tokens` |
| Extrair tokens/componentes repetidos | `extract` | `document`, `color` |
| "Está sem graça / sem personalidade" | `delight` | `motion`, `typeset` |
| "Qual padrão usar? Isso está certo?" | Responder direto | Citar `principles`, `platform`, `critique-rubric` |

## 3. Fluxos comuns

- **Superfície nova:** `init` (se não houver PRODUCT) → `shape` → `design` → `critique` →
  `audit` → `polish`.
- **UI existente pouco consistente:** `audit` (inventário) → `document` (se não houver DESIGN) →
  `polish`/`calm`/`dense` conforme o problema → `critique` para reavaliar.
- **Antes de release:** `audit` + `critique` → corrigir P0/P1 → `polish` → repetir `audit`/`critique`
  no escopo corrigido.
- **Dúvida de trade-off:** responder com o princípio, o custo e a recomendação; oferecer o comando
  de execução só depois.

## 4. Quando dois comandos competem

Pergunte **uma vez**, com duas opções e a consequência de cada uma. Exemplos:

- `design` vs `polish`: é mudança de identidade/estrutura (design) ou refino mantendo o que existe
  (polish)?
- `calm` vs `dense`: o objetivo é remover ruído (calm) ou acomodar mais informação mantendo calma
  (dense)?
- `audit` vs `critique`: nota/verificação técnica (audit) ou avaliação de experiência e hierarquia
  (critique)? Na dúvida, `critique` primeiro se a pergunta é "está bom para o usuário?"; `audit`
  primeiro se a pergunta é "está conforme/robusto?".

## 5. Consultoria sem edição

Para perguntas conceituais, não carregue playbook de execução: responda em 2–4 parágrafos com o
princípio aplicável (citando a referência), o trade-off principal e uma recomendação acionável.
Pergunte se o usuário quer que o comando seja executado.
