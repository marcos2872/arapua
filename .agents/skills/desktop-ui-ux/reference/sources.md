# Fontes, créditos e licenças

Esta skill é uma síntese original, em pt-BR, de princípios públicos de design de interfaces
desktop e de metodologias de revisão. Não é afiliada às empresas/projetos citados e não reproduz
textos longos de fontes protegidas: os conceitos foram parafraseados, combinados e traduzidos para
contexto desktop/framework-agnóstico.

## Diretrizes de plataforma

- **GNOME Human Interface Guidelines** — https://developer.gnome.org/hig/ (principles, guidelines,
  patterns/nav, feedback, controls, reference/keyboard, accessibility).
- **Microsoft Windows / Fluent Design** — https://learn.microsoft.com/en-us/windows/apps/design/
  (design principles, layout, navigation, title bar, commanding, color, materials, typography,
  motion, usability, accessibility).
- **Apple Human Interface Guidelines / macOS** — https://developer.apple.com/design/human-interface-guidelines/
  (designing for macOS, windows, toolbars, sidebars, menus, notifications, accessibility, materials,
  typography, motion).
- **Material Design 3** — https://m3.material.io/ (desktop adaptation, density, accessibility).
- **IBM Carbon Design System** — https://carbondesignsystem.com/ (spacing, hierarchy, productive vs
  expressive motion).
- **GitHub Primer** — https://primer.style/ (layout, hierarchy, content width).
- **SAP Fiori Design Guidelines** — https://experience.sap.com/fiori-design-web/ (content density,
  list report/object page, progressive disclosure, forms, action placement).
- **Salesforce Lightning Design System** — https://www.lightningdesignsystem.com/ (display density,
  clarity/efficiency/consistency).

## Usabilidade, psicologia e design

- **Jakob Nielsen / Nielsen Norman Group** — 10 Usability Heuristics:
  https://www.nngroup.com/articles/ten-usability-heuristics/ ; Progressive Disclosure:
  https://www.nngroup.com/articles/progressive-disclosure/ ; Recognition vs. Recall:
  https://www.nngroup.com/articles/recognition-and-recall/ ; Indicators, Validations, and
  Notifications: https://www.nngroup.com/articles/indicators-validations-notifications/ ;
  Zen Mode: https://www.nngroup.com/articles/zen-mode/ ; Modal & Nonmodal Dialogs:
  https://www.nngroup.com/articles/modal-nonmodal-dialog/ ; Wizards:
  https://www.nngroup.com/articles/wizards/ ; Data Tables; Error Prevention; Accelerators.
  Conceitos parafraseados; o texto das heurísticas é © Jakob Nielsen / NN/g — crédito obrigatório
  mantido, sem cópia.
- **WCAG 2.2** — W3C, https://www.w3.org/TR/WCAG22/ e
  https://www.w3.org/WAI/WCAG22/Understanding/ (critérios citados por número: 1.4.1, 1.4.4, 1.4.5,
  1.4.10, 1.4.11, 1.4.12, 1.4.13, 2.1.1, 2.1.2, 2.1.4, 2.2.1, 2.2.2, 2.3.1, 2.3.3, 2.4.3, 2.4.7,
  2.4.11, 2.5.2, 2.5.7, 2.5.8, 3.2.x, 3.3.1–3.3.8, 4.1.2, 4.1.3).
- **APIs de acessibilidade desktop** — AT-SPI2 (Linux/ATK), Microsoft UI Automation (UIA),
  NSAccessibility (Apple); documentação oficial das plataformas e ferramentas Accerciser,
  Accessibility Insights, Accessibility Inspector.
- **Laws of UX** — https://lawsofux.com/ (Fitts, Hick, Jakob, Miller, Tesler, Doherty, etc.).
- **Refactoring UI** — Adam Wathan & Steve Schoger (princípios de hierarquia, espaçamento, contraste,
  hierarquia sem caixas; livro comercial — apenas princípios reescritos, sem cópia).
- **Calm Technology** — Amber Case, princípios em https://calmtech.com/ e livro *Calm Technology*.
- **W3C Design Tokens Community Group** — draft do formato DTCG (vocabulário `$value`/`$type`,
  aliases; é rascunho, não norma final).
- **DTCG / design tokens** — conceitos de tokens primitivos/semânticos/de componente.

## Apps e ferramentas estudados

- **Zed** — blog e documentação (painel system/documentação de UI, IA fora da cara do usuário,
  settings, keymap, tema): https://zed.dev/blog ; https://zed.dev/docs
- **Visual Studio Code** — UX Guidelines: https://code.visualstudio.com/api/ux-guidelines/overview
  e interface do usuário: https://code.visualstudio.com/docs/getstarted/userinterface
- **Raycast** — https://www.raycast.com/ ; documentação de extensões: https://developers.raycast.com/
- **Linear** — Linear Method: https://linear.app/method
- **Ghostty** — documentação e configuração: https://ghostty.org/docs
- **Warp** — documentação: https://docs.warp.dev/
- **JetBrains New UI**, **Sublime Text**, **iTerm2**, **kitty**, **WezTerm**, **Alacritty**,
  **iA Writer**, **Bear**, **Things 3**, **Typora**, **Obsidian**, **Superhuman** — observações de
  padrões públicos de interface (docs/sites/posts), usadas como referência de comportamento.

## Skills e metodologias de revisão

- **impeccable** (Apache-2.0, presente no repositório como skill vendorizada):
  https://github.com/pbakaus/impeccable — ideias adaptadas: modos por superfície, rubrica Nielsen
  0–4, carga cognitiva ≤4, personas, severidade P0–P3, craft-floor, critique/audit/polish,
  evidência × opinião.
- **Anthropic frontend-design / skills** — https://github.com/anthropics/skills (Apache-2.0):
  processo plano→revisão→código, evitar tells de UI genérica, copy consistente.
- **Vercel Web Interface Guidelines** — https://github.com/vercel-labs/web-interface-guidelines :
  formato de regra binária e relatório `arquivo:linha` + fix.
- **Apple Design Skill** (`dickwu/apple-design-skill`, MIT) — lentes em ordem, números fixos,
  severidade, citação de fonte.
- **ux-ui-agent-skills** (`plugin87`, MIT) — gates executáveis, "não afirme número sem medir",
  estados por interativo, token by intent.
- **designer-skills** (`Owl-Listener`, MIT) — taxonomia skill/comando, recortes de crítica.
- **ux-designer-skill** (`szilu`, MIT) — formato Blocker/Major/Minor, decision trees.
- **better-design** (`Moddingflow`, MIT) — Inspect→Define→Choose→Build→Verify→Report,
  evidência × plano.
- **awesome-design-skills** (`bergside`, MIT) — SKILL.md + DESIGN.md com quality gates.
- **Web Content Accessibility / WAI-ARIA Authoring Practices** — padrões de teclado e interação
  (adaptados a controles nativos desktop).

## Notas de licença

- Textos de HIG da Apple, NN/g, Refactoring UI e outros materiais proprietários **não** foram
  copiados; apenas princípios foram parafraseados com atribuição. Não reproduza trechos longos
  dessas fontes em relatórios/derivados.
- Conteúdo derivado de impeccable mantém a atribuição Apache-2.0; MIT/Apache de skills públicas
  permitem reutilização de ideias mantendo crédito.
- Normas W3C (WCAG) podem ser citadas por número de critério com link.
