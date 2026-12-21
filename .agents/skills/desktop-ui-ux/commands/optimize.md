# `optimize` — desempenho percebido e arquitetura de interação

Objetivo: diagnosticar e corrigir lentidão/travamento perceptível sem sacrificar UX. Leia
`reference/performance.md` e `reference/motion.md`.

## Processo

1. **Meça antes.** Defina cenários reais (abrir app/projeto/lista grande, digitar, redimensionar,
   rolar, operação longa, TUI/log volumoso, monitor 4K/DPI 150%), capture linha de base: tempo de
   quadro p50/p90/p99, latência de input, tempo de operação, CPU/memória ociosa. Sem medir, não
   declare ganho.
2. **Ache o trabalho quente:** procure na thread de UI: I/O (disco, rede, git, processos, portal),
   parse, cópia/ordenção/filtro de listas grandes, render por quadro sem mudança, polling/timer
   redesenhando, animações contínuas, reflow a cada evento de resize, escrita síncrona/leitura
   ilimitada de stream, boot carregando tudo antes do 1º quadro.
3. **Corrija por prioridade:**
   - mover I/O/cálculo pesado para thread/async e devolver resultado/erro ao loop de UI;
   - render mínimo/ocioso realmente ocioso; atualizar só o estado/componente afetado;
   - debounce/throttle criterioso (busca/validação ~150–300 ms; resize/reflow do conteúdo só depois
     de assentar — nunca um reflow por pixel de arrasto); feedback de clique continua imediato;
   - virtualizar listas/tabelas/árvores/logs grandes; carregar sob demanda/incremental;
   - filas/buffers limitados com backpressure; não crescer memória sem limite; descartar/limitar
     log;
   - cache/memoização com invalidação correta; animar só opacidade/transform; pausar off-screen;
   - boot: shell primeiro, dados depois; trabalho pesado fora do início; cancelar ao sair.
4. **Loading proporcional:** não mostrar spinner em <100 ms; 1–10 s indicador/gerúndio; >10 s
   progresso/cancelar; skeleton só com layout conhecido e espera >~200–300 ms; operação em
   background não vira overlay bloqueante; nunca progresso inventado.
5. **Meça depois** nos mesmos cenários/dados/resolução; compare p50/p90/p99, latência, tempo de
   operação, CPU/memória. Registre o antes/depois e o ambiente usado.
6. **Verifique UX:** animação não derrubou frames acessibilidade (reduced motion) mantida; feedback
   e estados corretos; nada de recenter/slow path; teste ocioso e pior caso realista.

## Regras

- Não "otimize" removendo feedback, acessibilidade, validação ou degradando legibilidade; não
  debounce que atrase clique; não cache stale sem aviso/invalidar.
- Não faça otimização especulativa sem medir; não adicione complexidade grande para ganho
  irrelevante no cenário real.
- 60 fps (16,6 ms) é o piso; 120 Hz (8,3 ms) se o ambiente suportar. Operação longa nunca congela UI.

## Saída

Cenário + linha de base + resultado (números, ferramenta usada), mudanças arquiteturais (arquivos),
o que foi simplificado/removido, e o que não foi medido (cenários/hardware).
