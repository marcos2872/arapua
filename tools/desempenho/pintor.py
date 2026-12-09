#!/usr/bin/env python3
"""Pintor sintético para medir o desenho do terminal com `ARAPUA_PROFILE=1`.

Escreve quadros de 200×50 na PTY como uma TUI faria. Os cenários são os mesmos de
`docs/desempenho.md`:

  1  quadro cheio, conteúdo **igual** a cada quadro (TUI parada que repinta)
  2  tela parada, só a primeira linha muda (digitação, editor, barra de progresso)
  3  TUI realista: rótulo, muito espaço de fundo e barra — conteúdo igual
  4  pior caso: conteúdo diferente em todo quadro (nada é reaproveitado)

Uso (quem chama é o `make quadro`): é o `$SHELL` da aba, então o app roda isto como se fosse o
shell do usuário.
"""

import argparse
import os
import sys
import time

LINHAS = 50
COLUNAS = 200


def quadro_cheio(n: int, muda: bool) -> str:
    """Cor por célula e texto: o pior caso de trechos por linha."""
    deslocamento = n if muda else 0
    linhas = []
    for y in range(LINHAS):
        partes = []
        for x in range(COLUNAS):
            cor = 31 + (x + y) % 7
            letra = chr(97 + (x + y + deslocamento) % 26)
            partes.append(f"\033[{cor}m{letra}")
        linhas.append("\033[0m" + "".join(partes))
    return "\033[H" + "\r\n".join(linhas)


def tui_realista() -> str:
    """Uma TUI comum: rótulo, barra e muito espaço de fundo colorido."""
    linhas = []
    for y in range(LINHAS):
        texto = (
            f"{chr(97 + y % 26) * 6}"
            + " " * 60
            + "["
            + "|" * 20
            + "]"
            + " " * 40
            + f"{y:4d}.{y:02d}%"
        )
        linhas.append("\033[48;5;236m\033[38;5;39m" + texto.ljust(COLUNAS))
    return "\033[H" + "\r\n".join(linhas)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    # O app executa isto como o `$SHELL` da aba, e `$SHELL` é um argv só — sem argumentos. Quem
    # escolhe o cenário é o ambiente (`quadro.sh`), com `--cenario` de reserva para rodar à mão.
    parser.add_argument(
        "--cenario", type=int, choices=(1, 2, 3, 4), default=int(os.environ.get("ARAPUA_PINTOR_CENARIO", "1"))
    )
    parser.add_argument("--fps", type=float, default=float(os.environ.get("ARAPUA_PINTOR_FPS", "60")))
    args = parser.parse_args()

    intervalo = 1.0 / args.fps
    n = 0
    while True:
        n += 1
        if args.cenario == 1:
            quadro = quadro_cheio(n, muda=False)
        elif args.cenario == 2:
            # A tela é escrita uma vez; depois só a primeira linha muda.
            if n == 1:
                quadro = "\033[2J" + quadro_cheio(0, muda=False)
            else:
                corpo = f"status {n:8d} " + "." * 40
                quadro = f"\033[1;1H\033[0m{corpo}"
        elif args.cenario == 3:
            quadro = tui_realista()
        else:
            quadro = quadro_cheio(n, muda=True)

        sys.stdout.write(quadro)
        sys.stdout.flush()
        time.sleep(intervalo)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (BrokenPipeError, KeyboardInterrupt):
        raise SystemExit(0)
