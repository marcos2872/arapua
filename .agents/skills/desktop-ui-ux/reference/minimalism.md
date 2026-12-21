# Minimalismo, calma e foco no trabalho

Minimalismo útil é **remover ruído perceptual e decisões**, não capacidade. O objetivo é uma
interface calma, que não dispute atenção com o trabalho e ainda seja fácil de descobrir e usar.

## 1. Fundamentos

- **Calm technology:** a menor atenção possível; informar e criar calma; usar a periferia; comunicar
  sem interromper; funcionar quando falha; quantidade mínima de tecnologia.
- **Default silencioso:** o estado normal não emite sinal; só exceção (erro, conclusão, ação
  requerida) ganha destaque, proporcional à urgência — como uma chaleira que só apita quando ferve.
- **Periferia em vez de centro:** status discreto (ponto, tom, indicador, contador) informa sem
  interromper; popup só para emergência, destruição ou opt-in explícito.
- **O que aparece na primeira tela sinaliza importância.** O essencial fica visível; o resto tem
  porta de entrada nomeada. Esconder sem rota de descoberta não é minimalismo: é recall.
- **Chrome não é lixo, mas custa pixels.** Esconder reduz ruído e cobra descoberta, memória e
  cliques extras. Esconda só o que tem revelação simples, confiável e consistente; mantenha visível
  o que é frequente, essencial ou perigoso.
- **Menos caixas, mais hierarquia:** tipografia, contraste e espaço separam grupos antes de
  bordas, sombras e fundos coloridos. "Estrutura sentida, não vista."
- **Cor contida:** base neutra + 1 acento para ação/seleção/estado; cor semântica só para status.
- **Defaults fortes:** o app funciona bem sem configuração; opções existem para gosto/necessidade
  rara; cada escolha que o sistema pode tomar sozinho é uma decisão a menos para o usuário.
- **A interface ensina no contexto:** progressive disclosure, dicas no ponto de uso, ajuda
  pesquisável; nada de tutorial obrigatório longo.

## 2. Onde colocar cada coisa (mínimo que funciona)

**Visível na primeira camada:** ação primária da tela; navegação principal; estado essencial
(onde estou, o que está aberto, não salvo, erro, progresso, conexão); ações frequentes; perigo
iminente. **Periferia:** indicadores de status, presença, progresso discreto, contagem de não
lidos. **Sob demanda:** ações secundárias/raras, opções avançadas, metadados, filtros avançados,
painéis auxiliares, configurações. **Só em caso de exceção:** modal, notificação intrusiva, toast
com ação, destaque forte.

| Ação/tipo | Lugar primário | Alternativa | Evitar |
|---|---|---|---|
| Principal da tela | Botão primário visível no contexto | Atalho | Esconder em menu/paleta |
| Secundária frequente | Toolbar/ícone com tooltip | Menu/contexto | 5 botões de mesmo peso |
| De item | 1–2 visíveis + "…" | Botão direito | Hover-only / só-ícone sem nome |
| Rara/destrutiva | Menu/overflow com nome explícito | Contexto | Botão primário, default Enter |
| Configuração | Ajustes (simples) | JSON/CLI (avançado) | Tela principal, duplicada |
| Parâmetro avançado | Seção "Opções avançadas" no formulário | Modal/camada 2 | Primeiro nível |
| Navegação | Sidebar/abas | Paleta/busca | Menu profundo, hamburger em desktop |
| Conteúdo de referência | Painel lateral/popover | Página dedicada | Modal bloqueante |
| Evento de fundo | Indicador/centro de notificações | Toast discreto | Popup para cada evento |
| Ajuda | Tooltip + ajuda contextual | Docs/busca | Manual obrigatório |

## 3. Modo foco / chrome sob demanda

- **Modo foco (Distraction Free/Zen):** opção explícita (menu/atalho) que oculta painéis/abas/
  barras laterais não essenciais e pode centralizar o conteúdo; estado lembrado; saída óbvia (mesmo
  atalho, Esc duplo, botão flutuante); status vital continua visível ou aparece ao tentar sair.
  Não esconda a única ação primária nem transforme foco em modo que exige memorizar como voltar.
- **Chrome sob demanda:** ações de linha aparecem no hover/foco, mas também existem em menu de
  contexto/paleta/atalho; nunca a única via. Painéis auxiliares colapsam para um botão/ícone com
  rótulo acessível; colapso lembrado por contexto.
- **Foco visual:** em vez de esconder tudo, reduza contraste/saturação do que não é foco (painel
  inativo, parágrafo atual) mantendo legibilidade AA no conteúdo ativo e status visível.
- **Regra de esconder (as 7 perguntas):** (1) é usado na tarefa principal agora? (2) a tarefa falha
  sem isso? (3) é diário ou raro? (4) depende de outra escolha? (5) é perigoso/irreversível? (6) é
  autoexplicativo ou precisa de ajuda? (7) existe caminho previsível para reabrir? Se (1)/(2)/(3)
  sim → visível; se (4) → disclosure condicional; se (5) → visível ou claramente nomeado com
  proteção; resto → secundário com porta nomeada.
- **Riscos a testar:** descoberta (como sei que existe?), memória (como invoco?), custo (quantos
  cliques/teclas a mais?), status (o que deixei de ver?), acessibilidade (funciona por teclado/leitor
  de tela?), recuperação (como volto?). Se esconder custa mais que o ruído que remove, não esconda.

## 4. Atenção, notificações e interrupções

- Escolha o canal: **indicador** (estado passivo no objeto), **validação** (erro de entrada, com
  correção), **notificação** (evento de sistema). Não use notificação para o que é indicador, nem
  toast para erro de validação.
- **Níveis de urgência honestos:** passivo (ver depois), ativo (evento padrão), sensível ao tempo
  (agora/próximas horas), crítico (saúde/segurança — raríssimo). Nunca use urgência alta para
  coisa banal; marketing só com opt-in e nunca como sensível a tempo.
- **Agrupe e silencie:** atualize o mesmo objeto/ID em vez de criar N entradas; resumo/centro com
  histórico; DND global e por categoria; notificação repetida para a mesma coisa leva a desligar
  todas. Em primeiro plano, prefira indicador/listagem discreta a popup.
- **Nunca "nag":** não repita pedido ignorado, não mostre o mesmo aviso de novo, não interrompa
  para confirmar rotina; não use o app como canal de marketing.
- **Erro crítico não desaparece:** toast transitório só para confirmação/aviso leve; erro que
  exige ação fica em banner/inline/histórico e é anunciado. Se o app falhar, diga e ofereça saída.
- **Respeite o tempo:** toast com ação 6–8 s e pausa no hover/foco; sem time limit em diálogo
  crítico; auto-dismiss nunca para informação essencial; sempre permita fechar/fechar tudo.

## 5. Undo, confirmação e prevenção

- Ação reversível → **Desfazer** (toast 6–8 s, pausa no hover/foco, armazena o necessário para
  reverter de verdade), sem diálogo.
- Irreversível/alto impacto → confirmação curta e específica: título com o fato, corpo com a
  consequência, botão com verbo ("Apagar projeto"), default seguro (Cancelar), Esc cancela, Enter
  não dispara destrutivo. Se o dano é muito alto, confirmação proporcional (digitar nome).
- **Confirmação para tudo é anti-padrão:** vira "roadblock" e treina clicar sem ler.
- Prefira prevenir: desabilitar com motivo, validar inline, separar ações destrutivas, defaults
  seguros, rascunho/auto-save, aviso de alterações não salvas.

## 6. Catálogo de padrões minimalistas

| Padrão | Quando usar | Trade-off / como manter descoberta |
|---|---|---|
| Foco visual (desvanecer o resto) | Escrita, leitura, edição, painéis divididos | Mantenha contraste AA no ativo e status visível; estado reversível/automático |
| Modo foco | Tarefa longa de leitura/escrita, apresentação | Opção explícita, saída óbvia, preferência lembrada, status vital preservado |
| Chrome sob demanda | Ações secundárias de item/linha | Também em contexto/paleta/atalho; foco de teclado revela ações |
| Campos avançados recolhidos | Formulário com defaults e opções raras | Gatilho com rótulo concreto ("Opções avançadas"); ≤2 níveis; frequente sempre visível |
| Command palette/busca | Muitas ações e lugares; power users | Complementa UI visível; nomes consistentes; atalho visível; não é só-atalho |
| Menu contexto/overflow | Ações raras/destrutivas em itens | Ação principal visível; "…" com tooltip; funciona por teclado |
| Sidebar colapsável | Tela dividida, foco no conteúdo | Botão/atalho visível; item ativo reconhecível; estado lembrado |
| Hierarquia por tipo/espaço | Quase sempre; listas e painéis | Não perca contraste/legibilidade; combine peso + espaço, não só cor |
| Cor contida | Sempre em ferramenta de trabalho | Acento só para ação/estado; tokens documentados |
| Motion discreto | Mudança de estado espacial | Curto, funcional, reduced motion; não é único sinal |
| Empty state calmo | Primeira vez, busca sem resultado | Uma ação primária; distinguir vazio de erro; ajuda curta |
| Onboarding progressivo | Features novas/complexas | Dica contextual no ponto de uso; dispensável; não repetir |
| Defaults fortes | Todo app | Documentar default; permitir mudar/restaurar; opções como exceção |
| Notificações agrupadas | Eventos de fundo | Centro com histórico; DND; erro crítico não é toast |
| Layout centrado/medida | Leitura/escrita, monitores largos | Não use em tabelas densas; preserve chrome previsível |

## 7. Anti-padrões de poluição

1. Chrome obeso e acumulado (barra + toolbar + abas + subtoolbar + status + sidebars).
2. Toolbar lotada, ícones sem rótulo, tudo com o mesmo peso.
3. Badges decorativos/ícones coloridos em excesso — badge deixa de significar não lido.
4. Banner/chamada constante, aviso que nunca some, "novidade!" persistente.
5. Notificação a cada evento, toast para tudo, atualização que realerta, urgência falsa.
6. Modal/confirmação para ação rotineira; "tem certeza?" repetido.
7. Empty state ruidoso (ilustração enorme + 3 CTAs + tour) ou falso (erro mostrado como vazio).
8. Onboarding obrigatório longo; tutorial modal que ninguém retém.
9. Esconder capacidade crítica sem rota alternativa (hamburger no desktop, ação só em hover).
10. Modos demais sem sinalização; usuário não sabe em qual está nem como sair.
11. Contraste fraco como "minimalismo" (cinza claro sobre branco/cor).
12. Bordas/divisores em excesso; cada linha em uma caixa; cards dentro de cards.
13. Hierarquia só por cor; estado/erro/seleção sem forma/ícone/texto.
14. Densidade sem respiro ou espaço decorativo empurrando conteúdo útil para longe.
15. Motion chamativo/loop decorativo.
16. Status invisível para "parecer limpo" (não salvo, progresso, erro, conexão).
17. "O usuário configura" como desculpa para default ruim (complexidade empurrada ao usuário).
18. Erro/tutorial que exige memória: mensagem genérica, código sem explicação, aviso que some.

## 8. Checklist — a tela está calma sem perder função?

**Foco e hierarquia**
- [ ] Em 3 segundos identifico a tarefa primária e a ação principal.
- [ ] Existe uma ação primária dominante por contexto; conteúdo domina área/contraste.
- [ ] Hierarquia em ~3 níveis claros; navegação/metadados recuam.

**Ruído**
- [ ] Removi elementos decorativos sem função (bordas, sombras, ícones, badges, textos repetidos).
- [ ] Cada linha/cartão precisa de caixa? Dá para separar por espaço/contraste?
- [ ] Acento só em ação/seleção/foco/estado; estado de repouso silencioso.

**Densidade e respiro**
- [ ] Densidade adequada à tarefa (denso sem apertar, espaçoso sem desperdiçar).
- [ ] Agrupamento por proximidade/região claro sem linhas; espaço usado para hierarquia.

**Descoberta e memória**
- [ ] Toda ação escondida tem porta previsível e funciona sem hover/gesto/botão direito.
- [ ] Consigo descobrir sem saber atalho e executar sem mouse; rótulos descrevem resultado.
- [ ] Se há modo foco, entrar/sair é óbvio e a escolha é lembrada.

**Estado e atenção**
- [ ] Estado essencial visível de relance (aberto, não salvo, progresso, erro, conexão).
- [ ] Notificações proporcionais à urgência, agrupadas, com histórico e DND/silenciar.
- [ ] Erro persistente e acionável; validação diz como corrigir; confirmação só no irreversível.
- [ ] Nenhum nag, marketing disfarçado ou urgência falsa.

**Resiliência e acessibilidade**
- [ ] Contraste, foco, teclado, alvos e leitor de tela funcionam com o chrome mínimo.
- [ ] Cor não é o único sinal; empty state distingue vazio de erro; falha deixa estado utilizável.
- [ ] Reduced motion respeitado.

**Aprendizado**
- [ ] Usuário novo entende a tela sem tutorial obrigatório; dica contextual no ponto de uso.
- [ ] Convenções da plataforma respeitadas; avançado em progressive disclosure com rótulo claro.

**Como priorizar:** qualquer falha em foco/hierarquia, estado/atenção, acessibilidade ou ação
escondida sem rota é bloqueador; ruído, densidade, aprendizado e ajustes finos são melhorias
agendáveis. Teste com alguém novo realizando a tarefa em voz alta quando possível.
