# `extract` — extrair tokens e componentes reutilizáveis

Objetivo: transformar valores/desenhos repetidos em tokens semânticos e componentes do sistema,
sem abstrair cedo demais. Leia `reference/design-tokens.md` e `reference/components.md`.

## Processo

1. **Inventarie usos:** procure cores, espaçamentos, raios, tamanhos, durações, padrões de
   botão/campo/lista/modal/estado repetidos e variantes divergentes. Use `scripts/uiux inventory`,
   `scan` e leitura de código. Conte ocorrências e intenções.
2. **Aplique o critério:** extraia apenas o que aparece **≥3 vezes com a mesma intenção/anatomia**;
   visualmente parecido com intenção diferente **não** funde. Não crie abstração para um uso só nem
   componente com dezenas de booleanos.
3. **Tokens primeiro:** troque literais por tokens semânticos existentes; se faltar papel, crie em
   camadas (primitivo→semântico→componente), nome por intenção, valor coerente com os temas,
   atualize o arquivo de tokens e (se houver) `DESIGN.md`. Verifique contraste (script) e estados.
4. **Componentes:** escolha nome pelo papel; unifique variantes por intenção; garanta anatomia +
   estados completos (default/hover/focus/active/disabled/loading/error + selecionados) + teclado/
   foco + nome acessível + tokens; migre os usos; remova o código antigo morto; teste paridade
   visual/comportamental.
5. **Não extraia** lógica de negócio para componente visual; não mova regra/estado global; não
   crie wrapper só para renomear; não quebre a API de callbacks/dados sem atualizar os usos.
6. **Verifique:** `scripts/uiux scan` sem literais novos; contraste; app/screenshot nas telas
   migradas; teclado/foco/estados; testes existentes passando (ou declarar o que não rodou).

## Regras

- Prefira deletar duplicação a criar camada; o menor código que elimina a repetição real.
- Não faça refatoração ampla fora do escopo; migre incrementalmente e mantenha comportamento.
- Exceções legítimas continuam documentadas (não force um token para um one-off proposital).
- Componente do sistema não acessa I/O/estado global; recebe dados prontos/eventos.

## Saída

Lista tokens/componentes criados e usos migrados (arquivos), código morto removido, verificação
(scan/contraste/app/testes), e o que ficou fora do escopo ou não verificado.
