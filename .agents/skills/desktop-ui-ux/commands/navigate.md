# `navigate` — teclado, paleta, menus, foco e wayfinding

Objetivo: garantir que o usuário encontre e execute tudo com teclado ou ponteiro, saiba onde está
e não perca contexto. Leia `reference/navigation.md` e `reference/platform.md`.

## Processo

1. **Inventarie a navegação do app:** estrutura (sidebar/abas/painéis/detalhe), menus, atalhos
   (registro/fonte única, conflitos, modificadores, escopo), paleta/busca, foco (ordem, inicial,
   retorno, trap), Ajustes, histórico de recentes.
2. **Teclado:** liste as ações importantes e confirme caminho por teclado para cada uma; preserve
   padrões da plataforma (Ctrl/Cmd+C/V/X/Z/A/S/W/N/Q/F/,/Tab, F1/?, Esc, F6/regiões, setas/Home/End,
   Shift+F10). Em app com conteúdo que consome teclado (terminal/editor), use chords que não roubem
   o conteúdo, dispare só quando aplicável e deixe a tecla passar quando a ação não existe.
3. **Atalhos:** registre em fonte única (nome, rótulo, chord, ação); detecte conflito e mostre o
   dono; permita remapear/cancelar; restaure bindings sempre; exiba o atalho em menu/tooltip/paleta;
   não crie atalho global de caractere único sem desligar; não dispare durante IME/captura.
4. **Paleta/busca:** overlay com foco automático, busca fuzzy (sem acento, casa atalho/categoria),
   agrupamento, atalho à direita, item desabilitado com **motivo**, recentes/ordem estável,
   setas/Home/End/Enter/Esc; botão/atalho de entrada visível; complementa menus, não substitui;
   nomes iguais aos do menu; vazio com sugestões. Busca local `Ctrl/Cmd+F`: destaque, contagem,
   Enter/Shift+Enter, Esc restaura seleção/busca.
5. **Menus:** principal agrupado por tarefa, verbo, atalho à direita, indisponíveis visíveis e
   desabilitados, submenu ≤1 nível, `…` quando abre passo; context menu curto/relevante/destrutivo
   no fim, acessível por teclado (`Shift+F10`), sem ser única via; menu overflow "…" com tooltip.
6. **Foco:** ordem visual/lógica; foco inicial no primeiro controle útil; overlay prende foco e
   devolve ao gatilho; Esc fecha; não roubar foco para evento assíncrono (anunciar); foco visível
   ≥2 px/3:1, distinto de hover/seleção; itens desabilitados fora do tab order, virtuais mantêm
   foco visível.
7. **Wayfinding:** item ativo na navegação (contraste+indicador), título/contexto atual, voltar
   restaura seleção/scroll/filtro, breadcrumb se profundidade >2, sidebar ≤2 níveis, colapsável e
   lembrada, sem ação crítica no rodapé. Transições de contexto previsíveis.
8. **Ajustes:** acessíveis por Ctrl/Cmd+,; seções nomeadas pelo domínio; busca quando muitas
   opções; label/descrição/escopo; defaults seguros e restaurar; config avançada em JSON/CLI
   validada e sincronizada; mudança aplica sem reiniciar; nada duplicado.
9. **Verifique:** jornada primária só com teclado (sem mouse), descobrir ação sem saber atalho,
   conflito de atalho, modal trap/retorno, paleta sem resultado/desabilitado, janela mínima, foco
   visível/contraste, leitura de rótulos acessíveis.

## Regras

- Não roube atalhos padrão do sistema/conteúdo; não crie atalho obscuro como única via.
- Não use a paleta como desculpa para esconder a única porta de comando essencial; não dependa de
  hover/botão direito/duplo clique para ação indispensável.
- Não adicione modo/atalho novo sem registrar, documentar e testar conflito.
- Mantenha consistência de rótulos/ações; nada de dois nomes para a mesma ação.

## Saída

Mapa de atalhos (antes/depois), rotas de foco/overlay, mudanças em menus/paleta/Ajustes, verificação
por teclado (jornada executada), pendências e o que não foi verificado (ex.: plataforma macOS).
