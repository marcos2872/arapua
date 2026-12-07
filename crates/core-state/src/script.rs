//! Scripts de repositório e globais (`03` §4, FR-022/FR-023).
//!
//! O arquivo mora no disco; aqui ficam o modelo e as regras: quais tipos existem, o que é um
//! script válido, como repo e globais se combinam e qual é o script primário. Nada de I/O.

use serde::{Deserialize, Serialize};

/// Maior id aceito (bytes).
pub const ID_MAX: usize = 32;
/// Maior nome aceito (bytes).
pub const NOME_MAX: usize = 60;
/// Maior comando aceito (bytes).
pub const COMANDO_MAX: usize = 4000;

/// Tipo de script: decide a cor na linha e o que o menu oferece (`03` §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoScript {
    /// Roda uma vez ao criar a worktree.
    Setup,
    /// Build/start: é o item primário do menu.
    Run,
    /// Testes.
    Test,
    /// Linter.
    Lint,
    /// Formatação.
    Format,
    /// Publicação.
    Deploy,
    /// Qualquer outra coisa.
    Custom,
}

impl TipoScript {
    /// Nome estável no JSON.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Run => "run",
            Self::Test => "test",
            Self::Lint => "lint",
            Self::Format => "format",
            Self::Deploy => "deploy",
            Self::Custom => "custom",
        }
    }

    /// Tipo a partir do nome no JSON; desconhecido fica fora.
    #[must_use]
    pub fn de_nome(nome: &str) -> Option<Self> {
        Some(match nome {
            "setup" => Self::Setup,
            "run" => Self::Run,
            "test" => Self::Test,
            "lint" => Self::Lint,
            "format" => Self::Format,
            "deploy" => Self::Deploy,
            "custom" => Self::Custom,
            _ => return None,
        })
    }

    /// Rótulo curto para a UI (pt-BR).
    #[must_use]
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Setup => "preparação",
            Self::Run => "rodar",
            Self::Test => "testes",
            Self::Lint => "análise",
            Self::Format => "formatação",
            Self::Deploy => "publicar",
            Self::Custom => "comando",
        }
    }
}

/// De onde o script veio: muda só a variável de ambiente (`ARAPUA_SCRIPT_SCOPE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Escopo {
    /// `.arapua/scripts.json` na raiz do repositório.
    Repo,
    /// `$XDG_CONFIG_HOME/arapua/scripts.json`.
    Global,
}

impl Escopo {
    /// Valor de `ARAPUA_SCRIPT_SCOPE`.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::Repo => "repo",
            Self::Global => "global",
        }
    }
}

/// Um script configurado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    /// Identificador único dentro do arquivo.
    pub id: String,
    /// Nome exibido; vazio é normalizado para o `id` na validação.
    #[serde(default)]
    pub nome: String,
    /// Tipo (cor e posição no menu).
    pub tipo: TipoScript,
    /// Linha de shell.
    pub comando: String,
}

/// Script efetivo: o script e onde ele foi definido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Efetivo {
    /// Script.
    pub script: Script,
    /// Arquivo de origem.
    pub escopo: Escopo,
}

/// Por que um script foi recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// `id` fora do formato ou repetido no arquivo.
    Id,
    /// `nome` acima do limite.
    Nome,
    /// `comando` vazio ou acima do limite.
    Comando,
}

impl std::fmt::Display for Motivo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Id => "id inválido ou repetido",
            Self::Nome => "nome longo demais",
            Self::Comando => "comando vazio ou longo demais",
        })
    }
}

impl Script {
    /// Confere os limites e completa o nome vazio com o `id`.
    pub fn validar(&mut self) -> Result<(), Motivo> {
        if !id_valido(&self.id) {
            return Err(Motivo::Id);
        }
        if self.comando.trim().is_empty() || self.comando.len() > COMANDO_MAX {
            return Err(Motivo::Comando);
        }
        if self.nome.is_empty() {
            self.nome.clone_from(&self.id);
        }
        if self.nome.len() > NOME_MAX {
            return Err(Motivo::Nome);
        }

        Ok(())
    }
}

/// `id` no formato `[a-z0-9][a-z0-9-]{0,31}`: é o que vai em `ARAPUA_SCRIPT_ID` e na URL da aba.
#[must_use]
pub fn id_valido(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.is_empty()
        || bytes.len() > ID_MAX
        || !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit()
    {
        return false;
    }

    bytes
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

/// Lista final: repo primeiro, depois os globais; id colidente fica com o do repo (`03` §4.1).
#[must_use]
pub fn efetivos(repo: &[Script], globais: &[Script]) -> Vec<Efetivo> {
    let mut lista: Vec<Efetivo> = repo
        .iter()
        .map(|script| Efetivo {
            script: script.clone(),
            escopo: Escopo::Repo,
        })
        .collect();

    for script in globais {
        if !lista.iter().any(|efetivo| efetivo.script.id == script.id) {
            lista.push(Efetivo {
                script: script.clone(),
                escopo: Escopo::Global,
            });
        }
    }

    lista
}

/// Script primário do menu: o primeiro `run`.
#[must_use]
pub fn principal(efetivos: &[Efetivo]) -> Option<&Efetivo> {
    efetivos
        .iter()
        .find(|efetivo| efetivo.script.tipo == TipoScript::Run)
}

/// Script de preparação, rodado ao criar a worktree.
#[must_use]
pub fn setup(efetivos: &[Efetivo]) -> Option<&Efetivo> {
    efetivos
        .iter()
        .find(|efetivo| efetivo.script.tipo == TipoScript::Setup)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script(id: &str, tipo: TipoScript) -> Script {
        Script {
            id: id.to_owned(),
            nome: id.to_owned(),
            tipo,
            comando: "echo".to_owned(),
        }
    }

    #[test]
    fn nome_do_tipo_ida_e_volta() {
        for tipo in [
            TipoScript::Setup,
            TipoScript::Run,
            TipoScript::Test,
            TipoScript::Lint,
            TipoScript::Format,
            TipoScript::Deploy,
            TipoScript::Custom,
        ] {
            assert_eq!(TipoScript::de_nome(tipo.nome()), Some(tipo));
        }
        assert_eq!(TipoScript::de_nome("shell"), None);
    }

    #[test]
    fn id_invalido_e_recusado() {
        for id in [
            "",
            "-",
            "Run",
            "com espaço",
            "acentuação",
            &"a".repeat(ID_MAX + 1),
        ] {
            assert!(!id_valido(id), "{id:?} deveria ser inválido");
        }
        for id in ["run", "test-2", "0", &"a".repeat(ID_MAX)] {
            assert!(id_valido(id), "{id:?} deveria ser válido");
        }

        let mut invalido = script("Run", TipoScript::Run);
        assert_eq!(invalido.validar(), Err(Motivo::Id));
    }

    #[test]
    fn nome_vazio_vira_id_e_limites_sao_conferidos() {
        let mut anonimo = Script {
            id: "test".to_owned(),
            nome: String::new(),
            tipo: TipoScript::Test,
            comando: "cargo test".to_owned(),
        };
        assert_eq!(anonimo.validar(), Ok(()));
        assert_eq!(anonimo.nome, "test");

        let mut sem_comando = script("run", TipoScript::Run);
        sem_comando.comando = "   ".to_owned();
        assert_eq!(sem_comando.validar(), Err(Motivo::Comando));

        let mut longo = script("run", TipoScript::Run);
        longo.nome = "n".repeat(NOME_MAX + 1);
        assert_eq!(longo.validar(), Err(Motivo::Nome));
    }

    #[test]
    fn repo_sobrepoe_o_global_de_mesmo_id() {
        let repo = vec![script("test", TipoScript::Test)];
        let globais = vec![
            script("test", TipoScript::Custom),
            script("lint", TipoScript::Lint),
        ];

        let lista = efetivos(&repo, &globais);

        assert_eq!(lista.len(), 2, "o id repetido não duplica");
        assert_eq!(lista[0].script.tipo, TipoScript::Test);
        assert_eq!(lista[0].escopo, Escopo::Repo);
        assert_eq!(lista[1].script.id, "lint");
        assert_eq!(lista[1].escopo, Escopo::Global);
    }

    #[test]
    fn primario_e_o_primeiro_run_e_setup_e_o_de_preparacao() {
        let lista = efetivos(
            &[
                script("a", TipoScript::Test),
                script("b", TipoScript::Run),
                script("c", TipoScript::Run),
                script("d", TipoScript::Setup),
            ],
            &[],
        );

        assert_eq!(principal(&lista).map(|e| e.script.id.as_str()), Some("b"));
        assert_eq!(setup(&lista).map(|e| e.script.id.as_str()), Some("d"));
        assert!(principal(&efetivos(&[], &[])).is_none());
    }

    #[test]
    fn lista_vazia_e_ausente_sao_coisas_diferentes_fora_daqui() {
        // O "não configurado" é `None` no arquivo; uma vez carregado, a lista vazia só não tem
        // nada a rodar.
        let vazio = efetivos(&[], &[]);
        assert!(vazio.is_empty());
        assert!(principal(&vazio).is_none());
    }
}
