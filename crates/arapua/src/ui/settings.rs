//! Tela de Configurações: navegação das seções à direita e os controles à esquerda.
//!
//! Só desenha: o estado mora no `Settings` do `Root` e cada interação volta como [`SettingsAction`].

use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::{
    keymap::{self, Shortcut, Shortcuts},
    log::{Entry, Filter, Level},
    settings::RETENCAO_OPCOES,
    settings::{
        AGENDA_ATRASOS, APP_FONT_SIZE_MAX, APP_FONT_SIZE_MIN, FONT_SIZE_MAX, FONT_SIZE_MIN,
        TerminalTheme, ThemePref, rotulo_atraso,
    },
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        kit::{
            button::{Button as KitButton, Tamanho as TamanhoBotao, Variante as VarianteBotao},
            field::{Campo as CampoDoKit, field as kit_field},
            icon_button::icon_button_with_hint,
            segmented as kit_segmented, stepper as kit_stepper,
        },
    },
};

/// Callback único da tela: cada controle devolve a ação que quer disparar.
type Action = Rc<dyn Fn(SettingsAction, &mut Window, &mut App)>;

/// Seção mostrada na coluna da esquerda.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    /// Idioma e tema.
    #[default]
    Geral,
    /// Atalhos de teclado.
    Atalhos,
    /// Paleta, fonte e caminho do terminal.
    Terminal,
    /// Notificações e agentes: as chaves de `03` §5.3/§6.2.
    Notificacoes,
    /// Agentes de código: instalar/remover a integração de cada um.
    Agentes,
    /// Scripts do repositório e globais.
    Scripts,
    /// Agendamentos simples (horário ou após falha de script).
    Agenda,
    /// Ferramentas de desenvolvimento: medição de quadro e registro de eventos.
    Dev,
}

impl Section {
    /// Todas as seções, na ordem da navegação.
    pub const ALL: [Self; 8] = [
        Self::Geral,
        Self::Atalhos,
        Self::Terminal,
        Self::Notificacoes,
        Self::Agentes,
        Self::Scripts,
        Self::Agenda,
        Self::Dev,
    ];

    /// Rótulo na navegação.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Geral => "geral",
            Self::Atalhos => "atalhos",
            Self::Terminal => "terminal",
            Self::Notificacoes => "notificações",
            Self::Agentes => "agentes",
            Self::Scripts => "scripts",
            Self::Agenda => "agenda",
            Self::Dev => "dev",
        }
    }

    /// Seção pelo nome do CLI/deeplink (rótulo ou alias histórico).
    #[must_use]
    pub fn do_nome(nome: &str) -> Option<Self> {
        match nome.trim() {
            "shortcuts" => Some(Self::Atalhos),
            "developer" | "codingAgents" => Some(Self::Dev),
            "notificacoes" => Some(Self::Notificacoes),
            outro => Self::ALL
                .into_iter()
                .find(|section| section.label() == outro),
        }
    }
}

/// O que a tela pede ao app.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsAction {
    /// Volta para o workspace.
    Back,
    /// Troca a seção aberta.
    Section(Section),
    /// Escolhe o tema da interface.
    Theme(ThemePref),
    /// Escolhe a paleta do terminal.
    TerminalTheme(TerminalTheme),
    /// Soma `delta` ao tamanho da fonte do terminal.
    FontDelta(f32),
    /// Soma `delta` ao tamanho da fonte da interface.
    AppFontDelta(f32),
    /// Começa a editar o caminho padrão.
    FocusPath,
    /// Começa a editar o comando do gerenciador de arquivos.
    FocusManager,
    /// Começa a editar a família de fonte do terminal.
    FocusFont,
    /// Volta a fonte do terminal ao padrão do tema.
    FontPadrao,
    /// Volta o gerenciador ao padrão do sistema (`xdg-open`).
    ManagerPadrao,
    /// Liga/desliga o fps na barra de status.
    ShowFps(bool),
    /// Troca o filtro do registro.
    LogFilter(Filter),
    /// Apaga o registro.
    ClearLog,
    /// Espera a combinação de teclas do atalho.
    CaptureShortcut(Shortcut),
    /// Volta o atalho ao padrão.
    ResetShortcut(Shortcut),
    /// Volta todos os atalhos ao padrão.
    ResetShortcuts,
    /// Instala a integração do agente.
    InstalarAgente(&'static str),
    /// Remove a integração do agente.
    RemoverAgente(&'static str),
    /// Relê o `PATH` e as pastas de config (identificação dos agentes).
    RecarregarAgentes,
    /// Liga/desliga uma chave de notificação/agente (`ChaveDeAgente`).
    AlternarChave(ChaveDeAgente),
    /// Troca o teto de retenção de notificações por worktree.
    Retencao(usize),
    /// Liga/desliga a cópia de arquivos locais ignorados na worktree nova.
    CopiarArquivosLocais(bool),
    /// Agente padrão para abrir (`""` = automático).
    AgentePadrao(String),
    /// Arquiva worktrees sem atividade há N dias (`0` = desligado).
    AutoArquivoDias(u32),
    /// Arquiva worktree cuja branch já foi integrada.
    AutoArquivoIntegrada(bool),
    /// Pede confirmação para apagar arquivadas sem atividade há N dias.
    AutoPruneDias(u32),
    /// Liga/desliga o tray StatusNotifierItem.
    Tray(bool),
    /// Cria o `scripts.json` de exemplo.
    CriarScriptsExemplo,
    /// Abre o gerenciador dos scripts globais.
    GerenciarScriptsGlobais,
    /// Edita um script global no gerenciador.
    EditarScriptGlobal(String),
    /// Remove um script global.
    RemoverScriptGlobal(String),
    /// Liga/desliga o chip de uso de tokens na barra de status.
    MostrarUsoTokens(bool),
    /// Instala a skill conhecida no agente.
    InstalarSkill(&'static str),
    /// Remove a skill conhecida do agente.
    RemoverSkill(&'static str),
    /// Instala o servidor MCP local no agente.
    InstalarMcp(&'static str),
    /// Remove o servidor MCP local do agente.
    RemoverMcp(&'static str),
    /// Escolhe se o agendamento roda script ou envia prompt.
    AgendaTipoPrompt(bool),
    /// Escolhe se o agendamento é por horário ou após falha de script.
    AgendaGatilhoFalha(bool),
    /// Atraso inicial do agendamento por horário, em segundos.
    AgendaAtraso(u64),
    /// Entra no campo do alvo/prompt do agendamento.
    FocusAgenda,
    /// Enfileira o agendamento descrito no formulário.
    Agendar,
    /// Cancela um agendamento da fila.
    CancelarAgendamento(String),
    /// Executa um agendamento da fila agora.
    ExecutarAgendamento(String),
    /// Abre/fecha o select de projeto da agenda.
    AgendaAbrirSeletorProjeto,
    /// Abre/fecha o select de worktree da agenda.
    AgendaAbrirSeletorWorktree,
    /// Escolhe um projeto no primeiro select da agenda.
    AgendaSelecionarProjeto(PathBuf),
    /// Escolhe a worktree/branch no segundo select da agenda.
    AgendaAlvo(PathBuf),
}

/// Chaves booleanas de notificação/agente editáveis na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChaveDeAgente {
    /// Marca e ponto de agente.
    Presenca,
    /// Coleta de notificação in-app.
    Notificacoes,
    /// Silencia a superfície focada.
    SilenciarFocada,
    /// Aceita o notify rico.
    Rico,
    /// Reabre o agente da aba com o comando que ele reportou.
    Retomada,
    /// Notificação de desktop (freedesktop).
    Sistema,
    /// Som junto da notificação.
    Som,
    /// Silencia notificações e som.
    NaoPerturbe,
}

/// Uma linha da seção `scripts`, com o texto já resolvido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptRow {
    /// Id (o que vai em `ARAPUA_SCRIPT_ID`).
    pub id: String,
    /// Nome exibido.
    pub nome: String,
    /// `run`, `test`, `setup`…
    pub tipo: &'static str,
    /// `repo` ou `global`.
    pub escopo: &'static str,
    /// Cor do tipo.
    pub cor: u32,
}

/// Uma linha da seção `agentes`, com o texto já resolvido pelo app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    /// Id do agente (`claude`, `codex`, …).
    pub nome: &'static str,
    /// `hooks` ou `plugin`.
    pub mecanismo: &'static str,
    /// Onde a integração mora (ou vazio quando não há `HOME`).
    pub arquivo: String,
    /// `instalado`, `desatualizado` ou `ausente`.
    pub estado: &'static str,
    /// Já tem a nossa integração (o botão vira "desinstalar"; desatualizado ganha "atualizar").
    pub instalado: bool,
    /// O agente existe nesta máquina (`PATH` ou pasta de config).
    pub presente: bool,
    /// A skill `arapua` está instalada.
    pub skill_instalada: bool,
    /// O servidor MCP `arapua` está instalado.
    pub mcp_instalado: bool,
}

/// Projeto na primeira etapa do seletor da agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaProjetoRow {
    /// Raiz do repositório/projeto.
    pub caminho: PathBuf,
    /// Nome exibido.
    pub nome: String,
    /// Quantidade de worktrees (inclui a principal).
    pub worktrees: usize,
    /// É o projeto da worktree escolhida atualmente.
    pub selecionado: bool,
}

/// Opção do seletor de projeto/worktree da agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaAlvoRow {
    /// Caminho da worktree (alvo da ação).
    pub caminho: PathBuf,
    /// Nome do projeto/repositório.
    pub projeto: String,
    /// Nome da worktree.
    pub worktree: String,
    /// Branch em checkout, quando existe.
    pub branch: Option<String>,
    /// É a worktree principal (branch padrão).
    pub principal: bool,
    /// Worktree arquivada.
    pub arquivada: bool,
    /// É a escolhida no formulário.
    pub selecionado: bool,
}

/// Linha da fila de agendamentos, já formatada pelo app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendamentoRow {
    /// Id do agendamento.
    pub id: String,
    /// Título curto.
    pub titulo: String,
    /// Ação e worktree.
    pub detalhe: String,
    /// Quando dispara.
    pub quando: String,
}

/// Estado da tela, pronto para desenhar.
#[derive(Debug, Clone)]
pub struct SettingsProps<'a> {
    /// Seção aberta.
    pub section: Section,
    /// Tema escolhido.
    pub theme: ThemePref,
    /// Paleta do terminal escolhida.
    pub terminal_theme: TerminalTheme,
    /// Tamanho da fonte do terminal.
    pub font_size: f32,
    /// Tamanho da fonte da interface.
    pub app_font_size: f32,
    /// Caminho padrão já em texto (vazio = home).
    pub default_path: &'a str,
    /// Se o campo do caminho está em edição.
    pub editing_path: bool,
    /// Comando do gerenciador de arquivos (vazio = padrão do sistema).
    pub file_manager: &'a str,
    /// O campo do gerenciador está em edição.
    pub editing_manager: bool,
    /// Família de fonte do terminal digitada.
    pub font_family: &'a str,
    /// O campo da fonte está em edição.
    pub editing_font: bool,
    /// Fase da pisca do cursor (o do terminal).
    pub cursor: bool,
    /// Posição do cursor no campo em edição (byte).
    pub caret: usize,
    /// Fps mostrado na barra de status.
    pub show_fps: bool,
    /// Filtro do registro aberto na aba `dev`.
    pub log_filter: Filter,
    /// Linhas do registro já filtradas.
    pub logs: &'a [Entry],
    /// Handle de rolagem do registro.
    pub log_scroll: &'a gpui::UniformListScrollHandle,
    /// Chord de cada atalho.
    pub shortcuts: &'a Shortcuts,
    /// Atalho esperando a combinação.
    pub capturing: Option<Shortcut>,
    /// Agentes e o estado de cada integração.
    pub agentes: &'a [AgentRow],
    /// Presets de agente detectados no PATH/home.
    pub presets_agente: &'a [&'static str],
    /// Agente padrão configurado (`None` = automático).
    pub default_agent: Option<&'a str>,
    /// Dias para auto-arquivar (`0` = desligado).
    pub auto_archive_days: u32,
    /// Auto-arquivar branch integrada.
    pub auto_archive_merged: bool,
    /// Dias para pedir confirmação de apagar arquivadas (`0` = desligado).
    pub auto_prune_days: u32,
    /// Tray ligado.
    pub tray_enabled: bool,
    /// Chip de uso de tokens/contexto na barra de status.
    pub show_token_usage: bool,
    /// Projetos disponíveis na primeira etapa do seletor da agenda.
    pub agenda_projetos: &'a [AgendaProjetoRow],
    /// Worktrees do projeto aberto na segunda etapa do seletor.
    pub agenda_alvos: &'a [AgendaAlvoRow],
    /// Rótulo do primeiro select (projeto).
    pub agenda_projeto_rotulo: String,
    /// Rótulo do segundo select (worktree/branch).
    pub agenda_worktree_rotulo: String,
    /// O segundo select aceita escolha (projeto tem mais de uma worktree).
    pub agenda_worktree_habilitado: bool,
    /// Lista de projetos aberta no primeiro select.
    pub agenda_projeto_aberto: bool,
    /// Lista de worktrees aberta no segundo select.
    pub agenda_worktree_aberto: bool,
    /// Fila de agendamentos pendente.
    pub agendamentos: &'a [AgendamentoRow],
    /// O agendamento escolhido é prompt (senão script).
    pub agenda_tipo_prompt: bool,
    /// O agendamento dispara após falha de script (senão por horário).
    pub agenda_gatilho_falha: bool,
    /// Atraso escolhido para o agendamento por horário.
    pub agenda_atraso: u64,
    /// Campo do alvo/prompt do agendamento.
    pub agenda_draft: &'a str,
    /// Campo do agendamento em edição.
    pub agenda_editando: bool,
    /// Marca/ponto de agente (`03` §5.3).
    pub agent_presence_badges: bool,
    /// Coleta notificação in-app (`03` §6.2).
    pub in_app_notifications: bool,
    /// Silencia a superfície focada (`03` §6.2).
    pub mute_notifications_for_active_surface: bool,
    /// Aceita o notify rico do `OSC 3008`.
    pub rich_agent_notifications: bool,
    /// Reabre o agente da aba com o comando que ele reportou (`03` §5.2).
    pub resume_sessions: bool,
    /// Teto de notificações por worktree (`0` = ilimitado).
    pub notification_retention: usize,
    /// Notificação de desktop ligada.
    pub system_notifications: bool,
    /// Som junto da notificação.
    pub notification_sound: bool,
    /// Não perturbe.
    pub do_not_disturb: bool,
    /// Copia arquivos locais ignorados para worktree nova.
    pub copy_local_files: bool,
    /// Scripts efetivos da worktree ativa.
    pub scripts: &'a [ScriptRow],
    /// Caminho do `scripts.json` global.
    pub scripts_globais_path: String,
}

/// Desenha a tela inteira (sem barra de título nem de status: quem monta é o `Root`).
pub fn settings_screen(
    palette: &Palette,
    props: SettingsProps<'_>,
    on_action: impl Fn(SettingsAction, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = *palette;
    let on_action: Action = Rc::new(on_action);

    let back = {
        let on_action = on_action.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            on_action(SettingsAction::Back, window, cx)
        }
    };

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .h(px(theme::TITLE_BAR_HEIGHT))
        .px_3()
        .flex_none()
        .border_b_1()
        .border_color(rgb(palette.divider))
        .child(
            icon_button_with_hint(
                &palette,
                "settings-back",
                IconName::ChevronLeft,
                "voltar",
                back,
            )
            .tab_index(0)
            .border_1()
            .border_color(rgb(palette.background))
            .focus(move |style| style.border_color(rgb(palette.accent))),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .child("configurações"),
        )
        .child(div().flex_1())
        .child(
            div()
                .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child("Tab navega · Enter ativa · Esc volta"),
        );

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .bg(rgb(palette.background))
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h(px(0.0))
                .child(nav(&palette, props.section, &on_action))
                .child(content(&palette, &props, &on_action)),
        )
}

/// Coluna da direita: a seção aberta, com largura de leitura controlada.
fn content(palette: &Palette, props: &SettingsProps<'_>, on_action: &Action) -> AnyElement {
    let mut column = div().flex().flex_col().w_full().gap(px(theme::SPACE_L));

    match props.section {
        Section::Geral => {
            column = column
                .child(section_title(palette, Section::Geral))
                .child(row(
                    palette,
                    "idioma",
                    "idioma",
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("em breve")
                        .into_any_element(),
                    None,
                ));

            let mut segment = segmented("tema");
            for pref in ThemePref::ALL {
                let selected = props.theme == pref;
                let on_action = on_action.clone();
                segment = segment.child(choice(
                    palette,
                    format!("tema-{}", pref.name()),
                    pref.label(),
                    selected,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::Theme(pref), window, cx)
                    },
                ));
            }

            column = column.child(row(
                palette,
                "tema",
                "tema",
                segment.into_any_element(),
                Some("escuro, claro ou seguindo o sistema".into()),
            ));

            let mut locais = segmented("copiar-locais");
            for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                let on_action = on_action.clone();
                locais = locais.child(choice(
                    palette,
                    format!("copiar-locais-{texto}"),
                    texto,
                    props.copy_local_files == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::CopiarArquivosLocais(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "copiar-locais",
                "copiar arquivos locais",
                locais.into_any_element(),
                Some("leva .env, .envrc e configs ignoradas para a worktree nova".into()),
            ));

            let mut auto_arquivo = segmented("auto-arquivo-dias");
            for dias in crate::settings::AUTO_ARQUIVO_OPCOES {
                let on_action = on_action.clone();
                auto_arquivo = auto_arquivo.child(choice(
                    palette,
                    format!("auto-arquivo-{dias}"),
                    if dias == 0 {
                        "desligado".to_owned()
                    } else {
                        format!("{dias} dias")
                    },
                    props.auto_archive_days == dias,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AutoArquivoDias(dias), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "auto-arquivo-dias",
                "arquivar worktrees inativas",
                auto_arquivo.into_any_element(),
                Some("arquiva após N dias sem commit; o layout e as abas são preservados".into()),
            ));

            let mut auto_integrada = segmented("auto-arquivo-integrada");
            for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                let on_action = on_action.clone();
                auto_integrada = auto_integrada.child(choice(
                    palette,
                    format!("auto-integrada-{texto}"),
                    texto,
                    props.auto_archive_merged == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AutoArquivoIntegrada(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "auto-arquivo-integrada",
                "arquivar branch integrada",
                auto_integrada.into_any_element(),
                Some("arquiva quando a branch já é ancestral da branch padrão".into()),
            ));

            let mut auto_prune = segmented("auto-prune-dias");
            for dias in crate::settings::AUTO_PRUNE_OPCOES {
                let on_action = on_action.clone();
                auto_prune = auto_prune.child(choice(
                    palette,
                    format!("auto-prune-{dias}"),
                    if dias == 0 {
                        "desligado".to_owned()
                    } else {
                        format!("{dias} dias")
                    },
                    props.auto_prune_days == dias,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AutoPruneDias(dias), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "auto-prune-dias",
                "sugerir apagar arquivadas",
                auto_prune.into_any_element(),
                Some("pede confirmação para apagar worktrees arquivadas sem atividade; nunca apaga sozinho".into()),
            ));

            let mut tray = segmented("tray");
            for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                let on_action = on_action.clone();
                tray = tray.child(choice(
                    palette,
                    format!("tray-{texto}"),
                    texto,
                    props.tray_enabled == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::Tray(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "tray",
                "ícone na bandeja",
                tray.into_any_element(),
                Some("StatusNotifierItem opcional; some sem erro quando não há bandeja".into()),
            ));

            let minus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AppFontDelta(-1.0), window, cx)
                }
            };
            let plus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AppFontDelta(1.0), window, cx)
                }
            };

            column = column.child(row(
                palette,
                "fonte-app",
                "fonte da interface",
                stepper(
                    palette,
                    "fonte-app",
                    &format!("{:.0} px", props.app_font_size),
                    props.app_font_size <= APP_FONT_SIZE_MIN,
                    props.app_font_size >= APP_FONT_SIZE_MAX,
                    minus,
                    plus,
                )
                .into_any_element(),
                Some("barra, sidebar e esta tela (o terminal tem a fonte dele)".into()),
            ));
        }
        Section::Atalhos => {
            column = column
                .child(section_title(palette, Section::Atalhos))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("clique ou Enter troca; Backspace volta ao padrão"),
                );

            for shortcut in Shortcut::ALL {
                let capturing = props.capturing == Some(shortcut);
                let chord = if capturing {
                    "gravando…".to_owned()
                } else {
                    keymap::label(props.shortcuts, shortcut)
                };

                let edit = {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::CaptureShortcut(shortcut), window, cx)
                    }
                };
                let reset = {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::ResetShortcut(shortcut), window, cx)
                    }
                };

                let mut control = div().flex().flex_row().items_center().gap_1().child(choice(
                    palette,
                    format!("atalho-{}", shortcut.name()),
                    chord,
                    capturing,
                    edit,
                ));

                // Só oferece reset quando há algo para desfazer: 23 chips "padrão" na tela
                // competiam com os próprios atalhos.
                if props.shortcuts.chord(shortcut) != shortcut.default_chord() {
                    control = control.child(choice(
                        palette,
                        format!("atalho-padrao-{}", shortcut.name()),
                        "padrão",
                        false,
                        reset,
                    ));
                }

                column = column.child(row(
                    palette,
                    shortcut.name(),
                    shortcut.label(),
                    control.into_any_element(),
                    capturing.then_some("aperte a combinação (Ctrl+Alt): Esc cancela".into()),
                ));
            }

            let restore = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::ResetShortcuts, window, cx)
                }
            };
            column = column.child(choice(
                palette,
                "atalho-restaurar-todos",
                "restaurar todos",
                false,
                restore,
            ));
        }
        Section::Terminal => {
            column = column
                .child(section_title(palette, Section::Terminal))
                .child(row(
                    palette,
                    "tema-terminal",
                    "tema do terminal",
                    {
                        let mut grade = div()
                            .id(ElementId::Name("settings-temas-grade".into()))
                            .flex_none()
                            .grid()
                            .grid_cols(2)
                            .gap_2()
                            .w_full();
                        for tema in TerminalTheme::ALL {
                            let selected = props.terminal_theme == tema;
                            let on_action = on_action.clone();
                            grade = grade.child(palette_preview(
                                palette,
                                tema,
                                selected,
                                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                    on_action(SettingsAction::TerminalTheme(tema), window, cx)
                                },
                            ));
                        }
                        div()
                            .id(ElementId::Name("settings-temas-lista".into()))
                            .flex()
                            .flex_col()
                            .h(px(theme::SETTINGS_THEME_GRID_HEIGHT))
                            .w_full()
                            .overflow_y_scroll()
                            .child(grade)
                            .into_any_element()
                    },
                    Some(
                        "vale para o que já está na tela e para o que for desenhado depois".into(),
                    ),
                ));

            let minus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FontDelta(-1.0), window, cx)
                }
            };
            let plus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FontDelta(1.0), window, cx)
                }
            };

            column = column.child(row(
                palette,
                "fonte",
                "fonte do terminal",
                stepper(
                    palette,
                    "fonte-terminal",
                    &format!("{:.0} px", props.font_size),
                    props.font_size <= FONT_SIZE_MIN,
                    props.font_size >= FONT_SIZE_MAX,
                    minus,
                    plus,
                )
                .into_any_element(),
                Some("vale para o terminal e para o Ctrl+= / Ctrl+-".into()),
            ));

            let font_focus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FocusFont, window, cx)
                }
            };
            let font_padrao = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FontPadrao, window, cx)
                }
            };
            column = column.child(row(
                palette,
                "fonte-familia",
                "família da fonte",
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(field(
                        palette,
                        "settings-font-family",
                        campo_de_texto(
                            props.font_family,
                            "padrão (JetBrainsMono Nerd Font)",
                            palette,
                            props.editing_font,
                            props.cursor,
                            props.caret,
                        ),
                        font_focus,
                    ))
                    .child(choice(
                        palette,
                        "fonte-familia-padrao",
                        "padrão",
                        props.font_family.is_empty(),
                        font_padrao,
                    ))
                    .into_any_element(),
                Some("família instalada no sistema; Enter confirma, Esc sai".into()),
            ));

            let focus = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FocusPath, window, cx)
                }
            };

            column = column.child(row(
                palette,
                "caminho",
                "caminho padrão",
                field(
                    palette,
                    "settings-path",
                    campo_de_texto(
                        props.default_path,
                        "vazio = home",
                        palette,
                        props.editing_path,
                        props.cursor,
                        props.caret,
                    ),
                    focus,
                )
                .into_any_element(),
                Some("onde o shell abre quando não há worktree; Enter confirma, Esc sai".into()),
            ));

            // Onde o "abrir pasta no gerenciador" da paleta abre: padrão do sistema ou comando.
            let padrao = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::ManagerPadrao, window, cx)
                }
            };
            let comando = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FocusManager, window, cx)
                }
            };

            let mut escolha = segmented("gerenciador");
            escolha = escolha
                .child(choice(
                    palette,
                    "gerenciador-padrao",
                    "padrão do sistema",
                    props.file_manager.is_empty(),
                    padrao,
                ))
                .child(choice(
                    palette,
                    "gerenciador-comando",
                    "comando",
                    !props.file_manager.is_empty() || props.editing_manager,
                    comando,
                ));

            column = column.child(row(
                palette,
                "gerenciador",
                "abrir pasta com",
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(escolha)
                    .child(field(
                        palette,
                        "settings-manager",
                        campo_de_texto(
                            props.file_manager,
                            "ex.: superfile, yazi",
                            palette,
                            props.editing_manager,
                            props.cursor,
                            props.caret,
                        ),
                        {
                            let on_action = on_action.clone();
                            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                on_action(SettingsAction::FocusManager, window, cx)
                            }
                        },
                    ))
                    .into_any_element(),
                Some(
                    "usado pelo item \"abrir pasta no gerenciador\" da paleta; ex.: superfile, yazi"
                        .into(),
                ),
            ));
        }
        Section::Notificacoes => {
            column = column.child(section_title(palette, Section::Notificacoes));

            for (chave, rotulo, ligado, dica) in [
                (
                    ChaveDeAgente::Presenca,
                    "marca de agente",
                    props.agent_presence_badges,
                    "marca e estado na sidebar e na aba",
                ),
                (
                    ChaveDeAgente::Notificacoes,
                    "notificações no app",
                    props.in_app_notifications,
                    "desligado, nenhuma notificação é registrada",
                ),
                (
                    ChaveDeAgente::SilenciarFocada,
                    "silenciar a aba focada",
                    props.mute_notifications_for_active_surface,
                    "a superfície na tela não notifica",
                ),
                (
                    ChaveDeAgente::Rico,
                    "notificação rica do agente",
                    props.rich_agent_notifications,
                    "título e corpo vindos do hook, não do OSC 9",
                ),
                (
                    ChaveDeAgente::Sistema,
                    "notificação do sistema",
                    props.system_notifications,
                    "envia para a central de notificações do desktop",
                ),
                (
                    ChaveDeAgente::Som,
                    "som da notificação",
                    props.notification_sound,
                    "toca o som do sistema quando um agente avisa",
                ),
                (
                    ChaveDeAgente::NaoPerturbe,
                    "não perturbe",
                    props.do_not_disturb,
                    "silencia notificação do sistema e som",
                ),
            ] {
                let mut segment = segmented(format!("chave-{}", rotulo));
                for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                    let on_action = on_action.clone();
                    segment = segment.child(choice(
                        palette,
                        format!("chave-{}-{texto}", rotulo.replace(' ', "-")),
                        texto,
                        ligado == valor,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            if ligado != valor {
                                on_action(SettingsAction::AlternarChave(chave), window, cx);
                            }
                        },
                    ));
                }

                column = column.child(row(
                    palette,
                    format!("chave-{}", rotulo.replace(' ', "-")),
                    rotulo,
                    segment.into_any_element(),
                    Some(dica.into()),
                ));
            }

            let mut retencao = segmented("retencao");
            for opcao in RETENCAO_OPCOES {
                let on_action = on_action.clone();
                retencao = retencao.child(choice(
                    palette,
                    format!("retencao-{opcao}"),
                    if opcao == 0 {
                        "ilimitado".to_owned()
                    } else {
                        opcao.to_string()
                    },
                    props.notification_retention == opcao,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::Retencao(opcao), window, cx)
                    },
                ));
            }

            column = column.child(row(
                palette,
                "retencao",
                "retenção por worktree",
                retencao.into_any_element(),
                Some("ao estourar, caem as mais antigas daquela worktree".into()),
            ));
        }
        Section::Scripts => {
            column = column.child(section_title(palette, Section::Scripts));

            column = column.child(row(
                palette,
                "scripts-globais",
                "arquivo global",
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .text_xs()
                    .truncate()
                    .whitespace_nowrap()
                    .text_color(rgb(palette.text))
                    .child(props.scripts_globais_path.clone())
                    .into_any_element(),
                Some("valem em qualquer projeto; o repositório sobrepõe em colisão de id".into()),
            ));

            if props.scripts.is_empty() {
                column = column.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(choice(
                            palette,
                            "scripts-exemplo",
                            "criar exemplo",
                            false,
                            {
                                let on_action = on_action.clone();
                                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                    on_action(SettingsAction::CriarScriptsExemplo, window, cx)
                                }
                            },
                        ))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child("escreve o scripts.json global com setup, run e test"),
                        ),
                );
            }

            // Lista editável: editar abre o formulário no gerenciador, remover tira do arquivo.
            for script in props.scripts {
                let editar = {
                    let on_action = on_action.clone();
                    let id = script.id.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::EditarScriptGlobal(id.clone()), window, cx)
                    }
                };
                let remover = {
                    let on_action = on_action.clone();
                    let id = script.id.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::RemoverScriptGlobal(id.clone()), window, cx)
                    }
                };

                column = column.child(
                    div()
                        .id(ElementId::Name(format!("script-{}", script.id).into()))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .py_2()
                        .border_b_1()
                        .border_color(rgb(palette.divider))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .flex_1()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .truncate()
                                        .whitespace_nowrap()
                                        .text_color(rgb(script.cor))
                                        .child(script.nome.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .truncate()
                                        .whitespace_nowrap()
                                        .text_color(rgb(palette.text_muted))
                                        .child(format!("{} · {}", script.tipo, script.id)),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(choice(
                                    palette,
                                    format!("script-editar-{}", script.id),
                                    "editar",
                                    false,
                                    editar,
                                ))
                                .child(choice(
                                    palette,
                                    format!("script-remover-{}", script.id),
                                    "remover",
                                    false,
                                    remover,
                                )),
                        ),
                );
            }

            column = column.child(choice(
                palette,
                "script-adicionar",
                "+ adicionar comando",
                false,
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::GerenciarScriptsGlobais, window, cx)
                    }
                },
            ));
        }
        Section::Agentes => {
            column = column.child(section_title(palette, Section::Agentes));

            let recarregar = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::RecarregarAgentes, window, cx)
                }
            };

            let mut padrao = segmented("agente-padrao");
            padrao = padrao.child(choice(
                palette,
                "agente-padrao-automatico",
                "automático",
                props.default_agent.is_none(),
                {
                    let on_action = on_action.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AgentePadrao(String::new()), window, cx)
                    }
                },
            ));
            for agente in props.presets_agente {
                let on_action = on_action.clone();
                let nome = (*agente).to_owned();
                padrao = padrao.child(choice(
                    palette,
                    format!("agente-padrao-{agente}"),
                    *agente,
                    props.default_agent == Some(*agente),
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AgentePadrao(nome.clone()), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "agente-padrao",
                "agente padrão",
                padrao.into_any_element(),
                Some("usado ao abrir agente com prompt e como primeiro item da paleta".into()),
            ));

            // Ciclo de vida do agente, não notificação: a retomada reabre a conversa depois de
            // reiniciar a máquina (`03` §5.2).
            let retomada = {
                let ligado = props.resume_sessions;
                let mut segment = segmented("chave-retomar");
                for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                    let on_action = on_action.clone();
                    segment = segment.child(choice(
                        palette,
                        format!("chave-retomar-{texto}"),
                        texto,
                        ligado == valor,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            if ligado != valor {
                                on_action(
                                    SettingsAction::AlternarChave(ChaveDeAgente::Retomada),
                                    window,
                                    cx,
                                );
                            }
                        },
                    ));
                }
                segment.into_any_element()
            };
            column = column.child(row(
                palette,
                "chave-retomar",
                "retomar agente ao abrir",
                retomada,
                Some(
                    "reabre o agente da aba no comando que ele reportou, depois de reiniciar"
                        .into(),
                ),
            ));

            let mut uso = segmented("mostrar-uso-tokens");
            for (valor, texto) in [(true, "ligado"), (false, "desligado")] {
                let on_action = on_action.clone();
                uso = uso.child(choice(
                    palette,
                    format!("uso-tokens-{texto}"),
                    texto,
                    props.show_token_usage == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::MostrarUsoTokens(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "mostrar-uso-tokens",
                "uso de tokens na barra",
                uso.into_any_element(),
                Some(
                    "lê só os arquivos locais do agente (Pi, Claude, Codex, OpenCode); desligado por padrão"
                        .into(),
                ),
            ));

            column = column.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(choice(
                        palette,
                        "agentes-recarregar",
                        "recarregar identificação",
                        false,
                        recarregar,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .child("relê o PATH e as pastas de configuração dos agentes"),
                    ),
            );

            for agente in props.agentes {
                // Na máquina: onde o agente mora, ou o aviso de que ele não está aqui.
                let local = match (agente.presente, agente.instalado) {
                    (true, _) => format!("{} · {}", agente.mecanismo, agente.arquivo),
                    // Integração nossa num agente que sumiu do sistema: dá para desinstalar.
                    (false, true) => format!(
                        "{} · agente não encontrado na máquina · {}",
                        agente.mecanismo, agente.arquivo
                    ),
                    (false, false) => format!(
                        "{} · não encontrado nesta máquina (instale o agente para integrar)",
                        agente.mecanismo
                    ),
                };

                let cor = match agente.estado {
                    "instalado" => palette.success,
                    "desatualizado" => palette.warning,
                    _ => palette.text_muted,
                };

                let botao = if agente.instalado {
                    let mut grupo = div().flex().flex_row().items_center().gap_1();

                    // `desatualizado` tem conserto: reinstalar escreve o comando novo (é o update
                    // da tela — o hook antigo continua mandando `idle` em vez de `done`).
                    if agente.estado == "desatualizado" {
                        let nome = agente.nome;
                        let acao = {
                            let on_action = on_action.clone();
                            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                on_action(SettingsAction::InstalarAgente(nome), window, cx)
                            }
                        };
                        grupo = grupo.child(choice(
                            palette,
                            format!("agente-atualizar-{}", agente.nome),
                            "atualizar",
                            true,
                            acao,
                        ));
                    }

                    let nome = agente.nome;
                    let acao = {
                        let on_action = on_action.clone();
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::RemoverAgente(nome), window, cx)
                        }
                    };
                    grupo
                        .child(choice(
                            palette,
                            format!("agente-desinstalar-{}", agente.nome),
                            "desinstalar",
                            false,
                            acao,
                        ))
                        .into_any_element()
                } else if agente.presente {
                    let nome = agente.nome;
                    let acao = {
                        let on_action = on_action.clone();
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::InstalarAgente(nome), window, cx)
                        }
                    };
                    choice(
                        palette,
                        format!("agente-instalar-{}", agente.nome),
                        "instalar",
                        true,
                        acao,
                    )
                    .into_any_element()
                } else {
                    // Sem o agente na máquina não há o que integrar: o botão fica desabilitado.
                    choice_disabled(
                        palette,
                        format!("agente-instalar-{}", agente.nome),
                        "instalar",
                    )
                    .into_any_element()
                };

                let estado = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_none()
                            .w(px(88.0))
                            .text_xs()
                            .text_color(rgb(cor))
                            .child(agente.estado),
                    )
                    .child(botao);

                column = column.child(agent_row(
                    palette,
                    agente.nome,
                    agente.estado,
                    agente.presente,
                    estado.into_any_element(),
                    local.clone(),
                ));

                // Skill e MCP conhecidos (`arapua`), idempotentes e por agente.
                let skill = if agente.skill_instalada {
                    let acao = {
                        let on_action = on_action.clone();
                        let nome = agente.nome;
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::RemoverSkill(nome), window, cx)
                        }
                    };
                    choice(
                        palette,
                        format!("agente-skill-{}", agente.nome),
                        "remover skill",
                        false,
                        acao,
                    )
                } else if agente.presente {
                    let acao = {
                        let on_action = on_action.clone();
                        let nome = agente.nome;
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::InstalarSkill(nome), window, cx)
                        }
                    };
                    choice(
                        palette,
                        format!("agente-skill-{}", agente.nome),
                        "instalar skill",
                        false,
                        acao,
                    )
                } else {
                    choice_disabled(
                        palette,
                        format!("agente-skill-{}", agente.nome),
                        "instalar skill",
                    )
                };
                let mcp = if agente.mcp_instalado {
                    let acao = {
                        let on_action = on_action.clone();
                        let nome = agente.nome;
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::RemoverMcp(nome), window, cx)
                        }
                    };
                    choice(
                        palette,
                        format!("agente-mcp-{}", agente.nome),
                        "remover MCP",
                        false,
                        acao,
                    )
                } else if agente.presente {
                    let acao = {
                        let on_action = on_action.clone();
                        let nome = agente.nome;
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::InstalarMcp(nome), window, cx)
                        }
                    };
                    choice(
                        palette,
                        format!("agente-mcp-{}", agente.nome),
                        "instalar MCP",
                        false,
                        acao,
                    )
                } else {
                    choice_disabled(
                        palette,
                        format!("agente-mcp-{}", agente.nome),
                        "instalar MCP",
                    )
                };

                let bloco = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette.divider))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.text_muted))
                                    .child("skill arapua"),
                            )
                            .child(skill)
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.text_muted))
                                    .child("· mcp arapua"),
                            )
                            .child(mcp),
                    );

                column = column.child(bloco);
            }

            column =
                column.child(div().text_xs().text_color(rgb(palette.text_muted)).child(
                    "o hook escreve no tty do agente; depois de instalar ou atualizar, reinicie o agente",
                ));
        }
        Section::Agenda => {
            column = column.child(section_title(palette, Section::Agenda));
            column = column.child(
                div()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child("fila simples por worktree; um disparo só, cancelável antes de rodar"),
            );

            let mut seletor = div().flex().flex_row().items_start().gap_2().w_full();

            // Select 1: projeto.
            let mut coluna_projeto = div().flex().flex_col().gap_1().flex_1().min_w(px(0.0));
            let rotulo_projeto = format!(
                "{} {}",
                props.agenda_projeto_rotulo,
                if props.agenda_projeto_aberto {
                    "▴"
                } else {
                    "▾"
                }
            );
            let abrir_projeto = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AgendaAbrirSeletorProjeto, window, cx)
                }
            };
            coluna_projeto = coluna_projeto.child(
                KitButton::new(
                    palette,
                    "settings-agenda-projeto",
                    rotulo_projeto,
                    VarianteBotao::Quiet,
                )
                .size(TamanhoBotao::Md)
                .leading(IconName::Worktree)
                .focavel()
                .on_click(abrir_projeto)
                .render()
                .w_full(),
            );
            if props.agenda_projeto_aberto {
                let mut lista = div()
                    .id(ElementId::Name("settings-agenda-projetos".into()))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_1()
                    .h(px(152.0))
                    .w_full()
                    .overflow_y_scroll()
                    .p(px(theme::SPACE_XS))
                    .rounded(px(theme::RADIUS_SM))
                    .border_1()
                    .border_color(rgb(palette.border));
                if props.agenda_projetos.is_empty() {
                    lista = lista.child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .child("nenhum projeto aberto"),
                    );
                }
                for (indice, projeto) in props.agenda_projetos.iter().enumerate() {
                    let detalhe = if projeto.worktrees <= 1 {
                        "branch padrão".to_owned()
                    } else {
                        format!("{} worktrees", projeto.worktrees)
                    };
                    let caminho = projeto.caminho.clone();
                    let on_action = on_action.clone();
                    lista = lista.child(choice(
                        palette,
                        format!("agenda-projeto-{indice}"),
                        format!("{} · {detalhe}", projeto.nome),
                        projeto.selecionado,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(
                                SettingsAction::AgendaSelecionarProjeto(caminho.clone()),
                                window,
                                cx,
                            )
                        },
                    ));
                }
                coluna_projeto = coluna_projeto.child(lista);
            }
            seletor = seletor.child(coluna_projeto);

            // Select 2: worktree/branch do projeto escolhido (travado com a branch padrão só).
            let mut coluna_worktree = div().flex().flex_col().gap_1().flex_1().min_w(px(0.0));
            let rotulo_worktree = format!(
                "{} {}",
                props.agenda_worktree_rotulo,
                if props.agenda_worktree_habilitado {
                    if props.agenda_worktree_aberto {
                        "▴"
                    } else {
                        "▾"
                    }
                } else {
                    "· travado"
                }
            );
            let abrir_worktree = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::AgendaAbrirSeletorWorktree, window, cx)
                }
            };
            coluna_worktree = coluna_worktree.child(
                KitButton::new(
                    palette,
                    "settings-agenda-worktree",
                    rotulo_worktree,
                    VarianteBotao::Quiet,
                )
                .size(TamanhoBotao::Md)
                .focavel()
                .disabled(!props.agenda_worktree_habilitado)
                .on_click(abrir_worktree)
                .render()
                .w_full(),
            );
            if props.agenda_worktree_aberto && props.agenda_worktree_habilitado {
                let mut lista = div()
                    .id(ElementId::Name("settings-agenda-alvos".into()))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_1()
                    .h(px(152.0))
                    .w_full()
                    .overflow_y_scroll()
                    .p(px(theme::SPACE_XS))
                    .rounded(px(theme::RADIUS_SM))
                    .border_1()
                    .border_color(rgb(palette.border));
                if props.agenda_alvos.is_empty() {
                    lista = lista.child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .child("nenhuma worktree"),
                    );
                }
                for (indice, alvo) in props.agenda_alvos.iter().enumerate() {
                    let mut rotulo = if alvo.principal {
                        let branch = alvo
                            .branch
                            .as_deref()
                            .map(|branch| format!(" · {branch}"))
                            .unwrap_or_default();
                        format!("branch padrão{branch}")
                    } else {
                        let branch = alvo
                            .branch
                            .as_deref()
                            .map(|branch| format!(" · {branch}"))
                            .unwrap_or_default();
                        format!("{}{branch}", alvo.worktree)
                    };
                    if alvo.arquivada {
                        rotulo.push_str(" · arquivada");
                    }
                    let caminho = alvo.caminho.clone();
                    let on_action = on_action.clone();
                    lista = lista.child(choice(
                        palette,
                        format!("agenda-worktree-{indice}"),
                        rotulo,
                        alvo.selecionado,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::AgendaAlvo(caminho.clone()), window, cx)
                        },
                    ));
                }
                coluna_worktree = coluna_worktree.child(lista);
            }
            seletor = seletor.child(coluna_worktree);

            column = column.child(row(
                palette,
                "agenda-worktree",
                "projeto / worktree",
                seletor.into_any_element(),
                Some(
                    "primeiro o projeto, depois a worktree/branch; projeto só com a principal fica travado na branch padrão"
                        .into(),
                ),
            ));

            if props.agendamentos.is_empty() {
                column = column.child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child("nenhum agendamento pendente"),
                );
            }
            for agendamento in props.agendamentos {
                let executar = {
                    let on_action = on_action.clone();
                    let id = agendamento.id.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::ExecutarAgendamento(id.clone()), window, cx)
                    }
                };
                let cancelar = {
                    let on_action = on_action.clone();
                    let id = agendamento.id.clone();
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::CancelarAgendamento(id.clone()), window, cx)
                    }
                };
                column = column.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .py_2()
                        .border_b_1()
                        .border_color(rgb(palette.divider))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .flex_1()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .truncate()
                                        .whitespace_nowrap()
                                        .text_color(rgb(palette.text))
                                        .child(agendamento.titulo.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .truncate()
                                        .whitespace_nowrap()
                                        .text_color(rgb(palette.text_muted))
                                        .child(format!(
                                            "{} · {} · {}",
                                            agendamento.detalhe, agendamento.quando, agendamento.id
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(choice(
                                    palette,
                                    format!("agenda-executar-{}", agendamento.id),
                                    "executar agora",
                                    false,
                                    executar,
                                ))
                                .child(choice(
                                    palette,
                                    format!("agenda-cancelar-{}", agendamento.id),
                                    "cancelar",
                                    false,
                                    cancelar,
                                )),
                        ),
                );
            }

            let mut tipo = segmented("agenda-tipo");
            for (valor, texto) in [(false, "script"), (true, "prompt")] {
                let on_action = on_action.clone();
                tipo = tipo.child(choice(
                    palette,
                    format!("agenda-tipo-{texto}"),
                    texto,
                    props.agenda_tipo_prompt == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AgendaTipoPrompt(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "agenda-tipo",
                "ação",
                tipo.into_any_element(),
                Some("script roda o comando da worktree; prompt abre um agente novo nela".into()),
            ));

            let mut gatilho = segmented("agenda-gatilho");
            for (valor, texto) in [(false, "horário"), (true, "após falha de script")] {
                let on_action = on_action.clone();
                gatilho = gatilho.child(choice(
                    palette,
                    format!("agenda-gatilho-{texto}"),
                    texto,
                    props.agenda_gatilho_falha == valor,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::AgendaGatilhoFalha(valor), window, cx)
                    },
                ));
            }
            column = column.child(row(
                palette,
                "agenda-gatilho",
                "gatilho",
                gatilho.into_any_element(),
                Some(
                    "o gatilho de falha dispara quando um script do mesmo projeto sai com erro"
                        .into(),
                ),
            ));

            if !props.agenda_gatilho_falha {
                let mut atraso = segmented("agenda-atraso");
                for segundos in AGENDA_ATRASOS {
                    let on_action = on_action.clone();
                    atraso = atraso.child(choice(
                        palette,
                        format!("agenda-atraso-{segundos}"),
                        rotulo_atraso(segundos),
                        props.agenda_atraso == segundos,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::AgendaAtraso(segundos), window, cx)
                        },
                    ));
                }
                column = column.child(row(
                    palette,
                    "agenda-atraso",
                    "daqui a",
                    atraso.into_any_element(),
                    Some("contado a partir de agora; a fila sobrevive ao fechar o app".into()),
                ));
            }

            let foco = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::FocusAgenda, window, cx)
                }
            };
            let placeholder = if props.agenda_tipo_prompt {
                "prompt enviado ao agente"
            } else {
                "id do script (ex.: test)"
            };
            column = column.child(row(
                palette,
                "agenda-alvo",
                if props.agenda_tipo_prompt {
                    "prompt"
                } else {
                    "script"
                },
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(field(
                        palette,
                        "settings-agenda",
                        campo_de_texto(
                            props.agenda_draft,
                            placeholder,
                            palette,
                            props.agenda_editando,
                            props.cursor,
                            props.caret,
                        ),
                        foco,
                    ))
                    .child(choice(palette, "agenda-adicionar", "agendar", false, {
                        let on_action = on_action.clone();
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            on_action(SettingsAction::Agendar, window, cx)
                        }
                    }))
                    .into_any_element(),
                Some("usa a worktree selecionada; Enter no campo também agenda".into()),
            ));
        }
        Section::Dev => {
            column = column.child(section_title(palette, Section::Dev));

            let mut fps = segmented("fps");
            for (ligado, rotulo) in [(false, "não"), (true, "sim")] {
                let on_action = on_action.clone();
                fps = fps.child(choice(
                    palette,
                    format!("fps-{rotulo}"),
                    rotulo,
                    props.show_fps == ligado,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::ShowFps(ligado), window, cx)
                    },
                ));
            }

            column = column.child(row(
                palette,
                "fps",
                "mostrar fps",
                fps.into_any_element(),
                Some("fps e tempo de quadro na barra de status".into()),
            ));

            let mut filtro = segmented("log-filtro");
            for item in Filter::ALL {
                let selected = props.log_filter == item;
                let on_action = on_action.clone();
                filtro = filtro.child(choice(
                    palette,
                    format!("log-{}", item.label()),
                    item.label(),
                    selected,
                    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        on_action(SettingsAction::LogFilter(item), window, cx)
                    },
                ));
            }

            let limpar = {
                let on_action = on_action.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::ClearLog, window, cx)
                }
            };

            column = column.child(row(
                palette,
                "log",
                "registro",
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(filtro)
                    .child(choice(palette, "log-limpar", "limpar", false, limpar))
                    .into_any_element(),
                Some("tudo que o app registra desde o início desta sessão".into()),
            ));

            column = column.child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(theme::LOG_MIN_HEIGHT))
                    .rounded(px(theme::RADIUS_SM))
                    .border_1()
                    .border_color(rgb(palette.divider))
                    .bg(rgb(palette.surface))
                    .overflow_hidden()
                    .child(log_list(palette, props.logs, props.log_scroll)),
            );
        }
    }

    div()
        .id(ElementId::Name("settings-content".into()))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .p_6()
        .child(column.into_any_element())
        .into_any_element()
}

/// Altura de uma linha do registro.
const LOG_LINE_HEIGHT: f32 = 18.0;

/// Lista rolável do registro (uma linha por evento).
fn log_list(
    palette: &Palette,
    logs: &[Entry],
    scroll: &gpui::UniformListScrollHandle,
) -> impl IntoElement {
    let palette = *palette;
    let linhas: Rc<Vec<(String, Level, String)>> = Rc::new(
        logs.iter()
            .map(|entry| (entry.stamp(), entry.level, entry.text.clone()))
            .collect(),
    );
    let total = linhas.len();

    if total == 0 {
        return div()
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(rgb(palette.text_muted))
            .child("nada registrado")
            .into_any_element();
    }

    let cor = move |level: Level| match level {
        Level::Error => palette.danger,
        Level::Warn => palette.warning,
        Level::Info => palette.text,
        Level::Debug => palette.text_muted,
    };

    gpui::uniform_list("log-linhas", total, move |range, _, _| {
        range
            .map(|ix| {
                let (carimbo, level, texto) = &linhas[ix];
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .h(px(LOG_LINE_HEIGHT))
                    .px_2()
                    .text_xs()
                    .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                    .child(
                        div()
                            .flex_none()
                            .text_color(rgb(palette.text_muted))
                            .child(carimbo.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w(px(40.0))
                            .text_color(rgb(cor(*level)))
                            .child(level.label()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .truncate()
                            .whitespace_nowrap()
                            .text_color(rgb(cor(*level)))
                            .child(texto.clone()),
                    )
            })
            .collect()
    })
    .track_scroll(scroll.clone())
    .flex_1()
    .into_any_element()
}

/// Coluna da esquerda: escolha da seção.
fn nav(palette: &Palette, section: Section, on_action: &Action) -> impl IntoElement {
    let mut column = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(theme::SETTINGS_NAV_WIDTH))
        .p_2()
        .gap_1()
        .bg(rgb(palette.surface))
        .border_r_1()
        .border_color(rgb(palette.divider));

    let mut grupo_anterior = None;
    for item in Section::ALL {
        let grupo = grupo_da_secao(item);
        if grupo_anterior != Some(grupo) {
            if grupo_anterior.is_some() {
                column = column.child(
                    div()
                        .flex_none()
                        .w_full()
                        .h(px(1.0))
                        .my(px(theme::SPACE_S))
                        .bg(rgb(palette.divider)),
                );
            }
            column = column.child(
                div()
                    .mt(px(if grupo_anterior.is_some() {
                        0.0
                    } else {
                        theme::SPACE_XS
                    }))
                    .px_2()
                    .py_1()
                    .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(grupo),
            );
            grupo_anterior = Some(grupo);
        }

        let selected = item == section;
        let on_action = on_action.clone();

        column = column.child(
            div()
                .id(ElementId::Name(
                    format!("settings-nav-{}", item.label()).into(),
                ))
                .flex()
                .items_center()
                .h(px(theme::LIST_ROW_HEIGHT))
                .px_2()
                .rounded(px(theme::RADIUS_SM))
                .text_sm()
                .cursor_pointer()
                .border_1()
                .border_color(rgb(if selected {
                    palette.accent
                } else {
                    palette.surface
                }))
                .bg(rgb(if selected {
                    palette.accent_soft
                } else {
                    palette.surface
                }))
                .text_color(rgb(if selected {
                    palette.accent
                } else {
                    palette.text_muted
                }))
                .hover(move |style| {
                    if selected {
                        style.bg(rgb(palette.accent_soft))
                    } else {
                        style
                            .bg(rgb(palette.surface_hover))
                            .text_color(rgb(palette.text))
                    }
                })
                .tab_index(0)
                .focus(move |style| style.border_color(rgb(palette.text)))
                .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_action(SettingsAction::Section(item), window, cx)
                })
                .child(item.label()),
        );
    }

    // Largura fixa: o conteúdo é quem ocupa o resto, e as linhas vão até a divisória.
    div()
        .flex()
        .flex_row()
        .flex_none()
        .w(px(theme::SETTINGS_NAV_WIDTH))
        .child(column)
}

/// Agrupa a navegação por tarefa sem esconder nenhuma configuração.
fn grupo_da_secao(section: Section) -> &'static str {
    match section {
        Section::Geral | Section::Atalhos | Section::Terminal => "Preferências",
        Section::Notificacoes | Section::Agentes | Section::Scripts | Section::Agenda => {
            "Automação"
        }
        Section::Dev => "Desenvolvimento",
    }
}

/// Título da seção aberta.
fn section_title(palette: &Palette, section: Section) -> impl IntoElement {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .child(crate::ui::kit::section::titulo_marcado(
            palette,
            section.label(),
        ))
        .child(div().h(px(1.0)).bg(rgb(palette.divider)))
}

/// Uma linha: rótulo à esquerda, controle à direita e dica embaixo.
fn row(
    palette: &Palette,
    key: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
    control: impl IntoElement + 'static,
    hint: Option<gpui::SharedString>,
) -> impl IntoElement {
    let palette = *palette;
    let key: gpui::SharedString = key.into();
    let label: gpui::SharedString = label.into();

    let mut value = div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w(px(0.0))
        .child(control);

    if let Some(hint) = hint {
        value = value.child(
            div()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(hint),
        );
    }

    div()
        .id(ElementId::Name(format!("settings-row-{key}").into()))
        .flex_none()
        .flex()
        .w_full()
        .py_2()
        .min_h(px(36.0))
        .border_b_1()
        .border_color(rgb(palette.divider))
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap_4()
                .w_full()
                .max_w(px(theme::SETTINGS_CONTENT_MAX_WIDTH))
                .child(
                    div()
                        .flex_none()
                        .w(px(theme::LABEL_WIDTH))
                        .text_sm()
                        .text_color(rgb(palette.text))
                        .child(label),
                )
                .child(value),
        )
}

/// Cartão de uma paleta: nome, as 16 cores e um trecho de diff sintético.
fn palette_preview(
    palette: &Palette,
    tema: TerminalTheme,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let palette = *palette;
    let cores = tema.colors();

    let mut amostras = div().flex().flex_row().items_center().gap_1().w_full();
    for (indice, cor) in cores.iter().enumerate() {
        // Chips das 8 cores normais e das 8 vivas, na ordem ANSI.
        let _ = indice;
        amostras = amostras.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h(px(12.0))
                .rounded(px(2.0))
                .bg(rgb(*cor)),
        );
    }

    let texto = |cor: u32, trecho: &'static str| {
        div()
            .text_xs()
            .font(gpui::font(theme::TERMINAL_FONT_FAMILY))
            .text_color(rgb(cor))
            .child(trecho)
    };

    div()
        .id(ElementId::Name(format!("paleta-{}", tema.name()).into()))
        .block_mouse_except_scroll()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(rgb(palette.terminal_bg))
        .border_1()
        .border_color(rgb(if selected {
            palette.accent
        } else {
            palette.border
        }))
        .cursor_pointer()
        .hover(move |style| style.border_color(rgb(palette.text_muted)))
        .tab_index(0)
        .focus(move |style| style.border_color(rgb(palette.text)))
        .on_click(on_click)
        .child(
            div()
                .text_sm()
                .text_color(rgb(if selected {
                    palette.accent
                } else {
                    palette.text
                }))
                .child(tema.label()),
        )
        .child(amostras)
        .child(
            div()
                .flex()
                .flex_row()
                .gap_3()
                .child(texto(cores[10], "+ arquivo novo"))
                .child(texto(cores[9], "- linha removida"))
                .child(texto(palette.terminal_fg, "texto")),
        )
}

/// Linha de agente: marca do agente, nome e o controle à direita.
fn agent_row(
    palette: &Palette,
    nome: &'static str,
    estado: &'static str,
    presente: bool,
    control: AnyElement,
    hint: String,
) -> impl IntoElement {
    let palette = *palette;
    let cor = if estado == "instalado" {
        palette.text
    } else {
        palette.text_muted
    };

    let titulo = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(match IconName::do_agente(nome) {
            Some(icone) => icon(icone, 14.0, rgb(palette.text_muted)).into_any_element(),
            None => div()
                .size(px(theme::AGENT_BADGE_SIZE))
                .rounded(px(2.0))
                .bg(rgb(palette.surface_hover))
                .into_any_element(),
        })
        .child(div().text_sm().text_color(rgb(cor)).child(nome));

    div()
        .id(ElementId::Name(format!("settings-agente-{nome}").into()))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .py_2()
        .border_b_1()
        .border_color(rgb(palette.divider))
        // Agente ausente fica apagado, mas continua legível (é informação, não erro).
        .opacity(if presente { 1.0 } else { 0.7 })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w(px(0.0))
                .child(titulo)
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(hint),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(control),
        )
}

/// Mesmo chip do `choice`, mas sem clique: o agente não está nesta máquina.
/// Grupo de escolha exclusiva (um botão por opção).
fn segmented(key: impl Into<gpui::SharedString>) -> Stateful<Div> {
    let key: gpui::SharedString = key.into();
    kit_segmented::segmented(ElementId::Name(format!("segment-{key}").into()))
}

/// Um botão do segmentado.
fn choice(
    palette: &Palette,
    key: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let key: gpui::SharedString = key.into();
    kit_segmented::opcao_focavel(
        palette,
        ElementId::Name(format!("choice-{key}").into()),
        label,
        selected,
        on_click,
    )
}

/// Opção indisponível (no limite do stepper, por exemplo).
fn choice_disabled(
    palette: &Palette,
    key: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
) -> Stateful<Div> {
    let key: gpui::SharedString = key.into();
    kit_segmented::opcao_desabilitada(
        palette,
        ElementId::Name(format!("choice-{key}").into()),
        label,
    )
}

/// `[−] valor [+]`, com as pontas desabilitadas no limite.
fn stepper(
    palette: &Palette,
    key: &'static str,
    value: &str,
    at_min: bool,
    at_max: bool,
    on_minus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_plus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    kit_stepper::stepper(
        palette,
        key,
        value.to_owned(),
        at_min,
        at_max,
        on_minus,
        on_plus,
    )
}

/// Campo de texto das duas opções de caminho: mono, com cursor quando em edição.
fn campo_de_texto<'a>(
    value: &'a str,
    placeholder: &'a str,
    palette: &Palette,
    editing: bool,
    cursor: bool,
    caret: usize,
) -> CampoDoKit<'a> {
    let campo = CampoDoKit::new(value, placeholder)
        .mono()
        .largura(360.0)
        .fundo(palette.surface)
        .focavel();

    if editing {
        campo.caret(caret, cursor)
    } else {
        campo
    }
}

/// Campo de texto do caminho, com id próprio e borda de destaque quando em edição.
fn field(
    palette: &Palette,
    id: &'static str,
    campo: CampoDoKit<'_>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    kit_field(palette, id, campo, on_click)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secoes_tem_rotulo_e_ordem_estavel() {
        assert_eq!(
            Section::ALL.map(Section::label),
            [
                "geral",
                "atalhos",
                "terminal",
                "notificações",
                "agentes",
                "scripts",
                "agenda",
                "dev"
            ]
        );
        assert_eq!(Section::default(), Section::Geral);
    }

    #[test]
    fn secao_pelo_nome_aceita_rotulo_e_aliases() {
        for section in Section::ALL {
            assert_eq!(Section::do_nome(section.label()), Some(section));
        }
        assert_eq!(Section::do_nome("shortcuts"), Some(Section::Atalhos));
        assert_eq!(Section::do_nome("developer"), Some(Section::Dev));
        assert_eq!(Section::do_nome("codingAgents"), Some(Section::Dev));
        assert_eq!(
            Section::do_nome("notificacoes"),
            Some(Section::Notificacoes)
        );
        assert_eq!(Section::do_nome("qualquer"), None);
    }
}
