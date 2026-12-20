//! Catálogo e busca da command palette (`02` §5, `03` §9, FR-040).
//!
//! O `Root` monta os itens (só ele sabe o contexto da tela); aqui ficam o match fuzzy, a ordem e a
//! recência. Tudo puro: a mesma consulta, o mesmo resultado.

/// Grupo do item na lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Categoria {
    /// Ir para uma worktree.
    Worktree,
    /// Abrir/fechar aba.
    Aba,
    /// Dividir, focar, redimensionar.
    Painel,
    /// Rodar/parar script.
    Script,
    /// Abrir Configurações.
    Configuracao,
    /// Notificações.
    Notificacao,
    /// Abrir um agente (presets detectados).
    Agente,
    /// Retomar uma conversa de agente indexada.
    Conversa,
}

impl Categoria {
    /// Rótulo do grupo (pt-BR).
    #[must_use]
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::Aba => "aba",
            Self::Painel => "painel",
            Self::Script => "script",
            Self::Configuracao => "configuração",
            Self::Notificacao => "notificação",
            Self::Agente => "agente",
            Self::Conversa => "conversa",
        }
    }
}

/// Um item do catálogo, já com o contexto da tela resolvido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Identificador estável (vai para a recência; também é o que a UI despacha).
    pub id: String,
    /// Texto principal.
    pub titulo: String,
    /// Texto secundário; também entra na busca.
    pub subtitulo: Option<String>,
    /// Atalho mostrado à direita; também entra na busca (FR-040).
    pub atalho: Option<String>,
    /// Grupo.
    pub categoria: Categoria,
    /// Falso = aparece, mas não executa.
    pub habilitada: bool,
}

/// Quantos ids a recência guarda.
pub const RECENCIA_MAX: usize = 40;

/// Ordem de uso dos itens, do mais recente para o mais antigo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recencia {
    ids: Vec<String>,
}

impl Recencia {
    /// Recência a partir da lista gravada (ignora repetidos e o excedente).
    #[must_use]
    pub fn carregar(ids: impl IntoIterator<Item = String>) -> Self {
        let mut recencia = Self::default();
        for id in ids {
            if recencia.ids.len() == RECENCIA_MAX {
                break;
            }
            if !recencia.ids.contains(&id) {
                recencia.ids.push(id);
            }
        }

        recencia
    }

    /// Marca o item como o último usado.
    pub fn usar(&mut self, id: &str) {
        self.ids.retain(|gravado| gravado != id);
        self.ids.insert(0, id.to_owned());
        self.ids.truncate(RECENCIA_MAX);
    }

    /// Ids gravados, do mais recente para o mais antigo.
    #[must_use]
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// Posição do item na recência (`None` = nunca usado).
    fn posicao(&self, id: &str) -> Option<usize> {
        self.ids.iter().position(|gravado| gravado == id)
    }
}

/// Converte para minúscula sem acento: `notificações` casa com `notificacoes`.
#[must_use]
pub fn dobrar(texto: &str) -> String {
    texto.chars().map(base).collect()
}

/// Caractere dobrado: sem acento e minúsculo (só o ASCII precisa de `to_ascii_lowercase`).
fn base(caractere: char) -> char {
    let base = match caractere {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        outro => outro,
    };

    base.to_ascii_lowercase()
}

/// Pontua o texto contra a consulta; `None` quando a consulta não é subsequência dele.
///
/// A pontuação premia início de palavra (depois de espaço, `-`, `_` ou `/`) mais que letra seguida,
/// que é o que faz `dr` achar "dividir à direita" antes de "adrenalina".
#[must_use]
pub fn pontuar(consulta: &[char], texto: &str) -> Option<u32> {
    let mut pontos = 0;
    let mut restante = consulta.iter().peekable();
    let mut anterior_casou = false;
    let mut anterior: Option<char> = None;

    for caractere in texto.chars() {
        let Some(buscado) = restante.peek() else {
            break;
        };

        if base(caractere) == **buscado {
            let inicio = anterior.is_none_or(|anterior| !anterior.is_alphanumeric());
            pontos += 4;
            if inicio {
                pontos += 8;
            } else if anterior_casou {
                pontos += 2;
            }
            anterior_casou = true;
            restante.next();
        } else {
            anterior_casou = false;
        }

        anterior = Some(caractere);
    }

    restante.peek().is_none().then_some(pontos)
}

/// Índices dos itens visíveis, na ordem de exibição.
#[must_use]
pub fn ordenar(itens: &[Item], consulta: &str, recencia: &Recencia) -> Vec<usize> {
    let letras: Vec<char> = dobrar(consulta)
        .chars()
        .filter(|caractere| !caractere.is_whitespace())
        .collect();

    let mut pontuados: Vec<(usize, u32)> = itens
        .iter()
        .enumerate()
        .filter_map(|(indice, item)| {
            if letras.is_empty() {
                return Some((indice, 0));
            }

            // O melhor entre título, subtítulo e atalho: buscar "Ctrl+Alt+R" acha o split.
            let mut melhor = pontuar(&letras, &dobrar(&item.titulo));
            for extra in item.subtitulo.iter().chain(item.atalho.iter()) {
                let pontos = pontuar(&letras, &dobrar(extra));
                if pontos > melhor {
                    melhor = pontos;
                }
            }

            melhor.map(|pontos| (indice, pontos))
        })
        .collect();

    pontuados.sort_by_key(|(indice, pontos)| {
        let item = &itens[*indice];
        (
            std::cmp::Reverse(*pontos),
            !item.habilitada,
            recencia.posicao(&item.id).unwrap_or(usize::MAX),
            *indice,
        )
    });

    pontuados.into_iter().map(|(indice, _)| indice).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, titulo: &str) -> Item {
        Item {
            id: id.to_owned(),
            titulo: titulo.to_owned(),
            subtitulo: None,
            atalho: None,
            categoria: Categoria::Painel,
            habilitada: true,
        }
    }

    fn titulos(itens: &[Item], consulta: &str, recencia: &Recencia) -> Vec<String> {
        ordenar(itens, consulta, recencia)
            .into_iter()
            .map(|indice| itens[indice].titulo.clone())
            .collect()
    }

    #[test]
    fn fuzzy_acha_por_subsequencia_e_recusa_fora_de_ordem() {
        let consulta: Vec<char> = "dr".chars().collect();
        assert!(pontuar(&consulta, "dividir à direita").is_some());

        let fora: Vec<char> = "zz".chars().collect();
        assert!(pontuar(&fora, "dividir à direita").is_none());
    }

    #[test]
    fn acento_nao_atrapalha_a_busca() {
        assert_eq!(dobrar("Notificações"), "notificacoes");
        let consulta: Vec<char> = "notificacoes".chars().collect();
        assert!(pontuar(&consulta, &dobrar("notificações")).is_some());
    }

    #[test]
    fn inicio_de_palavra_pontua_mais_que_meio_de_palavra() {
        let consulta: Vec<char> = "dr".chars().collect();
        let inicio = pontuar(&consulta, "dividir").expect("casa");
        let meio = pontuar(&consulta, "adrenalina").expect("casa");
        assert!(inicio > meio, "{inicio} deveria passar {meio}");
    }

    #[test]
    fn atalho_entra_na_busca() {
        let mut split = item("dividir-direita", "dividir à direita");
        split.atalho = Some("Ctrl+Alt+R".to_owned());
        let outros = vec![item("nova-aba", "nova aba")];

        let mut todos = vec![split];
        todos.extend(outros);

        assert_eq!(
            titulos(&todos, "ctrl+alt+r", &Recencia::default()),
            ["dividir à direita"]
        );
    }

    #[test]
    fn consulta_vazia_mantem_a_ordem_do_catalogo() {
        let itens = vec![
            item("a", "primeiro"),
            item("b", "segundo"),
            item("c", "terceiro"),
        ];
        assert_eq!(
            titulos(&itens, "", &Recencia::default()),
            ["primeiro", "segundo", "terceiro"]
        );
    }

    #[test]
    fn desabilitado_continua_visivel_e_vai_para_o_fim() {
        let mut desabilitado = item("apagar", "apagar worktree");
        desabilitado.habilitada = false;
        desabilitado.subtitulo = Some("nenhuma worktree selecionada".to_owned());
        let itens = vec![desabilitado, item("nova", "nova aba")];

        assert_eq!(
            titulos(&itens, "", &Recencia::default()),
            ["nova aba", "apagar worktree"]
        );
        assert_eq!(
            titulos(&itens, "apagar", &Recencia::default()),
            ["apagar worktree"],
            "com consulta ele aparece, só não executa"
        );
    }

    #[test]
    fn recencia_sobe_no_desempate_e_nao_duplica() {
        let itens = vec![item("a", "alfa"), item("b", "beta")];
        let mut recencia = Recencia::carregar(["b".to_owned(), "b".to_owned(), "a".to_owned()]);

        assert_eq!(recencia.ids(), ["b", "a"], "repetido fica uma vez");
        assert_eq!(titulos(&itens, "", &recencia), ["beta", "alfa"]);

        recencia.usar("a");
        assert_eq!(recencia.ids(), ["a", "b"]);
        assert_eq!(titulos(&itens, "", &recencia), ["alfa", "beta"]);
    }

    #[test]
    fn recencia_tem_teto() {
        let mut recencia = Recencia::default();
        for indice in 0..(RECENCIA_MAX + 10) {
            recencia.usar(&format!("item-{indice}"));
        }

        assert_eq!(recencia.ids().len(), RECENCIA_MAX);
        assert_eq!(recencia.ids()[0], format!("item-{}", RECENCIA_MAX + 9));
    }

    #[test]
    fn item_sem_match_nao_aparece() {
        let itens = vec![item("a", "alfa"), item("b", "beta")];
        assert_eq!(
            titulos(&itens, "zzz", &Recencia::default()),
            Vec::<String>::new()
        );
    }
}
