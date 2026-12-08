# Conta do GitHub por projeto

Um repositório pode estar em duas contas do `gh` ao mesmo tempo (a corporativa e a pessoal). O
arapua deixa o **repositório** escolher a conta, e cada terminal daquele projeto nasce com o
contexto dela: `gh` (PR, issue, release), push HTTPS e autor do commit.

## Por que env, e não `gh auth switch`

`gh auth switch` é global: trocar no terminal da worktree A trocaria também a B, e o estado fica
fora do app (qualquer `gh auth switch` feito à mão muda o resultado do próximo terminal). O `gh`
respeita `GH_TOKEN` no ambiente, e o credential helper do git (`gh auth git-credential`, instalado
pelo `gh auth setup-git`) também — conferido: com `GH_TOKEN` setado o helper devolve
`username=x-access-token` e o token, em vez do login ativo. Então a conta vira **propriedade da
sessão**, não do usuário.

Variáveis injetadas no processo da PTY (`app/controle.rs::ambiente_da_sessao`):

| Variável | Valor |
|---|---|
| `GH_TOKEN` | token da conta (`gh auth token --user <login>`) |
| `GIT_AUTHOR_NAME` / `GIT_COMMITTER_NAME` | nome do perfil (`gh api user`), caindo no login |
| `GIT_AUTHOR_EMAIL` / `GIT_COMMITTER_EMAIL` | email do perfil; se for privado, `<id>+<login>@users.noreply.github.com` |

A identidade é o que faz o commit sair no nome da conta sem tocar em `git config` nenhum — e sem
sobrescrever o `user.email` do repositório, porque `GIT_AUTHOR_*` vale só para aquele processo.

## Onde a escolha mora

`$XDG_CONFIG_HOME/arapua/github.json` (`persistence::github::Contas`):

```json
{ "contas": { "/home/ana/api": "ana-corp", "/home/ana/notas": "ana-pessoal" } }
```

A chave é a **raiz do repositório**: todas as worktrees dele herdam a conta. Só o login vai para o
disco; o token é lido do `gh` numa thread e fica só na memória do processo. **Quais** tokens o boot
lê: só os dos logins que algum repositório escolheu (mais a conta ativa) — abrir keyring e chamar a
API do GitHub para conta que ninguém usa é caro; o card da conta, ao abrir, relê todas. Arquivo
ausente, torto ou com caminho desconhecido não derruba nada: o repositório cai na conta ativa do
`gh` (é o mesmo comportamento de quem nunca escolheu).

Escolher uma conta **sem token na mão** não grava nada: o card espera a leitura em segundo plano e
só então aplica. Se o `gh` recusar (`gh auth login` pendente, token revogado), a escolha não é
aplicada e o erro vai para a barra de status — a alternativa era gravar uma conta que a próxima aba
não conseguiria usar e nascer com a ativa em silêncio.

## Na tela

- **Chip na barra de título**, à direita, antes do botão de rodar: ícone do GitHub + login. Texto
  pleno quando o projeto tem conta escolhida; tom suave (`text_muted`) quando é a conta ativa do
  `gh` (herdada) ou quando a escolhida **não tem token** (aí o tooltip diz que as abas vão usar a
  ativa). Só aparece para repositório git com worktree em foco.
- **Clique** abre o card ancorado abaixo, uma linha por conta logada (`✓` na escolhida, `ativa do
  gh` na ativa) e, quando há escolha fixa, `seguir a conta ativa do gh`. Com conta escolhida, o
  card termina em `commits saem como <nome> <email>`: é o autor que a env aplica, e ver isso evita
  a surpresa de assinar um commit com outro nome.
- A escolha **não** mexe no `gh` do sistema: fora do arapua a conta ativa continua a mesma.

## Limites conhecidos

- **Aba aberta mantém a conta com que nasceu.** Env de processo não muda por fora; a escolha vale
  para a próxima aba/pane. Sessão retomada do `zmx` (hibernação, restart do app) também mantém a env
  da criação — para a conta nova, feche a aba e abra outra.
- **Remote SSH** não consulta token: a conta não tem efeito (seria chave por projeto, outra
  feature). Todas as contas do `gh` desta máquina são HTTPS.
- `GH_TOKEN` atende `github.com`; GitHub Enterprise Server fica com a conta ativa.
- Token vencido: relido a cada boot (só das contas em uso) e ao abrir o card da conta; se o `gh`
  recusar, o push falha com 401 e vale reabrir a aba depois de `gh auth login`. A aba que nascer
  sem token usa a conta ativa e o chip avisa; o log diz qual conta ficou de fora.
- O nome do commit vem do perfil do GitHub, não do cadastro interno da empresa — o email do perfil
  (`nome+SSSP@sp.senai.br`, no caso da conta corporativa) é o que atribui o commit.
- O token fica visível em `/proc/<pid>/environ` para o próprio usuário e para os filhos da aba —
  inclusive um script do repositório. Não é gravado em disco pelo app.

## Validação

`make check` cobre o parse (`github::contas_de_json`, `identidade_de_json`), o `github.json` e o
ambiente montado. O resto é à mão, com o app aberto:

```sh
make dev                                  # chip mostra a conta ativa do gh
# escolher a conta no chip, abrir aba nova e conferir:
gh api user --jq .login
git config user.email                     # não muda: a env é que manda no commit
git commit --allow-empty -m teste && git log -1 --format='%an <%ae>'
# o caminho sem token (é o que os testes não alcançam):
gh auth logout --user <login>             # com a conta escolhida no github.json
git log -1 >/dev/null                     # o push falha com 401, o chip avisa e o log diz por quê
```
