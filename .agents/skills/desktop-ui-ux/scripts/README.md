# scripts/uiux

CLI auxiliar da skill `desktop-ui-ux`. Python 3 stdlib apenas, agnóstico de framework.
**Achados são heurísticos**: confirme no código antes de tratar como defeito.

```sh
./uiux inventory [caminhos] [--config .uiux.json] [--json]
./uiux scan [caminhos] [--config .uiux.json] [--category color,px,duration,emoji,copy] [--json]
./uiux contrast --tokens tokens.json [--pairs pairs.json] [--json]
./uiux contrast --fg '#777' --bg '#fff' [--min 4.5]
./uiux tokens --file tokens.json [--config .uiux.json] [--json]
./uiux init [--root .] [--force]
```

Exit codes:
- `scan`: `0` sem achados; `2` com achados; erro de uso/config também sai diferente de 0.
- `contrast`/`tokens`: `0` tudo passa; `1` falha de contraste ou config/tokens inválidos.
- `inventory`/`init`: `0`; `init` sai `1` se `.uiux.json` existe sem `--force`.

## Configuração `.uiux.json`

Opcional. Se não existir, defaults são usados. Rode `uiux init` para criar um a partir de
`templates/uiux.config.json` (detecta `tokens.json` e pastas comuns).

Campos principais:

```jsonc
{
  "root": ".",                   // relativo ao diretório do .uiux.json
  "sourceDirs": ["src"],         // pastas varridas quando nenhum caminho é passado
  "extensions": [".rs", ".ts", ".css", "..."],
  "tokens": "design/tokens.json",// arquivo lido por contrast/tokens
  "ignore": ["node_modules", "target", "**/*.gen.*"], // pastas/globs ignorados
  "scan": {
    "hardcodedColors": true,     // procura #hex, rgb()/hsl() fora de tokens
    "rawPx": "off-grid",         // "off" | "off-grid" (fora da grade, ignora 0/1/2) | "all"
    "grid": 4,                   // grade de espaço
    "durations": true,
    "maxDurationMs": 400,        // durações > isso em linhas de animação/transição
    "emoji": true,               // emoji/glifo como possível ícone
    "copy": true,                // "..." em string e erros genéricos
    "minFontPx": 11,             // tamanho de fonte literal abaixo disso
    "maxFontFamilies": 2,
    "ignoreFiles": ["**/theme.*", "**/tokens.*", "**/tests/**", "**/fixtures/**"]
  },
  "contrastPairs": [
    { "fg": "text", "bg": "bg", "min": 4.5 },
    { "fg": "text-muted", "bg": "surface-hover", "min": 4.5 },
    { "fg": "on-accent", "bg": "accent", "min": 4.5 },
    { "fg": "danger", "bg": "surface", "min": 4.5 },
    { "fg": "border", "bg": "surface", "min": 3.0 },
    { "fg": "focus-ring", "bg": "bg", "min": 3.0 }
  ]
}
```

## Arquivo de tokens

Aceita JSON simples (veja `templates/tokens.example.json`) ou DTCG-like (`$value`/`$type`).
O script extrai cores por nome/caminho, `spacing`, `dimensions` e `contrastPairs` (também
`contrast_pairs`/`pairs`). Para temas diferentes (claro/escuro), prefira um arquivo por tema ou
pares com `fg`/`bg` explícitos; pares podem referenciar nome do token **ou** cor literal
(`#rrggbb`, `rgb(...)`, `hsl(...)`).

Sem `contrastPairs`, `contrast` gera pares automáticos (heurística por nome: `text/fg/muted/
accent/danger...` sobre `bg/surface/...`) e avisa que é automático. Configure pares explícitos
para cobrir hover/focus/danger/disabled — os erros reais costumam estar nesses estados.

## Regras dos checks

| Regra | O que detecta | Observação |
|---|---|---|
| `color-hardcoded` | `#rgb/#rrggbb/#rrggbbaa`, `rgb()/rgba()/hsl()/hsla()` | ignore o arquivo de tokens/tema em `ignoreFiles`; ignora linhas só de comentário |
| `px-off-grid` / `px-raw` | `12px`, `px(12.0)`, `Pixels(12.0)` | `off-grid` ignora 0/1/2 (hairlines/foco) e compara com `grid` |
| `font-size-small` | `font-size`/`font_size`/`fontSize`/`text-[Npx]` < `minFontPx` | heurístico (regex), confirme no contexto |
| `duration-long` | `Nms`/`Duration::from_millis(N)` > `maxDurationMs` em linhas com transition/animation/duration/motion/spring | spinner pode aparecer; verifique intenção |
| `emoji-icon` | emoji/glifo especial em linha de código | pode ser texto de conteúdo/teste; confirme |
| `copy-ellipsis` | `...` dentro de string | prefira `…` |
| `copy-generic` | string exatamente "Error"/"Erro"/"Something went wrong"/"Algo deu errado"/"Failed"/"Falhou" | info; verifique se é erro acionável |
| `font-family-many` | > `maxFontFamilies` famílias distintas em declarações de fonte | no `scan` (aviso no topo) e no `inventory` |

Adicione `--category color,px` etc. para rodar subset; sem `--category`, segue os booleanos do
`scan` da config.

## Testes

```sh
python3 scripts/test_uiux.py
```

Cobrem cálculo de contraste (WCAG, alpha, HSL), parsing de tokens simples/DTCG, resolução de
pares, auto-pares e os checks do scan em arquivos temporários.
