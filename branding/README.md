# Marca do arapua

Conceito: **favo ligado por grafo** — duas células (worktrees/branches) na esquerda
convergem num tronco e a terceira célula (o merge) fica no ponto médio desse tronco.
Hexágonos porque é favo; a topologia porque é git.

| Arquivo | Uso |
|---|---|
| `arapua-icon.svg` | ícone do app: mark âmbar `#F2A33C` sobre tile `#0E0E10` (raio 200 em 1024) |
| `arapua-mark.svg` | mark monocromático em `currentColor` — herda a cor de quem o embute (inline SVG, bandeja, wordmark). Como `<img>` isolado ele cai no preto padrão; para PNG/mono fixo, troque `stroke` por `#FFFFFF` ou `#0E0E10` |
| `preview.html` | conferência em 512/128/64/32/24/16 e nos três fundos |

Geometria (viewBox 0 0 1024 1024, circunraio 170, traço 22, `round` em caps e joins):

- hexágonos da esquerda centro `(247, 294.8)` e `(247, 729.2)`; o da direita `(777, 512)`;
- tronco em `x = 512` de `294.8` a `729.2`, com o braço do merge em `y = 512`.

## Limite conhecido

Com traço 22 (2% da tela) o mark lê até 32px; em 16–24px — bandeja do GNOME, abas —
ele embola. Para essas medidas é preciso um desenho simplificado próprio (três células
mais grossas, sem o tronco), não este arquivo reduzido.
