# Primeiro uso, empty states e ajuda

O objetivo é chegar ao "aha" rápido: o usuário entende o que é, faz a primeira ação e vê o
resultado. Ajuda fica no contexto, não em tour obrigatório.

## 1. Primeiro uso

- **Sem tutorial modal longo nem carrossel.** Se precisar de boas-vindas, é uma tela/estado
  simples com **uma ação primária** ("Abrir repositório") + 1–2 alternativas + 1 frase do que
  acontece.
- **Aprender fazendo:** tela inicial com estado vazio útil e ação óbvia; dicas contextuais curtas
  no ponto de uso (tooltip/popover/hint dismissível); tour guiado só se opcional, curto (3–7
  passos, orientado à tarefa) e pulável; não repetir depois de dispensado/pulado.
- **Não peça decisões de estética/config no onboarding** (tema, fonte, layout): use defaults/sistema
  e deixe Ajustes acessível. Prepare o ambiente quando possível (ex.: detectar config existente,
  importar); nunca obrigue escolher 10 opções antes de começar.
- **Progresso de configuração só se necessário:** checklist curto 2–4 itens, pulável, que some ao
  concluir; mostrar estado concluído; persistir por usuário/versão.
- **Preservar a possibilidade de pular/voltar:** Esc/skip funciona; nenhum passo esconde a saída;
  nunca cobrir a única ação.

## 2. Empty states (os 5 tipos)

| Tipo | Quando | Conteúdo | Exemplo |
|---|---|---|---|
| **Primeira vez** | Nada criado ainda | O que é, por que importa, 1 ação primária (+ secundária), ajuda curta | "Nenhum repositório aberto. Abra uma pasta para começar." + [Abrir repositório] |
| **Limpo pelo usuário** | O usuário removeu tudo | Neutro, curto, lembre como criar | "Nenhuma aba aberta. Nova aba para começar." + [Nova aba] |
| **Busca/filtro sem resultado** | Há dados, filtro escondeu | Diga que é o filtro/busca e ofereça limpar/ajustar | "Nenhum resultado para "foo". [Limpar busca]" |
| **Permissão/contexto** | Falta seleção/permissão | Explique o que falta; guie quando possível | "Selecione um repositório para ver worktrees." |
| **Erro** | Carga falhou | Não pareça vazio: causa + tentar de novo/ajuda | "Não foi possível ler o repositório. [Tentar de novo]" |

Regras:
- Um empty state = ícone/pequena ilustração (opcional) + título curto + descrição de 1–2 frases
  + **uma** ação primária (botão claro, não link escondido). Sem 3 CTAs competindo, sem formulário
  gigante, sem tom marketing.
- Distinguir "ainda não carregou" de "vazio de verdade" e "falhou" — cada um tem visual e texto
  próprios; nunca mostre empty state enquanto carrega ou após erro.
- Empty state bom ensina o próximo passo e, quando útil, oferece template/exemplo/modelo.
- Em painéis secundários (inspetor, busca), vazio pode ser só uma linha neutra sem ilustração.

## 3. Ajuda e documentação

- **Contextual primeiro:** tooltip com ação+atalho; texto de apoio em campo não óbvio; link "saiba
  mais" curto quando o conceito é novo; help de atalhos/cheatsheet acessível (`F1`/`?`/menu).
- **Docs pesquisável e por tarefa:** títulos com o objetivo do usuário; passos concretos;
  escaneável; busca; exemplos; acessível a partir do app (ajuda/menu) sem sair do contexto.
- **Palette e comandos como ajuda:** itens desabilitados explicam o motivo; busca encontra comandos
  e configurações; labels consistentes com a UI.
- **Dicas progressivas:** mostre feature avançada quando o contexto pedir (ex.: primeira vez que
  uma condição ocorre), com dismiss e sem repetição; nunca "novidade!" persistente ou badge
  decorativo.
- **Mensagem de erro é documentação:** o que falhou + por quê + o que fazer; link para diagnóstico
  só se necessário.

## 4. Medição

- Defina o **aha moment** e a primeira ação que leva a ele; meça se o usuário chegou lá sem ajuda.
- Instrumente apenas eventos necessários (e opt-in/respeitando privacidade); não transforme
  telemetria em bloqueio ou nag.
- Teste com 3–5 pessoas novas realizando a tarefa em voz alta; considere hesitações, erros e
  abandono. Ajuste o vazio/onboarding a partir do que falhou.

## 5. Anti-padrões

- Tour modal obrigatório de 8 passos; slideshow de features; popover atrás de popover.
- Onboarding que pede tema/fonte/preferências antes de deixar usar; login obrigatório sem razão.
- Empty state com ilustração gigante e 3 CTAs; texto genérico "Nenhum dado" sem ação.
- Mostrar empty state quando a chamada falhou ou ainda está carregando.
- Ajuda só em site externo sem link/contexto; tooltip como única explicação; texto de ajuda
  ilegível/cortado.
- Pedir a mesma informação de novo; não lembrar que o usuário já pulou o tour.

## 6. Checklist

- [ ] Primeira execução tem uma ação primária óbvia e nenhum tour bloqueante.
- [ ] Empty states tipados corretamente (primeira vez, limpo, filtro, permissão, erro), com
      título + descrição curta + 1 ação principal.
- [ ] Vazio ≠ carregando ≠ erro (visual, texto e ação distintos).
- [ ] Ajuda contextual (tooltip/hint/link) nos pontos de decisão; docs pesquisável acessível pelo
      app; cheatsheet de atalhos.
- [ ] Dicas são dismissíveis, não repetem e não competem com a tarefa.
- [ ] Onboarding não pede preferências estéticas; defaults bons e Ajustes acessível.
- [ ] Conteúdo localizado, legível, com contraste AA e escala 200% ok.
- [ ] Tarefa primária concluível por usuário novo sem manual (teste rápido, se possível).
