//! Conversas indexadas e uso de tokens (`T731`/`T732`).
//!
//! A varredura e a leitura de tokens rodam fora da thread de UI; o `Root` só guarda o resultado
//! pronto para a paleta e para o chip da barra de status.

use super::*;
use persistence::{Conversa, IndiceConversas, UsoTokens};

const CONVERSAS_TICK: Duration = Duration::from_secs(300);
// Ler tokens a cada 5 s: cada leitura cria thread (e `sqlite3` no OpenCode); a troca de aba/agente
// continua forçando leitura imediata em `dispatch`.
const USO_TICK: Duration = Duration::from_secs(5);

/// De onde ler o uso de tokens da aba focada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AlvoUso {
    /// Conversa com id conhecido (hook/retomada ou índice).
    Conversa {
        /// Agente dono.
        agente: String,
        /// Id da sessão do agente.
        id: String,
    },
    /// OpenCode sem id na aba: a sessão mais recente daquele diretório.
    Diretorio {
        /// Agente dono (`opencode`).
        agente: String,
        /// Diretório da worktree/aba.
        diretorio: PathBuf,
    },
}

impl Root {
    /// Drena/agenda a varredura das conversas dos agentes.
    pub(super) fn atender_conversas(&mut self, cx: &mut Context<Self>) {
        if let Some(rx) = &self.conversas_rx {
            match rx.try_recv() {
                Ok(lista) => {
                    self.conversas_rx = None;
                    let antes = self.conversas.clone();
                    self.conversas = lista;
                    self.salvar_conversas();
                    if self.conversas != antes {
                        cx.notify();
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.conversas_rx = None;
                }
            }
            return;
        }

        let agora = Instant::now();
        if self.conversas_due.is_some_and(|quando| quando > agora) {
            return;
        }
        self.conversas_due = Some(agora + CONVERSAS_TICK);
        self.iniciar_varredura_conversas();
    }

    fn iniciar_varredura_conversas(&mut self) {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let lista = persistence::conversas::escanear(&home);
            tx.send(lista).ok();
        });
        self.conversas_rx = Some(rx);
    }

    /// Força uma nova varredura (item da paleta).
    pub(super) fn atualizar_conversas(&mut self, cx: &mut Context<Self>) {
        self.conversas_due = Some(Instant::now() + CONVERSAS_TICK);
        if self.conversas_rx.is_none() {
            self.iniciar_varredura_conversas();
        }
        cx.notify();
    }

    fn salvar_conversas(&self) {
        let indice = IndiceConversas {
            conversas: self.conversas.clone(),
        };
        let erros = self.gravador.envio_erro();
        self.gravador.enviar(move || {
            if let Err(erro) = indice.salvar() {
                crate::log_warn!("conversas.json não foi gravado: {erro}");
                let _ = erros;
            }
        });
    }

    /// Retoma uma conversa indexada numa aba nova da worktree que contém o diretório dela.
    pub(super) fn abrir_conversa(&mut self, conversa: Conversa, cx: &mut Context<Self>) {
        let Some(argv) = agente::retomada_argv(&conversa.agente, &conversa.comando()) else {
            self.state.last_error = Some(format!(
                "conversa {}: comando de retomada inválido",
                conversa.id
            ));
            cx.notify();
            return;
        };

        let Some(worktree) = self.worktree_da_conversa(&conversa.cwd) else {
            self.state.last_error = Some(format!(
                "conversa {}: a worktree de {} não está aberta",
                conversa.id,
                conversa.cwd.display()
            ));
            cx.notify();
            return;
        };

        self.notificacoes_popover = None;
        self.overlay = None;
        if self.state.selected_worktree != Some(worktree) {
            self.dispatch(Event::SelectWorktree(worktree), cx);
        }
        let Some(pane) = self.state.focused.or_else(|| {
            self.state
                .layout
                .panes()
                .into_iter()
                .next()
                .map(|pane| pane.id)
        }) else {
            return;
        };
        self.dispatch(Event::NewTab(pane), cx);
        let Some(tab) = self.focused_tab() else {
            return;
        };
        let titulo: String = conversa.titulo.chars().take(64).collect();
        self.dispatch(Event::SetTabTitle { tab, title: titulo }, cx);
        self.dispatch(
            Event::SetTabRetomada {
                tab,
                retomada: Some(core_state::Retomada {
                    agente: conversa.agente.clone(),
                    comando: conversa.comando(),
                }),
            },
            cx,
        );
        let argv: Vec<std::ffi::OsString> =
            argv.into_iter().map(std::ffi::OsString::from).collect();
        self.abrir_argv_na_aba(tab, argv, String::new(), cx);
    }

    /// Worktree aberta cujo caminho contém `cwd` (a mais específica).
    pub(super) fn worktree_da_conversa(&self, cwd: &Path) -> Option<WorktreeId> {
        self.state
            .repositories
            .iter()
            .flat_map(|repo| repo.worktrees.iter())
            .filter(|worktree| cwd.starts_with(&worktree.path))
            .max_by_key(|worktree| worktree.path.as_os_str().len())
            .map(|worktree| worktree.id)
    }

    /// Drena/agenda a leitura do uso de tokens do agente da aba focada.
    pub(super) fn atender_uso(&mut self, cx: &mut Context<Self>) {
        if !self.settings.show_token_usage {
            if self.uso_ativo.take().is_some() {
                cx.notify();
            }
            self.uso_rx = None;
            self.uso_alvo_pendente = None;
            return;
        }

        if let Some(rx) = &self.uso_rx {
            match rx.try_recv() {
                Ok(uso) => {
                    self.uso_rx = None;
                    let pendente = self.uso_alvo_pendente.take();
                    // A aba pode ter mudado enquanto a leitura rodava: descarta o resultado velho
                    // e deixa o próximo tick ler o alvo atual sem esperar o intervalo.
                    if pendente.is_some() && pendente == self.alvo_do_uso() {
                        if self.uso_ativo != uso {
                            self.uso_ativo = uso;
                            cx.notify();
                        }
                    } else {
                        self.uso_ativo = None;
                        self.uso_due = Some(Instant::now());
                        cx.notify();
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.uso_rx = None;
                    self.uso_alvo_pendente = None;
                }
            }
        }

        let agora = Instant::now();
        if self.uso_due.is_some_and(|quando| quando > agora) {
            return;
        }
        self.uso_due = Some(agora + USO_TICK);

        let Some(alvo) = self.alvo_do_uso() else {
            if self.uso_ativo.take().is_some() {
                cx.notify();
            }
            return;
        };
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return;
        };
        let conversas = self.conversas.clone();
        let alvo_thread = alvo.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let uso = match alvo_thread {
                AlvoUso::Conversa { agente, id } => {
                    persistence::conversas::uso(&home, &agente, &id, &conversas)
                }
                AlvoUso::Diretorio { agente, diretorio } => {
                    persistence::conversas::uso_do_diretorio(&home, &agente, &diretorio)
                }
            };
            tx.send(uso).ok();
        });
        self.uso_alvo_pendente = Some(alvo);
        self.uso_rx = Some(rx);
    }

    /// Alvo de leitura da aba focada: `retomada`, conversa recente do projeto ou OpenCode por
    /// diretório (quando o plugin não reporta id de sessão).
    fn alvo_do_uso(&self) -> Option<AlvoUso> {
        let tab = self.focused_tab()?;
        let aba = self.aba(tab)?;
        if let Some(retomada) = &aba.retomada
            && let Some(argv) = agente::retomada_argv(&retomada.agente, &retomada.comando)
            && let Some(id) = argv.get(2)
        {
            return Some(AlvoUso::Conversa {
                agente: retomada.agente.clone(),
                id: id.clone(),
            });
        }
        if aba.agents.is_empty() {
            return None;
        }
        let raiz = self.raiz_do_repo_selecionado()?;
        let agentes: Vec<&str> = aba
            .agents
            .iter()
            .map(|registro| registro.id.as_str())
            .filter(|id| !id.is_empty())
            .collect();
        if let Some(conversa) = self
            .conversas
            .iter()
            .filter(|conversa| {
                conversa.cwd.starts_with(&raiz) && agentes.contains(&conversa.agente.as_str())
            })
            .max_by_key(|conversa| conversa.quando)
        {
            return Some(AlvoUso::Conversa {
                agente: conversa.agente.clone(),
                id: conversa.id.clone(),
            });
        }
        if agentes.contains(&"opencode")
            && let Some(diretorio) = self.worktree_directory(tab).or(Some(raiz))
        {
            return Some(AlvoUso::Diretorio {
                agente: "opencode".to_owned(),
                diretorio,
            });
        }
        None
    }

    /// Chip da barra de status (`None` quando desligado ou sem leitura ainda).
    pub(super) fn usage_line(&self) -> Option<(String, u32)> {
        if !self.settings.show_token_usage {
            return None;
        }
        let uso: &UsoTokens = self.uso_ativo.as_ref()?;
        let palette = self.palette();
        let cor = match uso.contexto {
            Some(contexto) if contexto > 0 => {
                let fracao = uso.tokens as f32 / contexto as f32;
                if fracao >= 0.9 {
                    palette.danger
                } else if fracao >= 0.7 {
                    palette.warning
                } else {
                    palette.text_muted
                }
            }
            _ => palette.text_muted,
        };
        Some((format!("tokens: {}", uso.rotulo()), cor))
    }
}
