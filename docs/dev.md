# Desenvolvimento

Tudo o que é preciso para compilar, rodar e iterar no arapua nesta máquina (Fedora 45, Wayland
via niri). Para o *produto* e o comportamento, veja `specs/001-arapua/`.

## 0. Onde ficam os arquivos do app

Tudo o que o arapua grava no sistema, e quem lê cada arquivo:

| Arquivo | Conteúdo | Lido/gravado por |
|---|---|---|
| `$XDG_CONFIG_HOME/arapua/config.json` (ou `~/.config/arapua/config.json`) | tema, tema do terminal, fonte da interface e do terminal, `sidebar_width`, `inspector`, `inspector_width`, `file_manager`, `default_path`, `show_fps` e **os atalhos** (`"shortcut.<nome>": "ctrl-alt-p"`, um por linha) | `crates/arapua/src/settings.rs` |
| `$XDG_CONFIG_HOME/arapua/palette.json` | recência da command palette (`{"recent": [...]}`, teto 40), gravada com debounce de 2 s | `crates/persistence/src/recencia.rs` |
| `$XDG_CONFIG_HOME/arapua/scripts.json` | scripts **globais** (`{"scripts": [{ "id", "nome", "tipo", "comando" }]}`) | `crates/persistence/src/scripts.rs` |
| `<raiz-do-repo>/.arapua/scripts.json` | scripts **do repositório** (versionável); o repo sobrepõe o global de mesmo `id` | `crates/persistence/src/scripts.rs` |
| `$XDG_CONFIG_HOME/arapua/routes.json` (ou `~/.config/arapua/routes.json`) | repositórios abertos (`{"local": ["/caminho", …]}`), reabertos no boot | `crates/persistence/src/rotas.rs` |
| `$XDG_STATE_HOME/arapua/state.json` (ou `~/.local/state/arapua/state.json`) | layout de cada worktree (splits, painéis, abas, títulos, foco) e a worktree selecionada | `crates/persistence/src/estado.rs` |
| `$XDG_RUNTIME_DIR/arapua/pid-<pid>` (aqui `/run/user/1000/arapua/`) | socket de controle externo do app vivo (CLI e `arapua://`); o `Drop` apaga, socket de processo morto é limpo no boot | `crates/control/src/socket.rs` |
| `~/.local/share/arapua/bin/zmx` | o daemon das sessões persistentes, instalado por `make zmx` | `crates/sessions/src/client.rs` |
| `$XDG_RUNTIME_DIR/zmx/` (aqui `/run/user/1000/zmx`) | sockets das sessões vivas, um por aba; some no logout | `zmx` |
| `~/.local/state/zmx/logs/` | log de cada sessão do `zmx` | `zmx` |
| `~/.arapua/repos/<repo>/<branch>/` | diretório base padrão das worktrees criadas pelo app (`ARAPUA_WORKTREES_DIR` muda) | `crates/arapua/src/app.rs` |

`config.json` e `state.json` são independentes de propósito: apagar o segundo zera o layout (e só
ele), apagar o primeiro volta às preferências de fábrica. Arquivo ilegível **não** é sobrescrito;
corrompido é movido para `<nome>.corrupt` antes de o app cair no padrão. Os dois aceitam edição à
mão com o app fechado — a gravação é atômica (temporário + rename) e não quebra symlink de dotfiles.

## 1. Requisitos

| Item | Como conferir | Observação |
|---|---|---|
| Rust estável (≥ 1.90) | `cargo -V` | instale por [rustup](https://rustup.rs) |
| `make` | `make -v` | atalhos do projeto |
| Driver Vulkan (Mesa/RADV) | `ls /usr/share/vulkan/icd.d/` | **obrigatório**: sem ele o app sai com `Unable to init GPU context` |
| Bibliotecas de desenvolvimento | `make deps` | fontconfig, freetype, wayland, xkbcommon, **xkbcommon-x11**, x11 |
| Fonte com ícones de TUI (Nerd Font) | `make fonte` | `make deps` e `make release` já instalam; sem ela TUI moderna (superfile, lazygit, nvim) sai sem ícone |
| Zig 0.17.x no `PATH` | `zig version` | a crate `ghostty-vt` compila o `libghostty-vt` a partir do fonte |

Pacotes no Fedora (uma linha, pelo helper — o `sudo` desta sessão é bloqueado):

```sh
/usr/local/libexec/msbos-priv dnf-install fontconfig-devel freetype-devel wayland-devel \
  libxkbcommon-devel libxkbcommon-x11-devel vulkan-loader-devel libX11-devel mesa-vulkan-drivers
```

**Fonte do terminal.** O app não embute fonte: quem resolve o glifo é o fontconfig. O terminal usa
`JetBrainsMono Nerd Font` — a JetBrains Mono com os ícones de TUI (Private Use Area) dentro. O
Fedora não empacota Nerd Font, então o `make fonte` baixa o `.tar.xz` de 7 MB do release do projeto
nerd-fonts (versão e sha256 fixos no `Makefile`, como o `zmx`), extrai só os quatro estilos usados
em `~/.local/share/fonts/JetBrainsMonoNerdFont/` e roda `fc-cache`. Sem essa fonte o texto continua
funcionando (cai na JetBrains Mono comum), mas cada ícone de TUI vira célula vazia — e o
`git diff`/`htop` continuam normais, porque moldura e bloco são desenhados pelo app, não pela fonte.

**Zig**: o Fedora só empacota 0.16, então o 0.17 vem do ziglang.org, sem root (versão e sha256 de
cada tarball estão em <https://ziglang.org/download/index.json>):

```sh
cd /tmp
curl -fsSL -O https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz
sha256sum zig-x86_64-linux-0.17.1.tar.xz          # confira contra o index.json
tar -xf zig-x86_64-linux-0.17.1.tar.xz -C ~/.local/opt
ln -sf ~/.local/opt/zig-x86_64-linux-0.17.1/zig ~/.local/bin/zig   # ~/.local/bin está no PATH
zig version                                       # 0.17.1
```

O primeiro build do `ghostty-vt` compila o `libghostty-vt` e demora alguns minutos. Esse diretório
já sumiu uma vez nesta máquina: com o `libghostty-vt` ainda em cache em `target/`, o app continua
abrindo e o problema só aparece num `cargo clean`, num build limpo ou ao mexer na crate. Se o
`make deps` reclamar de Zig, repita o passo acima.

**Instalar pacote (root)**: o `sudo` é bloqueado pelo guard desta sessão. A porta é o helper
privilegiado do desktop, autenticado pelo polkit com a sua senha (ele aceita uma lista fechada de
pacotes e subcomandos):

```sh
/usr/local/libexec/msbos-priv --dry-run dnf-install libxkbcommon-x11-devel   # valida o pedido
pkexec /usr/local/libexec/msbos-priv dnf-install libxkbcommon-x11-devel
```

Chame o `pkexec` direto do shell: disparado por `niri msg action spawn` ele voltou 0 e não abriu a
janela de autenticação.

Já instalados nesta máquina em 2026-12-06 (pelo helper privilegiado do desktop;
`libxkbcommon-x11-devel` reinstalado em 2026-12-07):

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
ARAPUA_UI_DEMO_DIALOG=nova ARAPUA_REPO=... make dev # idem, no diálogo de criar worktree (lista de bases)
ARAPUA_UI_DEMO_RESIZE=1 make dev          # divide um painel e arrasta o divisor sozinho
ARAPUA_UI_DEMO_OVERLAY=menu|about|settings|terminal|dev|shortcuts|scripts|linha|repo|paleta|inspetor|notificacoes|comandos|novo-comando|gerenciar|gerenciar-globais|kit|escolher
                                          # abre a camada de UI para screenshot (`kit` = galeria de
                                          # todos os componentes; `escolher` = seletor de pasta)
ARAPUA_UI_DEMO_CONSULTA=abrir make dev    # consulta inicial da paleta (padrão: "di")
ARAPUA_UI_DEMO_GERENCIADOR=spf make dev   # abre a worktree no gerenciador configurado, sem teclado
ARAPUA_UI_DEMO_AGENTES=1 make dev         # três agentes de mentira + não lidas (badges, popover)
ARAPUA_UI_DEMO_SCRIPTS=1 make dev         # .arapua/scripts.json de exemplo no repositório aberto
ARAPUA_UI_DEMO_SCRIPT_ABERTA=1 make dev   # roda o script `run` (aba `build` com as ARAPUA_SCRIPT_*)
ARAPUA_PROFILE=1 make dev                 # imprime o tempo de cada quadro no stderr
```

## 2.1 Desempenho: os 60 fps são requisito

O desenho tem que acompanhar a tela; abaixo disso a digitação e o arrasto do divisor ficam
"grudentos". Duas coisas governam isso, e as duas já estão resolvidas no repositório:

1. **Perfil de build** (`Cargo.toml`). Em `dev`, as dependências compilam com `opt-level = 3`
   (`[profile.dev.package."*"]`) e o código do app com `opt-level = 1`. Sem isso o GPUI
   (wgpu/blade/harfbuzz/cosmic-text) roda em modo depuração e **um quadro custa ~25 ms mesmo com
   a tela vazia** — medido: 40 fps no perfil antigo contra 75 fps (a taxa do monitor) no atual.
   O primeiro build com essas opções demora alguns minutos; os seguintes são incrementais.
2. **Reflow coalescido** (`RESIZE_SETTLE`, em `app.rs`). Redimensionar a tela do emulador custa
   ~26 ms com TUI cheia; com um reflow por coluna intermediária do arrasto o app cai para ~21 fps.
   O tamanho tem 60 ms para assentar (ou o botão ser solto) antes do reflow.

Para conferir sem mouse, com o arrasto sintético:

```sh
mktemp /tmp/pintar.sh && cat > /tmp/pintar.sh <<'EOF'
#!/bin/sh
exec python3 -c '
import sys, time
linhas = ["".join(f"\033[{31 + (x + y) % 7}m{chr(97 + (x + y) % 26)}" for x in range(200)) for y in range(50)]
while True:
    sys.stdout.write("\033[H" + "\r\n".join(linhas)); sys.stdout.flush(); time.sleep(0.016)
'
EOF
chmod +x /tmp/pintar.sh
SHELL=/tmp/pintar.sh ARAPUA_PROFILE=1 ARAPUA_UI_DEMO_RESIZE=1 ./target/debug/arapua 2>&1 \
  | awk '/MEDIDA/ {print $2}' | sort -n | awk '{v[NR]=$1} END {print "p50", v[int(NR*0.5)], "p99", v[int(NR*0.99)], "max", v[NR]}'
```

O número do `p50` deve ficar na periodicidade da tela (13,3 ms a 75 Hz, 16,6 ms a 60 Hz) e o
`p99` no valor de um quadro perdido (26,6 ms). Acima disso há gargalo: veja a aba **dev** das
configurações, que mostra o fps na barra de status e registra `quadro lento` com a quebra por
etapa (árvore, prepaint, texto, pump, resize).

O binário fica em `target/debug/arapua` (ou `target/release/arapua`). Variáveis úteis:

```sh
WAYLAND_DISPLAY=wayland-1 ./target/debug/arapua   # forçar Wayland
DISPLAY=:0 ./target/debug/arapua                  # forçar X11
RUST_LOG=debug ./target/debug/arapua              # log do gpui
ARAPUA_PROFILE=1 ./target/debug/arapua            # tempo de quadro no stderr
```

### Hot reload

`make watch` usa `cargo-watch` (instalado por `cargo install cargo-watch`). Ele observa `crates/`
e o `Cargo.toml` e reinicia o app a cada alteração — o estado da janela **não** é preservado, é
reinício rápido, não hot-swap de código. Se `cargo-watch` não estiver instalado, instale:

```sh
cargo install cargo-watch
```

## 2.2 Sessões persistentes (`zmx`)

`make zmx` (e `make deps`) empacota o `zmx` **1.0.2** em `~/.local/share/arapua/bin/zmx`,
conferindo o sha256 do release publicado. Compilar da fonte puxa `ghostty` e `translate_c` por git
(~20 min, cache Zig de ~1 GB) para chegar no mesmo binário; se precisar, o upstream é
`github.com/neurosnap/zmx` e a exigência é Zig 0.17.

```sh
make zmx                                   # instala/atualiza o pacote
~/.local/share/arapua/bin/zmx version      # mostra socket_dir e log_dir
~/.local/share/arapua/bin/zmx ls           # sessões vivas: name, pid, clients, created, cwd
```

Cada aba roda `zmx attach app-<tabid> <shell>`. `ARAPUA_ZMX=/caminho/falso` simula a máquina sem
`zmx`: a aba abre normal e a barra de status avisa que não persiste.

Validar à mão (é o que a fase 4 mudou):

```sh
./target/debug/arapua &                    # abre uma aba; a sessão aparece em `zmx ls --short`
~/.local/share/arapua/bin/zmx send app-0000000000000006 'echo marca
'
pkill -x arapua                            # a sessão continua viva
./target/debug/arapua &                    # reabre com o scrollback e o layout de antes
rm -rf ~/.local/state/arapua ~/.config/arapua/routes.json   # começa do zero
```

Hibernação (aba oculta de worktree não recente, 5 min por padrão):

```sh
ARAPUA_HIBERNATE_MS=2000 ARAPUA_UI_DEMO_HIBERNATE=1 ./target/debug/arapua
# na aba dev do registro: "aba N hibernou (sessão viva, sem renderizador)"
```

O `state.json` fica em `$XDG_STATE_HOME/arapua/` (ou `~/.local/state/arapua/`): dá para semeá-lo
para testar restauração sem passar pelo mouse.

## 2.3 Controle externo: CLI e `arapua://`

O binário é o app **e** o CLI: `argv[1]` decide. Sem argumento abre a janela; com subcomando (ou
URL) fala com a instância viva pelo socket e sai.

```sh
./target/debug/arapua help                       # todos os comandos e flags
./target/debug/arapua socket                     # socket da instância viva
./target/debug/arapua tab list                   # TSV: id, focada, título
./target/debug/arapua tab new -i 'make test'     # cria a aba e digita o comando (Enter no fim)
./target/debug/arapua pane split -d v -i btop    # imprime o id da aba nova
./target/debug/arapua tab send 7 -i 'ls'         # digita e dá Enter na aba 7
```

Dentro de uma aba, o alvo vem da sessão (`ARAPUA_TAB_ID`, `ARAPUA_WORKTREE_ID`), então
`arapua tab new` nasce no worktree daquela aba. Do lado de fora, o alvo é `-p`/`--worktree` ou a
aba/painel focada do app.

O `arapua://…` é registrado pelo `make release` (o `.desktop` leva `%u` e
`MimeType=x-scheme-handler/arapua`). Conferir e registrar à mão:

```sh
xdg-mime query default x-scheme-handler/arapua   # deve responder arapua.desktop
xdg-mime default arapua.desktop x-scheme-handler/arapua
./target/debug/arapua 'arapua://settings/atalhos'
./target/debug/arapua 'arapua://worktree/%2Fhome%2Fana%2Fapi/select'
```

Sem instância viva, `arapua open` e uma URL abrem a janela (a URL vai pelo ambiente
`ARAPUA_DEEPLINK`, porque em `argv` ela seria modo CLI e voltaria em laço).

**Uma janela por usuário**: o boot pega a trava `$XDG_RUNTIME_DIR/arapua/instancia.lock` e, se já
houver uma instância viva, entrega o pedido (`AbrirJanela`, ou o deeplink do ambiente) e sai. Duas
janelas dividiriam o `state.json` (last-writer-wins) e as sessões `app-<aba>` — o boot de uma colhe
as sessões órfãs, inclusive as da outra. Trava de pid morto (SIGKILL) é assumida pelo próximo boot.

Consequência para quem desenvolve: rodar o build de `dev` com o app instalado aberto só traz a
janela da instância viva. Para as duas coexistirem, dê um runtime/estado próprios ao `dev`:

```sh
XDG_RUNTIME_DIR=/tmp/arapua-dev XDG_STATE_HOME=/tmp/arapua-dev/state make dev
```

Ação destrutiva vinda de link (apagar worktree) pede confirmação em diálogo; a política fica em
`config.json`:

```json
{ "automatedActionPolicy": "cliOnly" }   // cliOnly (padrão) | never | always
```

## 2.4 Agentes: presença e notificações

O badge e a notificação vêm de `OSC 3008`/`OSC 7501` no stream da aba — nada de socket. Quem emite é
o hook do agente, instalado por agente:

```sh
./target/debug/arapua agents list                # agente, estado, na-máquina?, arquivo (TSV)
./target/debug/arapua agents install              # instala os quatro (claude, codex, opencode, pi)
./target/debug/arapua agents install claude       # só um
./target/debug/arapua agents remove claude        # tira só o que é nosso
```

Presença na máquina = binário no `PATH` **ou** no lugar onde o agente se instala
(`~/.opencode/bin/opencode`, `~/.claude/local/claude`, …). Pasta de config não conta: quem a cria
também é o nosso instalador.

| Agente | Arquivo | Mecanismo |
|---|---|---|
| Claude | `~/.claude/settings.json` | hooks por evento (JSON) |
| Codex | `~/.codex/hooks.json` | hooks por evento (JSON); o Codex pede confiança em `/hooks` na primeira vez |
| OpenCode | `~/.config/opencode/plugins/arapua/` (`server.ts` + `tui.ts`) | pacote de plugin V2: a **parte TUI** roda dentro da aba e emite `OSC 3008` no stdout, como o Pi |
| Pi | `~/.pi/agent/extensions/arapua.ts` | extensão TS |

O mesmo instalador está na tela: **Configurações → agentes** lista os quatro com a marca de cada um,
o estado de cada integração (`instalado`/`desatualizado`/`ausente`), um botão de
instalar/desinstalar por linha e o botão **recarregar identificação**, que relê o `PATH` e as
pastas de config. Agente que não existe na máquina aparece apagado, com "não encontrado nesta
máquina" e o botão de instalar **desabilitado** — não há o que integrar. Para screenshot sem
clique: `ARAPUA_UI_DEMO_OVERLAY=agentes make dev`.

**Instalar com o agente aberto não vale para aquela sessão**: Claude, Codex, OpenCode e Pi leem
hooks/plugin no boot. Instale, feche e reabra o agente.

Tudo o que o app escreve leva o marcador `arapua-managed-hook` (em JSON, `# arapua-managed-hook`):
é por ele que a instalação é podável e o `remove` não toca no que é de terceiro. O script emissor
fica em `$XDG_DATA_HOME/arapua/hooks/arapua-hook.sh` e escreve no **tty do processo pai** (`ps -o
tty= -p $PPID`), nunca em stdout — o agente engole stdout.

O OpenCode é client/server: a **parte servidor** do plugin roda no `opencode serve --service` (daemon
do systemd do usuário, sem terminal e sem `ARAPUA_*`) e por isso não emite nada; quem emite é a
**parte TUI**, que roda no processo da aba e fala `OSC 3008` no stdout. Foi a única forma de acertar
a aba: o daemon entrega os mesmos eventos a todas as instâncias (uma por diretório), e atribuir por
diretório punha o badge do OpenCode na aba do outro agente quando os dois usavam o mesmo projeto.

O script dos hooks (Claude/Codex) também tem plano B: se não achar o tty de nenhum ancestral (agente
que roda o hook a partir de um daemon), ele chama `arapua agent report --agent <id> --event <e>
--cwd $PWD` e o app atribui pela worktree que contém o diretório. Nesse caminho só a presença passa
(notificação exige o tty da aba).

O rastro em `$XDG_STATE_HOME/arapua/hook.log` (padrão `~/.local/state/arapua/hook.log`) fica
**sempre** ligado (o daemon do OpenCode e o subprocesso do hook não herdam `ARAPUA_HOOK_DEBUG`),
num diretório privado `0700`/arquivo `0600`, uma linha por evento e com teto de 1 MiB.

Plugins de terceiro (OpenCode/Pi) também emitem no mesmo canal. Para ver se o plugin foi carregado
e o que ele está vendo:

```sh
ARAPUA_HOOK_DEBUG=1 opencode     # ou: ARAPUA_HOOK_DEBUG=1 codex
cat "${XDG_STATE_HOME:-$HOME/.local/state}/arapua/hook.log"   # opencode: setup, tty, cada evento e cada emissão
```

O `pi` não tem rastro (o canal dele é o stdout do próprio processo); se o badge não acender, confira
`echo $ARAPUA_SURFACE_ID` na aba — sem essa variável a integração é no-op de propósito.

Conferir à mão, dentro de uma aba do app:

```sh
printf '\033]3008;start=teste;event=awaiting_input\033\\' > /dev/$(ps -o tty= -p $$ | tr -d ' ')
printf '\033]3008;start=teste;event=done\033\\'           > /dev/$(ps -o tty= -p $$ | tr -d ' ')
printf '\033]7501;blocked\007'                                  # status de programa
```

O primeiro deixa a marca amarela (aguardando você), o segundo verde (terminou o turno) — os dois
voltam a cinza quando você entra na superfície. O `7501` notifica pelo canal próprio, que não tem
id de agente: sem marca para colorir, a linha mostra o ponto de não lida.
As chaves que ligam/desligam isso
estão em `config.json` (`agentPresenceBadgesEnabled`, `inAppNotificationsEnabled`,
`muteNotificationsForActiveSurface`, `richAgentNotificationsEnabled`,
`notificationRetentionLimit`) e ainda não têm linha na tela de Configurações.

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

**`rust-lld: error: unable to find library -lxkbcommon-x11` (falha no link do binário).** Falta o
`libxkbcommon-x11-devel`. É traiçoeiro porque a lib de runtime (`libxkbcommon-x11.so.0`) pode
estar instalada e só o `.so` de link faltar — o `cargo build` das outras crates passa e só o
binário `arapua` quebra. Instale pelo helper acima; o `make deps` confere `xkbcommon-x11` no
`pkg-config` desde 2026-12-07 e pega isso antes do build.

## 6. Empacotamento Linux

Os alvos de pacote reaproveitam `target/release/arapua`, o ícone de `branding/` e geram o
`.desktop` com `Exec=arapua %u` (inclusive `x-scheme-handler/arapua`):

```sh
make package-deb       # dist/arapua_<versão>_<arch>.deb  (precisa de dpkg-deb)
make package-rpm       # dist/arapua-<versão>-1.<arch>.rpm (precisa de rpmbuild)
make package-appimage  # dist/arapua-<versão>-<arch>.AppImage (precisa de appimagetool)
make package-flatpak   # dist/arapua-<versão>.flatpak (flatpak-builder + Sdk 24.08 + rust-stable)
make packages          # todos os anteriores
```

A receita AUR está em `packaging/aur/PKGBUILD`; troque `sha256sums` pelo hash do tarball antes de
enviar. O Flatpak exige o runtime `org.freedesktop.Sdk` 24.08 com a extensão `rust-stable`, e o
manifest está em `packaging/flatpak/org.arapua.Arapua.yml`. O `zmx` continua sendo dependência de
runtime opcional para sessões persistentes (instale pelo `make zmx` ou pelo pacote da distro).
