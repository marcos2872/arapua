# `polish` — passe final de qualidade

Objetivo: elevar o acabamento sem mudar identidade/arquitetura. É **refino**, não redesign
escondido: corrija inconsistências, estados, alinhamento, tokens, copy e acessibilidade deixados
para trás. Não adicione features nem reabra decisões de produto.

## Quando usar

- Antes de entregar/release, depois de `design`/`critique`/`audit` ou de uma mudança de UI.
- Quando o usuário pede "dá um trato", "deixa consistente", "acaba de arrumar".

## Processo

1. **Estabeleça o sistema real:** leia tokens/tema, kit/componentes, `DESIGN.md` (se houver) e as
   telas do escopo. Rode `scripts/uiux inventory`/`scan`/`contrast` se houver código/tokens.
2. **Reúna a evidência:** se houver relatório anterior de `critique`/`audit`, marque cada achado
   aberto como referência; veja o app rodando/screenshots nos estados e tamanhos representativos
   quando possível. Não confie só na leitura.
3. **Classifique o drift antes de corrigir:** `token faltando` / `one-off` / `descompasso
   conceitual` / `defeito local`. Corrija a causa (token/componente/padrão) uma vez em vez de
   remendar cada tela; exceções intencionais ficam documentadas.
4. **Triagem em ordem (não pule níveis):**
   - **P0:** erro funcional visual, a11y grave (contraste/foco/teclado/alvo), perda de dados/
     estado, crash visual em estado comum.
   - **P1:** estados faltando (vazio/carregando/erro/disabled/focus), ação sem feedback, texto
     cortado/ilegível, inconsistência de componente/ação, overflow/quebra em janela mínima.
   - **P2:** hierarquia/espaço/ritmo, tipografia/truncamento, ícones, cor/contraste secundário,
     copy genérica, tooltips, bordas/sombras desnecessárias.
   - **P3:** micro-alinhamento, 1 px, capitalização/elipse, consistência de detalhe.
   - **P4:** ideias de redesign/novas features — **não faça** num polish; registre como sugestão.
5. **Aplique em lotes pequenos e verificáveis:** layout/hierarquia → tipografia/cor → componentes/
   estados → interação/teclado/foco → copy → bordas/ícones/micro. Preserve comportamento fora do
   escopo; cada edição usa token/componente existente (ou corrige o token).
6. **Verifique:** rode app/capturas (claro/escuro, janela mínima/padrão, estados), testes e
   scripts. Confirme que P0/P1 do escopo fecharam e que não houve regressão. Se algum achado não
   puder ser verificado, liste explicitamente.

## Regras

- Não faça redesign, troque fonte/paleta/identidade, adicione seção/badge/animação ou mude fluxo
  sem pedido; "deixar mais bonito" é remover ruído e alinhar ao sistema, não inventar.
- Não corte cantos de acessibilidade/validação/dados ("é só polish" não justifica remover foco ou
  contraste).
- Não reabra discussão já decidida no brief; não faça alterações fora do escopo do pedido.
- Se o projeto não tiver sistema/tokens, normalize o mínimo necessário localmente e proponha
  `document`/`extract` para consolidar depois.

## Saída

Lista curta do que foi corrigido (com arquivos), o que ficou aberto (P2/P3 ou não verificado),
scripts/testes executados e próximos comandos (`critique`/`audit` para reavaliar, se útil). Se o
design já estava sólido, diga isso e evite inflar mudanças.
