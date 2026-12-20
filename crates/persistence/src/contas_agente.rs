//! Múltiplas contas de agente por projeto (`T734`).
//!
//! O app guarda só o nome da conta, o diretório de configuração e a escolha por raiz de projeto.
//! Credenciais ficam no formato e no diretório de cada agente (o mesmo princípio do GitHub por
//! projeto em `github.rs`); `contas_agentes.json` nunca recebe token, chave ou senha.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Leitura;

/// Uma conta nomeada de um agente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContaAgente {
    /// Nome curto exibido na tela (também vira nome do diretório ao criar).
    pub nome: String,
    /// Diretório de configuração passado ao agente pelo ambiente.
    pub diretorio: PathBuf,
}

/// Documento de `contas_agentes.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContasAgentes {
    /// Contas por agente (`claude`, `codex`, `opencode`, `pi`).
    #[serde(default)]
    pub contas: BTreeMap<String, Vec<ContaAgente>>,
    /// Conta escolhida por raiz de projeto e agente.
    #[serde(default)]
    pub por_projeto: BTreeMap<PathBuf, BTreeMap<String, String>>,
}

impl ContasAgentes {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("contas_agentes.json")
    }

    /// Carrega tolerante: ausência/corrupção vira documento vazio com aviso.
    #[must_use]
    pub fn carregar() -> (Self, Option<String>) {
        Self::caminho().map_or_else(
            || (Self::default(), None),
            |caminho| Self::carregar_de(&caminho),
        )
    }

    /// Carrega de um caminho resolvido (teste).
    #[must_use]
    pub fn carregar_de(caminho: &Path) -> (Self, Option<String>) {
        match crate::ler::<Self>(caminho) {
            Leitura::Ok(documento) => (Self::limpar(documento.valor), None),
            Leitura::Ausente => (Self::default(), None),
            Leitura::Corrompido => (
                Self::default(),
                Some("contas_agentes.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            Leitura::Ilegivel(erro) => (
                Self::default(),
                Some(format!(
                    "contas_agentes.json ilegível ({erro}); contas vazias"
                )),
            ),
        }
    }

    fn limpar(mut self) -> Self {
        for lista in self.contas.values_mut() {
            lista.retain(|conta| !conta.nome.trim().is_empty() && conta.diretorio.is_absolute());
            let mut vistos = std::collections::BTreeSet::new();
            lista.retain(|conta| vistos.insert(conta.nome.clone()));
        }
        self.contas.retain(|_, lista| !lista.is_empty());
        self
    }

    /// Grava o documento atual.
    pub fn salvar(&self) -> std::io::Result<()> {
        match Self::caminho() {
            Some(caminho) => self.salvar_em(&caminho),
            None => Ok(()),
        }
    }

    /// Grava num caminho resolvido.
    pub fn salvar_em(&self, caminho: &Path) -> std::io::Result<()> {
        crate::escrever_json(caminho, self)
    }

    /// Contas cadastradas de um agente.
    #[must_use]
    pub fn contas_do(&self, agente: &str) -> &[ContaAgente] {
        self.contas.get(agente).map_or(&[], Vec::as_slice)
    }

    /// Conta escolhida para o projeto (raiz do repositório) e agente.
    #[must_use]
    pub fn selecionada(&self, projeto: &Path, agente: &str) -> Option<&ContaAgente> {
        let nome = self.por_projeto.get(projeto)?.get(agente)?;
        self.contas_do(agente)
            .iter()
            .find(|conta| conta.nome == *nome)
    }

    /// Fixa (ou limpa, com `None`) a conta do projeto para o agente.
    pub fn definir(&mut self, projeto: &Path, agente: &str, conta: Option<&str>) -> bool {
        match conta {
            None => {
                let Some(agentes) = self.por_projeto.get_mut(projeto) else {
                    return false;
                };
                let antes = agentes.remove(agente).is_some();
                if agentes.is_empty() {
                    self.por_projeto.remove(projeto);
                }
                antes
            }
            Some(nome) => {
                if !self.contas_do(agente).iter().any(|c| c.nome == nome) {
                    return false;
                }
                self.por_projeto
                    .entry(projeto.to_path_buf())
                    .or_default()
                    .insert(agente.to_owned(), nome.to_owned());
                true
            }
        }
    }

    /// Cria a próxima conta numerada do agente sob `base` (o diretório é criado no disco).
    pub fn nova_conta(&mut self, agente: &str, base: &Path) -> std::io::Result<ContaAgente> {
        if !agentes_conhecidos().contains(&agente) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("agente desconhecido: {agente}"),
            ));
        }
        let lista = self.contas.entry(agente.to_owned()).or_default();
        let mut numero = 1_u32;
        let nome = loop {
            let candidato = format!("conta-{numero}");
            if !lista.iter().any(|conta| conta.nome == candidato)
                && !base.join(agente).join(&candidato).exists()
            {
                break candidato;
            }
            numero += 1;
        };
        let diretorio = base.join(agente).join(&nome);
        std::fs::create_dir_all(&diretorio)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&diretorio, std::fs::Permissions::from_mode(0o700));
        }
        let conta = ContaAgente { nome, diretorio };
        lista.push(conta.clone());
        Ok(conta)
    }
}

/// Agentes com conta configurável.
#[must_use]
pub fn agentes_conhecidos() -> [&'static str; 4] {
    ["claude", "codex", "opencode", "pi"]
}

/// Variáveis de ambiente que apontam o agente para o diretório da conta escolhida.
///
/// Só caminhos: nada de token, chave ou senha. O agente guarda as próprias credenciais dentro do
/// diretório, como faria na configuração padrão.
#[must_use]
pub fn ambiente(agente: &str, diretorio: &Path) -> Vec<(String, String)> {
    let valor = diretorio.display().to_string();
    let chave = match agente {
        "claude" => "CLAUDE_CONFIG_DIR",
        "codex" => "CODEX_HOME",
        "opencode" => "OPENCODE_CONFIG_DIR",
        "pi" => "PI_CODING_AGENT_DIR",
        _ => return Vec::new(),
    };
    vec![(chave.to_owned(), valor)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta_e_escolha_por_projeto() {
        let dir = tempfile::tempdir().expect("dir");
        let caminho = dir.path().join("contas_agentes.json");
        let mut contas = ContasAgentes::default();
        let base = dir.path().join("contas");
        let conta = contas.nova_conta("claude", &base).expect("nova");
        assert_eq!(conta.nome, "conta-1");
        assert!(conta.diretorio.is_dir());
        assert!(contas.definir(Path::new("/repo"), "claude", Some("conta-1")));
        assert!(!contas.definir(Path::new("/repo"), "claude", Some("sumiu")));

        contas.salvar_em(&caminho).expect("salvar");
        let (lido, aviso) = ContasAgentes::carregar_de(&caminho);
        assert_eq!(aviso, None);
        assert_eq!(lido.selecionada(Path::new("/repo"), "claude"), Some(&conta));
        assert_eq!(lido.selecionada(Path::new("/outro"), "claude"), None);
    }

    #[test]
    fn conta_nova_incrementa_e_limpar_descarta_dados_invalidos() {
        let dir = tempfile::tempdir().expect("dir");
        let base = dir.path().join("contas");
        let mut contas = ContasAgentes::default();
        assert_eq!(contas.nova_conta("pi", &base).expect("1").nome, "conta-1");
        assert_eq!(contas.nova_conta("pi", &base).expect("2").nome, "conta-2");
        assert!(contas.nova_conta("desconhecido", &base).is_err());

        let invalido = ContasAgentes {
            contas: [(
                "pi".to_owned(),
                vec![
                    ContaAgente {
                        nome: " ".into(),
                        diretorio: PathBuf::from("/tmp/x"),
                    },
                    ContaAgente {
                        nome: "relativa".into(),
                        diretorio: PathBuf::from("relativa"),
                    },
                ],
            )]
            .into_iter()
            .collect(),
            por_projeto: BTreeMap::new(),
        };
        let limpo = ContasAgentes::limpar(invalido);
        assert!(limpo.contas.is_empty());
    }

    #[test]
    fn ambiente_so_aponta_diretorios_e_nao_credential() {
        let dir = Path::new("/home/ana/.config/arapua/contas/claude/conta-1");
        assert_eq!(
            ambiente("claude", dir),
            [("CLAUDE_CONFIG_DIR".to_owned(), dir.display().to_string())]
        );
        assert_eq!(ambiente("codex", dir)[0].0, "CODEX_HOME");
        assert_eq!(ambiente("opencode", dir)[0].0, "OPENCODE_CONFIG_DIR");
        assert_eq!(ambiente("pi", dir)[0].0, "PI_CODING_AGENT_DIR");
        assert!(ambiente("outro", dir).is_empty());
    }

    #[test]
    fn definir_none_remove_so_o_agente() {
        let dir = tempfile::tempdir().expect("dir");
        let mut contas = ContasAgentes::default();
        contas.nova_conta("claude", dir.path()).expect("claude");
        contas.nova_conta("pi", dir.path()).expect("pi");
        let raiz = Path::new("/repo");
        assert!(contas.definir(raiz, "claude", Some("conta-1")));
        assert!(contas.definir(raiz, "pi", Some("conta-1")));
        assert!(contas.definir(raiz, "claude", None));
        assert!(contas.selecionada(raiz, "claude").is_none());
        assert!(contas.selecionada(raiz, "pi").is_some());
    }
}
