//! Overlay "Revisão": diff, stage/unstage, commit e descarte da worktree ativa.
//!
//! Toda leitura e operação de git roda fora da thread de UI; o resultado entra pelo laço de 8 ms.

use super::*;
use crate::ui::review::{self as review_ui, Acao as AcaoRevisao, Arquivo as ArquivoRevisao};

/// Estado vivo da revisão aberta.
#[derive(Debug, Clone)]
pub(super) struct RevisaoSessao {
    /// Diretório da worktree.
    pub caminho: PathBuf,
    /// Nome exibido.
    pub nome: String,
    /// Arquivos alterados.
    pub arquivos: Vec<git_repo::Alteracao>,
    /// Índice selecionado.
    pub selecao: usize,
    /// Diff do arquivo selecionado.
    pub diff: String,
    /// Erro ao ler o diff.
    pub diff_erro: Option<String>,
    /// Lista ainda carregando.
    pub carregando_lista: bool,
    /// Diff ainda carregando.
    pub carregando_diff: bool,
    /// Erro da última leitura/ação.
    pub erro: Option<String>,
    /// Campo de commit em edição.
    pub editando_commit: bool,
    /// Mensagem do commit.
    pub mensagem: String,
}

/// Operação de escrita na worktree, executada fora da thread de UI.
enum OperacaoRevisao {
    Preparar {
        caminho: PathBuf,
        arquivo: String,
    },
    Despreparar {
        caminho: PathBuf,
        arquivo: String,
    },
    Descartar {
        caminho: PathBuf,
        arquivo: String,
        estado: String,
    },
    Commit {
        caminho: PathBuf,
        mensagem: String,
    },
}

impl Root {
    /// Atalho `Ctrl+Alt+E`.
    pub(super) fn on_review(&mut self, _: &ReviewAction_, _: &mut Window, cx: &mut Context<Self>) {
        self.alternar_revisao(cx);
    }

    /// Abre ou fecha a revisão da worktree ativa.
    pub(super) fn alternar_revisao(&mut self, cx: &mut Context<Self>) {
        if matches!(self.overlay, Some(Overlay::Revisao)) {
            self.close_overlay(cx);
            return;
        }
        self.abrir_revisao(cx);
    }

    /// Abre a revisão da worktree ativa.
    pub(super) fn abrir_revisao(&mut self, cx: &mut Context<Self>) {
        let Some((repo, worktree)) = self
            .state
            .selected_worktree
            .and_then(|id| self.state.worktree_location(id))
        else {
            self.state.last_error = Some("nenhuma worktree selecionada".to_owned());
            cx.notify();
            return;
        };
        if repo.kind != RepoKind::Git {
            self.state.last_error =
                Some("a worktree selecionada não é um repositório git".to_owned());
            cx.notify();
            return;
        }
        let caminho = worktree.path.clone();
        let nome = worktree.name.clone();
        self.notificacoes_popover = None;
        self.overlay = Some(Overlay::Revisao);
        self.revisao = Some(RevisaoSessao {
            caminho: caminho.clone(),
            nome,
            arquivos: Vec::new(),
            selecao: 0,
            diff: String::new(),
            diff_erro: None,
            carregando_lista: true,
            carregando_diff: false,
            erro: None,
            editando_commit: false,
            mensagem: String::new(),
        });
        self.pedir_lista_revisao(caminho, cx);
        cx.notify();
    }

    /// Limpa o estado da revisão (ao fechar o overlay).
    pub(super) fn fechar_estado_revisao(&mut self) {
        self.revisao = None;
        self.revisao_lista_rx = None;
        self.revisao_diff_rx = None;
        self.revisao_acao_rx = None;
    }

    fn pedir_lista_revisao(&mut self, caminho: PathBuf, cx: &mut Context<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let resultado = git_repo::alteracoes(&caminho).map_err(|erro| erro.to_string());
            tx.send(resultado).ok();
        });
        self.revisao_lista_rx = Some(rx);
        if let Some(sessao) = &mut self.revisao {
            sessao.carregando_lista = true;
        }
        cx.notify();
    }

    fn pedir_diff_revisao(&mut self, indice: usize, cx: &mut Context<Self>) {
        let Some(sessao) = &mut self.revisao else {
            return;
        };
        let Some(arquivo) = sessao.arquivos.get(indice).map(|a| a.caminho.clone()) else {
            sessao.diff.clear();
            sessao.diff_erro = None;
            sessao.carregando_diff = false;
            return;
        };
        let caminho = sessao.caminho.clone();
        sessao.diff.clear();
        sessao.diff_erro = None;
        sessao.carregando_diff = true;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let resultado =
                git_repo::diff_do_arquivo(&caminho, &arquivo).map_err(|erro| erro.to_string());
            tx.send((arquivo, resultado)).ok();
        });
        self.revisao_diff_rx = Some(rx);
        cx.notify();
    }

    fn pedir_operacao_revisao(&mut self, operacao: OperacaoRevisao, cx: &mut Context<Self>) {
        if self.revisao_acao_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let resultado: Result<String, String> = match operacao {
                OperacaoRevisao::Preparar { caminho, arquivo } => {
                    git_repo::preparar_arquivo(&caminho, &arquivo)
                        .map(|()| format!("preparado: {arquivo}"))
                        .map_err(|erro| erro.to_string())
                }
                OperacaoRevisao::Despreparar { caminho, arquivo } => {
                    git_repo::despreparar_arquivo(&caminho, &arquivo)
                        .map(|()| format!("fora do índice: {arquivo}"))
                        .map_err(|erro| erro.to_string())
                }
                OperacaoRevisao::Descartar {
                    caminho,
                    arquivo,
                    estado,
                } => git_repo::descartar_arquivo(&caminho, &arquivo, &estado)
                    .map(|()| format!("alterações descartadas: {arquivo}"))
                    .map_err(|erro| erro.to_string()),
                OperacaoRevisao::Commit { caminho, mensagem } => {
                    git_repo::commit(&caminho, &mensagem)
                        .map(|()| "commit feito".to_owned())
                        .map_err(|erro| erro.to_string())
                }
            };
            tx.send(resultado).ok();
        });
        self.revisao_acao_rx = Some(rx);
        if let Some(sessao) = &mut self.revisao {
            sessao.erro = None;
        }
        cx.notify();
    }

    /// Recolhe os resultados das threads da revisão (chamado no laço de 8 ms).
    pub(super) fn atender_revisao(&mut self, cx: &mut Context<Self>) {
        let mut mudou = false;

        if let Some(rx) = &self.revisao_lista_rx {
            match rx.try_recv() {
                Ok(resultado) => {
                    self.revisao_lista_rx = None;
                    if let Some(sessao) = &mut self.revisao {
                        sessao.carregando_lista = false;
                        match resultado {
                            Ok(arquivos) => {
                                sessao.arquivos = arquivos;
                                if sessao.arquivos.is_empty() {
                                    sessao.selecao = 0;
                                    sessao.diff.clear();
                                    sessao.diff_erro = None;
                                    sessao.carregando_diff = false;
                                } else {
                                    sessao.selecao = sessao.selecao.min(sessao.arquivos.len() - 1);
                                    let selecao = sessao.selecao;
                                    self.pedir_diff_revisao(selecao, cx);
                                }
                            }
                            Err(erro) => {
                                sessao.erro = Some(erro);
                            }
                        }
                    }
                    mudou = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.revisao_lista_rx = None;
                    if let Some(sessao) = &mut self.revisao {
                        sessao.carregando_lista = false;
                        sessao.erro = Some("a leitura do git não terminou".to_owned());
                    }
                    mudou = true;
                }
            }
        }

        if let Some(rx) = &self.revisao_diff_rx {
            match rx.try_recv() {
                Ok((arquivo, resultado)) => {
                    self.revisao_diff_rx = None;
                    if let Some(sessao) = &mut self.revisao {
                        let atual = sessao
                            .arquivos
                            .get(sessao.selecao)
                            .map(|a| a.caminho.clone());
                        if atual.as_deref() == Some(arquivo.as_str()) {
                            sessao.carregando_diff = false;
                            match resultado {
                                Ok(diff) => {
                                    sessao.diff = diff;
                                    sessao.diff_erro = None;
                                }
                                Err(erro) => {
                                    sessao.diff_erro = Some(erro);
                                }
                            }
                        }
                    }
                    mudou = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.revisao_diff_rx = None;
                    if let Some(sessao) = &mut self.revisao {
                        sessao.carregando_diff = false;
                    }
                    mudou = true;
                }
            }
        }

        if let Some(rx) = &self.revisao_acao_rx {
            match rx.try_recv() {
                Ok(resultado) => {
                    self.revisao_acao_rx = None;
                    let caminho = if let Some(sessao) = &mut self.revisao {
                        match resultado {
                            Ok(mensagem) => {
                                sessao.erro = None;
                                self.status_sucesso =
                                    Some((mensagem, Instant::now() + Duration::from_secs(4)));
                                if sessao.editando_commit {
                                    sessao.editando_commit = false;
                                    sessao.mensagem.clear();
                                    self.caret = usize::MAX;
                                }
                            }
                            Err(erro) => sessao.erro = Some(erro),
                        }
                        Some(sessao.caminho.clone())
                    } else {
                        None
                    };
                    if let Some(caminho) = caminho {
                        self.pedir_lista_revisao(caminho, cx);
                    }
                    mudou = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.revisao_acao_rx = None;
                    if let Some(sessao) = &mut self.revisao {
                        sessao.erro = Some("a operação de git não terminou".to_owned());
                    }
                    mudou = true;
                }
            }
        }

        if mudou {
            cx.notify();
        }
    }

    /// Teclado do overlay de revisão.
    pub(super) fn revisao_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        let Some(sessao) = self.revisao.clone() else {
            self.close_overlay(cx);
            return;
        };

        if sessao.editando_commit {
            match keystroke.key.as_str() {
                "escape" => {
                    if let Some(sessao) = &mut self.revisao {
                        sessao.editando_commit = false;
                    }
                    cx.notify();
                }
                "enter" => self.commit_revisao(cx),
                "left" | "right" | "home" | "end" | "backspace" => {
                    let caret = &mut self.caret;
                    if let Some(sessao) = &mut self.revisao {
                        match keystroke.key.as_str() {
                            "left" => texto::recuar(&sessao.mensagem, caret),
                            "right" => texto::avancar(&sessao.mensagem, caret),
                            "home" => *caret = 0,
                            "end" => *caret = usize::MAX,
                            _ => texto::apagar(&mut sessao.mensagem, caret),
                        }
                    }
                    cx.notify();
                }
                _ => {
                    let entrada = Self::colagem(keystroke, cx).or_else(|| typed_char(keystroke));
                    if let Some(entrada) = entrada
                        && let Some(sessao) = &mut self.revisao
                    {
                        texto::inserir(&mut sessao.mensagem, &mut self.caret, &entrada);
                        cx.notify();
                    }
                }
            }
            return;
        }

        match keystroke.key.as_str() {
            "escape" => self.close_overlay(cx),
            "up" | "down" | "home" | "end" => {
                if sessao.arquivos.is_empty() {
                    return;
                }
                let novo = match keystroke.key.as_str() {
                    "up" => sessao.selecao.saturating_sub(1),
                    "home" => 0,
                    "down" => (sessao.selecao + 1).min(sessao.arquivos.len() - 1),
                    _ => sessao.arquivos.len() - 1,
                };
                if let Some(sessao) = &mut self.revisao {
                    sessao.selecao = novo;
                    sessao.erro = None;
                }
                self.pedir_diff_revisao(novo, cx);
            }
            "s" => {
                if let Some(arquivo) = sessao.arquivos.get(sessao.selecao) {
                    if arquivo.unstaged || arquivo.nao_rastreado {
                        self.pedir_operacao_revisao(
                            OperacaoRevisao::Preparar {
                                caminho: sessao.caminho.clone(),
                                arquivo: arquivo.caminho.clone(),
                            },
                            cx,
                        );
                    } else if arquivo.staged {
                        self.pedir_operacao_revisao(
                            OperacaoRevisao::Despreparar {
                                caminho: sessao.caminho.clone(),
                                arquivo: arquivo.caminho.clone(),
                            },
                            cx,
                        );
                    }
                }
            }
            "u" => {
                if let Some(arquivo) = sessao.arquivos.get(sessao.selecao)
                    && arquivo.staged
                {
                    self.pedir_operacao_revisao(
                        OperacaoRevisao::Despreparar {
                            caminho: sessao.caminho.clone(),
                            arquivo: arquivo.caminho.clone(),
                        },
                        cx,
                    );
                }
            }
            "d" => {
                if let Some(arquivo) = sessao.arquivos.get(sessao.selecao).cloned() {
                    self.confirm(Dialog::DescartarAlteracao {
                        caminho: sessao.caminho.clone(),
                        arquivo: arquivo.caminho.clone(),
                        estado: arquivo.estado.clone(),
                    });
                    cx.notify();
                }
            }
            "c" => {
                if let Some(sessao) = &mut self.revisao {
                    sessao.editando_commit = true;
                    sessao.erro = None;
                }
                self.caret = usize::MAX;
                cx.notify();
            }
            "r" => {
                if let Some(sessao) = &mut self.revisao {
                    sessao.erro = None;
                }
                self.pedir_lista_revisao(sessao.caminho.clone(), cx);
            }
            "g" => self.abrir_externo_revisao(cx),
            "enter" => {
                if let Some(arquivo) = sessao.arquivos.get(sessao.selecao) {
                    let op = if arquivo.unstaged || arquivo.nao_rastreado {
                        OperacaoRevisao::Preparar {
                            caminho: sessao.caminho.clone(),
                            arquivo: arquivo.caminho.clone(),
                        }
                    } else if arquivo.staged {
                        OperacaoRevisao::Despreparar {
                            caminho: sessao.caminho.clone(),
                            arquivo: arquivo.caminho.clone(),
                        }
                    } else {
                        return;
                    };
                    self.pedir_operacao_revisao(op, cx);
                }
            }
            _ => {}
        }
    }

    fn commit_revisao(&mut self, cx: &mut Context<Self>) {
        let Some(sessao) = self.revisao.clone() else {
            return;
        };
        let mensagem = sessao.mensagem.trim().to_owned();
        if mensagem.is_empty() {
            if let Some(sessao) = &mut self.revisao {
                sessao.erro = Some("escreva a mensagem do commit".to_owned());
            }
            cx.notify();
            return;
        }
        self.pedir_operacao_revisao(
            OperacaoRevisao::Commit {
                caminho: sessao.caminho,
                mensagem,
            },
            cx,
        );
    }

    /// Confirmação do descarte de uma alteração (veio do `Dialog::DescartarAlteracao`).
    pub(super) fn confirmar_descarte_alteracao(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::DescartarAlteracao {
            caminho,
            arquivo,
            estado,
        }) = self.confirm_dialog()
        else {
            return;
        };
        self.overlay = Some(Overlay::Revisao);
        self.pedir_operacao_revisao(
            OperacaoRevisao::Descartar {
                caminho,
                arquivo,
                estado,
            },
            cx,
        );
    }

    fn abrir_externo_revisao(&mut self, cx: &mut Context<Self>) {
        if self.revisao.is_none() {
            return;
        }
        self.overlay = None;
        self.fechar_estado_revisao();
        let tem_lazygit = std::env::var_os("PATH").is_some_and(|path| {
            std::env::split_paths(&path).any(|dir| dir.join("lazygit").is_file())
        });
        if self.settings.file_manager.is_none() && tem_lazygit {
            // `lazygit` precisa do cwd da worktree: a aba nova herda a worktree selecionada.
            self.abrir_comando_em_aba("revisão", "lazygit", cx);
        } else {
            self.abrir_no_gerenciador(cx);
        }
        cx.notify();
    }

    /// Ações dos botões/cliques do overlay de revisão.
    pub(super) fn on_revisao_action(&mut self, acao: AcaoRevisao, cx: &mut Context<Self>) {
        let Some(sessao) = self.revisao.clone() else {
            return;
        };
        match acao {
            AcaoRevisao::Selecionar(indice) => {
                if let Some(sessao) = &mut self.revisao {
                    sessao.selecao = indice;
                }
                self.pedir_diff_revisao(indice, cx);
            }
            AcaoRevisao::Preparar(indice) => {
                if let Some(arquivo) = sessao.arquivos.get(indice) {
                    self.pedir_operacao_revisao(
                        OperacaoRevisao::Preparar {
                            caminho: sessao.caminho.clone(),
                            arquivo: arquivo.caminho.clone(),
                        },
                        cx,
                    );
                }
            }
            AcaoRevisao::Despreparar(indice) => {
                if let Some(arquivo) = sessao.arquivos.get(indice) {
                    self.pedir_operacao_revisao(
                        OperacaoRevisao::Despreparar {
                            caminho: sessao.caminho.clone(),
                            arquivo: arquivo.caminho.clone(),
                        },
                        cx,
                    );
                }
            }
            AcaoRevisao::Descartar(indice) => {
                if let Some(arquivo) = sessao.arquivos.get(indice).cloned() {
                    self.confirm(Dialog::DescartarAlteracao {
                        caminho: sessao.caminho.clone(),
                        arquivo: arquivo.caminho.clone(),
                        estado: arquivo.estado.clone(),
                    });
                    cx.notify();
                }
            }
            AcaoRevisao::EditarCommit => {
                if let Some(sessao) = &mut self.revisao {
                    sessao.editando_commit = true;
                }
                self.caret = usize::MAX;
                cx.notify();
            }
            AcaoRevisao::ConfirmarCommit => self.commit_revisao(cx),
            AcaoRevisao::Atualizar => {
                self.pedir_lista_revisao(sessao.caminho.clone(), cx);
            }
            AcaoRevisao::AbrirExterno => self.abrir_externo_revisao(cx),
            AcaoRevisao::Fechar => self.close_overlay(cx),
        }
    }

    /// Desenha o overlay de revisão; `None` quando não é o ativo.
    pub(super) fn revisao_element(
        &self,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !matches!(self.overlay, Some(Overlay::Revisao)) {
            return None;
        }
        let sessao = self.revisao.as_ref()?;
        let arquivos: Vec<ArquivoRevisao> = sessao
            .arquivos
            .iter()
            .map(|arquivo| ArquivoRevisao {
                caminho: arquivo.caminho.clone(),
                rotulo: arquivo.rotulo().to_owned(),
                staged: arquivo.staged,
                unstaged: arquivo.unstaged,
                nao_rastreado: arquivo.nao_rastreado,
            })
            .collect();
        let props = review_ui::Props {
            worktree: &sessao.nome,
            arquivos: &arquivos,
            selecao: sessao.selecao.min(arquivos.len().saturating_sub(1)),
            diff: &sessao.diff,
            diff_erro: sessao.diff_erro.as_deref(),
            carregando: sessao.carregando_lista || sessao.carregando_diff,
            erro: sessao.erro.as_deref(),
            editando_commit: sessao.editando_commit,
            mensagem_commit: &sessao.mensagem,
            cursor: self.blink_on,
            caret: self.caret,
        };
        let fraco = cx.weak_entity();
        Some(
            review_ui::review(palette, props, move |acao, _, cx| {
                fraco
                    .update(cx, |root, cx| root.on_revisao_action(acao, cx))
                    .ok();
            })
            .into_any_element(),
        )
    }
}
