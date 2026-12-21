# Desempenho percebido e arquitetura de interação

60 fps é requisito de interface, não meta decorativa (16,6 ms por quadro a 60 Hz; 8,3 ms a
120 Hz). Digitação e cliques precisam de resposta quase imediata; trabalho pesado nunca mora na
thread de UI.

## 1. Orçamentos

| Métrica | Alvo prático |
|---|---|
| Quadro | ≤16 ms a 60 fps (a 120 Hz, ≤8 ms); pico p99 idealmente <16 ms |
| Latência de input percebida | <50 ms; feedback visual local o quanto antes (ideal <16–33 ms) |
| Feedback de clique/hover | ≤100 ms |
| Spinner | só a partir de ~300–1000 ms conforme o contexto; <100 ms não mostra nada |
| Progresso | >10 s mostra progresso/etapas + opção de cancelar quando possível |
| Início do app (cold) | interativo o mais rápido possível; carregue o shell, depois dados; sem trabalho pesado antes do 1º quadro |
| Memória | sem crescimento sem limite (buffers/backpressure; listas virtualizadas) |
| Leitura de stream/fila | fila limitada + backpressure (ex.: terminal: pare de ler quando cheia) |

## 2. Regras de arquitetura de UI

- **Nenhum I/O ou cálculo pesado na thread de UI:** disco, rede, git, processos, parse de arquivo
  grande, criptografia, atualização de lista enorme. Use thread/async e devolva resultado/erro ao
  loop de UI (evento/command), aplicando no estado com atualização mínima.
- **Renderize pouco:** não reconstrua/meca/re-renderize a tela inteira por tick/evento; atualize só
  o componente/estado afetado; evite trabalho por quadro quando nada mudou (loop ocioso deve ser
  ocioso).
- **Debounce/throttle com critério:** busca/filtro/validação ao digitar ~150–300 ms; redimensionamento
  de painéis/terminal só reflui depois que o tamanho assenta (não um reflow por pixel de arrasto);
  hover/tooltip com atraso curto; nunca debounce que atrase feedback de clique.
- **Trabalho incremental/paginado:** listas/tabelas grandes com virtualização/janela; carregue
  mais sob demanda; evite renderizar 10 mil linhas; árvores expandem sob demanda; diffs/logs
  virtualizados.
- **Cache correto:** memoize cálculos caros derivados de estado quando estáveis; invalide por
  chave/versão; não guarde dado que pode ficar stale sem aviso.
- **Animação barata:** opacidade/transform (quando o toolkit compõe), não layout; pause animações
  fora da tela/minimizado; respeite reduced motion.
- **Backpressure e limites:** filas/canais limitados; ao encher, pare de consumir em vez de crescer
  memória; descarte/limite logs; não acumule trabalho sem limite.
- **Inicialização:** lance o shell primeiro; evite carregar tudo de forma síncrona no boot;
  operações de rede/processos em paralelo quando independentes; mostre o estado vazio/carregando
  correto enquanto dados chegam; cancelamentos em saída.

## 3. Medir antes e depois

- Meça o caminho real do app (não só microbenchmark): tempo de quadro p50/p90/p99, latência de
  teclado, tempo de abertura de painel/lista, tempo de operação longa, uso de memória/CPU ocioso.
- Use ferramentas do projeto (profiler, logging de quadro, amostragem) e capture uma linha de base
  antes da mudança. Para o terminal/editor, separe render/emulador/input; para dados, separe
  parse/filtro/render.
- Compare antes/depois no mesmo cenário/dataset/tamanho de janela; sem números, não declare ganho.
- Teste na máquina/pior cenário realista (monitor 4K/DPI 150%, lista grande, TUI que cospe texto,
  log volumoso), não só no caso vazio.

## 4. Carregamento e feedback

- **0–100 ms:** instantâneo; sem spinner/skeleton.
- **~100 ms–1 s:** sem spinner obrigatório; feedback sutil; mantenha a interação.
- **1–10 s:** spinner/indicador indeterminado com descrição curta; botão em gerúndio; bloqueie
  clique repetido; mantenha o resto da UI utilizável.
- **>10 s:** progresso determinado/etapas + cancelar; permita continuar em background.
- **Skeleton** só quando o layout final é conhecido e a espera >~200–300 ms; sem shimmer em reduced
  motion; não pisque skeleton em resposta rápida.
- **Operação em background** não vira overlay global bloqueante; indicador fica no contexto
  (item/botão/painel/status).
- **Nunca** invente progresso nem bloqueie a UI com modal para operação longa.

## 5. Regressões comuns em app desktop

- Trabalhar na thread de UI ao abrir pasta/repo/arquivo grande, rodar git/processo, atualizar
  dependências, carregar fonte/imagem.
- Reflow/remodelação a cada evento de resize (terminal/editor/layout) sem esperar assentar.
- Loop de poll curto redesenhando tudo mesmo ocioso; animação contínua decorativa; timer que
  dispara render.
- Lista/tabela sem virtualização; recomputar diff/filtro em cada quadro; copiar strings grandes
  repetidamente.
- Terminal: leitura ilimitada da PTY (memória infinita), escritas síncronas no loop, redraw total a
  cada chunk, cursor piscando mantendo CPU alta.
- Carregar tudo no boot (plugins, histórico, listas) antes de mostrar a janela.

## 6. Checklist

- [ ] Nenhum I/O/cálculo pesado na thread de UI; operação longa tem feedback e não bloqueia.
- [ ] Quadro medido (p50/p90/p99) dentro do orçamento nos cenários pesados; ocioso não redesenha.
- [ ] Input latência <50 ms percebida; feedback local <100 ms.
- [ ] Resize/reflow espera assentar; nada reflowa por pixel de arrasto.
- [ ] Listas/tabelas/árvores grandes virtualizadas/lazy com limite de memória.
- [ ] Filas/canais limitados com backpressure; nada cresce sem limite.
- [ ] Loading proporcional (0–100 ms nada; 1–10 s spinner/gerúndio; >10 s progresso/cancelar);
      skeleton só com layout conhecido; reduced motion respeitado.
- [ ] Boot rápido: shell primeiro, dados depois; sem trabalho pesado antes do 1º quadro.
- [ ] Antes/depois medidos no cenário real; sem números, sem claim de melhoria.
