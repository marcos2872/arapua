//! Deeplinks `arapua://<rota>?<query>`, a forma pública de comandar o app (`03` §10.2).
//!
//! O CLI não tem gramática própria: ele monta um deeplink e o manda pelo socket, então tudo o que
//! se pode pedir ao app é o que se pode escrever nesta URL.

use std::path::{Path, PathBuf};

use crate::Erro;
use crate::proto::{Acao, Eixo};

/// Esquema das URLs do app.
pub const ESQUEMA: &str = "arapua://";

/// Percent-encoding dos ids e dos valores de query: tudo o que não é "não reservado" da RFC 3986
/// vira `%XX` — inclusive `/`, que é o separador da rota (`05` §7.2).
#[must_use]
pub fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());

    for byte in texto.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            saida.push(char::from(byte));
        } else {
            saida.push_str(&format!("%{byte:02X}"));
        }
    }

    saida
}

/// Reverte [`escapar`]. `%` solto ou fora de `%XX` é erro: a rota inteira é recusada.
pub fn desescapar(texto: &str) -> Result<String, Erro> {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut indice = 0;

    while indice < bytes.len() {
        match bytes[indice] {
            b'%' => {
                let hex = bytes.get(indice + 1..indice + 3).ok_or_else(|| {
                    Erro::Deeplink(format!("percent-encoding cortado em `{texto}`"))
                })?;
                let hex = std::str::from_utf8(hex).map_err(|_| {
                    Erro::Deeplink(format!("percent-encoding inválido em `{texto}`"))
                })?;
                let byte = u8::from_str_radix(hex, 16).map_err(|_| {
                    Erro::Deeplink(format!("percent-encoding inválido em `{texto}`"))
                })?;
                saida.push(byte);
                indice += 3;
            }
            byte => {
                saida.push(byte);
                indice += 1;
            }
        }
    }

    String::from_utf8(saida).map_err(|_| Erro::Deeplink(format!("`{texto}` não é UTF-8")))
}

/// Id público de um caminho (worktree, repositório).
#[must_use]
pub fn codificar_id(caminho: &Path) -> String {
    escapar(&caminho.to_string_lossy())
}

/// Caminho a partir do id público.
pub fn decodificar_id(texto: &str) -> Result<PathBuf, Erro> {
    Ok(PathBuf::from(desescapar(texto)?))
}

/// Valores da query, já decodificados.
#[derive(Debug, Default)]
struct Query(Vec<(String, String)>);

impl Query {
    fn ler(texto: Option<&str>) -> Result<Self, Erro> {
        let Some(texto) = texto else {
            return Ok(Self::default());
        };

        let mut pares = Vec::new();
        for par in texto.split('&').filter(|par| !par.is_empty()) {
            let (chave, valor) = par.split_once('=').unwrap_or((par, ""));
            pares.push((desescapar(chave)?, desescapar(valor)?));
        }

        Ok(Self(pares))
    }

    fn texto(&self, chave: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(nome, _)| nome == chave)
            .map(|(_, valor)| valor.clone())
    }

    fn numero(&self, chave: &str) -> Result<Option<u64>, Erro> {
        match self.texto(chave) {
            None => Ok(None),
            Some(valor) => valor
                .parse()
                .map(Some)
                .map_err(|_| Erro::Deeplink(format!("`{chave}` precisa ser um número: `{valor}`"))),
        }
    }

    fn booleano(&self, chave: &str) -> bool {
        matches!(
            self.texto(chave).as_deref(),
            Some("1" | "true" | "sim" | "yes")
        )
    }
}

/// Lê a URL como uma ação do app.
pub fn parse(url: &str) -> Result<Acao, Erro> {
    let resto = url
        .strip_prefix(ESQUEMA)
        .ok_or_else(|| Erro::Deeplink(format!("`{url}` não começa com {ESQUEMA}")))?;

    let (caminho, query) = match resto.split_once('?') {
        Some((caminho, query)) => (caminho, Some(query)),
        None => (resto, None),
    };
    let query = Query::ler(query)?;

    let segmentos: Vec<&str> = caminho.split('/').filter(|s| !s.is_empty()).collect();
    let rota = segmentos.as_slice();

    match rota {
        ["open"] => Ok(Acao::AbrirJanela {
            worktree: query
                .texto("worktree")
                .as_deref()
                .map(decodificar_id)
                .transpose()?,
        }),
        ["agent", agente, evento] => {
            let pid = query
                .numero("pid")?
                .map(u32::try_from)
                .transpose()
                .map_err(|_| Erro::Deeplink("`pid` fora do intervalo".to_owned()))?;
            Ok(Acao::PresencaDeAgente {
                agente: desescapar(agente)?,
                evento: desescapar(evento)?,
                cwd: query
                    .texto("cwd")
                    .as_deref()
                    .map(decodificar_id)
                    .transpose()?,
                pid,
            })
        }
        ["broadcast"] => Ok(Acao::Difundir {
            texto: query
                .texto("texto")
                .filter(|texto| !texto.trim().is_empty())
                .ok_or_else(|| Erro::Deeplink("`broadcast` precisa de `texto=`".to_owned()))?,
            todos: query.booleano("all"),
        }),
        ["settings"] => Ok(Acao::AbrirConfiguracoes { secao: None }),
        ["settings", secao] => Ok(Acao::AbrirConfiguracoes {
            secao: Some(desescapar(secao)?),
        }),
        ["repo", id, acao] => {
            let caminho = decodificar_id(id)?;
            match *acao {
                "add" => Ok(Acao::AbrirRepositorio { caminho }),
                "remove" => Ok(Acao::RemoverRepositorio { caminho }),
                outra => Err(Erro::Deeplink(format!(
                    "ação de repo desconhecida: `{outra}`"
                ))),
            }
        }
        ["worktree", id, resto @ ..] => {
            let caminho = decodificar_id(id)?;
            acao_da_worktree(&caminho, resto, &query)
        }
        ["agenda", "cancel", id] => Ok(Acao::CancelarAgendamento {
            id: desescapar(id)?,
        }),
        // Rotas planas: o CLI manda assim (os ids de aba e painel são globais).
        ["tab", resto @ ..] => acao_da_aba(resto, &query, None),
        ["pane", resto @ ..] => acao_do_painel(resto, &query),
        [] => Err(Erro::Deeplink("deeplink sem rota".to_owned())),
        [outra, ..] => Err(Erro::Deeplink(format!(
            "rota desconhecida: `{outra}` (veja `arapua help`)"
        ))),
    }
}

/// Ações aninhadas em `worktree/<id>/…`.
fn acao_da_worktree(caminho: &Path, resto: &[&str], query: &Query) -> Result<Acao, Erro> {
    match resto {
        ["select"] => Ok(Acao::SelecionarWorktree(caminho.to_path_buf())),
        ["archive"] => Ok(Acao::ArquivarWorktree {
            caminho: caminho.to_path_buf(),
            arquivada: true,
        }),
        ["unarchive"] => Ok(Acao::ArquivarWorktree {
            caminho: caminho.to_path_buf(),
            arquivada: false,
        }),
        ["pin"] => Ok(Acao::DefinirFixo {
            caminho: caminho.to_path_buf(),
            fixa: true,
        }),
        ["unpin"] => Ok(Acao::DefinirFixo {
            caminho: caminho.to_path_buf(),
            fixa: false,
        }),
        ["delete"] => Ok(Acao::ApagarWorktree(caminho.to_path_buf())),
        ["new"] => Ok(Acao::CriarWorktree {
            repositorio: caminho.to_path_buf(),
            branch: query
                .texto("branch")
                .filter(|branch| !branch.trim().is_empty())
                .ok_or_else(|| Erro::Deeplink("`worktree new` precisa de `branch=`".to_owned()))?,
            base: query.texto("base"),
            prompt: query.texto("prompt"),
        }),
        ["tab", acao @ ..] => acao_da_aba(acao, query, Some(caminho.to_path_buf())),
        ["pane", acao @ ..] => acao_do_painel(acao, query),
        ["agenda"] => {
            let script = query
                .texto("script")
                .filter(|texto| !texto.trim().is_empty());
            let prompt = query
                .texto("prompt")
                .filter(|texto| !texto.trim().is_empty());
            if script.is_some() == prompt.is_some() {
                return Err(Erro::Deeplink(
                    "`worktree …/agenda` precisa de script= ou prompt= (só um)".to_owned(),
                ));
            }
            let apos_falha = query.texto("on").as_deref() == Some("failure");
            let atraso_segundos = query.numero("after")?;
            if !apos_falha && atraso_segundos.is_none() {
                return Err(Erro::Deeplink(
                    "`worktree …/agenda` precisa de after=<segundos> ou on=failure".to_owned(),
                ));
            }
            Ok(Acao::Agendar {
                worktree: caminho.to_path_buf(),
                nome: query.texto("name"),
                script,
                prompt,
                atraso_segundos,
                apos_falha,
            })
        }
        [] => Err(Erro::Deeplink(
            "falta a ação da worktree (select, archive, tab/new, …)".to_owned(),
        )),
        [outra, ..] => Err(Erro::Deeplink(format!(
            "ação de worktree desconhecida: `{outra}`"
        ))),
    }
}

fn acao_da_aba(rota: &[&str], query: &Query, worktree: Option<PathBuf>) -> Result<Acao, Erro> {
    // `tab/<n>/<ação>` ou `tab/<ação>` (sem alvo: a aba focada).
    let (aba, acao) = match rota {
        [id, acao @ ..] if id.parse::<u64>().is_ok() => (
            Some(
                id.parse()
                    .map_err(|_| Erro::Deeplink(format!("aba inválida: `{id}`")))?,
            ),
            acao,
        ),
        acao => (None, acao),
    };

    match acao {
        ["new"] => Ok(Acao::NovaAba {
            worktree,
            alvo: query.numero("pane")?,
            titulo: query.texto("title"),
            entrada: query.texto("input"),
            fundo: query.booleano("background"),
        }),
        ["focus"] => Ok(Acao::FocarAba(aba)),
        ["close"] => Ok(Acao::FecharAba(aba)),
        ["send"] => Ok(Acao::EnviarTexto {
            aba,
            texto: query
                .texto("input")
                .ok_or_else(|| Erro::Deeplink("`send` precisa de `input=`".to_owned()))?,
        }),
        ["rename"] => Ok(Acao::RenomearAba {
            aba,
            titulo: query
                .texto("title")
                .ok_or_else(|| Erro::Deeplink("`rename` precisa de `title=`".to_owned()))?,
        }),
        [] => Err(Erro::Deeplink("falta a ação da aba".to_owned())),
        [outra, ..] => Err(Erro::Deeplink(format!(
            "ação de aba desconhecida: `{outra}`"
        ))),
    }
}

fn acao_do_painel(rota: &[&str], query: &Query) -> Result<Acao, Erro> {
    let (painel, acao) = match rota {
        [id, acao @ ..] if id.parse::<u64>().is_ok() => (
            Some(
                id.parse()
                    .map_err(|_| Erro::Deeplink(format!("painel inválido: `{id}`")))?,
            ),
            acao,
        ),
        acao => (query.numero("pane")?, acao),
    };

    match acao {
        ["split"] => Ok(Acao::DividirPainel {
            painel,
            entrada: query.texto("input"),
            eixo: match query.texto("direction").as_deref() {
                Some("h" | "horizontal") => Eixo::Horizontal,
                Some("v" | "vertical") => Eixo::Vertical,
                Some(outro) => {
                    return Err(Erro::Deeplink(format!(
                        "`direction` aceita h ou v, não `{outro}`"
                    )));
                }
                None => Eixo::Horizontal,
            },
        }),
        ["focus"] => Ok(Acao::FocarPainel { painel }),
        ["close"] => Ok(Acao::FecharPainel { painel }),
        ["next"] => Ok(Acao::CiclarFoco { proximo: true }),
        ["prev"] => Ok(Acao::CiclarFoco { proximo: false }),
        [] => Err(Erro::Deeplink("falta a ação do painel".to_owned())),
        [outra, ..] => Err(Erro::Deeplink(format!(
            "ação de painel desconhecida: `{outra}`"
        ))),
    }
}

/// Monta a URL de uma ação (o caminho inverso de [`parse`]).
#[must_use]
pub fn codificar(acao: &Acao) -> String {
    let mut url = String::from(ESQUEMA);

    match acao {
        Acao::AbrirJanela { worktree } => {
            url.push_str("open");
            if let Some(caminho) = worktree {
                url.push_str("?worktree=");
                url.push_str(&codificar_id(caminho));
            }
        }
        Acao::PresencaDeAgente {
            agente,
            evento,
            cwd,
            pid,
        } => {
            url.push_str("agent/");
            url.push_str(&escapar(agente));
            url.push('/');
            url.push_str(&escapar(evento));

            let mut primeira = true;
            if let Some(cwd) = cwd {
                url.push_str(if primeira { "?" } else { "&" });
                primeira = false;
                url.push_str("cwd=");
                url.push_str(&codificar_id(cwd));
            }
            if let Some(pid) = pid {
                url.push_str(if primeira { "?" } else { "&" });
                url.push_str(&format!("pid={pid}"));
            }
        }
        Acao::Difundir { texto, todos } => {
            url.push_str("broadcast");
            let mut query: Vec<(&str, String)> = vec![("texto", texto.clone())];
            if *todos {
                query.push(("all", "true".to_owned()));
            }
            push_query(&mut url, &query);
        }
        Acao::AbrirConfiguracoes { secao } => {
            url.push_str("settings");
            if let Some(secao) = secao {
                url.push('/');
                url.push_str(&escapar(secao));
            }
        }
        Acao::AbrirRepositorio { caminho } => {
            url.push_str("repo/");
            url.push_str(&codificar_id(caminho));
            url.push_str("/add");
        }
        Acao::RemoverRepositorio { caminho } => {
            url.push_str("repo/");
            url.push_str(&codificar_id(caminho));
            url.push_str("/remove");
        }
        Acao::CriarWorktree {
            repositorio,
            branch,
            base,
            prompt,
        } => {
            url.push_str("worktree/");
            url.push_str(&codificar_id(repositorio));
            url.push_str("/new");
            let mut query: Vec<(&str, String)> = vec![("branch", branch.clone())];
            if let Some(base) = base {
                query.push(("base", base.clone()));
            }
            if let Some(prompt) = prompt {
                query.push(("prompt", prompt.clone()));
            }
            push_query(&mut url, &query);
        }
        Acao::SelecionarWorktree(caminho) => worktree_url(&mut url, caminho, "select"),
        Acao::ArquivarWorktree { caminho, arquivada } => worktree_url(
            &mut url,
            caminho,
            if *arquivada { "archive" } else { "unarchive" },
        ),
        Acao::DefinirFixo { caminho, fixa } => {
            worktree_url(&mut url, caminho, if *fixa { "pin" } else { "unpin" });
        }
        Acao::ApagarWorktree(caminho) => worktree_url(&mut url, caminho, "delete"),
        Acao::NovaAba {
            worktree,
            alvo,
            titulo,
            entrada,
            fundo,
        } => {
            match worktree {
                Some(caminho) => {
                    url.push_str("worktree/");
                    url.push_str(&codificar_id(caminho));
                    url.push_str("/tab/new");
                }
                None => url.push_str("tab/new"),
            }

            let mut query: Vec<(&str, String)> = Vec::new();
            if let Some(alvo) = alvo {
                query.push(("pane", alvo.to_string()));
            }
            if let Some(titulo) = titulo {
                query.push(("title", titulo.clone()));
            }
            if let Some(entrada) = entrada {
                query.push(("input", entrada.clone()));
            }
            if *fundo {
                query.push(("background", "true".to_owned()));
            }
            push_query(&mut url, &query);
        }
        Acao::FocarAba(aba) => aba_url(&mut url, *aba, "focus", &[]),
        Acao::FecharAba(aba) => aba_url(&mut url, *aba, "close", &[]),
        Acao::RenomearAba { aba, titulo } => {
            aba_url(&mut url, *aba, "rename", &[("title", titulo.clone())]);
        }
        Acao::Agendar {
            worktree,
            nome,
            script,
            prompt,
            atraso_segundos,
            apos_falha,
        } => {
            url.push_str("worktree/");
            url.push_str(&codificar_id(worktree));
            url.push_str("/agenda");
            let mut query: Vec<(&str, String)> = Vec::new();
            if let Some(nome) = nome {
                query.push(("name", nome.clone()));
            }
            if let Some(script) = script {
                query.push(("script", script.clone()));
            }
            if let Some(prompt) = prompt {
                query.push(("prompt", prompt.clone()));
            }
            if let Some(atraso) = atraso_segundos {
                query.push(("after", atraso.to_string()));
            }
            if *apos_falha {
                query.push(("on", "failure".to_owned()));
            }
            push_query(&mut url, &query);
        }
        Acao::CancelarAgendamento { id } => {
            url.push_str("agenda/cancel/");
            url.push_str(&escapar(id));
        }
        Acao::EnviarTexto { aba, texto } => {
            aba_url(&mut url, *aba, "send", &[("input", texto.clone())]);
        }
        Acao::DividirPainel {
            painel,
            eixo,
            entrada,
        } => {
            let mut query: Vec<(&str, String)> = vec![(
                "direction",
                match eixo {
                    Eixo::Horizontal => "h".to_owned(),
                    Eixo::Vertical => "v".to_owned(),
                },
            )];
            if let Some(painel) = painel {
                query.push(("pane", painel.to_string()));
            }
            if let Some(entrada) = entrada {
                query.push(("input", entrada.clone()));
            }
            painel_url(&mut url, None, "split", &query);
        }
        Acao::CiclarFoco { proximo } => {
            painel_url(&mut url, None, if *proximo { "next" } else { "prev" }, &[]);
        }
        Acao::FocarPainel { painel } => painel_url(&mut url, *painel, "focus", &[]),
        Acao::FecharPainel { painel } => painel_url(&mut url, *painel, "close", &[]),
    }

    url
}

fn worktree_url(url: &mut String, caminho: &Path, acao: &str) {
    url.push_str("worktree/");
    url.push_str(&codificar_id(caminho));
    url.push('/');
    url.push_str(acao);
}

fn aba_url(url: &mut String, aba: Option<u64>, acao: &str, query: &[(&str, String)]) {
    url.push_str("tab/");
    if let Some(aba) = aba {
        url.push_str(&aba.to_string());
        url.push('/');
    }
    url.push_str(acao);
    push_query(url, query);
}

fn painel_url(url: &mut String, painel: Option<u64>, acao: &str, query: &[(&str, String)]) {
    url.push_str("pane/");
    if let Some(painel) = painel {
        url.push_str(&painel.to_string());
        url.push('/');
    }
    url.push_str(acao);
    push_query(url, query);
}

fn push_query(url: &mut String, pares: &[(&str, String)]) {
    if pares.is_empty() {
        return;
    }

    url.push('?');
    for (indice, (chave, valor)) in pares.iter().enumerate() {
        if indice > 0 {
            url.push('&');
        }
        url.push_str(chave);
        url.push('=');
        url.push_str(&escapar(valor));
    }
}

#[cfg(test)]
mod tests {
    use super::{codificar, codificar_id, decodificar_id, desescapar, escapar, parse};
    use crate::proto::{Acao, Eixo};
    use std::path::PathBuf;

    const WORKTREE: &str = "/home/ana/api/.worktrees/x";

    fn url_de_worktree(acao: &str) -> String {
        format!(
            "arapua://worktree/{}/{acao}",
            codificar_id(&PathBuf::from(WORKTREE))
        )
    }

    #[test]
    fn id_percent_encoded_ida_e_volta() {
        let id = codificar_id(&PathBuf::from(WORKTREE));
        assert!(id.contains('%'), "o `/` do caminho também é escapado: {id}");
        assert_eq!(
            decodificar_id(&id).expect("caminho"),
            PathBuf::from(WORKTREE)
        );
    }

    #[test]
    fn escape_do_que_nao_e_reservado() {
        assert_eq!(escapar("a-z_0.9~"), "a-z_0.9~");
        assert_eq!(escapar("a b/c"), "a%20b%2Fc");
        assert_eq!(desescapar("a%20b%2Fc").expect("texto"), "a b/c");
        assert_eq!(
            desescapar("acentua%C3%A7%C3%A3o").expect("texto"),
            "acentuação"
        );
    }

    #[test]
    fn percent_encoding_invalido_e_erro() {
        assert!(desescapar("%").is_err());
        assert!(desescapar("%zz").is_err());
        assert!(desescapar("%C3").is_err(), "byte solto não é UTF-8");
    }

    #[test]
    fn rotas_de_worktree() {
        assert_eq!(
            parse(&url_de_worktree("select")).expect("rota"),
            Acao::SelecionarWorktree(PathBuf::from(WORKTREE))
        );
        assert_eq!(
            parse(&url_de_worktree("archive")).expect("rota"),
            Acao::ArquivarWorktree {
                caminho: PathBuf::from(WORKTREE),
                arquivada: true
            }
        );
        assert_eq!(
            parse(&url_de_worktree("pin")).expect("rota"),
            Acao::DefinirFixo {
                caminho: PathBuf::from(WORKTREE),
                fixa: true
            }
        );
        assert_eq!(
            parse(&url_de_worktree("delete")).expect("rota"),
            Acao::ApagarWorktree(PathBuf::from(WORKTREE))
        );
    }

    #[test]
    fn aba_nova_lê_input_titulo_painel_e_fundo() {
        let url = format!(
            "{}?pane=3&title=testes&input=make%20test&background=true",
            url_de_worktree("tab/new")
        );
        assert_eq!(
            parse(&url).expect("rota"),
            Acao::NovaAba {
                worktree: Some(PathBuf::from(WORKTREE)),
                alvo: Some(3),
                titulo: Some("testes".into()),
                entrada: Some("make test".into()),
                fundo: true
            }
        );
    }

    #[test]
    fn ações_de_aba_com_e_sem_alvo() {
        let com_alvo = format!("{}?input=ls", url_de_worktree("tab/3/send"));
        assert_eq!(
            parse(&com_alvo).expect("rota"),
            Acao::EnviarTexto {
                aba: Some(3),
                texto: "ls".into()
            }
        );

        let sem_alvo = "arapua://tab/send?input=ls".to_owned();
        assert_eq!(
            parse(&sem_alvo).expect("rota"),
            Acao::EnviarTexto {
                aba: None,
                texto: "ls".into()
            }
        );

        assert_eq!(
            parse(&url_de_worktree("tab/3/close")).expect("rota"),
            Acao::FecharAba(Some(3))
        );
        assert_eq!(
            parse(&url_de_worktree("tab/3/rename?title=testes")).expect("rota"),
            Acao::RenomearAba {
                aba: Some(3),
                titulo: "testes".into()
            }
        );
    }

    #[test]
    fn ações_de_painel() {
        assert_eq!(
            parse(&url_de_worktree(
                "pane/split?direction=v&pane=2&input=make%20test"
            ))
            .expect("rota"),
            Acao::DividirPainel {
                painel: Some(2),
                eixo: Eixo::Vertical,
                entrada: Some("make test".into())
            }
        );
        assert_eq!(
            parse(&url_de_worktree("pane/next")).expect("rota"),
            Acao::CiclarFoco { proximo: true }
        );
        assert_eq!(
            parse(&url_de_worktree("pane/4/focus")).expect("rota"),
            Acao::FocarPainel { painel: Some(4) }
        );
        assert_eq!(
            parse(&url_de_worktree("pane/close")).expect("rota"),
            Acao::FecharPainel { painel: None }
        );
    }

    #[test]
    fn abrir_janela_e_configuracoes() {
        assert_eq!(
            parse("arapua://open").expect("rota"),
            Acao::AbrirJanela { worktree: None }
        );
        assert_eq!(
            parse("arapua://open?worktree=%2Ftmp%2Fx").expect("rota"),
            Acao::AbrirJanela {
                worktree: Some(PathBuf::from("/tmp/x"))
            }
        );
        assert_eq!(
            parse("arapua://settings").expect("rota"),
            Acao::AbrirConfiguracoes { secao: None }
        );
        assert_eq!(
            parse("arapua://settings/atalhos").expect("rota"),
            Acao::AbrirConfiguracoes {
                secao: Some("atalhos".into())
            }
        );
    }

    #[test]
    fn rotas_de_repo_e_worktree_novo() {
        let add = format!(
            "arapua://repo/{}/add",
            codificar_id(PathBuf::from("/home/ana/api").as_path())
        );
        assert_eq!(
            parse(&add).expect("repo add"),
            Acao::AbrirRepositorio {
                caminho: PathBuf::from("/home/ana/api")
            }
        );
        let novo = format!(
            "{}?branch=feat%2Fnova&base=main&prompt=oi",
            url_de_worktree("new")
        );
        assert_eq!(
            parse(&novo).expect("worktree new"),
            Acao::CriarWorktree {
                repositorio: PathBuf::from(WORKTREE),
                branch: "feat/nova".into(),
                base: Some("main".into()),
                prompt: Some("oi".into()),
            }
        );
        assert!(parse(&url_de_worktree("new")).is_err(), "falta branch");
    }

    #[test]
    fn pid_acima_de_u32_e_recusado_em_vez_de_truncar() {
        assert!(
            parse("arapua://agent/opencode/busy?pid=4294967296").is_err(),
            "pid não pode truncar para outro processo"
        );
        assert_eq!(
            parse("arapua://agent/opencode/busy?pid=42").expect("pid válido"),
            Acao::PresencaDeAgente {
                agente: "opencode".into(),
                evento: "busy".into(),
                cwd: None,
                pid: Some(42),
            }
        );
    }

    #[test]
    fn rota_desconhecida_e_erro_com_o_nome() {
        let erro = parse("arapua://estrelas/1").expect_err("erro");
        assert!(erro.to_string().contains("estrelas"), "{erro}");

        assert!(parse("https://exemplo.com").is_err());
        assert!(parse("arapua://").is_err());
        assert!(parse(&url_de_worktree("tab/nao-numero/close")).is_err());
        assert!(parse(&format!("{}&direction=x", url_de_worktree("pane/split"))).is_err());
        assert!(
            parse(&url_de_worktree("tab/send")).is_err(),
            "send sem input"
        );
    }

    #[test]
    fn agenda_recusa_acao_ambigua_ou_sem_gatilho() {
        assert!(
            parse(&url_de_worktree("agenda?prompt=oi")).is_err(),
            "sem gatilho"
        );
        assert!(
            parse(&url_de_worktree("agenda?script=test&prompt=oi&after=60")).is_err(),
            "script e prompt juntos"
        );
        assert!(
            parse(&url_de_worktree("agenda?on=failure")).is_err(),
            "sem script nem prompt"
        );
    }

    #[test]
    fn codificar_e_o_inverso_de_parse() {
        let acoes = [
            Acao::AbrirJanela { worktree: None },
            Acao::AbrirJanela {
                worktree: Some(PathBuf::from(WORKTREE)),
            },
            Acao::AbrirConfiguracoes {
                secao: Some("atalhos".into()),
            },
            Acao::PresencaDeAgente {
                agente: "opencode".into(),
                evento: "busy".into(),
                cwd: Some(PathBuf::from(WORKTREE)),
                pid: Some(42),
            },
            Acao::PresencaDeAgente {
                agente: "pi".into(),
                evento: "idle".into(),
                cwd: None,
                pid: None,
            },
            Acao::NovaAba {
                worktree: Some(PathBuf::from(WORKTREE)),
                alvo: Some(1),
                titulo: Some("testes & afins".into()),
                entrada: Some("make test".into()),
                fundo: false,
            },
            Acao::NovaAba {
                worktree: None,
                alvo: None,
                titulo: None,
                entrada: None,
                fundo: false,
            },
            Acao::FocarAba(None),
            Acao::FecharAba(Some(9)),
            Acao::RenomearAba {
                aba: Some(2),
                titulo: "ação".into(),
            },
            Acao::EnviarTexto {
                aba: Some(2),
                texto: "printf 'oi\\n'".into(),
            },
            Acao::DividirPainel {
                painel: Some(1),
                eixo: Eixo::Vertical,
                entrada: Some("ls".into()),
            },
            Acao::CiclarFoco { proximo: false },
            Acao::FocarPainel { painel: None },
            Acao::FecharPainel { painel: Some(5) },
            Acao::SelecionarWorktree(PathBuf::from(WORKTREE)),
            Acao::ArquivarWorktree {
                caminho: PathBuf::from(WORKTREE),
                arquivada: false,
            },
            Acao::DefinirFixo {
                caminho: PathBuf::from(WORKTREE),
                fixa: true,
            },
            Acao::ApagarWorktree(PathBuf::from(WORKTREE)),
            Acao::AbrirRepositorio {
                caminho: PathBuf::from("/home/ana/api"),
            },
            Acao::RemoverRepositorio {
                caminho: PathBuf::from("/home/ana/api"),
            },
            Acao::CriarWorktree {
                repositorio: PathBuf::from("/home/ana/api"),
                branch: "feat/nova".into(),
                base: Some("main".into()),
                prompt: Some("corrija o teste".into()),
            },
            Acao::Agendar {
                worktree: PathBuf::from(WORKTREE),
                nome: Some("testes".into()),
                script: Some("test".into()),
                prompt: None,
                atraso_segundos: Some(1800),
                apos_falha: false,
            },
            Acao::Agendar {
                worktree: PathBuf::from(WORKTREE),
                nome: None,
                script: None,
                prompt: Some("revise o diff".into()),
                atraso_segundos: None,
                apos_falha: true,
            },
            Acao::CancelarAgendamento {
                id: "ag-1-0".into(),
            },
        ];

        for acao in acoes {
            let url = codificar(&acao);
            assert_eq!(parse(&url).expect(&url), acao, "url: {url}");
        }
    }
}

#[cfg(test)]
mod broadcast_tests {
    use super::*;

    #[test]
    fn broadcast_ida_e_volta() {
        for todos in [false, true] {
            let acao = Acao::Difundir {
                texto: "rode os testes".to_owned(),
                todos,
            };
            let url = codificar(&acao);
            assert_eq!(parse(&url).expect("parse"), acao, "{url}");
        }
        let acao = Acao::Difundir {
            texto: "oi".to_owned(),
            todos: false,
        };
        let url = codificar(&acao);
        assert_eq!(parse(&url).expect("parse"), acao);
    }
}
