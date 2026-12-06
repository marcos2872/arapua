//! Registro de eventos do app para a aba `dev` das Configurações.
//!
//! Fila global com teto: em desenvolvimento o app é reiniciado dezenas de vezes por sessão, então
//! o que importa é ver o presente, não guardar tudo. Nada aqui faz I/O — a tela lê a fila.

use std::{
    collections::VecDeque,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

/// Quantas linhas ficam guardadas (as mais antigas saem primeiro).
const CAP: usize = 1000;

/// Gravidade de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Falha que atrapalha o uso.
    Error,
    /// Algo saiu diferente do esperado, mas seguiu.
    Warn,
    /// Fato normal do app (abriu terminal, salvou configuração).
    Info,
    /// Detalhe para investigar (tamanho do PTY, tempo de quadro).
    Debug,
}

impl Level {
    /// Rótulo curto usado na tela.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "erro",
            Self::Warn => "aviso",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }
}

/// Uma linha do registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Gravidade.
    pub level: Level,
    /// Tempo desde o início do app.
    pub at: Duration,
    /// Mensagem.
    pub text: String,
}

impl Entry {
    /// Carimbo `mm:ss.mmm` (o `dev` é sessão curta: minutos bastam).
    #[must_use]
    pub fn stamp(&self) -> String {
        let total = self.at.as_millis();
        format!(
            "{:02}:{:02}.{:03}",
            total / 60_000,
            (total / 1000) % 60,
            total % 1000
        )
    }
}

/// O que a aba `dev` mostra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    /// Tudo.
    #[default]
    All,
    /// Só erros.
    Error,
    /// Só avisos.
    Warn,
    /// Só informação.
    Info,
    /// Só detalhe de depuração.
    Debug,
}

impl Filter {
    /// Ordem da escolha na tela.
    pub const ALL: [Self; 5] = [Self::All, Self::Error, Self::Warn, Self::Info, Self::Debug];

    /// Rótulo do botão.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "todos",
            Self::Error => "erro",
            Self::Warn => "aviso",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }

    /// Se uma linha de `level` entra na lista.
    #[must_use]
    pub fn shows(self, level: Level) -> bool {
        match self {
            Self::All => true,
            Self::Error => level == Level::Error,
            Self::Warn => level == Level::Warn,
            Self::Info => level == Level::Info,
            Self::Debug => level == Level::Debug,
        }
    }
}

fn fila() -> &'static Mutex<VecDeque<Entry>> {
    static FILA: OnceLock<Mutex<VecDeque<Entry>>> = OnceLock::new();
    FILA.get_or_init(|| Mutex::new(VecDeque::with_capacity(CAP)))
}

fn inicio() -> Instant {
    static INICIO: OnceLock<Instant> = OnceLock::new();
    *INICIO.get_or_init(Instant::now)
}

fn versao() -> &'static AtomicU64 {
    static VERSAO: AtomicU64 = AtomicU64::new(0);
    &VERSAO
}

/// Acrescenta uma linha ao registro.
pub fn push(level: Level, text: impl Into<String>) {
    let mut fila = fila().lock().unwrap_or_else(|erro| erro.into_inner());
    if fila.len() == CAP {
        fila.pop_front();
    }
    fila.push_back(Entry {
        level,
        at: inicio().elapsed(),
        text: text.into(),
    });
    versao().fetch_add(1, Ordering::Relaxed);
}

/// Contador que muda a cada linha nova: a tela usa para saber se precisa redesenhar.
#[must_use]
pub fn version() -> u64 {
    versao().load(Ordering::Relaxed)
}

/// Cópia das linhas que passam no filtro, da mais antiga para a mais nova.
#[must_use]
pub fn entries(filter: Filter) -> Vec<Entry> {
    fila()
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .iter()
        .filter(|entry| filter.shows(entry.level))
        .cloned()
        .collect()
}

/// Esvazia o registro (botão "limpar" da aba `dev`).
pub fn clear() {
    fila()
        .lock()
        .unwrap_or_else(|erro| erro.into_inner())
        .clear();
    versao().fetch_add(1, Ordering::Relaxed);
}

/// Erro no registro.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => { $crate::log::push($crate::log::Level::Error, format!($($arg)*)) };
}

/// Aviso no registro.
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => { $crate::log::push($crate::log::Level::Warn, format!($($arg)*)) };
}

/// Fato normal no registro.
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => { $crate::log::push($crate::log::Level::Info, format!($($arg)*)) };
}

/// Detalhe de depuração no registro.
#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => { $crate::log::push($crate::log::Level::Debug, format!($($arg)*)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_por_nivel() {
        assert!(Filter::All.shows(Level::Debug));
        assert!(Filter::Error.shows(Level::Error));
        assert!(!Filter::Error.shows(Level::Warn));
        assert!(Filter::Debug.shows(Level::Debug));
        assert!(!Filter::Debug.shows(Level::Info));
    }

    #[test]
    fn registro_guarda_o_que_recebe_e_respeita_o_teto() {
        clear();
        push(Level::Info, "abriu o terminal");
        push(Level::Error, "falhou a PTY");

        let tudo = entries(Filter::All);
        assert_eq!(tudo.len(), 2);
        assert_eq!(tudo[1].text, "falhou a PTY");

        // O teto descarta as linhas velhas: a mais nova continua lá.
        for indice in 0..CAP + 5 {
            push(Level::Debug, format!("linha {indice}"));
        }
        let tudo = entries(Filter::All);
        assert_eq!(tudo.len(), CAP);
        assert_eq!(tudo[CAP - 1].text, format!("linha {}", CAP + 4));
        clear();
    }

    #[test]
    fn carimbo_em_minutos_segundos_e_milesimos() {
        let entry = Entry {
            level: Level::Info,
            at: Duration::from_millis(62_345),
            text: String::new(),
        };
        assert_eq!(entry.stamp(), "01:02.345");
    }
}
