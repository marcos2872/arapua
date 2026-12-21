# Casos de borda, erros e resiliência

Apps desktop bons são julgados quando algo dá errado: rede cai, arquivo some, entrada é hostil,
texto não cabe, o usuário interrompe no meio. O app deve continuar previsível e nunca perder
trabalho sem aviso.

## 1. Princípios de robustez

- **I/O nunca congela a UI.** Git, disco, rede, processos, portal e atualizações rodam fora da
  thread de UI; resultado/erro chega ao loop e atualiza o estado com feedback proporcional.
- **Operação longa tem timeout, cancelamento/recuperação e feedback**; bloquear clique repetido;
  preservar dados digitados; permitir tentar de novo.
- **Falha parcial não apaga estado bom.** Ex.: listar worktrees falha → aviso + dados anteriores
  preservados, não lista vazia que apagaria layouts/sessões; carregar config inválida → default +
  aviso, não crash; JSON malformado não derruba o app.
- **Persistência segura:** escrita atômica (temp + rename), snapshot antes de migrar, tolerância a
  arquivo ausente/corrompido/parcial; nunca perder o trabalho do usuário por erro de gravação;
  não sobrescreva dados do usuário sem confirmação/backup.
- **Nada de panic/crash em erro de entrada.** Erro vira mensagem recuperável e estado consistente.
- **Recuperação visível:** dizer o que falhou, o que foi preservado e o que fazer; erro crítico
  persiste até ser resolvido/dispensado, é anunciado (a11y) e não é toast de 5 s.

## 2. Validação e mensagens

- Validação no ponto de entrada com regra clara; inline ao editar/sair; mensagem junto ao campo
  com causa + correção; preserva o valor digitado; foco vai ao campo em erro.
- Validação no submit só para regras que dependem do conjunto; não apague o formulário.
- Restrinja onde der (seletor de data, limite, formato) em vez de só reclamar depois.
- Erro de sistema: linguagem plana, sem stack trace/código cru; se o código/diagnóstico ajuda,
  deixe em "detalhes"/copiar diagnóstico, não como primeira linha.
- Tom sem culpa; sem "Ops"; sem instrução do tipo "contate o administrador" sem ação possível.

## 3. Entrada hostil e conteúdo longo

Teste sempre com:

- listas **0 / 1 / muitos (100–10.000)**; tabelas/árvores com scroll e carregamento incremental.
- nomes muito longos (arquivo, branch, usuário, título): truncar com `…` + tooltip/valor completo;
  layout não explode; em coluna, `flex/min-width:0` equivalente e `flex_none` nas ações.
- texto com acentos/emoji/RTL/CJK; caracteres especiais em busca/filtro; colagem multilinha em
  campo de uma linha (normalizar quebras/tabs em espaço quando fizer sentido); espaços à esquerda/
  direita; caminhos com espaços/`~`/relativos.
- números/quantidades extremos, divisão por zero, lista vazia, intervalo invertido.
- edição concorrente/arquivo alterado por fora (aviso + recarregar/sobrescrever com cuidado).
- operação repetida/dupla (idempotência/botão bloqueado), cancelar no meio, fechar no meio,
  suspender/retomar, janela minimizada.

## 4. I18n, RTL e escala

- Sem strings hardcoded fora de catálogo (quando o produto suporta mais de um idioma); chaves com
  placeholders, plural/declinação por regra; sem concatenar fragmentos.
- Layout lógico (start/end), espelhar ícones direcionais (não logos/checkmarks/relógios), números
  não invertem; terminal/conteúdo do usuário não é espelhado.
- Pseudolocale (+30–40% e acentos) para achar truncamento/quebra; testar alemão/árabe/hebraico/JA;
  altura de linha CJK/árabe.
- Fonte escala até 200% (e fonte do SO): controles/linhas acomodam texto; layout reflui em janela
  estreita (~320 px de conteúdo); não há sobreposição nem corte de ação essencial.
- Datas/números/moeda/fuso via locale; IME/dead keys/ABNT2 compostos sem disparar atalhos; teclado
  virtual (se houver toque) não cobre o campo.
- DPI 125/150/175/200%, fractional scaling (Wayland) e monitores com escalas diferentes; janela
  não fica fora da área visível ao desconectar monitor.

## 5. Interação, tempo e foco

- Drag & drop: cancelar com Esc, soltar em alvo inválido não perde dados, estado de drag limpo em
  blur/cancel/perda de captura, alternativa por teclado/menu para toda ação de arraste.
- Tooltips/popovers: hoverable (ponteiro pode entrar), dispensável (Esc), persistente enquanto
  hover/foco; não cobrem foco nem conteúdo essencial; não são única explicação.
- Toasts: pausam no hover/foco, têm fechamento manual, não cobrem conteúdo crítico, não somem
  antes de leitura de ação (6–8 s com ação); histórico no centro de notificações.
- Diálogos: Esc cancela, Enter não confirma destrutivo, clique fora só se não há dados; foco preso
  e retornado; não abrir diálogo no boot/por evento assíncrono.
- Interrupção: estado preservado ao trocar de janela/aba, suspensão/retomada, minimizar; layout e
  sessões restauram no boot; dados abertos não se perdem.
- Atalhos: não disparam durante IME/composição; ação indisponível deixa a tecla passar ao conteúdo;
  conflito detectado e explicado; captura de atalho limpa bindings e sempre restaura.

## 6. Falhas específicas de desktop

- **Arquivo/config corrompido:** ler tolerante, cair no default, avisar e permitir abrir/corrigir;
  não apagar o arquivo do usuário sem backup.
- **Permissão negada:** mensagem clara com caminho/recurso e como corrigir; não loop de retry
  silencioso.
- **Path inexistente / worktree sumida / repo movido:** aviso e opção de remover da lista ou
  reabrir; não travar nem apagar dados relacionados automaticamente.
- **Processo/sessão que morre:** estado final visível (código/saída), não sumir aba sem aviso;
  preservar histórico/cwd/retomada quando aplicável.
- **Sem rede/offline:** estado visível; operações dependentes de rede não bloqueiam o resto;
  sincronize/retente com aviso; não perca trabalho local.
- **Portal/diálogo do sistema cancelado:** tratar como cancelamento normal, não erro dramático.
- **Atualização do app:** não interromper trabalho; agendar/reiniciar com aviso e estado salvo;
  falha de atualização não corrompe instalação nem settings.
- **Multi-instância:** evitar duas instâncias dividindo estado/sessões; segunda instância entrega o
  pedido à primeira ou avisa; lock/instância única documentada.

## 7. Testes e verificação

- Testes unitários/puros para validação, parsing tolerante, normalização de colagem, formatação,
  state machines de UI e cálculos de layout.
- Testes de erro para operações de I/O (mock/fake ou real em tempdir): caminho inválido, arquivo
  corrompido, timeout, permissão, cancelamento; verificar que nada foi perdido e UI não travou.
- Testes de escala/layout: fonte mínima/máxima, 200%, janela mínima, nomes 200+ chars, 0/1/muitos.
- Manual: suspender/retomar, mudar DPI/monitor, remover monitor, IME, teclado ABNT2/RTL,
  interromper operação, fechar durante gravação.
- Registrar o que não pôde ser testado; nunca declarar "à prova de falhas" sem exercitar.

## 8. Checklist

- [ ] Nenhum I/O na thread de UI; operações longas têm feedback e não bloqueiam o resto.
- [ ] Falha parcial preserva estado bom; config/arquivo corrompido cai em default com aviso.
- [ ] Escrita atômica; sem perda de dados em quit/falha/cancelamento.
- [ ] Erros acionáveis, persistentes quando críticos, anunciados, sem stack trace na UI.
- [ ] 0/1/muitos, nomes longos, RTL/CJK/emoji, colagem e espaços tratados sem quebrar layout.
- [ ] Fonte 200%, janela mínima, DPI e multi-monitor testados.
- [ ] Drag/tooltip/toast/diálogo/atalho têm cancelamento/escape e comportamento previsível.
- [ ] Testes de erro e de conteúdo hostil existem (ou foram executados manualmente e anotados).
