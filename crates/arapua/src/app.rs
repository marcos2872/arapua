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
    AnyElement, AnyView, App, AppContext as _, Bounds, ClickEvent, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, TitlebarOptions, WeakEntity, Window,
    WindowAppearance, WindowBounds, WindowDecorations, WindowOptions, div, px, relative, rgb, rgba,
    size,
};

mod acoes;
mod agenda;
mod atencao;
mod busca;
mod controle;
mod conversas;
mod eventos;
mod fallback;
mod fluxo;
mod gravador;
mod integracoes;
mod paleta;
mod render;
mod revisao;
mod sessao;
mod sistema;
mod superficie;
mod telas;
pub(crate) mod texto;
mod tray;
mod views;

use crate::{
    about::{DESCRIPTION, NAME, VERSION, links},
    actions::{
        Attention as AttentionAction_, CloseTab, CopySelection, GrowHeight, GrowWidth,
        InspectorGit, InspectorNotifications, JumpToLatestUnread, NewTab, NextPane, NextTab,
        NextWorktree, OpenSettings, Palette as PaletteAction_, PaletteWorktree, PasteClipboard,
        PreviousPane, PreviousTab, PreviousWorktree, Review as ReviewAction_, Search, ShrinkHeight,
        ShrinkWidth, SplitDown, SplitRight, ToggleFocusMode, TogglePaneZoom, ToggleSidebar,
        Worktree1, Worktree2, Worktree3, Worktree4, Worktree5, Worktree6, Worktree7, Worktree8,
        Worktree9, ZoomIn, ZoomOut,
    },
    assets::Assets,
    keymap::{self, Shortcut},
    log::{self, Filter},
    settings::{InspectorPref, Settings, ThemePref},
    theme::{self, Palette},
    ui::{
        about::{AboutProps, about},
        agent_badge,
        broadcast::{Etapa as EtapaBroadcast, Resultado as ResultadoBroadcast},
        dialog::{DialogProps, dialog, lista_com_altura, opcao},
        divider::divisor,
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
        status_bar::{error_banner, status_bar},
        tab::{EstadoDaAba, tab},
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
    /// Painel maximizado sobre os outros splits (`None` = árvore normal).
    pane_zoom: Option<core_state::PaneId>,
    /// Modo foco: esconde sidebar, faixa de abas e barra de status.
    focus_mode: bool,
    /// Contexto de worktree/branch a exibir na barra de título.
    context: Option<WorktreeContext>,
    /// Foco de teclado da janela (recebe as ações do `keymap`).
    focus: FocusHandle,
    /// Camada modal aberta (confirmação, menu, sobre ou configurações).
    overlay: Option<Overlay>,
    /// Foco no botão destrutivo do diálogo (`false` = cancelar, o padrão seguro).
    confirm_focus_confirm: bool,
    /// Instante do Enter que fechou um campo de Configurações: o keyup do GPUI dispara um
    /// clique sintético no campo focado, que este carimbo consome.
    campo_confirmado_em: Option<Instant>,
    /// Busca no terminal focado (`Ctrl+Alt+S`), quando aberta.
    busca: Option<busca::BuscaTerminal>,
    /// Estado da revisão aberta (`Overlay::Revisao`).
    revisao: Option<revisao::RevisaoSessao>,
    /// Leitura da lista de arquivos da revisão rodando fora da thread de UI.
    revisao_lista_rx: Option<std::sync::mpsc::Receiver<Result<Vec<git_repo::Alteracao>, String>>>,
    /// Leitura do diff do arquivo selecionado.
    revisao_diff_rx: Option<std::sync::mpsc::Receiver<(String, Result<String, String>)>>,
    /// Escrita (stage/descarte/commit) da revisão rodando fora da thread de UI.
    revisao_acao_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    /// Quando verificar auto-arquivo/prune de worktrees.
    auto_arquivo_due: Option<Instant>,
    /// Leitura assíncrona da atividade das worktrees para auto-arquivo.
    auto_arquivo_rx: Option<std::sync::mpsc::Receiver<Vec<fluxo::AvaliacaoAuto>>>,
    /// Worktrees já sugeridas para apagar (não repetir a pergunta na mesma sessão).
    auto_prune_sugeridos: std::collections::HashSet<WorktreeId>,
    /// Tray StatusNotifierItem ativo (quando ligado em Configurações).
    tray: Option<tray::TrayAtivo>,
    /// O tray já falhou ao conectar desde que foi ligado (não tenta de novo a cada evento).
    tray_falhou: bool,
    /// Índice local de conversas dos agentes (cache em disco; a paleta lista as do projeto).
    conversas: Vec<persistence::Conversa>,
    /// Varredura das conversas rodando fora da thread de UI.
    conversas_rx: Option<std::sync::mpsc::Receiver<Vec<persistence::Conversa>>>,
    /// Quando reler as conversas dos agentes.
    conversas_due: Option<Instant>,
    /// Uso de tokens da conversa da aba focada (`None` = sem leitura/desligado).
    uso_ativo: Option<persistence::UsoTokens>,
    /// Leitura do uso de tokens rodando fora da thread de UI.
    uso_rx: Option<std::sync::mpsc::Receiver<Option<persistence::UsoTokens>>>,
    /// Quando reler o uso de tokens.
    uso_due: Option<Instant>,
    /// Alvo da leitura de uso em andamento (para descartar resultado de aba antiga).
    uso_alvo_pendente: Option<conversas::AlvoUso>,
    /// Fila persistida de agendamentos simples.
    agenda: persistence::agenda::Agenda,
    /// Quando verificar horários de agendamento.
    agenda_due: Option<Instant>,
    /// Campo do alvo/prompt do agendamento em Configurações → agenda.
    agenda_draft: String,
    /// Campo do agendamento em edição.
    agenda_editando: bool,
    /// Ação do agendamento: `true` = prompt, `false` = script.
    agenda_tipo_prompt: bool,
    /// Gatilho do agendamento: `true` = após falha de script, `false` = horário.
    agenda_gatilho_falha: bool,
    /// Atraso inicial do agendamento por horário, em segundos.
    agenda_atraso: u64,
    /// Projeto escolhido no primeiro select da agenda (`None` = o da sidebar).
    agenda_projeto: Option<PathBuf>,
    /// Worktree escolhida no segundo select da agenda (`None` = a da sidebar/padrão).
    agenda_alvo: Option<PathBuf>,
    /// Select da agenda aberto (projeto, worktree ou nenhum).
    agenda_select_aberto: agenda::SeletorAgenda,
    /// Maior id de notificação já avisado no desktop (evita repetir no próximo quadro).
    ultima_notificacao_id: u64,
    /// Última leitura do fallback de presença (título/tela/processo).
    fallback_check: Option<Instant>,
    /// Leitura assíncrona do fallback de presença (processo/título/tela) fora da UI.
    fallback_rx: Option<std::sync::mpsc::Receiver<fallback::ResultadoFallback>>,
    /// Worktree recém-criada que deve abrir o agente com um prompt.
    tarefa_pendente: Option<TarefaPendente>,
    /// Prompt esperando o agente subir para ser digitado.
    prompt_pendente: Option<PromptPendente>,
    /// Terminal de cada aba, por `TabId`.
    terminals: HashMap<u64, terminal::Terminal>,
    /// Abas cuja PTY falhou ao subir: não tenta de novo a cada tick.
    terminais_falhos: std::collections::HashSet<u64>,
    /// Abas cujo `Terminal` está preso a uma sessão `zmx` (as únicas que podem hibernar).
    com_zmx: std::collections::HashSet<u64>,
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
    /// Família de fonte com que `cell` foi medido.
    cell_font_family: Option<String>,
    /// Rascunho da família de fonte do terminal (tela de Configurações).
    font_draft: String,
    /// O campo da família de fonte está em edição.
    editing_font: bool,
    /// Rascunho do caminho padrão (a tela de Configurações edita este buffer).
    path_draft: String,
    /// Largura da janela no último quadro (ancora o card de comandos).
    ui_width: f32,
    /// Última árvore de layout clonada para o desenho: só refaz o clone quando o layout muda.
    layout_cache: Option<Rc<Layout>>,
    /// Cache da palette (catálogo + índices visíveis).
    paleta_calculada: std::cell::RefCell<Option<PaletaCalculada>>,
    /// Views filhas (criadas em `criar_views`, depois do `Root` existir): sidebar, workspace e
    /// inspetor. Ficam em cache no GPUI quando o `Root` não as avisa.
    sidebar_view: Option<Entity<views::SidebarView>>,
    workspace_view: Option<Entity<views::WorkspaceView>>,
    inspector_view: Option<Entity<views::InspectorView>>,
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
    /// A restauração do boot já foi concluída (não repete depois de eventos de git).
    restauracao_concluida: bool,
    /// O `state.json` pode ser regravado (arquivo de versão mais nova bloqueia).
    estado_gravavel: bool,
    /// O `config.json` pode ser regravado (arquivo ilegível bloqueia; `04` §5.2).
    config_gravavel: bool,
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
    /// Escritor dos arquivos do app fora da thread de UI (state, config, rotas, recência).
    gravador: gravador::Gravador,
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
    /// Varredura de liveness rodando numa thread (boot e rodadas periódicas).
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
    /// Leitura das branches rodando fora da thread de UI.
    branches_leitura: Option<LeituraDeBranches>,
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

/// Mudanças de branch lidas do disco fora da thread de UI.
type LeituraDeBranches = std::sync::mpsc::Receiver<Vec<(WorktreeId, Option<String>)>>;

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

/// Cache do catálogo e da ordem da palette: busca e ordenação só rodam quando estado, atalhos,
/// recência, consulta ou categoria mudam.
#[derive(Debug)]
struct PaletaCalculada {
    estado: u64,
    atalhos: u64,
    recencia: core_state::paleta::Recencia,
    consulta: String,
    categoria: Option<core_state::paleta::Categoria>,
    itens: Vec<ItemDaPaleta>,
    visiveis: Vec<usize>,
}

/// Ação de um item da palette.
#[derive(Debug, Clone)]
enum Acao {
    /// Evento do domínio.
    Evento(Event),
    /// Retoma uma conversa indexada.
    AbrirConversa(persistence::Conversa),
    /// Relê o índice de conversas em segundo plano.
    AtualizarConversas,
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
    /// Maximiza ou restaura o painel focado.
    ZoomPainel,
    /// Alterna o modo foco.
    ModoFoco,
    /// Abre o diálogo de worktree nova no repositório principal.
    NovoWorktree,
    /// Abre a confirmação de apagar a worktree.
    ApagarWorktree(WorktreeId),
    /// Fixa ou solta a worktree no topo.
    FixarWorktree(WorktreeId),
    /// Arquiva ou desarquiva a worktree.
    ArquivarWorktree(WorktreeId, bool),
    /// Copia o caminho da worktree.
    CopiarCaminhoWorktree(WorktreeId),
    /// Abre a confirmação de tirar o repositório do app.
    RemoverRepositorio(RepoId),
    /// Abre o modal de adicionar comando do repositório.
    AdicionarScript,
    /// Abre o gerenciador de scripts do repositório.
    GerenciarScripts,
    /// Abre a worktree no gerenciador de arquivos configurado.
    AbrirNoGerenciador,
    /// Abre a fila de atenção.
    Atencao,
    /// Abre a revisão da worktree ativa.
    Revisao,
    /// Abre os checkpoints da worktree ativa.
    Checkpoints,
    /// Abre o broadcast (worktree ativa ou todos).
    Broadcast(bool),
    /// Abre um preset de agente.
    AbrirAgente(&'static str),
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
    /// Fila de atenção (agentes/superfícies esperando o usuário).
    Atencao {
        /// Item selecionado.
        selecao: usize,
    },
    /// Revisão da worktree ativa (diff/stage/commit).
    Revisao,
    /// Checkpoints da worktree selecionada.
    Checkpoints {
        /// Checkpoints lidos do git.
        itens: Vec<git_repo::Checkpoint>,
        /// Item selecionado.
        selecao: usize,
        /// Erro da última leitura/ação.
        erro: Option<String>,
    },
    /// Broadcast para agentes vivos.
    Broadcast {
        /// Todos os projetos ou só a worktree ativa.
        todos: bool,
        /// Texto digitado.
        texto: String,
        /// Etapa atual.
        etapa: EtapaBroadcast,
        /// Alvos encontrados ao abrir.
        alvos: Vec<fluxo::AlvoBroadcast>,
        /// Relatório por alvo após o envio.
        relatorio: Vec<ResultadoBroadcast>,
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
    /// Confirmação de ação automatizada que digita texto na PTY.
    AcaoExterna {
        /// Ação que será aplicada se o usuário confirmar.
        acao: control::Acao,
        /// Explicação curta para o diálogo.
        resumo: String,
    },
    /// Confirmação de descartar as alterações de um arquivo na revisão.
    DescartarAlteracao {
        /// Diretório da worktree.
        caminho: PathBuf,
        /// Caminho relativo do arquivo.
        arquivo: String,
        /// Código `XY` do status.
        estado: String,
    },
    /// Confirmação de restaurar um checkpoint (mexe no índice e na árvore de trabalho).
    RestaurarCheckpoint {
        /// Worktree dona.
        worktree: WorktreeId,
        /// Diretório da worktree.
        caminho: PathBuf,
        /// Namespace das refs de checkpoint.
        escopo: String,
        /// Id do checkpoint.
        checkpoint: String,
    },
    /// Confirmação de descartar a ref de um checkpoint.
    DescartarCheckpoint {
        /// Worktree dona.
        worktree: WorktreeId,
        /// Diretório da worktree.
        caminho: PathBuf,
        /// Namespace das refs de checkpoint.
        escopo: String,
        /// Id do checkpoint.
        checkpoint: String,
    },
    /// Nome da branch da worktree nova, prompt opcional e base escolhida.
    NewWorktree {
        repository: RepoId,
        name: String,
        /// Prompt opcional para já iniciar um agente na worktree nova.
        prompt: String,
        /// Campo de texto em edição.
        campo: CampoNovaWorktree,
        /// Agentes instalados no `PATH`, na ordem de preferência.
        agentes: Vec<&'static str>,
        /// Índice do agente escolhido em `agentes`.
        agente: usize,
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

/// Campo editável do diálogo de worktree nova.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum CampoNovaWorktree {
    /// Nome da branch.
    #[default]
    Nome,
    /// Prompt inicial do agente.
    Prompt,
    /// Agente que recebe o prompt.
    Agente,
}

/// Tarefa para rodar na primeira aba de uma worktree recém-criada.
#[derive(Debug, Clone)]
struct TarefaPendente {
    /// Caminho da worktree nova.
    path: PathBuf,
    /// Binário do agente escolhido.
    agente: &'static str,
    /// Prompt a digitar depois que o agente subir.
    prompt: String,
}

/// Prompt esperando o agente abrir para ser digitado na aba.
#[derive(Debug, Clone)]
struct PromptPendente {
    /// Aba onde digitar.
    tab: TabId,
    /// Texto do prompt.
    texto: String,
    /// Quando já dá para tentar digitar.
    quando: Instant,
}

/// Presets de agente que existem nesta máquina, na ordem de preferência.
fn presets_de_agente() -> Vec<&'static str> {
    let path = std::env::var_os("PATH").map(|p| p.to_os_string());
    let home = std::env::var_os("HOME").map(PathBuf::from);
    presets_em(path.as_deref(), home.as_deref())
}

/// Presets presentes no `PATH` ou nos diretórios próprios do agente (testável sem o ambiente).
fn presets_em(path: Option<&std::ffi::OsStr>, home: Option<&Path>) -> Vec<&'static str> {
    let diretorios: Vec<PathBuf> = path
        .map(std::env::split_paths)
        .into_iter()
        .flatten()
        .collect();
    [
        ("claude", ".claude/local/claude"),
        ("codex", ".codex/bin/codex"),
        ("opencode", ".opencode/bin/opencode"),
        ("pi", ".pi/agent/bin/pi"),
        ("amp", ".amp/bin/amp"),
    ]
    .into_iter()
    .filter(|(binario, proprio)| {
        diretorios.iter().any(|dir| dir.join(binario).is_file())
            || home.is_some_and(|home| home.join(proprio).is_file())
    })
    .map(|(binario, _)| binario)
    .collect()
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
    /// `git worktree list` para um repositório.
    CarregarWorktrees {
        repository: RepoId,
        path: PathBuf,
        rx: std::sync::mpsc::Receiver<Result<Vec<WorktreeEntry>, String>>,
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
    CarregarWorktrees {
        repository: RepoId,
        path: PathBuf,
        resultado: Result<Vec<WorktreeEntry>, String>,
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
        Trabalho::CarregarWorktrees {
            repository,
            path,
            rx,
        } => match rx.try_recv() {
            Ok(resultado) => Drenagem::Concluido(TrabalhoConcluido::CarregarWorktrees {
                repository,
                path,
                resultado,
            }),
            Err(TryRecvError::Empty) => Drenagem::Pendente(Trabalho::CarregarWorktrees {
                repository,
                path,
                rx,
            }),
            Err(TryRecvError::Disconnected) => {
                Drenagem::Concluido(TrabalhoConcluido::CarregarWorktrees {
                    repository,
                    path,
                    resultado: Err("a leitura das worktrees não terminou".to_owned()),
                })
            }
        },
    }
}

impl Root {
    /// Espera os trabalhos de git do boot só para os previews de UI (`ARAPUA_UI_DEMO_*`).
    fn aguardar_restauracao(&mut self, cx: &mut Context<Self>) {
        let limite = Instant::now() + Duration::from_secs(10);
        while Instant::now() < limite
            && self
                .trabalhos
                .iter()
                .any(|trabalho| matches!(trabalho, Trabalho::CarregarWorktrees { .. }))
        {
            self.atender_trabalhos(cx);
            if self
                .trabalhos
                .iter()
                .any(|trabalho| matches!(trabalho, Trabalho::CarregarWorktrees { .. }))
            {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        self.atender_trabalhos(cx);
        if !self.restauracao_concluida {
            self.restauracao_concluida = true;
            self.concluir_restauracao();
        }
    }

    /// Cria a view raiz com um painel e uma aba.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (settings, config_gravavel, warning) = Settings::load();
        let (indice_conversas, aviso_conversas) = persistence::IndiceConversas::carregar();
        if let Some(aviso) = aviso_conversas {
            crate::log_warn!("{aviso}");
        }
        let agenda = Self::carregar_agenda();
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
            pane_zoom: None,
            focus_mode: false,
            context: demo_context(),
            focus: cx.focus_handle(),
            overlay: None,
            confirm_focus_confirm: false,
            campo_confirmado_em: None,
            busca: None,
            revisao: None,
            revisao_lista_rx: None,
            revisao_diff_rx: None,
            revisao_acao_rx: None,
            auto_arquivo_due: None,
            auto_arquivo_rx: None,
            auto_prune_sugeridos: std::collections::HashSet::new(),
            tray: None,
            tray_falhou: false,
            conversas: indice_conversas.conversas,
            conversas_rx: None,
            conversas_due: Some(Instant::now()),
            uso_ativo: None,
            uso_rx: None,
            uso_due: None,
            uso_alvo_pendente: None,
            agenda,
            agenda_due: None,
            agenda_draft: String::new(),
            agenda_editando: false,
            agenda_tipo_prompt: true,
            agenda_gatilho_falha: false,
            agenda_atraso: 300,
            agenda_projeto: None,
            agenda_alvo: None,
            agenda_select_aberto: agenda::SeletorAgenda::Fechado,
            ultima_notificacao_id: 0,
            fallback_check: None,
            fallback_rx: None,
            tarefa_pendente: None,
            prompt_pendente: None,
            terminals: HashMap::new(),
            terminais_falhos: std::collections::HashSet::new(),
            com_zmx: std::collections::HashSet::new(),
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
            cell_font_family: None,
            font_draft: settings.terminal_font.clone().unwrap_or_default(),
            editing_font: false,
            path_draft: String::new(),
            ui_width: 0.0,
            layout_cache: None,
            paleta_calculada: std::cell::RefCell::new(None),
            sidebar_view: None,
            workspace_view: None,
            inspector_view: None,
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
            restauracao_concluida: false,
            estado_gravavel: true,
            config_gravavel,
            pending_save: false,
            save_due: None,
            save_requested_at: None,
            routes_saved: Vec::new(),
            expanded_saved: Vec::new(),
            gravador: gravador::Gravador::novo(),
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
            branches_leitura: None,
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
        root.atualizar_tray(cx);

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

        // A restauração termina quando as leituras de worktrees do boot voltarem (no laço de
        // 8 ms); `concluir_restauracao` roda lá. Previews de UI precisam das worktrees já
        // carregadas: nelas esperamos a restauração antes de montar a tela de demo.
        if std::env::vars_os().any(|(nome, _)| nome.to_string_lossy().starts_with("ARAPUA_UI_DEMO"))
        {
            root.aguardar_restauracao(cx);
        }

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
            Ok("agenda") => {
                root.overlay = Some(Overlay::Settings {
                    section: Section::Agenda,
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
            Ok("atencao") => root.abrir_atencao(cx),
            Ok("revisao") => root.abrir_revisao(cx),
            Ok("checkpoints") => root.abrir_checkpoints(cx),
            Ok("broadcast") => root.abrir_broadcast(false, cx),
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
                        root.drenar_erros_de_gravacao(cx);
                        if root.apply_pending_sizes() {
                            root.avisar_workspace(cx);
                        }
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
                        root.atender_revisao(cx);
                        root.atender_auto_arquivo(cx);
                        root.atender_conversas(cx);
                        root.atender_uso(cx);
                        root.atender_agenda(cx);
                        root.atender_tray(cx);
                        if !root.restauracao_concluida
                            && !root.trabalhos.iter().any(|trabalho| {
                                matches!(trabalho, Trabalho::CarregarWorktrees { .. })
                            })
                        {
                            root.restauracao_concluida = true;
                            root.concluir_restauracao();
                        }
                        root.refresh_scripts(cx);
                        root.atualizar_fallback_presenca(cx);
                        root.refresh_branches(cx);
                        let resumo_mudou = root.refresh_inspetor();
                        root.atender_setup_pendente(cx);
                        root.atender_tarefa_pendente(cx);
                        root.atender_prompt_pendente(cx);
                        // Saída de PTY visível: só o workspace muda (sidebar e inspetor seguem
                        // em cache). Eventos lidos e resumo do git avisam o que cabe.
                        if root.pump_terminals(cx) {
                            root.avisar_workspace(cx);
                        }
                        if leu {
                            cx.notify();
                        }
                        if resumo_mudou {
                            root.avisar_inspetor(cx);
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

        // Entra na fila do gravador; o `Drop` dele espera o thread terminar antes de sair.
        let estado = self.snapshot_estado();
        self.gravador.enviar(move || {
            if let Err(erro) = estado.salvar() {
                crate::log_warn!("estado não pôde ser gravado ao sair: {erro}");
            }
        });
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
                root.criar_views(cx);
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
    .unwrap_or_else(|erro| {
        eprintln!("arapua: falha ao abrir a janela principal: {erro}");
        std::process::exit(1);
    });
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

fn terminais_hibernaveis(
    terminais: impl Iterator<Item = u64>,
    com_zmx: &std::collections::HashSet<u64>,
) -> Vec<u64> {
    terminais.filter(|tab| com_zmx.contains(tab)).collect()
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
        .map(|situacao| {
            let extras = crate::agente::extras_situacao(situacao.nome);
            AgentRow {
                nome: situacao.nome,
                mecanismo: situacao.mecanismo,
                estado: situacao.estado_nome(),
                instalado: situacao.instalado(),
                arquivo: situacao.arquivo,
                presente: situacao.presente,
                skill_instalada: extras.as_ref().is_some_and(|extra| extra.skill),
                mcp_instalado: extras.as_ref().is_some_and(|extra| extra.mcp),
            }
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
        tamanho_do_painel, terminais_hibernaveis,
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
    fn leitura_de_worktrees_que_cai_sem_resultado_vira_erro() {
        let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<core_state::WorktreeEntry>, String>>();
        drop(tx);
        let mut state = State::new();
        let _ = core_state::update(
            &mut state,
            core_state::Event::OpenRepository {
                path: std::path::PathBuf::from("/tmp/repo"),
                kind: core_state::RepoKind::Git,
            },
        );
        let repository = state.repositories[0].id;

        match drenar_trabalho(Trabalho::CarregarWorktrees {
            repository,
            path: std::path::PathBuf::from("/tmp/repo"),
            rx,
        }) {
            Drenagem::Concluido(TrabalhoConcluido::CarregarWorktrees {
                repository: alvo,
                resultado: Err(_),
                ..
            }) => assert_eq!(alvo, repository),
            _ => panic!("esperava erro da leitura de worktrees"),
        }
    }

    #[test]
    fn edicao_do_campo_de_script_respeita_cursor_e_colagem() {
        let tecla = |nome: &str| gpui::Keystroke::parse(nome).expect("tecla");
        let mut texto = "cargo test".to_owned();
        let mut caret = usize::MAX;

        assert!(super::Root::editar_campo_de_script(
            &mut texto,
            &mut caret,
            &tecla("left"),
            None,
            None
        ));
        assert!(super::Root::editar_campo_de_script(
            &mut texto,
            &mut caret,
            &tecla("backspace"),
            None,
            None
        ));
        assert_eq!(texto, "cargo tet");

        assert!(super::Root::editar_campo_de_script(
            &mut texto,
            &mut caret,
            &tecla("home"),
            None,
            None
        ));
        assert!(super::Root::editar_campo_de_script(
            &mut texto,
            &mut caret,
            &tecla("v"),
            Some("CI=1 ".to_owned()),
            None
        ));
        assert_eq!(texto, "CI=1 cargo tet");
        assert_eq!(caret, "CI=1 ".len());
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
    fn aba_sem_sessao_zmx_nao_e_candidata_a_hibernar() {
        let com_zmx = std::collections::HashSet::from([10_u64]);
        let terminais = [10_u64, 11, 12];

        assert_eq!(
            terminais_hibernaveis(terminais.into_iter(), &com_zmx),
            vec![10],
            "scripts e abas sem zmx não podem hibernar (o drop mataria a PTY)"
        );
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

#[cfg(test)]
mod fase9_presets_tests {
    use super::*;

    #[test]
    fn presets_acham_path_e_diretorio_proprio_e_incluem_amp() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path_dir = dir.path().join("bin");
        std::fs::create_dir_all(&path_dir).expect("bin");
        std::fs::write(path_dir.join("claude"), "").expect("claude");
        std::fs::write(path_dir.join("amp"), "").expect("amp");
        let home = dir.path().join("home");
        std::fs::create_dir_all(home.join(".opencode/bin")).expect("opencode");
        std::fs::write(home.join(".opencode/bin/opencode"), "").expect("bin");

        let path = std::ffi::OsString::from(path_dir.as_os_str());
        let encontrados = presets_em(Some(&path), Some(&home));
        assert!(encontrados.contains(&"claude"));
        assert!(encontrados.contains(&"amp"));
        assert!(encontrados.contains(&"opencode"));
        assert!(!encontrados.contains(&"codex"));
    }
}
