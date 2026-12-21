//! Telas e camadas: menu, Sobre, Configurações, diálogos, sidebar e layout da worktree.

use super::*;

/// Dicas com atalho dos botões de um painel, montadas uma vez por quadro (não por painel).
pub(super) struct DicasDoPainel {
    nova_aba: String,
    fechar_aba: String,
    dividir_direita: String,
    dividir_abaixo: String,
}

/// Estilo do workspace como filho da linha do `Root` (é o estilo do `AnyView::cached`).
pub(super) fn estilo_workspace() -> gpui::StyleRefinement {
    gpui::StyleRefinement::default()
        .flex()
        .flex_row()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
}

/// Estilo da raiz do próprio workspace: `size_full` porque, quando a view filha é desenhada
/// como raiz nos `bounds` do cache, `flex_1` não se aplica (não tem pai flex).
fn estilo_workspace_interno() -> gpui::StyleRefinement {
    gpui::StyleRefinement::default()
        .flex()
        .flex_row()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
}

impl DicasDoPainel {
    fn novas(shortcuts: &keymap::Shortcuts) -> Self {
        Self {
            nova_aba: format!("nova aba ({})", shortcuts.chord(Shortcut::NewTab)),
            fechar_aba: format!("fechar aba ({})", shortcuts.chord(Shortcut::CloseTab)),
            dividir_direita: format!(
                "dividir à direita ({})",
                shortcuts.chord(Shortcut::SplitRight)
            ),
            dividir_abaixo: format!("dividir abaixo ({})", shortcuts.chord(Shortcut::SplitDown)),
        }
    }
}

impl Root {
    /// Copia a mensagem de erro global para a área de transferência.
    pub(super) fn copiar_erro(&mut self, cx: &mut Context<Self>) {
        if let Some(erro) = &self.state.last_error {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(erro.clone()));
        }
        cx.notify();
    }

    /// Dispensa a faixa de erro global.
    pub(super) fn dispensar_erro(&mut self, cx: &mut Context<Self>) {
        self.state.last_error = None;
        cx.notify();
    }

    pub(super) fn status_line(&self) -> SharedString {
        if let Some((mensagem, ate)) = &self.status_sucesso
            && Instant::now() < *ate
        {
            return mensagem.clone().into();
        }

        let panes = self.state.layout.panes().len();
        let worktrees = self
            .state
            .repositories
            .iter()
            .map(|repo| repo.worktrees.len())
            .sum::<usize>();

        let painel = if panes == 1 { "painel" } else { "painéis" };
        let worktree = if worktrees == 1 {
            "worktree"
        } else {
            "worktrees"
        };

        format!("{panes} {painel} · {worktrees} {worktree}").into()
    }

    /// Texto de fps da barra de status (vazio quando a opção está desligada ou sem mediana).
    pub(super) fn fps_line(&self) -> Option<(String, u32)> {
        if !self.settings.show_fps {
            return None;
        }

        // Sem medição ainda, ou parado: não há taxa para mostrar (e mostrar 24 fps aqui seria
        // mentira — parado o app desenha de propósito só quando algo muda).
        if self.frame_ms <= 0.0 || self.idle {
            let texto = if self.idle { "ocioso" } else { "medindo…" };
            return Some((texto.to_owned(), self.palette().text_muted));
        }

        let fps = self.fps();
        let palette = self.palette();
        let cor = if fps >= 55.0 {
            palette.success
        } else if fps >= 30.0 {
            palette.warning
        } else {
            palette.danger
        };

        Some((format!("{fps:.0} fps · {:.1} ms", self.frame_ms), cor))
    }

    /// A camada modal aberta, pronta para ser o último filho do `render`.
    pub(super) fn overlay_element(
        &self,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let palette = *self.palette();

        if self.overlay.is_none()
            && let Some(worktree) = self.notificacoes_popover
        {
            return self.notificacoes_popover_element(worktree, &palette, cx);
        }

        match self.overlay.as_ref()? {
            Overlay::GerenciarScripts {
                escopo,
                itens,
                form,
                ..
            } => {
                let (titulo, vazio) = match escopo {
                    EscopoDoModal::Repo => (
                        "scripts deste repositório",
                        "nenhum comando neste repositório",
                    ),
                    EscopoDoModal::Global => ("scripts globais", "nenhum comando global"),
                };
                let palette_tipos = *self.palette();
                let linhas: Vec<crate::ui::script_manager::ItemDoGerenciador> = itens
                    .iter()
                    .map(|script| crate::ui::script_manager::ItemDoGerenciador {
                        id: script.id.clone(),
                        nome: script.nome.clone(),
                        tipo: script.tipo.rotulo(),
                        cor: cor_do_tipo(script.tipo, &palette_tipos),
                    })
                    .collect();

                let props = form.as_ref().map(|form| ScriptDialogProps {
                    nome: &form.nome,
                    comando: &form.comando,
                    tipo: form.tipo,
                    campo: form.campo,
                    erro: form.erro.as_deref(),
                    confirmar: "salvar",
                    cursor: self.blink_on,
                    caret: self.caret,
                });

                let weak = cx.weak_entity();
                Some(
                    crate::ui::script_manager::script_manager(
                        &palette,
                        titulo,
                        vazio,
                        &linhas,
                        props,
                        move |action, _, cx| {
                            weak.update(cx, |root, cx| root.on_gerenciar_action(action, cx))
                                .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::ContaDoGitHub { left, top } => {
                let escolhida = self
                    .raiz_do_repo_selecionado()
                    .and_then(|raiz| self.contas_por_repo.login(&raiz).map(str::to_owned));
                let pendente = self
                    .escolha_pendente
                    .as_ref()
                    .map(|(_, login)| login.as_str());
                let contas: Vec<ContaNoMenu> = self
                    .contas_gh
                    .iter()
                    .map(|conta| ContaNoMenu {
                        login: conta.login.clone(),
                        ativa: conta.ativa,
                        escolhida: escolhida.as_deref() == Some(conta.login.as_str()),
                        carregando: pendente == Some(conta.login.as_str()),
                    })
                    .collect();

                // A identidade que a env aplica nos commits (`GIT_AUTHOR_*`), quando já foi lida.
                let autor = escolhida
                    .as_deref()
                    .and_then(|login| self.sessoes_gh.get(login))
                    .and_then(|sessao| sessao.identidade.as_ref())
                    .map(|identidade| format!("{} <{}>", identidade.nome, identidade.email).into());

                let weak = cx.weak_entity();
                Some(
                    menu_de_contas(
                        &palette,
                        *left,
                        *top,
                        &contas,
                        autor,
                        self.contas_thread.is_some(),
                        {
                            move |action, _window, cx| {
                                weak.update(cx, |root, cx| root.on_conta_action(action, cx))
                                    .ok();
                            }
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::MenuDeScripts { left, top } => {
                let scripts: Vec<ScriptNoMenu> = self
                    .state
                    .scripts
                    .iter()
                    .map(|efetivo| ScriptNoMenu {
                        id: efetivo.script.id.clone(),
                        nome: efetivo.script.nome.clone(),
                        cor: cor_do_tipo(efetivo.script.tipo, &palette),
                        aba: self.aba_do_script(&efetivo.script.id),
                        global: efetivo.escopo == core_state::Escopo::Global,
                    })
                    .collect();

                let weak = cx.weak_entity();
                Some(
                    menu_de_scripts(
                        &palette,
                        *left,
                        *top,
                        &scripts,
                        move |action, window, cx| {
                            weak.update(cx, |root, cx| {
                                root.on_script_menu_action(action, window, cx)
                            })
                            .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::NovoScript {
                nome,
                comando,
                tipo,
                campo,
                erro,
            } => {
                let weak = cx.weak_entity();
                Some(
                    script_dialog(
                        &palette,
                        ScriptDialogProps {
                            nome,
                            comando,
                            tipo: *tipo,
                            campo: *campo,
                            erro: erro.as_deref(),
                            confirmar: "adicionar",
                            cursor: self.blink_on,
                            caret: self.caret,
                        },
                        std::rc::Rc::new(move |action, _, cx| {
                            weak.update(cx, |root, cx| root.on_script_dialog_action(action, cx))
                                .ok();
                        }),
                    )
                    .into_any_element(),
                )
            }
            Overlay::Paleta {
                consulta,
                selecao,
                categoria,
            } => {
                let linhas = self.paleta_linhas(consulta, *categoria);

                let weak = cx.weak_entity();
                Some(
                    palette_ui(
                        &palette,
                        consulta,
                        &linhas,
                        Some(*selecao),
                        self.blink_on,
                        {
                            let weak = weak.clone();
                            move |action, _, cx| {
                                weak.update(cx, |root, cx| match action {
                                    PaletteAction::Executar(indice) => {
                                        root.executar_paleta(indice, cx)
                                    }
                                    PaletteAction::Fechar => root.close_overlay(cx),
                                })
                                .ok();
                            }
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::Menu => {
                let weak = cx.weak_entity();
                let sidebar_visible = self.sidebar_visible;

                Some(
                    menu(
                        &palette,
                        sidebar_visible,
                        &self.settings.shortcuts,
                        move |action, _, cx| {
                            weak.update(cx, |root, cx| root.on_menu_action(action, cx))
                                .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::About => {
                let weak = cx.weak_entity();
                Some(
                    about(
                        &palette,
                        AboutProps {
                            name: NAME,
                            version: VERSION,
                            description: DESCRIPTION,
                            links: links(),
                        },
                        move |_, cx| {
                            weak.update(cx, |root, cx| root.close_overlay(cx)).ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            // A tela de Configurações não é modal: ela substitui o conteúdo da janela.
            Overlay::Kit => None,
            Overlay::Settings { .. } => None,
            Overlay::MenuDaLinha { worktree, top } => {
                let worktree = *worktree;
                let (pinned, archived) = self
                    .state
                    .worktree_location(worktree)
                    .map_or((false, false), |(_, linha)| (linha.pinned, linha.archived));
                let fraco = cx.weak_entity();
                Some(
                    menu_da_linha(
                        &palette,
                        self.menu_left(),
                        ancora(*top, window),
                        pinned,
                        archived,
                        move |action, _, cx| {
                            fraco
                                .update(cx, |root, cx| root.on_linha_action(worktree, action, cx))
                                .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::MenuDoRepo { repository, top } => {
                let repository = *repository;
                let git = self
                    .state
                    .repositories
                    .iter()
                    .any(|repo| repo.id == repository && repo.kind == RepoKind::Git);
                let fraco = cx.weak_entity();
                Some(
                    menu_do_repo(
                        &palette,
                        self.menu_left(),
                        ancora(*top, window),
                        git,
                        move |action, _, cx| {
                            fraco
                                .update(cx, |root, cx| root.on_repo_action(repository, action, cx))
                                .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::MenuDoTerminal {
                pane,
                left,
                top,
                pode_copiar,
                pode_colar,
            } => {
                let pane = *pane;
                let fraco = cx.weak_entity();
                Some(
                    menu_do_terminal(
                        &palette,
                        &self.settings.shortcuts,
                        *left,
                        *top,
                        *pode_copiar,
                        *pode_colar,
                        move |action, _, cx| {
                            fraco
                                .update(cx, |root, cx| root.on_terminal_action(pane, action, cx))
                                .ok();
                        },
                    )
                    .into_any_element(),
                )
            }
            Overlay::Atencao { .. } => self.atencao_element(&palette, cx),
            Overlay::Revisao => self.revisao_element(&palette, cx),
            Overlay::Checkpoints { .. } => self.checkpoints_element(&palette, cx),
            Overlay::Broadcast { .. } => self.broadcast_element(&palette, cx),
            Overlay::Confirm(dialog) => self.confirm_element(dialog, &palette, cx),
        }
    }

    /// Popover com as notificações de uma worktree (`02` §2.3).
    pub(super) fn notificacoes_popover_element(
        &self,
        worktree: WorktreeId,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let itens: Vec<notificacoes_ui::Item> = self
            .state
            .notificacoes
            .da_worktree(worktree)
            .into_iter()
            .map(|item| notificacoes_ui::Item {
                id: item.id,
                agente: item.agente.clone(),
                titulo: item.titulo.clone(),
                corpo: item.corpo.clone(),
                quando: hora_relativa(item.quando),
                lida: item.lida,
            })
            .collect();

        let nao_lidas = self.state.notificacoes.nao_lidas(Some(worktree));
        let fraco = cx.weak_entity();

        Some(
            notificacoes_ui::popover(
                palette,
                self.sidebar_width,
                &itens,
                nao_lidas,
                {
                    let fraco = fraco.clone();
                    move |id, _, cx| {
                        fraco
                            .update(cx, |root, cx| {
                                root.notificacoes_popover = None;
                                root.dispatch(Event::AbrirNotificacao(id), cx);
                            })
                            .ok();
                    }
                },
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dispatch(
                        Event::MarcarNotificacoesLidas {
                            worktree: Some(worktree),
                        },
                        cx,
                    );
                }),
                move |_, cx| {
                    fraco
                        .update(cx, |root, cx| {
                            root.notificacoes_popover = None;
                            cx.notify();
                        })
                        .ok();
                },
            )
            .into_any_element(),
        )
    }

    /// Cartão de confirmação (apagar worktree, remover repositório, nome da branch).
    pub(super) fn confirm_element(
        &self,
        pending: &Dialog,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        match pending {
            Dialog::DeleteWorktree { id, name, erro } => {
                let id = *id;
                let apagando = self.apagando_worktree(id);
                let message =
                    format!("O diretório de {name} será removido do disco. Não dá para desfazer.");
                let rotulo = if apagando { "apagando…" } else { "apagar" };
                let mut props = DialogProps::new("apagar worktree", &message, rotulo);
                props.confirmacao = Variante::Danger;
                props.confirm_loading = apagando;
                props.error = erro.clone().map(SharedString::from);
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());

                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(move |this, _, _, cx| this.confirm_delete(id, cx)),
                        cx.listener(|this, _, _, cx| this.close_dialog(cx)),
                    )
                    .into_any_element(),
                )
            }
            Dialog::NewWorktree {
                repository,
                name,
                prompt,
                campo,
                agentes,
                agente,
                bases,
                base,
                erro,
                ..
            } => {
                let repository = *repository;
                let criando = self.criando_worktree(repository);
                let message = if criando {
                    "criando a branch e a worktree…"
                } else {
                    "a branch vira o diretório da worktree; o prompt é opcional"
                };
                let escolhida = bases.get(*base).map_or("HEAD", String::as_str);
                let base_rotulo = format!("base · {escolhida}");

                let mut campo_branch = crate::ui::kit::field::Campo::new(name, "nome da branch")
                    .fundo(palette.background);
                if *campo == CampoNovaWorktree::Nome && !criando {
                    campo_branch = campo_branch.caret(self.caret, self.blink_on);
                }
                let campo_branch = crate::ui::kit::field::field(
                    palette,
                    "nova-worktree-branch",
                    campo_branch,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if this.criando_worktree(repository) {
                            return;
                        }
                        if let Some(Dialog::NewWorktree { campo, erro, .. }) =
                            this.confirm_dialog_mut()
                        {
                            *campo = CampoNovaWorktree::Nome;
                            *erro = None;
                        }
                        this.caret = usize::MAX;
                        cx.notify();
                    }),
                );

                let mut campo_prompt =
                    crate::ui::kit::field::Campo::new(prompt, "prompt para o agente (opcional)")
                        .fundo(palette.background);
                if *campo == CampoNovaWorktree::Prompt && !criando {
                    campo_prompt = campo_prompt.caret(self.caret, self.blink_on);
                }
                let campo_prompt = crate::ui::kit::field::field(
                    palette,
                    "nova-worktree-prompt",
                    campo_prompt,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if this.criando_worktree(repository) {
                            return;
                        }
                        if let Some(Dialog::NewWorktree { campo, erro, .. }) =
                            this.confirm_dialog_mut()
                        {
                            *campo = CampoNovaWorktree::Prompt;
                            *erro = None;
                        }
                        this.caret = usize::MAX;
                        cx.notify();
                    }),
                );

                let escolha_agente: AnyElement = if agentes.is_empty() {
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("nenhum agente instalado no PATH")
                        .into_any_element()
                } else {
                    let mut linha = div().flex().flex_row().flex_wrap().items_center().gap_1();
                    for (indice, nome) in agentes.iter().enumerate() {
                        linha = linha.child(crate::ui::kit::segmented::opcao(
                            palette,
                            gpui::ElementId::Name(format!("nova-worktree-agente-{indice}").into()),
                            *nome,
                            indice == *agente,
                            cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if this.criando_worktree(repository) {
                                    return;
                                }
                                if let Some(Dialog::NewWorktree {
                                    agente,
                                    campo,
                                    erro,
                                    ..
                                }) = this.confirm_dialog_mut()
                                {
                                    *agente = indice;
                                    *campo = CampoNovaWorktree::Agente;
                                    *erro = None;
                                }
                                cx.notify();
                            }),
                        ));
                    }
                    linha.into_any_element()
                };

                let rotulo = if criando { "criando…" } else { "criar" };
                let mut props = DialogProps::new("nova worktree", message, rotulo);
                props.confirm_loading = criando;
                props.error = erro.clone().map(SharedString::from);
                props.dica = Some("Tab alterna campo · ↑↓ escolhe · ↵ cria · Esc fecha".into());
                let rotulo_kit = crate::ui::kit::section::rotulo;
                props.body = Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_S))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_start()
                                .gap(px(theme::SPACE_S))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .child(rotulo_kit(palette, "branch"))
                                        .child(campo_branch),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .child(rotulo_kit(palette, "prompt"))
                                        .child(campo_prompt),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(rotulo_kit(palette, "agente"))
                                .child(escolha_agente),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.text_muted))
                                        .child(base_rotulo.clone()),
                                )
                                .child(bases.iter().enumerate().fold(
                                    lista_com_altura(
                                        palette,
                                        "nova-worktree",
                                        theme::NEW_WORKTREE_LIST_HEIGHT,
                                    ),
                                    |coluna, (indice, nome)| {
                                        coluna.child(opcao(
                                            palette,
                                            format!("nova-worktree-{indice}"),
                                            nome.clone(),
                                            indice == *base,
                                            cx.listener(move |this, _, _, cx| {
                                                if this.criando_worktree(repository) {
                                                    return;
                                                }
                                                if let Some(Dialog::NewWorktree {
                                                    base,
                                                    erro,
                                                    ..
                                                }) = this.confirm_dialog_mut()
                                                {
                                                    *base = indice;
                                                    *erro = None;
                                                    cx.notify();
                                                }
                                            }),
                                        ))
                                    },
                                )),
                        )
                        .into_any_element(),
                );

                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(|this, _, _, cx| this.confirm_new_worktree(cx)),
                        cx.listener(|this, _, _, cx| this.close_dialog(cx)),
                    )
                    .into_any_element(),
                )
            }
            Dialog::RemoveRepository { id, name, is_git } => {
                let id = *id;
                let message = if *is_git {
                    format!("{name} sai da lista do arapua. O repositório no disco não muda.")
                } else {
                    format!("{name} sai da lista do arapua. A pasta no disco não muda.")
                };

                let mut props = DialogProps::new("remover repositório", &message, "remover");
                props.confirmacao = Variante::Danger;
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());

                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(move |this, _, _, cx| this.confirm_remove_repository(id, cx)),
                        cx.listener(|this, _, _, cx| this.close_dialog(cx)),
                    )
                    .into_any_element(),
                )
            }
            Dialog::DescartarAlteracao {
                arquivo,
                caminho: _,
                estado: _,
            } => {
                let message = format!(
                    "As alterações em {arquivo} serão descartadas e o arquivo volta ao HEAD. Não dá para desfazer."
                );
                let mut props = DialogProps::new("descartar alterações", &message, "descartar");
                props.confirmacao = Variante::Danger;
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());
                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(|this, _, _, cx| {
                            this.confirmar_descarte_alteracao(cx);
                        }),
                        cx.listener(|this, _, _, cx| {
                            if this.revisao.is_some() {
                                this.overlay = Some(Overlay::Revisao);
                            } else {
                                this.overlay = None;
                            }
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
                )
            }
            Dialog::RestaurarCheckpoint { checkpoint, .. } => {
                let message = format!(
                    "O índice e a árvore de trabalho voltam ao checkpoint {checkpoint}; o HEAD continua na branch atual. O que foi alterado depois do checkpoint se perde."
                );
                let mut props = DialogProps::new("restaurar checkpoint", &message, "restaurar");
                props.confirmacao = Variante::Danger;
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());
                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(|this, _, _, cx| this.confirmar_restaurar_checkpoint(cx)),
                        cx.listener(|this, _, _, cx| {
                            this.overlay = None;
                            this.reabrir_checkpoints(cx);
                        }),
                    )
                    .into_any_element(),
                )
            }
            Dialog::DescartarCheckpoint { checkpoint, .. } => {
                let message = format!(
                    "A ref do checkpoint {checkpoint} será removida. O snapshot não poderá ser restaurado por aqui."
                );
                let mut props = DialogProps::new("descartar checkpoint", &message, "descartar");
                props.confirmacao = Variante::Danger;
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());
                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(|this, _, _, cx| this.confirmar_descartar_checkpoint(cx)),
                        cx.listener(|this, _, _, cx| {
                            this.overlay = None;
                            this.reabrir_checkpoints(cx);
                        }),
                    )
                    .into_any_element(),
                )
            }
            Dialog::AcaoExterna { resumo, .. } => {
                let mut props = DialogProps::new("ação externa", resumo, "executar");
                props.confirmacao = Variante::Danger;
                props.foco = Some(self.confirm_focus_confirm);
                props.dica = Some("Tab escolhe · ↵ confirma · Esc cancela".into());

                Some(
                    dialog(
                        palette,
                        props,
                        cx.listener(|this, _, _, cx| this.confirmar_acao_externa(cx)),
                        cx.listener(|this, _, _, cx| this.close_dialog(cx)),
                    )
                    .into_any_element(),
                )
            }
        }
    }

    pub(super) fn ask_remove_repository(&mut self, id: RepoId, cx: &mut Context<Self>) {
        let Some(repo) = self.state.repositories.iter().find(|repo| repo.id == id) else {
            return;
        };

        self.confirm(Dialog::RemoveRepository {
            id,
            name: repo.name.clone(),
            is_git: repo.kind == RepoKind::Git,
        });
        cx.notify();
    }

    pub(super) fn confirm_new_worktree(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::NewWorktree {
            repository,
            name,
            prompt,
            agentes,
            agente,
            bases,
            base,
            ..
        }) = self.confirm_dialog()
        else {
            return;
        };

        if self.criando_worktree(repository) {
            return;
        }

        let name = name.trim().to_owned();
        if name.is_empty() {
            if let Some(Dialog::NewWorktree { erro, .. }) = self.confirm_dialog_mut() {
                *erro = Some("a branch precisa de um nome".to_owned());
            }
            cx.notify();
            return;
        }
        // Sem branch nenhuma (repositório sem commit) o git resolve `HEAD` sozinho.
        let base = bases
            .get(base)
            .cloned()
            .unwrap_or_else(|| "HEAD".to_owned());
        if let Some(Dialog::NewWorktree { erro, .. }) = self.confirm_dialog_mut() {
            *erro = None;
        }

        let tarefa = (!prompt.trim().is_empty())
            .then(|| {
                agentes
                    .get(agente)
                    .copied()
                    .map(|agente| (agente, prompt.trim().to_owned()))
            })
            .flatten();
        self.create_worktree_named(repository, name, base, tarefa, cx);
    }

    pub(super) fn confirm_remove_repository(&mut self, id: RepoId, cx: &mut Context<Self>) {
        self.overlay = None;
        self.dispatch(Event::RemoveRepository(id), cx);
    }

    pub(super) fn close_dialog(&mut self, cx: &mut Context<Self>) {
        if self.dialogo_em_andamento() {
            return;
        }
        self.overlay = None;
        cx.notify();
    }

    /// Abre (ou fecha) o menu principal.
    pub(super) fn open_menu(&mut self, cx: &mut Context<Self>) {
        self.overlay = match self.overlay {
            Some(Overlay::Menu) => None,
            _ => Some(Overlay::Menu),
        };
        cx.notify();
    }

    /// Abre o "Sobre".
    pub(super) fn open_about(&mut self, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::About);
        cx.notify();
    }

    /// Abre a tela de Configurações.
    pub(super) fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.path_draft = self
            .settings
            .default_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        self.font_draft = self.settings.terminal_font.clone().unwrap_or_default();
        self.overlay = Some(Overlay::Settings {
            section: Section::default(),
            editing_path: false,
            capturing: None,
        });
        cx.notify();
    }

    /// Fecha a camada modal aberta.
    pub(super) fn close_overlay(&mut self, cx: &mut Context<Self>) {
        if self.dialogo_em_andamento() {
            return;
        }
        let Some(overlay) = &self.overlay else {
            return;
        };

        // Fechar no meio da captura não pode deixar o app sem atalho nenhum.
        let (capturing, editando_caminho) = match overlay {
            Overlay::Settings {
                capturing,
                editing_path,
                ..
            } => (capturing.is_some(), *editing_path),
            _ => (false, false),
        };

        // Sair com um campo em edição grava o que foi digitado: fechar sem Enter não pode jogar
        // fora o caminho ou o comando do gerenciador.
        if self.editing_manager {
            self.editing_manager = false;
            self.commit_manager();
        }
        if self.editing_font {
            self.editing_font = false;
            self.commit_font();
        }
        self.agenda_editando = false;
        self.agenda_select_aberto = agenda::SeletorAgenda::Fechado;
        if editando_caminho {
            self.commit_default_path(cx);
        }

        if matches!(
            self.overlay,
            Some(Overlay::Revisao) | Some(Overlay::Confirm(Dialog::DescartarAlteracao { .. }))
        ) {
            self.fechar_estado_revisao();
        }
        self.overlay = None;
        if capturing {
            keymap::apply(cx, &self.settings.shortcuts);
        }
        cx.notify();
    }

    /// Espera a combinação do atalho. Os bindings ficam zerados enquanto isso: senão a tecla
    /// apertada dispararia a ação antiga (Ctrl+T criaria uma aba em vez de virar atalho).
    pub(super) fn start_capture(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        cx.clear_key_bindings();
        if let Some(Overlay::Settings { capturing, .. }) = &mut self.overlay {
            *capturing = Some(shortcut);
        }
        cx.notify();
    }

    /// Sai da captura e devolve os atalhos ao keymap.
    pub(super) fn end_capture(&mut self, cx: &mut Context<Self>) {
        if let Some(Overlay::Settings { capturing, .. }) = &mut self.overlay {
            *capturing = None;
        }
        keymap::apply(cx, &self.settings.shortcuts);
        cx.notify();
    }

    /// Tecla apertada durante a captura: Esc cancela, Backspace volta ao padrão, o resto vira chord.
    pub(super) fn capture_key(
        &mut self,
        shortcut: Shortcut,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) {
        match keystroke.key.as_str() {
            "escape" => self.end_capture(cx),
            "backspace" => {
                self.settings.shortcuts.reset(shortcut);
                self.save_settings();
                self.end_capture(cx);
            }
            _ => {
                let chord = keystroke.unparse();

                if !keymap::usable(&chord) {
                    self.state.last_error = Some("o atalho precisa de Ctrl e Alt".to_owned());
                    cx.notify();
                    return;
                }

                if let Some(owner) = self.settings.shortcuts.owner(shortcut, &chord) {
                    self.state.last_error =
                        Some(format!("{chord} já é o atalho de {}", owner.label()));
                    cx.notify();
                    return;
                }

                self.settings.shortcuts.set(shortcut, &chord);
                self.save_settings();
                self.end_capture(cx);
            }
        }
    }

    /// O que o menu pediu.
    pub(super) fn on_menu_action(&mut self, action: MenuAction, cx: &mut Context<Self>) {
        match action {
            MenuAction::About => self.open_about(cx),
            MenuAction::Settings => self.open_settings(cx),
            MenuAction::Shortcuts => {
                self.open_settings(cx);
                if let Some(Overlay::Settings { section, .. }) = &mut self.overlay {
                    *section = Section::Atalhos;
                }
                cx.notify();
            }
            MenuAction::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
                self.close_overlay(cx);
            }
            MenuAction::Palette => self.abrir_paleta(None, cx),
            MenuAction::Notificacoes => self.alternar_inspetor(Painel::Notificacoes, cx),
            MenuAction::Agentes => {
                self.abrir_paleta(Some(core_state::paleta::Categoria::Agente), cx)
            }
            MenuAction::Close => self.close_overlay(cx),
        }
    }

    /// O que o card de opções da linha pediu.
    pub(super) fn on_linha_action(
        &mut self,
        worktree: WorktreeId,
        action: LinhaAction,
        cx: &mut Context<Self>,
    ) {
        self.overlay = None;

        match action {
            LinhaAction::Fixar => self.dispatch(Event::TogglePin(worktree), cx),
            LinhaAction::Arquivar => {
                let archived = self
                    .state
                    .worktree_location(worktree)
                    .is_some_and(|(_, linha)| linha.archived);
                self.dispatch(
                    Event::SetArchived {
                        worktree,
                        archived: !archived,
                    },
                    cx,
                );
            }
            LinhaAction::CopiarCaminho => {
                if let Some((_, linha)) = self.state.worktree_location(worktree) {
                    let caminho = linha.path.display().to_string();
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(caminho));
                }
                cx.notify();
            }
            LinhaAction::Apagar => self.ask_delete(worktree, cx),
            LinhaAction::Close => cx.notify(),
        }
    }

    /// O que o card de opções do repositório pediu.
    pub(super) fn on_repo_action(
        &mut self,
        repository: RepoId,
        action: RepoAction,
        cx: &mut Context<Self>,
    ) {
        self.overlay = None;

        match action {
            RepoAction::NovaWorktree => self.create_worktree(repository, cx),
            RepoAction::Remover => self.ask_remove_repository(repository, cx),
            RepoAction::Close => cx.notify(),
        }
    }

    /// Enter que confirmou um campo de Configurações: o keyup do GPUI ainda dispara um clique
    /// sintético no campo focado; consumir o carimbo evita reabrir a edição.
    fn consumir_enter_de_campo(&mut self) -> bool {
        self.campo_confirmado_em
            .take()
            .is_some_and(|quando| quando.elapsed() < Duration::from_millis(250))
    }

    /// Fecha qualquer campo de Configurações em edição (Tab/foco em outro campo): grava o que
    /// estava digitado antes de mudar o foco.
    pub(super) fn encerrar_edicoes_de_configuracoes(&mut self, cx: &mut Context<Self>) {
        if self.agenda_editando {
            self.agenda_editando = false;
        }
        if self.editing_font {
            self.editing_font = false;
            self.commit_font();
        }
        if self.editing_manager {
            self.editing_manager = false;
            self.commit_manager();
        }
        if matches!(
            self.overlay,
            Some(Overlay::Settings {
                editing_path: true,
                ..
            })
        ) {
            self.commit_default_path(cx);
        }
    }

    /// O que a tela de Configurações pediu.
    pub(super) fn on_settings_action(
        &mut self,
        action: SettingsAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Trocar de controle grava o campo que estava em edição; os próprios campos tratam o
        // próprio foco abaixo (com o carimbo do Enter e o cursor).
        let foco_em_campo = matches!(
            action,
            SettingsAction::FocusPath
                | SettingsAction::FocusFont
                | SettingsAction::FocusManager
                | SettingsAction::FocusAgenda
        );
        if !foco_em_campo && !matches!(action, SettingsAction::Back) {
            self.encerrar_edicoes_de_configuracoes(cx);
        }
        match action {
            SettingsAction::Back => {
                self.close_overlay(cx);
                window.focus(&self.focus);
            }
            SettingsAction::AlternarChave(chave) => {
                match chave {
                    crate::ui::settings::ChaveDeAgente::Presenca => {
                        self.settings.agent_presence_badges = !self.settings.agent_presence_badges;
                    }
                    crate::ui::settings::ChaveDeAgente::Notificacoes => {
                        self.settings.in_app_notifications = !self.settings.in_app_notifications;
                    }
                    crate::ui::settings::ChaveDeAgente::SilenciarFocada => {
                        self.settings.mute_notifications_for_active_surface =
                            !self.settings.mute_notifications_for_active_surface;
                    }
                    crate::ui::settings::ChaveDeAgente::Rico => {
                        self.settings.rich_agent_notifications =
                            !self.settings.rich_agent_notifications;
                    }
                    crate::ui::settings::ChaveDeAgente::Retomada => {
                        self.settings.resume_sessions = !self.settings.resume_sessions;
                    }
                    crate::ui::settings::ChaveDeAgente::Sistema => {
                        self.settings.system_notifications = !self.settings.system_notifications;
                    }
                    crate::ui::settings::ChaveDeAgente::Som => {
                        self.settings.notification_sound = !self.settings.notification_sound;
                    }
                    crate::ui::settings::ChaveDeAgente::NaoPerturbe => {
                        self.settings.do_not_disturb = !self.settings.do_not_disturb;
                    }
                }
                self.save_settings();
                cx.notify();
            }
            SettingsAction::Retencao(limite) => {
                self.settings.notification_retention = limite;
                self.state
                    .notificacoes
                    .definir_limite((limite > 0).then_some(limite));
                self.save_settings();
                cx.notify();
            }
            SettingsAction::CopiarArquivosLocais(ligado) => {
                self.settings.copy_local_files = ligado;
                self.save_settings();
                cx.notify();
            }
            SettingsAction::AgentePadrao(agente) => {
                let agente = agente.trim().to_owned();
                self.settings.default_agent = (!agente.is_empty()).then_some(agente);
                self.save_settings();
                cx.notify();
            }
            SettingsAction::AutoArquivoDias(dias) => {
                self.settings.auto_archive_days = dias;
                self.auto_arquivo_due = Some(Instant::now());
                self.save_settings();
                cx.notify();
            }
            SettingsAction::AutoArquivoIntegrada(ligado) => {
                self.settings.auto_archive_merged = ligado;
                self.auto_arquivo_due = Some(Instant::now());
                self.save_settings();
                cx.notify();
            }
            SettingsAction::AutoPruneDias(dias) => {
                self.settings.auto_prune_days = dias;
                self.auto_arquivo_due = Some(Instant::now());
                self.save_settings();
                cx.notify();
            }
            SettingsAction::Tray(ligado) => {
                self.settings.tray_enabled = ligado;
                self.tray_falhou = false;
                self.atualizar_tray(cx);
                self.save_settings();
                cx.notify();
            }
            SettingsAction::GerenciarScriptsGlobais => {
                self.abrir_gerenciador_global(cx);
                window.focus(&self.focus);
            }
            SettingsAction::EditarScriptGlobal(id) => {
                let itens = self.scripts_do_escopo(EscopoDoModal::Global);
                let form = itens
                    .iter()
                    .find(|item| item.id == id)
                    .map(|script| FormDoScript {
                        id: Some(script.id.clone()),
                        nome: script.nome.clone(),
                        comando: script.comando.clone(),
                        tipo: script.tipo,
                        campo: CampoDoScript::Nome,
                        erro: None,
                    });
                if form.is_some() {
                    self.overlay = Some(overlay_gerenciador(
                        EscopoDoModal::Global,
                        itens,
                        form,
                        true,
                    ));
                    window.focus(&self.focus);
                }
                cx.notify();
            }
            SettingsAction::RemoverScriptGlobal(id) => {
                if let Some(caminho) = persistence::scripts::caminho_global()
                    && let Err(erro) = persistence::scripts::remover(&caminho, &id)
                {
                    self.state.last_error = Some(format!("scripts: {erro}"));
                }
                self.recarregar_scripts(cx);
                cx.notify();
            }
            SettingsAction::CriarScriptsExemplo => {
                if let Err(erro) = persistence::scripts::salvar_exemplo_global() {
                    self.state.last_error = Some(format!("scripts: {erro}"));
                } else if let (Some(repository), Some(raiz)) =
                    (self.repo_selecionado(), self.raiz_do_repo_selecionado())
                {
                    let eventos = self.run(Command::LoadScripts { repository, raiz });
                    self.dispatch_many(eventos, cx);
                }
                cx.notify();
            }
            SettingsAction::Section(section) => {
                self.agenda_select_aberto = agenda::SeletorAgenda::Fechado;
                self.overlay = Some(Overlay::Settings {
                    section,
                    editing_path: false,
                    capturing: None,
                });
                cx.notify();
            }
            SettingsAction::Theme(pref) => {
                self.settings.theme = pref;
                self.save_settings();
                // As cores do terminal vêm do tema: reflete sem precisar reabrir a aba.
                let palette = *self.palette();
                for terminal in self.terminals.values_mut() {
                    terminal.set_colors(
                        palette.terminal_fg,
                        palette.terminal_bg,
                        palette == Palette::LIGHT,
                    );
                }
                cx.notify();
            }
            SettingsAction::TerminalTheme(theme) => {
                self.settings.terminal_theme = theme;
                self.save_settings();
                for terminal in self.terminals.values_mut() {
                    terminal.set_palette(theme);
                }
                cx.notify();
            }
            SettingsAction::FontDelta(delta) => self.zoom(delta, cx),
            SettingsAction::AppFontDelta(delta) => {
                self.settings
                    .set_app_font_size(self.settings.app_font_size + delta);
                self.save_settings();
                cx.notify();
            }
            SettingsAction::FocusManager => {
                if self.editing_manager || self.consumir_enter_de_campo() {
                    return;
                }
                self.encerrar_edicoes_de_configuracoes(cx);
                self.editing_manager = true;
                cx.notify();
            }
            SettingsAction::ManagerPadrao => {
                self.settings.file_manager = None;
                self.manager_draft.clear();
                self.editing_manager = false;
                self.save_settings();
                cx.notify();
            }
            SettingsAction::FocusPath => {
                if matches!(
                    self.overlay,
                    Some(Overlay::Settings {
                        editing_path: true,
                        ..
                    })
                ) || self.consumir_enter_de_campo()
                {
                    return;
                }
                self.encerrar_edicoes_de_configuracoes(cx);
                if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
                    *editing_path = true;
                }
                cx.notify();
            }
            SettingsAction::FocusFont => {
                if self.editing_font || self.consumir_enter_de_campo() {
                    return;
                }
                self.encerrar_edicoes_de_configuracoes(cx);
                self.font_draft = self.settings.terminal_font.clone().unwrap_or_default();
                self.editing_font = true;
                self.caret = usize::MAX;
                cx.notify();
            }
            SettingsAction::FontPadrao => {
                self.settings.terminal_font = None;
                self.font_draft.clear();
                self.editing_font = false;
                self.cell_font_family = None;
                self.save_settings();
                cx.notify();
            }
            SettingsAction::ShowFps(show) => {
                self.settings.show_fps = show;
                self.save_settings();
                cx.notify();
            }
            SettingsAction::LogFilter(filter) => {
                self.log_filter = filter;
                // Filtro novo muda a lista: volta para o fim, onde estão as linhas recentes.
                self.log_scroll
                    .scroll_to_item(0, gpui::ScrollStrategy::Bottom);
                cx.notify();
            }
            SettingsAction::ClearLog => {
                log::clear();
                self.log_version = log::version();
                cx.notify();
            }
            SettingsAction::CaptureShortcut(shortcut) => self.start_capture(shortcut, cx),
            SettingsAction::ResetShortcut(shortcut) => {
                self.settings.shortcuts.reset(shortcut);
                self.save_settings();
                self.end_capture(cx);
            }
            SettingsAction::ResetShortcuts => {
                self.settings.shortcuts.reset_all();
                self.save_settings();
                self.end_capture(cx);
            }
            SettingsAction::InstalarAgente(nome) => {
                if let Err(erro) = crate::agente::instalar_agente(nome) {
                    self.state.last_error = Some(erro);
                } else {
                    crate::log_info!("integração do {nome} instalada");
                }
                self.recarregar_agentes(cx);
            }
            SettingsAction::RemoverAgente(nome) => {
                if let Err(erro) = crate::agente::remover_agente(nome) {
                    self.state.last_error = Some(erro);
                } else {
                    crate::log_info!("integração do {nome} removida");
                }
                self.recarregar_agentes(cx);
            }
            SettingsAction::RecarregarAgentes => {
                self.recarregar_agentes(cx);
            }
            SettingsAction::MostrarUsoTokens(ligado) => {
                self.settings.show_token_usage = ligado;
                self.uso_due = None;
                self.uso_rx = None;
                self.uso_alvo_pendente = None;
                if !ligado {
                    self.uso_ativo = None;
                }
                self.save_settings();
                cx.notify();
            }
            SettingsAction::InstalarSkill(nome) => {
                self.aplicar_extra_agente(nome, persistence::extras::Operacao::InstalarSkill, cx);
            }
            SettingsAction::RemoverSkill(nome) => {
                self.aplicar_extra_agente(nome, persistence::extras::Operacao::RemoverSkill, cx);
            }
            SettingsAction::InstalarMcp(nome) => {
                self.aplicar_extra_agente(nome, persistence::extras::Operacao::InstalarMcp, cx);
            }
            SettingsAction::RemoverMcp(nome) => {
                self.aplicar_extra_agente(nome, persistence::extras::Operacao::RemoverMcp, cx);
            }
            SettingsAction::AgendaTipoPrompt(prompt) => {
                self.agenda_tipo_prompt = prompt;
                cx.notify();
            }
            SettingsAction::AgendaGatilhoFalha(falha) => {
                self.agenda_gatilho_falha = falha;
                cx.notify();
            }
            SettingsAction::AgendaAtraso(segundos) => {
                self.agenda_atraso = segundos;
                cx.notify();
            }
            SettingsAction::FocusAgenda => {
                if self.agenda_editando || self.consumir_enter_de_campo() {
                    return;
                }
                self.encerrar_edicoes_de_configuracoes(cx);
                self.agenda_editando = true;
                self.caret = usize::MAX;
                cx.notify();
            }
            SettingsAction::Agendar => {
                self.agenda_editando = false;
                self.criar_agendamento(cx);
            }
            SettingsAction::CancelarAgendamento(id) => {
                self.cancelar_agendamento(&id, cx);
            }
            SettingsAction::ExecutarAgendamento(id) => {
                self.disparar_agendamento(&id, cx);
            }
            SettingsAction::AgendaAbrirSeletorProjeto => self.abrir_select_projeto(cx),
            SettingsAction::AgendaAbrirSeletorWorktree => self.abrir_select_worktree(cx),
            SettingsAction::AgendaSelecionarProjeto(caminho) => {
                self.selecionar_projeto_agenda(caminho, cx);
            }
            SettingsAction::AgendaAlvo(caminho) => {
                self.selecionar_worktree_agenda(caminho, cx);
            }
        }
    }

    fn aplicar_extra_agente(
        &mut self,
        nome: &str,
        operacao: persistence::extras::Operacao,
        cx: &mut Context<Self>,
    ) {
        match crate::agente::aplicar_extra(nome, operacao, false) {
            Ok(linhas) => {
                for linha in linhas {
                    crate::log_info!("{linha}");
                }
            }
            Err(erro) => self.state.last_error = Some(erro),
        }
        self.recarregar_agentes(cx);
    }

    /// Relê o disco: quais agentes existem e o que já está instalado.
    pub(super) fn recarregar_agentes(&mut self, cx: &mut Context<Self>) {
        self.agentes = linhas_de_agentes();
        cx.notify();
    }

    /// A tela de Configurações com o estado atual.
    pub(super) fn settings_view(&self, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();
        let (section, editing, capturing) = match &self.overlay {
            Some(Overlay::Settings {
                section,
                editing_path,
                capturing,
            }) => (*section, *editing_path, *capturing),
            _ => (Section::default(), false, None),
        };

        let weak = cx.weak_entity();
        let presets_agente = presets_de_agente();
        let agenda_projetos = self.agenda_projetos_da_tela();
        let agenda_alvos = self.agenda_alvos_da_tela();
        let agenda_projeto_rotulo = self.agenda_projeto_rotulo();
        let agenda_worktree_rotulo = self.agenda_worktree_rotulo();
        let agenda_worktree_habilitado = self.agenda_worktree_habilitado();
        let agenda_projeto_aberto = self.agenda_select_aberto == agenda::SeletorAgenda::Projeto;
        let agenda_worktree_aberto = self.agenda_select_aberto == agenda::SeletorAgenda::Worktree;
        let agendamentos = self.agendamentos_da_tela();
        settings_screen(
            &palette,
            SettingsProps {
                section,
                theme: self.settings.theme,
                terminal_theme: self.settings.terminal_theme,
                font_size: self.settings.font_size,
                app_font_size: self.settings.app_font_size,
                default_path: &self.path_draft,
                editing_path: editing,
                file_manager: &self.manager_draft,
                editing_manager: self.editing_manager,
                font_family: &self.font_draft,
                editing_font: self.editing_font,
                cursor: self.blink_on,
                caret: self.caret,
                show_fps: self.settings.show_fps,
                log_filter: self.log_filter,
                logs: &self.logs_snapshot(),
                log_scroll: &self.log_scroll,
                shortcuts: &self.settings.shortcuts,
                capturing,
                agentes: &self.agentes,
                presets_agente: &presets_agente,
                default_agent: self.settings.default_agent.as_deref(),
                auto_archive_days: self.settings.auto_archive_days,
                auto_archive_merged: self.settings.auto_archive_merged,
                auto_prune_days: self.settings.auto_prune_days,
                tray_enabled: self.settings.tray_enabled,
                show_token_usage: self.settings.show_token_usage,
                agenda_projetos: &agenda_projetos,
                agenda_alvos: &agenda_alvos,
                agenda_projeto_rotulo,
                agenda_worktree_rotulo,
                agenda_worktree_habilitado,
                agenda_projeto_aberto,
                agenda_worktree_aberto,
                agendamentos: &agendamentos,
                agenda_tipo_prompt: self.agenda_tipo_prompt,
                agenda_gatilho_falha: self.agenda_gatilho_falha,
                agenda_atraso: self.agenda_atraso,
                agenda_draft: &self.agenda_draft,
                agenda_editando: self.agenda_editando,
                agent_presence_badges: self.settings.agent_presence_badges,
                in_app_notifications: self.settings.in_app_notifications,
                mute_notifications_for_active_surface: self
                    .settings
                    .mute_notifications_for_active_surface,
                rich_agent_notifications: self.settings.rich_agent_notifications,
                resume_sessions: self.settings.resume_sessions,
                notification_retention: self.settings.notification_retention,
                system_notifications: self.settings.system_notifications,
                notification_sound: self.settings.notification_sound,
                do_not_disturb: self.settings.do_not_disturb,
                copy_local_files: self.settings.copy_local_files,
                scripts: &self.scripts_globais_da_tela(),
                scripts_globais_path: persistence::scripts::caminho_global().map_or_else(
                    || "sem diretório de configuração".to_owned(),
                    |caminho| caminho.display().to_string(),
                ),
            },
            move |action, window, cx| {
                weak.update(cx, |root, cx| root.on_settings_action(action, window, cx))
                    .ok();
            },
        )
        .into_any_element()
    }

    /// Grava o comando do gerenciador digitado (vazio = padrão do sistema).
    pub(super) fn commit_manager(&mut self) {
        let comando = self.manager_draft.trim().to_owned();
        self.settings.file_manager = (!comando.is_empty()).then_some(comando);
        self.save_settings();
    }

    /// Grava a família de fonte do terminal digitada (vazio = padrão do tema).
    pub(super) fn commit_font(&mut self) {
        let fonte = self.font_draft.trim().to_owned();
        self.settings.terminal_font = (!fonte.is_empty()).then_some(fonte);
        self.cell_font_family = None;
        self.save_settings();
    }

    /// Grava o caminho padrão digitado (vazio = home) e sai da edição.
    pub(super) fn commit_default_path(&mut self, cx: &mut Context<Self>) {
        let draft = self.path_draft.trim().to_owned();
        self.settings.default_path = (!draft.is_empty()).then(|| std::path::PathBuf::from(&draft));

        if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
            *editing_path = false;
        }

        self.save_settings();
        cx.notify();
    }

    /// Abre uma confirmação no lugar do overlay atual (foco inicial em Cancelar).
    pub(super) fn confirm(&mut self, dialog: Dialog) {
        self.confirm_focus_confirm = false;
        self.overlay = Some(Overlay::Confirm(dialog));
    }

    /// A confirmação aberta, se for o caso.
    pub(super) fn confirm_dialog(&self) -> Option<Dialog> {
        match self.overlay.as_ref()? {
            Overlay::Confirm(dialog) => Some(dialog.clone()),
            _ => None,
        }
    }

    /// A confirmação aberta, para edição do nome da branch.
    pub(super) fn confirm_dialog_mut(&mut self) -> Option<&mut Dialog> {
        match self.overlay.as_mut()? {
            Overlay::Confirm(dialog) => Some(dialog),
            _ => None,
        }
    }

    pub(super) fn ask_delete(&mut self, id: WorktreeId, cx: &mut Context<Self>) {
        let Some((repo, worktree)) = self.state.worktree_location(id) else {
            return;
        };

        // Pasta comum não tem worktree git: apagar significa sair do app (`03` §1.3).
        if repo.kind == RepoKind::Folder {
            let repository = repo.id;
            self.ask_remove_repository(repository, cx);
            return;
        }

        self.confirm(Dialog::DeleteWorktree {
            id,
            name: worktree.name.clone(),
            erro: None,
        });
        cx.notify();
    }

    pub(super) fn confirm_delete(&mut self, id: WorktreeId, cx: &mut Context<Self>) {
        if self.apagando_worktree(id) {
            return;
        }
        if let Some(Dialog::DeleteWorktree { erro, .. }) = self.confirm_dialog_mut() {
            *erro = None;
        }
        // O diálogo fica aberto com o botão em "Apagando…" até o git responder.
        self.dispatch(Event::DeleteWorktree(id), cx);
    }

    /// Abre o diálogo de nova worktree, com nome sugerido no formato `<adjetivo>-<animal>`
    /// e a base escolhida numa lista das branches do repositório (`03` §2.1).
    ///
    /// `git branch` roda fora da thread de UI (o botão `+` mostra o spinner até a lista chegar);
    /// o diálogo abre com a última branch como base, ou `HEAD` sem repositório.
    pub(super) fn create_worktree(&mut self, repository: RepoId, cx: &mut Context<Self>) {
        let Some(repo) = self
            .state
            .repositories
            .iter()
            .find(|repo| repo.id == repository)
        else {
            return;
        };

        if self.preparando_worktree(repository) {
            return;
        }

        let path = repo.path.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let bases = git_repo::branches(&path).unwrap_or_default();
            tx.send(bases).ok();
        });
        self.trabalhos
            .push(Trabalho::ListarBranches { repository, rx });
        cx.notify();
    }

    /// Cria a worktree com o nome e a base já escolhidos.
    pub(super) fn create_worktree_named(
        &mut self,
        repository: RepoId,
        branch: String,
        base: String,
        tarefa: Option<(&'static str, String)>,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self
            .state
            .repositories
            .iter()
            .find(|repo| repo.id == repository)
        else {
            return;
        };

        let directory = branch.replace('/', "-");
        let path = worktrees_base_directory().join(&repo.name).join(directory);
        if let Some((agente, prompt)) = tarefa {
            self.tarefa_pendente = Some(TarefaPendente {
                path: path.clone(),
                agente,
                prompt,
            });
        }
        // O `setup` (e o prazo da worktree) só começa quando o git termina: o trabalho é assíncrono.
        self.dispatch(
            Event::CreateWorktree {
                repository,
                branch,
                path,
                base,
            },
            cx,
        );
    }

    pub(super) fn content(&mut self, cx: &Context<Self>) -> impl IntoElement {
        let palette = *self.palette();
        let mut row = div().relative().flex().flex_row().flex_1().min_h(px(0.0));

        // Com inspetor sobreposto a sidebar não cabe: escondê-la devolve largura ao terminal
        // sem mudar a preferência do usuário (ela volta quando o painel fecha).
        let largura_sidebar = if self.sidebar_visible && !self.focus_mode {
            self.sidebar_width + theme::DIVIDER
        } else {
            0.0
        };
        let largura_workspace = (self.ui_width - largura_sidebar).max(0.0);
        let inspetor_sobreposto = self.inspector.is_some()
            && largura_workspace
                < theme::WORKSPACE_MIN_WIDTH + self.inspector_width + theme::DIVIDER;
        let sidebar_visivel = self.sidebar_visible && !inspetor_sobreposto && !self.focus_mode;

        if sidebar_visivel {
            let sidebar: AnyElement = if let Some(view) = self.sidebar_view.clone() {
                AnyView::from(view)
                    .cached(crate::ui::sidebar::estilo(&palette, self.sidebar_width))
                    .into_any_element()
            } else {
                self.sidebar_element(cx)
            };
            row = row.child(sidebar).child(
                div()
                    .flex_none()
                    .w(px(theme::DIVIDER))
                    .h_full()
                    .bg(rgb(palette.border))
                    .cursor_col_resize()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            this.sidebar_drag = Some(event.position.x);
                            cx.notify();
                        }),
                    ),
            );
        }

        let workspace: AnyElement = if let Some(view) = self.workspace_view.clone() {
            AnyView::from(view)
                .cached(estilo_workspace())
                .into_any_element()
        } else {
            self.workspace_element(cx)
        };
        row = row.child(workspace);

        if self.inspector.is_some() && !self.focus_mode {
            let inspetor: AnyElement = if let Some(view) = self.inspector_view.clone() {
                AnyView::from(view)
                    .cached(crate::ui::inspector::estilo(&palette, self.inspector_width))
                    .into_any_element()
            } else {
                self.inspector_element(cx)
            };

            if inspetor_sobreposto {
                let largura = self
                    .inspector_width
                    .min(theme::INSPECTOR_OVERLAY_MAX_WIDTH)
                    .min((self.ui_width * 0.8).max(theme::INSPECTOR_MIN_WIDTH))
                    .max(theme::INSPECTOR_MIN_WIDTH);
                row = row
                    .child(
                        div()
                            .id("inspector-responsive-backdrop")
                            .occlude()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .bg(rgba(theme::OVERLAY_SCRIM))
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, _| {})
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.inspector = None;
                                this.settings.inspector = InspectorPref::Nenhum;
                                this.save_settings();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("inspector-responsive-panel")
                            .occlude()
                            .absolute()
                            .top_0()
                            .right_0()
                            .h_full()
                            .w(px(largura))
                            .shadow_lg()
                            .child(inspetor),
                    );
            } else {
                row = row
                    .child(
                        div()
                            .flex_none()
                            .w(px(theme::DIVIDER))
                            .h_full()
                            .bg(rgb(palette.border))
                            .cursor_col_resize()
                            .on_mouse_down(
                                gpui::MouseButton::Left,
                                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                    this.inspector_drag = Some(event.position.x);
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(inspetor);
            }
        }

        row
    }

    /// Desenha o workspace (árvore de splits e painéis) com uma raiz de estilo fixo, repetida
    /// pela view em cache do `Root`.
    pub(super) fn workspace_element(&mut self, cx: &Context<Self>) -> AnyElement {
        let layout = match &self.layout_cache {
            Some(cache) if **cache == self.state.layout => Rc::clone(cache),
            _ => {
                let cache = Rc::new(self.state.layout.clone());
                self.layout_cache = Some(Rc::clone(&cache));
                cache
            }
        };
        let dicas = DicasDoPainel::novas(&self.settings.shortcuts);
        let mut raiz = div();
        *raiz.style() = estilo_workspace_interno();
        if let Some(pane) = self
            .pane_zoom
            .and_then(|pane| self.state.layout.pane(pane))
            .cloned()
        {
            let zoom = Layout::Pane(pane);
            raiz.child(self.layout_element(&zoom, &dicas, cx))
        } else {
            raiz.child(self.layout_element(&layout, &dicas, cx))
        }
        .into_any_element()
    }

    /// Desenha o conteúdo do inspetor (notificações ou resumo do git) com os dados de agora.
    pub(super) fn inspector_element(&self, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();
        let Some(painel) = self.inspector else {
            return div().into_any_element();
        };

        // Só o painel de notificações usa esta lista; no de Git ela era montada (clonando
        // título e corpo e formatando a hora) para nada.
        let linhas: Vec<NotificacaoLinha> = if painel == Painel::Notificacoes {
            self.state
                .notificacoes
                .itens()
                .iter()
                .filter(|notificacao| !self.inspector_filtro.so_nao_lidas || !notificacao.lida)
                .filter(|notificacao| {
                    !self.inspector_filtro.so_worktree
                        || notificacao.worktree.is_some()
                            && notificacao.worktree == self.state.selected_worktree
                })
                .map(|notificacao| NotificacaoLinha {
                    id: notificacao.id,
                    titulo: notificacao.titulo.clone(),
                    corpo: notificacao.corpo.clone(),
                    quando: hora_relativa(notificacao.quando),
                    lida: notificacao.lida,
                })
                .collect()
        } else {
            Vec::new()
        };

        let weak = cx.weak_entity();
        let inspetor = inspector(
            &palette,
            self.inspector_width,
            painel,
            self.inspector_filtro,
            &linhas,
            self.resumo.as_ref(),
            self.resumo_thread.is_some() && self.resumo_manual,
            move |action, window, cx| {
                weak.update(cx, |root, cx| match action {
                    InspectorAction::Aba(painel) => root.alternar_inspetor(painel, cx),
                    InspectorAction::Fechar => {
                        root.inspector = None;
                        root.settings.inspector = InspectorPref::Nenhum;
                        root.save_settings();
                        cx.notify();
                    }
                    InspectorAction::SoEsteWorktree(ligado) => {
                        root.inspector_filtro.so_worktree = ligado;
                        cx.notify();
                    }
                    InspectorAction::SoNaoLidas(ligado) => {
                        root.inspector_filtro.so_nao_lidas = ligado;
                        cx.notify();
                    }
                    InspectorAction::Abrir(id) => root.dispatch(Event::AbrirNotificacao(id), cx),
                    InspectorAction::MarcarLida(id) => {
                        root.dispatch(Event::MarcarNotificacaoLida(id), cx);
                    }
                    InspectorAction::Remover(id) => {
                        root.dispatch(Event::RemoverNotificacao(id), cx);
                    }
                    InspectorAction::MarcarTodas => {
                        let worktree = root
                            .inspector_filtro
                            .so_worktree
                            .then_some(root.state.selected_worktree)
                            .flatten();
                        root.dispatch(Event::MarcarNotificacoesLidas { worktree }, cx);
                    }
                    InspectorAction::LimparFiltros => {
                        root.inspector_filtro = Default::default();
                        cx.notify();
                    }
                    InspectorAction::Atualizar => {
                        root.resumo_manual = true;
                        root.resumo_due = Some(Instant::now());
                        root.carregar_resumo();
                        cx.notify();
                    }
                })
                .ok();
                let _ = window;
            },
        );

        inspetor.into_any_element()
    }

    pub(super) fn sidebar_element(&self, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();

        // Não lidas em uma passada só por quadro: antes cada linha (e cada marca de agente)
        // varria o histórico inteiro de notificações.
        let mut nao_lidas: HashMap<WorktreeId, (usize, HashMap<String, usize>)> = HashMap::new();
        for notificacao in self.state.notificacoes.itens() {
            if notificacao.lida {
                continue;
            }
            let Some(worktree) = notificacao.worktree else {
                continue;
            };
            let (total, por_agente) = nao_lidas.entry(worktree).or_default();
            *total += 1;
            if let Some(agente) = &notificacao.agente {
                *por_agente.entry(agente.clone()).or_default() += 1;
            }
        }

        let mut sections: Vec<AnyElement> = Vec::new();

        if self.state.repositories.is_empty() {
            sections.push(
                sidebar::empty_state(
                    &palette,
                    self.abrindo_repositorio,
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.pick_repository(window, cx)
                    }),
                )
                .into_any_element(),
            );
        }

        for (indice, repository) in self.state.repositories.iter().enumerate() {
            let repo_id = repository.id;

            // Divisor entre projetos: sem ele, com muitos repositórios, as seções viram uma
            // lista só.
            if indice > 0 {
                sections.push(sidebar::separator(&palette).into_any_element());
            }

            let mut header_actions: Vec<AnyElement> = Vec::new();

            header_actions.push(
                icon_button_with_hint(
                    &palette,
                    gpui::ElementId::NamedInteger(
                        SharedString::new_static("section-menu"),
                        repo_id.get(),
                    ),
                    IconName::Ellipsis,
                    "Opções do repositório",
                    cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.open_repo_menu(repo_id, window, cx);
                    }),
                )
                .into_any_element(),
            );

            if repository.kind == RepoKind::Git {
                let preparando = self.preparando_worktree(repo_id);
                header_actions.push(
                    icon_button_with_hint_loading(
                        &palette,
                        gpui::ElementId::NamedInteger(
                            SharedString::new_static("section-new-worktree"),
                            repo_id.get(),
                        ),
                        IconName::Plus,
                        if preparando {
                            "Carregando branches…"
                        } else {
                            "Nova worktree"
                        },
                        preparando,
                        cx.listener(move |this, _, _, cx| this.create_worktree(repo_id, cx)),
                    )
                    .into_any_element(),
                );
            }

            sections.push(
                sidebar::section_header(
                    &palette,
                    repo_id.get(),
                    repository.name.clone(),
                    repository.worktrees.len(),
                    repository.collapsed,
                    header_actions,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.dispatch(Event::ToggleCollapsed(repo_id), cx);
                        // O colapso é lembrado quando a mão para: um clique por engano no chevron
                        // não pode decidir o estado da próxima abertura.
                        this.sidebar_save_due = Some(Instant::now() + SIDEBAR_SAVE_DELAY);
                    }),
                )
                .into_any_element(),
            );

            if repository.collapsed {
                continue;
            }

            let mut rows: Vec<AnyElement> = Vec::new();

            for bucket in [Bucket::Pinned, Bucket::Active, Bucket::Archived] {
                let count = repository.by_bucket(bucket).count();

                // Rótulo só nos grupos que precisam de nome (e nada de grupo vazio).
                let label = match bucket {
                    Bucket::Pinned => Some("fixadas"),
                    Bucket::Archived => Some("arquivadas"),
                    Bucket::Active => None,
                };

                if let Some(label) = label.filter(|_| count > 0) {
                    rows.push(sidebar::bucket_label(&palette, label).into_any_element());
                }

                for worktree in repository.by_bucket(bucket) {
                    rows.push(self.worktree_row(&palette, repository, worktree, &nao_lidas, cx));
                }
            }

            if !rows.is_empty() {
                sections.push(sidebar::rows_group(&palette, rows).into_any_element());
            }
        }

        sidebar::sidebar(
            &palette,
            self.sidebar_width,
            !self.state.repositories.is_empty(),
            self.abrindo_repositorio,
            cx.listener(|this, _: &ClickEvent, window, cx| this.pick_repository(window, cx)),
            sections,
        )
        .into_any_element()
    }

    /// Linha de worktree com as marcas dos agentes e o ponto agregado de não lidas.
    pub(super) fn worktree_row(
        &self,
        palette: &Palette,
        repository: &Repository,
        worktree: &Worktree,
        nao_lidas_da_worktree: &HashMap<WorktreeId, (usize, HashMap<String, usize>)>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = worktree.id;
        let archived = worktree.archived;
        let selected = self.state.selected_worktree == Some(id);
        let (total_nao_lidas, nao_lidas_por_agente) = nao_lidas_da_worktree
            .get(&id)
            .map_or((0, None), |(total, por_agente)| (*total, Some(por_agente)));

        let mut actions: Vec<AnyElement> = Vec::new();

        if self.settings.agent_presence_badges {
            // Um badge por agente (o mesmo agente em duas abas não vira dois chips).
            let agentes: Vec<&core_state::agente::Agente> = self
                .layout_da_worktree(id)
                .map(|layout| {
                    core_state::agente::resumo(
                        layout
                            .panes()
                            .into_iter()
                            .flat_map(|pane| pane.tabs.iter())
                            .flat_map(|tab| tab.agents.iter()),
                    )
                    .into_iter()
                    .take(3)
                    .collect()
                })
                .unwrap_or_default();

            // A marca mostra só a presença; a não lida entra na dica dela e no ponto agregado
            // abaixo. O clique abre o popover da worktree (`02` §2.3).
            for agente in &agentes {
                let nao_lidas = nao_lidas_por_agente
                    .and_then(|por_agente| por_agente.get(&agente.id).copied())
                    .unwrap_or(0);
                actions.push(
                    agent_badge::marca(
                        palette,
                        agent_badge::id_da_marca("agente-worktree", id.get(), &agente.id),
                        agente,
                        nao_lidas > 0,
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.notificacoes_popover =
                            (this.notificacoes_popover != Some(id)).then_some(id);
                        cx.notify();
                    }))
                    .into_any_element(),
                );
            }
        }

        // Ponto agregado de todas as não lidas da worktree, com ou sem agente: é o sinal
        // visível de que algo pede atenção, e também o alvo do popover.
        if total_nao_lidas > 0 {
            actions.push(
                notificacoes_ui::ponto(
                    palette,
                    gpui::ElementId::NamedInteger(SharedString::new_static("nao-lida"), id.get()),
                    total_nao_lidas,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.notificacoes_popover =
                            (this.notificacoes_popover != Some(id)).then_some(id);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            );
        }

        // As ações da linha (fixar, arquivar, copiar, apagar) ficam visíveis no `⋯`
        // (`02` §2.3) e também na palette.
        actions.push(
            icon_button_with_hint(
                palette,
                gpui::ElementId::NamedInteger(SharedString::new_static("worktree-menu"), id.get()),
                IconName::Ellipsis,
                "Opções da worktree",
                cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.open_linha_menu(id, window, cx);
                }),
            )
            .into_any_element(),
        );

        // Título = branch (o cabeçalho do grupo já diz o repositório); o nome da pasta só entra
        // quando difere do título, então a worktree principal fica numa linha só.
        let titulo = match repository.kind {
            RepoKind::Folder => worktree.name.clone(),
            RepoKind::Git => worktree.detail(),
        };

        let mut detail = match repository.kind {
            RepoKind::Folder => Some("pasta".to_owned()),
            RepoKind::Git => (worktree.name != titulo && worktree.name != repository.name)
                .then(|| worktree.name.clone()),
        };

        if archived {
            detail = Some(match detail {
                Some(detail) => format!("{detail} · arquivada"),
                None => "arquivada".to_owned(),
            });
        }

        sidebar::row(
            palette,
            gpui::ElementId::NamedInteger(SharedString::new_static("worktree-row"), id.get()),
            titulo,
            detail.map(SharedString::from),
            selected,
            actions,
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Event::SelectWorktree(id), cx);
            }),
        )
        .into_any_element()
    }

    /// Abre o card de opções da linha, ancorado na altura do clique.
    pub(super) fn open_linha_menu(
        &mut self,
        worktree: WorktreeId,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.overlay = Some(Overlay::MenuDaLinha {
            worktree,
            top: f32::from(window.mouse_position().y),
        });
        cx.notify();
    }

    /// Abre o card de opções do projeto, ancorado na altura do clique.
    pub(super) fn open_repo_menu(
        &mut self,
        repository: RepoId,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.overlay = Some(Overlay::MenuDoRepo {
            repository,
            top: f32::from(window.mouse_position().y),
        });
        cx.notify();
    }

    /// Abre o menu de contexto do terminal no ponteiro do clique direito.
    pub(super) fn abrir_menu_do_terminal(
        &mut self,
        pane: PaneId,
        posicao: gpui::Point<gpui::Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // Copiar só vale para a seleção deste painel: a seleção mora no terminal da aba dele, e
        // copiar o que está marcado em outro split não é "copiar o que eu vejo marcado aqui".
        let pode_copiar = self
            .state
            .layout
            .pane(pane)
            .and_then(|pane| pane.selected)
            .and_then(|aba| self.terminal_for(aba))
            .is_some_and(terminal::Terminal::tem_selecao);

        self.overlay = Some(Overlay::MenuDoTerminal {
            pane,
            left: ancora_left(f32::from(posicao.x), window),
            top: ancora(f32::from(posicao.y), window),
            // Lidos uma vez, na abertura: o card não relê o clipboard a cada quadro.
            pode_colar: cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .is_some(),
            pode_copiar,
        });
        cx.notify();
    }

    /// Item escolhido no menu de contexto do terminal.
    pub(super) fn on_terminal_action(
        &mut self,
        pane: PaneId,
        action: TerminalAction,
        cx: &mut Context<Self>,
    ) {
        self.overlay = None;

        match action {
            // Só a seleção da aba deste painel: copiar a de outro split seria outra coisa.
            TerminalAction::Copiar => {
                let aba = self.state.layout.pane(pane).and_then(|pane| pane.selected);
                if aba
                    .and_then(|aba| self.terminal_for(aba))
                    .is_some_and(terminal::Terminal::tem_selecao)
                {
                    self.copy_selection(cx);
                }
            }
            TerminalAction::Colar => {
                // Colar vai para o painel do card, não para o foco do momento do clique no item.
                self.dispatch(Event::FocusPane(pane), cx);
                self.paste_clipboard(cx);
            }
            TerminalAction::Close => {}
        }

        cx.notify();
    }

    /// X do card de opções: colado à direita da sidebar.
    pub(super) fn menu_left(&self) -> f32 {
        self.sidebar_width + 6.0
    }

    /// Layout de uma worktree (a ativa mora no `State::layout`).
    pub(super) fn layout_da_worktree(&self, id: WorktreeId) -> Option<&Layout> {
        if Some(id) == self.state.selected_worktree {
            return Some(&self.state.layout);
        }

        self.state.layouts.get(&id)
    }

    /// Abre o seletor de diretórios e adiciona o que for escolhido.
    pub(super) fn pick_repository(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.abrindo_repositorio {
            return;
        }
        // O botão `+` mostra o spinner enquanto o portal está aberto e até o resultado virar
        // `OpenRepository`; reabrir o portal com outro já aberto criaria dois pedidos.
        self.abrindo_repositorio = true;
        cx.notify();

        // O seletor abre na pasta do projeto em foco: o `prompt_for_paths` do GPUI não expõe
        // `current_folder`, então o pedido vai direto ao portal (mesmo `ashpd` que ele usa).
        let inicio = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo.path.clone())
            .or_else(|| self.settings.default_path.clone())
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from));

        cx.spawn_in(window, async move |this: WeakEntity<Root>, cx| {
            let pedido = ashpd::desktop::file_chooser::OpenFileRequest::default()
                .title("abrir repositório")
                .accept_label("abrir")
                .multiple(true)
                .directory(true);

            let pedido = match &inicio {
                Some(inicio) => match pedido.current_folder(inicio.as_path()) {
                    Ok(pedido) => pedido,
                    Err(erro) => {
                        crate::log_warn!("pasta inicial inválida ({erro}); abrindo no padrão");
                        ashpd::desktop::file_chooser::OpenFileRequest::default()
                            .title("abrir repositório")
                            .accept_label("abrir")
                            .multiple(true)
                            .directory(true)
                    }
                },
                None => pedido,
            };

            let paths = match pedido.send().await {
                Ok(pedido) => match pedido.response() {
                    Ok(resposta) => resposta
                        .uris()
                        .iter()
                        .filter_map(|uri| uri.to_file_path().ok())
                        .collect::<Vec<_>>(),
                    Err(_) => Vec::new(),
                },
                Err(erro) => {
                    crate::log_warn!("seletor de pasta não abriu: {erro}");
                    Vec::new()
                }
            };

            this.update_in(cx, |root, _, cx| {
                root.abrindo_repositorio = false;
                for path in paths {
                    let kind = classify(&path);
                    root.dispatch(Event::OpenRepository { path, kind }, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Desenha a árvore de layout: split vira linha/coluna com as razões, folha vira painel.
    pub(super) fn layout_element(
        &mut self,
        layout: &Layout,
        dicas: &DicasDoPainel,
        cx: &Context<Self>,
    ) -> AnyElement {
        let palette = *self.palette();

        match layout {
            Layout::Pane(pane) => self.pane_element(pane, dicas, cx),
            Layout::Split(split) => {
                let first = self.layout_element(&split.first, dicas, cx);
                let second = self.layout_element(&split.second, dicas, cx);
                let ratio = split.ratio.clamp(0.1, 0.9);

                let container = div().flex().flex_1().min_w(px(0.0)).min_h(px(0.0));

                let container = if split.axis == Axis::Horizontal {
                    container.flex_row()
                } else {
                    container.flex_col()
                };

                let Some(first_pane) = split.first.panes().first().map(|pane| pane.id) else {
                    return container.into_any_element();
                };
                let axis = split.axis;

                // Divisor: arrastar move a razão, e o cursor mostra a direção.
                let mut divider = div().flex_none().bg(rgb(palette.border)).on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                        this.dragging = Some((first_pane, axis, event.position));
                        cx.notify();
                    }),
                );

                divider = match split.axis {
                    Axis::Horizontal => divider.w(px(theme::DIVIDER)).h_full().cursor_col_resize(),
                    Axis::Vertical => divider.h(px(theme::DIVIDER)).w_full().cursor_row_resize(),
                };

                container
                    .child(
                        div()
                            .flex()
                            .flex_basis(relative(ratio))
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(first),
                    )
                    .child(divider)
                    .child(
                        div()
                            .flex()
                            .flex_basis(relative(1.0 - ratio))
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(second),
                    )
                    .into_any_element()
            }
        }
    }

    pub(super) fn pane_element(
        &mut self,
        pane: &Pane,
        dicas: &DicasDoPainel,
        cx: &Context<Self>,
    ) -> AnyElement {
        let palette = *self.palette();

        let focused = self.state.focused == Some(pane.id);
        let pane_id = pane.id;

        let mut tabs = Vec::new();
        for item in &pane.tabs {
            let id: TabId = item.id;
            let selecionada = pane.selected == Some(id);

            // Marca do agente da aba (o mesmo glifo da sidebar, `02` §3.2).
            let badge =
                (self.settings.agent_presence_badges && !item.agents.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .children(
                            item.agents
                                .iter()
                                .take(3)
                                .map(|agente| {
                                    let nao_lidas =
                                        self.state.notificacoes.nao_lidas_da_aba(id, &agente.id);
                                    agent_badge::marca(
                                        &palette,
                                        agent_badge::id_da_marca(
                                            "agente-aba",
                                            id.get(),
                                            &agente.id,
                                        ),
                                        agente,
                                        nao_lidas > 0,
                                    )
                                })
                                .collect::<Vec<_>>(),
                        )
                        .into_any_element()
                });

            let titulo = div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .min_w(px(0.0))
                .overflow_hidden()
                .child(SharedString::from(item.title.clone()))
                .children(badge);

            tabs.push(tab(
                &palette,
                id.get(),
                titulo,
                dicas.fechar_aba.clone(),
                selecionada,
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dispatch(Event::SelectTab(id), cx);
                }),
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.dispatch(Event::CloseTab(id), cx);
                }),
            ));
        }

        let actions = vec![
            icon_button_with_hint(
                &palette,
                gpui::ElementId::NamedInteger(
                    SharedString::new_static("pane-new-tab"),
                    pane_id.get(),
                ),
                IconName::Plus,
                dicas.nova_aba.clone(),
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::NewTab(pane_id), cx);
                }),
            ),
            icon_button_with_hint(
                &palette,
                gpui::ElementId::NamedInteger(
                    SharedString::new_static("pane-split-right"),
                    pane_id.get(),
                ),
                IconName::SplitRight,
                dicas.dividir_direita.clone(),
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::SplitPane(pane_id, Axis::Horizontal), cx);
                }),
            ),
            icon_button_with_hint(
                &palette,
                gpui::ElementId::NamedInteger(
                    SharedString::new_static("pane-split-down"),
                    pane_id.get(),
                ),
                IconName::SplitDown,
                dicas.dividir_abaixo.clone(),
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::SplitPane(pane_id, Axis::Vertical), cx);
                }),
            ),
        ];

        let border = if focused {
            rgb(palette.accent)
        } else {
            rgb(palette.border)
        };

        let mut quadro = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .border_1()
            .border_color(border);
        if !self.focus_mode {
            quadro = quadro.child(tab_strip(&palette, tabs, actions));
        }
        quadro.child(self.pane_content(pane, cx)).into_any_element()
    }
}
