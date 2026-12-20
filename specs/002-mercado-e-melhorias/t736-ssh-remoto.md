# T736 — Spike: SSH remoto

**Status**: spike concluído; implementação adiada. Nada de SSH entrou no app nesta rodada.

## O que foi verificado neste ambiente

- `ssh` existe no sistema (`OpenSSH` cliente); não há host remoto configurado nem `sshd` local
  neste ambiente de desenvolvimento, então não foi feito um teste ponta a ponta com servidor
  remoto.
- O contrato local que o SSH teria de preservar está coberto pelos testes atuais: o leitor passivo
  lê `OSC 7`, `OSC 9`, `OSC 3008`, `OSC 7501` e `133` de um stream de socket
  (`sessions::passivo`/`osc`), e o emulador roda inteiro dentro da aba.

## Arquitetura mínima se for retomado

1. **Transporte**: a aba continua sendo uma PTY local; o processo dela seria
   `ssh -tt host -- zmx attach app-<id>`, com `ControlMaster`/`ControlPersist` por host para
   multiplexar o túnel e evitar um handshake por aba. `zmx` é o mesmo daemon local, então a sessão
   sobrevive à queda do SSH e o reattach é idempotente.
2. **Stream e presença**: `OSC 3008/7501/7` viajam no tty do SSH sem mudança no scanner local. O
   hook do agente remoto precisa ser instalado no host (`arapua agents install` remoto) e o
   `ARAPUA_SURFACE_ID` precisa ser injetado no comando remoto, porque `SendEnv` depende de
   `AcceptEnv` no `sshd` e não é confiável.
3. **Limites locais**: o arapua não pode tratar caminho remoto como local. `git worktree list`,
   inspetor git, revisão, checkpoints, scripts, conversas, uso de tokens e contas por projeto
   precisariam de um modelo explícito de worktree remota e de um agente auxiliar no host. Sem isso,
   qualquer um desses recursos falharia ou apontaria para arquivos errados.
4. **Segurança e política**: o host e o comando remoto não podem vir de payload de OSC; a conexão
   seria configurada por repositório, com `BatchMode`/`StrictHostKeyChecking` documentados e o
   mesmo crivo de ações sensíveis do CLI local.

## Decisão

O custo atravessa sidebar, layout, git, scripts, revisão, checkpoints, sessões e credenciais — não
cabe no "sob demanda" sem antes fechar o loop local. Fica registrado como desenho de retomada;
nenhum subcomando, flag ou tela de SSH foi criado agora.
