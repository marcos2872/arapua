# `document` — gerar `DESIGN.md` a partir do código real

Objetivo: documentar o sistema de design que **existe** (ou o alvo aprovado) em `DESIGN.md`, para
que futuras mudanças mantenham consistência. Não invente um sistema novo; se houver lacunas,
marque como lacuna/proposta. Leia `reference/design-tokens.md` e `templates/DESIGN.md`.

## Processo

1. **Leia o sistema real:** arquivo de tokens/tema (cores, tipos, espaço, raios, dimensões, motion),
   componentes/kit, telas/padrões de layout, estados, copy e acessibilidade. Rode `scripts/uiux
   inventory` e `scan` para mapear o que está em uso.
2. **Preencha o `DESIGN.md`** com o template:
   - direção/princípios do produto (cite `PRODUCT.md`/brief se houver; senão resuma com base no
     código sem inventar marca);
   - cor: papéis semânticos + valores dos temas claro/escuro + regras (acento, status, contraste);
   - tipografia: famílias, papéis, tamanhos/pesos/line-height, regras de truncamento/mono;
   - espaço/layout/elevação: grade, alturas, raios, bordas, níveis, scrim;
   - motion: durações/easing e reduced motion;
   - componentes: tabela anatomia/variantes/estados/teclado/alvos dos componentes reais;
   - padrões: janela/shell, navegação, overlays, notificações, vazios/load/erro, settings,
     destrutivo/undo;
   - acessibilidade: nível alvo e o que está implementado/testado × lacunas;
   - do's/don'ts e dívida/exceções conhecidas (com motivo e gatilho de resolução).
3. **Diferencie fato × lacuna × proposta:** "não definido" quando não há token/valor; proposta só
   em seção separada se o usuário pedir normalização; não canone uma exceção/reclamação como regra.
4. **Verifique:** cada token/valor citado existe no código; cada componente citado existe; contraste
   dos pares documentados confere (script `contrast`); nomes iguais aos do código.
5. **Relate:** lacunas encontradas (token faltando, componente divergente, contraste baixo, dark
   incompleto) como lista curta com arquivo:linha; ofereça `color`/`extract`/`polish` para
   resolver, sem alterar código como efeito colateral.

## Regras

- `document` escreve documentação, não redesenha. Se já existir `DESIGN.md`, atualize apontando
  diff; não reescreva/decrete sem permissão.
- O código é a verdade: se docs antigos divergem, documente o real e aponte divergência.
- Não use fato inventado sobre usuários/branding; referencie `PRODUCT.md` quando existir.
- Não copie dados sensíveis/hex de terceiros; documente papéis e valores do tema.

## Saída

`DESIGN.md` criado/atualizado (caminho) + resumo de lacunas/drift + comandos sugeridos. Se não foi
possível ler algum tema/componente, declare.
