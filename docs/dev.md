# Desenvolvimento

Tudo o que é preciso para compilar, rodar e iterar no arapua nesta máquina (Fedora 45, Wayland
via niri). Para o *produto* e o comportamento, veja `specs/001-arapua/`.

## 1. Requisitos

| Item | Como conferir | Observação |
|---|---|---|
| Rust estável (≥ 1.90) | `cargo -V` | instale por [rustup](https://rustup.rs) |
| `make` | `make -v` | atalhos do projeto |
| Driver Vulkan (Mesa/RADV) | `ls /usr/share/vulkan/icd.d/` | **obrigatório**: sem ele o app sai com `Unable to init GPU context` |
| Bibliotecas de desenvolvimento | `make deps` | fontconfig, freetype, wayland, xkbcommon, x11 |
| Zig 0.17.x no `PATH` | `zig version` | a crate `ghostty-vt` compila o `libghostty-vt` a partir do fonte |

Pacotes no Fedora (uma linha):

```sh
sudo dnf install fontconfig-devel freetype-devel wayland-devel libxkbcommon-devel \
  libxkbcommon-x11-devel vulkan-loader-devel libX11-devel mesa-vulkan-drivers
```

**Zig**: o Fedora só empacota 0.16, então o 0.17 foi baixado do ziglang.org em
`~/.local/opt/zig-x86_64-linux-0.17.1/` com symlink em `~/.local/bin/zig` (sem root). O primeiro
build do `ghostty-vt` compila o `libghostty-vt` e demora alguns minutos.

Já instalados nesta máquina em 2026-12-06 (pelo helper privilegiado do desktop):

- `fontconfig-devel`, `freetype-devel` — o GPUI usa `font-kit` para rasterizar glifos;
- `libxkbcommon-x11-devel` — necessária para linkar o backend X11 (`-lxkbcommon-x11`);
- `mesa-vulkan-drivers` — RADV para a Radeon RX 580; é o que o GPUI/Blade usa para desenhar.

Confira o estado a qualquer momento com `make deps` (ele lista só o que falta).

## 2. Compilar e rodar

```sh
make deps     # confere as dependências de sistema
make dev      # compila e roda (Ctrl+C encerra a janela)
make watch    # modo dev com hot reload: salva o arquivo, o app reinicia
make release  # build otimizado
```

Variáveis de desenvolvimento:

```sh
ARAPUA_UI_DEMO=1 make dev                 # mostra worktree/branch de mentira na barra
ARAPUA_REPO=/caminho/do/repo make dev     # abre repositórios no boot (separados por ':')
ARAPUA_UI_DEMO_DIALOG=1 ARAPUA_REPO=... make dev   # abre o diálogo de apagar para inspecionar
```

O binário fica em `target/debug/arapua` (ou `target/release/arapua`). Variáveis úteis:

```sh
WAYLAND_DISPLAY=wayland-1 ./target/debug/arapua   # forçar Wayland
DISPLAY=:0 ./target/debug/arapua                  # forçar X11
RUST_LOG=debug ./target/debug/arapua              # log detalhado
```

### Hot reload

`make watch` usa `cargo-watch` (instalado por `cargo install cargo-watch`). Ele observa `crates/`
e o `Cargo.toml` e reinicia o app a cada alteração — o estado da janela **não** é preservado, é
reinício rápido, não hot-swap de código. Se `cargo-watch` não estiver instalado, instale:

```sh
cargo install cargo-watch
```

## 3. Qualidade antes de commitar

```sh
make fmt      # rustfmt
make lint     # clippy com warnings como erro
make test     # testes do workspace
make check    # fmt-check + lint + test
make coverage # cobertura de linhas por crate (cargo-llvm-cov)
```

Convenções do código: `rustfmt` padrão (sem config customizada), lints do workspace em
`Cargo.toml` (`unsafe_code = "forbid"`, `clippy::all` como warning, que o `make lint` promove a
erro), e documentação de módulo explicando o *porquê* de cada camada.

## 4. Organização do workspace

```
Cargo.toml               workspace: deps e lints compartilhados
crates/arapua/
├── assets/icons/*.svg   ícones embutidos no binário (via include_bytes!)
└── src/
    ├── main.rs          boot: Application + assets + janela
    ├── app.rs           Root: compõe barra de título, corpo e barra de status
    ├── assets.rs        AssetSource que serve os SVGs
    ├── theme.rs         cores e medidas (única fonte de valor visual)
    └── ui/              componentes: icon, icon_button, chip, tab, tab_strip,
                         title_bar, sidebar, status_bar
crates/core-state/       State, Event, Command e update() puro (sem I/O, sem GPUI)
crates/git-repo/         leitura de repositórios/worktrees via git
crates/terminal/         PTY (portable-pty) + emulador (libghostty-vt) + snapshot da grade
vendor/xattr/            patch local de uma dependência transitiva do GPUI (ver §5)
```

**Regra dos componentes**: `ui/*` desenha e recebe eventos por parâmetro; nenhum componente
conhece regra de negócio nem I/O. Estado de UI fica no `Root` até o store entrar, e o `theme.rs` é
a única fonte de cor/medida.

**Ícones**: SVGs em `assets/icons/`, registrados em `src/assets.rs` e expostos por
`ui::icon::IconName`. O GPUI rasteriza e **tinge o SVG com a cor de texto do próprio elemento** —
por isso `icon(name, size, color)` aplica a cor no `svg()`, e não no pai (sem cor resolvida o ícone
simplesmente não é pintado).

As próximas camadas (estado, sessões, git, layout, presença de agente, CLI) entram como novas
crates em `crates/`, na ordem de dependência de `specs/001-arapua/06-porte-e-stack.md` §4 — cada
uma testável sem abrir janela.

## 5. Problemas conhecidos

**`xattr` não compila com libc novo.** O `gpui_http_client` depende de `zed-async-tar`, que depende
de `xattr 0.2.3`; essa versão usa `libc::ENOATTR`, que o `libc` ≥ 0.2.186 deixou de expor no Linux
(lá o valor correto sempre foi `ENODATA`). O upstream corrigiu só na 1.7, que não satisfaz o
`xattr = "0.2"`. Por isso existe `vendor/xattr/` com um patch de três linhas e um
`[patch.crates-io]` no `Cargo.toml` do workspace. Remova quando o GPUI passar a usar xattr 1.x.

**`Unable to init GPU context: NoSupportedDeviceFound`.** Falta driver Vulkan: instale
`mesa-vulkan-drivers`. Em GPU que não suporta Vulkan, o caminho é renderização por software
(`lavapipe`, que vem nesse mesmo pacote).

**A janela abre vazia/sem GPU em container.** Pelo mesmo motivo acima; GPUI precisa de Vulkan
funcional com acesso ao dispositivo (`/dev/dri`).
