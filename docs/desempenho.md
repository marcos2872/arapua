# Desempenho: as bancadas de medição

Dois testes, dois escopos: `make bench` mede as crates de domínio sem display (roda no CI) e
`make quadro` mede o quadro real do app com uma TUI sintética (precisa de display). O número de
referência de cada um está aqui; a regra a bater é a de `docs/dev.md` §2.1 — **60–75 fps é
requisito**, ou seja, um quadro de 13,3 ms a 75 Hz.

## `make bench`: crates de domínio

```sh
make bench
```

Roda `cargo test --release -- --ignored` dos arquivos `tests/desempenho.rs` de `terminal`,
`sessions`, `core-state` e `persistence`. Não precisa de janela, e o perfil é `release` porque em
`dev` (`opt-level = 1`) o número não significa nada. Cada teste imprime uma linha estável, que o
CI lê e publica no resumo do job:

```
DESEMPENHO terminal::feed_e_snapshot 1.734 ms/quadro
DESEMPENHO terminal::feed_taxa 123 MB/s
DESEMPENHO sessions::scanner 892 MB/s (200 eventos)
DESEMPENHO persistence::salvar 0.048 ms (20 worktrees)
DESEMPENHO persistence::referencia 0.018 ms (17998 bytes, escrita atômica)
DESEMPENHO core-state::evento_de_prompt 0.252 us/evento
```

| Teste | O que mede | Referência¹ |
|---|---|---|
| `terminal::feed_e_snapshot_de_quadro_cheio` | parse do emulador + snapshot de 200×50 sujo | ~1,7 ms/quadro |
| `terminal::feed_sem_snapshot` | só o parse (MB/s) | ~123 MB/s |
| `terminal::snapshot_sem_mudanca_e_barato` | snapshot sem linha suja (quadro de pisca) | ~0,0003 ms |
| `sessions::scanner_de_osc` | a segunda passada do stream (sino, `OSC 9/3008/7501/133`) | ~890 MB/s |
| `persistence::state_json_ida_e_volta` | gravar e ler `state.json` de 20 worktrees × 8 abas | 0,05 / 0,13 ms |
| `core-state::update_do_caminho_de_prompt` | `update` de título e diretório (caminho de cada prompt) | ~0,25 µs/evento |
| `core-state::update_troca_de_worktree` | `update` de `SelectWorktree` indo e voltando | ~0,5 µs/evento |

¹ Máquina de desenvolvimento (Fedora, Wayland), build `release`. O valor absoluto varia por
máquina; o que importa é a ordem de grandeza. O CI roda o mesmo comando e publica as linhas
`DESEMPENHO` no resumo do job (`.github/workflows/desempenho.yml`).

Os testes têm **teto canário** (`assert!`) com folga de 5–10× a referência: pegam regressão de
ordem de grandeza e quebra de infraestrutura, não diferença de 10%. Runner do CI é mais lento e
mais ruidoso — por isso a folga.

A gravação do `state.json` é o único teto **relativo**. Ela paga dois `sync_all` (arquivo e
diretório) e o runner do CI é lento **por byte sujo**, não por chamada: uma escrita atômica de 21
bytes custa 0,5 ms lá, e a do arquivo de verdade (18 KB) custa 28 ms — com teto absoluto de 20 ms
o job `desempenho` recusava a PR e culpava o código pelo disco do vizinho de hypervisor. O teste
mede uma escrita atômica do **mesmo tamanho** na mesma máquina (`persistence::referencia`,
mesmos dois `sync_all`) e o teto da gravação é 20× ela, com piso de 1 ms para o tmpfs, onde
`fsync` é de graça. Na máquina de desenvolvimento a gravação fica em ~2,5× a referência: regressão
de verdade (mais `sync`, arquivo grande) estoura o teto aqui, e no CI o que se pega é a catástrofe
— `fsync` a mais por aba, ordem de grandeza.

## `make quadro`: o quadro real do app

```sh
make quadro                                  # cenário 3, 11 s
make quadro QUADRO_ARGS="--cenario 4 --segundos 20"
make quadro QUADRO_ARGS="--binario target/release/arapua"
```

O `tools/desempenho/quadro.sh` abre o app com um **pintor sintético** (`tools/desempenho/pintor.py`)
no lugar do shell e lê a linha `MEDIDA` que o `ARAPUA_PROFILE=0` escreve por quadro:

```
MEDIDA <intervalo> <árvore> <prepaint> <texto> <pump> <resize>
```

- `intervalo`: tempo entre dois `render()` seguidos. Deve ficar na periodicidade da tela
  (13,3 ms a 75 Hz, 16,6 ms a 60 Hz).
- `árvore`: montagem da árvore do GPUI — inclui `terminal.grid()` (o snapshot da tela).
- `prepaint`: varredura das células, montagem dos trechos de texto e `shape_line`.
- `texto`: pintura dos glifos.
- `pump`: leitura da PTY e parse do emulador.
- `resize`: reflow (`RESIZE_SETTLE` já coalesce; normalmente 0).

Cenários (`--cenario`):

| # | Cenário | O que estressa |
|---|---|---|
| 1 | quadro cheio, conteúdo **igual** a cada quadro | a TUI parada que repinta (btop ocioso) |
| 2 | tela parada, só a primeira linha muda | digitação, editor, barra de progresso |
| 3 | TUI realista: rótulo, muito espaço de fundo e barra | uso comum (`pi`, `lazygit`, `superfile`) |
| 4 | conteúdo **diferente** em todo quadro | pior caso, nada dá para reaproveitar |

Saída (p50/p90/p99/max/média por etapa, em ms), medido nesta máquina:

```text
cenário 1 · 451 quadros medidos (ms)
etapa          p50     p90     p99     max   média
quadro       13.70   26.89   27.11   28.46   19.78
árvore        0.55    0.81    1.11   21.70    0.64
prepaint      0.08    0.11    0.15    6.42    0.11
texto         4.90    5.80    6.92    9.40    5.09
pump          0.73    0.84    1.47    3.37    0.43
```

| Cenário | quadro (p50) | árvore | prepaint | texto | pump |
|---|---|---|---|---|---|
| 1 conteúdo igual | 13,70 ms | 0,55 | 0,08 | 4,90 | 0,73 |
| 2 uma linha muda | 13,43 ms | 0,13 | 0,33 | 1,54 | 0,00 |
| 3 TUI realista | 13,45 ms | 0,54 | 0,01 | 0,31 | 0,09 |
| 4 tudo muda | 21,17 ms² | 0,54 | 4,84 | 4,91 | 0,77 |

² Aqui quem limita é o próprio pintor: gerar 200 células com sequência de cor cada, 50 vezes por
quadro, não cabe em 16 ms de Python. Para o cenário 4, olhe a **soma das etapas** (~11 ms), não o
intervalo.

### As duas armadilhas da medição

O `quadro.sh` já resolve as duas; elas valem para quem medir à mão:

- **Instância isolada**: `XDG_CONFIG_HOME`, `XDG_STATE_HOME` e `XDG_DATA_HOME` num diretório
  temporário, senão a medição grava no seu `state.json`/`config.json` de verdade.
- **`ZMX_DIR` novo a cada corrida**: o nome da sessão é `app-<tabid>` e o id da aba se repete. Um
  `ZMX_DIR` reaproveitado faz o app **reatar o pintor da corrida anterior** (o `zmx` só usa o argv
  na criação da sessão), e você mede outro cenário sem perceber.

Outros detalhes que mudam o número: `ARAPUA_PROFILE` aceita o **mínimo de ms** para imprimir
(`0` = todos, que é o que o `quadro.sh` usa); o valor por omissão (sem número) é 5 ms; o quadro
precisa de `build` em `dev` — `release` mede outro perfil.

## Se o número piorar

1. `make quadro` no cenário do problema e compare a etapa que cresceu com a tabela acima.
2. Aba **dev** das Configurações: mostra o fps e registra `quadro lento` com a quebra por etapa
   (uma linha por segundo no máximo).
3. `make bench` para dizer se a regressão é do emulador/domínio ou do desenho.

## No CI

`make bench` roda em `.github/workflows/desempenho.yml` (push na `main`, PRs que tocam `crates/` e
`workflow_dispatch`), sem display: as crates de domínio não tocam GPU. O job publica as linhas
`DESEMPENHO` no resumo e falha só nos tetos canário.

`make quadro` **não** roda em runner compartilhado: precisa de compositor e GPU, e software
rendering (Xvfb + lavapipe) mede a rasterização por CPU, não o app real. Para acompanhar o quadro
em CI, o caminho é um runner self-hosted com Wayland — ou rodar `make quadro` na máquina de
desenvolvimento antes de abrir a PR.
