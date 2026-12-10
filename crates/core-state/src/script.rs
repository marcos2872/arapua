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

/// Id a partir do nome: minúsculo, sem acento, só `[a-z0-9-]`, até [`ID_MAX`] bytes.
///
/// É o que o modal de adicionar comando faz com o nome digitado ("Rodar testes" → `rodar-testes`).
#[must_use]
pub fn id_a_partir_do_nome(nome: &str, usados: &[String]) -> String {
    let mut id = String::new();
    let mut ultimo_traco = true;

    for caractere in crate::paleta::dobrar(nome).chars() {
        if caractere.is_ascii_alphanumeric() {
            id.push(caractere);
            ultimo_traco = false;
        } else if !ultimo_traco {
            id.push('-');
            ultimo_traco = true;
        }

        if id.len() == ID_MAX {
            break;
        }
    }

    let mut id = id.trim_matches('-').to_owned();
    if id.is_empty() {
        id = "comando".to_owned();
    }
    id.truncate(ID_MAX);

    // Colisão ganha sufixo numérico: `run`, `run-2`, `run-3`…
    if usados.contains(&id) {
        for sufixo in 2..100 {
            let candidato = format!("{}-{sufixo}", id.trim_end_matches('-'));
            let candidato = if candidato.len() > ID_MAX {
                format!(
                    "{}-{sufixo}",
                    &id[..ID_MAX.saturating_sub(sufixo.to_string().len() + 1)]
                )
            } else {
                candidato
            };

            if !usados.contains(&candidato) {
                return candidato;
            }
        }
    }

    id
}

/// Script novo digitado na UI, com o id derivado do nome e os limites conferidos.
pub fn novo(
    nome: &str,
    comando: &str,
    tipo: TipoScript,
    usados: &[String],
) -> Result<Script, Motivo> {
    let mut script = Script {
        id: id_a_partir_do_nome(nome, usados),
        nome: nome.trim().to_owned(),
        tipo,
        comando: comando.trim().to_owned(),
    };
    script.validar()?;

    Ok(script)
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

/// Rótulo da ação de rodar: não repete o verbo quando o nome do script já começa com ele.
#[must_use]
pub fn rotulo_rodar(nome: &str) -> String {
    if nome.to_lowercase().starts_with("rodar") {
        nome.to_owned()
    } else {
        format!("rodar {nome}")
    }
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
    fn id_vem_do_nome_sem_acento_e_sem_espaco() {
        let sem = |nome: &str| id_a_partir_do_nome(nome, &[]);

        assert_eq!(sem("Rodar testes"), "rodar-testes");
        assert_eq!(sem("  deploy  produção!!  "), "deploy-producao");
        assert_eq!(sem("--já era--"), "ja-era");
        assert_eq!(sem("🔥"), "comando", "só símbolo vira o id padrão");
        assert_eq!(id_a_partir_do_nome(&"a".repeat(80), &[]).len(), ID_MAX);
    }

    #[test]
    fn id_repetido_ganha_sufixo() {
        let usados = vec!["run".to_owned(), "run-2".to_owned()];
        assert_eq!(id_a_partir_do_nome("run", &usados), "run-3");
    }

    #[test]
    fn novo_confere_nome_e_comando() {
        let script = novo("Build", "cargo build", TipoScript::Run, &[]).expect("válido");
        assert_eq!(script.id, "build");
        assert_eq!(script.nome, "Build");
        assert_eq!(script.tipo, TipoScript::Run);

        // Comando vazio é recusado; nome vazio vira o id (que sem letras vira `comando`).
        assert_eq!(
            novo("Build", "   ", TipoScript::Run, &[]),
            Err(Motivo::Comando)
        );
        assert_eq!(
            novo("", "echo oi", TipoScript::Run, &[]).map(|novo| novo.nome),
            Ok("comando".to_owned())
        );
    }

    #[test]
    fn rotulo_de_rodar_nao_repete_o_verbo() {
        assert_eq!(rotulo_rodar("testes"), "rodar testes");
        assert_eq!(rotulo_rodar("rodar"), "rodar");
        assert_eq!(rotulo_rodar("Rodar tudo"), "Rodar tudo");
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
