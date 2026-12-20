//! Contas de agente por projeto (`T734`): só diretório/ambiente, nunca credenciais.

use super::*;
use crate::ui::settings::ContaDeAgenteRow;

impl Root {
    /// Linhas da tela de Configurações para escolher a conta de cada agente no projeto ativo.
    pub(super) fn contas_da_tela(&self) -> Vec<ContaDeAgenteRow> {
        let raiz = self.raiz_do_repo_selecionado();
        let projeto = raiz.as_ref().map(|caminho| {
            caminho
                .file_name()
                .and_then(|nome| nome.to_str())
                .map_or_else(|| caminho.display().to_string(), str::to_owned)
        });
        persistence::contas_agente::agentes_conhecidos()
            .into_iter()
            .map(|agente| ContaDeAgenteRow {
                agente,
                contas: self
                    .contas_agentes
                    .contas_do(agente)
                    .iter()
                    .map(|conta| conta.nome.clone())
                    .collect(),
                selecionada: raiz
                    .as_ref()
                    .and_then(|caminho| self.contas_agentes.selecionada(caminho, agente))
                    .map(|conta| conta.nome.clone()),
                projeto: projeto.clone(),
            })
            .collect()
    }

    /// Variáveis de ambiente das contas escolhidas para a raiz do projeto.
    pub(super) fn ambiente_das_contas(&self, raiz: &Path) -> Vec<(String, String)> {
        let mut envs = Vec::new();
        for agente in persistence::contas_agente::agentes_conhecidos() {
            if let Some(conta) = self.contas_agentes.selecionada(raiz, agente) {
                envs.extend(persistence::contas_agente::ambiente(
                    agente,
                    &conta.diretorio,
                ));
            }
        }
        envs
    }

    fn salvar_contas(&self) {
        let contas = self.contas_agentes.clone();
        let erros = self.gravador.envio_erro();
        self.gravador.enviar(move || {
            if let Err(erro) = contas.salvar() {
                crate::log_warn!("contas_agentes.json não foi gravado: {erro}");
                let _ = erros.send(format!("não deu para salvar as contas: {erro}"));
            }
        });
    }

    /// Fixa (ou volta ao padrão, com vazio) a conta do agente no projeto ativo.
    pub(super) fn definir_conta_agente(
        &mut self,
        agente: &str,
        conta: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(raiz) = self.raiz_do_repo_selecionado() else {
            self.state.last_error =
                Some("abra um repositório para escolher a conta do agente".to_owned());
            cx.notify();
            return;
        };
        let conta = conta.trim();
        let opcao = (!conta.is_empty()).then_some(conta);
        self.contas_agentes.definir(&raiz, agente, opcao);
        self.salvar_contas();
        cx.notify();
    }

    /// Cria a próxima conta numerada do agente e já a escolhe no projeto ativo.
    pub(super) fn nova_conta_agente(&mut self, agente: &str, cx: &mut Context<Self>) {
        let Some(base) = persistence::config("contas_agentes.json")
            .and_then(|caminho| caminho.parent().map(|pai| pai.join("contas")))
        else {
            self.state.last_error = Some("sem diretório de configuração para contas".to_owned());
            cx.notify();
            return;
        };
        match self.contas_agentes.nova_conta(agente, &base) {
            Ok(conta) => {
                if let Some(raiz) = self.raiz_do_repo_selecionado() {
                    self.contas_agentes
                        .definir(&raiz, agente, Some(&conta.nome));
                }
                self.salvar_contas();
                self.status_sucesso = Some((
                    format!(
                        "conta {} de {agente} criada em {}",
                        conta.nome,
                        conta.diretorio.display()
                    ),
                    Instant::now() + Duration::from_secs(4),
                ));
            }
            Err(erro) => {
                self.state.last_error = Some(format!("conta não criada: {erro}"));
            }
        }
        cx.notify();
    }
}
