# Cobertura de testes por funcionalidade

Mapa do que existe hoje e onde está coberto. `make check` roda tudo
(`fmt-check` + `clippy -D warnings` + `cargo test --workspace`).

## core-state (32 testes, `crates/core-state/src/event.rs`)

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
| Selecionar worktree inexistente é no-op | `selecionar_worktree_inexistente_nao_muda_nada` |
| Buckets: pin vence arquivado, agrupamento | `pin_e_arquivar_movem_a_linha_de_bucket` |
| Criar worktree: comando com a branch pedida; nome vazio recusado | `criar_worktree_emite_comando_com_a_branch_pedida`, `criar_worktree_sem_nome_e_recusado` |
| Pasta sem git não cria worktree (com mensagem) | `pasta_nao_cria_worktree_e_explica_o_motivo` |
| Apagar worktree emite comando com branch | `apagar_worktree_emite_comando_com_branch` |
| Apagar "worktree" de pasta só sai do app | `apagar_worktree_de_pasta_remove_o_repositorio_sem_chamar_git` |
| Remover repositório conserta seleção e preserva os outros | `remover_repositorio_sai_do_app_e_conserta_a_selecao`, `remover_repositorio_preserva_a_worktree_de_outro` |
| Falha do git vira erro na barra de status | `falha_de_criacao_vira_erro_na_barra_de_status` |
| Nome automático `<adjetivo>-<animal>` determinístico | `crates/core-state/src/names.rs` (2 testes) |

## git-repo (8 testes, `crates/git-repo/src/lib.rs`)

| Funcionalidade | Teste |
|---|---|
| Classificar git × pasta; caminho inexistente é pasta | `classify_reconhece_repositorio_e_pasta`, `caminho_inexistente_e_pasta_e_worktrees_falha` |
| Listar worktrees (principal com branch) | `worktrees_lista_a_principal_com_a_branch` |
| Worktree adicional aparece com nome e branch | `worktrees_inclui_worktree_adicional` |
| Criar e remover worktree (ida e volta) | `cria_e_remove_worktree` |
| Branch padrão = branch atual sem remoto | `branch_padrao_e_a_branch_atual_sem_remoto` |
| Parser do porcelain: detached, bare, bloco inválido | `parse_porcelain_le_head_destacado_sem_branch`, `parse_porcelain_ignora_bare_e_bloco_sem_worktree` |

## terminal (14 testes, `crates/terminal/src/`)

| Funcionalidade | Teste |
|---|---|
| Shell sobe na PTY e responde a comando | `pty::tests::shell_roda_e_responde_ao_comando` |
| Resize da PTY não quebra a sessão | `pty::tests::resize_nao_quebra_a_sessao` |
| Texto e quebra de linha na grade | `screen::tests::escreve_texto_e_quebra_linha` |
| Cores e negrito chegam na célula | `screen::tests::cores_e_negrito_chegam_na_celula` |
| Cursor acompanha o texto | `screen::tests::cursor_anda_com_o_texto` |
| Título por OSC 0/2 | `screen::tests::titulo_reportado_por_osc_e_lido` |
| Teclas de controle (Enter, Tab, Backspace, Esc) | `input::tests::teclas_de_controle_viram_sequencia` |
| Setas e navegação viram CSI | `input::tests::setas_e_navegacao_viram_csi` |
| Texto vai como UTF-8 (acentos incluídos) | `input::tests::caractere_digitado_vai_como_utf8` |
| Ctrl+letra vira byte de controle | `input::tests::ctrl_letra_vira_byte_de_controle` |
| Atalhos do app não vazam para o shell | `input::tests::atalhos_do_app_nao_vazam_para_o_shell` |
| Ctrl+símbolo ignorado; tecla desconhecida é no-op | `input::tests::ctrl_com_simbolo_e_ignorado`, `input::tests::tecla_desconhecida_e_no_op` |
| Shift não muda o texto digitado | `input::tests::shift_nao_muda_o_texto_digitado` |

## arapua (binário, 1 teste)

| Funcionalidade | Teste |
|---|---|
| Strings de atalho parseiam no keymap | `keymap::tests::atalhos_de_resize_parseiam` |

## Sem teste (depende de janela/entrada — validado à mão por screenshot)

Layout do título, strip de abas, sidebar (buckets, ações), diálogos, divisores
(mouse), resize por teclado, zoom de fonte, cursor do mouse (I-beam), truncamento
de nomes longos, abrir/fechar worktree de verdade no git.

## Lacunas conhecidas

- ~~`key_to_bytes` sem teste~~: extraído para `terminal::input` (função pura sobre
  `KeyChord`, 8 testes); o binário só converte `Keystroke` → `KeyChord`.
- Persistência (fase 4) e presença de agente (fase 6) ainda não existem — não há o que
  cobrir.
