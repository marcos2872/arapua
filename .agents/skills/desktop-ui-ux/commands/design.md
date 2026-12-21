# `design` — criar ou redesenhar uma superfície (alias `new-work`)

Objetivo: implementar uma tela/fluxo/componente novo ou redesenhar uma superfície, com o mínimo de
código e máxima consistência com o sistema existente. Para refino sem mudar identidade, prefira
`polish`/comandos específicos.

## Antes de editar

1. **Leia** `PRODUCT.md`, `DESIGN.md` (se houver), tokens/tema, componentes/kit e 1–2 telas vizinhas
   para copiar vocabulário, padrões e densidade. Se o usuário não passou um brief, use/faça `shape`.
2. **Decida: refino ou redesign?**
   - Refino preserva identidade, comportamento, copy e tudo fora do escopo.
   - Redesign substitui o visual antigo por um mundo novo coerente, mantendo verdade do produto,
     funções, dados e restrições — e **não** faz polish em cima do visual descartado.
   - Ausência de `DESIGN.md` não torna o projeto greenfield.
3. **Defina a tese em 1–2 frases** e o que o usuário deve perceber em 3 segundos. Se for redesign,
   nomeie o que muda e o que permanece (dados, atalhos, fluxo crítico).
4. **Carregue o piso:** `reference/anti-patterns.md` + checklist de acessibilidade aplicável.

## Processo

1. **Fluxo e estados primeiro:** liste os estados (vazio de verdade/filtro, carregando, erro,
   sucesso, cheio, selecionado, disabled, hover/focus) e escreva o copy antes/durante o layout. Não
   entregue só o happy path.
2. **Shell e layout:** escolha a estrutura (view na janela, painel, overlay, diálogo) com base em
   `reference/layout.md`; janela/painel redimensiona e tem mínimo; ação primária única; nada de
   chrome supérfluo; densidade adequada (calma × compacta).
3. **Componentes:** reuse o kit/componentes existentes; se criar algo, siga o contrato de
   `reference/components.md` (anatomia, estados completos, teclado/foco, nome acessível, tokens).
   Componente novo = último recurso, justificado.
4. **Tokens:** use os tokens existentes; só crie papel novo quando faltar, com nome semântico e valor
   coerente com os dois temas; atualize o arquivo de tokens/tema e `DESIGN.md` se o sistema mudou.
   Zero hex/px solto em componente.
5. **Tipografia/cor/movimento:** escala existente; contraste AA em claro/escuro; um acento; motion
   curto e funcional (120–250 ms) respeitando reduced motion; um momento assinatura no máximo.
6. **Navegação/teclado:** foco inicial e ordem lógica, Tab/Shift+Tab, setas onde couber, Esc fecha,
   Enter/Space ativa, atalhos registrados em fonte única sem conflito, nada roubando o conteúdo
   focado, overlay com foco preso/retornado.
7. **Estados e copy:** aplicar `reference/copy.md` (labels com verbo, erro acionável, vazio com
   ação, `…`, mesma palavra no botão e no toast); feedback proporcional (loading/gerúndio, sucesso
   discreto, erro persistente); undo para reversível, confirmação específica para irreversível.
8. **Adaptação e bordas:** testar 0/1/muitos, nome longo, 200% texto, janela mínima, RTL/pseudo se
   aplicável, DPI/multi-monitor quando a plataforma permitir; I/O fora da thread de UI.
9. **Verifique de verdade:** rode o app/screenshots (se possível) nos estados e tamanhos
   representativos; rode `scripts/uiux scan`/`contrast` quando houver tokens; teste teclado, foco,
   dark/light. Corrija em lote; não declare sucesso sem ter visto o resultado.

## Regras

- Não adicione features, opções, telas ou "detalhes" além do brief; não crie abstrações para uso
  futuro. Lazy no código, rigoroso no acabamento do escopo.
- Não mude tokens/identidade/estilo global num pedido pontual sem necessidade; não reescreva fora
  do escopo.
- Não altere dados do usuário nem apague recursos sem proteção (undo/confirmação).
- Se o app não puder ser executado (sem display/dependência), diga o que foi validado por leitura/
  testes e o que ficou não verificado.

## Saída

Resumo curto: o que foi criado/mudado (arquivos), decisões de layout/estado, tokens/componentes
usados ou adicionados, como verificou (comandos/capturas/teclado), e o que não foi verificado.
Sugira `critique`/`audit`/`polish` para a próxima etapa.
