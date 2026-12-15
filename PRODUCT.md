# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Users

Pessoa desenvolvedora em Linux que roda vários agentes de código em paralelo (Claude Code, Codex,
Copilot, OpenCode, Pi…) e precisa acompanhar, alternar e retomar esse trabalho sem perder contexto.
O uso é local, de uma pessoa por vez, numa janela só; a sidebar, o terminal e os inspetores são a
mesa de trabalho diária dessa pessoa.

## Product Purpose

O arapua é um terminal nativo de desktop e um centro de comando para o trabalho paralelo de agentes
de código, cada um no seu próprio *git worktree*. Ele existe para que a pessoa não perca nada quando
fecha o app, reinicia a máquina ou cai a conexão SSH, e para que ela saiba de relance o que cada
agente está fazendo. Sucesso é: sessões reatam onde estavam (com scrollback) e o estado de cada
agente é legível sem abrir nada.

## Positioning

Muitos terminais emulam; poucos organizam trabalho de agentes. O arapua combina três coisas que um
produto vizinho dificilmente copiaria de uma vez: sessões persistentes por superfície via daemon
(`zmx`), presença de agente lida do próprio stream do terminal (OSC, portanto funciona inclusive
por SSH) e um terminal nativo em GPU no Linux (GPUI + núcleo VT do Ghostty) desenhado em volta de
worktrees de git.

## Operating Context

- Fluxo de trabalho em terminal, git e worktrees: repositórios, worktrees, abas, splits, zoom.
- Agentes de código rodam dentro das abas; hooks e OSC reportam presença, notificações e comando de
  retomada da conversa (`pi --session`, `claude --resume`).
- O app é comandável de fora por CLI (`arapua`) e deeplinks (`arapua://`) via socket em
  `$XDG_RUNTIME_DIR/arapua/`.
- Estado e configuração em XDG (`config.json`, `state.json`, `routes.json`, `scripts.json`,
  `github.json`), com leitura tolerante a arquivo corrompido.
- Ambiente Linux/Wayland (X11 também suportado pelo GPUI); o app publica `app_id = arapua`.
- Uma instância por usuário (trava em `$XDG_RUNTIME_DIR/arapua/instancia.lock`).

## Capabilities and Constraints

Confirmado (o que existe hoje): janela completa com sidebar de repositórios/worktrees, splits e
abas, terminal real (PTY + `ghostty-vt`), menu, Sobre, Configurações, tema claro/escuro, inspetores
(git e notificações), command palette, scripts por repositório, CLI/deeplinks e presença de agente.

Restrições técnicas confirmadas:

- Linux é o alvo; Rust estável (edição 2024) + GPUI 0.2 + `ghostty-vt` + `portable-pty` + `zmx`;
  threads e canais em vez de `tokio`.
- `unsafe` é proibido no workspace; FFI fica isolado em crate própria.
- 60 fps é requisito, não meta (perfil de dev com `opt-level = 3` nas dependências, reflow do
  terminal só depois que o tamanho assenta).
- Sem GTK/libadwaita: listas, menus e widgets são `div()` do GPUI; kit de UI próprio.
- Núcleo de domínio puro (`State` + `Event` + `update()` + `Command`), I/O executado pelo `Root`;
  nenhuma crate de baixo conhece GPUI.
- Terminal é adaptador, não emulador: quem interpreta escape sequence é o `ghostty-vt`.

Cortes da v1 (decididos, fora de escopo): SSH remoto, forges (PR/checks/merge), inspetor de
arquivos, licença, updater, analytics/crash reporting, catálogo de editores externos, docking em
janela separada.

Em aberto: renderização de blocos de texto colorido (diffs, arquivos, marcação de agente) no
terminal do app ainda não reproduz a estilização que TUIs de agente mostram; IME para CJK ainda
não existe.

## Brand Commitments

- Nome: **arapua** (minúsculo), de *arapuá* (*Trigona spinipes*), a abelha sem ferrão que trabalha em
  enxame; o produto é vários agentes em paralelo sob um comando.
- Marca: favo ligado por grafo; três hexágonos unidos por uma linha fina em “Y”.
- Ícone âmbar `#F2A33C` sobre tile `#0E0E10`; mark monocromático em `currentColor`.
- Toda logo precisa: ler a 16px, funcionar em 1 cor e não depender de texto.
- Idioma: mensagens de UI em pt-BR; nomes de código em inglês.

## Evidence on Hand

- `specs/001-arapua/` — contrato de produto (`spec.md`), conceitos e arquitetura, interface e
  aparência, funcionalidades, dados/persistência, integrações/protocolos, porte e stack, GitHub por
  projeto, fidelidade do terminal, testes.
- `README.md`, `AGENTS.md`, `docs/` (desenvolvimento, desempenho).
- `branding/` — `arapua-icon.svg`, `arapua-mark.svg`, `preview.html`, `README.md`.
- Código em `crates/` (arapua, control, core-state, git-repo, persistence, sessions, terminal) e
  `vendor/xattr/`.

## Product Principles

1. **O terminal é o produto.** Fidelidade e velocidade (60 fps) vêm antes de qualquer recurso novo.
2. **Nada se perde.** Sessões, layout, diretório e conversa do agente reatam depois de fechar,
   reiniciar ou cair a conexão.
3. **Estado legível de relance.** Um badge por agente, notificação por worktree, sem ruído.
4. **Tudo alcançável sem mouse.** Atalho, paleta e CLI cobrem a mesma ação; o que não cabe numa URL
   não cabe no CLI.
5. **Contenção visual.** Cor e medida saem do tema; a UI é precisa e discreta, como convém a uma
   ferramenta de trabalho.

## Accessibility & Inclusion

- Teclado primeiro: toda ação tem `Ctrl+Alt+…`, paleta ou CLI; tooltips mostram o atalho.
- UI em pt-BR, com acentuação e dead keys do teclado brasileiro tratadas no terminal.
- IME para CJK ainda não existe no app (lacuna conhecida).
- Sem padrão de acessibilidade formal (WCAG/ARIA) declarado até agora; o GPUI não traz árvore de
  acessibilidade.
