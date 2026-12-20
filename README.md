<p align="center">
  <img src="branding/arapua-icon.svg" alt="Marca do arapua" width="88">
</p>

<h1 align="center">arapua</h1>

<p align="center">
  <a href="https://github.com/marcos2872/arapua/actions/workflows/ci.yml"><img src="https://github.com/marcos2872/arapua/actions/workflows/ci.yml/badge.svg" alt="ci"></a>
  <a href="#licença"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT%20ou%20Apache--2.0-blue.svg" alt="licença: MIT ou Apache-2.0"></a>
</p>

Um terminal nativo para **Linux**, em desenvolvimento, que organiza o trabalho de vários agentes
de código (Claude Code, Codex, Copilot, OpenCode, Pi…) rodando em paralelo, cada um no seu próprio
*git worktree*.

A janela é um centro de comando: sidebar de repositórios e worktrees, terminal com abas e splits,
inspetores (git/PR, arquivos, notificações), command palette, CLI (`arapua`) e deeplinks
(`arapua://`).

Dois diferenciais sustentam o produto:

- **Sessões persistentes** — cada terminal roda dentro de um daemon de sessão, então fechar o app,
  reiniciar a máquina ou cair a conexão SSH não perde nada: ao voltar, tudo está onde estava.
- **Presença de agente** — o app detecta qual agente está em cada painel e mostra um badge vivo:
  trabalhando, aguardando você, ocioso ou com erro.

## O nome e a marca

O nome já carrega o conceito: **arapuá** (*Trigona spinipes*) = abelha sem ferrão que trabalha em
enxame; o produto = vários agentes em paralelo sob um comando. Todo logo parte daí e precisa passar em três testes:
**lê a 16px** (dock/bandeja), **funciona em 1 cor**, **não depende de texto**.

O mark é um **favo ligado por grafo**: três hexágonos (células = worktrees) unidos por uma linha fina
que dobra em “Y” — um grafo de git desenhado com favo.

<p align="center">
  <img src="branding/arapua-mark.svg" alt="Mark do arapua: três células de favo ligadas por um grafo" width="160">
</p>

A 16px os três hexágonos viram três pontos e a linha ainda se lê. Monocromático perfeito. Escala
para ícone de app (favo grande) e para a bandeja (só a linha + 3 nós).

Os arquivos estão em [`branding/`](branding/README.md): `arapua-icon.svg` (ícone âmbar
`#F2A33C` sobre tile `#0E0E10`), `arapua-mark.svg` (mark monocromático em `currentColor`) e
`preview.html` para conferir em 512/128/64/32/24/16 e nos três fundos.

> Limite atual: com traço de 22/1024 o mark lê até 32px. Em 16–24px (bandeja do GNOME, abas) ainda
> falta o desenho simplificado próprio — três células mais grossas, sem o tronco.

## Status

**Em desenvolvimento inicial.** O app roda localmente com `make dev`; `make release` instala o
binário, o `.desktop`/ícone, a integração de prompt e empacota o `zmx`/fonte. A especificação de
produto e o mapeamento completo estão em [`specs/001-arapua/`](specs/001-arapua/spec.md).

## Desenvolvimento

Requisitos do sistema, pacotes, convenções e problemas conhecidos em
[`docs/dev.md`](docs/dev.md). Resumo:

```sh
make deps     # confere as bibliotecas de sistema (fontconfig, freetype, wayland, xkbcommon, Vulkan)
make dev      # compila e roda o app
make watch    # modo dev com hot reload: salva, o app reinicia
make check    # fmt + clippy + testes, antes de commitar
```

## Stack

Rust + [GPUI](https://gpui.rs) (UI), [Ghostty](https://ghostty.org) (terminal) e
[zmx](https://github.com/neurosnap/zmx) (sessões persistentes). As escolhas de stack, a matriz de
tecnologia e os riscos estão em
[`specs/001-arapua/06-porte-e-stack.md`](specs/001-arapua/06-porte-e-stack.md).

## Créditos

- **[Zed](https://zed.dev)** — o editor que criou o **GPUI**, o framework de UI GPU em Rust usado
  aqui. A arquitetura de UI deste app é devedora do trabalho da equipe do Zed.
- **[Ghostty](https://ghostty.org)** — o emulador de terminal de **Mitchell Hashimoto** e
  colaboradores. O `libghostty` é embutido como terminal; não existe intenção de reescrever um
  emulador.
- **[zmx](https://github.com/neurosnap/zmx)** — o daemon de sessão persistente que permite reatar
  terminais depois de fechar o app.

Sem esses três projetos, este app não existiria. Todo mérito das partes de terminal, renderização e
sessão é de quem os escreveu; os bugs e as escolhas de produto são deste projeto.

## Contribuindo

O guia está em [`CONTRIBUTING.md`](CONTRIBUTING.md) — o portão é `make check` (fmt + clippy +
testes), e o roteiro de build em [`docs/dev.md`](docs/dev.md). Participar implica aceitar o
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Licença

Licenciado sob **MIT ou Apache-2.0**, à sua escolha — é o que o `Cargo.toml` do workspace declara
(`license = "MIT OR Apache-2.0"`):

- [`LICENSE-MIT`](LICENSE-MIT)
- [`LICENSE-APACHE`](LICENSE-APACHE)

Toda contribuição enviada é licenciada nos mesmos termos. A licença cobre o código: o nome
*arapua* e os arquivos de [`branding/`](branding/) não são licenciados para uso como marca.
