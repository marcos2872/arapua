# `layout` — shell, painéis, hierarquia e espaço

Objetivo: corrigir estrutura espacial, hierarquia, agrupamento, ritmo e hierarquia de janela,
sem redesenhar identidade nem mexer em cor/tipografia além do necessário.

## Processo

1. **Leia** `reference/layout.md`, o código/screenshot do alvo e 1–2 telas vizinhas; anote tokens de
   espaço/altura existentes.
2. **Nomeie a tese espacial:** o que deve dominar a tela? qual o caminho do olho (título → contexto
   → conteúdo → ações)? qual o grupo principal? Sem isso, não mexa em padding.
3. **Squint test:** em thumbnail/desfocado, a hierarquia sobrevive? Se tudo tem o mesmo peso,
   primeiro diferencie níveis (tipografia/espaço), depois remova contornos/caixas.
4. **Avalie a arquitetura:**
   - janela/veja: uma janela primária com views; sidebar ≤2 níveis; abas para conteúdo; inspetor
     para propriedades; barra de status discreta; barra de título/toolbar com ≤3 grupos e área
     arrastável; nada crítico no rodapé.
   - estrutura de dados: lista+objeto, painel lateral, formulário em seções, tabela com colunas
     prioritárias; evite painel lateral para finalizar fluxo principal.
   - overlays: modal só quando necessário; sem cascata; popover ≤1/3; foco/retorno; Esc/clique
     fora coerente.
5. **Corrija ritmo e espaço:** uma escala (4/8/12/16/24/32/48); mais espaço acima de título que
   abaixo; padding consistente em painéis/linhas; nada encostando na borda; agrupe por proximidade
   antes de bordas; remova cards dentro de cards e caixa em toda linha; tabela/lista com alinhamento
   óptico e números tabulares.
6. **Hierarquia de ações:** uma primária por contexto; 1–2 secundárias; resto em overflow/contexto/
   paleta; destrutivo separado; títulos de tela/painel curtos; metadados em contraste menor mas AA.
7. **Adaptação:** defina largura/altura mínima; sidebar colapsa/sobrepõe; inspetor fecha/sobrepõe;
   painéis empilham; toolbar vai para overflow; tabela rola ou esconde colunas; lembre tamanho e
   larguras. Teste janela mínima, metade de tela, 1280/1440/1920, 200% texto.
8. **Verifique:** app/screenshot nos estados (vazio, cheio, erro, janela estreita/larga, claro/
   escuro); teclado/ordem de foco; nada cortado/sobreposto; scripts se houver tokens literais.

## Regras

- Não mude paleta/fonte/identidade; não adicione features/seções para preencher espaço; renomear
  nada de fluxo sem pedido.
- Não sacrifique alvo mínimo (24/28–32) nem contraste para "caber" ou "ficar limpo".
- Preserve componentes/kit existentes; se precisar de novo padrão, mínimo e consistente.
- Sem hover-only/gesto como única via; mantenha descoberta.

## Saída

Resumo da mudança estrutural (regiões, larguras, hierarquia), arquivos tocados, verificação em
tamanhos/estados/teclado, e o que ficou não verificado.
