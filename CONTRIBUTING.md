# Contribuindo com o arapua

Obrigado pelo interesse. O arapua é um terminal nativo para Linux que organiza agentes de código
em paralelo, cada um no seu *git worktree*. Ele está em desenvolvimento inicial: o produto é
descrito em [`specs/001-arapua/`](specs/001-arapua/) (`spec.md`, `plan.md`, `tasks.md`), e esses
documentos são o **contrato** — mudança de comportamento começa por eles, não pelo código.

## Antes de abrir um PR

Leia, nesta ordem:

1. [`AGENTS.md`](AGENTS.md) — arquitetura, regra de dependência entre as crates, convenções.
2. [`docs/dev.md`](docs/dev.md) — requisitos de sistema, build, problemas conhecidos.
3. [`specs/001-arapua/`](specs/001-arapua/) — o comportamento esperado da parte que você mexe.

## Ambiente

```sh
make deps     # confere bibliotecas de sistema (fontconfig, freetype, wayland, xkbcommon, x11) e o Zig 0.17.x
make dev      # compila e roda
make check    # fmt-check + clippy + test — o portão antes de commitar
```

Dois requisitos que costumam travar o primeiro build: **Zig 0.17.x no `PATH`** (a crate
`ghostty-vt` compila o `libghostty-vt`) e **driver Vulkan** (sem ele o app sai com
`Unable to init GPU context`). Detalhes em [`docs/dev.md`](docs/dev.md).

## Fluxo

1. Abra uma issue descrevendo o problema ou a ideia antes de mexer em algo grande.
2. Faça um fork, crie a branch a partir de `main` (`feat/..., fix/..., docs/...`).
3. Faça a menor mudança completa que resolve o assunto — inclusive os callers, testes e fixtures
   que ela quebra.
4. `make check` verde.
5. Abra o PR explicando **o porquê**; o template pede o que é preciso.

PRs pequenos e de um assunto só são revisados mais rápido.

## Onde mora cada coisa

| Você mexeu em | Onde fica o teste |
|---|---|
| regra de estado (`core-state`) | `crates/core-state` — `update()` é puro, teste direto |
| git e worktrees (`git-repo`) | `crates/git-repo` — usa `tempfile` e o shell real |
| PTY, grade, teclado (`terminal`) | `crates/terminal` |
| UI (`crates/arapua/src/ui/*`) | validação no app; componente não guarda regra |

Regra de negócio com teste na crate de baixo; componente de UI desenha e recebe callbacks.

## Convenções de código

- `rustfmt` padrão, sem config customizada; `make lint` promove os `clippy::all` a erro.
- **`unsafe` é proibido** no workspace. FFI futuro fica isolado numa crate própria, com
  justificativa no `lib.rs`.
- Cores e medidas sempre de `crates/arapua/src/theme.rs` — nada de hex ou `px` solto.
- Nomes de código em inglês; domínio e comentários em português; mensagens de UI em pt-BR.
- Id de elemento de UI sempre único (botões repetidos usam o id do dono).

## Commits

[Conventional Commits](https://www.conventionalcommits.org/) em português, presente do indicativo,
corpo explicando o porquê:

```text
fix(terminal): devolve à PTY as respostas que o app pergunta

O app perguntava tamanho e cores e descartava a resposta, então os programas
ficavam com a grade errada. Agora a resposta volta para a PTY.
```

Um commit por assunto.

## Licença das contribuições

O projeto é licenciado sob **MIT ou Apache-2.0**, à sua escolha (veja
[`LICENSE-MIT`](LICENSE-MIT) e [`LICENSE-APACHE`](LICENSE-APACHE)). Ao enviar um PR você concorda
em licenciar a sua contribuição nos mesmos termos (*inbound = outbound*) e declara ter o direito de
fazê-lo.

## Código de conduta

Participar do projeto implica aceitar o [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
