# Design tokens, documentação e componentização

Tokens são a fonte única de verdade visual. Documentos de design (`PRODUCT.md`, `DESIGN.md`)
explicam decisões; tokens registram os valores; componentes consomem papéis semânticos.

## 1. Camadas de token

1. **Primitivos:** valores crus (`blue-500`, `space-4`, `radius-2`). Não usados diretamente em
   componentes — servem para montar semânticos.
2. **Semânticos:** intenção no nome, valor muda por tema:
   `bg`, `surface`, `surface-hover`, `border`, `text`, `text-muted`, `text-disabled`, `accent`,
   `on-accent`, `focus-ring`, `selection`, `danger`, `warning`, `success`, `info`, `scrim`,
   `overlay`; tipografia (`body`, `caption`, `title`, `mono`); espaço; raio; motion; dimensões de
   controle.
3. **De componente (opcional):** alias de semântico para uma anatomia específica
   (`button-primary-bg` = `accent`), se ajudarem consistência. Nunca um valor novo paralelo.

Regras:
- Componentes usam só tokens semânticos/de componente; **nenhum hex/rgb/px solto** fora do arquivo
  de tokens/tema (ou de exceções documentadas, como métricas de layout de janela).
- Nome por intenção, não por aparência (`danger`, não `red`; `text-muted`, não `gray-400`).
- Escalas pequenas: grade 4/8 para espaço; ≤6 tamanhos de tipo; ≤4 raios; ≤4 níveis de elevação;
  ≤2 famílias de fonte; 1 acento + semânticas.
- Temas claro/escuro/high-contrast completos, não inversões grosseiras; tema do sistema quando o
  app não tem tema próprio ou como opção padrão.
- Formato: o do toolkit/projeto é preferível. Formatos aceitos pelos scripts: JSON simples
  (`templates/tokens.example.json`) ou DTCG-like (`$value`/`$type`, aliases). Evite formatos
  proprietários sem exportação.

## 2. Documentos de design

- **`PRODUCT.md`** (contexto durável): plataforma, stack, usuários, propósito, posicionamento,
  contexto de uso, capacidades/restrições, compromissos de marca, princípios, acessibilidade,
  evidências. Fatos, não marketing. Rotule inferências.
- **`DESIGN.md`** (sistema real/alvo): direção, cores/papéis, tipografia, espaço/raios/elevação,
  motion, componentes (anatomia+estados), padrões (janela, navegação, overlays, notificações),
  acessibilidade, do's/don'ts, dívida/exceções. Modelo em `templates/DESIGN.md`.
- Design docs não substituem tokens nem código: se divergirem, **o código manda** até o doc ser
  corrigido; `document` atualiza o doc a partir do código real, `doctor`/revisão apontam drift.
- `document` não deve inventar valores: leia tokens/tema/componentes e transcreva o que existe;
  lacunas ficam marcadas como "não definido" ou proposta separada.
- Memória de projeto longa: mantenha decisões e exceções aqui; mudanças visuais relevantes atualizam
  `DESIGN.md` no mesmo trabalho.

## 3. Extração e componentização

- **Critério de extração:** algo é reutilizável quando aparece **≥3 vezes com a mesma intenção**
  e a mesma anatomomia/estados; parecido visualmente com intenções diferentes **não** deve ser
  fundido.
- Antes de extrair: inventarie usos, tokens hardcoded, variantes e estados reais; escolha o nome
  pelo papel; unifique; migre os usos; teste paridade visual; remova código morto.
- Componentes do sistema vivem num lugar só (kit/pasta de componentes) e são documentados no
  `DESIGN.md`. Exceções documentadas no mesmo lugar.
- **Token by intent:** ação destrutiva usa variante danger; primário é único por contexto; texto
  de apoio usa `text-muted`; erro usa `danger`/error com ícone/texto.
- Não crie abstrações prematuras nem componentes-de-um-uso; não generalize demais (um `Button`
  com 15 booleanos vira pior que três componentes claros).

## 4. Tipos de drift e manutenção

Classifique antes de corrigir:

| Drift | Exemplo | Correção |
|---|---|---|
| Token faltando | Componente criou um hex porque não havia token para hover de danger | Crie token semântico, substitua uso, documente |
| One-off | Um botão com raio 10 quando a escala tem 6/8 | Troque pela escala; se for intencional, documente exceção |
| Descompasso conceitual | Duas telas usam nomes/estruturas diferentes para a mesma ação | Decida o padrão (DESIGN/principles), unifique, migre |
| Defeito local | 1 px fora de alinhamento, contraste baixo num par, foco invisível | Corrija localmente; se repete, vire regra/teste |

- Atualização de token/tema: procure todos os usos, atualize o arquivo de tokens/tema, verifique
  contraste (script `contrast`) e regressões visuais (capturas nos dois temas).
- Não "conserte" drift documental como efeito colateral sem pedido: se `DESIGN.md` está
  desatualizado, aponte e ofereça `document`.
- Toda exceção à regra precisa de motivo e gatilho para resolver (dívida rastreável), não vire
  padrão silencioso.

## 5. Scripts e validação

- `scripts/uiux scan`: encontra literais de cor/px fora da grade, durações longas, fontes,
  emojis, copy suspeita. Configure `.uiux.json` com `tokens`, `sourceDirs`, `ignore`,
  `scan.ignoreFiles` (arquivo de tokens/tema e testes) e `contrastPairs`.
- `scripts/uiux contrast --tokens tokens.json`: calcula contraste WCAG dos pares configurados
  (inclua estados como `surface-hover`, `on-accent`, `danger` sobre superfície, foco).
- `scripts/uiux tokens --file tokens.json`: valida formato, lista cores, checa grade de espaço e
  alvos mínimos óbvios.
- `scripts/uiux inventory`: resumo para a fase de leitura do código (cores literais, valores,
  famílias, durações, arquivos) — útil antes de documentar/extrair.
- Scripts são heurísticos: achado é candidato; confirme no código antes de reportar.

## 6. Checklist

- [ ] Tokens em camadas (primitivo→semântico→componente) num lugar só; nenhum literal em componente
      (ou exceções configuradas e documentadas).
- [ ] Nomes semânticos; escalas pequenas; tema claro/escuro ambos completos.
- [ ] Pares de contraste verificados por tema/estado; zero falha P0.
- [ ] `PRODUCT.md` e `DESIGN.md` existem ou foram propostos; `DESIGN.md` reflete o código real.
- [ ] Componentes extraídos só com 3+ usos equivalentes; usos migrados; código morto removido.
- [ ] Drift classificado e documentado; exceções têm motivo e plano.
- [ ] `scripts/uiux scan`/`contrast`/`tokens` rodados no fim e sem achados críticos não tratados.
