# Cor, temas e contraste

Cor é sistema, não decoração. Base neutra + 1 acento para ação/seleção/foco + cores semânticas
para status, com contraste verificado nos dois temas e sem cor como único portador de sentido.

## 1. Papéis semânticos (tokens)

Nomeie por intenção, nunca por tom (`bg`, `surface`, `surface-hover`, `border`, `text`,
`text-muted`, `text-disabled`, `accent`, `on-accent`, `accent-hover`, `focus-ring`, `selection`,
`danger`, `warning`, `success`, `info`, `scrim`, `overlay`). Componentes usam o papel; o valor
muda por tema.

- **Superfícies (elevação):** fundo → superfície → superfície elevada/popover → modal (com scrim).
  No claro, elevação pode ser branco + borda/leve sombra; no escuro, superfícies mais claras +
  borda sutil (evite sombra pesada que some no escuro). Máx. 3–4 níveis.
- **Texto:** principal, secundário/muted, desabilitado, texto sobre acento (`on-accent`), link.
  Nunca use cinza puro como atalho de contraste: tintar neutros com a matiz da superfície ajuda.
- **Acento:** 1 cor (talvez 1 secundária) para ação primária, seleção, foco e item ativo.
  Não use acento em decoração, ícones decorativos, títulos inteiros ou fundos grandes.
- **Semânticas:** `danger` (erro/destrutivo), `warning` (atenção), `success` (concluído), `info`
  (informativo). Sempre acompanhadas de ícone/texto/forma. Contraste ≥3:1 contra superfície e
  ≥4,5:1 quando usadas como texto.
- **Interação:** `hover` (sutil), `active/pressed` (mais forte), `selected` (realce + indicador),
  `focus` (anel 2 px, ≥3:1 de mudança contra o entorno), `disabled` (dessaturado, ainda legível).
- **Bordas/divisores:** 1 px translúcido/neutro; se a borda for a única fronteira de um controle,
  deve ter ≥3:1 contra a superfície. Prefira espaço + contraste a caixas.

## 2. Contraste — regras e números

| Uso | Mínimo WCAG 2.2 AA |
|---|---|
| Texto normal / placeholder | 4,5:1 |
| Texto grande (≥18 pt ou 14 pt negrito) | 3:1 |
| Ícones, controles de UI, gráficos essenciais | 3:1 |
| Indicador de foco (mudança de contraste) | ≥3:1 |
| Texto desabilitado | isento legalmente, mas mantenha legível (~3:1 desejável) |
| AAA (quando o brief pedir) | 7:1 texto / 4,5:1 grande |

Como medir: luminância relativa sRGB — canal `c ≤ 0,03928 ? c/12,92 : ((c+0,055)/1,055)^2,4`,
`L = 0,2126 R + 0,7152 G + 0,0722 B`; `ratio = (L_claro + 0,05) / (L_escuro + 0,05)`. Não
estime "no olho" nem use contraste de imagem/tema como prova. Use `scripts/uiux contrast`.

- Verifique **todos os pares reais** em **todos os temas e estados**: texto/superfície, muted/
  surface-hover, danger/surface-hover (erros aparecem em hover/focus!), on-accent/accent,
  accent/bg, borda/surface, foco/adjacentes, seleção/texto.
- Alfa: calcule composto sobre o fundo real; nunca deixe texto semitransparente sobre imagem/
  terminal/superfície incerta.
- **Tema claro e escuro são first-class** — desenhe cada um; não inverta o escuro. No escuro,
  evite preto puro e branco puro em blobs grandes (cansa a vista); texte com contraste real.
  Tema do sistema é o default quando o app não tem identidade própria de tema; suporte troca
  imediata sem reiniciar.

## 3. Cor não é o único canal

- Erro/seleção/status/foco/agente/notificação usam também ícone, texto, forma, posição, peso ou
  espessura. Diffs usam `+`/`-`/palavra, não só verde/vermelho.
- Simule protanopia/deuteranopia/tritanopia nas telas críticas; prefira pares com diferença de
  luminância, não só de matiz (azul/laranja em vez de vermelho/verde).
- Não use cor para identificar repositório/aba/item por categoria; se precisar, combine forma/
  inicial/rótulo e mantenha a paleta limitada.

## 4. Tema claro/escuro/alto contraste

- Tokenizar os dois temas no mesmo lugar; nenhuma cor hex/rgb solta em componente (use o script
  `scan` para achar literais; configure exceções para o arquivo de tokens/tema).
- **Alto contraste/Increase Contrast:** variantes/variáveis do sistema; bordas 2 px em superfícies
  transitórias; não confie em sombra/blur; foco ainda mais visível; testar 4 contrast themes do
  Windows, Increase Contrast do macOS e alto contraste do Linux.
- **Reduce Transparency:** fallback opaco quando houver blur/vibrancy.
- **Tema do sistema:** escute a mudança do SO (ou opção claro/escuro/sistema) e redesenhe sem
  flash; imagens/ícones/SVG com cor adaptável (não assets com fundo fixo branco).

## 5. Anti-padrões de cor

- Hex/rgb soltos em componentes; paleta paralela por tela; token "gray-500" usado fora de lugar
  em vez de papel semântico.
- Acento espalhado em decoração, ícones, títulos, fundos; múltiplas cores saturadas competindo
  com o conteúdo; dashboard-itis com cada card de uma cor.
- Texto cinza-claro "minimalista" sobre branco; borda 1 px quase invisível como única fronteira.
- Gradientes/glass/glow decorativos; sombra dura deslocada; sombra + borda simultâneas como
  decoração; contraste calculado só no estado default, falhando em hover/disabled/seleção.
- Vermelho/verde como único diferenciador; erro só por borda vermelha; status só por ponto
  colorido; diffs só por cor.
- Tema escuro invertido grosseiramente do claro (contraste estourado, imagens invertidas).

## 6. Checklist

- [ ] Tokens semânticos únicos; componentes sem literais de cor (fora do arquivo de tokens).
- [ ] Todos os pares texto/fundo, ícones, foco e estados passam AA em claro **e** escuro.
- [ ] Acento restrito a ação/seleção/foco; semânticas com ícone/texto; sem cor como único código.
- [ ] Elevação coerente (≤4 níveis); borda ou sombra, não decoração dupla; scrim de modal legível.
- [ ] Alto contraste e Reduce Transparency têm fallback; tema do sistema/escuro não pisca.
- [ ] Simulação de daltonismo nas telas críticas (erro, status, diff, seleção).
- [ ] `scripts/uiux contrast` roda nos tokens/pares do projeto sem falhas P0.
