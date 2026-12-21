# `harden` — erros, entradas hostis, i18n e resiliência

Objetivo: deixar a UI previsível quando algo dá errado, quando a entrada é hostil ou quando o
contexto muda (idioma, escala, DPI, operação interrompida), sem perder dados. Leia
`reference/edge-cases.md` e `reference/copy.md`.

## Processo

1. **Mapeie os caminhos de falha:** operações de I/O (arquivo/disco/rede/git/processos/portal),
   escrita de config/estado, permissões, caminho inexistente, corrupção de dados, timeout,
   cancelamento, processo que morre, atualização, segunda instância, suspender/retomar.
2. **Regras de arquitetura:** nenhum I/O/cálculo pesado na thread de UI; operação longa com
   feedback proporcional e cancelamento/recuperação; clique repetido bloqueado; escrita atômica;
   falha parcial **preserva estado bom** (não liste vazio/limpe layout/sessões); config inválida cai
   em default com aviso; nenhum panic/crash por entrada; recuperação visível; dados do usuário
   nunca descartados sem confirmação/backup.
3. **Erros e validação:** validação inline com causa + correção; preserva entrada; foco no campo em
   erro; erro de sistema com linguagem plana + ação (tentar de novo/abrir caminho/copiar
   diagnóstico); erro crítico persistente e anunciado; sem stack trace/código cru na UI; tom sem
   culpa; nada de "contate o suporte" sem ação.
4. **Conteúdo hostil:** 0/1/muitos (100–10.000), nomes longos (`…` + tooltip/valor completo, layout
   não explode), RTL/CJK/emoji, acentos, espaços à direita, colagem multilinha normalizada em campo
   de uma linha, caminhos com espaço/`~`, números extremos, duplicidade/idempotência, edição
   concorrente/arquivo alterado por fora (aviso+recarregar/sobrescrever seguro).
5. **Interação e tempo:** drag cancela com Esc e não perde dados; tooltip hoverable/dispensável;
   toast pausa no hover/foco, fecha manual, não cobre conteúdo crítico; diálogo Esc/Sem default
   destrutivo; estado preservado ao trocar de janela/aba, suspender/retomar/minimizar; atalhos não
   disparam em IME e não roubam conteúdo; captura de atalho sempre restaura.
6. **I18n/RTL e escala:** strings externalizadas (se multi-idioma), placeholders/plural/declinação,
   +30–40%, pseudolocale, layout lógico, ícones direcionais espelhados, datas/números/moeda por
   locale, IME/dead keys/ABNT2, fonte 200% sem corte, janela estreita reflow.
7. **Testes/verificação:** unitários para validação/parsing tolerante/colagem/estado; testes de
   erro para I/O (tempdir/fake) garantindo "nada perdido + UI não travou"; manual para suspender/
   retomar, DPI/monitor, cancelar/fechar no meio, IME/RTL; **declarar o que não foi testado**.

## Regras

- Não esconda erro atrás de "tentar de novo" em loop silencioso; não perca dados digitados; não
  faça retry infinito; não bloqueie a UI para operação em background.
- Não use catch genérico que engole erro sem aviso; não exponha detalhe técnico como mensagem
  principal; não apague arquivo do usuário sem backup/confirmação.
- Preserve dados existentes ao migrar formato; leia tolerante e grave seguro.

## Saída

Mapa de falhas cobertas → comportamento/arquivo, testes adicionados/executados, resultados de
conteúdo hostil/i18n/escala, e o que ficou não verificado.
