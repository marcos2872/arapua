#!/bin/sh
# Mede o quadro do app em uso: pinta uma TUI sintética com `tools/desempenho/pintor.py` e lê a
# linha `MEDIDA` que o `ARAPUA_PROFILE=1` escreve por quadro (docs/dev.md §2.1).
#
#   tools/desempenho/quadro.sh [--cenario 1..4] [--segundos N] [--binario CAMINHO]
#
# Sai com uma tabela de p50/p90/p99 por etapa, em ms. Precisa de display (Wayland ou X11) e de um
# binário já compilado (`make build`); o `make quadro` faz as duas coisas.
#
# Duas coisas que fazem a medição mentir, e que este script resolve:
#   - instância isolada: XDG_CONFIG_HOME/STATE/DATA num tmp, para não encostar na sessão real;
#   - `ZMX_DIR` novo a cada corrida: o nome da sessão (`app-<tabid>`) se repete, e um `ZMX_DIR`
#     reaproveitado faz o app reatar o pintor da corrida anterior (`zmx` só usa o argv na criação
#     da sessão) — você mediria outro cenário.
set -eu

cenario=1
segundos=11
binario=target/debug/arapua
# absoluto: o app roda o pintor com o cwd da worktree, então caminho relativo não serve.
aqui=$(cd "$(dirname "$0")" && pwd)
raiz=$(cd "$aqui/../.." && pwd)

while [ $# -gt 0 ]; do
	case "$1" in
	--cenario) cenario=$2; shift 2 ;;
	--segundos) segundos=$2; shift 2 ;;
	--binario) binario=$2; shift 2 ;;
	*) echo "argumento desconhecido: $1" >&2; exit 2 ;;
	esac
done

command -v python3 >/dev/null 2>&1 || { echo "quadro: python3 é necessário" >&2; exit 1; }
[ -x "$raiz/$binario" ] || [ -x "$binario" ] || { echo "quadro: binário não encontrado ($binario) — rode 'make build'" >&2; exit 1; }
[ -x "$raiz/$binario" ] && binario="$raiz/$binario"

base=$(mktemp -d "${TMPDIR:-/tmp}/arapua-quadro.XXXXXX")
trap 'rm -rf "$base"' EXIT
mkdir -p "$base/config" "$base/state" "$base/data" "$base/projeto"

# Pasta comum serve: o app abre como worktree (não precisa de `git` nem de rede).
repo="$base/projeto"

# O app precisa do nome do compositor; não sobrescrevemos WAYLAND_DISPLAY/DISPLAY.
env -i HOME="$HOME" PATH="$PATH" \
	XDG_CONFIG_HOME="$base/config" XDG_STATE_HOME="$base/state" XDG_DATA_HOME="$base/data" \
	XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp}" \
	ZMX_DIR="$base/zmx-$$" WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-}" DISPLAY="${DISPLAY:-}" \
	SHELL="$aqui/pintor.py" ARAPUA_PINTOR_CENARIO="$cenario" \
	ARAPUA_REPO="$repo" ARAPUA_PROFILE=0 \
	timeout "$segundos" "$binario" >/dev/null 2>"$base/stderr.txt" || true

if ! grep -q MEDIDA "$base/stderr.txt"; then
	echo "quadro: nenhum quadro medido. O app abriu a janela? (sem display, sem medição)" >&2
	tail -5 "$base/stderr.txt" >&2 || true
	exit 1
fi

python3 - "$base/stderr.txt" "$cenario" <<'PY'
import statistics
import sys

caminho, cenario = sys.argv[1], sys.argv[2]
linhas = [linha.split() for linha in open(caminho) if linha.startswith("MEDIDA")]
# MEDIDA <intervalo> <árvore> <prepaint> <texto> <pump> <resize>
valores = [list(map(float, linha[1:])) for linha in linhas]
etapas = ["quadro", "árvore", "prepaint", "texto", "pump", "resize"]


def pct(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(len(v) * p))]


print(f"cenário {cenario} · {len(valores)} quadros medidos (ms)")
print(f"{'etapa':10} {'p50':>7} {'p90':>7} {'p99':>7} {'max':>7} {'média':>7}")
for indice, etapa in enumerate(etapas):
    coluna = [linha[indice] for linha in valores]
    print(
        f"{etapa:10} {pct(coluna, .5):7.2f} {pct(coluna, .9):7.2f} "
        f"{pct(coluna, .99):7.2f} {max(coluna):7.2f} {statistics.fmean(coluna):7.2f}"
    )
PY
