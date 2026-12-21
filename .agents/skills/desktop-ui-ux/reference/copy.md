# Copy de interface (UX writing)

A interface fala com o usuário o tempo todo: rótulos, títulos, ajuda, vazios, erros, toasts,
confirmações, tooltips, notificações. Escreva para a pessoa realizar a tarefa — curto, concreto,
consistente com o vocabulário do domínio.

## 1. Princípios

- **Linguagem do usuário**, não jargão interno nem nome de código. Termos do domínio inevitáveis
  ganham explicação inline/ajuda.
- **Ação = resultado.** O rótulo do botão diz o que acontece ("Apagar worktree", "Abrir
  repositório", "Criar aba") — não "OK", "Sim", "Enviar" ou "Continuar" quando há consequência.
- **Mesma palavra até o fim:** botão "Apagar worktree" → diálogo "Apagar worktree" → toast
  "Worktree apagada". Não troque por sinônimo no meio do fluxo.
- **Conciso e escaneável:** uma ideia por frase; frases curtas; primeira palavra carrega a
  informação; sem cortes que mudem o sentido; sem explicação óbvia.
- **Tom calmo e direto:** neutro, útil, sem culpar o usuário, sem exclamações ornamentais, sem
  humor forçado em erro/perda de dados. Sem "Ops!", "Ah não!" ou jargão de marketing.
- **Consistência de capitalização:** escolha um guia por produto (sentence case em frases/
  descrições/títulos; rótulos de menu/botão conforme guia) e mantenha em todo lugar. Curto e
  consistente importa mais que qual guia foi escolhido. Um idioma por app (pt-BR ou o do brief).
- **Orientado à tarefa na ajuda:** diga o que fazer, passo a passo; títulos por pergunta/tarefa,
  não por nome de feature; docs pesquisáveis.
- **Localizável:** frases completas com placeholders nomeados (`{nombre}`, `{count}`), regras de
  plural/concordância, sem concatenar fragmentos; prever +30–40% de comprimento; sem abreviação
  sem expansão; datas/números/moeda via locale.

## 2. Por tipo de mensagem

| Contexto | O que escrever | Evitar |
|---|---|---|
| Título de tela/painel | Substantivo do domínio curto ("Worktrees", "Notificações") | Nome do app repetido, frase longa |
| Botão | Verbo+objeto específico ("Salvar alterações", "Fechar outras") | "OK", "Sim", "Enviar", "Continuar" genérico |
| Botão que abre passo | Verbo + `…` ("Exportar…", "Escolher pasta…") | `...` três pontos, elipse em ação imediata |
| Aba/rail | 1–2 palavras, parte útil primeiro, sem truncar o sentido | Frase, nomes parecidos |
| Campo | Label descrevendo o dado; ajuda curta; placeholder de exemplo | Placeholder como único label |
| Tooltip | Nome da ação + atalho quando existir | Tooltip como única explicação |
| Erro de campo | O que está errado + como corrigir, junto ao campo ("E-mail precisa conter @") | "Entrada inválida", código cru, culpar usuário |
| Erro de operação | O que falhou + por que (se útil) + o que fazer ("Não foi possível abrir o projeto: caminho não existe. Verifique o caminho e tente de novo.") | "Algo deu errado", stack trace, "Contate o suporte" sem ação |
| Confirmação destrutiva | Título com o fato, corpo com a consequência/dados afetados, botão com verbo específico, Cancelar claro | "Tem certeza?", "Sim/Não", default destrutivo |
| Toast de sucesso | Curto, passado, específico ("Worktree criada") | Discurso de marketing, confete textual |
| Toast com ação | Ação explícita ("Removido · Desfazer") + tempo suficiente | Ação ambígua, sumir em 2 s |
| Carregamento | Gerúndio específico ("Criando worktree…", "Atualizando…") | "Carregando…" genérico sem contexto, barra de progresso fake |
| Vazio de primeira vez | O que é, por que importa, como começar (1 ação primária) | Ilustração gigante sem ação, tour obrigatório |
| Vazio por busca/filtro | Diga que o filtro/busca causou e ofereça limpar/ajustar ("Nenhum resultado para "x". Limpar busca") | "Nada aqui" |
| Vazio de erro | Distinguir de vazio: "Não foi possível carregar X" + tentar de novo + motivo | Mostrar empty state igual ao vazio real |
| Banner | Estado persistente, causa e ação ("Sem conexão. Suas alterações serão sincronizadas quando voltar.") | Aviso que nunca some sem saída |
| Notificação | Evento de sistema que o usuário pediu para saber, conciso, agrupável | Marketing, propaganda, urgência falsa |
| Ajuda contextual | 1–2 frases + como fazer; link para mais | Manual inteiro no tooltip |

## 3. Perguntas para revisar um texto

1. Quem lê? O termo é do domínio dele ou do código?
2. Qual é a ação? O botão diz o resultado? O erro diz como corrigir?
3. Dá para cortar metade sem perder o sentido?
4. O mesmo conceito tem o mesmo nome em toda a tela/fluxo?
5. O tom está calmo (sem culpa, sem drama, sem marketing)?
6. Funciona se o texto crescer 40% ou for traduzido? Placeholder/plural corretos?
7. O texto é necessário agora ou pode ficar em ajuda/popover?
8. Contraste/legibilidade: texto não está truncado de forma essencial nem em fonte pequena.

## 4. Padrões por estado

- **Loading:** diga o que está acontecendo; não invente porcentagem; não diga "Carregando…" se pode
  dizer "Lendo histórico do git…"; botão vira gerúndio e bloqueia clique repetido.
- **Sucesso:** discreto; não interrompa com modal para ação rotineira; use toast/status.
- **Erro:** persistente quando exige ação; específico; sugere recuperação (tentar de novo, abrir
  caminho, copiar diagnóstico, verificar permissão); preserva entrada; foco no campo em erro.
- **Confirmação:** só destrutivo/irreversível; verbo específico; consequência; default seguro;
  Cancelar sempre possível; `Esc` cancela.
- **Undo:** "Desfeito"/"Desfazer" claro; informa por tempo suficiente (6–8 s, pausa no hover/foco).

## 5. Anti-padrões

- "OK/Sim/Não" para ações com consequência; "Enviar" para salvar local; "Continuar" sem dizer o que
  continua.
- "Algo deu errado", "Erro inesperado", mensagem genérica que não diz causa nem ação; código de
  erro sozinho; culpar ("Você digitou errado").
- Três pontos `...` no lugar de `…`; elipse em "Sobre"/"Configurações"; ponto final em botão/rótulo.
- ALL CAPS em textos; exclamações; tom publicitário/marketing dentro do app; emoji como ícone.
- Misto de idiomas; concatenar frases/plurais; abreviações sem explicação; jargão interno.
- Toast de erro crítico que some; confirmação repetida para ação reversível; texto que exige
  lembrar do passo anterior.

## 6. Checklist

- [ ] Ação nomeia o resultado; mesmo termo no botão, diálogo, toast e ajuda.
- [ ] Erro diz o que houve + como corrigir, junto à causa; preserva trabalho; sem culpar.
- [ ] Vazio distingue "sem dados", "sem resultado", "carregando" e "falhou", com ação própria.
- [ ] Loading em gerúndio específico; sem progresso falso; sucesso discreto.
- [ ] Confirmação só no irreversível, com verbo específico e default seguro; resto tem undo.
- [ ] `…` correto; sentence case consistente; sem ALL CAPS/emoji/jargão/marketing.
- [ ] Textos localizáveis: chaves, placeholders, plural, comprimento +40% testado.
- [ ] Texto essencial legível (≥11–12 px, contraste AA) e não truncado sem acesso completo.
