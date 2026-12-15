//! Janela principal e view raiz.
//!
//! O `Root` guarda o `core_state::State`, despacha `Event` e desenha o resultado: a árvore de
//! painéis, o strip de abas e o conteúdo de cada aba. Nenhum I/O aqui — quando os clients entrarem,
//! o `update` devolve `Command`s que o `Root` encaminha.

use core_state::{
    Axis, Bucket, Command, Direction, Event, Layout, Pane, PaneId, RepoId, RepoKind, Repository,
    Restauracao, State, Tab, TabId, Worktree, WorktreeEntry, WorktreeId,
    agente::{self, Presenca, Sinal},
    notificacoes::Fonte,
    script::rotulo_rodar,
    update,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};

use persistence::{Estado, Gravado, Rotas};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, SharedString, StatefulInteractiveElement,
    Styled, Subscription, TitlebarOptions, WeakEntity, Window, WindowAppearance, WindowBounds,
    WindowDecorations, WindowOptions, div, px, relative, rgb, rgba, size,
};

mod controle;
pub(crate) mod texto;

use crate::{
    about::{DESCRIPTION, NAME, VERSION, links},
    actions::{
        CloseTab, CopySelection, GrowHeight, GrowWidth, InspectorGit, InspectorNotifications,
        JumpToLatestUnread, NewTab, NextPane, NextTab, NextWorktree, OpenSettings,
        Palette as PaletteAction_, PaletteWorktree, PasteClipboard, PreviousPane, PreviousTab,
        PreviousWorktree, ShrinkHeight, ShrinkWidth, SplitDown, SplitRight, ToggleSidebar, ZoomIn,
        ZoomOut,
    },
    assets::Assets,
    keymap::{self, Shortcut},
    log::{self, Filter},
    settings::{InspectorPref, Settings, ThemePref},
    theme::{self, Palette},
    ui::{
        about::{AboutProps, about},
        agent_badge,
        dialog::{DialogProps, dialog, lista, opcao},
        icon::IconName,
        inspector::{GitResumo, InspectorAction, NotificacaoLinha, Painel, inspector},
        kit::{
            button::Variante,
            icon_button::{icon_button_with_hint, icon_button_with_hint_loading},
        },
        menu::{
            ContaAction, ContaNoMenu, LinhaAction, MenuAction, RepoAction, ScriptMenuAction,
            ScriptNoMenu, TerminalAction, menu, menu_da_linha, menu_de_contas, menu_de_scripts,
            menu_do_repo, menu_do_terminal,
        },
        notifications as notificacoes_ui,
        palette::{Linha as LinhaDaPaleta, PaletteAction, palette as palette_ui},
        run_button::{RunButtonState, run_button},
        script_dialog::{
            Campo as CampoDoScript, EscopoDoModal, ScriptDialogAction, ScriptDialogProps,
            script_dialog,
        },
        settings::{AgentRow, Section, SettingsAction, SettingsProps, settings_screen},
        sidebar,
        status_bar::status_bar,
        tab::tab,
        tab_strip::tab_strip,
        terminal_images::TerminalImages,
        terminal_view::{CellMetrics, cell_metrics, terminal_view},
        title_bar::{GithubChip, TitleBarProps, WorktreeContext, title_bar},
    },
};

/// Intervalo do laço que lê as PTYs: entra direto na latência da digitação.
const POLL_INTERVAL_MS: u64 = 8;
/// Espera antes de gravar a recência da palette (o usuário executa vários itens seguidos).
const RECENCIA_SAVE_DELAY: Duration = Duration::from_secs(2);
/// Intervalo de releitura do resumo do git enquanto o inspetor está aberto.
const RESUMO_TICK: Duration = Duration::from_secs(3);
/// Intervalo do poll que vê o `git checkout` feito no terminal: o nome da linha da sidebar é a
/// branch do disco. Ler `.git/HEAD` não abre processo, então 1 s cabe no laço de 8 ms.
const BRANCH_TICK: Duration = Duration::from_secs(1);
/// Quanto esperar a worktree nova (e a lista de scripts) antes de desistir do `setup`.
const SETUP_PRAZO: Duration = Duration::from_secs(5);
/// Espera o tamanho assentar antes de reflowar a tela.
///
/// Reflow do emulador custa mais que um quadro com TUI cheia (medido ~26 ms com tela densa): se
/// cada coluna intermediária do arrasto reflowar, o app cai para ~20 fps. Esperar o tamanho parar
/// mantém o desenho na taxa da tela e reflowa uma vez só, no fim do movimento.
const RESIZE_SETTLE: Duration = Duration::from_millis(60);
/// Janela em que um quadro conta como "de uso" (digitação, arrasto, saída de PTY).
///
/// O app só desenha quando algo muda: parado, ele produz poucos quadros por segundo de propósito.
/// Sem essa janela a medição de fps misturaria "custo de desenho" com "esperando evento" e o
/// número cairia para ~24 fps com o app ocioso.
const ACTIVITY_WINDOW: Duration = Duration::from_millis(300);
/// Aba oculta por quanto tempo antes de hibernar (FR-005). `ARAPUA_HIBERNATE_MS` encurta para
/// testar à mão.
const HIBERNATE_AFTER: Duration = Duration::from_secs(5 * 60);
/// Espera o arrasto da sidebar parar antes de gravar a largura no `config.json`.
const SIDEBAR_SAVE_DELAY: Duration = Duration::from_secs(5);
/// De quanto em quanto se reavalia quem hiberna.
const HIBERNATE_TICK: Duration = Duration::from_secs(1);
/// Quantas worktrees recentes ficam com as abas sempre vivas (FR-005).
const WORKTREES_VIVAS: usize = 3;
/// Espera antes de gravar o layout: um arrasto de divisor pede gravação a cada quadro.
const SAVE_DEBOUNCE: Duration = Duration::from_millis(300);
/// Teto da espera: arrasto que não termina não pode adiar a gravação para sempre.
const SAVE_MAX_DELAY: Duration = Duration::from_secs(2);
/// Pisca do cursor, no ritmo do Ghostty.
const BLINK_INTERVAL_MS: u64 = 530;
/// Teto de eventos de roda por gesto (um arrasto rápido não inunda o app).
const MAX_WHEEL_STEPS: isize = 12;
/// De quanto em quanto o sweep de liveness relê o `/proc` (FR-029).
const LIVENESS_TICK: Duration = Duration::from_secs(30);

/// View raiz da janela principal.
pub struct Root {
    /// Estado do app.
    state: State,
    /// Preferências: tema, paleta do terminal, fonte e caminho padrão.
    settings: Settings,
    /// Aparência do sistema no último quadro (para o tema `sistema`).
    appearance: WindowAppearance,
    /// Assinatura de mudança de aparência do sistema; solta ao fechar a janela.
    appearance_subscription: Option<Subscription>,
    /// A sidebar está visível (alternada pelo botão de menu).
    sidebar_visible: bool,
    /// Contexto de worktree/branch a exibir na barra de título.
    context: Option<WorktreeContext>,
    /// Foco de teclado da janela (recebe as ações do `keymap`).
    focus: FocusHandle,
    /// Camada modal aberta (confirmação, menu, sobre ou configurações).
    overlay: Option<Overlay>,
    /// Terminal de cada aba, por `TabId`.
    terminals: HashMap<u64, terminal::Terminal>,
    /// Área medida de cada painel, em pixels (para medir célula sob o mouse).
    pane_bounds: Rc<RefCell<HashMap<u64, gpui::Bounds<gpui::Pixels>>>>,
    /// Texturas das imagens do app (kitty gráfico), por aba (o `canvas` precisa de um `'static`).
    images: Rc<RefCell<TerminalImages>>,
    /// Desenho pronto de cada linha do terminal, por aba (idem: `'static` para o `canvas`).
    desenhos: Rc<RefCell<crate::ui::terminal_view::CacheDeLinhas>>,
    /// Largura atual da sidebar (arrastável).
    sidebar_width: f32,
    /// Arrasto do divisor da sidebar: última posição X.
    sidebar_drag: Option<gpui::Pixels>,
    /// Quando gravar a largura arrastada (o arrasto termina e espera o debounce).
    sidebar_save_due: Option<Instant>,
    /// Início da contagem da pisca do cursor.
    blink_start: std::time::Instant,
    /// Fase atual da pisca (recalculada no laço de leitura).
    blink_on: bool,
    /// Tamanho da fonte do terminal (Ctrl+= / Ctrl+-).
    font_size: f32,
    /// Métrica da célula, medida na fonte real (só quando o tamanho da fonte muda).
    cell: CellMetrics,
    /// Tamanho de fonte com que `cell` foi medido (`None` = ainda não medido na janela).
    cell_font_size: Option<f32>,
    /// Rascunho do caminho padrão (a tela de Configurações edita este buffer).
    path_draft: String,
    /// Largura da janela no último quadro (ancora o card de comandos).
    ui_width: f32,
    /// Posição do cursor (byte) no campo de texto com foco. Um só: o foco é de um campo por vez,
    /// e trocar de campo recoloca no fim.
    caret: usize,
    /// Rascunho do comando do gerenciador de arquivos.
    manager_draft: String,
    /// O campo do gerenciador está em edição na tela de Configurações.
    editing_manager: bool,
    /// Divisor sendo arrastado: painel de referência, eixo e última posição do mouse.
    dragging: Option<(core_state::PaneId, Axis, gpui::Point<gpui::Pixels>)>,
    /// Último movimento do divisor (para saber se o arrasto ainda está andando).
    drag_moved_at: Option<std::time::Instant>,
    /// Filtro do registro na aba `dev`.
    log_filter: Filter,
    /// Rolagem do registro.
    log_scroll: gpui::UniformListScrollHandle,
    /// Versão do registro no último quadro (para rolar até o fim quando chega linha nova).
    log_version: u64,
    /// Instante do quadro anterior (a diferença é o tempo de quadro).
    last_frame: Option<std::time::Instant>,
    /// Média móvel do intervalo entre quadros, em ms (0 = ainda sem amostra).
    frame_ms: f32,
    /// Quando um quadro lento foi registrado pela última vez (evita encher o log).
    last_slow_log: Option<std::time::Instant>,
    /// Tempo do último `pump` das PTYs, em ms.
    t_pump: f32,
    /// Tempo do último `apply_pending_sizes`, em ms.
    t_resize: f32,
    /// Tempo de montagem da árvore de elementos do último quadro, em ms.
    t_render: f32,
    /// Último tamanho de grade pedido por painel (para saber quando ele parou de mudar).
    last_sizes: Vec<(u64, (u16, u16))>,
    /// Quando o tamanho pedido mudou pela última vez.
    sizes_changed_at: Option<std::time::Instant>,
    /// Último instante com atividade do usuário ou saída de terminal.
    last_activity: Option<std::time::Instant>,
    /// O app está ocioso (sem atividade recente) no quadro atual.
    idle: bool,
    /// Layouts gravados que ainda esperam a worktree aparecer no boot.
    restauracao: Option<Estado>,
    /// O `state.json` pode ser regravado (arquivo de versão mais nova bloqueia).
    estado_gravavel: bool,
    /// Há mudança de layout para gravar.
    pending_save: bool,
    /// Quando a gravação pendente vence.
    save_due: Option<Instant>,
    /// Quando a gravação pendente foi pedida pela primeira vez (teto de [`SAVE_MAX_DELAY`]).
    save_requested_at: Option<Instant>,
    /// Repositórios como estavam na última gravação de `routes.json`.
    routes_saved: Vec<PathBuf>,
    /// Os descolapsados na última gravação de `routes.json`.
    expanded_saved: Vec<PathBuf>,
    /// Sessões que sobreviveram ao fechamento do app, sendo lidas fora da thread de UI.
    sessoes_vivas: Option<std::sync::mpsc::Receiver<Vec<String>>>,
    /// Leitores passivos das abas hibernadas (sessão viva, sem renderizador).
    watchers: HashMap<u64, sessions::Watcher>,
    /// Última vez que cada aba esteve visível (relógio da hibernação).
    tabs_vistas: HashMap<u64, Instant>,
    /// Worktrees usadas recentemente, da mais recente para a mais antiga.
    worktrees_recentes: Vec<WorktreeId>,
    /// Última avaliação da hibernação.
    hibernate_check: Option<Instant>,
    /// Socket de controle externo (CLI e deeplinks); `None` quando não deu para abrir.
    control: Option<control::Servidor>,
    /// Janela da view, para o `open` do CLI trazê-la para frente.
    window: Option<gpui::AnyWindowHandle>,
    /// Deeplink recebido no boot (link aberto com o app fechado).
    pending_deeplink: Option<String>,
    /// Worktree do popover de notificações aberto.
    notificacoes_popover: Option<WorktreeId>,
    /// Última varredura de liveness (o `/proc` não é lido a cada quadro).
    ultima_varredura: Option<Instant>,
    /// Sweep de boot rodando numa thread.
    varredura: Option<std::sync::mpsc::Receiver<(Vec<u32>, Vec<u32>)>>,
    /// Agentes nesta máquina e o estado de cada integração (tela de Ajustes).
    agentes: Vec<AgentRow>,
    /// A janela estava ativa no quadro anterior (voltar o foco revalida a presença).
    janela_ativa: bool,
    /// Presença da demo: não vai para o `state.json`.
    demo_agentes: bool,
    /// Card de opções da demo (`linha`/`repo`), aberto quando o git responde.
    demo_card: Option<&'static str>,
    /// Abas de script, por id da aba: o script que ela roda.
    scripts_por_aba: HashMap<u64, core_state::Script>,
    /// Abas de script cujo processo já terminou (o "parar" deixa de valer).
    scripts_encerrados: std::collections::HashSet<u64>,
    /// Recência dos itens da palette (`palette.json`).
    recencia: core_state::paleta::Recencia,
    /// Quando gravar a recência (debounce).
    recencia_due: Option<Instant>,
    /// Inspetor aberto (`None` = fechado).
    inspector: Option<Painel>,
    /// Largura atual do inspetor (arrastável).
    inspector_width: f32,
    /// Arrasto do divisor do inspetor: última posição X.
    inspector_drag: Option<gpui::Pixels>,
    /// Quando gravar a largura arrastada do inspetor.
    inspector_save_due: Option<Instant>,
    /// Filtros do inspetor de notificações.
    inspector_filtro: crate::ui::inspector::Filtro,
    /// Resumo do git do worktree selecionado.
    resumo: Option<GitResumo>,
    /// Quando reler o resumo do git.
    resumo_due: Option<Instant>,
    /// Quando reler as branches do disco.
    branches_due: Option<Instant>,
    /// O seletor de pasta foi pedido fora do render (demo) e precisa da janela.
    pedido_abrir_repositorio: bool,
    /// O seletor de pasta do portal está aberto (ou processando o que devolveu).
    abrindo_repositorio: bool,
    /// I/O lento de botões (git) rodando fora da thread de UI; o laço de 8 ms recolhe.
    trabalhos: Vec<Trabalho>,
    /// O botão `Run` pediu a lista de comandos (o cartão ancora no canto direito da janela).
    pedido_menu_de_scripts: bool,
    /// Worktree recém-criada cujo `setup` ainda não rodou, e o prazo para esperar a lista de
    /// scripts chegar.
    setup_pendente: Option<(PathBuf, Instant)>,
    /// Confirmação temporária na barra de status (mensagem e prazo).
    status_sucesso: Option<(String, Instant)>,
    /// Leitura do resumo do git rodando fora da thread de UI (o `git` leva ~10 ms e o tick é de
    /// 3 s: rodá-lo aqui derrubaria um quadro).
    resumo_thread: Option<std::sync::mpsc::Receiver<GitResumo>>,
    /// O botão `atualizar` do inspetor pediu a leitura: o spinner só aparece nesse caso, não no
    /// tick automático de 3 s (senão pisca a cada atualização de fundo).
    resumo_manual: bool,
    /// Contas do `gh` na máquina, lidas em thread no boot e ao abrir o menu da conta.
    contas_gh: Vec<crate::github::Conta>,
    /// Token e identidade por login: só memória, nunca disco.
    sessoes_gh: HashMap<String, crate::github::Sessao>,
    /// Conta escolhida por raiz de repositório (`github.json`).
    contas_por_repo: persistence::github::Contas,
    /// Leitura das contas rodando fora da thread de UI.
    contas_thread: Option<std::sync::mpsc::Receiver<Result<LeituraDeContas, String>>>,
    /// Conta escolhida no card esperando o token chegar da thread do `gh`, com o repositório
    /// para que ela foi escolhida (trocar de worktree no meio não muda o destino).
    escolha_pendente: Option<(PathBuf, String)>,
    /// Alguma aba fechou desde o último `render`: é quando o atlas precisa largar texturas
    /// (fazer isso todo quadro alocaria o conjunto de abas 60×/s).
    atlas_sujo: bool,
}

/// O que a thread das contas devolve: as contas e, por login, token + identidade.
type LeituraDeContas = (
    Vec<crate::github::Conta>,
    HashMap<String, crate::github::Sessao>,
);

/// Formulário de comando aberto dentro do gerenciador.
#[derive(Debug, Clone)]
struct FormDoScript {
    /// Script sendo editado (`None` = novo).
    id: Option<String>,
    /// Nome digitado.
    nome: String,
    /// Comando digitado.
    comando: String,
    /// Tipo escolhido.
    tipo: core_state::TipoScript,
    /// Campo com foco.
    campo: CampoDoScript,
    /// Erro da última tentativa.
    erro: Option<String>,
}

/// Overlay do gerenciador com a lista relida e o formulário pedido.
fn overlay_gerenciador(
    escopo: EscopoDoModal,
    itens: Vec<core_state::Script>,
    form: Option<FormDoScript>,
    voltar_as_settings: bool,
) -> Overlay {
    Overlay::GerenciarScripts {
        escopo,
        itens,
        form,
        voltar_as_settings,
    }
}

/// Um item do catálogo da palette e o que ele executa.
#[derive(Debug, Clone)]
struct ItemDaPaleta {
    /// Texto, categoria e estado do item.
    item: core_state::paleta::Item,
    /// O que o ↵ faz.
    acao: Acao,
}

/// Ação de um item da palette.
#[derive(Debug, Clone)]
enum Acao {
    /// Evento do domínio.
    Evento(Event),
    /// Abre Configurações na seção.
    Configuracao(Section),
    /// Alterna a sidebar.
    Sidebar,
    /// Mostra um inspetor.
    Inspetor(Painel),
    /// Roda um script da worktree ativa.
    RodarScript(String),
    /// Para o script da aba.
    PararScript(u64),
    /// Abre o diálogo de worktree nova no repositório principal.
    NovoWorktree,
    /// Abre a confirmação de apagar a worktree.
    ApagarWorktree(WorktreeId),
    /// Abre a worktree no gerenciador de arquivos configurado.
    AbrirNoGerenciador,
    /// Item sem contexto: nunca executa.
    Nada,
}

/// Lê o resumo do git e converte para o que o painel desenha (roda fora da thread de UI).
fn resumo_do_disco(path: &Path) -> GitResumo {
    match git_repo::resumo(path) {
        Ok(Some(resumo)) => GitResumo {
            branch: resumo
                .branch
                .clone()
                .unwrap_or_else(|| "HEAD destacado".to_owned()),
            ahead: resumo.ahead,
            behind: resumo.behind,
            staged: resumo.staged,
            unstaged: resumo.unstaged,
            conflitos: resumo.conflitos,
            nao_rastreados: resumo.nao_rastreados,
            erro: None,
        },
        Ok(None) => GitResumo {
            branch: "esta pasta não é um repositório git".to_owned(),
            ..GitResumo::default()
        },
        Err(erro) => GitResumo {
            branch: "falha ao ler o git".to_owned(),
            erro: Some(erro.to_string()),
            ..GitResumo::default()
        },
    }
}

/// Cor do tipo de script (`03` §4.2): verde roda, amarelo testa, vermelho publica, azul analisa,
/// teal formata, roxo é livre.
fn cor_do_tipo(tipo: core_state::TipoScript, palette: &Palette) -> u32 {
    use core_state::TipoScript;
    match tipo {
        TipoScript::Run | TipoScript::Setup => palette.success,
        TipoScript::Test => palette.warning,
        TipoScript::Deploy => palette.danger,
        TipoScript::Lint => palette.info,
        TipoScript::Format => palette.accent,
        TipoScript::Custom => palette.text_muted,
    }
}

/// Monta um item do catálogo com o motivo do item desabilitado no subtítulo.
#[allow(clippy::too_many_arguments)]
fn item(
    id: impl Into<String>,
    titulo: impl Into<String>,
    subtitulo: Option<String>,
    atalho: Option<String>,
    categoria: core_state::paleta::Categoria,
    habilitada: bool,
    motivo: &str,
    acao: Acao,
) -> ItemDaPaleta {
    ItemDaPaleta {
        item: core_state::paleta::Item {
            id: id.into(),
            titulo: titulo.into(),
            subtitulo: subtitulo.or_else(|| (!habilitada).then(|| motivo.to_owned())),
            atalho,
            categoria,
            habilitada,
        },
        acao: if habilitada { acao } else { Acao::Nada },
    }
}

/// Camada modal aberta por cima (ou no lugar) do workspace.
#[derive(Debug, Clone)]
enum Overlay {
    /// Confirmação: apagar worktree, remover repositório ou nome da branch nova.
    Confirm(Dialog),
    /// Menu principal, aberto pelo botão da barra de título.
    Menu,
    /// Opções de uma worktree, ancoradas na altura do clique.
    MenuDaLinha { worktree: WorktreeId, top: f32 },
    /// Opções de um repositório, ancoradas na altura do clique.
    MenuDoRepo { repository: RepoId, top: f32 },
    /// Menu de contexto do terminal, no ponteiro: copiar e colar do painel clicado.
    MenuDoTerminal {
        /// Painel clicado (colar vai para ele, não para o foco do momento).
        pane: PaneId,
        /// Posição do cartão.
        left: f32,
        /// Posição do cartão.
        top: f32,
        /// Havia texto no clipboard quando o card abriu.
        pode_colar: bool,
        /// A aba do painel tinha seleção quando o card abriu.
        pode_copiar: bool,
    },
    /// Escolha da conta do GitHub do projeto, ancorada abaixo do chip da barra de título.
    ContaDoGitHub {
        /// Posição do cartão.
        left: f32,
        /// Posição do cartão.
        top: f32,
    },
    /// "Sobre": versão e links.
    About,
    /// Lista de comandos do botão `Run`, ancorada abaixo dele.
    MenuDeScripts {
        /// Posição do cartão.
        left: f32,
        /// Posição do cartão.
        top: f32,
    },
    /// Modal de gerenciar os scripts do repositório (lista + formulário).
    GerenciarScripts {
        /// Arquivo gerenciado: do repositório ou o global.
        escopo: EscopoDoModal,
        /// Scripts lidos do arquivo.
        itens: Vec<core_state::Script>,
        /// Formulário aberto (editar ou adicionar); `None` = lista.
        form: Option<FormDoScript>,
        /// Fechar volta para Configurações → scripts (foi de lá que abriu).
        voltar_as_settings: bool,
    },
    /// Modal de adicionar comando.
    NovoScript {
        /// Nome digitado.
        nome: String,
        /// Comando digitado.
        comando: String,
        /// Tipo escolhido.
        tipo: core_state::TipoScript,
        /// Campo com foco.
        campo: CampoDoScript,
        /// Erro da última tentativa.
        erro: Option<String>,
    },
    /// Command palette aberta.
    Paleta {
        /// Texto digitado.
        consulta: String,
        /// Índice selecionado na lista visível.
        selecao: usize,
        /// Restringe a uma categoria (`Ctrl+Alt+K` abre só worktrees).
        categoria: Option<core_state::paleta::Categoria>,
    },
    /// Galeria do kit de componentes (demo `ARAPUA_UI_DEMO_OVERLAY=kit`).
    Kit,
    /// Tela de Configurações, no lugar do workspace.
    Settings {
        /// Seção aberta.
        section: Section,
        /// Campo do caminho padrão em edição.
        editing_path: bool,
        /// Atalho esperando a combinação; com um aberto, nenhum binding vale.
        capturing: Option<Shortcut>,
    },
}

impl std::fmt::Debug for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Root")
            .field("tema", &self.settings.theme)
            .field("overlay", &self.overlay)
            .field("painéis", &self.state.layout.panes().len())
            .field("terminais", &self.terminals.len())
            .field("observa_aparencia", &self.appearance_subscription.is_some())
            .finish_non_exhaustive()
    }
}

/// Diálogo modal aberto.
#[derive(Debug, Clone)]
enum Dialog {
    /// Confirmação de apagar worktree.
    DeleteWorktree {
        id: WorktreeId,
        name: String,
        /// Erro da última tentativa (o diálogo fica aberto para tentar de novo).
        erro: Option<String>,
    },
    /// Confirmação de tirar o repositório do app.
    RemoveRepository {
        id: RepoId,
        name: String,
        is_git: bool,
    },
    /// Nome da branch da worktree nova e a base escolhida (campo de texto).
    NewWorktree {
        repository: RepoId,
        name: String,
        /// Branches locais e remotas do repositório (a padrão primeiro).
        bases: Vec<String>,
        /// Índice da base escolhida em `bases`.
        base: usize,
        /// `name` ainda é a sugestão: a primeira tecla digitada a troca inteira.
        intocado: bool,
        /// Erro da última tentativa (o diálogo fica aberto para corrigir o nome).
        erro: Option<String>,
    },
}

/// Trabalho de I/O que saiu da thread de UI porque pode demorar (git em worktree grande, branches
/// de repositório enorme). O resultado chega pelo canal e o laço de 8 ms despacha o evento.
enum Trabalho {
    /// `git worktree remove` + `git branch -D`.
    ApagarWorktree {
        id: Option<WorktreeId>,
        nome: String,
        rx: std::sync::mpsc::Receiver<Result<(), String>>,
    },
    /// `git worktree add`.
    CriarWorktree {
        repository: RepoId,
        branch: String,
        path: PathBuf,
        rx: std::sync::mpsc::Receiver<Result<(), String>>,
    },
    /// `git branch` para abrir o diálogo de worktree nova.
    ListarBranches {
        repository: RepoId,
        rx: std::sync::mpsc::Receiver<Vec<String>>,
    },
}

/// O que um [`Trabalho`] devolveu.
enum TrabalhoConcluido {
    ApagarWorktree {
        id: Option<WorktreeId>,
        nome: String,
        resultado: Result<(), String>,
    },
    CriarWorktree {
        repository: RepoId,
        branch: String,
        path: PathBuf,
        resultado: Result<(), String>,
    },
    ListarBranches {
        repository: RepoId,
        bases: Vec<String>,
    },
}

/// O que um trabalho de I/O devolveu naquela passada do laço.
enum Drenagem {
    /// Ainda rodando: volta para a fila.
    Pendente(Trabalho),
    /// Terminou (com resultado ou com a thread caindo): o chamador despacha.
    Concluido(TrabalhoConcluido),
}

/// Tenta recolher o resultado de um [`Trabalho`] sem bloquear.
fn drenar_trabalho(trabalho: Trabalho) -> Drenagem {
    use std::sync::mpsc::TryRecvError;

    match trabalho {
        Trabalho::ApagarWorktree { id, nome, rx } => match rx.try_recv() {
            Ok(resultado) => Drenagem::Concluido(TrabalhoConcluido::ApagarWorktree {
                id,
                nome,
                resultado,
            }),
            Err(TryRecvError::Empty) => {
                Drenagem::Pendente(Trabalho::ApagarWorktree { id, nome, rx })
            }
            Err(TryRecvError::Disconnected) => {
                Drenagem::Concluido(TrabalhoConcluido::ApagarWorktree {
                    id,
                    nome,
                    resultado: Err("a remoção não terminou".to_owned()),
                })
            }
        },
        Trabalho::CriarWorktree {
            repository,
            branch,
            path,
            rx,
        } => match rx.try_recv() {
            Ok(resultado) => Drenagem::Concluido(TrabalhoConcluido::CriarWorktree {
                repository,
                branch,
                path,
                resultado,
            }),
            Err(TryRecvError::Empty) => Drenagem::Pendente(Trabalho::CriarWorktree {
                repository,
                branch,
                path,
                rx,
            }),
            Err(TryRecvError::Disconnected) => {
                Drenagem::Concluido(TrabalhoConcluido::CriarWorktree {
                    repository,
                    branch,
                    path,
                    resultado: Err("a criação não terminou".to_owned()),
                })
            }
        },
        Trabalho::ListarBranches { repository, rx } => match rx.try_recv() {
            Ok(bases) => {
                Drenagem::Concluido(TrabalhoConcluido::ListarBranches { repository, bases })
            }
            Err(TryRecvError::Empty) => {
                Drenagem::Pendente(Trabalho::ListarBranches { repository, rx })
            }
            Err(TryRecvError::Disconnected) => {
                Drenagem::Concluido(TrabalhoConcluido::ListarBranches {
                    repository,
                    bases: Vec::new(),
                })
            }
        },
    }
}

impl Root {
    /// Cria a view raiz com um painel e uma aba.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (settings, warning) = Settings::load();
        let mut state = State::new();
        state
            .notificacoes
            .definir_limite(settings.retention_limit());
        if let Some(warning) = warning {
            state.last_error = Some(warning);
        }

        let mut root = Self {
            state,
            settings: settings.clone(),
            appearance: WindowAppearance::Dark,
            appearance_subscription: None,
            sidebar_visible: true,
            context: demo_context(),
            focus: cx.focus_handle(),
            overlay: None,
            terminals: HashMap::new(),
            pane_bounds: Rc::new(RefCell::new(HashMap::new())),
            images: TerminalImages::shared(),
            desenhos: crate::ui::terminal_view::CacheDeLinhas::shared(),
            sidebar_width: settings.sidebar_width,
            sidebar_drag: None,
            sidebar_save_due: None,
            blink_start: std::time::Instant::now(),
            blink_on: true,
            font_size: settings.font_size,
            cell: CellMetrics::estimate(settings.font_size),
            cell_font_size: None,
            path_draft: String::new(),
            ui_width: 0.0,
            caret: usize::MAX,
            manager_draft: settings.file_manager.clone().unwrap_or_default(),
            editing_manager: false,
            dragging: None,
            drag_moved_at: None,
            log_filter: Filter::default(),
            log_scroll: gpui::UniformListScrollHandle::new(),
            log_version: log::version(),
            last_frame: None,
            frame_ms: 0.0,
            last_slow_log: None,
            t_pump: 0.0,
            t_resize: 0.0,
            t_render: 0.0,
            last_sizes: Vec::new(),
            sizes_changed_at: None,
            last_activity: None,
            idle: false,
            restauracao: None,
            estado_gravavel: true,
            pending_save: false,
            save_due: None,
            save_requested_at: None,
            routes_saved: Vec::new(),
            expanded_saved: Vec::new(),
            sessoes_vivas: None,
            watchers: HashMap::new(),
            tabs_vistas: HashMap::new(),
            worktrees_recentes: Vec::new(),
            hibernate_check: None,
            control: None,
            window: None,
            pending_deeplink: controle::deeplink_pendente(),
            notificacoes_popover: None,
            ultima_varredura: None,
            varredura: None,
            agentes: linhas_de_agentes(),
            janela_ativa: true,
            demo_agentes: false,
            demo_card: None,
            scripts_por_aba: HashMap::new(),
            scripts_encerrados: std::collections::HashSet::new(),
            recencia: persistence::recencia::carregar(),
            recencia_due: None,
            inspector: match settings.inspector {
                InspectorPref::Nenhum => None,
                InspectorPref::Notificacoes => Some(Painel::Notificacoes),
                InspectorPref::Git => Some(Painel::Git),
            },
            inspector_width: settings.inspector_width,
            inspector_drag: None,
            inspector_save_due: None,
            inspector_filtro: crate::ui::inspector::Filtro::default(),
            resumo: None,
            resumo_due: Some(Instant::now()),
            branches_due: Some(Instant::now()),
            pedido_abrir_repositorio: false,
            abrindo_repositorio: false,
            trabalhos: Vec::new(),
            pedido_menu_de_scripts: false,
            setup_pendente: None,
            status_sucesso: None,
            resumo_thread: None,
            resumo_manual: false,
            contas_gh: Vec::new(),
            sessoes_gh: HashMap::new(),
            contas_por_repo: persistence::github::Contas::default(),
            contas_thread: None,
            escolha_pendente: None,
            atlas_sujo: false,
        };

        crate::log_info!("arapua {VERSION} iniciado");

        // Controle externo: o CLI e os deeplinks falam por este socket (`05` §7).
        match control::Servidor::iniciar() {
            Ok(servidor) => {
                crate::log_info!("socket de controle em {}", servidor.caminho().display());
                root.control = Some(servidor);
            }
            Err(erro) => {
                crate::log_warn!("sem controle externo: {erro}");
            }
        }
        if let Err(error) = &root.settings.save() {
            crate::log_warn!("configuração não pôde ser gravada: {error}");
        }

        // Conta do GitHub por projeto: o disco guarda só o login; o token vem do `gh` em thread.
        let (contas_por_repo, aviso) = persistence::github::Contas::carregar();
        root.contas_por_repo = contas_por_repo;
        if let Some(aviso) = aviso {
            crate::log_warn!("{aviso}");
        }
        // Só as contas que algum repositório escolheu: abrir keyring e chamar a API do GitHub no
        // boot, para conta que ninguém usa, é caro e desnecessário (o card relê todas ao abrir).
        root.carregar_contas_gh(false);

        // Estado gravado: o layout raiz entra agora; os das worktrees esperam o git responder
        // (o id da worktree só existe depois de `git worktree list`).
        let (estado, gravavel, aviso) = Estado::carregar();
        root.estado_gravavel = gravavel;
        if let Some(aviso) = aviso {
            crate::log_warn!("{aviso}");
        }

        // Presença de agente vale dentro do boot que a viu: com outro id, os pids gravados foram
        // reciclados pelo kernel e o sweep responderia por processos alheios (badge fantasma).
        let boot = boot_do_sistema();
        let mesmo_boot = boot.is_some() && estado.boot_id == boot;
        let mut estado = estado;
        if !mesmo_boot && let Some(raiz) = &mut estado.root {
            raiz.layout.limpar_agentes();
        }
        if let Some(raiz) = &estado.root {
            root.dispatch(
                Event::Restore(Restauracao {
                    worktree: None,
                    layout: raiz.layout.clone(),
                    foco: raiz.focused,
                }),
                cx,
            );
        }
        let mut restauracao = estado;
        restauracao.root = None;
        // Layout de worktree que só aparece depois do git volta precisa passar pelo mesmo crivo:
        // um registro sem `pid` restaurado seria badge fantasma para sempre.
        for gravado in restauracao.worktrees.values_mut() {
            if !mesmo_boot {
                gravado.layout.limpar_agentes();
            }
            gravado.layout.sanear_agentes();
        }
        root.restauracao = Some(restauracao);

        // `ARAPUA_REPO` (atalho de dev) e `routes.json` (repositórios da última sessão).
        let (rotas, aviso_rotas) = Rotas::carregar();
        if let Some(aviso) = aviso_rotas {
            crate::log_warn!("{aviso}");
        }
        let mut caminhos = repositories_from_env();
        // Aberto por `ARAPUA_REPO` entra aberto, como o do `+`: o colapso lembrado vale para os
        // repositórios que a sidebar reabre do arquivo.
        let mut abertos = caminhos.clone();
        abertos.extend(rotas.expanded);
        for caminho in rotas.local {
            if !caminhos.contains(&caminho) {
                caminhos.push(caminho);
            }
        }

        for path in caminhos {
            if !path.exists() {
                crate::log_warn!("repositório sumiu do disco: {}", path.display());
                continue;
            }
            let kind = classify(&path);
            crate::log_info!("abrindo repositório {}", path.display());
            root.dispatch(Event::OpenRepository { path, kind }, cx);
        }
        // Padrão é colapsado: só os caminhos lembrados abrem. Caminho que sumiu do disco não casa
        // com repositório nenhum e é descartado aqui, sem aviso.
        root.dispatch(Event::RestoreCollapsed { open: abertos }, cx);
        if !root.state.repositories.is_empty() {
            // A gravação de boot sai com o colapso já aplicado: `OpenRepository` grava na hora e,
            // sem esta, o arquivo ficaria com o "tudo aberto" do começo do laço.
            root.salvar_rotas();
        }

        // O boot já carregou todos os repositórios: agora dá para saber quais layouts do disco não
        // pertencem a ninguém e quais abas ocultas continuam acompanhando a sessão. Fica aqui (e
        // não no fim de cada restauração) porque uma worktree que sumiu não pode impedir isto.
        root.concluir_restauracao();

        // Preview de UI: abre o diálogo de apagar na primeira worktree (`nova` abre o de criar
        // worktree, com a lista de bases).
        match std::env::var("ARAPUA_UI_DEMO_DIALOG").as_deref() {
            Ok("nova") => {
                if let Some(repo) = root
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.kind == RepoKind::Git)
                    .map(|repo| repo.id)
                {
                    root.create_worktree(repo, cx);
                }
            }
            Ok(_) => {
                if let Some(id) = root
                    .state
                    .repositories
                    .iter()
                    .flat_map(|repo| repo.worktrees.iter())
                    .map(|worktree| worktree.id)
                    .next()
                {
                    root.ask_delete(id, cx);
                }
            }
            Err(_) => {}
        }

        // Depuração: abre terminal em toda aba (inclusive oculta) para ver a hibernação agir sem
        // precisar usar o teclado.
        if std::env::var_os("ARAPUA_UI_DEMO_HIBERNATE").is_some() {
            let abas: Vec<TabId> = std::iter::once(&root.state.layout)
                .chain(root.state.layouts.values())
                .flat_map(|layout| layout.tabs_ids())
                .collect();
            for aba in abas {
                root.terminal_for(aba);
            }
        }

        // Medição: arrasta o divisor de um split sozinho (16 ms por passo), para medir o quadro
        // de um redimensionamento sem depender de mouse.
        if std::env::var_os("ARAPUA_UI_DEMO_RESIZE").is_some()
            && let Some(pane) = root.state.layout.panes().first().map(|pane| pane.id)
        {
            root.dispatch(Event::SplitPane(pane, Axis::Horizontal), cx);
            cx.spawn(async move |this: WeakEntity<Root>, cx| {
                let mut passo = 0_i32;
                loop {
                    // 8 ms: mesmo passo do laço que lê as PTYs, para o próprio gerador não virar
                    // o teto da taxa de quadros (a tela roda a 60–75 Hz).
                    cx.background_executor()
                        .timer(Duration::from_millis(8))
                        .await;

                    let delta = if (passo / 80) % 2 == 0 { 0.006 } else { -0.006 };
                    passo += 1;

                    let alive = this
                        .update(cx, |root, cx| {
                            // Marca como arrasto "andando": é o mesmo estado de um divisor sob
                            // o mouse, e é ele que segura o reflow.
                            root.drag_moved_at = Some(std::time::Instant::now());
                            root.dispatch(Event::AdjustSplit { pane, delta }, cx);
                            cx.notify();
                        })
                        .is_ok();

                    if !alive {
                        break;
                    }
                }
            })
            .detach();
        }

        // Preview: scripts de exemplo na worktree aberta (o menu e a seção `scripts` os mostram).
        if std::env::var_os("ARAPUA_UI_DEMO_SCRIPTS").is_some()
            && let Some(raiz) = root.raiz_do_repo_selecionado()
        {
            let caminho = persistence::scripts::caminho_do_repo(&raiz);
            if !caminho.exists() {
                persistence::arquivo::escrever(&caminho, &persistence::scripts::exemplo()).ok();
            }
            if let Some(repo) = root.repo_selecionado() {
                let eventos = root.run(Command::LoadScripts {
                    repository: repo,
                    raiz,
                });
                root.dispatch_many(eventos, cx);
            }
            // Preview: roda o script `run` sem teclado, para ver a aba e as variáveis.
            if std::env::var_os("ARAPUA_UI_DEMO_SCRIPT_ABERTA").is_some() {
                root.dispatch(Event::RunScript("run".to_owned()), cx);
            }
        }

        // Preview de UI: abre uma camada para inspeção por screenshot (`ARAPUA_UI_DEMO_OVERLAY`).
        match std::env::var("ARAPUA_UI_DEMO_OVERLAY").as_deref() {
            Ok("menu") => root.overlay = Some(Overlay::Menu),
            Ok("about") => root.overlay = Some(Overlay::About),
            Ok("settings") => root.open_settings(cx),
            Ok("dev") => {
                root.open_settings(cx);
                root.overlay = Some(Overlay::Settings {
                    section: Section::Dev,
                    editing_path: false,
                    capturing: None,
                });
            }
            Ok("scripts") => {
                root.overlay = Some(Overlay::Settings {
                    section: Section::Scripts,
                    editing_path: false,
                    capturing: None,
                })
            }
            Ok("shortcuts") => {
                root.open_settings(cx);
                root.overlay = Some(Overlay::Settings {
                    section: Section::Atalhos,
                    editing_path: false,
                    capturing: None,
                });
            }
            Ok("agentes") => {
                root.overlay = Some(Overlay::Settings {
                    section: Section::Agentes,
                    editing_path: false,
                    capturing: None,
                })
            }
            Ok("terminal") => {
                root.overlay = Some(Overlay::Settings {
                    section: Section::Terminal,
                    editing_path: false,
                    capturing: None,
                })
            }
            Ok("paleta") => {
                root.abrir_paleta(None, cx);
                let consulta =
                    std::env::var("ARAPUA_UI_DEMO_CONSULTA").unwrap_or_else(|_| "di".to_owned());
                if let Some(Overlay::Paleta {
                    consulta: texto, ..
                }) = &mut root.overlay
                {
                    texto.push_str(&consulta);
                }
            }
            Ok("inspetor") => {
                root.inspector = Some(Painel::Git);
                root.resumo_due = Some(Instant::now());
                root.carregar_resumo();
            }
            Ok("notificacoes") => root.inspector = Some(Painel::Notificacoes),
            Ok("comandos") => {
                if root.state.scripts.is_empty() {
                    root.abrir_novo_script(cx);
                } else {
                    root.pedido_menu_de_scripts = true;
                }
            }
            Ok("novo-comando") => root.abrir_novo_script(cx),
            // Preview do seletor de pasta (abre na pasta do projeto em foco).
            Ok("escolher") => root.pedido_abrir_repositorio = true,
            Ok("kit") => root.overlay = Some(Overlay::Kit),
            Ok("gerenciar") => root.abrir_gerenciador_de_scripts(EscopoDoModal::Repo, cx),
            Ok("gerenciar-globais") => root.abrir_gerenciador_global(cx),
            // Os cards precisam de uma worktree carregada: abrem quando o git responde.
            Ok("linha") => root.demo_card = Some("linha"),
            Ok("repo") => root.demo_card = Some("repo"),
            Ok("card-terminal") => root.demo_card = Some("card-terminal"),
            _ => {}
        }
        // As worktrees podem já ter carregado acima (o git responde no boot).
        root.abrir_card_de_demo();

        // Preview: abre a worktree no gerenciador configurado (`file_manager`), sem teclado.
        if std::env::var_os("ARAPUA_UI_DEMO_GERENCIADOR").is_some() {
            if root.settings.file_manager.is_none() {
                root.settings.file_manager = Some("spf".to_owned());
            }
            root.abrir_no_gerenciador(cx);
        }

        // Preview: três agentes (um de cada estado de atenção) e duas não lidas, para screenshot.
        if std::env::var_os("ARAPUA_UI_DEMO_AGENTES").is_some() {
            root.demo_agentes = true;
            root.semear_demo_de_agentes(cx);
        }

        // Lê o que os shells escreveram e redesenha quando muda algo.
        //
        // 8 ms: a espera do eco do shell entra direto na latência da digitação. O laço também é
        // quem agenda a pisca do cursor (530 ms), sem um segundo timer.
        cx.spawn(async move |this: WeakEntity<Root>, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(POLL_INTERVAL_MS))
                    .await;

                let alive = this
                    .update(cx, |root, cx| {
                        root.refresh_blink(cx);
                        root.refresh_idle(cx);
                        root.save_state_if_due();
                        root.save_sidebar_if_due();
                        root.save_inspector_width_if_due();
                        root.apply_pending_sizes();
                        root.publish_clipboard(cx);
                        root.refresh_logs(cx);
                        root.hibernate_if_due(cx);
                        let leu = root.drain_watchers(cx);
                        root.atender_controle(cx);
                        root.atender_sessoes_novas();
                        root.liberar_notificacoes(cx);
                        root.varrer_agentes(cx);
                        root.receber_contas_gh(cx);
                        root.atender_trabalhos(cx);
                        root.refresh_scripts();
                        root.refresh_branches(cx);
                        let resumo_mudou = root.refresh_inspetor();
                        root.atender_setup_pendente(cx);
                        if root.pump_terminals(cx) || leu || resumo_mudou {
                            cx.notify();
                        }
                    })
                    .is_ok();

                if !alive {
                    break;
                }
            }
        })
        .detach();

        root
    }

    /// Atualiza a média do tempo de quadro (mostrada na barra de status e na aba `dev`).
    ///
    /// O app só desenha quando algo muda, então pausas longas (idle) não entram na média: elas
    /// não dizem nada sobre o custo de um quadro.
    fn measure_frame(&mut self) {
        let agora = std::time::Instant::now();
        // Os tempos por etapa são lidos e zerados a cada quadro, inclusive nos rápidos.
        let prepaint =
            crate::ui::terminal_view::medida::tirar(&crate::ui::terminal_view::medida::PREPAINT_NS);
        let paint =
            crate::ui::terminal_view::medida::tirar(&crate::ui::terminal_view::medida::PAINT_NS);

        let Some(anterior) = self.last_frame.replace(agora) else {
            return;
        };

        let ms = agora.duration_since(anterior).as_secs_f32() * 1000.0;

        // Só quadro de uso conta: sem atividade recente o intervalo é espera, não desenho.
        let em_uso = self
            .last_activity
            .is_some_and(|quando| agora.duration_since(quando) < ACTIVITY_WINDOW);
        if !em_uso || ms > 100.0 {
            return;
        }
        self.frame_ms = if self.frame_ms == 0.0 {
            ms
        } else {
            self.frame_ms.mul_add(0.85, ms * 0.15)
        };

        // Acima de 16,7 ms já se perdeu o 60 Hz: fica no registro com a quebra por etapa, que é
        // o que aponta o gargalo. Uma linha por segundo no máximo, senão vira ruído.
        const LIMITE_MS: f32 = 16.7;
        let pode_registrar = self
            .last_slow_log
            .is_none_or(|ultimo| agora.duration_since(ultimo) >= Duration::from_millis(1000));

        // Medição sem screenshot: `ARAPUA_PROFILE` manda um `MEDIDA` por quadro no stderr, com a
        // quebra por etapa (intervalo, árvore, prepaint, texto, pump, resize — todos em ms). O
        // valor é o **mínimo** de ms para o quadro ser impresso: `0` imprime todos (é o que o
        // `tools/desempenho/quadro.sh` usa); sem número, o padrão é 5 (só o que passou do quadro).
        if let Some(valor) = std::env::var_os("ARAPUA_PROFILE") {
            let minimo = valor
                .to_str()
                .and_then(|texto| texto.parse::<f32>().ok())
                .unwrap_or(5.0);
            if ms > minimo {
                eprintln!(
                    "MEDIDA {ms:.2} {:.2} {prepaint:.2} {paint:.2} {:.2} {:.2}",
                    self.t_render, self.t_pump, self.t_resize
                );
            }
        }

        if ms > LIMITE_MS && pode_registrar {
            self.last_slow_log = Some(agora);
            crate::log_debug!(
                "quadro lento: {ms:.1} ms · árvore {:.1} · prepaint {prepaint:.1} · texto {paint:.1} · pump {:.1} · resize {:.1} ({} painel(is))",
                self.t_render,
                self.t_pump,
                self.t_resize,
                self.state.layout.panes().len()
            );
        }
    }

    /// Linhas do registro que o filtro atual deixa passar.
    fn logs_snapshot(&self) -> Vec<log::Entry> {
        log::entries(self.log_filter)
    }

    /// Quadros por segundo derivados do tempo de quadro médio.
    fn fps(&self) -> f32 {
        if self.frame_ms <= 0.0 {
            0.0
        } else {
            1000.0 / self.frame_ms
        }
    }

    /// Paleta em uso: escolha do usuário, com `sistema` seguindo a aparência da janela.
    fn palette(&self) -> &'static Palette {
        match (self.settings.theme, self.appearance) {
            (ThemePref::Dark, _) => &Palette::DARK,
            (ThemePref::Light, _) => &Palette::LIGHT,
            (ThemePref::System, WindowAppearance::Light | WindowAppearance::VibrantLight) => {
                &Palette::LIGHT
            }
            (ThemePref::System, _) => &Palette::DARK,
        }
    }

    /// Grava as preferências; erro vira aviso na barra de status (nunca panic).
    fn save_settings(&mut self) {
        match self.settings.save() {
            Ok(()) => crate::log_info!("configuração salva"),
            Err(error) => {
                self.state.last_error =
                    Some(format!("não deu para salvar a configuração: {error}"));
                crate::log_error!("falha ao salvar a configuração: {error}");
            }
        }
    }

    /// Troca a fase da pisca do cursor e pede um quadro quando ela vira.
    fn refresh_blink(&mut self, cx: &mut Context<Self>) {
        let blink_on = (self.blink_start.elapsed().as_millis() / u128::from(BLINK_INTERVAL_MS))
            .is_multiple_of(2);

        if blink_on != self.blink_on {
            self.blink_on = blink_on;
            // Campo de texto aberto (modal, paleta, Ajustes) também pisca o cursor.
            if !self.terminals.is_empty() || self.campo_de_texto_aberto() {
                cx.notify();
            }
        }
    }

    /// Há um campo de texto com foco (o cursor dele pisca junto do terminal).
    fn campo_de_texto_aberto(&self) -> bool {
        self.editing_manager
            || matches!(
                self.overlay,
                Some(Overlay::Paleta { .. })
                    | Some(Overlay::NovoScript { .. })
                    | Some(Overlay::GerenciarScripts { form: Some(_), .. })
                    | Some(Overlay::Settings {
                        editing_path: true,
                        ..
                    })
            )
    }

    /// Atualiza o rótulo de ocioso da barra de status (sem redesenhar à toa).
    fn refresh_idle(&mut self, cx: &mut Context<Self>) {
        if !self.settings.show_fps {
            return;
        }

        let ocioso = !self
            .last_activity
            .is_some_and(|quando| quando.elapsed() < ACTIVITY_WINDOW);
        if ocioso != self.idle {
            self.idle = ocioso;
            cx.notify();
        }
    }

    /// Redesenha a aba `dev` quando o registro ganha linha (e rola até o fim).
    fn refresh_logs(&mut self, cx: &mut Context<Self>) {
        let versao = log::version();
        if versao == self.log_version {
            return;
        }
        self.log_version = versao;

        if matches!(
            self.overlay,
            Some(Overlay::Settings {
                section: Section::Dev,
                ..
            })
        ) {
            // Acompanha o fim da lista: é o `tail -f` que se espera de um registro.
            self.log_scroll
                .scroll_to_item(0, gpui::ScrollStrategy::Bottom);
            cx.notify();
        }
    }

    /// Consome a saída das PTYs; devolve `true` se alguma tela mudou.
    /// Leva para o clipboard do sistema o que os apps escreveram via OSC 52.
    fn publish_clipboard(&mut self, cx: &mut Context<Self>) {
        let textos: Vec<String> = self
            .terminals
            .values_mut()
            .filter_map(|terminal| terminal.take_clipboard())
            .collect();
        for texto in textos {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(texto));
        }
    }

    fn pump_terminals(&mut self, cx: &mut Context<Self>) -> bool {
        let inicio = std::time::Instant::now();
        let mut eventos = Vec::new();
        let mut mudaram = Vec::new();
        for (tab, terminal) in &mut self.terminals {
            if terminal.pump() {
                mudaram.push(*tab);
            }
            eventos.extend(
                terminal
                    .take_eventos()
                    .into_iter()
                    .map(|evento| (*tab, evento)),
            );
        }
        self.t_pump = inicio.elapsed().as_secs_f32() * 1000.0;

        // Todas as abas são drenadas (a oculta precisa do estado dela), mas só a saída de uma aba
        // à vista redesenha: aba oculta compilando repintava a janela 125 vezes por segundo sem
        // nada mudar na tela.
        let visivel = !mudaram.is_empty()
            && self
                .state
                .layout
                .panes()
                .iter()
                .filter_map(|pane| pane.selected)
                .any(|selecionada| mudaram.contains(&selecionada.get()));

        // Saída de PTY é uso: é o que faz TUI (btop, pi) animar.
        if visivel {
            self.last_activity = Some(std::time::Instant::now());
        }

        for (tab, evento) in eventos {
            self.sinal(TabId::from_raw(tab), evento, cx);
        }

        visivel
    }

    /// Traduz o que o scanner viu num `Event` — o mesmo caminho para aba viva e aba dormente.
    fn sinal(&mut self, tab: TabId, evento: sessions::Evento, cx: &mut Context<Self>) {
        let agora = Instant::now();

        match evento {
            sessions::Evento::Titulo(titulo) => {
                self.dispatch(Event::SetTabTitle { tab, title: titulo }, cx);
            }
            sessions::Evento::Diretorio(caminho) => {
                self.dispatch(Event::DiretorioDaAba { tab, caminho }, cx);
            }
            sessions::Evento::Sino => {
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::Notificar {
                        tab,
                        titulo: "terminal apitou".to_owned(),
                        corpo: String::new(),
                        fonte: Fonte::Sino,
                        silenciar,
                        agora,
                    },
                    cx,
                );
            }
            sessions::Evento::Notificacao(texto) => {
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::Osc9 {
                        tab,
                        texto,
                        silenciar,
                        agora,
                    },
                    cx,
                );
            }
            sessions::Evento::Presenca(corpo) => {
                let Some(sinal) = agente::interpretar_3008(&corpo) else {
                    return;
                };

                match sinal {
                    Sinal::Notificacao {
                        agente,
                        titulo,
                        corpo,
                    } => {
                        if !self.settings.rich_agent_notifications {
                            return;
                        }
                        let silenciar = self.silenciar(tab);
                        self.dispatch(
                            Event::NotificacaoRica {
                                tab,
                                agente,
                                titulo,
                                corpo,
                                silenciar,
                                agora,
                            },
                            cx,
                        );
                    }
                    Sinal::Presenca {
                        agente,
                        evento,
                        pid,
                        fim,
                        retomar,
                    } => {
                        let silenciar = self.silenciar(tab);
                        self.dispatch(
                            Event::PresencaDeAgente {
                                tab,
                                agente,
                                evento,
                                pid,
                                fim,
                                retomar,
                                silenciar,
                                agora,
                            },
                            cx,
                        );
                    }
                }
            }
            sessions::Evento::Status(corpo) => {
                let Some(status) = agente::interpretar_7501(&corpo) else {
                    return;
                };
                let silenciar = self.silenciar(tab);
                self.dispatch(
                    Event::StatusDePrograma {
                        tab,
                        status,
                        silenciar,
                    },
                    cx,
                );
            }
            sessions::Evento::FimDeComando(_) => {
                self.dispatch(Event::AvisoDeComando { tab }, cx);
            }
        }
    }

    /// A notificação desta superfície deve ficar calada? (FR-033)
    fn silenciar(&self, tab: TabId) -> bool {
        if !self.settings.in_app_notifications {
            return true;
        }

        self.settings.mute_notifications_for_active_surface && self.superficie_ativa(tab)
    }

    /// A superfície está focada, visível e o app está na frente (sem camada modal por cima).
    ///
    /// O foco da janela conta: com o app atrás de outro programa ninguém está olhando a aba, e
    /// silenciar ali era perder a notificação justo do caso "terminou enquanto eu lia outra coisa".
    fn superficie_ativa(&self, tab: TabId) -> bool {
        self.janela_ativa && self.overlay.is_none() && self.focused_tab() == Some(tab)
    }

    /// Libera as notificações seguradas que terminaram de esperar o notify rico.
    fn liberar_notificacoes(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self
            .state
            .notificacoes
            .proximo_vencimento()
            .is_some_and(|vence| vence <= agora)
        {
            // A superfície pode ter entrado na tela durante a espera: o que venceu para ela não
            // vira notificação (FR-033).
            let silenciada = self.focused_tab().filter(|tab| self.silenciar(*tab));
            self.dispatch(Event::LiberarPendentes { agora, silenciada }, cx);
        }
    }

    /// Sweep de liveness: no boot numa thread (FR-030), depois a cada [`LIVENESS_TICK`].
    fn varrer_agentes(&mut self, cx: &mut Context<Self>) {
        // O que a thread do boot devolveu entra aqui, no laço de 8 ms.
        if let Some(varredura) = &self.varredura
            && let Ok((vivos, perguntados)) = varredura.try_recv()
        {
            self.varredura = None;
            self.dispatch(Event::AgentesVivos { vivos, perguntados }, cx);
            return;
        }

        let agora = Instant::now();
        let primeira = self.ultima_varredura.is_none();
        if !primeira
            && self
                .ultima_varredura
                .is_some_and(|quando| agora.duration_since(quando) < LIVENESS_TICK)
        {
            return;
        }
        let pids = self.pids_de_agentes();
        // Sem pid não há o que verificar: a rodada não é consumida, tenta de novo no próximo quadro
        // (senão um badge restaurado ficaria 30 s na tela depois do boot).
        if pids.is_empty() || self.varredura.is_some() {
            return;
        }
        self.ultima_varredura = Some(agora);

        // No boot o `/proc` é lido fora da thread de UI; o tick seguinte são poucos `stat`.
        if primeira {
            let (envio, recepcao) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                // A resposta volta com a pergunta: agente que reportou um pid novo durante a
                // leitura não pode ser dado como morto (`agente::varrer`).
                let vivos = vivos_entre(&pids);
                envio.send((vivos, pids)).ok();
            });
            self.varredura = Some(recepcao);
            return;
        }

        self.dispatch(
            Event::AgentesVivos {
                vivos: vivos_entre(&pids),
                perguntados: pids,
            },
            cx,
        );
    }

    /// Todos os pids de agente conhecidos (ativos e guardados).
    fn pids_de_agentes(&self) -> Vec<u32> {
        let mut pids: Vec<u32> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.panes().into_iter().flat_map(|pane| pane.tabs.iter()))
            .flat_map(|tab| tab.agents.iter())
            .flat_map(|agente| agente.pids.iter().copied())
            .collect();
        pids.sort_unstable();
        pids.dedup();
        pids
    }

    /// Três agentes e duas não lidas de mentira (screenshot sem agente real).
    fn semear_demo_de_agentes(&mut self, cx: &mut Context<Self>) {
        let Some(worktree) = self.state.selected_worktree else {
            return;
        };
        let Some(pane) = self.state.layout.panes().first().map(|pane| pane.id) else {
            return;
        };

        // Sem aba na tela não há onde pendurar o badge: abre uma.
        if self
            .state
            .layout
            .pane(pane)
            .and_then(|pane| pane.selected)
            .is_none()
        {
            self.dispatch(Event::NewTab(pane), cx);
        }

        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return;
        };
        let _ = worktree;

        let agora = Instant::now();
        // Trabalhando (azul), aguardando (amarelo) e concluído (verde); o erro só nasce de sinal
        // real e já tem teste de cor.
        for (id, estado) in [
            ("claude-code", Presenca::Trabalhando),
            ("codex", Presenca::Aguardando),
            ("pi", Presenca::Concluido),
        ] {
            self.dispatch(
                Event::PresencaDeAgente {
                    tab,
                    agente: id.to_owned(),
                    evento: match estado {
                        Presenca::Trabalhando => agente::EventoPresenca::Busy,
                        Presenca::Aguardando => agente::EventoPresenca::AwaitingInput,
                        Presenca::Concluido => agente::EventoPresenca::Done,
                        _ => agente::EventoPresenca::Error,
                    },
                    pid: None,
                    fim: false,
                    retomar: None,
                    silenciar: false,
                    agora,
                },
                cx,
            );
        }

        for (agente, corpo) in [
            ("pi", "arrumei o teste do parser"),
            ("claude-code", "3 testes quebrados"),
        ] {
            self.dispatch(
                Event::NotificacaoRica {
                    tab,
                    agente: agente.to_owned(),
                    titulo: String::new(),
                    corpo: corpo.to_owned(),
                    silenciar: false,
                    agora,
                },
                cx,
            );
        }

        self.notificacoes_popover = Some(worktree);
    }

    /// Atualiza o contexto da barra de título com a worktree selecionada.
    fn refresh_context(&mut self) {
        let Some(selected) = self.state.selected_worktree else {
            self.context = None;
            return;
        };

        let Some((repo, worktree)) = self.state.worktree_location(selected) else {
            self.context = None;
            return;
        };

        let branch = if repo.kind == RepoKind::Folder {
            "pasta".to_owned()
        } else {
            worktree.detail()
        };

        self.context = Some(WorktreeContext::new(&worktree.name, &branch));
    }

    /// Diretório de trabalho do terminal: o da worktree dona da aba (ou o padrão).
    fn worktree_directory(&self, tab: TabId) -> Option<std::path::PathBuf> {
        let Some(worktree) = self.worktree_da_aba(tab) else {
            return self.settings.default_path.clone();
        };
        let (_, worktree) = self.state.worktree_location(worktree)?;
        Some(worktree.path.clone())
    }

    /// A aba, em qualquer layout (a que está na tela ou a de outra worktree).
    fn aba(&self, tab: TabId) -> Option<&Tab> {
        std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(core_state::Layout::panes)
            .flat_map(|pane| &pane.tabs)
            .find(|aba| aba.id == tab)
    }

    /// Diretório em que a aba deve reabrir: o último `OSC 7` quando ele ainda existe, senão o da
    /// worktree.
    fn diretorio_da_aba(&self, tab: TabId) -> Option<std::path::PathBuf> {
        let da_aba = self
            .aba(tab)
            .and_then(|aba| aba.cwd.as_deref())
            .map(std::path::PathBuf::from)
            .filter(|caminho| caminho.is_dir());

        da_aba.or_else(|| self.worktree_directory(tab))
    }

    /// Argv que retoma o agente desta aba, quando ele foi reportado e a retomada está ligada.
    ///
    /// O comando vem do `state.json`, então é validado de novo aqui (`core_state::agente`: binário
    /// do próprio agente, allowlist, sem metacaractere): um arquivo editado à mão não escolhe o que
    /// roda no boot. Ele vira argv — nenhum shell interpreta nada.
    fn retomada_da_aba(&self, tab: TabId) -> Option<Vec<std::ffi::OsString>> {
        if !self.settings.resume_sessions {
            return None;
        }
        let retomada = self.aba(tab)?.retomada.as_ref()?;
        let argv = agente::retomada_argv(&retomada.agente, &retomada.comando);

        if argv.is_none() {
            crate::log_warn!(
                "retomada descartada para a aba {}: comando inválido",
                tab.get()
            );
        }

        argv.map(|argv| argv.into_iter().map(std::ffi::OsString::from).collect())
    }

    /// Terminal da aba, criando na primeira vez — no diretório da worktree selecionada.
    ///
    /// `None` quando a PTY não sobe: a falha vai para a barra de status em vez de derrubar o app.
    fn terminal_for(&mut self, tab: TabId) -> Option<&mut terminal::Terminal> {
        if !self.terminals.contains_key(&tab.get()) {
            // Acordar: o leitor passivo só sai depois de o novo cliente entrar; o `zmx` aceita
            // mais de um cliente e o que o agente escrever na troca não se perde.
            let watcher = self.watchers.remove(&tab.get());
            if watcher.is_some() {
                crate::log_info!(
                    "aba {} insistiu em ser desenhada: reatando sessão",
                    tab.get()
                );
            }
            self.tabs_vistas.insert(tab.get(), Instant::now());
            // O diretório do shell vale mais que a raiz da worktree: é onde a pessoa estava
            // quando a máquina caiu (`OSC 7`). Só quando ele ainda existe.
            let cwd = self.diretorio_da_aba(tab);
            let prefixo = self.sessao_para(tab);
            let ambiente = self.ambiente_da_aba(tab);
            let envs: Vec<(&str, &str)> = ambiente
                .iter()
                .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
                .collect();
            // O tamanho real já é conhecido quando o painel foi medido: nascer em 80×24 faria a
            // sessão refluir para 80 colunas no reattach, e quem não repinta ao `SIGWINCH`
            // (TUI que só imprime histórico, como o pi) ficaria com a tela cortada.
            let (cols, rows) = {
                let bounds = self.pane_bounds.borrow();
                tamanho_do_painel(&self.state, &bounds, self.cell, tab).unwrap_or((80, 24))
            };
            // O `zmx` só usa o argv na criação da sessão: se ela está viva, o comando é ignorado
            // e nada roda duas vezes. Sem shell: o agente é o processo da PTY.
            let retomada = self.retomada_da_aba(tab).unwrap_or_default();
            match terminal::Terminal::spawn_with(
                cols,
                rows,
                cwd.as_deref(),
                &prefixo,
                &envs,
                &retomada,
            ) {
                Ok(mut terminal) => {
                    // O emulador reporta estas cores ao OSC 10/11: é o que faz o app escolher o
                    // próprio tema (claro/escuro) em vez de assumir um terminal sem cor.
                    let palette = *self.palette();
                    terminal.set_colors(palette.terminal_fg, palette.terminal_bg);
                    terminal.set_palette(self.settings.terminal_theme);
                    crate::log_info!(
                        "terminal aberto em {}{}",
                        cwd.as_ref()
                            .map_or_else(|| "casa".to_owned(), |dir| dir.display().to_string()),
                        if prefixo.is_empty() {
                            String::new()
                        } else {
                            format!(" (sessão {})", sessions::nome(tab.get()))
                        }
                    );
                    self.terminals.insert(tab.get(), terminal);
                    drop(watcher);
                }
                Err(error) => {
                    if let Some(watcher) = watcher {
                        self.watchers.insert(tab.get(), watcher);
                    }
                    self.state.last_error = Some(format!("falha ao abrir o terminal: {error}"));
                    return None;
                }
            }
        }

        self.terminals.get_mut(&tab.get())
    }

    /// Hiberna as abas que ficaram ocultas tempo suficiente (FR-005).
    ///
    /// Hibernar = largar o renderizador e manter um leitor passivo: o shell continua no daemon,
    /// e título/sino continuam chegando.
    fn hibernate_if_due(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self
            .hibernate_check
            .is_some_and(|ultima| agora.duration_since(ultima) < HIBERNATE_TICK)
        {
            return;
        }
        self.hibernate_check = Some(agora);

        // Toda aba desenhada agora zera o relógio dela.
        for tab in self.tabs_desenhadas() {
            self.tabs_vistas.insert(tab, agora);
        }

        for tab in self.candidatas_a_hibernar(agora) {
            self.hibernar(tab, cx);
        }
    }

    /// Abas do layout ativo que estão na tela (a selecionada de cada painel).
    fn tabs_desenhadas(&self) -> Vec<u64> {
        self.state
            .layout
            .panes()
            .iter()
            .filter_map(|pane| pane.selected)
            .map(|tab| tab.get())
            .collect()
    }

    /// Abas com sessão viva, ocultas além do limite, de worktree que não está entre as recentes.
    fn candidatas_a_hibernar(&self, agora: Instant) -> Vec<u64> {
        let grupos: Vec<(Option<WorktreeId>, Vec<u64>)> = std::iter::once((
            self.state.selected_worktree,
            self.state.layout.tabs_ids().map(|tab| tab.get()).collect(),
        ))
        .chain(self.state.layouts.iter().map(|(worktree, layout)| {
            (
                Some(*worktree),
                layout.tabs_ids().map(|tab| tab.get()).collect(),
            )
        }))
        .collect();

        candidatas(
            agora,
            hibernate_after(),
            &self.tabs_desenhadas(),
            &self.terminals.keys().copied().collect::<Vec<_>>(),
            &self.tabs_vistas,
            &self.worktrees_recentes,
            &grupos,
        )
    }

    /// Leitores passivos das abas que o app restaurou mas não está desenhando.
    ///
    /// É o que faz o título de uma aba oculta mudar: a sessão ficou viva no daemon da execução
    /// anterior e o app só precisa escutá-la (`05` §2.3).
    fn abrir_watchers_ocultos(&mut self, vivas: &[String]) {
        let desenhadas = self.tabs_desenhadas();
        let ocultas: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| tab.get())
            .filter(|tab| {
                !desenhadas.contains(tab)
                    && !self.terminals.contains_key(tab)
                    && !self.watchers.contains_key(tab)
            })
            .collect();

        let mut abertos = 0;
        for tab in ocultas {
            if !vivas.contains(&sessions::nome(tab)) {
                continue;
            }

            if let Some(watcher) = sessions::Watcher::abrir(tab) {
                self.watchers.insert(tab, watcher);
                abertos += 1;
            }
        }

        if abertos > 0 {
            crate::log_info!("{abertos} aba(s) oculta(s) acompanhando a sessão");
        }
    }

    /// Larga o renderizador e passa a ler a sessão de fora.
    fn hibernar(&mut self, tab: u64, cx: &mut Context<Self>) {
        if !sessions_disponiveis() {
            // Sem daemon, hibernar mataria o shell: a aba fica viva e só não persiste.
            return;
        }

        if !self.terminals.contains_key(&tab) {
            return;
        }

        // O leitor passivo entra antes de o renderizador sair: o `zmx` aceita mais de um cliente,
        // então o que o agente escrever durante a troca ainda é visto.
        let watcher = sessions::Watcher::abrir(tab);
        if let Some(terminal) = self.terminals.remove(&tab) {
            drop(terminal);
        }
        match watcher {
            Some(watcher) => {
                crate::log_info!("aba {tab} hibernou (sessão viva, sem renderizador)");
                self.watchers.insert(tab, watcher);
            }
            None => crate::log_warn!("aba {tab} hibernou sem sessão para acompanhar"),
        }

        cx.notify();
    }

    /// Título, sino, presença e notificação das abas hibernadas — o mesmo caminho da aba viva.
    fn drain_watchers(&mut self, cx: &mut Context<Self>) -> bool {
        let mut eventos = Vec::new();
        let mut caidos = Vec::new();

        for (tab, watcher) in &self.watchers {
            loop {
                match watcher.eventos().try_recv() {
                    Ok(evento) => eventos.push((*tab, evento)),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    // A thread do leitor terminou (socket morto): a entrada sai do mapa, senão a
                    // aba fica presa num watcher que não lê mais nada.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        caidos.push(*tab);
                        break;
                    }
                }
            }
        }

        for tab in caidos {
            self.watchers.remove(&tab);
        }

        let leu = !eventos.is_empty();
        for (tab, evento) in eventos {
            self.sinal(TabId::from_raw(tab), evento, cx);
        }

        leu
    }

    /// Prefixo de argv que prende a aba numa sessão persistente, quando dá.
    ///
    /// Sem `zmx` (ou com o caminho do socket fora do limite) a aba abre normalmente e só não
    /// persiste — degradação avisada uma vez, não a cada aba (`05` §2.1).
    fn sessao_para(&mut self, tab: TabId) -> Vec<std::ffi::OsString> {
        if !sessions_disponiveis() {
            avisar_sem_sessao(self);
            return Vec::new();
        }

        if sessions::socket(tab.get()).is_none() {
            crate::log_warn!(
                "caminho de socket longo demais: a aba {} não persiste",
                tab.get()
            );
            return Vec::new();
        }

        sessions::args_attach(tab.get()).unwrap_or_default()
    }

    /// Derruba o shell das abas que não existem mais (senão ficam vivas para sempre).
    fn forget_closed_terminals(&mut self) {
        // Todas as abas de todos os layouts: as de worktree não selecionada continuam vivas (com
        // leitor passivo), então não podem ser confundidas com aba fechada.
        let live: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| tab.get())
            .collect();

        let fechadas: Vec<u64> = self
            .terminals
            .keys()
            .chain(self.watchers.keys())
            .filter(|id| !live.contains(id))
            .copied()
            .collect();

        if fechadas.is_empty() {
            return;
        }

        self.atlas_sujo = true;
        self.terminals.retain(|id, _| live.contains(id));
        // Watcher de aba fechada para de ler antes de qualquer kill (`05` §2.3, item 8).
        self.watchers.retain(|id, _| live.contains(id));

        // Mapa de aba fechada não serve para nada: sem esta poda, `tabs_vistas` (relógio da
        // hibernação) e os mapas de script cresciam com toda aba já fechada da sessão.
        self.tabs_vistas.retain(|id, _| live.contains(id));
        self.scripts_por_aba.retain(|id, _| live.contains(id));
        self.scripts_encerrados.retain(|id| live.contains(id));
        let panes: Vec<u64> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(core_state::Layout::panes)
            .map(|pane| pane.id.get())
            .collect();
        self.pane_bounds
            .borrow_mut()
            .retain(|pane, _| panes.contains(pane));

        for id in fechadas {
            crate::log_info!("terminal de aba fechada encerrado");
            // A sessão no daemon sobreviveria à aba: fechar a aba a encerra junto. Fora da thread
            // de UI porque `zmx kill` é processo externo (teto de 5 s) e isto roda a cada evento.
            if sessions_disponiveis() {
                std::thread::spawn(move || {
                    if let Err(erro) = sessions::matar(id) {
                        crate::log_warn!("sessão da aba {id} não pôde ser encerrada: {erro}");
                    }
                });
            }
        }
    }

    /// Move o divisor do split do painel focado.
    ///
    /// O eixo vem do próprio split (foi dividido ao lado → largura; abaixo → altura), então o
    /// mesmo par de teclas serve para os dois casos — é o que a pessoa espera ao dividir.
    fn resize_focused(&mut self, delta: f32, axis: Axis, cx: &mut Context<Self>) {
        let Some(pane) = self.focused_pane() else {
            return;
        };

        match self.state.layout.split_of_pane(pane) {
            Some((_, split_axis)) if split_axis == axis => {
                self.dispatch(Event::AdjustSplit { pane, delta }, cx);
            }
            _ => {}
        }
    }

    /// Zoom da fonte do terminal (Ctrl+= / Ctrl+-), gravado na configuração.
    fn zoom(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.settings.set_font_size(self.font_size + delta);
        self.font_size = self.settings.font_size;
        self.save_settings();
        cx.notify();
    }

    fn on_open_settings(&mut self, _: &OpenSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(cx);
    }

    fn on_copy_selection(&mut self, _: &CopySelection, _: &mut Window, cx: &mut Context<Self>) {
        self.copy_selection(cx);
    }

    fn on_paste_clipboard(&mut self, _: &PasteClipboard, _: &mut Window, cx: &mut Context<Self>) {
        self.paste_clipboard(cx);
    }

    fn on_zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.zoom(1.0, cx);
    }

    fn on_zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.zoom(-1.0, cx);
    }

    fn on_grow_width(&mut self, _: &GrowWidth, _: &mut Window, cx: &mut Context<Self>) {
        self.resize_focused(0.05, Axis::Horizontal, cx);
    }

    fn on_shrink_width(&mut self, _: &ShrinkWidth, _: &mut Window, cx: &mut Context<Self>) {
        self.resize_focused(-0.05, Axis::Horizontal, cx);
    }

    fn on_grow_height(&mut self, _: &GrowHeight, _: &mut Window, cx: &mut Context<Self>) {
        self.resize_focused(0.05, Axis::Vertical, cx);
    }

    fn on_shrink_height(&mut self, _: &ShrinkHeight, _: &mut Window, cx: &mut Context<Self>) {
        self.resize_focused(-0.05, Axis::Vertical, cx);
    }

    /// Arrasta o divisor: converte o movimento do mouse em variação de razão.
    fn on_mouse_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_activity = Some(std::time::Instant::now());

        // Arrasto do divisor do inspetor: ele está à direita, então arrastar para a esquerda
        // aumenta a largura.
        if let Some(last) = self.inspector_drag {
            let delta = f32::from(event.position.x - last);
            self.inspector_drag = Some(event.position.x);
            self.inspector_width = (self.inspector_width - delta)
                .clamp(theme::INSPECTOR_MIN_WIDTH, theme::INSPECTOR_MAX_WIDTH);
            cx.notify();
            return;
        }

        // Arrasto do divisor da sidebar.
        if let Some(last) = self.sidebar_drag {
            let delta = f32::from(event.position.x - last);
            self.sidebar_drag = Some(event.position.x);
            self.sidebar_width = (self.sidebar_width + delta)
                .clamp(theme::SIDEBAR_MIN_WIDTH, theme::SIDEBAR_MAX_WIDTH);
            cx.notify();
            return;
        }

        let Some((pane, axis, last)) = self.dragging else {
            return;
        };

        let bounds = window.bounds().size;
        let (delta_px, total) = match axis {
            Axis::Horizontal => (
                f32::from(event.position.x - last.x),
                f32::from(bounds.width),
            ),
            Axis::Vertical => (
                f32::from(event.position.y - last.y),
                f32::from(bounds.height),
            ),
        };

        self.dragging = Some((pane, axis, event.position));
        self.drag_moved_at = Some(std::time::Instant::now());

        if total <= 0.0 {
            return;
        }

        self.dispatch(
            Event::AdjustSplit {
                pane,
                delta: delta_px / total,
            },
            cx,
        );
    }

    fn on_mouse_up(&mut self, _: &gpui::MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.dragging.take().is_some() {
            // Soltou o divisor: o tamanho já parou de mudar, então o reflow pode ir agora.
            self.drag_moved_at = None;
            self.sizes_changed_at = Some(std::time::Instant::now() - RESIZE_SETTLE);
            cx.notify();
        }
        if self.sidebar_drag.take().is_some() {
            // Uma gravação por pixel arrastado seria I/O à toa: espera a mão parar.
            self.sidebar_save_due = Some(Instant::now() + SIDEBAR_SAVE_DELAY);
            cx.notify();
        }
        if self.inspector_drag.take().is_some() {
            self.inspector_save_due = Some(Instant::now() + SIDEBAR_SAVE_DELAY);
            cx.notify();
        }
    }

    /// Aplica um evento, executa os comandos de I/O que ele devolve e aplica o resultado.
    fn dispatch(&mut self, event: Event, cx: &mut Context<Self>) {
        self.last_activity = Some(std::time::Instant::now());

        if let Event::SelectWorktree(id) = event {
            self.worktrees_recentes.retain(|recente| *recente != id);
            self.worktrees_recentes.insert(0, id);
            self.worktrees_recentes.truncate(WORKTREES_VIVAS);
        }
        if matches!(event, Event::Restore(_)) {
            // Layout restaurado pode trazer pid de processo que já morreu: confere no próximo
            // tick em vez de esperar os 30 s do sweep periódico.
            self.ultima_varredura = None;
        }
        let erro_antes = self.state.last_error.clone();
        let mut pending = update(&mut self.state, event);

        while let Some(command) = pending.pop() {
            let follow_up = self.run(command);
            self.dispatch_many(follow_up, cx);
        }

        // Todo erro do estado vira linha no registro, sem precisar logar em cada `Err`.
        if let Some(erro) = &self.state.last_error
            && Some(erro) != erro_antes.as_ref()
        {
            crate::log_error!("{erro}");
        }

        self.restore_pending_layouts(cx);
        self.save_routes_if_changed();
        self.forget_closed_terminals();
        self.refresh_context();
        // Worktree que saiu (apagada, repositório removido) leva o popover junto: o cartão não
        // pode ficar apontando para uma linha que não está mais na sidebar.
        if let Some(worktree) = self.notificacoes_popover
            && self.state.worktree_location(worktree).is_none()
        {
            self.notificacoes_popover = None;
        }
        self.abrir_card_de_demo();
        cx.notify();
    }

    /// Abre o card de opções da demo (`ARAPUA_UI_DEMO_OVERLAY=linha|repo|card-terminal`) quando o
    /// git respondeu: antes disso não existe id de worktree para ancorar o card.
    fn abrir_card_de_demo(&mut self) {
        let Some(card) = self.demo_card else {
            return;
        };
        let Some(repo) = self
            .state
            .repositories
            .iter()
            .find(|repo| !repo.worktrees.is_empty())
        else {
            return;
        };

        self.demo_card = None;
        self.overlay = match card {
            "repo" => Some(Overlay::MenuDoRepo {
                repository: repo.id,
                top: 120.0,
            }),
            "card-terminal" => self.focused_pane().map(|pane| Overlay::MenuDoTerminal {
                pane,
                left: self.sidebar_width + 320.0,
                top: 160.0,
                pode_colar: true,
                // A demo mostra o item habilitado; no uso real quem decide é a seleção da aba.
                pode_copiar: true,
            }),
            _ => repo.worktrees.first().map(|worktree| Overlay::MenuDaLinha {
                worktree: worktree.id,
                top: 120.0,
            }),
        };
    }

    /// Aplica os layouts gravados cujas worktrees já apareceram no boot e seleciona a que estava
    /// ativa.
    ///
    /// O id da worktree só existe depois da resposta do git, então a restauração não pode ser
    /// síncrona com `Root::new`.
    fn restore_pending_layouts(&mut self, cx: &mut Context<Self>) {
        let Some(mut restauracao) = self.restauracao.take() else {
            return;
        };

        let mut pendentes = BTreeMap::new();
        for (caminho, gravado) in std::mem::take(&mut restauracao.worktrees) {
            match self.worktree_por_caminho(&caminho) {
                Some(worktree) => self.dispatch(
                    Event::Restore(Restauracao {
                        worktree: Some(worktree),
                        layout: gravado.layout,
                        foco: gravado.focused,
                    }),
                    cx,
                ),
                None => {
                    pendentes.insert(caminho, gravado);
                }
            }
        }
        restauracao.worktrees = pendentes;

        // A seleção só é consumida quando a worktree aparece: consumida antes, um repositório que
        // carrega depois do primeiro perderia a worktree que estava na tela.
        if let Some(caminho) = restauracao.selected_worktree.clone()
            && let Some(worktree) = self.worktree_por_caminho(&caminho)
        {
            restauracao.selected_worktree = None;
            self.dispatch(Event::SelectWorktree(worktree), cx);
        }

        if !restauracao.worktrees.is_empty() || restauracao.selected_worktree.is_some() {
            self.restauracao = Some(restauracao);
        }
    }

    /// Fecha a restauração do boot: o que sobrou de pending não vai voltar (a worktree não está no
    /// disco) e as sessões da execução anterior precisam ser reatadas ou encerradas.
    ///
    /// Antes isto morava dentro de [`Root::restore_pending_layouts`], e uma única worktree apagada
    /// por fora deixava a lista de pendentes para sempre: `zmx` cheio de sessões órfãs e nenhum
    /// leitor passivo nas abas ocultas.
    fn concluir_restauracao(&mut self) {
        if let Some(restauracao) = self.restauracao.take()
            && !restauracao.worktrees.is_empty()
        {
            crate::log_warn!(
                "{} layout(s) de worktree que não está mais no disco foram descartados",
                restauracao.worktrees.len()
            );
        }

        self.renovar_sessoes();
    }

    /// Reata as sessões da execução anterior e encerra as órfãs, fora da thread de UI.
    ///
    /// `zmx ls`/`kill` são processo externo com teto de 5 s cada: na thread de UI, um daemon
    /// travado segurava o boot com a janela em branco.
    fn renovar_sessoes(&mut self) {
        let vivas: Vec<String> = std::iter::once(&self.state.layout)
            .chain(self.state.layouts.values())
            .flat_map(|layout| layout.tabs_ids())
            .map(|tab| sessions::nome(tab.get()))
            .collect();

        let (envio, recepcao) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if !sessions::disponivel() {
                return;
            }
            let Ok(nomes) = sessions::nomes() else {
                return;
            };

            for nome in &nomes {
                if !nome.starts_with("app-") || vivas.contains(nome) {
                    continue;
                }

                match sessions::client::matar(nome) {
                    Ok(()) => crate::log_info!("sessão órfã encerrada: {nome}"),
                    Err(erro) => {
                        crate::log_warn!("sessão órfã {nome} não pôde ser encerrada: {erro}");
                    }
                }
            }

            envio.send(nomes).ok();
        });
        self.sessoes_vivas = Some(recepcao);
    }

    /// Abre o leitor passivo das abas ocultas cuja sessão continuou viva no daemon.
    fn atender_sessoes_novas(&mut self) {
        let Some(recepcao) = &self.sessoes_vivas else {
            return;
        };

        // Sem `zmx` (ou com o daemon se recusando) a thread sai sem mandar nada: aí o canal
        // desconecta e não há mais o que esperar.
        let nomes = match recepcao.try_recv() {
            Ok(nomes) => nomes,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.sessoes_vivas = None;
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
        };

        self.sessoes_vivas = None;
        self.abrir_watchers_ocultos(&nomes);
    }

    /// Id da worktree pelo caminho do diretório de trabalho.
    fn worktree_por_caminho(&self, caminho: &Path) -> Option<WorktreeId> {
        self.state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == caminho)
            .map(|worktree| worktree.id)
    }

    /// `routes.json` acompanha a lista de repositórios abertos.
    fn save_routes_if_changed(&mut self) {
        let atuais = caminhos_dos_repositorios(&self.state);
        if atuais == self.routes_saved {
            return;
        }

        self.routes_saved = atuais;
        self.salvar_rotas();
    }

    /// Grava `routes.json`: a lista de repositórios e o conjunto que estava descolapsado (conjunto
    /// dos abertos e não dos colapsados, que cresceria com repositório fechado; ausente = tudo
    /// colapsado, que é o padrão).
    fn salvar_rotas(&mut self) {
        let expanded = repositorios_abertos(&self.state);
        self.expanded_saved = expanded.clone();
        let rotas = Rotas {
            local: caminhos_dos_repositorios(&self.state),
            expanded,
        };
        if let Err(erro) = rotas.salvar() {
            crate::log_warn!("repositórios não puderam ser gravados: {erro}");
        }
    }

    /// Marca o layout como sujo e agenda a gravação (debounce com teto).
    fn request_save(&mut self) {
        let agora = Instant::now();
        if !self.pending_save {
            self.save_requested_at = Some(agora);
        }

        self.save_due = Some(proxima_gravacao(
            agora,
            self.save_requested_at.unwrap_or(agora),
        ));
        self.pending_save = true;
    }

    /// Grava a largura arrastada da sidebar e o colapso lembrado quando o debounce vence.
    fn save_sidebar_if_due(&mut self) {
        let Some(vence) = self.sidebar_save_due else {
            return;
        };

        if Instant::now() < vence {
            return;
        }

        self.sidebar_save_due = None;
        self.save_sidebar_width();
        if repositorios_abertos(&self.state) != self.expanded_saved {
            self.salvar_rotas();
        }
    }

    /// Grava a largura arrastada do inspetor quando o debounce vence.
    fn save_inspector_width_if_due(&mut self) {
        let Some(vence) = self.inspector_save_due else {
            return;
        };

        if Instant::now() < vence {
            return;
        }

        self.inspector_save_due = None;
        self.save_inspector_width();
    }

    /// Grava a largura do inspetor se ela mudou desde a última gravação.
    fn save_inspector_width(&mut self) {
        if (self.settings.inspector_width - self.inspector_width).abs() < f32::EPSILON {
            return;
        }

        self.settings.set_inspector_width(self.inspector_width);
        self.save_settings();
    }

    /// Grava a largura da sidebar se ela mudou desde a última gravação.
    fn save_sidebar_width(&mut self) {
        if self.settings.sidebar_width == self.sidebar_width {
            return;
        }

        self.settings.set_sidebar_width(self.sidebar_width);
        self.save_settings();
    }

    fn save_state_if_due(&mut self) {
        if !self.estado_gravavel || !self.pending_save {
            return;
        }

        let agora = Instant::now();
        let vence = self.save_due.unwrap_or(agora);
        let limite = self
            .save_requested_at
            .map(|pedido| pedido + SAVE_MAX_DELAY)
            .unwrap_or(vence);

        if agora < vence && agora < limite {
            return;
        }

        self.pending_save = false;
        self.save_due = None;
        self.save_requested_at = None;

        match self.snapshot_estado().salvar() {
            Ok(()) => crate::log_debug!("estado gravado"),
            Err(erro) => crate::log_warn!("estado não pôde ser gravado: {erro}"),
        }
    }

    /// O que vai para o `state.json` agora: layouts por worktree, foco e a worktree ativa.
    fn snapshot_estado(&self) -> Estado {
        let mut estado = Estado {
            boot_id: boot_do_sistema(),
            ..Estado::default()
        };
        // Layouts gravados de worktrees que ainda não apareceram no boot não podem ser perdidos
        // por uma gravação intermediária: eles entram e o estado atual sobrescreve os que conhece.
        let mut worktrees = self
            .restauracao
            .as_ref()
            .map(|restauracao| restauracao.worktrees.clone())
            .unwrap_or_default();

        match self.state.selected_worktree.and_then(|id| {
            self.state
                .worktree_location(id)
                .map(|(_, worktree)| worktree.path.clone())
        }) {
            Some(caminho) => {
                worktrees.insert(
                    caminho.clone(),
                    Gravado {
                        layout: self.state.layout.clone(),
                        focused: self.state.focused,
                    },
                );
                estado.selected_worktree = Some(caminho);
            }
            None => {
                estado.root = Some(Gravado {
                    layout: self.state.layout.clone(),
                    focused: self.state.focused,
                });
            }
        }

        for (id, layout) in &self.state.layouts {
            if Some(*id) == self.state.selected_worktree {
                continue;
            }
            let Some((_, worktree)) = self.state.worktree_location(*id) else {
                continue;
            };
            worktrees.insert(
                worktree.path.clone(),
                Gravado {
                    layout: layout.clone(),
                    focused: None,
                },
            );
        }

        estado.worktrees = worktrees;

        // Agente de mentira não vira badge fantasma no próximo boot.
        if self.demo_agentes {
            for gravado in estado.worktrees.values_mut() {
                gravado.layout.limpar_agentes();
            }
            if let Some(raiz) = &mut estado.root {
                raiz.layout.limpar_agentes();
            }
        }

        estado
    }

    /// Executa um comando. Hoje é aqui que o I/O mora; quando os clients entrarem, cada `Command`
    /// vira uma chamada a um client injetável.
    fn run(&mut self, command: Command) -> Vec<Event> {
        match command {
            Command::CreateWorktree {
                repository,
                root,
                branch,
                path,
                base,
            } => {
                // `git worktree add` dispara hooks e copia/metadata do repo: em worktree grande
                // passa de um quadro com folga, então sai da thread de UI e o diálogo mostra o
                // spinner até o resultado voltar pelo laço de 8 ms.
                let (tx, rx) = std::sync::mpsc::channel();
                let (root_thread, path_thread) = (root, path.clone());
                let (branch_thread, base_thread) = (branch.clone(), base);
                std::thread::spawn(move || {
                    if let Some(parent) = path_thread.parent() {
                        std::fs::create_dir_all(parent).ok();
                    }
                    let resultado = git_repo::create_worktree(
                        &root_thread,
                        &path_thread,
                        &branch_thread,
                        &base_thread,
                    )
                    .map_err(|error| error.to_string());
                    tx.send(resultado).ok();
                });
                self.trabalhos.push(Trabalho::CriarWorktree {
                    repository,
                    branch,
                    path,
                    rx,
                });
                Vec::new()
            }
            Command::SaveState => {
                self.request_save();
                Vec::new()
            }
            Command::LoadScripts { repository, raiz } => {
                let do_repo = persistence::scripts::carregar(&raiz);
                let globais = persistence::scripts::carregar_globais();

                if let Some(problema) = do_repo
                    .as_ref()
                    .and_then(|lido| lido.problema.clone())
                    .or_else(|| globais.as_ref().and_then(|lido| lido.problema.clone()))
                {
                    self.state.last_error = Some(format!("scripts: {problema}"));
                }

                let repo = do_repo.map(|lido| lido.scripts).unwrap_or_default();
                let globais = globais.map(|lido| lido.scripts).unwrap_or_default();

                vec![Event::ScriptsLoaded {
                    repository,
                    scripts: core_state::script::efetivos(&repo, &globais),
                }]
            }
            Command::SaveRecencia => {
                if let Err(erro) = persistence::recencia::salvar(&self.recencia) {
                    crate::log_warn!("recência não foi gravada: {erro}");
                }
                Vec::new()
            }
            Command::RunScript {
                tab,
                script,
                escopo,
            } => {
                if let Err(erro) = self.abrir_script(tab, &script, escopo) {
                    self.state.last_error = Some(format!("script não abriu: {erro}"));
                }
                Vec::new()
            }
            Command::RemoveWorktree { root, path, branch } => {
                // Apagar uma worktree grande (milhares de arquivos) leva segundos: na thread de UI
                // congelava a janela sem feedback. O trabalho roda fora e o diálogo segue aberto
                // com o botão em "Apagando…" até o resultado voltar.
                let id = self.worktree_por_caminho(&path);
                let nome = path
                    .file_name()
                    .and_then(|nome| nome.to_str())
                    .unwrap_or("worktree")
                    .to_owned();
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let resultado = git_repo::remove_worktree(&root, &path, branch.as_deref())
                        .map_err(|error| error.to_string());
                    tx.send(resultado).ok();
                });
                self.trabalhos
                    .push(Trabalho::ApagarWorktree { id, nome, rx });
                Vec::new()
            }
            Command::LoadWorktrees { repository, path } => {
                let kind = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.id == repository)
                    .map(|repo| repo.kind);

                let entries: Vec<WorktreeEntry> = match kind {
                    // Pasta comum ganha uma worktree sintética (`01` §2.2).
                    Some(RepoKind::Folder) => vec![WorktreeEntry {
                        name: core_state::Repository::name_from_path(&path),
                        path: path.clone(),
                        branch: None,
                        is_main: true,
                    }],
                    // Falha do git **não** vira lista vazia: `WorktreesLoaded` sem entrada é o
                    // mesmo que "apagaram todas as worktrees" e descartaria os layouts (e as
                    // sessões) do repositório inteiro. Sem evento, as abas que estão na tela ficam.
                    _ => match git_repo::worktrees(&path) {
                        Ok(lista) => lista
                            .into_iter()
                            .map(|worktree| WorktreeEntry {
                                name: worktree.name(),
                                path: worktree.path,
                                branch: worktree.branch,
                                is_main: worktree.is_main,
                            })
                            .collect(),
                        Err(erro) => {
                            self.state.last_error = Some(format!(
                                "não deu para ler as worktrees de {}: {erro}",
                                path.display()
                            ));
                            return Vec::new();
                        }
                    },
                };

                vec![Event::WorktreesLoaded {
                    repository,
                    entries,
                }]
            }
        }
    }

    /// Sobe a PTY de um script e a registra no mapa de scripts em execução.
    fn abrir_script(
        &mut self,
        tab: TabId,
        script: &core_state::Script,
        escopo: core_state::Escopo,
    ) -> Result<(), String> {
        let cwd = self.worktree_directory(tab);
        let mut ambiente = self.ambiente_da_aba(tab);
        ambiente.push(("ARAPUA_SCRIPT_ID".to_owned(), script.id.clone()));
        ambiente.push((
            "ARAPUA_SCRIPT_KIND".to_owned(),
            script.tipo.nome().to_owned(),
        ));
        ambiente.push(("ARAPUA_SCRIPT_SCOPE".to_owned(), escopo.nome().to_owned()));
        ambiente.push(("ARAPUA_SCRIPT_NAME".to_owned(), script.nome.clone()));

        let envs: Vec<(&str, &str)> = ambiente
            .iter()
            .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
            .collect();

        let mut terminal =
            terminal::Terminal::spawn_comando(80, 24, cwd.as_deref(), &script.comando, &envs)
                .map_err(|erro| erro.to_string())?;

        let palette = *self.palette();
        terminal.set_colors(palette.terminal_fg, palette.terminal_bg);
        terminal.set_palette(self.settings.terminal_theme);
        self.terminals.insert(tab.get(), terminal);
        self.scripts_por_aba.insert(tab.get(), script.clone());

        Ok(())
    }

    fn dispatch_many(&mut self, events: Vec<Event>, cx: &mut Context<Self>) {
        for event in events {
            self.dispatch(event, cx);
        }
    }

    fn focused_pane(&self) -> Option<core_state::PaneId> {
        self.state.focused
    }

    /// Teclas digitadas vão para o terminal da aba focada.
    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.last_activity = Some(std::time::Instant::now());
        if self.overlay.is_some() {
            self.overlay_key(&event.keystroke, cx);
            return;
        }

        // O popover de notificações é um cartão aberto pela marca da linha: `Esc` fecha como
        // qualquer outro card (ele não é `overlay`, então não passa pelo `overlay_key`).
        if self.notificacoes_popover.is_some() && event.keystroke.key == "escape" {
            self.notificacoes_popover = None;
            cx.notify();
            return;
        }

        // Chord que é atalho do app não vaza para o shell: o keymap já despachou a ação.
        let keystroke = &event.keystroke;
        if keymap::resolve(keystroke, &self.settings.shortcuts).is_some() {
            return;
        }

        // Copiar/colar do terminal. O backend não reporta Shift, então aceitamos também Ctrl+C
        // quando há seleção (sem seleção, Ctrl+C continua indo para o shell como SIGINT).
        if keystroke.modifiers.control {
            match keystroke.key.as_str() {
                "c" if keystroke.modifiers.shift || self.has_selection() => {
                    self.copy_selection(cx);
                    return;
                }
                "v" if keystroke.modifiers.shift => {
                    self.paste_clipboard(cx);
                    return;
                }
                _ => {}
            }
        }

        let Some(tab) = self.focused_tab() else {
            return;
        };

        let chord = chord_of(&event.keystroke);
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };

        if terminal.key(&chord) {
            // Terminal nativo: digitar sempre traz a viewport para o fim.
            terminal.scroll_to_bottom();
            cx.notify();
        }
    }

    /// Trata uma tecla enquanto uma camada modal está aberta.
    /// Teclado do formulário dentro do gerenciador (Esc volta para a lista).
    fn gerenciar_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form,
            voltar_as_settings,
        }) = self.overlay.clone()
        else {
            return;
        };
        let Some(mut atual) = form else {
            return;
        };

        let reabrir = |form: Option<FormDoScript>| Overlay::GerenciarScripts {
            escopo,
            itens: itens.clone(),
            form,
            voltar_as_settings,
        };

        match keystroke.key.as_str() {
            "escape" => {
                self.overlay = Some(reabrir(None));
                cx.notify();
            }
            "enter" => self.form_do_gerenciador(
                ScriptDialogAction::Salvar,
                escopo,
                itens,
                Some(atual),
                voltar_as_settings,
                cx,
            ),
            "tab" => {
                atual.campo = match atual.campo {
                    CampoDoScript::Nome => CampoDoScript::Comando,
                    CampoDoScript::Comando => CampoDoScript::Nome,
                };
                self.caret = usize::MAX;
                self.overlay = Some(reabrir(Some(atual)));
                cx.notify();
            }
            "left" | "right" | "home" | "end" | "backspace" => {
                let campo = match atual.campo {
                    CampoDoScript::Nome => &mut atual.nome,
                    CampoDoScript::Comando => &mut atual.comando,
                };
                match keystroke.key.as_str() {
                    "left" => texto::recuar(campo, &mut self.caret),
                    "right" => texto::avancar(campo, &mut self.caret),
                    "home" => self.caret = 0,
                    "end" => self.caret = usize::MAX,
                    _ => texto::apagar(campo, &mut self.caret),
                }
                self.overlay = Some(reabrir(Some(atual)));
                cx.notify();
            }
            _ => {
                let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                if let Some(entrada) = entrada {
                    let campo = match atual.campo {
                        CampoDoScript::Nome => &mut atual.nome,
                        CampoDoScript::Comando => &mut atual.comando,
                    };
                    texto::inserir(campo, &mut self.caret, &entrada);
                    self.overlay = Some(reabrir(Some(atual)));
                    cx.notify();
                }
            }
        }
    }

    /// Teclado do modal de adicionar comando: Tab troca de campo, ↵ salva, Esc fecha, o resto
    /// digita no campo com foco (o mesmo `typed_char` do diálogo de worktree nova).
    fn script_dialog_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        match keystroke.key.as_str() {
            "escape" => {
                self.overlay = None;
                cx.notify();
            }
            "enter" => self.on_script_dialog_action(ScriptDialogAction::Salvar, cx),
            "tab" => {
                let proximo = match self.overlay.clone() {
                    Some(Overlay::NovoScript {
                        campo: CampoDoScript::Nome,
                        ..
                    }) => CampoDoScript::Comando,
                    _ => CampoDoScript::Nome,
                };
                self.on_script_dialog_action(ScriptDialogAction::Campo(proximo), cx);
            }
            "backspace" => {
                if let Some(Overlay::NovoScript {
                    campo,
                    nome,
                    comando,
                    ..
                }) = &mut self.overlay
                {
                    match campo {
                        CampoDoScript::Nome => {
                            nome.pop();
                        }
                        CampoDoScript::Comando => {
                            comando.pop();
                        }
                    }
                }
                cx.notify();
            }
            _ => {
                if let Some(typed) = typed_char(keystroke)
                    && let Some(Overlay::NovoScript {
                        campo,
                        nome,
                        comando,
                        ..
                    }) = &mut self.overlay
                {
                    match campo {
                        CampoDoScript::Nome => nome.push_str(&typed),
                        CampoDoScript::Comando => comando.push_str(&typed),
                    }
                    cx.notify();
                }
            }
        }
    }

    /// Teclado da palette: ↑/↓ pulam item desabilitado, ↵ executa, Esc fecha, o resto edita a
    /// consulta (`02` §5).
    fn paleta_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(Overlay::Paleta {
            consulta,
            selecao,
            categoria,
        }) = self.overlay.clone()
        else {
            return;
        };

        let visiveis = self.paleta_visiveis(&consulta, categoria);
        let itens = self.itens_da_paleta();
        let habilitado = |indice: usize| {
            visiveis
                .get(indice)
                .is_some_and(|indice| itens[*indice].item.habilitada)
        };

        match keystroke.key.as_str() {
            "escape" => self.close_overlay(cx),
            "enter" => self.executar_paleta(selecao, cx),
            "up" | "down" | "pageup" | "pagedown" => {
                let passo: i64 = match keystroke.key.as_str() {
                    "up" => -1,
                    "down" => 1,
                    "pageup" => -5,
                    _ => 5,
                };
                let mut alvo = selecao as i64;
                // Avança até um item habilitado, sem dar a volta: o topo/fim é o limite.
                for _ in 0..visiveis.len().max(1) {
                    alvo = (alvo + passo).clamp(0, visiveis.len().saturating_sub(1) as i64);
                    if habilitado(alvo as usize) {
                        break;
                    }
                }
                if let Some(Overlay::Paleta { selecao, .. }) = &mut self.overlay {
                    *selecao = alvo as usize;
                }
                cx.notify();
            }
            "backspace" => {
                if let Some(Overlay::Paleta {
                    consulta, selecao, ..
                }) = &mut self.overlay
                {
                    consulta.pop();
                    *selecao = 0;
                }
                cx.notify();
            }
            _ => {
                if let Some(typed) = typed_char(keystroke) {
                    if let Some(Overlay::Paleta {
                        consulta, selecao, ..
                    }) = &mut self.overlay
                    {
                        consulta.push_str(&typed);
                        *selecao = 0;
                    }
                    cx.notify();
                }
            }
        }
    }

    fn overlay_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        // Confirmação rodando: não fecha com Esc, não redigita e não dispara de novo.
        if self.dialogo_em_andamento() {
            return;
        }

        if matches!(self.overlay, Some(Overlay::Paleta { .. })) {
            self.paleta_key(keystroke, cx);
            return;
        }

        if matches!(self.overlay, Some(Overlay::NovoScript { .. })) {
            self.script_dialog_key(keystroke, cx);
            return;
        }

        if let Some(Overlay::GerenciarScripts { form, .. }) = &self.overlay {
            let com_form = form.is_some();
            if !com_form {
                if keystroke.key == "escape" {
                    self.close_overlay(cx);
                }
                return;
            }

            self.gerenciar_key(keystroke, cx);
            return;
        }

        if let Some(Overlay::Settings { capturing, .. }) = &self.overlay
            && let Some(shortcut) = *capturing
        {
            self.capture_key(shortcut, keystroke, cx);
            return;
        }

        if self.editing_manager {
            match keystroke.key.as_str() {
                "escape" | "enter" => {
                    self.editing_manager = false;
                    if keystroke.key == "enter" {
                        self.commit_manager();
                    }
                    cx.notify();
                }
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.manager_draft, caret),
                        "right" => texto::avancar(&self.manager_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.manager_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.manager_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        if let Some(Overlay::Settings { editing_path, .. }) = &self.overlay {
            if !*editing_path {
                if keystroke.key == "escape" {
                    self.close_overlay(cx);
                }
                return;
            }

            match keystroke.key.as_str() {
                "escape" => {
                    if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
                        *editing_path = false;
                    }
                    cx.notify();
                }
                "enter" => self.commit_default_path(cx),
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(&self.path_draft, caret),
                        "right" => texto::avancar(&self.path_draft, caret),
                        "home" => *caret = 0,
                        "end" => *caret = usize::MAX,
                        _ => texto::apagar(&mut self.path_draft, caret),
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada {
                        texto::inserir(&mut self.path_draft, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        match keystroke.key.as_str() {
            "escape" => self.close_overlay(cx),
            "enter" => match self.confirm_dialog() {
                Some(Dialog::NewWorktree { .. }) => self.confirm_new_worktree(cx),
                Some(Dialog::DeleteWorktree { id, .. }) => self.confirm_delete(id, cx),
                Some(Dialog::RemoveRepository { id, .. }) => self.confirm_remove_repository(id, cx),
                None => {}
            },
            // Seta cima/baixo troca a base da worktree nova (o nome da branch vem do teclado).
            "up" | "down" => {
                let passo = if keystroke.key == "up" { -1 } else { 1 };
                if let Some(Dialog::NewWorktree {
                    bases, base, erro, ..
                }) = self.confirm_dialog_mut()
                    && !bases.is_empty()
                {
                    *base = (*base as i64 + passo).rem_euclid(bases.len() as i64) as usize;
                    *erro = None;
                    cx.notify();
                }
            }
            "left" | "right" | "home" | "end" | "backspace" => {
                let mut caret = self.caret;
                if let Some(Dialog::NewWorktree {
                    name,
                    intocado,
                    erro,
                    ..
                }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    match keystroke.key.as_str() {
                        "left" => texto::recuar(name, &mut caret),
                        "right" => texto::avancar(name, &mut caret),
                        "home" => caret = 0,
                        "end" => caret = usize::MAX,
                        _ => {
                            texto::apagar(name, &mut caret);
                            *intocado = false;
                        }
                    }
                    cx.notify();
                }
                self.caret = caret;
            }
            _ => {
                let colado = Self::colagem(keystroke, cx).map(|texto| texto.replace(' ', "-"));
                let entrada = colado.or_else(|| typed_char(keystroke));
                let mut caret = self.caret;
                if let Some(entrada) = entrada
                    && let Some(Dialog::NewWorktree {
                        name,
                        intocado,
                        erro,
                        ..
                    }) = self.confirm_dialog_mut()
                {
                    *erro = None;
                    // A sugestão é um ponto de partida, não texto a emendar: a primeira tecla a
                    // troca inteira (senão `refactor-x` vira `refactor-xquiet-otter`).
                    if *intocado {
                        *intocado = false;
                        name.clear();
                        caret = 0;
                    }
                    texto::inserir(name, &mut caret, &entrada);
                    cx.notify();
                }
                self.caret = caret;
            }
        }
    }

    fn focused_tab(&self) -> Option<TabId> {
        self.focused_pane()
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected)
    }

    fn on_new_tab(&mut self, _: &NewTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::NewTab(pane), cx);
        }
    }

    fn on_close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self
            .focused_pane()
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected_tab())
            .map(|tab| tab.id)
        {
            self.dispatch(Event::CloseTab(tab), cx);
        }
    }

    fn on_split_right(&mut self, _: &SplitRight, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Horizontal), cx);
        }
    }

    fn on_split_down(&mut self, _: &SplitDown, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.focused_pane() {
            self.dispatch(Event::SplitPane(pane, Axis::Vertical), cx);
        }
    }

    fn on_next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleTab(Direction::Next), cx);
    }

    fn on_previous_tab(&mut self, _: &PreviousTab, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleTab(Direction::Previous), cx);
    }

    fn on_next_pane(&mut self, _: &NextPane, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleFocus(Direction::Next), cx);
    }

    fn on_previous_pane(&mut self, _: &PreviousPane, _: &mut Window, cx: &mut Context<Self>) {
        self.dispatch(Event::CycleFocus(Direction::Previous), cx);
    }

    fn on_next_worktree(&mut self, _: &NextWorktree, _: &mut Window, cx: &mut Context<Self>) {
        self.ciclar_worktree(1, cx);
    }

    fn on_previous_worktree(
        &mut self,
        _: &PreviousWorktree,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ciclar_worktree(-1, cx);
    }

    /// Percorre as worktrees não arquivadas na ordem da sidebar (`Ctrl+Alt+↑/↓`).
    fn ciclar_worktree(&mut self, passo: isize, cx: &mut Context<Self>) {
        let ids: Vec<WorktreeId> = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter().filter(|worktree| !worktree.archived))
            .map(|worktree| worktree.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let atual = self
            .state
            .selected_worktree
            .and_then(|id| ids.iter().position(|outro| *outro == id));
        if let Some(indice) = indice_do_ciclo(atual, ids.len(), passo) {
            self.dispatch(Event::SelectWorktree(ids[indice]), cx);
        }
    }

    fn on_jump_to_latest_unread(
        &mut self,
        _: &JumpToLatestUnread,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notificacoes_popover = None;
        self.dispatch(Event::IrParaNaoLida, cx);
    }

    fn on_palette(&mut self, _: &PaletteAction_, _: &mut Window, cx: &mut Context<Self>) {
        self.abrir_paleta(None, cx);
    }

    fn on_palette_worktree(&mut self, _: &PaletteWorktree, _: &mut Window, cx: &mut Context<Self>) {
        self.abrir_paleta(Some(core_state::paleta::Categoria::Worktree), cx);
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_visible = !self.sidebar_visible;
        cx.notify();
    }

    fn on_inspector_notifications(
        &mut self,
        _: &InspectorNotifications,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.alternar_inspetor(Painel::Notificacoes, cx);
    }

    fn on_inspector_git(&mut self, _: &InspectorGit, _: &mut Window, cx: &mut Context<Self>) {
        self.alternar_inspetor(Painel::Git, cx);
    }

    /// Comando que o botão `Run` representa: o primeiro `run` **do repositório**, senão o primeiro
    /// comando do repositório. Global não entra — o botão é do projeto, e um global não pode
    /// aparecer com o rótulo "criar comando" e executar outra coisa.
    fn comando_do_botao(&self) -> Option<core_state::Efetivo> {
        let locais = || {
            self.state
                .scripts
                .iter()
                .filter(|efetivo| efetivo.escopo == core_state::Escopo::Repo)
        };

        let locais: Vec<core_state::Efetivo> = locais().cloned().collect();

        core_state::script::principal(&locais)
            .cloned()
            .or_else(|| locais.first().cloned())
    }

    /// Clique esquerdo no `Run`: roda o comando do botão. Sem nenhum comando do repositório, abre
    /// o modal de adicionar.
    fn rodar_primario(&mut self, cx: &mut Context<Self>) {
        let Some(efetivo) = self.comando_do_botao() else {
            self.abrir_novo_script(cx);
            return;
        };

        self.rodar_script(&efetivo.script.id, cx);
    }

    /// Clique direito no `Run`: abre a lista de comandos abaixo do botão, carregada do repositório
    /// da worktree em foco (não do último projeto aberto).
    fn abrir_menu_de_scripts(&mut self, cx: &mut Context<Self>) {
        // O estado é do repositório da worktree na tela; relê para o caso de o arquivo ter mudado
        // por fora desde a última seleção.
        self.recarregar_scripts(cx);

        if self.state.scripts.is_empty() {
            self.abrir_novo_script(cx);
            return;
        }

        self.pedido_menu_de_scripts = true;
        cx.notify();
    }

    /// Atende o pedido do botão `Run`: abre o cartão no canto direito, abaixo dele.
    fn atender_pedido_de_scripts(&mut self) {
        if !self.pedido_menu_de_scripts {
            return;
        }

        self.pedido_menu_de_scripts = false;
        if self.state.scripts.is_empty() || self.overlay.is_some() {
            return;
        }

        self.overlay = Some(Overlay::MenuDeScripts {
            left: (self.ui_width - theme::MENU_WIDTH - 8.0).max(8.0),
            top: theme::TITLE_BAR_HEIGHT + 4.0,
        });
    }

    /// Abre o modal de adicionar comando (sempre do repositório: global só em Configurações).
    fn abrir_novo_script(&mut self, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::NovoScript {
            nome: String::new(),
            comando: String::new(),
            tipo: core_state::TipoScript::Run,
            campo: CampoDoScript::Nome,
            erro: None,
        });
        cx.notify();
    }

    /// O que o card de comandos do botão `Run` pediu.
    fn on_script_menu_action(
        &mut self,
        action: ScriptMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = window;
        self.overlay = None;

        match action {
            ScriptMenuAction::Rodar(id) => self.rodar_script(&id, cx),
            ScriptMenuAction::Parar(aba) => self.parar_script(aba, cx),
            ScriptMenuAction::Adicionar => self.abrir_novo_script(cx),
            ScriptMenuAction::Gerenciar => {
                self.abrir_gerenciador_de_scripts(EscopoDoModal::Repo, cx)
            }
            ScriptMenuAction::Close => cx.notify(),
        }
    }

    /// Caminho do `scripts.json` de um escopo.
    fn caminho_de_scripts(&self, escopo: EscopoDoModal) -> Option<PathBuf> {
        match escopo {
            EscopoDoModal::Repo => self
                .raiz_do_repo_selecionado()
                .map(|raiz| persistence::scripts::caminho_do_repo(&raiz)),
            EscopoDoModal::Global => persistence::scripts::caminho_global(),
        }
    }

    /// Scripts de um arquivo (do repositório ou o global).
    fn scripts_do_escopo(&self, escopo: EscopoDoModal) -> Vec<core_state::Script> {
        match escopo {
            EscopoDoModal::Repo => self
                .raiz_do_repo_selecionado()
                .and_then(|raiz| persistence::scripts::carregar(&raiz))
                .map(|lido| lido.scripts),
            EscopoDoModal::Global => {
                persistence::scripts::carregar_globais().map(|lido| lido.scripts)
            }
        }
        .unwrap_or_default()
    }

    /// Abre o modal de gerenciar os comandos de um arquivo (o do repositório ou o global).
    fn abrir_gerenciador_de_scripts(&mut self, escopo: EscopoDoModal, cx: &mut Context<Self>) {
        let itens = self.scripts_do_escopo(escopo);
        self.overlay = Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form: None,
            voltar_as_settings: false,
        });
        cx.notify();
    }

    /// Abre o gerenciador a partir de Configurações → scripts (fechar volta para lá).
    fn abrir_gerenciador_global(&mut self, cx: &mut Context<Self>) {
        let itens = self.scripts_do_escopo(EscopoDoModal::Global);
        self.overlay = Some(Overlay::GerenciarScripts {
            escopo: EscopoDoModal::Global,
            itens,
            form: None,
            voltar_as_settings: true,
        });
        cx.notify();
    }

    /// O que o modal de gerenciar scripts pediu.
    fn on_gerenciar_action(
        &mut self,
        action: crate::ui::script_manager::GerenciarAction,
        cx: &mut Context<Self>,
    ) {
        use crate::ui::script_manager::GerenciarAction;

        let Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form,
            voltar_as_settings,
        }) = self.overlay.clone()
        else {
            return;
        };

        match action {
            GerenciarAction::Fechar => {
                self.overlay = if voltar_as_settings {
                    Some(Overlay::Settings {
                        section: Section::Scripts,
                        editing_path: false,
                        capturing: None,
                    })
                } else {
                    None
                };
                cx.notify();
            }
            GerenciarAction::Adicionar => {
                self.overlay = Some(Overlay::GerenciarScripts {
                    escopo,
                    itens,
                    form: Some(FormDoScript {
                        id: None,
                        nome: String::new(),
                        comando: String::new(),
                        tipo: core_state::TipoScript::Run,
                        campo: CampoDoScript::Nome,
                        erro: None,
                    }),
                    voltar_as_settings,
                });
                cx.notify();
            }
            GerenciarAction::Editar(id) => {
                let encontrado = itens.iter().find(|item| item.id == id).cloned();
                if let Some(script) = encontrado {
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(FormDoScript {
                            id: Some(script.id.clone()),
                            nome: script.nome.clone(),
                            comando: script.comando.clone(),
                            tipo: script.tipo,
                            campo: CampoDoScript::Nome,
                            erro: None,
                        }),
                        voltar_as_settings,
                    });
                }
                cx.notify();
            }
            GerenciarAction::Remover(id) => {
                if let Some(caminho) = self.caminho_de_scripts(escopo)
                    && let Err(erro) = persistence::scripts::remover(&caminho, &id)
                {
                    self.state.last_error = Some(format!("scripts: {erro}"));
                }
                self.recarregar_scripts(cx);
                let itens = self.scripts_do_escopo(escopo);
                self.overlay = Some(overlay_gerenciador(escopo, itens, None, voltar_as_settings));
                cx.notify();
            }
            GerenciarAction::Formulario(acao) => {
                self.form_do_gerenciador(acao, escopo, itens, form, voltar_as_settings, cx)
            }
        }
    }

    /// Ações dentro do formulário do gerenciador (o mesmo do modal de adicionar).
    fn form_do_gerenciador(
        &mut self,
        acao: ScriptDialogAction,
        escopo: EscopoDoModal,
        itens: Vec<core_state::Script>,
        form: Option<FormDoScript>,
        voltar_as_settings: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(mut atual) = form else {
            return;
        };

        match acao {
            ScriptDialogAction::Campo(alvo) => atual.campo = alvo,
            ScriptDialogAction::Tipo(tipo) => atual.tipo = tipo,
            ScriptDialogAction::Cancelar => {
                self.overlay = Some(Overlay::GerenciarScripts {
                    escopo,
                    itens,
                    form: None,
                    voltar_as_settings,
                });
                cx.notify();
                return;
            }
            ScriptDialogAction::Salvar => {
                let Some(caminho) = self.caminho_de_scripts(escopo) else {
                    atual.erro = Some("sem diretório para gravar".to_owned());
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(atual),
                        voltar_as_settings,
                    });
                    cx.notify();
                    return;
                };

                let resultado = match &atual.id {
                    Some(id) => {
                        let mut script = core_state::Script {
                            id: id.clone(),
                            nome: atual.nome.clone(),
                            tipo: atual.tipo,
                            comando: atual.comando.clone(),
                        };
                        script
                            .validar()
                            .map_err(|motivo| motivo.to_string())
                            .and_then(|()| {
                                persistence::scripts::atualizar(&caminho, &script)
                                    .map(|_| ())
                                    .map_err(|erro| format!("não deu para gravar: {erro}"))
                            })
                    }
                    None => {
                        let usados: Vec<String> =
                            itens.iter().map(|script| script.id.clone()).collect();
                        core_state::script::novo(&atual.nome, &atual.comando, atual.tipo, &usados)
                            .map_err(|motivo| motivo.to_string())
                            .and_then(|script| {
                                persistence::scripts::adicionar(&caminho, &script)
                                    .map_err(|erro| format!("não deu para gravar: {erro}"))
                            })
                    }
                };

                if let Err(erro) = resultado {
                    atual.erro = Some(erro);
                    self.overlay = Some(Overlay::GerenciarScripts {
                        escopo,
                        itens,
                        form: Some(atual),
                        voltar_as_settings,
                    });
                    cx.notify();
                    return;
                }

                self.recarregar_scripts(cx);
                let itens = self.scripts_do_escopo(escopo);
                self.overlay = Some(overlay_gerenciador(escopo, itens, None, voltar_as_settings));
                cx.notify();
                return;
            }
        }

        self.overlay = Some(Overlay::GerenciarScripts {
            escopo,
            itens,
            form: Some(atual),
            voltar_as_settings,
        });
        cx.notify();
    }

    /// Relê os scripts efetivos da worktree ativa (depois de gravar/remover um comando).
    fn recarregar_scripts(&mut self, cx: &mut Context<Self>) {
        if let (Some(repository), Some(raiz)) =
            (self.repo_selecionado(), self.raiz_do_repo_selecionado())
        {
            let eventos = self.run(Command::LoadScripts { repository, raiz });
            self.dispatch_many(eventos, cx);
        }
    }

    /// O que o modal de adicionar comando pediu.
    fn on_script_dialog_action(&mut self, action: ScriptDialogAction, cx: &mut Context<Self>) {
        let Some(Overlay::NovoScript {
            nome,
            comando,
            tipo,
            campo,
            ..
        }) = self.overlay.clone()
        else {
            return;
        };

        match action {
            ScriptDialogAction::Campo(alvo) => {
                if let Some(Overlay::NovoScript { campo, .. }) = &mut self.overlay {
                    *campo = alvo;
                    // Campo novo: o cursor vai para o fim do texto dele.
                    self.caret = usize::MAX;
                }
            }
            ScriptDialogAction::Tipo(novo) => {
                if let Some(Overlay::NovoScript { tipo, .. }) = &mut self.overlay {
                    *tipo = novo;
                }
            }
            ScriptDialogAction::Cancelar => {
                self.overlay = None;
            }
            ScriptDialogAction::Salvar => {
                // Comando criado pelo botão é sempre do repositório (`03` §4.1): global só em
                // Configurações → scripts.
                let erro = self.gravar_script_novo(&nome, &comando, tipo, cx);
                if let Some(Overlay::NovoScript { erro: atual, .. }) = &mut self.overlay {
                    *atual = erro;
                } else if erro.is_none() {
                    self.overlay = None;
                }
            }
        }

        // Salvou: o modal fecha (o `gravar` já trocou o overlay para `None`).
        if matches!(action, ScriptDialogAction::Salvar)
            && let Some(Overlay::NovoScript { erro: None, .. }) = &self.overlay
        {
            self.overlay = None;
        }

        let _ = campo;
        cx.notify();
    }

    /// Valida e grava o comando novo no arquivo do escopo escolhido. Devolve o erro para o modal.
    fn gravar_script_novo(
        &mut self,
        nome: &str,
        comando: &str,
        tipo: core_state::TipoScript,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let Some(caminho) = self.caminho_de_scripts(EscopoDoModal::Repo) else {
            return Some("nenhuma worktree selecionada".to_owned());
        };

        // Ids já usados no arquivo alvo: colisão ganha sufixo em vez de sobrescrever.
        let usados: Vec<String> = persistence::scripts::carregar_de(&caminho)
            .map(|lido| lido.scripts.into_iter().map(|script| script.id).collect())
            .unwrap_or_default();

        let script = match core_state::script::novo(nome, comando, tipo, &usados) {
            Ok(script) => script,
            Err(motivo) => return Some(motivo.to_string()),
        };

        if let Err(erro) = persistence::scripts::adicionar(&caminho, &script) {
            return Some(format!("não deu para gravar: {erro}"));
        }

        // Recarrega a lista efetiva (o arquivo pode ter mudado por fora também).
        if let (Some(repository), Some(raiz)) =
            (self.repo_selecionado(), self.raiz_do_repo_selecionado())
        {
            let eventos = self.run(Command::LoadScripts { repository, raiz });
            self.dispatch_many(eventos, cx);
        }

        self.overlay = None;
        cx.notify();
        None
    }

    /// Abre a worktree selecionada no gerenciador de arquivos configurado.
    fn abrir_no_gerenciador(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(_, worktree)| worktree.path.clone())
        else {
            self.state.last_error = Some("nenhuma worktree selecionada".to_owned());
            cx.notify();
            return;
        };

        let Some(comando) = self.settings.file_manager.clone() else {
            // Padrão do sistema: processo separado, sem tty (não é TUI).
            self.state.last_error = None;
            std::thread::spawn(move || {
                if std::process::Command::new("xdg-open")
                    .arg(&path)
                    .spawn()
                    .is_err()
                {
                    crate::log_warn!("xdg-open não abriu {}", path.display());
                }
            });
            cx.notify();
            return;
        };

        // Comando próprio (superfile, yazi…): aba do app, com o caminho como argumento final.
        // A aspa fica no shell, não na interpolação: caminho com espaço continua um argumento.
        let linha = format!("{comando} \"$ARAPUA_WORKTREE_PATH\"");
        self.abrir_comando_em_aba("arquivos", &linha, cx);
    }

    /// Cria uma aba e sobe nela um comando de shell (gerenciador de arquivos, etc.).
    fn abrir_comando_em_aba(&mut self, titulo: &str, comando: &str, cx: &mut Context<Self>) {
        let Some(pane) = self.state.focused else {
            return;
        };

        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return;
        };
        self.dispatch(
            Event::SetTabTitle {
                tab,
                title: titulo.to_owned(),
            },
            cx,
        );

        let cwd = self.worktree_directory(tab);
        let ambiente = self.ambiente_da_aba(tab);
        let envs: Vec<(&str, &str)> = ambiente
            .iter()
            .map(|(chave, valor)| (chave.as_str(), valor.as_str()))
            .collect();

        match terminal::Terminal::spawn_comando(80, 24, cwd.as_deref(), comando, &envs) {
            Ok(mut terminal) => {
                let palette = *self.palette();
                terminal.set_colors(palette.terminal_fg, palette.terminal_bg);
                terminal.set_palette(self.settings.terminal_theme);
                self.terminals.insert(tab.get(), terminal);
            }
            Err(erro) => {
                self.state.last_error = Some(format!("comando não abriu: {erro}"));
            }
        }

        cx.notify();
    }

    /// Abre a palette (com categoria fixa ou não).
    fn abrir_paleta(
        &mut self,
        categoria: Option<core_state::paleta::Categoria>,
        cx: &mut Context<Self>,
    ) {
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Paleta {
            consulta: String::new(),
            selecao: 0,
            categoria,
        });
        cx.notify();
    }

    /// Abre o inspetor pedido; o mesmo atalho com ele aberto fecha.
    fn alternar_inspetor(&mut self, painel: Painel, cx: &mut Context<Self>) {
        self.inspector = (self.inspector != Some(painel)).then_some(painel);
        self.settings.inspector = match self.inspector {
            None => InspectorPref::Nenhum,
            Some(Painel::Notificacoes) => InspectorPref::Notificacoes,
            Some(Painel::Git) => InspectorPref::Git,
        };
        if self.inspector == Some(Painel::Git) {
            self.resumo_due = Some(Instant::now());
        }
        self.salvar_settings();
        cx.notify();
    }

    /// Catálogo da palette com o contexto da tela já resolvido (item sem contexto fica
    /// desabilitado, nunca oculto — FR-040).
    fn itens_da_paleta(&self) -> Vec<ItemDaPaleta> {
        use core_state::paleta::Categoria;

        let mut itens: Vec<ItemDaPaleta> = Vec::new();
        let trabalho = self.state.selected_worktree.is_some();
        let pane = self.state.focused;
        let paineis = self.state.layout.panes().len();
        let nao_lidas = self.state.notificacoes.nao_lidas(None);
        let atalho = |shortcut| Some(self.chord_label(shortcut));

        // Worktrees: um item por linha da sidebar.
        for repository in &self.state.repositories {
            for worktree in &repository.worktrees {
                let detalhe = worktree.branch.as_ref().map_or_else(
                    || repository.name.clone(),
                    |branch| format!("{} · {branch}", repository.name),
                );
                itens.push(item(
                    format!("worktree-{}", worktree.id.get()),
                    format!("ir para {}", worktree.name),
                    Some(detalhe),
                    None,
                    Categoria::Worktree,
                    self.state.selected_worktree != Some(worktree.id),
                    "já está na tela",
                    Acao::Evento(Event::SelectWorktree(worktree.id)),
                ));
            }
        }

        let tem_git = self
            .state
            .repositories
            .iter()
            .any(|repo| repo.kind == RepoKind::Git);
        let selecionada = self.state.selected_worktree;

        itens.push(item(
            "atualizar-worktrees",
            "atualizar worktrees",
            None,
            None,
            Categoria::Worktree,
            !self.state.repositories.is_empty(),
            "nenhum repositório aberto",
            Acao::Evento(Event::ReloadWorktrees),
        ));
        itens.push(item(
            "novo-worktree",
            "novo worktree…",
            None,
            None,
            Categoria::Worktree,
            tem_git,
            "nenhum repositório git",
            Acao::NovoWorktree,
        ));
        itens.push(item(
            "arquivar-worktree",
            "arquivar worktree",
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, |worktree| {
                Acao::Evento(Event::SetArchived {
                    worktree,
                    archived: true,
                })
            }),
        ));
        itens.push(item(
            "apagar-worktree",
            "apagar worktree…",
            None,
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            selecionada.map_or(Acao::Nada, Acao::ApagarWorktree),
        ));
        itens.push(item(
            "abrir-no-gerenciador",
            "abrir pasta no gerenciador",
            Some(
                self.settings
                    .file_manager
                    .clone()
                    .unwrap_or_else(|| "padrão do sistema".to_owned()),
            ),
            None,
            Categoria::Worktree,
            selecionada.is_some(),
            "nenhuma worktree selecionada",
            if selecionada.is_some() {
                Acao::AbrirNoGerenciador
            } else {
                Acao::Nada
            },
        ));
        // Abas e painéis.
        itens.push(item(
            "nova-aba",
            "nova aba",
            None,
            atalho(Shortcut::NewTab),
            Categoria::Aba,
            pane.is_some(),
            "nenhum painel",
            pane.map_or(Acao::Nada, |pane| Acao::Evento(Event::NewTab(pane))),
        ));
        let aba_ativa = pane
            .and_then(|pane| self.state.layout.pane(pane))
            .and_then(|pane| pane.selected);
        itens.push(item(
            "fechar-aba",
            "fechar aba",
            None,
            atalho(Shortcut::CloseTab),
            Categoria::Aba,
            aba_ativa.is_some(),
            "nenhuma aba",
            aba_ativa.map_or(Acao::Nada, |aba| Acao::Evento(Event::CloseTab(aba))),
        ));
        for (id, titulo, eixo, shortcut) in [
            (
                "dividir-direita",
                "dividir à direita",
                Axis::Horizontal,
                Shortcut::SplitRight,
            ),
            (
                "dividir-abaixo",
                "dividir abaixo",
                Axis::Vertical,
                Shortcut::SplitDown,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                pane.is_some(),
                "nenhum painel",
                pane.map_or(Acao::Nada, |pane| {
                    Acao::Evento(Event::SplitPane(pane, eixo))
                }),
            ));
        }
        for (id, titulo, direcao, shortcut) in [
            (
                "proximo-painel",
                "próximo painel",
                Direction::Next,
                Shortcut::NextPane,
            ),
            (
                "painel-anterior",
                "painel anterior",
                Direction::Previous,
                Shortcut::PreviousPane,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                paineis > 1,
                "um painel só",
                Acao::Evento(Event::CycleFocus(direcao)),
            ));
        }
        for (id, titulo, delta, shortcut) in [
            ("alargar", "alargar painel", 0.05_f32, Shortcut::GrowWidth),
            (
                "estreitar",
                "estreitar painel",
                -0.05_f32,
                Shortcut::ShrinkWidth,
            ),
            (
                "aumentar-altura",
                "aumentar altura",
                0.05_f32,
                Shortcut::GrowHeight,
            ),
            (
                "diminuir-altura",
                "diminuir altura",
                -0.05_f32,
                Shortcut::GrowHeight,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Painel,
                paineis > 1,
                "um painel só",
                pane.map_or(Acao::Nada, |pane| {
                    Acao::Evento(Event::AdjustSplit { pane, delta })
                }),
            ));
        }
        itens.push(item(
            "mostrar-sidebar",
            if self.sidebar_visible {
                "ocultar sidebar"
            } else {
                "mostrar sidebar"
            },
            None,
            atalho(Shortcut::ToggleSidebar),
            Categoria::Painel,
            true,
            "",
            Acao::Sidebar,
        ));

        // Notificações e inspetores.
        itens.push(item(
            "ir-para-nao-lida",
            "ir para a não lida",
            None,
            atalho(Shortcut::JumpToLatestUnread),
            Categoria::Notificacao,
            nao_lidas > 0,
            "nenhuma não lida",
            Acao::Evento(Event::IrParaNaoLida),
        ));
        itens.push(item(
            "marcar-notificacoes-lidas",
            "marcar notificações como lidas",
            None,
            None,
            Categoria::Notificacao,
            nao_lidas > 0,
            "nenhuma não lida",
            Acao::Evento(Event::MarcarNotificacoesLidas { worktree: None }),
        ));
        for (id, titulo, painel, shortcut) in [
            (
                "inspetor-notificacoes",
                "inspetor de notificações",
                Painel::Notificacoes,
                Shortcut::InspectorNotifications,
            ),
            (
                "inspetor-git",
                "inspetor de git",
                Painel::Git,
                Shortcut::InspectorGit,
            ),
        ] {
            itens.push(item(
                id,
                titulo,
                None,
                atalho(shortcut),
                Categoria::Notificacao,
                true,
                "",
                Acao::Inspetor(painel),
            ));
        }

        // Scripts da worktree ativa.
        for efetivo in &self.state.scripts {
            let script = &efetivo.script;
            itens.push(item(
                format!("script-{}", script.id),
                rotulo_rodar(&script.nome),
                None,
                None,
                Categoria::Script,
                trabalho,
                "nenhuma worktree",
                Acao::RodarScript(script.id.clone()),
            ));
            let vivo = self.aba_do_script(&script.id);
            itens.push(item(
                format!("script-parar-{}", script.id),
                format!("parar {}", script.nome),
                None,
                None,
                Categoria::Script,
                vivo.is_some(),
                "não está rodando",
                vivo.map_or(Acao::Nada, Acao::PararScript),
            ));
        }

        // Configurações, uma por seção.
        for section in Section::ALL {
            itens.push(item(
                format!("settings-{}", section.label()),
                format!("configurações: {}", section.label()),
                None,
                atalho(Shortcut::OpenSettings),
                Categoria::Configuracao,
                true,
                "",
                Acao::Configuracao(section),
            ));
        }

        itens
    }

    /// Atalho em vigor, formatado para a lista.
    fn chord_label(&self, shortcut: Shortcut) -> String {
        keymap::label(&self.settings.shortcuts, shortcut)
    }

    /// Índices dos itens visíveis para a consulta, na ordem de exibição.
    fn paleta_visiveis(
        &self,
        consulta: &str,
        categoria: Option<core_state::paleta::Categoria>,
    ) -> Vec<usize> {
        let itens = self.itens_da_paleta();
        core_state::paleta::ordenar(
            &itens
                .iter()
                .map(|item| item.item.clone())
                .collect::<Vec<_>>(),
            consulta,
            &self.recencia,
        )
        .into_iter()
        .filter(|indice| {
            categoria.is_none_or(|categoria| itens[*indice].item.categoria == categoria)
        })
        .collect()
    }

    /// Executa o item escolhido na palette.
    fn executar_paleta(&mut self, indice_visivel: usize, cx: &mut Context<Self>) {
        let Some(Overlay::Paleta {
            consulta,
            categoria,
            ..
        }) = self.overlay.clone()
        else {
            return;
        };

        let visiveis = self.paleta_visiveis(&consulta, categoria);
        let Some(indice) = visiveis.get(indice_visivel).copied() else {
            return;
        };
        let itens = self.itens_da_paleta();
        let Some(escolhido) = itens.get(indice).cloned() else {
            return;
        };
        if !escolhido.item.habilitada {
            return;
        }

        self.overlay = None;
        self.recencia.usar(&escolhido.item.id);
        self.recencia_due = Some(Instant::now() + RECENCIA_SAVE_DELAY);

        match escolhido.acao {
            Acao::Evento(evento) => self.dispatch(evento, cx),
            Acao::Configuracao(section) => {
                self.overlay = Some(Overlay::Settings {
                    section,
                    editing_path: false,
                    capturing: None,
                });
            }
            Acao::Sidebar => self.sidebar_visible = !self.sidebar_visible,
            Acao::Inspetor(painel) => self.alternar_inspetor(painel, cx),
            Acao::RodarScript(id) => self.rodar_script(&id, cx),
            Acao::PararScript(aba) => self.parar_script(aba, cx),
            Acao::NovoWorktree => {
                if let Some(repo) = self
                    .state
                    .repositories
                    .iter()
                    .find(|repo| repo.kind == RepoKind::Git)
                    .map(|repo| repo.id)
                {
                    self.create_worktree(repo, cx);
                }
            }
            Acao::ApagarWorktree(worktree) => self.ask_delete(worktree, cx),
            Acao::AbrirNoGerenciador => self.abrir_no_gerenciador(cx),
            Acao::Nada => {}
        }

        cx.notify();
    }

    /// Aba viva de um script, se ele já estiver rodando.
    fn aba_do_script(&self, id: &str) -> Option<u64> {
        self.scripts_por_aba.iter().find_map(|(aba, script)| {
            (script.id == id && !self.scripts_encerrados.contains(aba)).then_some(*aba)
        })
    }

    /// Marca as abas de script cujo processo terminou (o menu e a palette deixam de oferecer
    /// "parar"; rodar de novo cria outra aba).
    fn refresh_scripts(&mut self) {
        let encerrados: Vec<u64> = self
            .scripts_por_aba
            .keys()
            .filter(|aba| !self.scripts_encerrados.contains(*aba))
            .filter(|aba| {
                self.terminals
                    .get_mut(*aba)
                    .is_some_and(|terminal| terminal.encerrada().is_some())
            })
            .copied()
            .collect();

        for aba in encerrados {
            self.scripts_encerrados.insert(aba);
        }
    }

    /// Roda um script: foca a aba existente ou cria uma nova (FR-024).
    fn rodar_script(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(aba) = self.aba_do_script(id) {
            self.dispatch(Event::SelectTab(TabId::from_raw(aba)), cx);
            return;
        }

        self.dispatch(Event::RunScript(id.to_owned()), cx);
    }

    /// Mata o processo do script e fecha a aba.
    fn parar_script(&mut self, aba: u64, cx: &mut Context<Self>) {
        if let Some(terminal) = self.terminals.get_mut(&aba) {
            terminal.kill();
        }
        self.scripts_por_aba.remove(&aba);
        self.dispatch(Event::CloseTab(TabId::from_raw(aba)), cx);
    }

    /// Seleciona a worktree recém-criada e roda o `setup` do repositório nela (se houver).
    fn atender_setup_pendente(&mut self, cx: &mut Context<Self>) {
        let Some((path, prazo)) = self.setup_pendente.clone() else {
            return;
        };

        if Instant::now() > prazo {
            self.setup_pendente = None;
            return;
        }

        let Some(id) = self
            .state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .find(|worktree| worktree.path == path)
            .map(|worktree| worktree.id)
        else {
            return;
        };

        if self.state.selected_worktree != Some(id) {
            self.dispatch(Event::SelectWorktree(id), cx);
            return;
        }

        // A lista de scripts chega depois do `SelectWorktree` (é I/O). Sem scripts, o prazo
        // resolve; com scripts, o `setup` entra na primeira aba da worktree nova.
        if self.state.scripts.is_empty() {
            return;
        }

        self.setup_pendente = None;
        self.dispatch(Event::RunSetup(id), cx);
    }

    /// Relê o resumo do git do worktree selecionado, numa thread.
    fn carregar_resumo(&mut self) {
        self.resumo_due = None;
        let Some(path) = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(_, worktree)| worktree.path.clone())
        else {
            self.resumo = None;
            return;
        };

        if self.resumo_thread.is_some() {
            // A leitura anterior ainda não voltou: pede de novo no próximo tick.
            self.resumo_due = Some(Instant::now() + RESUMO_TICK);
            return;
        }

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            tx.send(resumo_do_disco(&path)).ok();
        });
        self.resumo_thread = Some(rx);
    }

    /// Recolhe o resumo que a thread terminou de ler. `true` quando o estado mudou.
    fn receber_resumo(&mut self) -> bool {
        let Some(rx) = &self.resumo_thread else {
            return false;
        };
        match rx.try_recv() {
            Ok(resumo) => {
                self.resumo_thread = None;
                self.resumo_manual = false;
                self.resumo = Some(resumo);
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.resumo_thread = None;
                self.resumo_manual = false;
                true
            }
        }
    }

    /// Relê a branch em checkout de cada worktree e atualiza a linha da sidebar (o chip da barra
    /// de título lê o mesmo campo).
    ///
    /// Existe porque a branch é a do disco: o `git checkout` roda no terminal, sem avisar. `.git/HEAD`
    /// é pequeno e não abre processo — uma vez por segundo custa menos que um quadro.
    fn refresh_branches(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self.branches_due.is_some_and(|quando| quando > agora) {
            return;
        }
        self.branches_due = Some(agora + BRANCH_TICK);

        // Vira `Event` (e não escrita direta) para o `update` continuar sendo o dono do domínio, e
        // só o que mudou: `dispatch` marca atividade, e evento todo segundo mataria o rótulo
        // `ocioso` e a medição de fps.
        let mudancas: Vec<(WorktreeId, Option<String>)> = self
            .state
            .repositories
            .iter()
            .filter(|repo| repo.kind == RepoKind::Git)
            .flat_map(|repo| repo.worktrees.iter())
            .filter_map(|worktree| {
                let branch = git_repo::branch_at(&worktree.path)?;
                (branch != worktree.branch).then_some((worktree.id, branch))
            })
            .collect();

        for (worktree, branch) in mudancas {
            self.dispatch(Event::WorktreeBranch { worktree, branch }, cx);
        }
    }

    /// Tick do inspetor: relê o resumo e grava a recência vencida.
    ///
    /// Devolve `true` quando o resumo (ou o carregamento dele) mudou, para o laço pedir um
    /// redesenho: é o que faz o spinner de "atualizando…" sair sozinho quando a thread termina.
    fn refresh_inspetor(&mut self) -> bool {
        let agora = Instant::now();
        let recebeu = self.receber_resumo();
        let mut carregou = false;
        if self.resumo_due.is_some_and(|quando| quando <= agora)
            && self.inspector == Some(Painel::Git)
        {
            let antes = self.resumo_thread.is_some();
            self.carregar_resumo();
            carregou = self.resumo_thread.is_some() && !antes;
            self.resumo_due = Some(agora + RESUMO_TICK);
        }

        if self.recencia_due.is_some_and(|quando| quando <= agora) {
            self.recencia_due = None;
            self.run(Command::SaveRecencia);
        }

        recebeu || carregou
    }

    /// Repositório da worktree selecionada.
    fn repo_selecionado(&self) -> Option<RepoId> {
        self.state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo.id)
    }

    /// Raiz do repositório da worktree selecionada.
    fn raiz_do_repo_selecionado(&self) -> Option<PathBuf> {
        self.state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
            .map(|(repo, _)| repo.path.clone())
    }

    /// Repositório git em foco: é ele que tem conta do GitHub na barra de título.
    fn git_em_foco(&self) -> Option<RepoId> {
        let id = self.repo_selecionado()?;
        self.state
            .repositories
            .iter()
            .find(|repo| repo.id == id && repo.kind == RepoKind::Git)
            .map(|repo| repo.id)
    }

    /// Sessão que a conta escolhida dá ao repositório (token e identidade).
    ///
    /// `None` quando o repositório não escolheu conta — e também quando escolheu uma que o `gh`
    /// não devolveu token (keyring travado, token revogado): aí a aba cai na conta ativa, e o
    /// log diz por quê em vez de trocar a conta em silêncio.
    fn sessao_do_repo(&self, raiz: &Path) -> Option<&crate::github::Sessao> {
        let login = self.contas_por_repo.login(raiz)?;
        let sessao = self.sessoes_gh.get(login);

        if sessao.is_none() {
            crate::log_warn!(
                "a conta {login} de {} não tem token do gh: a aba nasce com a conta ativa",
                raiz.display()
            );
        }

        sessao
    }

    /// O que o chip mostra: a conta do projeto ou, sem escolha, a ativa do `gh`.
    fn conta_do_chip(&self) -> Option<GithubChip> {
        let raiz = self.raiz_do_repo_selecionado()?;
        self.git_em_foco()?;

        let carregando = self.contas_thread.is_some() || self.escolha_pendente.is_some();
        match self.contas_por_repo.login(&raiz) {
            Some(login) => Some(GithubChip {
                login: login.to_owned().into(),
                escolhida: true,
                // A leitura pendente também não tem token: avisar aí mandaria rodar
                // `gh auth login` para quem já está logado.
                sem_token: self.contas_thread.is_none() && !self.sessoes_gh.contains_key(login),
                carregando,
            }),
            None => self
                .contas_gh
                .iter()
                .find(|conta| conta.ativa)
                .map(|conta| GithubChip {
                    login: conta.login.clone().into(),
                    escolhida: false,
                    sem_token: false,
                    carregando,
                }),
        }
    }

    /// Lê as contas do `gh` e o token delas numa thread: keyring e rede levam ~100 ms.
    ///
    /// `todas = false` traz token só das contas que algum repositório escolheu (o boot não abre
    /// keyring para conta que ninguém usa); `true` traz de todas, que é o que o card precisa listar.
    fn carregar_contas_gh(&mut self, todas: bool) {
        if self.contas_thread.is_some() {
            return;
        }

        let desejados = (!todas).then(|| {
            let mut logins: Vec<String> = self.contas_por_repo.contas.values().cloned().collect();
            logins.sort();
            logins.dedup();
            logins
        });

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let leitura = crate::github::contas().map(|contas| {
                let sessoes = contas
                    .iter()
                    .filter(|conta| {
                        conta.ativa
                            || desejados
                                .as_ref()
                                .is_none_or(|logins| logins.contains(&conta.login))
                    })
                    .filter_map(|conta| {
                        Some((
                            conta.login.clone(),
                            crate::github::sessao(&conta.login).ok()?,
                        ))
                    })
                    .collect();
                (contas, sessoes)
            });
            tx.send(leitura).ok();
        });
        self.contas_thread = Some(rx);
    }

    /// Recolhe o que a thread das contas devolveu.
    fn receber_contas_gh(&mut self, cx: &mut Context<Self>) {
        let Some(rx) = &self.contas_thread else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((contas, sessoes))) => {
                self.contas_thread = None;
                self.contas_gh = contas;
                self.sessoes_gh = sessoes;
                self.aplicar_escolha_pendente(cx);
                cx.notify();
            }
            // A escolha pendente morre com a leitura: guardada, ela seria aplicada por uma leitura
            // posterior (quem sabe em outro repositório, e fechando o card recém-aberto).
            Ok(Err(erro)) => {
                self.contas_thread = None;
                self.escolha_pendente = None;
                crate::log_warn!("contas do gh indisponíveis: {erro}");
                cx.notify();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.contas_thread = None;
                self.escolha_pendente = None;
                cx.notify();
            }
        }
    }

    /// Abre o card da conta do GitHub, ancorado abaixo do chip (canto direito da barra).
    fn abrir_menu_de_contas(&mut self, cx: &mut Context<Self>) {
        if self.git_em_foco().is_none() {
            return;
        }

        // `gh auth login` pode ter acontecido desde o boot, e o card lista todas as contas: relê
        // tudo (com token) em segundo plano.
        self.carregar_contas_gh(true);
        self.overlay = Some(Overlay::ContaDoGitHub {
            left: (self.ui_width - theme::MENU_WIDTH - 8.0).max(8.0),
            top: theme::TITLE_BAR_HEIGHT + 4.0,
        });
        cx.notify();
    }

    /// Fixa (ou solta) a conta do projeto. As abas abertas mantêm a env com que nasceram.
    fn on_conta_action(&mut self, action: ContaAction, cx: &mut Context<Self>) {
        match action {
            ContaAction::Escolher(login) => {
                // Sem token na mão, escolher gravaria uma conta que a próxima aba não consegue
                // usar (e ela nasceria com a ativa, em silêncio). A escolha espera a leitura —
                // anotada com o repositório do card, porque a worktree pode trocar até ela voltar.
                if !self.sessoes_gh.contains_key(&login) {
                    self.escolha_pendente =
                        self.raiz_do_repo_selecionado().map(|raiz| (raiz, login));
                    self.carregar_contas_gh(true);
                    cx.notify();
                    return;
                }
                self.fixar_conta(Some(&login));
            }
            ContaAction::UsarAtiva => self.fixar_conta(None),
            ContaAction::Close => {
                self.escolha_pendente = None;
                self.overlay = None;
                cx.notify();
                return;
            }
        }

        self.overlay = None;
        cx.notify();
    }

    /// Grava a conta do repositório em foco em `github.json` (o token nunca vai para o disco).
    fn fixar_conta(&mut self, login: Option<&str>) {
        let Some(raiz) = self.raiz_do_repo_selecionado() else {
            return;
        };

        self.fixar_conta_em(&raiz, login);
    }

    /// Grava a conta do repositório dado em `github.json`.
    fn fixar_conta_em(&mut self, raiz: &Path, login: Option<&str>) {
        self.contas_por_repo.definir(raiz, login);
        if let Err(erro) = self.contas_por_repo.salvar() {
            crate::log_warn!("github.json não pôde ser gravado: {erro}");
        }
        crate::log_info!(
            "conta do github de {}: {}",
            raiz.display(),
            login.unwrap_or("ativa do gh")
        );
    }

    /// Fecha a escolha que esperava o token: aplica se ele chegou, avisa se o `gh` recusou.
    fn aplicar_escolha_pendente(&mut self, cx: &mut Context<Self>) {
        let Some((raiz, login)) = self.escolha_pendente.take() else {
            return;
        };

        if self.sessoes_gh.contains_key(&login) {
            self.fixar_conta_em(&raiz, Some(&login));
            self.overlay = None;
        } else {
            self.state.last_error = Some(format!(
                "o gh não devolveu token para {login} (rode `gh auth login`)"
            ));
        }

        cx.notify();
    }

    /// Há uma remoção de worktree rodando fora da thread de UI?
    fn apagando_worktree(&self, id: WorktreeId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::ApagarWorktree { id: Some(alvo), .. } if *alvo == id)
        })
    }

    /// Há uma criação de worktree rodando fora da thread de UI?
    fn criando_worktree(&self, repository: RepoId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::CriarWorktree { repository: alvo, .. } if *alvo == repository)
        })
    }

    /// As branches deste repositório estão sendo lidas para abrir o diálogo de worktree nova?
    fn preparando_worktree(&self, repository: RepoId) -> bool {
        self.trabalhos.iter().any(|trabalho| {
            matches!(trabalho, Trabalho::ListarBranches { repository: alvo, .. } if *alvo == repository)
        })
    }

    /// O diálogo aberto está executando a ação confirmada (não fecha nem redigita).
    fn dialogo_em_andamento(&self) -> bool {
        match &self.overlay {
            Some(Overlay::Confirm(Dialog::DeleteWorktree { id, .. })) => {
                self.apagando_worktree(*id)
            }
            Some(Overlay::Confirm(Dialog::NewWorktree { repository, .. })) => {
                self.criando_worktree(*repository)
            }
            _ => false,
        }
    }

    /// Recolhe o que as threads de git terminaram e despacha o resultado na thread de UI.
    fn atender_trabalhos(&mut self, cx: &mut Context<Self>) {
        let mut restantes = Vec::new();
        let mut concluidos = Vec::new();

        for trabalho in self.trabalhos.drain(..) {
            match drenar_trabalho(trabalho) {
                Drenagem::Pendente(trabalho) => restantes.push(trabalho),
                Drenagem::Concluido(concluido) => concluidos.push(concluido),
            }
        }

        self.trabalhos = restantes;
        for concluido in concluidos {
            self.concluir_trabalho(concluido, cx);
        }
    }

    fn concluir_trabalho(&mut self, concluido: TrabalhoConcluido, cx: &mut Context<Self>) {
        match concluido {
            TrabalhoConcluido::ApagarWorktree {
                id,
                nome,
                resultado,
            } => match resultado {
                Ok(()) => {
                    self.status_sucesso = Some((
                        format!("worktree {nome} removida"),
                        Instant::now() + Duration::from_secs(4),
                    ));
                    if let Some(Overlay::Confirm(Dialog::DeleteWorktree { id: alvo, .. })) =
                        &self.overlay
                        && Some(*alvo) == id
                    {
                        self.overlay = None;
                    }
                    self.dispatch(Event::ReloadWorktrees, cx);
                }
                Err(mensagem) => {
                    if let Some(Overlay::Confirm(Dialog::DeleteWorktree { id: alvo, erro, .. })) =
                        &mut self.overlay
                        && Some(*alvo) == id
                    {
                        *erro = Some(mensagem.clone());
                    }
                    self.dispatch(Event::WorktreeDeleteFailed(mensagem), cx);
                }
            },
            TrabalhoConcluido::CriarWorktree {
                repository,
                branch,
                path,
                resultado,
            } => match resultado {
                Ok(()) => {
                    self.status_sucesso = Some((
                        format!("worktree {branch} criada"),
                        Instant::now() + Duration::from_secs(4),
                    ));
                    if let Some(Overlay::Confirm(Dialog::NewWorktree {
                        repository: alvo, ..
                    })) = &self.overlay
                        && *alvo == repository
                    {
                        self.overlay = None;
                    }
                    // O `setup` do repositório roda na primeira aba da worktree nova (`03` §4.1);
                    // só agora a worktree existe de fato, então o prazo começa aqui.
                    self.setup_pendente = Some((path, Instant::now() + SETUP_PRAZO));
                    self.dispatch(Event::ReloadWorktrees, cx);
                }
                Err(mensagem) => {
                    if let Some(Overlay::Confirm(Dialog::NewWorktree {
                        repository: alvo,
                        erro,
                        ..
                    })) = &mut self.overlay
                        && *alvo == repository
                    {
                        *erro = Some(mensagem.clone());
                    }
                    self.dispatch(
                        Event::WorktreeCreateFailed {
                            repository,
                            message: mensagem,
                        },
                        cx,
                    );
                }
            },
            TrabalhoConcluido::ListarBranches { repository, bases } => {
                if self.dialogo_em_andamento()
                    || !self
                        .state
                        .repositories
                        .iter()
                        .any(|repo| repo.id == repository)
                {
                    return;
                }
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_nanos() as u64);
                self.caret = usize::MAX;
                self.confirm(Dialog::NewWorktree {
                    repository,
                    name: core_state::worktree_name(seed),
                    bases,
                    base: 0,
                    intocado: true,
                    erro: None,
                });
                cx.notify();
            }
        }
    }

    /// Linhas da seção `scripts` dos Ajustes: **só os globais** (`scripts.json` da config).
    fn scripts_globais_da_tela(&self) -> Vec<crate::ui::settings::ScriptRow> {
        let palette = *self.palette();
        persistence::scripts::carregar_globais()
            .map(|lido| lido.scripts)
            .unwrap_or_default()
            .into_iter()
            .map(|script| crate::ui::settings::ScriptRow {
                id: script.id.clone(),
                nome: script.nome.clone(),
                tipo: script.tipo.nome(),
                escopo: core_state::Escopo::Global.nome(),
                cor: cor_do_tipo(script.tipo, &palette),
            })
            .collect()
    }

    /// Salva as preferências (o inspetor aberto, por exemplo).
    fn salvar_settings(&mut self) {
        if let Err(erro) = self.settings.save() {
            crate::log_warn!("configuração não foi gravada: {erro}");
        }
    }
}

impl Drop for Root {
    /// Fechar a janela grava o que ficou pendente do debounce.
    fn drop(&mut self) {
        // Fechar antes do debounce vencer não pode perder a largura arrastada nem o colapso
        // clicado.
        self.save_sidebar_width();
        self.save_inspector_width();
        if repositorios_abertos(&self.state) != self.expanded_saved {
            self.salvar_rotas();
        }

        if !self.pending_save || !self.estado_gravavel {
            return;
        }

        if let Err(erro) = self.snapshot_estado().salvar() {
            crate::log_warn!("estado não pôde ser gravado ao sair: {erro}");
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inicio_render = std::time::Instant::now();
        self.measure_frame();
        // A célula é medida na fonte real: é ela que define colunas da PTY, desenho, mouse e
        // seleção. A métrica só muda com o tamanho da fonte — medir a cada quadro custava o
        // `resolve_font` (hash da família e dos fallbacks) e o `advance` sem necessidade.
        if self.cell_font_size != Some(self.font_size) {
            self.cell = cell_metrics(window, self.font_size);
            self.cell_font_size = Some(self.font_size);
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
                        move |_, _, cx| {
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
            .child(status_bar(&palette, self.status_line(), self.fps_line()))
            // `deferred` garante que a camada modal pinte por cima da sidebar e do painel.
            .children(overlay_element.map(gpui::deferred));

        self.t_render = inicio_render.elapsed().as_secs_f32() * 1000.0;
        elemento
    }
}

impl Root {
    fn status_line(&self) -> SharedString {
        if let Some(error) = &self.state.last_error {
            return format!("erro: {error}").into();
        }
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
    fn fps_line(&self) -> Option<(String, u32)> {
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
    fn overlay_element(&self, window: &mut Window, cx: &Context<Self>) -> Option<AnyElement> {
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
                let itens = self.itens_da_paleta();
                let visiveis = self.paleta_visiveis(consulta, *categoria);
                let linhas: Vec<LinhaDaPaleta> = visiveis
                    .iter()
                    .take(theme::PALETTE_MAX_ITENS)
                    .map(|indice| {
                        let item = &itens[*indice].item;
                        LinhaDaPaleta {
                            titulo: item.titulo.clone(),
                            subtitulo: item.subtitulo.clone(),
                            atalho: item.atalho.clone(),
                            habilitada: item.habilitada,
                        }
                    })
                    .collect();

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
            Overlay::Confirm(dialog) => self.confirm_element(dialog, &palette, cx),
        }
    }

    /// Popover com as notificações de uma worktree (`02` §2.3).
    fn notificacoes_popover_element(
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
    fn confirm_element(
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
                let rotulo = if apagando { "Apagando…" } else { "Apagar" };
                let mut props = DialogProps::new("apagar worktree", &message, rotulo);
                props.confirmacao = Variante::Danger;
                props.confirm_loading = apagando;
                props.error = erro.clone().map(SharedString::from);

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
                bases,
                base,
                erro,
                ..
            } => {
                let repository = *repository;
                let criando = self.criando_worktree(repository);
                // O `▏` marca o cursor de verdade: desenhado no fim de tudo, o `←`/`→` mentiria.
                // Enquanto cria, o cursor não pisca: o campo está bloqueado.
                let message = if criando {
                    format!("branch: {name}")
                } else {
                    let (antes, depois) = texto::dividir(name, self.caret);
                    format!("branch: {antes}▏{depois}")
                };
                let escolhida = bases.get(*base).map_or("HEAD", String::as_str);

                let rotulo = if criando { "Criando…" } else { "Criar" };
                let mut props = DialogProps::new("nova worktree", &message, rotulo);
                props.confirm_loading = criando;
                props.error = erro.clone().map(SharedString::from);
                props.body = Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(format!("base: {escolhida} (↑↓ escolhe)")),
                        )
                        .child(bases.iter().enumerate().fold(
                            lista(palette, "nova-worktree"),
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
                                        if let Some(Dialog::NewWorktree { base, erro, .. }) =
                                            this.confirm_dialog_mut()
                                        {
                                            *base = indice;
                                            *erro = None;
                                            cx.notify();
                                        }
                                    }),
                                ))
                            },
                        ))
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

                let mut props = DialogProps::new("remover repositório", &message, "Remover");
                props.confirmacao = Variante::Danger;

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
        }
    }

    fn ask_remove_repository(&mut self, id: RepoId, cx: &mut Context<Self>) {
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

    fn confirm_new_worktree(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::NewWorktree {
            repository,
            name,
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

        self.create_worktree_named(repository, name, base, cx);
    }

    fn confirm_remove_repository(&mut self, id: RepoId, cx: &mut Context<Self>) {
        self.overlay = None;
        self.dispatch(Event::RemoveRepository(id), cx);
    }

    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        if self.dialogo_em_andamento() {
            return;
        }
        self.overlay = None;
        cx.notify();
    }

    /// Abre (ou fecha) o menu principal.
    fn open_menu(&mut self, cx: &mut Context<Self>) {
        self.overlay = match self.overlay {
            Some(Overlay::Menu) => None,
            _ => Some(Overlay::Menu),
        };
        cx.notify();
    }

    /// Abre o "Sobre".
    fn open_about(&mut self, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::About);
        cx.notify();
    }

    /// Abre a tela de Configurações.
    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.path_draft = self
            .settings
            .default_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        self.overlay = Some(Overlay::Settings {
            section: Section::default(),
            editing_path: false,
            capturing: None,
        });
        cx.notify();
    }

    /// Fecha a camada modal aberta.
    fn close_overlay(&mut self, cx: &mut Context<Self>) {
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
        if editando_caminho {
            self.commit_default_path(cx);
        }

        self.overlay = None;
        if capturing {
            keymap::apply(cx, &self.settings.shortcuts);
        }
        cx.notify();
    }

    /// Espera a combinação do atalho. Os bindings ficam zerados enquanto isso: senão a tecla
    /// apertada dispararia a ação antiga (Ctrl+T criaria uma aba em vez de virar atalho).
    fn start_capture(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        cx.clear_key_bindings();
        if let Some(Overlay::Settings { capturing, .. }) = &mut self.overlay {
            *capturing = Some(shortcut);
        }
        cx.notify();
    }

    /// Sai da captura e devolve os atalhos ao keymap.
    fn end_capture(&mut self, cx: &mut Context<Self>) {
        if let Some(Overlay::Settings { capturing, .. }) = &mut self.overlay {
            *capturing = None;
        }
        keymap::apply(cx, &self.settings.shortcuts);
        cx.notify();
    }

    /// Tecla apertada durante a captura: Esc cancela, Backspace volta ao padrão, o resto vira chord.
    fn capture_key(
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
                    self.state.last_error = Some("o atalho precisa de Ctrl ou Alt".to_owned());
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
    fn on_menu_action(&mut self, action: MenuAction, cx: &mut Context<Self>) {
        match action {
            MenuAction::About => self.open_about(cx),
            MenuAction::Settings => self.open_settings(cx),
            MenuAction::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
                self.close_overlay(cx);
            }
            MenuAction::Palette => self.abrir_paleta(None, cx),
            MenuAction::Notificacoes => self.alternar_inspetor(Painel::Notificacoes, cx),
            MenuAction::Close => self.close_overlay(cx),
        }
    }

    /// O que o card de opções da linha pediu.
    fn on_linha_action(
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
    fn on_repo_action(&mut self, repository: RepoId, action: RepoAction, cx: &mut Context<Self>) {
        self.overlay = None;

        match action {
            RepoAction::NovaWorktree => self.create_worktree(repository, cx),
            RepoAction::Remover => self.ask_remove_repository(repository, cx),
            RepoAction::Close => cx.notify(),
        }
    }

    /// O que a tela de Configurações pediu.
    fn on_settings_action(&mut self, action: SettingsAction, cx: &mut Context<Self>) {
        match action {
            SettingsAction::Back => self.close_overlay(cx),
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
            SettingsAction::GerenciarScriptsGlobais => self.abrir_gerenciador_global(cx),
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
                if let Some(raiz) = self.raiz_do_repo_selecionado() {
                    match persistence::scripts::salvar(&raiz, &[]) {
                        Ok(()) => {
                            let caminho = persistence::scripts::caminho_do_repo(&raiz);
                            let exemplo = persistence::scripts::exemplo();
                            if let Err(erro) = persistence::arquivo::escrever(&caminho, &exemplo) {
                                self.state.last_error = Some(format!("scripts: {erro}"));
                            } else if let Some(repo) = self.repo_selecionado() {
                                let eventos = self.run(Command::LoadScripts {
                                    repository: repo,
                                    raiz,
                                });
                                self.dispatch_many(eventos, cx);
                            }
                        }
                        Err(erro) => {
                            self.state.last_error = Some(format!("scripts: {erro}"));
                        }
                    }
                }
                cx.notify();
            }
            SettingsAction::Section(section) => {
                // Trocar de seção também grava o que estava sendo digitado.
                if self.editing_manager {
                    self.editing_manager = false;
                    self.commit_manager();
                }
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
                    terminal.set_colors(palette.terminal_fg, palette.terminal_bg);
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
                if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
                    *editing_path = true;
                }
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
        }
    }

    /// Relê o disco: quais agentes existem e o que já está instalado.
    fn recarregar_agentes(&mut self, cx: &mut Context<Self>) {
        self.agentes = linhas_de_agentes();
        cx.notify();
    }

    /// A tela de Configurações com o estado atual.
    fn settings_view(&self, cx: &Context<Self>) -> AnyElement {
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
                cursor: self.blink_on,
                caret: self.caret,
                show_fps: self.settings.show_fps,
                log_filter: self.log_filter,
                logs: &self.logs_snapshot(),
                log_scroll: &self.log_scroll,
                shortcuts: &self.settings.shortcuts,
                capturing,
                agentes: &self.agentes,
                agent_presence_badges: self.settings.agent_presence_badges,
                in_app_notifications: self.settings.in_app_notifications,
                mute_notifications_for_active_surface: self
                    .settings
                    .mute_notifications_for_active_surface,
                rich_agent_notifications: self.settings.rich_agent_notifications,
                resume_sessions: self.settings.resume_sessions,
                notification_retention: self.settings.notification_retention,
                scripts: &self.scripts_globais_da_tela(),
                scripts_globais_path: persistence::scripts::caminho_global().map_or_else(
                    || "sem diretório de configuração".to_owned(),
                    |caminho| caminho.display().to_string(),
                ),
            },
            move |action, _, cx| {
                weak.update(cx, |root, cx| root.on_settings_action(action, cx))
                    .ok();
            },
        )
        .into_any_element()
    }

    /// Grava o comando do gerenciador digitado (vazio = padrão do sistema).
    fn commit_manager(&mut self) {
        let comando = self.manager_draft.trim().to_owned();
        self.settings.file_manager = (!comando.is_empty()).then_some(comando);
        self.save_settings();
    }

    /// Grava o caminho padrão digitado (vazio = home) e sai da edição.
    fn commit_default_path(&mut self, cx: &mut Context<Self>) {
        let draft = self.path_draft.trim().to_owned();
        self.settings.default_path = (!draft.is_empty()).then(|| std::path::PathBuf::from(&draft));

        if let Some(Overlay::Settings { editing_path, .. }) = &mut self.overlay {
            *editing_path = false;
        }

        self.save_settings();
        cx.notify();
    }

    /// Abre uma confirmação no lugar do overlay atual.
    fn confirm(&mut self, dialog: Dialog) {
        self.overlay = Some(Overlay::Confirm(dialog));
    }

    /// A confirmação aberta, se for o caso.
    fn confirm_dialog(&self) -> Option<Dialog> {
        match self.overlay.as_ref()? {
            Overlay::Confirm(dialog) => Some(dialog.clone()),
            _ => None,
        }
    }

    /// A confirmação aberta, para edição do nome da branch.
    fn confirm_dialog_mut(&mut self) -> Option<&mut Dialog> {
        match self.overlay.as_mut()? {
            Overlay::Confirm(dialog) => Some(dialog),
            _ => None,
        }
    }

    fn ask_delete(&mut self, id: WorktreeId, cx: &mut Context<Self>) {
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

    fn confirm_delete(&mut self, id: WorktreeId, cx: &mut Context<Self>) {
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
    fn create_worktree(&mut self, repository: RepoId, cx: &mut Context<Self>) {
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
    fn create_worktree_named(
        &mut self,
        repository: RepoId,
        branch: String,
        base: String,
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

    fn content(&mut self, cx: &Context<Self>) -> impl IntoElement {
        let palette = *self.palette();
        let mut row = div().relative().flex().flex_row().flex_1().min_h(px(0.0));

        // Com inspetor sobreposto a sidebar não cabe: escondê-la devolve largura ao terminal
        // sem mudar a preferência do usuário (ela volta quando o painel fecha).
        let largura_sidebar = if self.sidebar_visible {
            self.sidebar_width + theme::DIVIDER
        } else {
            0.0
        };
        let largura_workspace = (self.ui_width - largura_sidebar).max(0.0);
        let inspetor_sobreposto = self.inspector.is_some()
            && largura_workspace
                < theme::WORKSPACE_MIN_WIDTH + self.inspector_width + theme::DIVIDER;
        let sidebar_visivel = self.sidebar_visible && !inspetor_sobreposto;

        if sidebar_visivel {
            row = row.child(self.sidebar_element(cx)).child(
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

        let layout = self.state.layout.clone();
        row = row.child(self.layout_element(&layout, cx));

        if let Some(painel) = self.inspector {
            let linhas: Vec<NotificacaoLinha> = self
                .state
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
                .collect();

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
                            root.salvar_settings();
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
                        InspectorAction::Abrir(id) => {
                            root.dispatch(Event::AbrirNotificacao(id), cx)
                        }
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
                                this.salvar_settings();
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

    fn sidebar_element(&self, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();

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
                div()
                    .invisible()
                    .group_hover("section-header", |style| style.visible())
                    .child(icon_button_with_hint(
                        &palette,
                        gpui::ElementId::Name(format!("section-menu-{}", repo_id.get()).into()),
                        IconName::Ellipsis,
                        "Opções do repositório",
                        cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.open_repo_menu(repo_id, window, cx);
                        }),
                    ))
                    .into_any_element(),
            );

            if repository.kind == RepoKind::Git {
                let preparando = self.preparando_worktree(repo_id);
                header_actions.push(
                    div()
                        .invisible()
                        .group_hover("section-header", |style| style.visible())
                        .child(icon_button_with_hint_loading(
                            &palette,
                            gpui::ElementId::Name(
                                format!("section-new-worktree-{}", repo_id.get()).into(),
                            ),
                            IconName::Plus,
                            if preparando {
                                "Carregando branches…"
                            } else {
                                "Nova worktree"
                            },
                            preparando,
                            cx.listener(move |this, _, _, cx| this.create_worktree(repo_id, cx)),
                        ))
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
                    rows.push(self.worktree_row(&palette, repository, worktree, cx));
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
    fn worktree_row(
        &self,
        palette: &Palette,
        repository: &Repository,
        worktree: &Worktree,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = worktree.id;
        let archived = worktree.archived;
        let selected = self.state.selected_worktree == Some(id);
        let chave = id.get().to_string();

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
                let nao_lidas = self.state.notificacoes.nao_lidas_do_agente(id, &agente.id);
                actions.push(
                    agent_badge::marca(palette, chave.clone(), agente, nao_lidas > 0)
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
        let nao_lidas = self.state.notificacoes.nao_lidas(Some(id));
        if nao_lidas > 0 {
            actions.push(
                notificacoes_ui::ponto(
                    palette,
                    chave.clone(),
                    nao_lidas,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.notificacoes_popover =
                            (this.notificacoes_popover != Some(id)).then_some(id);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            );
        }

        // As ações da linha (fixar, arquivar, copiar, apagar) vivem no card do `⋯`, que só
        // aparece com o mouse na linha ou nela selecionada (`02` §2.3).
        let mut menu = div()
            .invisible()
            .group_hover("worktree-row", |style| style.visible());
        if selected {
            menu = menu.visible();
        }
        actions.push(
            menu.child(icon_button_with_hint(
                palette,
                gpui::ElementId::Name(format!("worktree-menu-{chave}").into()),
                IconName::Ellipsis,
                "Opções da worktree",
                cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.open_linha_menu(id, window, cx);
                }),
            ))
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
            format!("worktree-row-{chave}"),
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
    fn open_linha_menu(&mut self, worktree: WorktreeId, window: &Window, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::MenuDaLinha {
            worktree,
            top: f32::from(window.mouse_position().y),
        });
        cx.notify();
    }

    /// Abre o card de opções do projeto, ancorado na altura do clique.
    fn open_repo_menu(&mut self, repository: RepoId, window: &Window, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::MenuDoRepo {
            repository,
            top: f32::from(window.mouse_position().y),
        });
        cx.notify();
    }

    /// Abre o menu de contexto do terminal no ponteiro do clique direito.
    fn abrir_menu_do_terminal(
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
    fn on_terminal_action(&mut self, pane: PaneId, action: TerminalAction, cx: &mut Context<Self>) {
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
    fn menu_left(&self) -> f32 {
        self.sidebar_width + 6.0
    }

    /// Layout de uma worktree (a ativa mora no `State::layout`).
    fn layout_da_worktree(&self, id: WorktreeId) -> Option<&Layout> {
        if Some(id) == self.state.selected_worktree {
            return Some(&self.state.layout);
        }

        self.state.layouts.get(&id)
    }

    /// Abre o seletor de diretórios e adiciona o que for escolhido.
    fn pick_repository(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
    fn layout_element(&mut self, layout: &Layout, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();

        match layout {
            Layout::Pane(pane) => self.pane_element(pane, cx),
            Layout::Split(split) => {
                let first = self.layout_element(&split.first, cx);
                let second = self.layout_element(&split.second, cx);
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

    fn pane_element(&mut self, pane: &Pane, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();
        let shortcuts = &self.settings.shortcuts;
        let new_tab_hint = format!("nova aba ({})", shortcuts.chord(Shortcut::NewTab));
        let split_right_hint = format!(
            "dividir à direita ({})",
            shortcuts.chord(Shortcut::SplitRight)
        );
        let split_down_hint = format!("dividir abaixo ({})", shortcuts.chord(Shortcut::SplitDown));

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
                                        format!("aba-{}", id.get()),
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
                format!("fechar aba ({})", shortcuts.chord(Shortcut::CloseTab)),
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
                gpui::ElementId::Name(format!("pane-new-tab-{}", pane_id.get()).into()),
                IconName::Plus,
                new_tab_hint,
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::NewTab(pane_id), cx);
                }),
            ),
            icon_button_with_hint(
                &palette,
                gpui::ElementId::Name(format!("pane-split-right-{}", pane_id.get()).into()),
                IconName::SplitRight,
                split_right_hint,
                cx.listener(move |this, _, _, cx| {
                    this.dispatch(Event::SplitPane(pane_id, Axis::Horizontal), cx);
                }),
            ),
            icon_button_with_hint(
                &palette,
                gpui::ElementId::Name(format!("pane-split-down-{}", pane_id.get()).into()),
                IconName::SplitDown,
                split_down_hint,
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

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .border_1()
            .border_color(border)
            .child(tab_strip(&palette, tabs, actions))
            .child(self.pane_content(pane, cx))
            .into_any_element()
    }
}

/// Mensagem desenhada no lugar do terminal (painel vazio ou PTY que não subiu).
fn pane_message(palette: &Palette, text: &str) -> impl IntoElement {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .text_sm()
        .text_color(rgb(palette.text_muted))
        .child(SharedString::from(text.to_owned()))
}

/// Abre a janela principal com a view raiz.
/// Abre uma janela do app sem herdar o terminal de quem chamou (é o `arapua open` sem instância).
pub fn abrir_janela(url: Option<String>) {
    let Ok(binario) = std::env::current_exe() else {
        eprintln!("arapua: não consegui descobrir o binário do app");
        return;
    };

    let mut comando = std::process::Command::new(binario);
    // A URL vai pelo ambiente: em `argv` ela seria modo CLI e voltaria para cá em laço.
    if let Some(url) = url {
        comando.env("ARAPUA_DEEPLINK", url);
    }
    comando
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    if let Err(erro) = comando.spawn() {
        eprintln!("arapua: falha ao abrir a janela: {erro}");
    }
}

pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1100.0), px(720.0)), cx);

    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(640.0), px(400.0))),
            window_decorations: Some(WindowDecorations::Client),
            titlebar: Some(TitlebarOptions {
                title: Some("arapua".into()),
                ..Default::default()
            }),
            app_id: Some("arapua".to_owned()),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("arapua");
            let handle = window.window_handle();
            let root = cx.new(Root::new);
            root.update(cx, |root, cx| {
                root.window = Some(handle);
                // URL recebida no boot (navegador com o app fechado): só agora existe janela.
                root.despachar_pendente(cx);
            });
            // Atalhos: os padrões já com o que a configuração trocou.
            root.update(cx, |root, cx| {
                keymap::apply(cx, &root.settings.shortcuts);
            });
            window.focus(&root.read(cx).focus);

            // Tema `sistema`: repinta quando o SO troca claro/escuro.
            let weak = root.downgrade();
            let subscription = window.observe_window_appearance(move |_, cx| {
                weak.update(cx, |_, cx| cx.notify()).ok();
            });
            root.update(cx, |root, _| {
                root.appearance_subscription = Some(subscription);
            });

            root
        },
    )
    .expect("falha ao abrir a janela principal");
}

/// Converte a área do painel em células, com a métrica medida na fonte do terminal.
///
/// Desconta o padding interno do terminal. O desenho usa a mesma largura de célula (comprimindo
/// cada glifo na coluna), então a PTY e a tela nunca discordam.
fn grid_size(width: f32, height: f32, cell: CellMetrics) -> (u16, u16) {
    let padding = theme::TERMINAL_PADDING * 2.0;
    let cell_width = cell.width.max(1.0);
    let cell_height = cell.height.max(1.0);
    let cols = ((width - padding) / cell_width)
        .floor()
        .max(1.0)
        .min(f32::from(u16::MAX)) as u16;
    let rows = ((height - padding) / cell_height)
        .floor()
        .max(1.0)
        .min(f32::from(u16::MAX)) as u16;
    (cols, rows)
}

/// Tamanho em células do painel que tem a aba, quando o painel já foi medido pelo layout.
///
/// Serve para a retomada de sessão nascer no tamanho certo: o `zmx` reflui a tela e a PTY para o
/// tamanho do cliente que anexa, então um cliente 80×24 corta a tela em 80 colunas.
fn tamanho_do_painel(
    state: &State,
    bounds: &HashMap<u64, gpui::Bounds<gpui::Pixels>>,
    cell: CellMetrics,
    tab: TabId,
) -> Option<(u16, u16)> {
    let pane = std::iter::once(&state.layout)
        .chain(state.layouts.values())
        .flat_map(Layout::panes)
        .find(|pane| pane.tabs.iter().any(|aba| aba.id == tab))?;
    let bounds = bounds.get(&pane.id.get())?;

    Some(grid_size(
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
        cell,
    ))
}

impl Root {
    /// Leva o tamanho medido no layout para a PTY e para a tela de cada painel.
    ///
    /// Os dois precisam ter o mesmo tamanho: TUIs (pi, lazydocker, btop) desenham com
    /// posicionamento absoluto e qualquer divergência quebra as molduras.
    fn apply_pending_sizes(&mut self) {
        let inicio = std::time::Instant::now();
        self.redimensionar_paineis();
        self.t_resize = inicio.elapsed().as_secs_f32() * 1000.0;
    }

    /// Corpo do `apply_pending_sizes`, separado para medir o custo inteiro.
    fn redimensionar_paineis(&mut self) {
        if self.pane_bounds.borrow().is_empty() {
            return;
        }

        let cell = self.cell;
        let cell_width_px = cell.width.round() as u32;
        let cell_height_px = cell.height.round() as u32;

        let sizes: Vec<(u64, (u16, u16))> = self
            .pane_bounds
            .borrow()
            .iter()
            .map(|(pane, bounds)| {
                (
                    *pane,
                    grid_size(
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                        cell,
                    ),
                )
            })
            .collect();

        // O tamanho mudou? Marca a hora; o reflow só acontece depois que ele assenta.
        let agora = std::time::Instant::now();
        if sizes != self.last_sizes {
            self.last_sizes = sizes.clone();
            self.sizes_changed_at = Some(agora);
        }

        // Divisor ainda em movimento: reflowar a cada passo trava o arrasto (medido: ~26 ms por
        // reflow com TUI cheia). Parou de mover — solto ou não — pode reflowar.
        let movendo = self
            .drag_moved_at
            .is_some_and(|quando| agora.duration_since(quando) < RESIZE_SETTLE);
        if movendo {
            return;
        }

        // Janela (ou tecla de redimensionar) ainda em movimento: espera parar.
        if self
            .sizes_changed_at
            .is_some_and(|quando| agora.duration_since(quando) < RESIZE_SETTLE)
        {
            return;
        }

        for pane in self.state.layout.panes() {
            let Some((cols, rows)) = sizes
                .iter()
                .find(|(id, _)| *id == pane.id.get())
                .map(|(_, size)| *size)
            else {
                continue;
            };

            for tab in &pane.tabs {
                if let Some(terminal) = self.terminals.get_mut(&tab.id.get()) {
                    // Tamanho igual não faz nada (nem ioctl na PTY, nem SIGWINCH no shell).
                    if terminal.resize(cols, rows, cell_width_px, cell_height_px) {
                        crate::log_debug!(
                            "pty {}x{} (célula {cell_width_px}x{cell_height_px} px)",
                            cols,
                            rows
                        );
                    }
                }
            }
        }
    }

    /// Modificadores do GPUI nos do ghostty (para reportar ao app).
    fn mouse_mods(modifiers: gpui::Modifiers) -> ghostty_vt::key::Mods {
        let mut mods = ghostty_vt::key::Mods::empty();
        mods.set(ghostty_vt::key::Mods::SHIFT, modifiers.shift);
        mods.set(ghostty_vt::key::Mods::ALT, modifiers.alt);
        mods.set(ghostty_vt::key::Mods::CTRL, modifiers.control);
        mods
    }

    /// Repassa um evento de mouse ao app da aba, quando ele pede mouse (Shift fura: seleção local).
    fn forward_mouse(
        &mut self,
        pane: PaneId,
        action: ghostty_vt::mouse::Action,
        button: Option<ghostty_vt::mouse::Button>,
        position: gpui::Point<gpui::Pixels>,
        mods: gpui::Modifiers,
    ) -> bool {
        let Some((linha, coluna)) = self.cell_at(pane, position) else {
            return false;
        };
        let Some(tab) = self.state.layout.pane(pane).and_then(|pane| pane.selected) else {
            return false;
        };

        let cell = (self.cell.width, self.cell.height);
        let Some(terminal) = self.terminal_for(tab) else {
            return false;
        };
        if !repassar_mouse(mods.shift, terminal.mouse_tracking()) {
            return false;
        }

        terminal.mouse(action, button, coluna, linha, Self::mouse_mods(mods), cell)
    }

    /// Célula (linha, coluna) sob uma posição do mouse, no painel dado.
    fn cell_at(&self, pane: PaneId, position: gpui::Point<gpui::Pixels>) -> Option<(u16, u16)> {
        let bounds = *self.pane_bounds.borrow().get(&pane.get())?;
        let cell = self.cell;
        let x = f32::from(position.x - bounds.origin.x) - theme::TERMINAL_PADDING;
        let y = f32::from(position.y - bounds.origin.y) - theme::TERMINAL_PADDING;
        if x < 0.0 || y < 0.0 {
            return None;
        }
        Some((
            (y / cell.height.max(1.0)).floor() as u16,
            (x / cell.width.max(1.0)).floor() as u16,
        ))
    }

    /// Copia a seleção da aba focada.
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some(texto) = self.selecao_texto() else {
            return;
        };

        cx.write_to_clipboard(gpui::ClipboardItem::new_string(texto));
    }

    /// Texto da seleção da aba focada. A seleção mora no `Terminal` (presa ao texto), então
    /// rolar ou redimensionar não copia o que está embaixo dela agora.
    fn selecao_texto(&mut self) -> Option<String> {
        let tab = self.focused_tab()?;

        self.terminal_for(tab)?.selecao_texto()
    }

    /// Abandona a seleção da aba focada.
    fn limpar_selecao(&mut self) {
        if let Some(tab) = self.focused_tab()
            && let Some(terminal) = self.terminal_for(tab)
        {
            terminal.limpar_selecao();
        }
    }

    fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let Some(terminal) = self.terminal_for(tab) else {
            return;
        };

        // `paste` respeita o *bracketed paste* que o app pediu (sem isso, colar um trecho com
        // quebras de linha executa os comandos no shell).
        terminal.paste(&text);
        terminal.scroll_to_bottom();
        cx.notify();
    }

    /// Texto colado pronto para um campo de uma linha.
    ///
    /// Quebra de linha no meio viraria comando truncado e o `\t` quebraria o JSON do script: os dois
    /// viram espaço.
    #[must_use]
    fn normalizar_colagem(texto: &str) -> Option<String> {
        let texto = texto.replace(['\n', '\r', '\t'], " ");
        let texto = texto.trim().to_owned();
        (!texto.is_empty()).then_some(texto)
    }

    /// Texto da área de transferência, quando é uma colagem (Ctrl+V) e o campo aceita.
    ///
    /// Os campos de texto do app são `String` + teclado: sem isto, `Ctrl+V` não faz nada e o nome
    /// do comando (que costuma vir copiado de outro lugar) teria de ser digitado à mão.
    fn colagem(keystroke: &gpui::Keystroke, cx: &mut Context<Self>) -> Option<String> {
        let colando = keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && keystroke.key.eq_ignore_ascii_case("v");
        if !colando {
            return None;
        }

        let texto = cx.read_from_clipboard().and_then(|item| item.text())?;
        Self::normalizar_colagem(&texto)
    }

    /// Se o clique/arrasto deixou uma seleção de mais de uma célula.
    fn has_selection(&mut self) -> bool {
        self.focused_tab()
            .and_then(|tab| self.terminal_for(tab))
            .is_some_and(terminal::Terminal::tem_selecao)
    }

    fn pane_content(&mut self, pane: &Pane, cx: &Context<Self>) -> AnyElement {
        let palette = *self.palette();

        let pane_id = pane.id;
        let focus = cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
            this.dispatch(Event::FocusPane(pane_id), cx);

            let botao = botao_de(event.button);
            if this.forward_mouse(
                pane_id,
                ghostty_vt::mouse::Action::Press,
                botao,
                event.position,
                event.modifiers,
            ) {
                this.limpar_selecao();
                return;
            }

            // Clique inicia uma nova seleção (arrastar amplia em on_mouse_move).
            if let (Some((linha, coluna)), Some(tab)) = (
                this.cell_at(pane_id, event.position),
                this.state.layout.pane(pane_id).and_then(|p| p.selected),
            ) && let Some(terminal) = this.terminal_for(tab)
            {
                terminal.selecionar_de(linha, coluna);
                cx.notify();
            }
        });
        let drag = cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
            if let Some(botao) = event.pressed_button.and_then(botao_de)
                && this.forward_mouse(
                    pane_id,
                    ghostty_vt::mouse::Action::Motion,
                    Some(botao),
                    event.position,
                    event.modifiers,
                )
            {
                return;
            }

            if event.pressed_button != Some(gpui::MouseButton::Left) {
                return;
            }
            // Sem seleção em andamento `selecionar_ate` não faz nada: não há arrasto a estender.
            if let (Some((linha, coluna)), Some(tab)) = (
                this.cell_at(pane_id, event.position),
                this.state.layout.pane(pane_id).and_then(|p| p.selected),
            ) && let Some(terminal) = this.terminal_for(tab)
            {
                terminal.selecionar_ate(linha, coluna);
                cx.notify();
            }
        });

        let (content, mouse_do_app) = match pane.selected {
            Some(tab) => {
                let cell = self.cell;
                let font_size = self.font_size;
                let focused = self.state.focused == Some(pane.id);
                let blink_on = self.blink_on;
                let images = self.images.clone();
                let desenhos = self.desenhos.clone();
                let tab_id = tab.get();

                match self.terminal_for(tab) {
                    Some(terminal) => (
                        terminal_view(
                            &palette,
                            terminal.grid(),
                            font_size,
                            cell,
                            focused,
                            blink_on,
                            images,
                            desenhos,
                            tab_id,
                        )
                        .into_any_element(),
                        terminal.mouse_tracking(),
                    ),
                    None => (
                        pane_message(&palette, "não foi possível abrir o terminal")
                            .into_any_element(),
                        false,
                    ),
                }
            }
            None => (
                pane_message(&palette, "painel vazio").into_any_element(),
                false,
            ),
        };

        let bounds_map = self.pane_bounds.clone();
        let measured = pane_id.get();
        let mut pane = div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .bg(rgb(palette.terminal_bg));
        // O app da aba pediu mouse (`?1000h`…)? Então o que está na grade é UI dele: ponteiro de
        // seta, e seleção de texto vira Shift. Sem mouse, a interação da grade é selecionar.
        if !mouse_do_app {
            pane = pane.cursor_text();
        }
        // Botão direito: menu de contexto no ponteiro (`02` §3.4). Shift fura, como fura o
        // arrasto e a roda — quem precisa do clique direito no app da aba tem essa válvula.
        let contexto = cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
            this.dispatch(Event::FocusPane(pane_id), cx);

            if event.modifiers.shift {
                let mods = gpui::Modifiers {
                    shift: false,
                    ..event.modifiers
                };
                if this.forward_mouse(
                    pane_id,
                    ghostty_vt::mouse::Action::Press,
                    Some(ghostty_vt::mouse::Button::Right),
                    event.position,
                    mods,
                ) {
                    return;
                }
            }

            this.abrir_menu_do_terminal(pane_id, event.position, window, cx);
        });

        pane.on_mouse_down(gpui::MouseButton::Left, focus)
            .on_mouse_down(gpui::MouseButton::Right, contexto)
            .on_mouse_move(drag)
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseUpEvent, _, cx| {
                    if this.forward_mouse(
                        pane_id,
                        ghostty_vt::mouse::Action::Release,
                        Some(ghostty_vt::mouse::Button::Left),
                        event.position,
                        event.modifiers,
                    ) {
                        cx.notify();
                    }
                }),
            )
            .child(content)
            .on_scroll_wheel(
                cx.listener(move |this, event: &gpui::ScrollWheelEvent, _, cx| {
                    let delta = match event.delta {
                        gpui::ScrollDelta::Pixels(pixels) => {
                            (f32::from(pixels.y) / this.cell.height.max(1.0)).round() as isize
                        }
                        gpui::ScrollDelta::Lines(lines) => lines.y as isize,
                    };

                    if delta == 0 {
                        return;
                    }

                    // Roda para cima mostra o passado: viewport desce? Não — sobe (delta negativo).
                    let Some(tab) = this
                        .state
                        .layout
                        .pane(pane_id)
                        .and_then(|pane| pane.selected)
                    else {
                        return;
                    };

                    let celula = this.cell;
                    let alvo = this.cell_at(pane_id, event.position);
                    let mods = Self::mouse_mods(event.modifiers);
                    let Some(terminal) = this.terminal_for(tab) else {
                        return;
                    };

                    // TUI com mouse ligado (btop, lazygit, pi) espera a roda como evento; sem
                    // mouse ligado — ou com Shift —, a roda percorre o histórico.
                    if repassar_mouse(event.modifiers.shift, terminal.mouse_tracking()) {
                        let Some((linha, coluna)) = alvo else {
                            return;
                        };
                        let botao = if delta > 0 {
                            Some(ghostty_vt::mouse::Button::Four)
                        } else {
                            Some(ghostty_vt::mouse::Button::Five)
                        };

                        for _ in 0..delta.abs().min(MAX_WHEEL_STEPS) {
                            terminal.mouse(
                                ghostty_vt::mouse::Action::Press,
                                botao,
                                coluna,
                                linha,
                                mods,
                                (celula.width, celula.height),
                            );
                        }
                    } else {
                        terminal.scroll(-delta * 3);
                    }

                    cx.notify();
                }),
            )
            .on_children_prepainted(move |bounds, _, _| {
                // O conteúdo do painel é o último filho pintado: a área dele é a grade.
                if let Some(bounds) = bounds.last() {
                    bounds_map.borrow_mut().insert(measured, *bounds);
                }
            })
            .into_any_element()
    }
}

/// O evento de mouse é do app da aba? Com Shift não: Shift é seleção local (Ghostty/kitty) e
/// devolve o arrasto e a roda para a UI mesmo com o TUI pedindo mouse.
fn repassar_mouse(shift: bool, pediu_mouse: bool) -> bool {
    pediu_mouse && !shift
}

/// Botão do GPUI no vocabulário do ghostty (`None` é botão que o protocolo não reporta).
fn botao_de(button: gpui::MouseButton) -> Option<ghostty_vt::mouse::Button> {
    match button {
        gpui::MouseButton::Left => Some(ghostty_vt::mouse::Button::Left),
        gpui::MouseButton::Middle => Some(ghostty_vt::mouse::Button::Middle),
        gpui::MouseButton::Right => Some(ghostty_vt::mouse::Button::Right),
        _ => None,
    }
}

/// Caractere digitado por uma tecla, quando existe (layout com acento incluído). `key` não serve
/// de reserva: numa tecla morta em composição o GPUI deixa ali o palpite ASCII do keycode físico.
fn typed_char(keystroke: &gpui::Keystroke) -> Option<String> {
    keystroke.key_char.clone()
}

/// Converte o `Keystroke` do GPUI no chord puro que a crate `terminal` entende.
fn chord_of(keystroke: &gpui::Keystroke) -> terminal::KeyChord {
    terminal::KeyChord {
        key: keystroke.key.clone(),
        key_char: keystroke.key_char.clone(),
        control: keystroke.modifiers.control,
        shift: keystroke.modifiers.shift,
        alt: keystroke.modifiers.alt,
    }
}

/// Base padrão das worktrees criadas pelo app (`~/.arapua/repos`).
fn worktrees_base_directory() -> std::path::PathBuf {
    std::env::var_os("HOME").map_or_else(
        || std::path::PathBuf::from(".arapua/repos"),
        |home| std::path::PathBuf::from(home).join(".arapua").join("repos"),
    )
}

/// Quem hiberna: oculta há `limite`, com terminal (renderizador a largar), de worktree fora das
/// recentes.
fn candidatas(
    agora: Instant,
    limite: Duration,
    desenhadas: &[u64],
    com_terminal: &[u64],
    vistas: &HashMap<u64, Instant>,
    recentes: &[WorktreeId],
    por_worktree: &[(Option<WorktreeId>, Vec<u64>)],
) -> Vec<u64> {
    let mut escolhidas = Vec::new();

    for (worktree, abas) in por_worktree {
        if worktree.is_some_and(|id| recentes.contains(&id)) {
            continue;
        }

        for tab in abas {
            if desenhadas.contains(tab) || !com_terminal.contains(tab) {
                continue;
            }

            let oculta_desde = vistas.get(tab).copied().unwrap_or(agora);
            if agora.duration_since(oculta_desde) >= limite {
                escolhidas.push(*tab);
            }
        }
    }

    escolhidas
}

/// Tempo de hibernação, encurtável por `ARAPUA_HIBERNATE_MS` para testar.
fn hibernate_after() -> Duration {
    std::env::var("ARAPUA_HIBERNATE_MS")
        .ok()
        .and_then(|valor| valor.parse::<u64>().ok())
        .map(Duration::from_millis)
        .unwrap_or(HIBERNATE_AFTER)
}

/// O `zmx` está instalado? (respondido uma vez por processo)
fn sessions_disponiveis() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

    *OK.get_or_init(sessions::disponivel)
}

/// Avisa uma única vez que as abas não vão persistir.
fn avisar_sem_sessao(root: &mut Root) {
    static AVISADO: std::sync::OnceLock<()> = std::sync::OnceLock::new();

    if AVISADO.set(()).is_ok() {
        root.state.last_error =
            Some("zmx não encontrado: as abas não vão persistir nesta sessão".to_owned());
    }
}

/// Quando gravar: `SAVE_DEBOUNCE` depois do último pedido, mas nunca mais de `SAVE_MAX_DELAY`
/// depois do primeiro — arrasto contínuo pede gravação a cada quadro.
fn proxima_gravacao(agora: Instant, primeiro: Instant) -> Instant {
    (agora + SAVE_DEBOUNCE).min(primeiro + SAVE_MAX_DELAY)
}

/// Caminhos dos repositórios abertos, na ordem da sidebar.
/// As linhas da seção `agentes` da tela de Ajustes.
fn linhas_de_agentes() -> Vec<AgentRow> {
    crate::agente::situacoes()
        .into_iter()
        .map(|situacao| AgentRow {
            nome: situacao.nome,
            mecanismo: situacao.mecanismo,
            estado: situacao.estado_nome(),
            instalado: situacao.instalado(),
            arquivo: situacao.arquivo,
            presente: situacao.presente,
        })
        .collect()
}

/// Altura estimada do card de opções, para não sair pela borda de baixo da janela.
const MENU_ALTURA: f32 = 168.0;

/// Altura em que o card de opções abre: a do clique, sem estourar a janela.
fn ancora(top: f32, window: &Window) -> f32 {
    let limite = f32::from(window.viewport_size().height) - MENU_ALTURA;

    top.min(limite).max(8.0)
}

/// Esquerda em que o card abre: a do ponteiro, sem estourar a janela pela direita.
fn ancora_left(left: f32, window: &Window) -> f32 {
    let limite = f32::from(window.viewport_size().width) - theme::MENU_WIDTH - 8.0;

    left.min(limite).max(8.0)
}

/// Hora relativa curta para a lista de notificações.
fn hora_relativa(quando: Instant) -> String {
    let segundos = quando.elapsed().as_secs();

    match segundos {
        0..=59 => "agora".to_owned(),
        60..=3599 => format!("{} min", segundos / 60),
        3600..=86_399 => format!("{} h", segundos / 3600),
        _ => format!("{} d", segundos / 86_400),
    }
}

/// Os pids da lista que ainda existem (`/proc`, sem `libc`).
fn vivos_entre(pids: &[u32]) -> Vec<u32> {
    pids.iter()
        .copied()
        .filter(|pid| control::socket::processo_vivo(*pid))
        .collect()
}

/// Id do boot do kernel (`/proc`), lido uma vez por processo.
///
/// É o que separa "este pid é o agente que rodou agora" de "este pid foi reciclado depois de
/// reiniciar a máquina": o `state.json` guarda o id do boot em que a presença foi vista.
fn boot_do_sistema() -> Option<String> {
    static BOOT: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

    BOOT.get_or_init(|| {
        std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .ok()
            .map(|texto| texto.trim().to_owned())
            .filter(|texto| !texto.is_empty())
    })
    .clone()
}

fn caminhos_dos_repositorios(state: &State) -> Vec<PathBuf> {
    state
        .repositories
        .iter()
        .map(|repo| repo.path.clone())
        .collect()
}

/// Os repositórios descolapsados, por caminho: é o que `routes.json` lembra do próximo boot.
fn repositorios_abertos(state: &State) -> Vec<PathBuf> {
    state
        .repositories
        .iter()
        .filter(|repo| !repo.collapsed)
        .map(|repo| repo.path.clone())
        .collect()
}

/// Classifica o caminho usando o git (I/O de leitura, rápido).
fn classify(path: &std::path::Path) -> RepoKind {
    match git_repo::classify(path) {
        git_repo::Kind::Git => RepoKind::Git,
        git_repo::Kind::Folder => RepoKind::Folder,
    }
}

/// Repositórios abertos no boot, separados por `:` em `ARAPUA_REPO` (atalho de desenvolvimento).
fn repositories_from_env() -> Vec<std::path::PathBuf> {
    std::env::var_os("ARAPUA_REPO")
        .map(|value| {
            std::env::split_paths(&value)
                .filter(|path| path.exists())
                .collect()
        })
        .unwrap_or_default()
}

/// Contexto de mentira para desenhar a barra com worktree/branch antes da integração com o git:
/// Índice do próximo item num ciclo, com volta; lista vazia não tem índice.
fn indice_do_ciclo(atual: Option<usize>, total: usize, passo: isize) -> Option<usize> {
    (total > 0).then(|| match atual {
        Some(atual) => (atual as isize + passo).rem_euclid(total as isize) as usize,
        None => 0,
    })
}

/// `ARAPUA_UI_DEMO=1 make dev`.
fn demo_context() -> Option<WorktreeContext> {
    std::env::var_os("ARAPUA_UI_DEMO").map(|_| WorktreeContext::new("main", "main"))
}

/// Assets usados pela aplicação (ícones SVG).
pub fn assets() -> Assets {
    Assets
}

#[cfg(test)]
mod tests {
    use super::{
        Drenagem, SAVE_DEBOUNCE, SAVE_MAX_DELAY, Trabalho, TrabalhoConcluido, candidatas,
        drenar_trabalho, grid_size, indice_do_ciclo, proxima_gravacao, repassar_mouse,
        tamanho_do_painel,
    };
    use crate::ui::terminal_view::CellMetrics;
    use core_state::{State, TabId};
    use std::collections::HashMap;

    #[test]
    fn trabalho_so_conclui_quando_a_thread_termina() {
        let mut state = State::new();
        let _ = core_state::update(
            &mut state,
            core_state::Event::OpenRepository {
                path: std::path::PathBuf::from("/tmp/repo"),
                kind: core_state::RepoKind::Git,
            },
        );
        let repositorio = state.repositories[0].id;
        let (tx, rx) = std::sync::mpsc::channel();

        // Ainda rodando: continua pendente, sem despachar nada.
        assert!(matches!(
            drenar_trabalho(Trabalho::ListarBranches {
                repository: repositorio,
                rx,
            }),
            Drenagem::Pendente(_)
        ));

        // A thread devolveu a lista: agora conclui com as bases.
        let (tx2, rx2) = std::sync::mpsc::channel();
        tx2.send(vec!["main".to_owned(), "feat/x".to_owned()])
            .expect("enviar");
        match drenar_trabalho(Trabalho::ListarBranches {
            repository: repositorio,
            rx: rx2,
        }) {
            Drenagem::Concluido(TrabalhoConcluido::ListarBranches { repository, bases }) => {
                assert_eq!(repository, repositorio);
                assert_eq!(bases, vec!["main".to_owned(), "feat/x".to_owned()]);
            }
            _ => panic!("esperava branches concluídas"),
        }
        let _ = tx;
    }

    #[test]
    fn trabalho_que_cai_sem_resultado_vira_erro() {
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        drop(tx);

        match drenar_trabalho(Trabalho::ApagarWorktree {
            id: None,
            nome: "api".to_owned(),
            rx,
        }) {
            Drenagem::Concluido(TrabalhoConcluido::ApagarWorktree {
                nome,
                resultado: Err(_),
                ..
            }) => assert_eq!(nome, "api"),
            _ => panic!("esperava erro de remoção interrompida"),
        }
    }

    #[test]
    fn ciclo_de_worktrees_da_volta_e_escolhe_a_primeira_sem_selecao() {
        assert_eq!(indice_do_ciclo(Some(0), 3, -1), Some(2));
        assert_eq!(indice_do_ciclo(Some(2), 3, 1), Some(0));
        assert_eq!(indice_do_ciclo(None, 3, 1), Some(0));
        assert_eq!(indice_do_ciclo(None, 0, 1), None);
    }

    fn celula(width: f32, height: f32) -> CellMetrics {
        CellMetrics { width, height }
    }

    #[test]
    fn retomada_nasce_no_tamanho_do_painel() {
        let state = State::new();
        let pane = state.layout.panes()[0];
        let tab = pane.tabs[0].id;
        let mut bounds = HashMap::new();
        bounds.insert(
            pane.id.get(),
            gpui::Bounds::new(
                gpui::point(gpui::px(0.0), gpui::px(0.0)),
                gpui::size(gpui::px(800.0), gpui::px(480.0)),
            ),
        );

        // Painel de 800×480 com célula 8×18 e o padding do terminal (16 px de cada lado).
        let tamanho = tamanho_do_painel(&state, &bounds, celula(8.0, 18.0), tab);
        assert_eq!(tamanho, Some((98, 25)));

        // Painel ainda não medido (ou aba que não está no layout): cai no padrão de quem chama.
        assert_eq!(
            tamanho_do_painel(&state, &HashMap::new(), celula(8.0, 18.0), tab),
            None
        );
        assert_eq!(
            tamanho_do_painel(&state, &bounds, celula(8.0, 18.0), TabId::from_raw(999)),
            None
        );
    }

    #[test]
    fn colagem_vira_uma_linha() {
        assert_eq!(
            super::Root::normalizar_colagem("cargo build\ncargo test\t"),
            Some("cargo build cargo test".to_owned())
        );
        assert_eq!(super::Root::normalizar_colagem("   "), None);
    }

    #[test]
    fn label_do_atalho_fica_legivel() {
        let shortcuts = crate::keymap::Shortcuts::default();

        assert_eq!(
            crate::keymap::label(&shortcuts, crate::keymap::Shortcut::Palette),
            "Ctrl+Alt+P"
        );
        assert_eq!(
            crate::keymap::label(&shortcuts, crate::keymap::Shortcut::NextPane),
            "Ctrl+Alt+→"
        );
        assert_eq!(
            crate::keymap::label(&shortcuts, crate::keymap::Shortcut::NextTab),
            "Ctrl+Alt+PageDown"
        );
    }

    #[test]
    fn item_desabilitado_carrega_o_motivo() {
        let item = super::item(
            "apagar-worktree",
            "apagar worktree…",
            None,
            None,
            core_state::paleta::Categoria::Worktree,
            false,
            "nenhuma worktree selecionada",
            super::Acao::Nada,
        );

        assert!(!item.item.habilitada);
        assert_eq!(
            item.item.subtitulo.as_deref(),
            Some("nenhuma worktree selecionada")
        );
        assert!(
            matches!(item.acao, super::Acao::Nada),
            "desabilitado não executa"
        );
    }

    #[test]
    fn shift_devolve_o_mouse_para_a_selecao_local() {
        // Sem Shift o evento é do app da aba (quando ele pediu mouse); com Shift, da UI.
        assert!(repassar_mouse(false, true));
        assert!(!repassar_mouse(true, true));
        assert!(!repassar_mouse(false, false));
    }

    #[test]
    fn grid_size_converte_pixels_em_celulas() {
        // Célula de 6 px por 14 px, 16 px de padding em cada eixo.
        assert_eq!(grid_size(616.0, 316.0, celula(6.0, 14.0)), (100, 21));
    }

    #[test]
    fn grid_size_nunca_zera_nem_estoura() {
        assert_eq!(grid_size(0.0, 0.0, celula(6.0, 14.0)), (1, 1));
        assert_eq!(grid_size(0.5, 0.5, celula(6.0, 14.0)), (1, 1));
    }

    #[test]
    fn grid_size_arredonda_para_baixo() {
        // 59 px menos 16 de padding = 43 px: cabem 7 colunas de 6 px.
        assert_eq!(grid_size(59.0, 14.0, celula(6.0, 14.0)), (7, 1));
    }

    #[test]
    fn grid_size_acompanha_a_metrica_medida() {
        // Fonte de 0,5 em: 13 px de fonte → 6,5 px de célula. Cabe uma coluna a menos que 0,6 em.
        assert_eq!(grid_size(1000.0, 100.0, celula(6.5, 18.2)), (151, 4));
    }

    #[test]
    fn gravacao_espera_o_debounce() {
        let agora = std::time::Instant::now();

        assert_eq!(proxima_gravacao(agora, agora), agora + SAVE_DEBOUNCE);
    }

    #[test]
    fn gravacao_nao_e_adiada_para_sempre_com_arrasto_continuo() {
        let primeiro = std::time::Instant::now();
        let agora = primeiro + SAVE_MAX_DELAY - std::time::Duration::from_millis(50);

        assert_eq!(
            proxima_gravacao(agora, primeiro),
            primeiro + SAVE_MAX_DELAY,
            "o teto vence o debounce para o arrasto não adiar a gravação indefinidamente"
        );
    }

    fn agora_e_vistas() -> (
        std::time::Instant,
        std::collections::HashMap<u64, std::time::Instant>,
    ) {
        let agora = std::time::Instant::now();
        let mut vistas = std::collections::HashMap::new();
        vistas.insert(10, agora); // aba 10 acabou de sair da tela
        vistas.insert(11, agora - std::time::Duration::from_secs(10));
        (agora, vistas)
    }

    #[test]
    fn hiberna_so_aba_oculta_e_antiga() {
        let (agora, vistas) = agora_e_vistas();
        let limite = std::time::Duration::from_secs(5);
        let grupos = [(None, vec![10_u64, 11, 12])];

        let escolhidas = candidatas(
            agora,
            limite,
            &[12],         // a 12 está na tela
            &[10, 11, 12], // todas têm terminal
            &vistas,
            &[],
            &grupos,
        );

        assert_eq!(escolhidas, vec![11], "10 é recente, 12 está visível");
    }

    #[test]
    fn worktree_recente_nao_hiberna() {
        let (agora, vistas) = agora_e_vistas();
        let limite = std::time::Duration::from_secs(5);
        let recente = core_state::WorktreeId::from_raw(1);
        let grupos = [(Some(recente), vec![11_u64])];

        let escolhidas = candidatas(agora, limite, &[], &[11], &vistas, &[recente], &grupos);

        assert!(escolhidas.is_empty(), "as 3 worktrees recentes ficam vivas");
    }

    #[test]
    fn aba_sem_terminal_nao_entra_na_hibernacao() {
        let (agora, vistas) = agora_e_vistas();
        let limite = std::time::Duration::from_secs(5);
        let grupos = [(None, vec![11_u64])];

        let escolhidas = candidatas(agora, limite, &[], &[], &vistas, &[], &grupos);

        assert!(
            escolhidas.is_empty(),
            "sem renderizador não há o que largar"
        );
    }

    #[test]
    fn aba_sem_registro_de_visibilidade_nao_hiberna_no_primeiro_tick() {
        let (agora, _) = agora_e_vistas();
        let limite = std::time::Duration::from_secs(5);
        let grupos = [(None, vec![99_u64])];

        let escolhidas = candidatas(
            agora,
            limite,
            &[],
            &[99],
            &std::collections::HashMap::new(),
            &[],
            &grupos,
        );

        assert!(escolhidas.is_empty(), "nunca vista conta como vista agora");
    }
}
