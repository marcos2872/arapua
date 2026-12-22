# Cobertura de testes por funcionalidade

Mapa do que existe hoje e onde está coberto. `make check` roda tudo
(`fmt-check` + `clippy -D warnings` + `cargo test --workspace`).

## core-state (143 testes, `crates/core-state/src/`)

| Funcionalidade | Teste |
|---|---|
| Estado inicial: um painel, uma aba, foco nele | `estado_inicial_tem_um_painel_com_uma_aba` |
| Nova aba entra no fim e é selecionada; numeração por painel | `nova_aba_entra_no_fim_e_ganha_selecao`, `abas_novas_sao_numeradas_dentro_do_painel` |
| Fechar aba seleciona a vizinha anterior | `fechar_aba_selecionada_escolhe_a_anterior` |
| Fechar a última aba mantém painel vazio (estado válido) | `fechar_a_ultima_aba_deixa_o_painel_vazio` |
| Fechar a última aba de um split colapsa a divisão | `fechar_a_ultima_aba_de_um_split_colapsa_a_divisao` |
| Colapso em split aninhado promove o irmão | `fechar_aba_colapsa_split_aninhado` |
| Dividir cria painel com aba e move o foco; preserva abas | `dividir_cria_painel_com_aba_e_move_o_foco`, `dividir_preserva_as_abas_do_painel_original` |
| Ciclo de foco entre painéis, ida e volta | `ciclo_de_foco_percorre_os_paineis_e_volta` |
| Ciclo de abas; no-op com uma aba só | `ciclo_de_abas_anda_e_da_a_volta`, `ciclo_de_aba_com_uma_aba_nao_muda_nada` |
| Abas de painéis diferentes são independentes | `abas_de_paineis_diferentes_sao_independentes` |
| Ajuste de razão do split (horizontal, vertical, aninhado, limites) | `ajustar_split_muda_a_razao_e_respeita_os_limites`, `ajustar_split_vertical_e_aninhado` |
| Ajuste sem split é no-op | `ajustar_painel_sem_split_nao_faz_nada` |
| Cada worktree tem layout e abas próprios (sessões separadas) | `cada_worktree_tem_o_seu_layout_e_as_suas_abas` |
| Abrir repositório emite `LoadWorktrees`; reabrir é idempotente | `abrir_repositorio_emite_comando_de_leitura`, `abrir_o_mesmo_caminho_nao_duplica_e_rele` |
| Worktrees carregadas entram e a primeira é selecionada | `worktrees_carregadas_entram_e_a_primeira_e_selecionada` |
| Recarregar worktrees mantém o id e o layout (a aba/sessão não fica sem dono) | `recarregar_worktrees_mantem_id_e_layout` |
| Worktree que sumiu leva o layout junto e re-seleciona a vizinha | `worktree_que_sumiu_leva_o_layout_junto` |
| Selecionar worktree inexistente é no-op | `selecionar_worktree_inexistente_nao_muda_nada` |
| Buckets: pin vence arquivado, agrupamento | `pin_e_arquivar_movem_a_linha_de_bucket` |
| Colapsar a seção do projeto esconde a lista sem mexer nas worktrees | `colapsar_esconde_a_secao_sem_mexer_nas_worktrees` |
| Colapso lembrado abre só os caminhos gravados (os outros entram colapsados) e ignora caminho que sumiu | `restaurar_colapso_abre_so_os_caminhos_lembrados` |
| Criar worktree: comando com a branch pedida; nome vazio recusado | `criar_worktree_emite_comando_com_a_branch_pedida`, `criar_worktree_sem_nome_e_recusado` |
| Pasta sem git não cria worktree (com mensagem) | `pasta_nao_cria_worktree_e_explica_o_motivo` |
| Apagar worktree emite comando com branch | `apagar_worktree_emite_comando_com_branch` |
| Apagar "worktree" de pasta só sai do app | `apagar_worktree_de_pasta_remove_o_repositorio_sem_chamar_git` |
| Remover repositório conserta seleção e preserva os outros | `remover_repositorio_sai_do_app_e_conserta_a_selecao`, `remover_repositorio_preserva_a_worktree_de_outro` |
| Falha do git vira erro na barra de status | `falha_de_criacao_vira_erro_na_barra_de_status` |
| Nome automático `<adjetivo>-<animal>` determinístico | `crates/core-state/src/names.rs` (2 testes) |
| Restaurar layout reconstrói árvore, abas e foco | `restaurar_reconstroi_arvore_abas_e_foco` |
| Restaurar avança o contador acima do maior id (aba nova não colide) | `restaurar_avanca_o_contador_acima_do_maior_id` |
| Restaurar descarta layout com id repetido ou id zero | `restaurar_descarta_layout_com_id_repetido`, `restaurar_descarta_layout_com_id_zero` |
| Restaurar normaliza razão e foco inexistente cai no primeiro painel | `restaurar_normaliza_razao_e_foco_inexistente` |
| Restaurar layout de worktree não troca o ativo; o da ativa troca | `restaurar_layout_de_worktree_nao_troca_o_ativo`, `restaurar_a_worktree_ativa_troca_o_layout_que_esta_na_tela` |
| Mutação de layout pede gravação; no-op não pede | `evento_que_muda_layout_pede_para_gravar`, `evento_que_nao_muda_layout_nao_pede_para_gravar` |
| Presença de agente também pede gravação (o badge sobrevive ao quit) | `presenca_de_agente_entra_na_gravacao` |
| Forma do layout no disco é estável; campo que falta usa o padrão | `layout_no_disco_tem_forma_estavel`, `layout_com_campo_faltando_usa_o_padrao` |
| Título reportado atualiza a aba (inclusive de worktree guardada); vazio é ignorado | `titulo_reportado_atualiza_a_aba`, `titulo_de_aba_de_worktree_guardada_tambem_atualiza`, `titulo_vazio_ou_de_aba_inexistente_nao_muda_nada` |
| `OSC 7` guarda o diretório da aba (é onde ela reabre) e é persistido; caminho relativo é ignorado | `diretorio_do_shell_fica_na_aba_e_e_persistido` |
| Presença grava o comando de retomada na aba e o limpa quando o agente sai | `presenca_guarda_e_limpa_o_comando_de_retomada` |
| `retomar=` do `OSC 3008` vem em base64 | `agente::tests::retomada_do_osc_3008_vem_em_base64` |
| Comando de retomada recusado fora do próprio agente, com metacaractere de shell, flags extras ou longo | `agente::tests::retomada_recusa_comando_que_nao_e_do_agente` |
| Comando de retomada vira argv pela mesma validação (vem do disco no boot) | `agente::tests::argv_da_retomada_vem_da_validacao_do_comando` |
| Maior id percorre a árvore inteira | `maior_id_percorre_a_arvore_inteira` |

| Presença: `start`/`end` do `3008`, `event`/`pid`, `kind=notify` com base64, campo repetido e agente inválido descartados | `agente::tests::{start_sem_evento_e_session_start, end_marca_fim_e_traz_pid, evento_desconhecido_e_descartado, campo_repetido_invalida_a_mensagem, agente_fora_do_formato_e_descartado, notify_rico_decodifica_titulo_e_corpo, notify_sem_titulo_ou_com_base64_torto_e_descartado}` |
| Presença: base64 e sanitização (limites de 160/1000 escalares, sem caractere de controle) | `agente::tests::{base64_vai_e_volta, sanitizar_corta_e_troca_controle}` |
| Presença: criar/trocar/remover registro, `error` pegajoso até turno novo ou foco, `7501` só notifica na mudança | `agente::tests::{presenca_cria_troca_e_remove_o_registro, erro_e_pegajoso_ate_turno_novo_ou_foco, status_de_programa_notifica_so_na_mudanca, status_desconhecido_e_descartado}` |
| Presença: `done` vira concluído (verde) e o foco devolve a ocioso guardando a origem; foco **não** apaga quem está trabalhando; `7501 done` notifica e `idle` não | `agente::tests::{done_marca_concluido_e_o_foco_devolve_ocioso, o_foco_nao_apaga_quem_esta_trabalhando, status_done_notifica_e_idle_nao}` |
| Presença: liveness poupa quem não tem pid na sessão, mas registro do disco **sem pid é descartado** (não dá para verificar); atenção para aguardando/concluído/erro | `agente::tests::{liveness_poupa_quem_nao_tem_pid, registro_invalido_do_disco_e_descartado, precisa_de_atencao_so_para_aguardando_concluido_e_erro}` |
| Presença: pid que chegou depois da pergunta do sweep não é dado como morto | `agente::tests::pid_que_chegou_depois_da_pergunta_nao_e_dado_como_morto` |
| Notificações: carrinho do `OSC 9` × notify rico (0,5 s nos dois sentidos), ConEmu não é notificação | `notificacoes::tests::{osc9_espera_meio_segundo_antes_de_disparar, notify_rico_descarta_o_osc9_do_mesmo_evento, depois_do_rico_o_osc9_fica_calado_por_meio_segundo, osc9_em_formato_conemu_nao_e_notificacao}` |
| Notificações: retenção por worktree (poda e ilimitado), lido/não lido, mais recente não lida | `notificacoes::tests::{retencao_poda_a_worktree_e_poupa_as_outras, ilimitado_nao_poda, lidas_e_nao_lidas_por_worktree, ultima_nao_lida_e_a_mais_recente}` |
| Notificações: fechar aba/worktree tira do histórico, intervalo de 3 s do `7501`, texto sanitizado | `notificacoes::tests::{fechar_aba_e_apagar_worktree_tiram_do_historico, osc7501_tem_intervalo_de_tres_segundos, texto_de_fora_e_sanitizado_e_truncado}` |
| Notificações: entrar na aba (clique, ciclo de abas) marca o que ela notificou como lido | `event::tests::entrar_na_aba_marca_o_que_ela_notificou_como_lido` |
| Assinatura da UI muda com o que aparece na tela (e não com evento repetido) | `event::tests::assinatura_ui_muda_com_o_que_aparece_na_tela` |
| Notificações: entrar na superfície marca as dela como lidas (idempotente) | `notificacoes::tests::entrar_na_superficie_marca_as_delas_como_lidas` |
| Notificações: não lidas por agente na worktree e na aba (sino não acende marca) | `notificacoes::tests::nao_lidas_por_agente_na_worktree_e_na_aba` |
| Notificações: selecionar a aba reconhece só ela; trocar de aba no teclado reconhece a que entrou na tela (o badge não gruda) | `event::tests::{selecionar_uma_aba_reconhece_so_a_dela, trocar_de_aba_no_teclado_reconhece_a_que_entrou_na_tela}` |
| Notificações: `7501` na superfície na frente guarda o estado e não acende o badge; estado repetido não reacende o que já foi reconhecido | `event::tests::status_na_superficie_na_frente_nao_acende_o_badge`, `agente::tests::repetir_o_mesmo_estado_nao_reacende_o_badge_reconhecido` |
| Notificações: presença na superfície na frente guarda o estado, não acende o badge e não notifica | `event::tests::presenca_na_superficie_na_frente_nao_acende_o_badge_nem_notifica` |
| Notificações: presença que pede você espera o carrinho e o notify rico do mesmo evento substitui | `event::tests::{presenca_que_espera_vira_notificacao_depois_do_carrinho, notify_rico_substitui_a_notificacao_de_presenca, presenca_concluida_vira_notificacao_se_o_rico_faltar}`, `agente::tests::{presenca_que_pede_voce_volta_para_notificar, done_pede_notificacao_de_presenca_quando_muda}` |
| Notificações: heartbeat (estado repetido) não notifica de novo e o pid novo substitui o antigo | `event::tests::repetir_estado_por_heartbeat_nao_notifica_de_novo`, `agente::tests::pid_novo_substitui_o_anterior` |
| Responder à pergunta (`ui_prompt_end` → `busy`) tira o badge do cinza reconhecido | `event::tests::responder_a_pergunta_volta_para_trabalhando` |
| Notificações: dois `OSC 9` seguidos não se perdem; a presença levada pelo carrinho guarda agente e canal | `notificacoes::tests::{duas_mensagens_seguidas_da_mesma_superficie_nao_se_perdem, presenca_segurada_leva_o_agente_e_o_canal}` |
| Notificações: `OSC 9` segurado de aba que sumiu (worktree/repositório removido) é descartado | `event::tests::notificacao_segurada_de_aba_que_sumiu_e_descartada` |
| Notificações: fechar aba de outra worktree fecha a aba guardada e limpa o histórico, sem mexer no layout ativo; worktree que o git recusou apagar mantém as notificações | `event::tests::{fechar_aba_de_outra_worktree_fecha_e_limpa_a_notificacao, apagar_worktree_que_o_git_recusou_mantem_o_historico}` |
| Worktree: a branch do disco vira linha da sidebar sem trocar o id (o `git checkout` no terminal não avisa) | `event::tests::branch_da_worktree_atualiza_a_linha_da_sidebar` |
| Worktree: remover o repositório da tela troca para a worktree que sobrou e não deixa layout fantasma no mapa | `event::tests::remover_o_repositorio_da_tela_troca_para_a_worktree_que_sobrou` |
| Salto para notificação troca de worktree e recarrega os scripts do repositório novo | `event::tests::salto_para_notificacao_troca_de_worktree_e_recarrega_os_scripts` |
| Badge: um registro por agente com o estado mais urgente (não empilha por aba); `concluído` vence `trabalhando`, mas o já reconhecido não | `agente::tests::{badge_do_agente_nao_empilha_por_aba, concluido_vence_trabalhando_e_o_ja_visto_nao}` |
| Notify rico leva o agente (marca na lista) e título vazio cai no nome do agente | `agente::tests::notify_rico_decodifica_titulo_e_corpo` |

| Scripts: repo sobrepõe o global de mesmo id, ordem repo→globais, `id`/`nome`/`comando` validados, `principal` e `setup` | `script::tests::{repo_sobrepoe_o_global_de_mesmo_id, id_invalido_e_recusado, nome_vazio_vira_id_e_limites_sao_conferidos, primario_e_o_primeiro_run_e_setup_e_o_de_preparacao}` |
| Palette: fuzzy por subsequência, sem acento, início de palavra pontua mais, atalho entra na busca, desabilitado visível e no fim, recência desempata e tem teto | `paleta::tests::{fuzzy_acha_por_subsequencia_e_recusa_fora_de_ordem, acento_nao_atrapalha_a_busca, inicio_de_palavra_pontua_mais_que_meio_de_palavra, atalho_entra_na_busca, desabilitado_continua_visivel_e_vai_para_o_fim, recencia_sobe_no_desempate_e_nao_duplica, recencia_tem_teto}` |
| Worktrees carregadas pedem os scripts do repositório (o botão `Run` é o do projeto em foco) | `event::tests::worktrees_carregadas_pedem_os_scripts_do_repositorio` |
| Roda script: cria aba com o nome, devolve `RunScript`; id desconhecido e `setup` ausente não criam aba; scripts de outro repo não roubam o menu | `event::tests::{run_script_cria_aba_com_o_nome_e_devolve_o_comando, run_script_desconhecido_nao_cria_aba, run_setup_sem_script_de_preparacao_nao_cria_aba, run_setup_roda_o_script_de_preparacao, scripts_de_outro_repositorio_nao_roubam_o_menu, trocar_de_worktree_limpa_os_scripts_ate_recarregar}` |
| Marcar uma notificação como lida (linha do inspetor) | `event::tests::marcar_notificacao_lida_marca_uma_so` |
| Id do script vem do nome (sem acento, sem espaço, teto de 32) e colisão ganha sufixo | `script::tests::{id_vem_do_nome_sem_acento_e_sem_espaco, id_repetido_ganha_sufixo}` |
| Script novo do modal: id derivado, comando vazio recusado, nome vazio vira o id | `script::tests::novo_confere_nome_e_comando` |
| Rótulo de rodar não repete o verbo quando o nome do script já começa com ele | `script::tests::rotulo_de_rodar_nao_repete_o_verbo` |

## git-repo (16 testes, `crates/git-repo/src/`)

| Funcionalidade | Teste |
|---|---|
| Classificar git × pasta; caminho inexistente é pasta | `classify_reconhece_repositorio_e_pasta`, `caminho_inexistente_e_pasta_e_worktrees_falha` |
| Listar worktrees (principal com branch) | `worktrees_lista_a_principal_com_a_branch` |
| Worktree adicional aparece com nome e branch | `worktrees_inclui_worktree_adicional` |
| Branch viva do `.git/HEAD`: principal, worktree ligada (`.git` arquivo) e HEAD destacado; pasta comum = `None` | `branch_at_le_o_head_da_principal_e_da_ligada`, `branch_at_de_pasta_comum_e_none` |
| Criar e remover worktree (ida e volta) | `cria_e_remove_worktree` |
| Branch padrão = branch atual sem remoto | `branch_padrao_e_a_branch_atual_sem_remoto` |
| Bases da worktree: locais com a padrão no topo | `branches_locais_com_a_padrao_no_topo` |
| Bases da worktree: remota só entra sem local homônima e nunca o `<remoto>/HEAD` | `branches_remotas_sem_repetir_a_local_e_sem_head` |
| Parser do porcelain: detached, bare, bloco inválido | `parse_porcelain_le_head_destacado_sem_branch`, `parse_porcelain_ignora_bare_e_bloco_sem_worktree` |

| Resumo do git: repo limpo, linhas do índice × árvore separadas, não rastreado e conflito, pasta comum = `None` | `tests::{resumo_de_repo_limpo_mostra_a_branch_e_zeros, resumo_conta_linhas_do_indice_e_da_arvore_separadamente, resumo_conta_conflito_e_nao_rastreado, resumo_de_pasta_comum_e_none}` |

## terminal (74 testes, `crates/terminal/src/`)

| Funcionalidade | Teste |
|---|---|
| Seleção presa ao texto: rolar leva o destaque junto do conteúdo, e o texto copiado continua o mesmo | `screen::tests::selecao_segue_o_texto_ao_rolar` |
| Copiar alcança o que já saiu da tela (o destaque some, o texto não) | `screen::tests::copiar_alcanca_o_que_saiu_da_tela` |
| Seleção que encosta na borda é cortada no topo em vez de sumir | `screen::tests::selecao_que_encosta_na_borda_e_cortada` |
| Clique sem arrasto (uma célula) não é seleção; limpar apaga destaque e texto | `screen::tests::clique_sem_arrasto_nao_e_selecao_e_limpar_apaga` |
| Estilo do sublinhado (SGR 4:x: ondulado, duplo, desligado) chega na célula | `screen::tests::sgr_4_x_traz_o_estilo_do_sublinhado` |
| Shell sobe na PTY e responde a comando | `pty::tests::shell_roda_e_responde_ao_comando` |
| Resize da PTY (com pixels da célula) não quebra a sessão | `pty::tests::resize_nao_quebra_a_sessao` |
| Fila da PTY é limitada (backpressure) e nada da saída se perde acima do limite | `pty::tests::saida_maior_que_a_fila_atravessa_sem_perder_nada` |
| Texto e quebra de linha na grade | `screen::tests::escreve_texto_e_quebra_linha` |
| Cores e negrito chegam na célula | `screen::tests::cores_e_negrito_chegam_na_celula` |
| Atributos completos do SGR e reset | `screen::tests::atributos_do_sgr_chegam_na_celula`, `screen::tests::reset_limpa_os_atributos` |
| Paleta 256/truecolor resolvida; default não inventado | `screen::tests::paleta_256_e_truecolor_chegam_resolvidas`, `screen::tests::cor_default_nao_e_inventada` |
| Caractere largo ocupa 2 colunas e marca o espaçador | `screen::tests::caractere_largo_ocupa_duas_colunas`, `screen::tests::texto_ascii_e_sempre_estreito` |
| Snapshot incremental não perde linha intacta | `screen::tests::trocar_uma_linha_nao_perde_as_outras` |
| Snapshot reaproveita o `Rc` da linha que não mudou de conteúdo (é o que a UI usa para não redesenhar a linha) | `screen::tests::snapshot_reaproveita_a_linha_que_nao_mudou` |
| Assinatura da linha acompanha texto, atributo e quantidade de células | `screen::tests::assinatura_acompanha_texto_cor_e_atributo` |
| Célula com um caractere fica sem alocação; combinante vira aglomerado | `screen::tests::{celula_ascii_vira_caractere_e_combinante_vira_aglomerado, glyph_guarda_um_caractere_por_vez_e_anexa_o_texto}` |
| Linha quebrada por largura é marcada (cópia sem `\n` falso) | `screen::tests::linha_quebrada_por_largura_e_marcada` |
| Scroll no histórico e volta ao fim | `screen::tests::scroll_sobe_no_historico_e_volta_ao_fim` |
| Cursor acompanha o texto | `screen::tests::cursor_anda_com_o_texto` |
| Imagem do kitty gráfico (`APC _G`, RGB cru) vira placement com RGBA na célula certa | `screen::tests::imagem_do_kitty_grafico_chega_na_grade` |
| Comando de retomada é o processo da PTY, sem shell no meio (a PTY encerra quando ele sai) | `pty::tests::comando_de_retomada_e_o_processo_da_pty_sem_shell` |
| Comando de retomada entra no fim do argv do prefixo (`zmx attach <sessão> <agente>`) | `pty::tests::comando_de_retomada_entra_depois_do_prefixo` |
| Pixels da imagem ficam em cache por geração (sem `vt_write`, não recopia) | `screen::tests::pixels_da_imagem_ficam_em_cache` |
| Placeholder unicode (`U+10EEEE`, o que o superfile manda) vira imagem e não vira glifo | `screen::tests::placeholder_unicode_do_kitty_vira_imagem` |
| Título por OSC 0/2 | `screen::tests::titulo_reportado_por_osc_e_lido` |
| Enter, Tab e setas pelo encoder do ghostty | `screen::tests::enter_tab_e_setas_viram_sequencia` |
| Shift+Tab manda backtab | `screen::tests::shift_tab_manda_backtab` |
| Alt prefixa ESC | `screen::tests::alt_prefixa_escape` |
| Ctrl vira byte de controle (letra e espaço) | `screen::tests::ctrl_vira_byte_de_controle` |
| Ctrl+letra continua saindo com o protocolo kitty ligado | `screen::tests::ctrl_letra_sobrevive_ao_protocolo_kitty` |
| F5 vira sequência de função | `screen::tests::f5_vira_sequencia_de_funcao` |
| Setas respeitam DECCKM | `screen::tests::seta_respeita_modo_de_cursor_de_aplicacao` |
| Tecla sem saída não escreve nada | `screen::tests::tecla_sem_saida_nao_escreve_nada` |
| Bracketed paste segue o modo do app | `screen::tests::bracket_paste_segue_o_modo_do_app` |
| Resposta ao DA1 e ao kitty keyboard | `screen::tests::responde_ao_da1`, `screen::tests::responde_ao_kitty_keyboard` |
| Posição do cursor (CPR), cores do tema (OSC 11) e esquema claro/escuro (CSI ?996n) | `screen::tests::{responde_a_posicao_do_cursor, responde_as_cores_do_tema, responde_ao_esquema_claro_e_escuro}` |
| Paleta ANSI é a da xterm (não a do Ghostty) | `screen::tests::paleta_ansi_e_a_da_xterm` |
| Resize igual não faz trabalho | `screen::tests::resize_avisa_quando_nada_mudou` |
| Mouse vai para a célula sob o ponteiro (e clampa na última) | `screen::tests::{mouse_vai_para_a_celula_sob_o_ponteiro, mouse_fora_da_grade_cai_na_ultima_celula, mouse_sem_tracking_nao_escreve}` |
| Teclado de ponta a ponta na PTY | `tests::tecla_sem_modificador_chega_no_shell` |
| Colar envia o texto | `tests::colar_envia_o_texto` |
| Variáveis `ARAPUA_*` chegam na PTY | `pty::tests::variaveis_de_ambiente_chegam_na_sessao` |
| Grade acompanha o resize e ignora tamanho inválido | `tests::resize_muda_o_tamanho_da_grade`, `tests::resize_invalido_e_ignorado` |
| Pump sem saída não marca sujo; kill sem pânico | `tests::pump_sem_saida_nao_marca_sujo`, `tests::kill_encerra_a_sessao_sem_panico` |
| Paleta é escolha do app: as 16 cores da paleta, os presets e o nome de cada uma | `palette::tests::toda_paleta_tem_16_cores_opacas`, `palette::tests::xterm_segue_os_valores_classicos`, `palette::tests::paletas_diferem_entre_si`, `palette::tests::nome_e_rotulo_de_cada_paleta_ida_e_volta` |
| Trocar a paleta muda a cor resolvida | `tests::trocar_a_paleta_muda_a_cor_resolvida` |
| Terminal completo: shell roda comando e mostra saída | `tests::terminal_completo_executa_comando_e_mostra_saida` |
| Nome de tecla → tecla do encoder | `input::tests::letras_digitos_e_pontuacao_tem_tecla`, `input::tests::tecla_desconhecida_fica_sem_identificacao` |
| Texto digitado vai no evento (acento) e Ctrl não leva texto | `input::tests::chord_com_acento_leva_o_texto`, `input::tests::ctrl_nao_leva_texto_cru` |
| Tecla morta em composição não manda nada ao shell (o `~` do ABNT2 não vira `'`) | `input::tests::{tecla_morta_nao_leva_texto, pontuacao_digitavel_ainda_leva_texto}`, `screen::tests::tecla_morta_nao_escreve_no_shell` |
| Scanner no stream vivo: presença do `3008` e status do `7501` chegam em `take_eventos` | `scanner_ve_presenca_e_status_no_stream_vivo` |

| Script roda numa PTY (`$SHELL -c`), a saída chega na grade e `encerrada()` traz o código | `tests::{spawn_comando_roda_a_linha_e_encerra_com_codigo, spawn_comando_traz_o_codigo_de_saida_da_falha, processo_vivo_nao_tem_codigo_de_saida}` |

## arapua (binário, 118 testes)

| Funcionalidade | Teste |
|---|---|
| Chaves de agente e notificação ida e volta; retenção inválida cai no padrão e `0` é ilimitado | `settings::tests::{chaves_de_agente_e_notificacao_vao_e_voltem, retencao_invalida_cai_no_padrao_e_zero_e_ilimitado}` |
| Largura da sidebar ida e volta; valor fora da faixa cai no limite | `settings::tests::largura_da_sidebar_ida_e_volta_e_respeita_os_limites` |
| Instalador: os quatro agentes têm destino, o script/módulos levam marcador e gate (sem log em `/tmp`), OpenCode escolhe `plugin/`/`plugins/`; extensão do Pi cobre `ui_prompt_end`, erro, compaction e heartbeat | `agente::tests::{os_quatro_agentes_tem_destino, script_e_modulos_levam_o_marcador_e_o_canal_certo, opencode_usa_o_diretorio_que_existe}` |
| Instalador: arquivo de hook existente ilegível/não-UTF-8 não é sobrescrito; OpenCode desatualizado reporta desatualizado; script órfão só sai sem integração | `agente::tests::{instalador_nao_sobrescreve_arquivo_existente_ilegivel, opencode_desatualizado_nao_e_reportado_como_instalado, script_orfao_e_removido_so_quando_nao_sobra_integracao}` |
| Instalador: o `Stop` do Claude e do Codex instala `done` (não `idle`) com notify rico | `agente::tests::fim_de_turno_vira_done_nos_hooks` |
| Cores da marca: cada presença tem a sua cor (ocioso cinza, trabalhando/compactando azul, aguardando amarelo, concluído verde, erro vermelho) | `ui::agent_badge::tests::cor_e_so_o_estado` |
| Tela de agentes: presença na máquina (só `PATH`) e estado da integração; pasta criada por nós não conta | `agente::tests::situacao_ve_presenca_na_maquina_e_o_que_e_nosso` |
| Marca de cada agente existe no `AssetSource`; apelido (`claude-code`) cai na mesma marca; agente desconhecido não inventa ícone | `ui::icon::tests::marca_de_cada_agente_tem_asset` |
| Todo `IconName` tem asset embutido em `assets.rs` (ícone novo sem entrada não desenha nada); o spinner de carregamento tem asset | `ui::icon::tests::todo_icone_tem_asset_embutido`, `ui::kit::spinner::tests::spinner_tem_asset` |
| Trabalho de I/O em thread só conclui quando o canal entrega o resultado; thread que cai sem resultado vira erro (inclusive leitura de worktrees) | `app::tests::{trabalho_so_conclui_quando_a_thread_termina, trabalho_que_cai_sem_resultado_vira_erro, leitura_de_worktrees_que_cai_sem_resultado_vira_erro}` |
| Todo atalho padrão é um chord válido, sem repetição, com Ctrl e Alt, e resolve | `keymap::tests::todo_padrao_e_um_chord_valido`, `keymap::tests::todo_padrao_tem_ctrl_e_alt`, `keymap::tests::padroes_nao_se_repetem`, `keymap::tests::resolve_acha_cada_atalho_pelo_chord` |
| Chord trocado aponta para o atalho novo, não para o antigo | `keymap::tests::chord_trocado_deixa_de_resolver_no_antigo` |
| Ciclo de worktrees resolve `Ctrl+Alt+↓` como próxima e `Ctrl+Alt+↑` como anterior, com setas no rótulo | `keymap::tests::ciclo_de_worktrees_tem_chord_proprio` |
| Ciclo de worktrees dá a volta e escolhe a primeira sem seleção | `app::tests::ciclo_de_worktrees_da_volta_e_escolhe_a_primeira_sem_selecao` |
| Chord sem Ctrl **e** Alt juntos é recusado; conflito aponta o dono; reset volta ao padrão | `keymap::tests::chord_sem_ctrl_ou_alt_e_recusado`, `keymap::tests::owner_aponta_quem_usa_o_chord`, `keymap::tests::reset_volta_ao_padrao` |
| Atalho trocado sobrevive ao arquivo; atalho ilegível ou repetido fica no padrão | `settings::tests::atalho_trocado_sobrevive_ao_arquivo`, `settings::tests::atalho_que_nao_se_le_fica_no_padrao`, `settings::tests::atalho_repetido_no_arquivo_mantem_o_primeiro`, `settings::tests::configuracao_sem_atalhos_usa_os_padroes` |
| Área do painel vira células com a métrica da fonte | `app::tests::grid_size_converte_pixels_em_celulas`, `app::tests::grid_size_acompanha_a_metrica_medida` |
| Shift devolve o mouse para a seleção local | `app::tests::shift_devolve_o_mouse_para_a_selecao_local` |
| Grade nunca zera nem estoura; arredonda para baixo | `app::tests::grid_size_nunca_zera_nem_estoura`, `app::tests::grid_size_arredonda_para_baixo` |
| SGR 2 (dim) mistura as cores | `ui::terminal_view::tests::blend_do_dim_fica_no_meio`, `ui::terminal_view::tests::mistura_zero_mantem_a_cor` |
| Cache do desenho da linha: só remonta quando a linha, a seleção, o cursor ou a fase de pisca mudam | `ui::terminal_view::tests::cache_da_linha_so_remonta_o_que_mudou` |
| Configuração: ida e volta do JSON, arquivo parcial, lixo, chave desconhecida | `settings::tests::json_ida_e_volta`, `settings::tests::arquivo_parcial_usa_default_no_que_falta`, `settings::tests::lixo_nao_derruba_o_app`, `settings::tests::valor_desconhecido_cai_no_default_da_chave` |
| Configuração corrompida é rotacionada; ilegível não é regravada; `NaN`/infinito em medidas cai no padrão | `settings::tests::{config_corrompida_e_rotacionada_e_ilegivel_nao_grava, nan_e_infinito_caem_no_default_em_vez_de_envenenar_medidas}` |
| `cwd` e `retomada` da aba vêm do `state.json` (o que sobrevive a um reboot) | `estado::tests::cwd_e_retomada_da_aba_vem_do_arquivo` |
| Caminho com aspas sobrevive; fonte limitada ao intervalo | `settings::tests::caminho_com_aspas_sobrevive`, `settings::tests::fonte_e_limitada_ao_intervalo` |
| Tema escuro e claro com contraste de texto (WCAG AA nos pares funcionais) | `theme::tests::texto_e_fundo_tem_contraste_nas_duas_variantes` |
| Texto no rem máximo cabe nos controles de altura fixa | `theme::tests::texto_no_rem_maximo_cabe_nos_controles_fixos` |
| Sobre: versão e links do repositório | `about::tests::versao_nao_e_vazia`, `about::tests::links_apontam_para_o_repositorio_ou_nao_existem` |
| Seções de Configurações: rótulo e ordem | `ui::settings::tests::secoes_tem_rotulo_e_ordem_estavel` |
| Fonte da interface limitada; config antiga sem a chave usa o padrão | `settings::tests::fonte_do_app_e_limitada_ao_intervalo`, `settings::tests::configuracao_antiga_sem_fonte_do_app_usa_o_padrao` |
| Registro: filtro por nível, teto de 1000 linhas e carimbo `mm:ss.mmm` | `log::tests::{filtro_por_nivel, registro_guarda_o_que_recebe_e_respeita_o_teto, carimbo_em_minutos_segundos_e_milesimos}` |
| Métrica de emergência segue o ratio do tema | `ui::terminal_view::tests::metrica_de_emergencia_segue_o_ratio_do_tema` |
| Moldura/bloco desenhados pelo app: `─` e `│` atravessam a célula inteira (é o que emenda a linha entre uma linha e a seguinte), canto fecha nas duas bordas do lado que abre, pesado é mais grosso, duplo são duas linhas, tracejado deixa fresta, bloco preenche a célula, sombreado é alfa, diagonal fica para a fonte | `ui::box_draw::tests::{horizontal_atravessa_a_celula_inteira, vertical_atravessa_a_altura_inteira, canto_toca_as_duas_bordas_do_lado_que_abre, cruz_abre_nos_quatro_lados, pesado_e_mais_grosso_que_leve, duplo_sao_dois_tracos_paralelos, tracejado_deixa_fresta, bloco_preenche_a_celula, sombreado_e_alfa_e_nao_traco, o_que_nao_e_moldura_fica_para_a_fonte}` |
| Blink de texto (SGR 5) apaga o glifo na fase escura e não pinta o fundo | `ui::terminal_view::tests::blink_apaga_o_texto_e_nao_o_fundo` |
| Chave `inspector` no `config.json`: default fechado, ida e volta, valor desconhecido cai no padrão | `settings::tests::inspetor_ida_e_volta_e_valor_desconhecido_cai_no_padrao` |
| Kit: cada variante de botão tem fundo e texto próprios; destaque usa o âmbar do tema nos dois temas; só destaque/secundário/perigo escurecem no hover | `ui::kit::button::tests::{cada_variante_tem_fundo_e_texto_proprios, destaque_usa_o_ambar_do_tema_nos_dois_temas, so_as_variantes_de_destaque_escurecem_no_hover}` |
| Kit: estado da linha decide cor e fundo; linha padrão nasce com a altura de lista | `ui::kit::list::tests::{estado_decide_cor_e_fundo, linha_padrao_tem_altura_de_lista_e_texto_normal}` |
| Kit: medidas coerentes (controle pequeno menor que o padrão, espaço múltiplo de 2) | `theme::tests::medidas_do_kit_sao_coerentes` |
| Colar num campo de texto deixa tudo em uma linha (quebra e tab viram espaço; vazio não cola) | `app::tests::colagem_vira_uma_linha` |
| Edição do campo de comando do script usa cursor e colagem no mesmo caminho dos dois modais | `app::tests::edicao_do_campo_de_script_respeita_cursor_e_colagem` |
| Cursor de campo anda por caractere (acento tem dois bytes), insere e apaga na posição, grampeia nas pontas | `app::texto::tests::{cursor_anda_por_caractere_nao_por_byte, inserir_no_meio_e_apagar_antes_do_cursor, cursor_fora_do_texto_e_grampeado}` |
| Gerenciador de arquivos: `null` = padrão do sistema, ida e volta, vazio cai no padrão | `settings::tests::gerenciador_de_arquivos_ida_e_volta_e_vazio_e_o_padrao` |
| Largura do inspetor ida e volta; valor fora da faixa cai no limite | `settings::tests::largura_do_inspetor_ida_e_volta_e_respeita_os_limites` |
| Atalho formatado para a UI (`ctrl-alt-p` → `Ctrl+Alt+P`, setas e PageDown) | `app::tests::label_do_atalho_fica_legivel` |
| Item de palette desabilitado carrega o motivo e não executa | `app::tests::item_desabilitado_carrega_o_motivo` |
| Gravação do layout: espera o debounce e não é adiada por arrasto contínuo | `app::tests::{gravacao_espera_o_debounce, gravacao_nao_e_adiada_para_sempre_com_arrasto_continuo}` |
| Escritor em segundo plano: tarefas em ordem e erro de gravação no canal | `app::gravador::tests::{tarefas_rodam_em_ordem_e_o_drop_espera_a_fila, erro_de_gravacao_chega_pelo_canal}` |
| Hibernação: só aba oculta e antiga; worktree recente fica viva; sem renderizador/sem `zmx` não hiberna (scripts e TUIs ficam vivas) | `app::tests::{hiberna_so_aba_oculta_e_antiga, worktree_recente_nao_hiberna, aba_sem_terminal_nao_entra_na_hibernacao, aba_sem_registro_de_visibilidade_nao_hiberna_no_primeiro_tick, aba_sem_sessao_zmx_nao_e_candidata_a_hibernar}` |
| Política de ação automatizada: ida e volta no arquivo; valor desconhecido cai em `cliOnly` | `settings::tests::{politica_de_acao_automatizada_ida_e_volta, politica_desconhecida_cai_no_padrao}` |
| Env da sessão: caminhos percent-encoded; sem worktree/socket fica só o contexto da aba | `app::controle::tests::{ambiente_leva_caminhos_percent_encoded, sem_worktree_ou_socket_so_o_contexto_da_aba}` |
| Env da sessão se identifica (`TERM_PROGRAM` + versão do emulador): é o que faz superfile/yazi/chafa desenharem imagem | `app::controle::tests::sessao_se_identifica_para_quem_desenha_imagem` |
| Confirmação de ação externa: resumo em uma linha, sem controle e truncado | `app::controle::tests::resumo_de_acao_externa_nao_quebra_o_dialogo` |
| Atlas das imagens: expulsão é LRU e nunca a textura do quadro | `terminal_images::tests::excedente_e_o_mais_antigo_e_nunca_a_textura_do_quadro` |
| Atlas das imagens: orçamento em bytes, não em número de texturas | `terminal_images::tests::orcamento_em_bytes_conta_o_peso_e_nao_o_numero_de_texturas` |
| Atlas das imagens: reinserir a mesma chave troca a textura, sem somar o peso duas vezes | `terminal_images::tests::reinserir_a_mesma_chave_nao_soma_o_peso_duas_vezes` |
| Texturas mortas são as da aba que sumiu | `terminal_images::tests::mortas_sao_as_da_aba_que_sumiu` |
| Retomada de sessão nasce no tamanho do painel medido (e não em 80×24) | `app::tests::retomada_nasce_no_tamanho_do_painel` |
| Hooks mandam o comando de retomada (`pi --session`, `claude --resume`) no `session_start` | `agente::tests::hooks_mandam_o_comando_de_retomada` |

| Conta do GitHub por projeto: o parse do `gh auth status` (login e ativa), sem conta e inválido; identidade com email do perfil e cair no `noreply`; sem `id` não inventa email | `github::tests::{contas_de_json_le_login_e_ativa, contas_de_json_sem_conta_fica_vazio, contas_de_json_invalido_e_erro, identidade_usa_o_email_do_perfil_quando_existe, identidade_sem_email_cai_no_noreply_da_conta, identidade_sem_id_nao_inventa_email}` |
| `GH_TOKEN` e `GIT_AUTHOR_*`/`GIT_COMMITTER_*` da conta escolhida entram no ambiente da sessão; sem identidade só o token | `ambiente_leva_a_conta_do_github_do_projeto`, `sem_identidade_so_o_token_entra` |

## persistence (64 testes, `crates/persistence/src/`)

| Funcionalidade | Teste |
|---|---|
| XDG absoluto ganha do home; relativo é ignorado; sem home nem XDG não há caminho | `caminhos::tests::{xdg_absoluto_ganha_do_home, xdg_relativo_e_ignorado, sem_home_e_sem_xdg_nao_ha_onde_gravar, xdg_absoluto_dispensa_home}` |
| Arquivo ausente ≠ ilegível (ilegível nunca é sobrescrito) | `arquivo::tests::{arquivo_ausente_nao_e_erro, arquivo_ilegivel_nao_e_sobrescrito}` |
| Corrompido vai para `*.corrupt` com os bytes; rotação não sobrescreve anterior | `arquivo::tests::{arquivo_corrompido_vai_para_corrupt_e_o_padrao_vale, rotacao_nao_sobrescreve_corrupt_anterior, rotacao_de_arquivo_inexistente_nao_cria_nada}` |
| `schemaVersion` mais nova é somente leitura e não é rotacionada | `arquivo::tests::{versao_mais_nova_e_somente_leitura, versao_mais_nova_que_nao_decodifica_nao_e_rotacionada}` |
| Escrita atômica cria diretório, não deixa `.tmp` e preserva symlink; temporário é único; modo seguro recusa symlink no destino e no pai | `arquivo::tests::{escrita_cria_o_diretorio_e_troca_o_conteudo, escrita_preserva_symlink_de_dotfiles, escrita_json_ida_e_volta, escrita_usa_temporario_unico_e_nao_deixa_sobra, escrita_segura_recusa_symlink_no_destino_e_no_pai}` |
| `state.json`: ida e volta, registro ruim descartado, campo desconhecido ignorado, futura só lê | `estado::tests::{ida_e_volta_completa, registro_que_nao_decodifica_e_descartado_sem_derrubar_o_arquivo, campo_desconhecido_e_ignorado, versao_mais_nova_nao_pode_ser_regravada, arquivo_corrompido_avisa_e_preserva_os_bytes, arquivo_ausente_vem_como_padrao_grauavel}` |
| `state.json`: `bootId` é aditivo (arquivo sem ele continua legível) | `estado::tests::arquivo_sem_boot_id_continua_legivel` |
| `routes.json`: ida e volta (com e sem `expanded`, que ausente lê como tudo colapsado), chave desconhecida, adicionar sem duplicar, avisos | `rotas::tests::{ida_e_volta_do_json, chave_local_ausente_fica_vazia, chave_expanded_ausente_le_como_tudo_colapsado, chave_desconhecida_e_ignorada, adicionar_nao_duplica_e_remover_tira, carregar_de_arquivo_ausente_devolve_vazio_sem_aviso, salvar_e_carregar_de_fazem_ida_e_volta, carregar_de_arquivo_corrompido_avisa_e_preserva_os_bytes, carregar_de_arquivo_ilegivel_avisa_e_nao_grava_por_cima}` |

| `github.json`: ida e volta com login por raiz de repositório, arquivo ausente/corrompido, chave ausente, definir e voltar a herdar | `github::tests::{carregar_de_arquivo_ausente_devolve_vazio_sem_aviso, salvar_e_carregar_de_fazem_ida_e_volta, carregar_de_arquivo_corrompido_avisa_e_preserva_os_bytes, chave_ausente_fica_vazia, definir_grava_e_none_remove}` |
| `agents.json`: ida e volta, instalar é idempotente, remover tira o agente, registro ruim descartado | `agentes::tests::agents_json_ida_e_volta_e_registro_ruim_descartado` |
| Hooks em JSON: instalar em arquivo vazio, instalar duas vezes, preserva terceiro, poda versão antiga | `agentes::tests::{instala_em_arquivo_novo_e_e_idempotente, preserva_hook_de_terceiro_e_chaves_desconhecidas, poda_duplicata_de_versao_antiga}` |
| Hooks em JSON: `remove` só tira o nosso, JSON inválido é erro sem escrever, três estados de instalação, comando com marcador | `agentes::tests::{remove_so_o_que_e_nosso, json_invalido_e_erro_sem_texto_novo, estado_distingue_instalado_de_atualizado_e_de_ausente, comando_leva_o_marcador_e_o_script}` |

| Scripts: ausente ≠ vazio, JSON torto, script inválido descartado, id repetido fica com o primeiro, ida e volta, exemplo carrega | `scripts::tests::{arquivo_ausente_nao_e_lista_vazia, json_quebrado_nao_derruba_e_nao_inventa_script, script_invalido_e_descartado_sem_derrubar_os_outros, id_repetido_fica_com_o_primeiro, ida_e_volta_no_repositorio, exemplo_do_botao_carrega_sem_problema}` |
| Scripts do repo preservam JSON corrompido em `.corrupt`, recusam symlink no arquivo e gravam exemplo de volta | `scripts::tests::{adicionar_em_arquivo_torto_preserva_os_bytes_e_nao_reescreve, scripts_do_repo_nao_seguem_symlink, exemplo_grava_e_le_de_volta}` |
| Recência: ausente = vazia, ida e volta, arquivo torto, teto e repetidos | `recencia::tests::{arquivo_ausente_e_recencia_vazia, ida_e_volta, arquivo_torto_vira_recencia_vazia, repetido_e_excedente_ficam_de_fora}` |
| Gerenciador de comandos no arquivo: adicionar preserva o que já estava (inclusive campo desconhecido), remove só o pedido, atualiza o de mesmo id | `scripts::tests::{adicionar_preserva_o_que_ja_estava_no_arquivo, adicionar_cria_o_arquivo_quando_nao_existe, remover_tira_so_o_script_pedido, atualizar_troca_o_script_de_mesmo_id}` |

## sessions (38 testes, `crates/sessions/src/`)

| Funcionalidade | Teste |
|---|---|
| Nome da sessão por aba é estável; argv tem o binário na frente | `nome_da_sessao_e_estavel_e_legivel`, `args_do_attach_sao_argv_com_o_binario_na_frente` |
| Escolha do binário: `ARAPUA_ZMX`, instalação local, `PATH` | `client::tests::{arpuado_ganha_de_tudo, sem_binario_e_sem_path_nao_ha_zmx, acha_no_path_quando_existe}` |
| `sun_path`: caminho longo desliga a sessão | `client::tests::caminho_longo_demais_desliga_a_sessao` |
| `socket_dir` vem da saída de `zmx version` | `client::tests::{socket_dir_vem_da_linha_da_versao, versao_sem_linha_de_socket_nao_inventa_caminho}` |
| Timeout de 5 s mata o filho; código de saída vira erro com stderr; stdout grande não trava | `client::tests::{comando_lento_e_morto_no_tempo, codigo_diferente_de_zero_vira_falhou_com_stderr, stdout_grande_nao_trava_o_filho, binario_inexistente_vira_erro_de_io, stdout_do_comando_de_sucesso_volta}` |
| Frame: inteiro, partido, dois no mesmo chunk, tag desconhecida | `frame::tests::{le_um_frame_inteiro, le_frame_partido_em_dois_chunks, le_dois_frames_no_mesmo_chunk, tag_desconhecida_vira_outra_e_init_e_reconhecida, payload_vazio_e_frame_valido}` |
| Versão de protocolo diferente e payload acima do teto desalinham | `frame::tests::{versao_diferente_desalinha_em_vez_de_virar_lixo, tamanho_absurdo_desalinha}` |
| `OSC 7` com espaço percent-encoded vira caminho com espaço (é o que `make shell` emite) | `osc::tests::osc7_com_espaco_percent_encoded_vira_caminho` |
| `OSC 7` desfaz `%25` uma vez só (`100%25%20ok` vira `100% ok`) | `osc::tests::osc7_desfaz_o_porcento_escapado_uma_vez_so` |
| OSC: título com BEL e com ST, sino, cwd, notificação, presença, fim de comando | `osc::tests::{titulo_com_bel, titulo_com_st, sino_fora_de_sequencia, osc7_vira_diretorio_sem_host, notificacao_presenca_e_fim_de_comando}` |
| OSC: sequência partida, gigante descartada, CSI/escape ignorados, código desconhecido | `osc::tests::{sequencia_partida_entre_chamadas, sequencia_gigante_e_descartada_sem_engolir_a_seguinte, csi_e_escape_solto_sao_ignorados, escape_dentro_da_sequencia_nao_termina_errado, codigo_desconhecido_nao_gera_evento}` |
| Leitor passivo contra socket de mentira: título, tags ignoradas, socket ausente | `passivo::tests::{le_titulo_de_sessao_dormente, frames_de_outras_tags_nao_viram_evento, socket_que_nao_existe_nao_derruba_o_app}` |

## control (57 testes, `crates/control/src/`)

| Funcionalidade | Teste |
|---|---|
| Deeplink: rotas de worktree, de aba e de painel; abrir janela e configurações | `deeplink::tests::{rotas_de_worktree, aba_nova_lê_input_titulo_painel_e_fundo, ações_de_aba_com_e_sem_alvo, ações_de_painel, abrir_janela_e_configuracoes}` |
| Deeplink: percent-encoding ida e volta (com `/`, espaço e acento); inválido é erro | `deeplink::tests::{id_percent_encoded_ida_e_volta, escape_do_que_nao_e_reservado, percent_encoding_invalido_e_erro}` |
| Deeplink: rota desconhecida, id não numérico, `send` sem `input`, `pid` acima de `u32` é erro | `deeplink::tests::{rota_desconhecida_e_erro_com_o_nome, pid_acima_de_u32_e_recusado_em_vez_de_truncar}` |
| Deeplink: `codificar` é o inverso de `parse` para todas as ações | `deeplink::tests::codificar_e_o_inverso_de_parse` |
| Fio: ação vira deeplink e volta igual; origem vem no pedido; consulta com caminho encoded | `proto::tests::{acao_vira_deeplink_no_fio_e_volta_igual, origem_vem_no_fio_e_ausente_vale_cli, consulta_de_abas_leva_o_caminho_percent_encoded}` |
| Fio: consulta desconhecida, pedido vazio e JSON torto são erro; resposta ida e volta por página | `proto::tests::{consulta_desconhecida_e_erro_com_o_nome, pedido_vazio_ou_json_torto_e_erro, resposta_ida_e_volta_para_cada_pagina}` |
| Socket: `XDG_RUNTIME_DIR` ganha do `/tmp/arapua-<uid>`; relativo é ignorado | `socket::tests::runtime_dir_ganha_do_tmp` |
| Socket: caminho acima de `sun_path` é recusado; nome `pid-<n>` reconhecido | `socket::tests::{caminho_longo_demais_e_recusado, nome_de_pid_e_reconhecido}` |
| Socket: limpeza apaga pid morto e preserva o vivo; diretório ausente não quebra | `socket::tests::{limpeza_apaga_socket_de_processo_morto_e_preserva_o_vivo, diretorio_inexistente_nao_quebra_a_limpeza}` |
| Socket: dono é o mais recente; linha vai e volta; linha no teto é aceita e acima dele é erro | `socket::tests::{dono_e_o_socket_mais_recente, linha_vai_e_volta_sem_o_terminador, linha_exatamente_no_teto_e_aceita, linha_acima_do_teto_e_erro}` |
| Socket: diretório do socket é `0700` e recusa symlink | `socket::tests::preparar_cria_0700_e_recusa_symlink` |
| Instância única: a segunda vê o dono e a trava é liberada na saída; trava de pid morto é roubada; trava vazia recente não é roubada; drop não remove trava alheia | `socket::tests::{trava_de_instancia_bloqueia_a_segunda_e_libera_na_saida, trava_de_processo_morto_e_roubada, trava_vazia_recente_nao_e_roubada, drop_nao_remove_trava_de_outro_dono}` |
| Servidor: pedido vai e volta pela conexão; consulta chega como consulta | `servidor::tests::{pedido_vai_e_volta_pela_conexao, querys_chegam_como_consulta}` |
| Servidor: pedido inválido responde erro sem chegar na UI; `Drop` apaga o socket; caminho longo recusa subir | `servidor::tests::{pedido_invalido_responde_erro_sem_chegar_na_ui, fechar_o_servidor_apaga_o_socket, caminho_longo_demais_recusa_subir}` |
| CLI: primeiro argumento decide o modo (subcomando, URL, flag) | `cli::tests::primeiro_argumento_decide_o_modo` |
| CLI: flags e posicionais; opção desconhecida é erro | `cli::tests::{flags_e_posicionais_sao_separados, opcao_desconhecida_e_erro}` |
| CLI: cada subcomando vira o pedido certo (inclusive `agent report` com `--cwd`/`--pid`, `agent list` com worktree/`--all` e `worktree delete/new` aceitando id percent-encoded); alvo ausente é erro claro | `cli::tests::{subcomandos_viram_o_pedido_certo, repo_worktree_e_settings_viram_pedido, alvo_ausente_e_erro_claro}` |
| CLI: TSV de lista (inclusive `agent list`); `surface` avisa a substituição; comando desconhecido e ajuda | `cli::tests::{tsv_de_lista, surface_avisa_a_substituicao, comando_desconhecido_mostra_o_uso, ajuda_sai_zero}` |
| CLI: socket explícito é o dono; fala com o servidor e recebe o id; erro do app volta | `cli::tests::{socket_explicito_e_o_dono, cli_fala_com_o_servidor_e_recebe_o_id, servidor_calado_devolve_erro_do_app}` |
| CLI: quem não responde estoura o orçamento; pedido serializado volta igual | `cli::tests::{quem_nao_responde_estoura_o_orcamento, pedido_serializado_no_fio_volta_como_acao}` |
| Política: matriz 3 × 2 (política × origem) para apagar e digitar texto | `politica::tests::politica_e_origem_decidem_a_confirmacao` |
| Política: ação comum nunca pergunta; apagar e digitar são sensíveis; nome ida e volta | `politica::tests::{acao_comum_nunca_espera_confirmacao, apagar_e_digitar_sao_sensiveis_mas_acao_comum_nao, nome_da_politica_ida_e_volta}` |

## Spec 002 — Fase 8

| Funcionalidade | Teste |
|---|---|
| Busca no terminal alcança scrollback e destaca a viewport | `terminal::screen::tests::busca_alcanca_o_scrollback_e_destaca_na_viewport` |
| OSC 8: URI do hyperlink por célula e no grid | `terminal::screen::tests::hyperlink_osc8_aponta_para_a_celula` |
| Hyperlink só aceita esquemas seguros no clique | `arapua::app::busca::tests::hyperlink_so_aceita_esquemas_seguros` |
| Fallback de presença por processo/título/tela e sem sobrescrever hook | `core_state::agente::tests::{fallback_detecta_agente_por_processo_titulo_e_tela, fallback_nao_sobrescreve_hook_real_e_some_quando_sai}` |
| `/proc/<pid>/stat` do processo em primeiro plano | `terminal::pty::tests::stat_do_proc_separa_comm_com_espacos` |
| Cópia de arquivos locais ignorados para worktree nova | `git_repo::tests::worktree_nova_herda_so_arquivos_locais_ignorados`, `git_repo::tests::wildcard_de_arquivo_local_casa_nome_e_caminho` |
| Chaves novas de notificação/som/não perturbe/cópia local/fonte do terminal | `arapua::settings::tests::notificacao_do_sistema_som_e_fonte_do_terminal_vao_e_voltam` |
| `config.json` gerado é JSON válido e `load_de` preserva todas as chaves; todos os temas de terminal ida e volta; escapes de caminho | `arapua::settings::tests::{config_gerado_e_json_valido_e_load_de_preserva_tudo, todos_os_temas_de_terminal_sobrevivem_ao_config, caminho_com_aspas_sobrevive}` |
| CLI e deeplinks de `repo`, `worktree new/list` e `settings` | `control::cli::tests::repo_worktree_e_settings_viram_pedido`, `control::deeplink::tests::rotas_de_repo_e_worktree_novo` |
| Temas de terminal: todas as paletas distintas e roundtrip do nome | `terminal::palette::tests::paletas_diferem_entre_si` |
| Assinatura de linha muda com hyperlink e assinatura de fonte difere por família | `terminal::screen::tests::assinatura_muda_quando_link_ou_texto_muda`, `arapua::ui::terminal_view::tests::assinatura_da_fonte_difere_por_familia` |
| Atalhos de busca e salto de worktree são `Ctrl+Alt+…` configuráveis | `arapua::keymap::tests::salto_de_worktree_e_busca_tem_ctrl_alt_e_numero` |
| Seção de Configurações pelo nome do CLI/deeplink | `arapua::ui::settings::tests::secao_pelo_nome_aceita_rotulo_e_aliases` |

## Spec 002 — Fase 9

| Funcionalidade | Teste |
|---|---|
| Fila de atenção: ordem por espera, deduplicação aba/agente e agente sem notificação | `core_state::atencao::tests::{ordena_pelo_inicio_da_espera_e_deduplica_aba_agente, agente_esperando_sem_notificacao_entra_na_fila}` |
| Ações de atenção: focar superfície marca como vista; marcar lido respeita o agente | `core_state::event::atencao_event_tests::{focar_superficie_seleciona_a_aba_e_marca_como_vista, marcar_atencao_lida_marca_so_o_agente_escolhido}` |
| Revisão: alterações staged/árvore/não rastreado e diff; preparar/despreparar/descartar/commit | `git_repo::fase9_tests::{alteracoes_e_diff_mostram_staged_arvore_e_nao_rastreado, preparar_despreparar_descartar_e_commit}` |
| Checkpoints: snapshot sem tocar HEAD/índice, listar, restaurar e descartar | `git_repo::fase9_tests::checkpoint_salva_restaura_lista_e_descarta_sem_mexer_no_head` |
| Descarte de pasta não rastreada preserva arquivos ignorados dentro dela | `git_repo::fase9_tests::descartar_pasta_nao_rastreada_preserva_ignorados` |
| Atividade pelo último commit e branch integrada na padrão | `git_repo::fase9_tests::atividade_e_branch_integrada` |
| Broadcast no CLI/deeplink e na política como ação sensível | `control::cli::broadcast_cli_tests::broadcast_vira_pedido_com_texto_e_escopo`, `control::deeplink::broadcast_tests::broadcast_ida_e_volta`, `control::politica::tests::apagar_e_digitar_sao_sensiveis_mas_acao_comum_nao` |
| Preferências da fase 9 (`defaultAgent`, auto-arquivo/prune, tray) ida e volta e valores inválidos | `arapua::settings::tests::preferencias_da_fase_9_ida_e_volta` |
| Presets de agente acham PATH, pastas próprias e incluem `amp` | `arapua::app::fase9_presets_tests::presets_acham_path_e_diretorio_proprio_e_incluem_amp` |
| Ícone ARGB32 do tray e degradação silenciosa sem D-Bus | `arapua::app::tray::tests::{icone_argb_tem_tamanho_e_alpha, falha_de_conexao_marca_tray_indisponivel}` |
| Auto-arquivo/prune: limite em dias, branch integrada, pin/principal e prune só com confirmação | `arapua::app::fluxo::fase9_auto_tests::{auto_arquivo_respeita_limite_integracao_e_pin, prune_so_pergunta_para_arquivada_e_nunca_apaga_sozinho}` |

## Spec 002 — Fase 10

| Funcionalidade | Teste |
|---|---|
| Fila de agendamento: horário vencido, gatilho por falha, remoção e ordem estável | `core_state::agenda::tests::{vencidos_respeita_horario_e_ignora_gatilho_de_falha, por_falha_filtra_projeto_e_gatilho, remover_e_ordem_estavel}` |
| `SetTabRetomada` guarda o comando de conversa e pede gravação do estado | `core_state::event::tests::set_tab_retomada_guarda_comando_e_pede_gravacao` |
| Conversas dos agentes: índice Pi (cabeçalho/título), Claude/Codex, filtro por projeto e cache; retomada e uso de tokens/contexto (Pi/Claude/OpenCode por diretório) | `persistence::conversas::tests::{pi_indexa_cabecalho_e_primeira_mensagem_do_usuario, claude_e_codex_acham_id_cwd_e_titulo, indice_do_projeto_filtra_e_ordena_e_persiste, uso_do_pi_le_ultimo_usage_e_janela_do_modelo, uso_claude_soma_campos_e_rejeita_id_inseguro, uso_do_diretorio_opencode_pega_a_sessao_mais_recente_do_projeto}` |
| Fila de agendamentos persistida e corrupção avisada | `persistence::agenda::tests::fila_faz_ida_e_volta_e_corrompida_avisa` |
| Skill/MCP conhecidos: instalação/remoção idempotente, dry-run, JSON/TOML preservando terceiros e recusa de conflito | `persistence::extras::tests::{skill_instala_e_remove_idempotente_e_dry_run_nao_grava, mcp_json_instala_sem_apagar_terceiros_e_recusa_colisao, mcp_opencode_usa_mcp_servers_e_respeita_marca, mcp_codex_toml_preserva_config_e_remove_so_o_bloco_gerenciado, caminhos_dos_quatro_agentes_sao_distintos}` |
| MCP local por stdio: initialize/tools/list, mapeamento para CLI (inclusive agenda, `arapua_worktree_new`, `arapua_worktree_delete` e `arapua_agents`), erro propagado, notificação e JSON inválido | `arapua::mcp::tests::{initialize_e_list_dizem_capacidade_de_ferramentas, tools_call_mapeia_para_cli_e_propaga_erro, notificacao_nao_responde_e_json_ruim_vira_erro_de_parse}` |
| Consulta de agentes: protocolo ida e volta (worktree e todas), atividade das últimas linhas úteis da tela | `control::proto::tests::{consulta_de_abas_leva_o_caminho_percent_encoded, resposta_ida_e_volta_para_cada_pagina}`, `arapua::app::controle::tests::atividade_do_grid_pega_as_ultimas_linhas_uteis` |
| Agenda no CLI/deeplink/protocolo: `agenda add/list/cancel`, atraso `30m/2h/1d`, gatilho por falha, validação e ida e volta | `control::cli::broadcast_cli_tests::agenda_add_list_e_cancel_viram_pedido`, `control::deeplink::tests::agenda_recusa_acao_ambigua_ou_sem_gatilho`, `control::deeplink::tests::codificar_e_o_inverso_de_parse`, `control::proto::tests::resposta_ida_e_volta_para_cada_pagina` |
| Preferência `showTokenUsage` incluída na ida e volta do `config.json` | `arapua::settings::tests::preferencias_da_fase_9_ida_e_volta` |
| Agenda recusa atraso que estouraria o instante Unix | `arapua::app::agenda::tests::atraso_grande_e_recusado` |

## Desempenho (`#[ignore]`, `make bench` e `make quadro`)

Bancadas de medição, não de correção: `#[ignore]` para não entrarem no `make test`, e sempre em
`release` (em `dev` o número não significa nada). Referência e o que cada etapa significa em
`docs/desempenho.md`.

| Funcionalidade | Teste |
|---|---|
| Parse do emulador + snapshot de um quadro de 200×50 sujo (pior caso do desenho) | `terminal::tests::desempenho::feed_e_snapshot_de_quadro_cheio` |
| Só o parse do emulador, em MB/s | `terminal::tests::desempenho::feed_sem_snapshot` |
| Snapshot sem linha suja (quadro de pisca de cursor) | `terminal::tests::desempenho::snapshot_sem_mudanca_e_barato` |
| Segunda passada do stream: varredura de OSC em MB/s | `sessions::tests::desempenho::scanner_de_osc` |
| Gravação e leitura do `state.json` de 20 worktrees × 8 abas | `persistence::tests::desempenho::state_json_ida_e_volta` |
| `update` do caminho de cada prompt (título e diretório) | `core-state::tests::desempenho::update_do_caminho_de_prompt` |
| `update` de troca de worktree | `core-state::tests::desempenho::update_troca_de_worktree` |
| Quadro real do app com TUI sintética (p50/p90/p99 por etapa) | `make quadro` (`tools/desempenho/quadro.sh`) |

## Sem teste (depende de janela/entrada — validado à mão por screenshot)

Chip e card da conta do GitHub na barra de título (dependem do `gh` da máquina e de clique),
Layout do título, strip de abas, sidebar (buckets, ações), diálogos, divisores
(mouse), resize por teclado, zoom de fonte, cursor do mouse (I-beam), truncamento
de nomes longos, abrir/fechar worktree de verdade no git.

## Lacunas conhecidas

- ~~`key_to_bytes` sem teste~~: ~~extraído para `terminal::input` (função pura sobre
  `KeyChord`, 8 testes)~~ substituído pelo encoder do `ghostty-vt`: `input` só mapeia nome de
  tecla + modificadores (2 testes) e a sequência de bytes é coberta em `screen` (6 testes).
- Pintura da grade (`ui/terminal_view.rs`) depende de `Window` + `TextSystem`: a posição de cada
  trecho é `coluna × largura` (sem avanço natural do texto), validada por screenshot.
- A UI de presença (badge na linha e na aba, popover) depende de janela: validada
  por screenshot com `ARAPUA_UI_DEMO_AGENTES=1`.
- A seção `agentes` dos Ajustes (instalar/desinstalar/recarregar) depende de janela e de clique:
  validada por screenshot com `ARAPUA_UI_DEMO_OVERLAY=agentes`; o que o botão chama é o mesmo
  `agente::instalar_agente`/`remover_agente` exercitado pela CLI.
- O despacho `sessions::Evento` → `Event` no `Root::sinal` (aba viva e aba dormente) roda no laço de
  quadro e não é testado: a crate do binário não roda sem display.
- O despacho do socket dentro do `Root` (tradução `Acao` → `Event`) roda no laço de quadro: é
  validado à mão com o app aberto (`arapua tab new`, `arapua tab list`, deeplink `settings`), não
  por teste — a crate do binário não roda sem display.
