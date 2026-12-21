# Tipografia e ícones

Tipografia carrega hierarquia, ritmo e legibilidade. Em app desktop de trabalho, contenção e
consistência valem mais que expressividade: poucas famílias, escala curta, pesos claros.

## 1. Sistema

- **Famílias:** no máximo 2 — uma sans de UI (preferir a do sistema ou uma única consistente) e
  uma mono para código, dados, caminhos, atalhos e colunas numéricas. Fontes decorativas não
  entram na UI; display/expressiva só se o brief pedir e só em pontos de identidade.
- **Escala:** nomeada por papel, não por pixel solto: `caption` (11–12), `body` (13–14),
  `body-strong`, `title`/`heading` (16–20), `display` (24–32; raro em desktop). Razão ~1.125–1.2;
  no máximo 5–6 tamanhos em uso. Sem escala fluida (vw/vh) em app desktop.
- **Pesos:** 2–3 no máximo (400 regular, 500 medium, 600 semibold). Evite <400 em 11–12 px e
  itálico em UI (reserve itálico a citações/ênfase em conteúdo). Nunca use ALL CAPS em textos de
  UI; quando um rótulo curto precisar de caixa alta, aplique tracking positivo.
- **Tamanhos mínimos:** informação essencial ≥11 px; ideal 12–14 px para corpo de UI; mínimo
  absoluto ~10 px só em metadado não essencial. Nunca texto essencial em 9 px.
- **Line-height:** corpo 1,35–1,5; UI densa 1,2–1,35; títulos 1,15–1,3. Ajuste inverso à largura:
  linhas longas pedem mais entrelinha; títulos grandes menos.
- **Medida:** texto corrido 50–75 caracteres por linha (ideal ~65ch); laudos/docs com largura
  máxima; formulários/ajustes com coluna confortável, não a janela inteira.
- **Alinhamento:** esquerda para texto (LTR; espelhar em RTL); evitar justificado; números em
  colunas/tabelas com `tabular-nums`/largura fixa; alinhamento óptico de ícones com a 1ª linha.

## 2. Hierarquia

- Use **tamanho + peso + contraste + espaço** em conjunto; não dependa só de cor.
- Máximo ~3 níveis visuais por tela (ex.: título de tela, seção, corpo/apoio); 4+ níveis
  competindo = ruído.
- Título de painel/seção claro e curto; subtítulo/descrição em `text-muted` com contraste AA
  (não cinza claro "minimalista" ilegível).
- Mais espaço **acima** de um título que abaixo dele (proximidade).
- Labels de campo e botões: 12–14 px, medium/semibold quando precisam de destaque; não deixe
  botão/aba em peso regular fraco demais.

## 3. Texto em interface

- **Truncamento:** use `…` (U+2026) no fim, com tooltip/valor completo por foco ou hover; só trunque
  onde é aceitável (título de aba, caminho, nome em lista). Texto essencial (erro, ajuda, ação)
  quebra linha ou cresce em altura, não corta.
- **Quebra:** títulos curtos equilibrados (`balance` quando houver); parágrafos com quebra natural;
  evite palavras órfãs em botões/abas (rótulo curto).
- **Campos:** placeholder é exemplo/dica, nunca label; texto digitado com contraste normal;
  seleção visível; cursor adequado (I-beam em texto, seta em controles).
- **Números:** tabulares em tabelas, contadores e tempo; unidades consistentes; formatos locais
  (separador decimal, milhar, data) via locale; nunca hardcodar formato.
- **Código/atalhos:** mono para trechos de código, comandos, teclas (`Ctrl+Alt+P`), caminhos e
  dicas técnicas; não use mono como "fantasia técnica" em textos normais.
- **Copy:** sentence case em frases e descrições; títulos de menu seguem o guia do app (escolha um
  e mantenha); evite pontuação em rótulos de botão; elipse `…` em ação que abre outro passo.
  Mais em `reference/copy.md`.

## 4. Acessibilidade tipográfica

- Contraste: texto normal ≥4,5:1; texto grande (≥18 pt equivalente ou 14 pt negrito) ≥3:1; ambos
  os temas; placeholder e texto desabilitado também precisam ser legíveis.
- Suportar **200% de texto/zoom** sem sobreposição/corte: alturas de controle acomodam texto maior
  ou crescem; não use altura fixa em chip/botão/linha com texto que pode crescer.
- Não use imagem de texto; textos de UI vêm de strings localizáveis; suporte comprimento
  +30–40% (pseudolocale/alemão) sem cortar ação.
- Fallback para scripts não latinos/CJK/emoji; altura de linha adequada a CJK/árabe.
- Foco e seleção não podem depender só de mudança de cor; sublinhado/contorno em links.

## 5. Ícones

- Conjunto único com grade/traço consistente (16 px listas/barras, 20–24 px ações principais);
  traço 1,5–2 px; alinhamento óptico.
- Só-ícone = tooltip obrigatório + nome acessível (`aria-label`/propriedade de a11y); ícone
  decorativo é ignorado por AT.
- Nunca use emoji ou glifo Unicode como ícone de UI; não misture bibliotecas de ícones.
- Ícone não substitui texto quando a ação é ambígua ou destrutiva; ícone acompanha estado
  (check, alerta, progresso) mas não é o único sinal.
- Ícone ativo/erro/selecionado recebe cor de estado junto de texto/forma; não pinte ícones
  decorativos em cores diferentes sem significado.

## 6. Anti-padrões

- 4+ famílias, 8+ tamanhos, pesos extremos, itálico em botões, ALL CAPS em excesso.
- Texto 10 px essencial, cinza claro sobre branco, texto sobre gradiente/imagem sem scrim.
- Parágrafos com 120+ caracteres por linha, centralização de texto longo, justify.
- Truncar erro/ajuda em `...` sem acesso ao texto completo; placeholder como único rótulo.
- Números sem alinhamento em tabela; largura variável causando "dança" em atualização.
- Emoji/glyph no lugar de ícone; mono decorativo; tracking muito apertado (< −0,04em).

## 7. Checklist

- [ ] ≤2 famílias, ≤6 tamanhos, ≤3 pesos; todos vêm de tokens/constantes, não de valores soltos.
- [ ] Corpo 12–14 px; nenhum texto essencial <11 px; contraste AA nos dois temas.
- [ ] Hierarquia visível no squint test; no máximo 3 níveis competindo.
- [ ] Medida 50–75ch em texto corrido; títulos curtos; mais espaço acima que abaixo.
- [ ] Truncamento com `…` + tooltip; nada de corte em erro/ajuda; 200% e texto longo OK.
- [ ] Números tabulares em tabelas; datas/números localizados.
- [ ] Ícones de um conjunto só, 16/20/24, com nome acessível e tooltip quando só-ícone.
- [ ] Nenhum emoji/glifo como ícone; mono só para código/dados/atalhos.
