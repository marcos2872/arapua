//! Desenho da janela: o quadro do `Root` (camadas, telas e o que cada painel mostra).

use super::*;

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inicio_render = std::time::Instant::now();
        self.measure_frame();
        // A célula é medida na fonte real: é ela que define colunas da PTY, desenho, mouse e
        // seleção. A métrica só muda com o tamanho da fonte — medir a cada quadro custava o
        // `resolve_font` (hash da família e dos fallbacks) e o `advance` sem necessidade.
        let familia = self.settings.terminal_font_family().to_owned();
        if self.cell_font_size != Some(self.font_size)
            || self.cell_font_family.as_deref() != Some(familia.as_str())
        {
            self.cell = cell_metrics(window, self.font_size, &familia);
            self.cell_font_size = Some(self.font_size);
            self.cell_font_family = Some(familia);
        }
        self.appearance = window.appearance();

        // Voltou o foco: os agentes podem ter morrido enquanto a janela estava atrás.
        let ativa = window.is_window_active();
        if ativa && !self.janela_ativa {
            self.ultima_varredura = None;
        }
        self.janela_ativa = ativa;
        self.ui_width = f32::from(window.bounds().size.width);
        self.atender_pedido_de_scripts();

        // Textura de aba fechada sai do atlas: sem isso o `drop_image` só aconteceria na
        // expulsão por orçamento, e a prévia do gerenciador ficaria na GPU para sempre. Só quando
        // uma aba fechou de fato (`forget_closed_terminals` avisa): montar o conjunto de abas a
        // cada quadro seria alocação a 60 fps.
        if self.atlas_sujo {
            self.atlas_sujo = false;
            let vivas: std::collections::HashSet<u64> = std::iter::once(&self.state.layout)
                .chain(self.state.layouts.values())
                .flat_map(core_state::Layout::tabs_ids)
                .map(core_state::TabId::get)
                .collect();
            self.images
                .borrow_mut()
                .podar(|aba| vivas.contains(&aba), window);
            self.desenhos.borrow_mut().podar(|aba| vivas.contains(&aba));
        }

        if self.pedido_abrir_repositorio {
            self.pedido_abrir_repositorio = false;
            self.pick_repository(window, cx);
        }

        // A UI inteira é dimensionada em `rem` (text_sm, text_xs…): uma linha muda a escala.
        window.set_rem_size(px(self.settings.app_font_size));
        let palette = *self.palette();

        // Sem projeto aberto a barra mostra só o nome do app; o contexto de worktree/branch
        // só entra quando existe um worktree ativo.
        let mut props = TitleBarProps::new("arapua");
        if let Some(context) = self.context.clone() {
            props = props.with_context(context);
        }
        props.github = self.conta_do_chip();

        // Botão de rodar comando: sem script, ele mesmo cria o primeiro.
        let primario = self.comando_do_botao();
        let rodando = self
            .state
            .scripts
            .iter()
            .any(|efetivo| self.aba_do_script(&efetivo.script.id).is_some());
        let run_state = match &primario {
            Some(efetivo) => RunButtonState::Rodar {
                rotulo: efetivo.script.nome.clone(),
                atalho: None,
                rodando,
            },
            None => RunButtonState::Criar,
        };
        // Sem projeto aberto não há escopo para rodar nada: o botão ficaria mentindo no empty
        // state, onde a ação única é adicionar repositório.
        if self.repo_selecionado().is_some() {
            props.actions = Some(
                run_button(
                    &palette,
                    run_state,
                    true,
                    {
                        let weak = cx.weak_entity();
                        move |_, _, cx| {
                            weak.update(cx, |root, cx| root.rodar_primario(cx)).ok();
                        }
                    },
                    {
                        let weak = cx.weak_entity();
                        move |_window, cx| {
                            weak.update(cx, |root, cx| root.abrir_menu_de_scripts(cx))
                                .ok();
                        }
                    },
                )
                .into_any_element(),
            );
        }

        let overlay_element = self.overlay_element(window, cx);

        let elemento = div()
            .flex()
            .flex_col()
            .relative()
            .size_full()
            .bg(rgb(palette.background))
            .text_color(rgb(palette.text))
            .track_focus(&self.focus)
            .key_context(crate::keymap::CONTEXT)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_action(cx.listener(Self::on_new_tab))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_split_right))
            .on_action(cx.listener(Self::on_split_down))
            .on_action(cx.listener(Self::on_next_tab))
            .on_action(cx.listener(Self::on_previous_tab))
            .on_action(cx.listener(Self::on_next_pane))
            .on_action(cx.listener(Self::on_previous_pane))
            .on_action(cx.listener(Self::on_next_worktree))
            .on_action(cx.listener(Self::on_previous_worktree))
            .on_action(cx.listener(Self::on_grow_width))
            .on_action(cx.listener(Self::on_shrink_width))
            .on_action(cx.listener(Self::on_grow_height))
            .on_action(cx.listener(Self::on_shrink_height))
            .on_action(cx.listener(Self::on_open_settings))
            .on_action(cx.listener(Self::on_zoom_in))
            .on_action(cx.listener(Self::on_zoom_out))
            .on_action(cx.listener(Self::on_copy_selection))
            .on_action(cx.listener(Self::on_paste_clipboard))
            .on_action(cx.listener(Self::on_jump_to_latest_unread))
            .on_action(cx.listener(Self::on_palette))
            .on_action(cx.listener(Self::on_palette_worktree))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_inspector_notifications))
            .on_action(cx.listener(Self::on_inspector_git))
            .on_action(cx.listener(Self::on_toggle_pane_zoom))
            .on_action(cx.listener(Self::on_toggle_focus_mode))
            .on_action(cx.listener(Self::on_attention))
            .on_action(cx.listener(Self::on_review))
            .on_action(cx.listener(Self::on_search))
            .on_action(cx.listener(Self::on_worktree_1))
            .on_action(cx.listener(Self::on_worktree_2))
            .on_action(cx.listener(Self::on_worktree_3))
            .on_action(cx.listener(Self::on_worktree_4))
            .on_action(cx.listener(Self::on_worktree_5))
            .on_action(cx.listener(Self::on_worktree_6))
            .on_action(cx.listener(Self::on_worktree_7))
            .on_action(cx.listener(Self::on_worktree_8))
            .on_action(cx.listener(Self::on_worktree_9))
            .child(title_bar(
                &palette,
                props,
                cx.listener(|this, _, _, cx| this.open_menu(cx)),
                cx.listener(|this, _, _, cx| this.abrir_menu_de_contas(cx)),
            ))
            .child(match &self.overlay {
                Some(Overlay::Settings { .. }) => self.settings_view(cx),
                Some(Overlay::Kit) => crate::ui::kit::gallery::gallery(&palette),
                _ => self.content(cx).into_any_element(),
            })
            .children(self.busca_bar_element(&palette, cx))
            .children(self.state.last_error.clone().map(|erro| {
                error_banner(
                    &palette,
                    erro,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.copiar_erro(cx)),
                    cx.listener(|this, _: &ClickEvent, _, cx| this.dispensar_erro(cx)),
                )
            }))
            .children((!self.focus_mode).then(|| {
                status_bar(
                    &palette,
                    self.status_line(),
                    self.usage_line(),
                    self.fps_line(),
                )
            }))
            // `deferred` garante que a camada modal pinte por cima da sidebar e do painel.
            .children(overlay_element.map(gpui::deferred));

        self.t_render = inicio_render.elapsed().as_secs_f32() * 1000.0;
        elemento
    }
}
