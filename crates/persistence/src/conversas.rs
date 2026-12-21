//! Conversas dos agentes indexadas por projeto e leitura local de uso de tokens (`T731`/`T732`).
//!
//! O índice é só cache em `$XDG_CONFIG_HOME/arapua/conversas.json`: os arquivos dos agentes
//! continuam sendo a fonte da verdade. A varredura lê apenas o começo de cada JSONL (e o banco
//! local do OpenCode quando o `sqlite3` está instalado); nada sai da máquina.

use std::collections::BTreeSet;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Quantos bytes do começo de cada sessão são lidos para achar id, diretório e título.
const CABECALHO_MAX: u64 = 64 * 1024;
/// Quantos bytes do fim são lidos para achar o último uso de tokens.
const USO_TAIL_MAX: u64 = 64 * 1024;
/// Teto do índice gravado; evita transformar o cache em um arquivo gigante.
const CONVERSAS_MAX: usize = 600;

/// Uma conversa de agente encontrada no disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversa {
    /// Agente dono (`pi`, `claude`, `codex`, `opencode`).
    pub agente: String,
    /// Id usado pelo comando de retomada do agente.
    pub id: String,
    /// Diretório de trabalho da conversa.
    pub cwd: PathBuf,
    /// Título curto derivado do resumo ou da primeira mensagem do usuário.
    pub titulo: String,
    /// Última atividade conhecida (Unix em segundos).
    pub quando: i64,
    /// Arquivo da sessão, quando é arquivo texto; vazio para OpenCode (SQLite).
    #[serde(default)]
    pub arquivo: PathBuf,
}

impl Conversa {
    /// Comando de retomada no vocabulário aceito por `core-state::agente`.
    #[must_use]
    pub fn comando(&self) -> String {
        let sub = match self.agente.as_str() {
            "pi" => "--session",
            "claude" => "--resume",
            "codex" => "resume",
            "opencode" => "--session",
            _ => "",
        };
        if sub.is_empty() {
            String::new()
        } else {
            format!("{} {sub} {}", self.agente, self.id)
        }
    }
}

/// Cache gravado de conversas.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Indice {
    /// Conversas, da mais recente para a mais antiga.
    #[serde(default)]
    pub conversas: Vec<Conversa>,
}

impl Indice {
    /// Caminho do arquivo, quando dá para descobrir.
    #[must_use]
    pub fn caminho() -> Option<PathBuf> {
        crate::config("conversas.json")
    }

    /// Carrega de forma tolerante: ausência/corrupção vira índice vazio com aviso.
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
            crate::Leitura::Ok(documento) => (documento.valor, None),
            crate::Leitura::Ausente => (Self::default(), None),
            crate::Leitura::Corrompido => (
                Self::default(),
                Some("conversas.json corrompido; os bytes foram para *.corrupt".to_owned()),
            ),
            crate::Leitura::Ilegivel(erro) => (
                Self::default(),
                Some(format!("conversas.json ilegível ({erro}); índice vazio")),
            ),
        }
    }

    /// Grava o índice atual.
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

    /// Conversas cujo `cwd` pertence ao projeto (raiz do repositório ou uma de suas worktrees).
    #[must_use]
    pub fn do_projeto(&self, raiz: &Path, limite: usize) -> Vec<Conversa> {
        let mut lista: Vec<Conversa> = self
            .conversas
            .iter()
            .filter(|conversa| conversa.cwd.starts_with(raiz))
            .cloned()
            .collect();
        lista.sort_by_key(|conversa| std::cmp::Reverse(conversa.quando));
        lista.truncate(limite);
        lista
    }
}

/// Uso de tokens/contexto lido do arquivo local da conversa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uso {
    /// Agente dono.
    pub agente: String,
    /// Total de tokens do último turno/registro.
    pub tokens: u64,
    /// Janela de contexto do modelo, quando conhecida.
    pub contexto: Option<u64>,
    /// Modelo informado pelo agente.
    pub modelo: Option<String>,
}

impl Uso {
    /// Texto curto do chip: `162,8k` ou `162,8k/1,0M`.
    #[must_use]
    pub fn rotulo(&self) -> String {
        match self.contexto {
            Some(contexto) if contexto > 0 => {
                format!("{}/{}", compacto(self.tokens), compacto(contexto))
            }
            _ => compacto(self.tokens),
        }
    }
}

fn compacto(valor: u64) -> String {
    if valor >= 1_000_000 {
        format!("{:.1}M", valor as f64 / 1_000_000.0).replace('.', ",")
    } else if valor >= 1_000 {
        format!("{:.1}k", valor as f64 / 1_000.0).replace('.', ",")
    } else {
        valor.to_string()
    }
}

/// Varre as pastas conhecidas dos agentes sob `home` e devolve o índice ordenado.
#[must_use]
pub fn escanear(home: &Path) -> Vec<Conversa> {
    let mut conversas = Vec::new();

    // Pi: ~/.pi/agent/sessions/<projeto>/<arquivo>.jsonl
    let pi = home.join(".pi").join("agent").join("sessions");
    for arquivo in arquivos_jsonl(&pi, 3) {
        if let Some(conversa) = ler_pi(&arquivo) {
            conversas.push(conversa);
        }
    }

    // Claude: ~/.claude/projects/<projeto>/<sessao>.jsonl
    let claude = home.join(".claude").join("projects");
    for arquivo in arquivos_jsonl(&claude, 2) {
        if let Some(conversa) = ler_claude(&arquivo) {
            conversas.push(conversa);
        }
    }

    // Codex: ~/.codex/sessions/YYYY/MM/DD/<rollout>.jsonl
    let codex = home.join(".codex").join("sessions");
    for arquivo in arquivos_jsonl(&codex, 4) {
        if let Some(conversa) = ler_codex(&arquivo) {
            conversas.push(conversa);
        }
    }

    // OpenCode: banco SQLite local (opcional; sem sqlite3 no PATH o índice segue sem ele).
    conversas.extend(ler_opencode(home));

    conversas.sort_by_key(|conversa| std::cmp::Reverse(conversa.quando));
    let mut vistos = BTreeSet::new();
    conversas.retain(|conversa| vistos.insert((conversa.agente.clone(), conversa.id.clone())));
    conversas.truncate(CONVERSAS_MAX);
    conversas
}

/// Arquivos `.jsonl` sob `dir`, com profundidade máxima (sem seguir symlink).
fn arquivos_jsonl(dir: &Path, profundidade: usize) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    if profundidade == 0 {
        return saida;
    }
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return saida;
    };
    let mut caminhos: Vec<PathBuf> = entradas
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .collect();
    caminhos.sort();
    for caminho in caminhos {
        let Ok(meta) = std::fs::symlink_metadata(&caminho) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            saida.extend(arquivos_jsonl(&caminho, profundidade - 1));
        } else if meta.is_file()
            && caminho.extension().and_then(|ext| ext.to_str()) == Some("jsonl")
        {
            saida.push(caminho);
        }
    }
    saida
}

fn quando_do_arquivo(caminho: &Path) -> i64 {
    std::fs::metadata(caminho)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|tempo| tempo.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |duracao| duracao.as_secs() as i64)
}

fn ler_cabecalho(caminho: &Path) -> Option<String> {
    let mut arquivo = std::fs::File::open(caminho).ok()?;
    let mut bytes = vec![0_u8; CABECALHO_MAX as usize];
    let lidos = arquivo.read(&mut bytes).ok()?;
    bytes.truncate(lidos);
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn texto_da_mensagem(valor: &Value) -> Option<String> {
    match valor {
        Value::String(texto) => normalizar_titulo(texto),
        Value::Array(partes) => {
            for parte in partes {
                let texto = parte
                    .get("text")
                    .and_then(Value::as_str)
                    .or_else(|| parte.get("content").and_then(Value::as_str));
                if let Some(texto) = texto
                    && let Some(titulo) = normalizar_titulo(texto)
                {
                    return Some(titulo);
                }
            }
            None
        }
        _ => None,
    }
}

fn normalizar_titulo(texto: &str) -> Option<String> {
    let limpo: String = texto
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect();
    if limpo.is_empty() { None } else { Some(limpo) }
}

fn titulo_da_linha(linha: &str, agente: &str) -> Option<String> {
    let valor: Value = serde_json::from_str(linha).ok()?;
    // Pi e Claude usam `message.role`/`message.content`; Pi também tem `type=message`.
    if let Some(mensagem) = valor.get("message")
        && mensagem.get("role").and_then(Value::as_str) == Some("user")
        && let Some(conteudo) = mensagem.get("content")
        && let Some(titulo) = texto_da_mensagem(conteudo)
    {
        return Some(titulo);
    }

    // Claude pode trazer `type:"summary", summary:"..."`.
    if valor.get("type").and_then(Value::as_str) == Some("summary")
        && let Some(resumo) = valor.get("summary").and_then(Value::as_str)
        && let Some(titulo) = normalizar_titulo(resumo)
    {
        return Some(titulo);
    }

    // Codex: event_msg/payload user_message ou response_item/message role=user.
    if agente == "codex" {
        let payload = valor.get("payload").unwrap_or(&valor);
        if payload.get("type").and_then(Value::as_str) == Some("user_message")
            && let Some(texto) = payload.get("message").and_then(Value::as_str)
            && let Some(titulo) = normalizar_titulo(texto)
        {
            return Some(titulo);
        }
        if payload.get("role").and_then(Value::as_str) == Some("user")
            && let Some(conteudo) = payload.get("content")
            && let Some(titulo) = texto_da_mensagem(conteudo)
        {
            return Some(titulo);
        }
    }

    None
}

fn ler_pi(caminho: &Path) -> Option<Conversa> {
    let texto = ler_cabecalho(caminho)?;
    let mut linhas = texto.lines();
    let primeira: Value = serde_json::from_str(linhas.next()?).ok()?;
    if primeira.get("type").and_then(Value::as_str) != Some("session") {
        return None;
    }
    let id = primeira.get("id").and_then(Value::as_str)?.to_owned();
    let cwd = PathBuf::from(primeira.get("cwd").and_then(Value::as_str)?);
    let mut titulo = None;
    for linha in linhas {
        if let Some(encontrado) = titulo_da_linha(linha, "pi") {
            titulo = Some(encontrado);
            break;
        }
    }
    Some(Conversa {
        agente: "pi".to_owned(),
        id,
        cwd,
        titulo: titulo.unwrap_or_else(|| "conversa pi".to_owned()),
        quando: quando_do_arquivo(caminho),
        arquivo: caminho.to_path_buf(),
    })
}

fn ler_claude(caminho: &Path) -> Option<Conversa> {
    let texto = ler_cabecalho(caminho)?;
    let mut id = String::new();
    let mut cwd: Option<PathBuf> = None;
    let mut titulo = None;
    for linha in texto.lines() {
        let Ok(valor) = serde_json::from_str::<Value>(linha) else {
            continue;
        };
        if id.is_empty()
            && let Some(sessao) = valor.get("sessionId").and_then(Value::as_str)
        {
            id = sessao.to_owned();
        }
        if cwd.is_none()
            && let Some(dir) = valor.get("cwd").and_then(Value::as_str)
        {
            cwd = Some(PathBuf::from(dir));
        }
        if titulo.is_none()
            && let Some(encontrado) = titulo_da_linha(linha, "claude")
        {
            titulo = Some(encontrado);
        }
        if !id.is_empty() && cwd.is_some() && titulo.is_some() {
            break;
        }
    }
    if id.is_empty() {
        id = caminho.file_stem()?.to_string_lossy().into_owned();
    }
    let cwd = cwd?;
    Some(Conversa {
        agente: "claude".to_owned(),
        id,
        cwd,
        titulo: titulo.unwrap_or_else(|| "conversa claude".to_owned()),
        quando: quando_do_arquivo(caminho),
        arquivo: caminho.to_path_buf(),
    })
}

fn ler_codex(caminho: &Path) -> Option<Conversa> {
    let texto = ler_cabecalho(caminho)?;
    let mut id = String::new();
    let mut cwd: Option<PathBuf> = None;
    let mut titulo = None;
    for linha in texto.lines() {
        let Ok(valor) = serde_json::from_str::<Value>(linha) else {
            continue;
        };
        if valor.get("type").and_then(Value::as_str) == Some("session_meta")
            && let Some(payload) = valor.get("payload")
        {
            if let Some(meta_id) = payload.get("id").and_then(Value::as_str) {
                id = meta_id.to_owned();
            }
            if let Some(dir) = payload.get("cwd").and_then(Value::as_str) {
                cwd = Some(PathBuf::from(dir));
            }
        }
        if titulo.is_none()
            && let Some(encontrado) = titulo_da_linha(linha, "codex")
        {
            titulo = Some(encontrado);
        }
        if !id.is_empty() && cwd.is_some() && titulo.is_some() {
            break;
        }
    }
    let cwd = cwd?;
    Some(Conversa {
        agente: "codex".to_owned(),
        id,
        cwd,
        titulo: titulo.unwrap_or_else(|| "conversa codex".to_owned()),
        quando: quando_do_arquivo(caminho),
        arquivo: caminho.to_path_buf(),
    })
}

fn ler_opencode(home: &Path) -> Vec<Conversa> {
    let db = home
        .join(".local")
        .join("share")
        .join("opencode")
        .join("opencode.db");
    if !db.is_file() {
        return Vec::new();
    }
    let Ok(saida) = Command::new("sqlite3")
        .arg("-readonly")
        .arg("-separator")
        .arg("\t")
        .arg(&db)
        .arg("SELECT id, directory, coalesce(title,''), time_updated FROM session_v2 ORDER BY time_updated DESC LIMIT 300;")
        .output()
    else {
        return Vec::new();
    };
    if !saida.status.success() {
        return Vec::new();
    }
    let texto = String::from_utf8_lossy(&saida.stdout);
    texto
        .lines()
        .filter_map(|linha| {
            let mut campos = linha.splitn(4, '\t');
            let id = campos.next()?.trim();
            let dir = campos.next()?.trim();
            let titulo = campos.next().unwrap_or("").trim();
            let quando_ms: i64 = campos.next()?.trim().parse().ok()?;
            if id.is_empty() || dir.is_empty() {
                return None;
            }
            Some(Conversa {
                agente: "opencode".to_owned(),
                id: id.to_owned(),
                cwd: PathBuf::from(dir),
                titulo: normalizar_titulo(titulo).unwrap_or_else(|| "conversa opencode".to_owned()),
                quando: quando_ms / 1000,
                arquivo: PathBuf::new(),
            })
        })
        .collect()
}

fn ler_tail(caminho: &Path) -> Option<String> {
    let mut arquivo = std::fs::File::open(caminho).ok()?;
    let tamanho = arquivo.metadata().ok()?.len();
    let inicio = tamanho.saturating_sub(USO_TAIL_MAX);
    arquivo.seek(SeekFrom::Start(inicio)).ok()?;
    let mut bytes = Vec::with_capacity((tamanho - inicio) as usize);
    arquivo.read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn achar_objeto<'a>(valor: &'a Value, chave: &str) -> Option<&'a Value> {
    match valor {
        Value::Object(mapa) => {
            if let Some(encontrado) = mapa.get(chave) {
                return Some(encontrado);
            }
            for valor in mapa.values() {
                if let Some(encontrado) = achar_objeto(valor, chave) {
                    return Some(encontrado);
                }
            }
            None
        }
        Value::Array(itens) => itens.iter().find_map(|item| achar_objeto(item, chave)),
        _ => None,
    }
}

fn numero(valor: &Value, chave: &str) -> Option<u64> {
    valor.get(chave).and_then(Value::as_u64)
}

fn usage_generico(uso: &Value) -> Option<Uso> {
    let total = numero(uso, "totalTokens").or_else(|| {
        let partes = [
            numero(uso, "input"),
            numero(uso, "input_tokens"),
            numero(uso, "cacheRead"),
            numero(uso, "cache_read_input_tokens"),
            numero(uso, "cacheWrite"),
            numero(uso, "cache_creation_input_tokens"),
            numero(uso, "output"),
            numero(uso, "output_tokens"),
            numero(uso, "reasoning"),
            numero(uso, "reasoning_output_tokens"),
        ];
        let soma: u64 = partes.into_iter().flatten().sum();
        (soma > 0).then_some(soma)
    })?;
    Some(Uso {
        agente: String::new(),
        tokens: total,
        contexto: None,
        modelo: None,
    })
}

fn ler_uso_arquivo(caminho: &Path, agente: &str) -> Option<Uso> {
    let texto = ler_tail(caminho)?;
    for linha in texto.lines().rev() {
        let Ok(valor) = serde_json::from_str::<Value>(linha) else {
            continue;
        };
        let (uso, modelo) = match agente {
            "claude" => {
                let modelo = valor
                    .get("message")
                    .and_then(|msg| msg.get("model"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let uso = achar_objeto(&valor, "usage")
                    .or_else(|| valor.get("message").and_then(|m| m.get("usage")));
                (uso, modelo)
            }
            "codex" => {
                let info = achar_objeto(&valor, "info").unwrap_or(&valor);
                let uso = info
                    .get("last_token_usage")
                    .or_else(|| info.get("total_token_usage"));
                let modelo = info.get("model").and_then(Value::as_str).map(str::to_owned);
                (uso, modelo)
            }
            _ => {
                let modelo = valor
                    .get("message")
                    .and_then(|msg| msg.get("model"))
                    .and_then(Value::as_str)
                    .or_else(|| valor.get("modelId").and_then(Value::as_str))
                    .map(str::to_owned);
                (achar_objeto(&valor, "usage"), modelo)
            }
        };
        if let Some(uso) = uso
            && let Some(mut lido) = usage_generico(uso)
        {
            // Claude usa os nomes com `_tokens`; Codex também.
            lido.agente = agente.to_owned();
            lido.modelo = modelo;
            return Some(lido);
        }
    }
    None
}

/// Janela de contexto de um modelo do Pi, lida de `models-store.json` (sem rede).
fn contexto_do_modelo(home: &Path, modelo: &str) -> Option<u64> {
    let caminho = home.join(".pi").join("agent").join("models-store.json");
    let texto = std::fs::read_to_string(caminho).ok()?;
    let valor: Value = serde_json::from_str(&texto).ok()?;
    fn procurar(valor: &Value, modelo: &str) -> Option<u64> {
        match valor {
            Value::Object(mapa) => {
                if mapa.get("id").and_then(Value::as_str) == Some(modelo)
                    && let Some(janela) = mapa.get("contextWindow").and_then(Value::as_u64)
                {
                    return Some(janela);
                }
                mapa.values().find_map(|v| procurar(v, modelo))
            }
            Value::Array(itens) => itens.iter().find_map(|v| procurar(v, modelo)),
            _ => None,
        }
    }
    procurar(&valor, modelo)
}

fn arquivo_da_conversa(
    home: &Path,
    agente: &str,
    id: &str,
    indicadas: &[Conversa],
) -> Option<PathBuf> {
    if let Some(conversa) = indicadas.iter().find(|c| c.agente == agente && c.id == id)
        && !conversa.arquivo.as_os_str().is_empty()
        && conversa.arquivo.is_file()
    {
        return Some(conversa.arquivo.clone());
    }
    let raiz = match agente {
        "pi" => home.join(".pi").join("agent").join("sessions"),
        "claude" => home.join(".claude").join("projects"),
        "codex" => home.join(".codex").join("sessions"),
        _ => return None,
    };
    let arquivos = arquivos_jsonl(&raiz, 4);
    arquivos
        .into_iter()
        .filter(|arquivo| {
            arquivo
                .file_name()
                .and_then(|nome| nome.to_str())
                .is_some_and(|nome| nome.contains(id))
        })
        .max_by_key(|arquivo| quando_do_arquivo(arquivo))
}

/// Uso local mais recente de um agente cujo diretório pertence a `diretorio` (OpenCode).
///
/// É o plano B quando a aba não tem `retomada` (o plugin do OpenCode não reporta id de sessão):
/// consulta o banco local só pela pasta da worktree, sem rede.
#[must_use]
pub fn uso_do_diretorio(home: &Path, agente: &str, diretorio: &Path) -> Option<Uso> {
    if agente != "opencode" {
        return None;
    }
    let db = home
        .join(".local")
        .join("share")
        .join("opencode")
        .join("opencode.db");
    if !db.is_file() {
        return None;
    }
    let caminho = diretorio.display().to_string().replace('\'', "''");
    let consulta = format!(
        "SELECT tokens_input+tokens_output+tokens_reasoning+tokens_cache_read+tokens_cache_write \
         FROM session_v2 \
         WHERE (directory = '{caminho}' OR directory LIKE '{caminho}/%') \
           AND tokens_input+tokens_output+tokens_reasoning+tokens_cache_read+tokens_cache_write > 0 \
         ORDER BY time_updated DESC LIMIT 1;"
    );
    let saida = Command::new("sqlite3")
        .arg("-readonly")
        .arg(&db)
        .arg(consulta)
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    let tokens: u64 = String::from_utf8_lossy(&saida.stdout).trim().parse().ok()?;
    (tokens > 0).then(|| Uso {
        agente: agente.to_owned(),
        tokens,
        contexto: None,
        modelo: None,
    })
}

/// Lê o uso local da conversa de um agente; nunca faz rede.
#[must_use]
pub fn uso(home: &Path, agente: &str, id: &str, indicadas: &[Conversa]) -> Option<Uso> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
    {
        return None;
    }
    if agente == "opencode" {
        let db = home
            .join(".local")
            .join("share")
            .join("opencode")
            .join("opencode.db");
        let consulta = format!(
            "SELECT tokens_input+tokens_output+tokens_reasoning+tokens_cache_read+tokens_cache_write FROM session_v2 WHERE id = '{id}' LIMIT 1;"
        );
        let saida = Command::new("sqlite3")
            .arg("-readonly")
            .arg(&db)
            .arg(consulta)
            .output()
            .ok()?;
        if !saida.status.success() {
            return None;
        }
        let tokens: u64 = String::from_utf8_lossy(&saida.stdout).trim().parse().ok()?;
        return (tokens > 0).then(|| Uso {
            agente: agente.to_owned(),
            tokens,
            contexto: None,
            modelo: None,
        });
    }

    let arquivo = arquivo_da_conversa(home, agente, id, indicadas)?;
    let mut lido = ler_uso_arquivo(&arquivo, agente)?;
    if agente == "pi"
        && let Some(modelo) = lido.modelo.clone()
    {
        lido.contexto = contexto_do_modelo(home, &modelo);
    }
    Some(lido)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_indexa_cabecalho_e_primeira_mensagem_do_usuario() {
        let dir = tempfile::tempdir().expect("dir");
        let pasta = dir.path().join(".pi/agent/sessions/--proj--");
        std::fs::create_dir_all(&pasta).expect("pasta");
        let arquivo = pasta.join("2026-01-01T00-00-00-000Z_01abc.jsonl");
        std::fs::write(
            &arquivo,
            concat!(
                "{\"type\":\"session\",\"id\":\"01abc\",\"cwd\":\"/tmp/proj\"}\n",
                "{\"type\":\"message\",\"message\":{\"role\":\"assistant\",\"content\":\"oi\"}}\n",
                "{\"type\":\"message\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"Revisar   a fase  \\n  dez\"}]}}\n",
            ),
        )
        .expect("escrever");

        let lista = escanear(dir.path());
        assert_eq!(lista.len(), 1, "{lista:?}");
        assert_eq!(lista[0].agente, "pi");
        assert_eq!(lista[0].id, "01abc");
        assert_eq!(lista[0].cwd, PathBuf::from("/tmp/proj"));
        assert_eq!(lista[0].titulo, "Revisar a fase dez");
        assert_eq!(lista[0].comando(), "pi --session 01abc");
    }

    #[test]
    fn claude_e_codex_acham_id_cwd_e_titulo() {
        let dir = tempfile::tempdir().expect("dir");
        let claude = dir.path().join(".claude/projects/-tmp-proj");
        std::fs::create_dir_all(&claude).expect("pasta");
        std::fs::write(
            claude.join("sessao-x.jsonl"),
            "{\"sessionId\":\"sessao-x\",\"cwd\":\"/tmp/proj\"}\n{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"Arrume o modal\"}}\n",
        )
        .expect("escrever");
        let codex = dir.path().join(".codex/sessions/2026/01/02");
        std::fs::create_dir_all(&codex).expect("pasta");
        std::fs::write(
            codex.join("rollout-1.jsonl"),
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"cx-1\",\"cwd\":\"/tmp/proj\"}}\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"user_message\",\"message\":\"Crie a tela\"}}\n",
        )
        .expect("escrever");

        let lista = escanear(dir.path());
        let por_agente = |agente: &str| lista.iter().find(|c| c.agente == agente).expect("agente");
        assert_eq!(por_agente("claude").id, "sessao-x");
        assert_eq!(por_agente("claude").titulo, "Arrume o modal");
        assert_eq!(por_agente("claude").comando(), "claude --resume sessao-x");
        assert_eq!(por_agente("codex").id, "cx-1");
        assert_eq!(por_agente("codex").titulo, "Crie a tela");
        assert_eq!(por_agente("codex").comando(), "codex resume cx-1");
    }

    #[test]
    fn indice_do_projeto_filtra_e_ordena_e_persiste() {
        let dir = tempfile::tempdir().expect("dir");
        let indice = Indice {
            conversas: vec![
                Conversa {
                    agente: "pi".into(),
                    id: "a".into(),
                    cwd: PathBuf::from("/repo/worktree-1"),
                    titulo: "velha".into(),
                    quando: 10,
                    arquivo: PathBuf::new(),
                },
                Conversa {
                    agente: "claude".into(),
                    id: "b".into(),
                    cwd: PathBuf::from("/repo"),
                    titulo: "nova".into(),
                    quando: 30,
                    arquivo: PathBuf::new(),
                },
                Conversa {
                    agente: "pi".into(),
                    id: "c".into(),
                    cwd: PathBuf::from("/outro"),
                    titulo: "fora".into(),
                    quando: 99,
                    arquivo: PathBuf::new(),
                },
            ],
        };
        let caminho = dir.path().join("conversas.json");
        indice.salvar_em(&caminho).expect("salvar");
        let (lido, aviso) = Indice::carregar_de(&caminho);
        assert_eq!(lido, indice);
        assert_eq!(aviso, None);

        let do_repo = lido.do_projeto(Path::new("/repo"), 10);
        assert_eq!(do_repo.len(), 2);
        assert_eq!(do_repo[0].titulo, "nova");
        assert_eq!(do_repo[1].titulo, "velha");
    }

    #[test]
    fn uso_do_pi_le_ultimo_usage_e_janela_do_modelo() {
        let dir = tempfile::tempdir().expect("dir");
        let pasta = dir.path().join(".pi/agent/sessions/--proj--");
        std::fs::create_dir_all(&pasta).expect("pasta");
        let arquivo = pasta.join("x_01abc.jsonl");
        std::fs::write(
            &arquivo,
            "{\"type\":\"session\",\"id\":\"01abc\",\"cwd\":\"/p\"}\n\
             {\"type\":\"message\",\"message\":{\"role\":\"assistant\",\"model\":\"m1\",\"usage\":{\"input\":100,\"output\":20,\"cacheRead\":880,\"totalTokens\":1000}}}\n",
        )
        .expect("escrever");
        std::fs::create_dir_all(dir.path().join(".pi/agent")).expect("pasta");
        std::fs::write(
            dir.path().join(".pi/agent/models-store.json"),
            r#"{"p":{"models":[{"id":"m1","contextWindow":100000}]}}"#,
        )
        .expect("escrever");

        let uso = uso(dir.path(), "pi", "01abc", &[]).expect("uso");
        assert_eq!(uso.tokens, 1000);
        assert_eq!(uso.contexto, Some(100000));
        assert_eq!(uso.rotulo(), "1,0k/100,0k");
    }

    #[test]
    fn uso_do_diretorio_opencode_pega_a_sessao_mais_recente_do_projeto() {
        if Command::new("sqlite3").arg("-version").output().is_err() {
            return;
        }
        let dir = tempfile::tempdir().expect("dir");
        let db_dir = dir.path().join(".local/share/opencode");
        std::fs::create_dir_all(&db_dir).expect("pasta");
        let db = db_dir.join("opencode.db");
        let sql = "CREATE TABLE session_v2 (id text, directory text, tokens_input integer, tokens_output integer, tokens_reasoning integer, tokens_cache_read integer, tokens_cache_write integer, time_updated integer);\
                   INSERT INTO session_v2 VALUES ('a','/repo',100,10,0,0,0,1);\
                   INSERT INTO session_v2 VALUES ('b','/repo/wt',200,20,0,0,0,2);\
                   INSERT INTO session_v2 VALUES ('c','/outro',999,0,0,0,0,3);";
        let status = Command::new("sqlite3")
            .arg(&db)
            .arg(sql)
            .status()
            .expect("criar banco");
        assert!(status.success());

        let uso = uso_do_diretorio(dir.path(), "opencode", Path::new("/repo")).expect("uso");
        assert_eq!(
            uso.tokens, 220,
            "a sessão mais recente do projeto/prefixo vence"
        );
        assert_eq!(uso_do_diretorio(dir.path(), "pi", Path::new("/repo")), None);
    }

    #[test]
    fn uso_claude_soma_campos_e_rejeita_id_inseguro() {
        let dir = tempfile::tempdir().expect("dir");
        let pasta = dir.path().join(".claude/projects/p");
        std::fs::create_dir_all(&pasta).expect("pasta");
        std::fs::write(
            pasta.join("s1.jsonl"),
            "{\"type\":\"assistant\",\"message\":{\"model\":\"claude-x\",\"usage\":{\"input_tokens\":10,\"cache_read_input_tokens\":50,\"cache_creation_input_tokens\":5,\"output_tokens\":35}}}\n",
        )
        .expect("escrever");

        let lido = uso(dir.path(), "claude", "s1", &[]).expect("uso");
        assert_eq!(lido.tokens, 100);
        assert_eq!(lido.modelo.as_deref(), Some("claude-x"));
        assert_eq!(uso(dir.path(), "claude", "x' OR 1=1", &[]), None);
    }
}
