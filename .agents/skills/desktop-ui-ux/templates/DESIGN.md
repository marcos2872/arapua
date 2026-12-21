# Design System — <nome do app>

<!-- Documento vivo: descreve o sistema real (ou alvo aprovado) em linguagem de decisão.
     Tokens concretos ficam no arquivo de tokens/tema do projeto; aqui ficam papéis e regras. -->

## 1. Direção e princípios

- Tese de design em 1–2 frases:
- 3 princípios que decidem trade-offs:
- Anti-princípios (o que este app não faz):

## 2. Cor e temas

| Papel semântico | Claro | Escuro | Uso permitido |
|---|---|---|---|
| `bg` / `canvas` | | | Fundo base |
| `surface` | | | Painéis/cartões |
| `surface-hover` | | | Hover de superfície |
| `border` | | | Divisor/contorno (≥3:1 quando for única fronteira de controle) |
| `text` | | | Texto principal |
| `text-muted` | | | Texto secundário |
| `accent` | | | Ação primária, foco, seleção |
| `danger` / `warning` / `success` / `info` | | | Status semântico (sempre com ícone/texto) |

- Regras: cor nunca sozinha; contraste texto ≥4,5:1, grande ≥3:1, UI/foco ≥3:1 em ambos os temas;
  acento só em ação primária/seleção/foco; tema do sistema é o default quando o app não tem tema próprio.

## 3. Tipografia

| Papel | Fonte | Tamanho | Peso | Line-height | Uso |
|---|---|---|---|---|---|
| `body` | | | | | Texto padrão de UI |
| `body-strong` | | | | | Ênfase |
| `caption` | | | | | Metadados e ajuda |
| `title` / `heading` | | | | | Títulos de tela/painel |
| `mono` | | | | | Código, dados, atalhos |

- Mínimo de corpo: 12–14 px em UI desktop; nunca informação essencial abaixo de 10–11 px.
- Máximo de 2 famílias (UI + mono); máx. 3 pesos; sem itálico em UI; sentence case (ou guia de voz
  próprio e consistente); truncar com `…` + tooltip com o texto completo.
- Texto corrido: 50–75 caracteres por linha.

## 4. Espaço, layout e elevação

- Grade base: 4 px; passos: 4, 8, 12, 16, 24, 32, 48.
- Alturas: controle pequeno / padrão / grande; linha de lista; barra de título; barra de status.
- Padding de grupo: mais espaço acima de heading que abaixo; proximidade antes de contorno.
- Raios: small / medium / large / pill — mesmos papéis em todo o app.
- Elevação (máx. 3–4 níveis): fundo → superfície → overlay/popover (borda+leve sombra) → modal
  (borda+scrim). Borda ou sombra, não as duas como decoração.

## 5. Movimento

- Feedback (hover/press): 70–150 ms, ease-out.
- Estado/painel/popover: 120–250 ms, ease-out; saída ~0,75× da entrada.
- Overlay/modal: 150–300 ms; nenhuma UI > 400 ms sem motivo.
- Um momento assinatura, no máximo; sem loops decorativos; respeitar "reduzir movimento" do SO/opção.

## 6. Componentes

Para cada componente: anatomia, tokens usados, estados e teclado.

| Componente | Variantes | Estados obrigatórios | Altura/alvo | Teclado |
|---|---|---|---|---|
| Botão | primary / secondary / ghost / danger | default, hover, focus-visible, active, disabled, loading | ≥28–32 px (hit ≥24 px) | Enter/Space |
| Campo | text / select / search / editor | default, hover, focus, filled, disabled, read-only, error | | Tab, setas, Esc |
| Checkbox/switch | | default, hover, focus, checked, mixed, disabled, error | | Space |
| Lista/árvore | | default, hover, selected, focused, disabled, loading, empty | | setas, Home/End, Enter |
| Aba | | default, hover, selected, focused, disabled, badge | | Ctrl+Tab/Ctrl+PageUp/Down |
| Menu/contexto | | default, hover, focus, disabled, checked, destructive | | setas, Esc, Shift+F10 |
| Tooltip | | | | aparece em hover e foco, Esc dispensa |
| Toast | | info/success/warning/error, com ação/undo | | alcançável por teclado |
| Diálogo | | aberto/fechando, erro, loading | | foco preso, Esc, Enter seguro |
| Paleta | | vazio, resultados, sem resultado, item desabilitado com motivo | | setas, Enter, Esc |

## 7. Padrões

- **Janela e shell:** barra de título, controles de janela por SO, área arrastável, toolbar, sidebar,
  painel principal, inspetor, barra de status, splitters.
- **Navegação:** sidebar ≤2 níveis; abas para conteúdo; paleta de comandos; busca global; menus.
- **Overlays:** um por vez; foco preso; Esc fecha; clique fora conforme risco; foco retorna ao gatilho.
- **Notificações:** indicador para estado de elemento; validação para erro de entrada; notificação
  para evento de sistema; nada de popup para rotina; DND/silenciar.
- **Vazio / carregando / erro:** textos e ações próprios para cada estado; erro persistente e acionável.
- **Settings:** UI simples + arquivo/JSON/CLI avançado como válvula; defaults fortes; reset.
- **Destrutivo:** undo quando reversível; confirmação com verbo específico e default seguro quando não.

## 8. Acessibilidade

- Alvo: WCAG 2.2 AA; foco visível 2 px/3:1; alvos ≥24×24 (28–32 confortável); fluxo principal 100% teclado.
- API de acessibilidade nativa (AT-SPI2 / UIA / NSAccessibility) com nome, papel, estado e ação.
- Suporta texto 200%, DPI 125–200%, reduzir movimento, alto contraste, daltonismo, RTL/pseudolocale.

## 9. Do's e Don'ts

- **Faça:**
- **Não faça:**

## 10. Dívida e exceções conhecidas

| Item | Onde | Motivo | Plano / gatilho para resolver |
|---|---|---|---|
| | | | |
