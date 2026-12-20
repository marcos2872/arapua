//! Configurações do app: o que a tela de Configurações edita e o que sobrevive ao fechar.
//!
//! Arquivo JSON plano em `$XDG_CONFIG_HOME/arapua/config.json` (ou `~/.config/...`). Sem serde: são
//! quatro chaves e o parser é tolerante — arquivo ausente, inválido ou com chave desconhecida cai
//! no default **daquela** chave, nunca em pânico.

use std::path::PathBuf;

pub use terminal::palette::Theme as TerminalTheme;

use crate::{
    keymap::{Shortcut, Shortcuts},
    theme,
};

/// Tema da interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemePref {
    /// Escuro.
    Dark,
    /// Claro.
    Light,
    /// O que o sistema está usando.
    #[default]
    System,
}

impl ThemePref {
    /// Todas as opções, na ordem em que aparecem na UI.
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Nome estável no arquivo de configuração.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    /// Rótulo para a UI.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "escuro",
            Self::Light => "claro",
            Self::System => "sistema",
        }
    }

    /// Tema pelo nome gravado na configuração.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pref| pref.name() == name)
    }
}

/// Qual inspetor está aberto (`02` §4): notificações ou o estado local do git.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InspectorPref {
    /// Fechado.
    #[default]
    Nenhum,
    /// Notificações.
    Notificacoes,
    /// Estado local do git.
    Git,
}

impl InspectorPref {
    /// Todas as opções, na ordem em que aparecem.
    pub const ALL: [Self; 3] = [Self::Nenhum, Self::Notificacoes, Self::Git];

    /// Nome estável no arquivo de configuração.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Nenhum => "nenhum",
            Self::Notificacoes => "notificacoes",
            Self::Git => "git",
        }
    }

    /// Valor gravado na configuração.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pref| pref.name() == name)
    }
}

/// Limite inferior do tamanho da fonte do terminal.
pub const FONT_SIZE_MIN: f32 = 9.0;
/// Limite superior do tamanho da fonte do terminal.
pub const FONT_SIZE_MAX: f32 = 22.0;
/// Limite inferior do tamanho da fonte da interface.
pub const APP_FONT_SIZE_MIN: f32 = 12.0;
/// Limite superior do tamanho da fonte da interface.
pub const APP_FONT_SIZE_MAX: f32 = 20.0;
/// Tamanho padrão da fonte da interface (o `rem` do GPUI).
pub const APP_FONT_SIZE_DEFAULT: f32 = 16.0;
/// Retenção de notificações por worktree aceita em `notificationRetentionLimit` (`0` = ilimitado).
pub const RETENCAO_OPCOES: [usize; 5] = [100, 200, 500, 1000, 0];
/// Dias sem atividade oferecidos para arquivamento automático (`0` = desligado).
pub const AUTO_ARQUIVO_OPCOES: [u32; 5] = [0, 7, 14, 30, 60];
/// Dias sem atividade oferecidos para pedir confirmação de apagar arquivadas (`0` = desligado).
pub const AUTO_PRUNE_OPCOES: [u32; 4] = [0, 30, 60, 90];
/// Atrasos oferecidos para agendamentos simples, em segundos.
pub const AGENDA_ATRASOS: [u64; 6] = [60, 300, 1800, 3600, 14400, 86_400];

/// Rótulo curto de um atraso de agendamento.
#[must_use]
pub fn rotulo_atraso(segundos: u64) -> String {
    match segundos {
        60 => "1 min".to_owned(),
        300 => "5 min".to_owned(),
        1800 => "30 min".to_owned(),
        3600 => "1 h".to_owned(),
        14_400 => "4 h".to_owned(),
        86_400 => "1 dia".to_owned(),
        outro if outro % 86_400 == 0 => format!("{} dias", outro / 86_400),
        outro if outro % 3600 == 0 => format!("{} h", outro / 3600),
        outro if outro % 60 == 0 => format!("{} min", outro / 60),
        outro => format!("{outro} s"),
    }
}

/// Preferências do app.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Tema da interface.
    pub theme: ThemePref,
    /// Paleta de 16 cores do terminal.
    pub terminal_theme: TerminalTheme,
    /// Família de fonte do terminal; `None` usa a padrão do tema.
    pub terminal_font: Option<String>,
    /// Tamanho da fonte do terminal, em pixels.
    pub font_size: f32,
    /// Tamanho da fonte da interface (barra, sidebar, tela de configurações).
    pub app_font_size: f32,
    /// Largura da sidebar, em pixels (arrastada pelo divisor).
    pub sidebar_width: f32,
    /// Inspetor aberto à direita.
    pub inspector: InspectorPref,
    /// Largura do inspetor, em pixels (arrastada pelo divisor).
    pub inspector_width: f32,
    /// Comando do gerenciador de arquivos; `None` = o padrão do sistema (`xdg-open`).
    pub file_manager: Option<String>,
    /// Diretório onde o shell abre quando não há worktree selecionada.
    pub default_path: Option<PathBuf>,
    /// Mostra o fps na barra de status.
    pub show_fps: bool,
    /// Reabre o agente da aba com o comando que ele reportou (`03` §5.2).
    pub resume_sessions: bool,
    /// O que ações automatizadas (CLI e deeplink) podem fazer sem perguntar (`03` §10.3).
    pub automated_action_policy: control::Politica,
    /// Desenha marca/ponto de agente na sidebar e na aba (`03` §5.3).
    pub agent_presence_badges: bool,
    /// Coleta notificação in-app (`03` §6.2).
    pub in_app_notifications: bool,
    /// Silencia a notificação da superfície focada e visível (`03` §6.2).
    pub mute_notifications_for_active_surface: bool,
    /// Aceita o notify rico do `OSC 3008`.
    pub rich_agent_notifications: bool,
    /// Teto de notificações por worktree; `0` é ilimitado.
    pub notification_retention: usize,
    /// Manda notificação de desktop (freedesktop) quando um agente/terminal avisa.
    pub system_notifications: bool,
    /// Toca o som do sistema junto da notificação.
    pub notification_sound: bool,
    /// Silencia notificações de sistema e som ("não perturbe").
    pub do_not_disturb: bool,
    /// Copia `.env`/arquivos ignorados do checkout principal para worktree nova.
    pub copy_local_files: bool,
    /// Agente escolhido para o item "abrir agente" (`None` = o primeiro instalado).
    pub default_agent: Option<String>,
    /// Arquiva worktrees sem atividade há N dias (`0` = desligado).
    pub auto_archive_days: u32,
    /// Arquiva worktree cuja branch já foi integrada na padrão.
    pub auto_archive_merged: bool,
    /// Pede confirmação para apagar worktrees arquivadas e sem atividade há N dias (`0` = desligado).
    pub auto_prune_days: u32,
    /// Tray StatusNotifierItem (desligado por padrão).
    pub tray_enabled: bool,
    /// Mostra o chip de uso de tokens/contexto na barra de status (desligado por padrão).
    pub show_token_usage: bool,
    /// Chord escolhido para cada atalho do app.
    pub shortcuts: Shortcuts,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePref::default(),
            terminal_theme: TerminalTheme::default(),
            terminal_font: None,
            font_size: theme::TERMINAL_FONT_SIZE,
            app_font_size: APP_FONT_SIZE_DEFAULT,
            sidebar_width: theme::SIDEBAR_WIDTH,
            inspector: InspectorPref::default(),
            inspector_width: theme::INSPECTOR_WIDTH,
            file_manager: None,
            default_path: None,
            show_fps: false,
            resume_sessions: true,
            automated_action_policy: control::Politica::default(),
            agent_presence_badges: true,
            in_app_notifications: true,
            mute_notifications_for_active_surface: true,
            rich_agent_notifications: true,
            notification_retention: 200,
            system_notifications: true,
            notification_sound: false,
            do_not_disturb: false,
            copy_local_files: true,
            default_agent: None,
            auto_archive_days: 0,
            auto_archive_merged: false,
            auto_prune_days: 0,
            tray_enabled: false,
            show_token_usage: false,
            shortcuts: Shortcuts::default(),
        }
    }
}

impl Settings {
    /// Lê o arquivo de configuração. Junto vêm se ele pode ser regravado e o aviso.
    #[must_use]
    pub fn load() -> (Self, bool, Option<String>) {
        let Some(path) = Self::path() else {
            return (Self::default(), true, None);
        };

        Self::load_de(&path)
    }

    /// Leitura tolerante de um caminho já resolvido (testável sem tocar no ambiente).
    ///
    /// Arquivo ausente usa o padrão e pode ser criado; arquivo ilegível usa o padrão e **não**
    /// pode ser sobrescrito (`04` §5.2); inválido é rotacionado para `*.corrupt` (`04` §5.3).
    #[must_use]
    pub fn load_de(path: &std::path::Path) -> (Self, bool, Option<String>) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                if serde_json::from_str::<serde_json::Value>(&text).is_err() {
                    let preservado = persistence::arquivo::rotacionar(path).is_some();
                    return (
                        Self::default(),
                        preservado,
                        Some(
                            "configuração corrompida; os bytes foram para config.json.corrupt"
                                .to_owned(),
                        ),
                    );
                }
                (Self::parse(&text), true, None)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                (Self::default(), true, None)
            }
            Err(error) => (
                Self::default(),
                false,
                Some(format!("configuração ilegível ({error}); usando o padrão")),
            ),
        }
    }

    /// Grava a configuração. Escrita atômica, sem quebrar symlink de dotfiles.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };

        persistence::escrever(&path, &self.to_json())
    }

    /// Caminho do arquivo de configuração, quando dá para descobrir.
    #[must_use]
    pub fn path() -> Option<PathBuf> {
        persistence::config("config.json")
    }

    /// Ajusta o tamanho da fonte do terminal dentro do limite.
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size.clamp(FONT_SIZE_MIN, FONT_SIZE_MAX).round();
    }

    /// Família de fonte efetiva do terminal.
    #[must_use]
    pub fn terminal_font_family(&self) -> &str {
        self.terminal_font
            .as_deref()
            .filter(|fonte| !fonte.trim().is_empty())
            .unwrap_or(theme::TERMINAL_FONT_FAMILY)
    }

    /// Retenção por worktree no formato do domínio (`None` = ilimitado).
    #[must_use]
    pub fn retention_limit(&self) -> Option<usize> {
        (self.notification_retention > 0).then_some(self.notification_retention)
    }

    /// Ajusta o tamanho da fonte da interface dentro do limite.
    pub fn set_app_font_size(&mut self, size: f32) {
        self.app_font_size = size.clamp(APP_FONT_SIZE_MIN, APP_FONT_SIZE_MAX).round();
    }

    /// Ajusta a largura do inspetor dentro do limite (o arquivo editado à mão também passa aqui).
    pub fn set_inspector_width(&mut self, width: f32) {
        self.inspector_width = width
            .clamp(theme::INSPECTOR_MIN_WIDTH, theme::INSPECTOR_MAX_WIDTH)
            .round();
    }

    /// Ajusta a largura da sidebar dentro do limite (o arquivo editado à mão também passa aqui).
    pub fn set_sidebar_width(&mut self, width: f32) {
        self.sidebar_width = width
            .clamp(theme::SIDEBAR_MIN_WIDTH, theme::SIDEBAR_MAX_WIDTH)
            .round();
    }

    /// JSON plano, duas chaves por linha — e uma linha por atalho.
    #[must_use]
    pub fn to_json(&self) -> String {
        let default_path = self
            .default_path
            .as_ref()
            .map(|path| format!("\"{}\"", escape(&path.to_string_lossy())))
            .unwrap_or_else(|| "null".to_owned());

        let terminal_font = self.terminal_font.as_ref().map_or_else(
            || "null".to_owned(),
            |fonte| format!("\"{}\"", escape(fonte)),
        );

        let default_agent = self.default_agent.as_ref().map_or_else(
            || "null".to_owned(),
            |agente| format!("\"{}\"", escape(agente)),
        );

        let shortcuts: String = Shortcut::ALL
            .map(|shortcut| {
                format!(
                    "  \"shortcut.{}\": \"{}\",\n",
                    shortcut.name(),
                    escape(self.shortcuts.chord(shortcut))
                )
            })
            .concat();

        format!(
            "{{\n  \"theme\": \"{}\",\n  \"terminal_theme\": \"{}\",\n  \"terminal_font\": {terminal_font},\n  \"font_size\": {},\n  \"app_font_size\": {},\n  \"sidebar_width\": {},\n  \"inspector\": \"{}\",\n  \"inspector_width\": {},\n  \"file_manager\": {},\n  \"default_path\": {default_path},\n{shortcuts}  \"show_fps\": {},
  \"resumeSessions\": {},\n  \"automatedActionPolicy\": \"{}\",\n  \"agentPresenceBadgesEnabled\": {},\n  \"inAppNotificationsEnabled\": {},\n  \"muteNotificationsForActiveSurface\": {},\n  \"richAgentNotificationsEnabled\": {},\n  \"notificationRetentionLimit\": {},\n  \"systemNotificationsEnabled\": {},\n  \"notificationSoundEnabled\": {},\n  \"doNotDisturb\": {},\n  \"copyLocalFilesEnabled\": {},\n  \"defaultAgent\": {default_agent},\n  \"autoArchiveDays\": {},\n  \"autoArchiveMerged\": {},\n  \"autoPruneDays\": {},\n  \"trayEnabled\": {},\n  \"showTokenUsage\": {}\n}}\n",
            self.theme.name(),
            self.terminal_theme.name(),
            self.font_size,
            self.app_font_size,
            self.sidebar_width,
            self.inspector.name(),
            self.inspector_width,
            self.file_manager.as_ref().map_or_else(
                || "null".to_owned(),
                |comando| { format!("\"{}\"", escape(comando)) }
            ),
            self.show_fps,
            self.resume_sessions,
            self.automated_action_policy.nome(),
            self.agent_presence_badges,
            self.in_app_notifications,
            self.mute_notifications_for_active_surface,
            self.rich_agent_notifications,
            self.notification_retention,
            self.system_notifications,
            self.notification_sound,
            self.do_not_disturb,
            self.copy_local_files,
            self.auto_archive_days,
            self.auto_archive_merged,
            self.auto_prune_days,
            self.tray_enabled,
            self.show_token_usage,
        )
    }

    /// Parser tolerante: o que não reconhece vira default da chave.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();

        if let Some(value) = value_of(text, "theme")
            && let Some(theme) = ThemePref::from_name(&value)
        {
            settings.theme = theme;
        }

        if let Some(value) = value_of(text, "terminal_theme")
            && let Some(theme) = TerminalTheme::from_name(&value)
        {
            settings.terminal_theme = theme;
        }

        if let Some(value) = value_of(text, "terminal_font") {
            let fonte = value.trim();
            if !fonte.is_empty() {
                settings.terminal_font = Some(fonte.to_owned());
            }
        }

        if let Some(value) = number_of(text, "font_size") {
            settings.set_font_size(value as f32);
        }

        if let Some(value) = number_of(text, "app_font_size") {
            settings.set_app_font_size(value as f32);
        }

        if let Some(value) = number_of(text, "sidebar_width") {
            settings.set_sidebar_width(value as f32);
        }

        if let Some(value) = value_of(text, "inspector")
            && let Some(inspector) = InspectorPref::from_name(&value)
        {
            settings.inspector = inspector;
        }

        if let Some(value) = value_of(text, "file_manager")
            && !value.trim().is_empty()
        {
            settings.file_manager = Some(value.trim().to_owned());
        }

        if let Some(value) = number_of(text, "inspector_width") {
            settings.set_inspector_width(value as f32);
        }

        if let Some(value) = boolean_of(text, "show_fps") {
            settings.show_fps = value;
        }
        if let Some(value) = boolean_of(text, "resumeSessions") {
            settings.resume_sessions = value;
        }

        if let Some(value) = value_of(text, "automatedActionPolicy")
            && let Some(politica) = control::Politica::do_nome(&value)
        {
            settings.automated_action_policy = politica;
        }

        if let Some(value) = boolean_of(text, "agentPresenceBadgesEnabled") {
            settings.agent_presence_badges = value;
        }

        if let Some(value) = boolean_of(text, "inAppNotificationsEnabled") {
            settings.in_app_notifications = value;
        }

        if let Some(value) = boolean_of(text, "muteNotificationsForActiveSurface") {
            settings.mute_notifications_for_active_surface = value;
        }

        if let Some(value) = boolean_of(text, "richAgentNotificationsEnabled") {
            settings.rich_agent_notifications = value;
        }

        if let Some(value) = boolean_of(text, "systemNotificationsEnabled") {
            settings.system_notifications = value;
        }

        if let Some(value) = boolean_of(text, "notificationSoundEnabled") {
            settings.notification_sound = value;
        }

        if let Some(value) = boolean_of(text, "doNotDisturb") {
            settings.do_not_disturb = value;
        }

        if let Some(value) = boolean_of(text, "copyLocalFilesEnabled") {
            settings.copy_local_files = value;
        }

        if let Some(value) = value_of(text, "defaultAgent") {
            let agente = value.trim();
            if !agente.is_empty() {
                settings.default_agent = Some(agente.to_owned());
            }
        }

        if let Some(value) = number_of(text, "autoArchiveDays") {
            let dias = value.max(0.0) as u32;
            settings.auto_archive_days = if AUTO_ARQUIVO_OPCOES.contains(&dias) {
                dias
            } else {
                0
            };
        }

        if let Some(value) = boolean_of(text, "autoArchiveMerged") {
            settings.auto_archive_merged = value;
        }

        if let Some(value) = number_of(text, "autoPruneDays") {
            let dias = value.max(0.0) as u32;
            settings.auto_prune_days = if AUTO_PRUNE_OPCOES.contains(&dias) {
                dias
            } else {
                0
            };
        }

        if let Some(value) = boolean_of(text, "trayEnabled") {
            settings.tray_enabled = value;
        }

        if let Some(value) = boolean_of(text, "showTokenUsage") {
            settings.show_token_usage = value;
        }

        if let Some(value) = number_of(text, "notificationRetentionLimit") {
            let limite = value.max(0.0) as usize;
            settings.notification_retention = if RETENCAO_OPCOES.contains(&limite) {
                limite
            } else {
                200
            };
        }

        if let Some(value) = value_of(text, "default_path")
            && !value.is_empty()
        {
            settings.default_path = Some(PathBuf::from(value));
        }

        // Na ordem de `Shortcut::ALL`: o chord inválido ou já usado por outro atalho lista mais
        // acima é ignorado, e aquele atalho fica no padrão.
        for shortcut in Shortcut::ALL {
            let Some(value) = value_of(text, &format!("shortcut.{}", shortcut.name())) else {
                continue;
            };

            if settings.shortcuts.owner(shortcut, &value).is_none() {
                settings.shortcuts.set(shortcut, &value);
            }
        }

        settings
    }
}

/// Valor de uma chave de texto (aceita `null` como ausente).
fn value_of(text: &str, key: &str) -> Option<String> {
    let start = text.find(&format!("\"{key}\""))?;
    let rest = &text[start + key.len() + 2..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();

    if rest.starts_with("null") {
        return None;
    }

    let rest = rest.strip_prefix('"')?;

    // O fim é a primeira aspa que não foi escapada (`\"` faz parte do valor).
    let mut chars = rest.char_indices();
    let end = loop {
        let (offset, character) = chars.next()?;
        match character {
            '\\' => {
                chars.next();
            }
            '"' => break offset,
            _ => {}
        }
    };

    Some(unescape(&rest[..end]))
}

/// Valor de uma chave numérica.
fn number_of(text: &str, key: &str) -> Option<f64> {
    let start = text.find(&format!("\"{key}\""))?;
    let rest = &text[start + key.len() + 2..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find([',', '}', '\n']).unwrap_or(rest.len());

    rest[..end]
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|valor| valor.is_finite())
}

/// `true` / `false` da chave, quando existe.
fn boolean_of(text: &str, key: &str) -> Option<bool> {
    let start = text.find(&format!("\"{key}\""))?;
    let rest = &text[start + key.len() + 2..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();

    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Escapa `\` e `"` e os controles que não podem aparecer crus numa string JSON.
fn escape(text: &str) -> String {
    let mut escapa = String::with_capacity(text.len());
    for caractere in text.chars() {
        match caractere {
            '\\' => escapa.push_str("\\\\"),
            '"' => escapa.push_str("\\\""),
            '\n' => escapa.push_str("\\n"),
            '\r' => escapa.push_str("\\r"),
            '\t' => escapa.push_str("\\t"),
            c if c.is_control() => escapa.push_str(&format!("\\u{:04x}", c as u32)),
            c => escapa.push(c),
        }
    }
    escapa
}

/// Desfaz o escape mínimo do que gravamos.
fn unescape(text: &str) -> String {
    let mut texto = String::with_capacity(text.len());
    let mut caracteres = text.chars();
    while let Some(caractere) = caracteres.next() {
        if caractere != '\\' {
            texto.push(caractere);
            continue;
        }
        match caracteres.next() {
            Some('"') => texto.push('"'),
            Some('\\') => texto.push('\\'),
            Some('n') => texto.push('\n'),
            Some('r') => texto.push('\r'),
            Some('t') => texto.push('\t'),
            Some('u') => {
                let hex: String = caracteres.by_ref().take(4).collect();
                if let Ok(codigo) = u32::from_str_radix(&hex, 16)
                    && let Some(decodificado) = char::from_u32(codigo)
                {
                    texto.push(decodificado);
                } else {
                    texto.push_str("\\u");
                    texto.push_str(&hex);
                }
            }
            Some(outro) => {
                texto.push('\\');
                texto.push(outro);
            }
            None => texto.push('\\'),
        }
    }
    texto
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_e_sistema_xterm_fonte_do_tema() {
        let settings = Settings::default();
        assert_eq!(settings.theme, ThemePref::System);
        assert_eq!(settings.terminal_theme, TerminalTheme::Xterm);
        assert_eq!(settings.font_size, theme::TERMINAL_FONT_SIZE);
        assert_eq!(settings.app_font_size, APP_FONT_SIZE_DEFAULT);
        assert_eq!(settings.default_path, None);
        assert!(!settings.show_fps);
    }

    #[test]
    fn inspetor_ida_e_volta_e_valor_desconhecido_cai_no_padrao() {
        let mut settings = Settings::default();
        assert_eq!(settings.inspector, InspectorPref::Nenhum);

        settings.inspector = InspectorPref::Git;
        let de_volta = Settings::parse(&settings.to_json());
        assert_eq!(de_volta.inspector, InspectorPref::Git);

        let torto = Settings::parse(r#"{ "inspector": "painel-magico" }"#);
        assert_eq!(torto.inspector, InspectorPref::Nenhum);
    }

    #[test]
    fn gerenciador_de_arquivos_ida_e_volta_e_vazio_e_o_padrao() {
        let mut settings = Settings::default();
        assert_eq!(
            settings.file_manager, None,
            "sem chave, o padrão do sistema"
        );

        settings.file_manager = Some("superfile".to_owned());
        assert_eq!(
            Settings::parse(&settings.to_json()).file_manager.as_deref(),
            Some("superfile")
        );

        let vazio = Settings::parse(r#"{ "file_manager": "  " }"#);
        assert_eq!(vazio.file_manager, None);
    }

    #[test]
    fn largura_do_inspetor_ida_e_volta_e_respeita_os_limites() {
        let mut settings = Settings::default();
        assert_eq!(settings.inspector_width, theme::INSPECTOR_WIDTH);

        settings.set_inspector_width(480.0);
        assert_eq!(Settings::parse(&settings.to_json()).inspector_width, 480.0);

        let largo = Settings::parse(r#"{ "inspector_width": 5000 }"#);
        assert_eq!(largo.inspector_width, theme::INSPECTOR_MAX_WIDTH);

        let estreito = Settings::parse(r#"{ "inspector_width": 10 }"#);
        assert_eq!(estreito.inspector_width, theme::INSPECTOR_MIN_WIDTH);
    }

    #[test]
    fn largura_da_sidebar_ida_e_volta_e_respeita_os_limites() {
        let settings = Settings {
            sidebar_width: 340.0,
            ..Settings::default()
        };

        assert_eq!(Settings::parse(&settings.to_json()).sidebar_width, 340.0);

        // Valor fora da faixa (arquivo editado à mão) cai no limite, não na largura absurda.
        let fora = Settings::parse(r#"{ "sidebar_width": 5000 }"#);
        assert_eq!(fora.sidebar_width, theme::SIDEBAR_MAX_WIDTH);

        let negativo = Settings::parse(r#"{ "sidebar_width": -10 }"#);
        assert_eq!(negativo.sidebar_width, theme::SIDEBAR_MIN_WIDTH);

        assert_eq!(Settings::default().sidebar_width, theme::SIDEBAR_WIDTH);
    }

    #[test]
    fn json_ida_e_volta() {
        let settings = Settings {
            theme: ThemePref::Light,
            terminal_theme: TerminalTheme::SolarizedDark,
            font_size: 16.0,
            app_font_size: 18.0,
            default_path: Some(PathBuf::from("/home/marcos/projetos")),
            show_fps: true,
            resume_sessions: false,
            automated_action_policy: control::Politica::Never,
            shortcuts: Shortcuts::default(),
            ..Settings::default()
        };

        assert_eq!(Settings::parse(&settings.to_json()), settings);
    }

    #[test]
    fn config_gerado_e_json_valido_e_load_de_preserva_tudo() {
        let mut settings = Settings {
            theme: ThemePref::Dark,
            terminal_theme: TerminalTheme::TokyoNight,
            terminal_font: Some("Fira Code".to_owned()),
            font_size: 17.0,
            app_font_size: 18.0,
            sidebar_width: 340.0,
            inspector: InspectorPref::Git,
            inspector_width: 480.0,
            file_manager: Some("superfile".to_owned()),
            default_path: Some(PathBuf::from("/home/marcos/projetos")),
            show_fps: true,
            resume_sessions: false,
            automated_action_policy: control::Politica::Never,
            agent_presence_badges: false,
            in_app_notifications: false,
            mute_notifications_for_active_surface: false,
            rich_agent_notifications: false,
            notification_retention: 500,
            system_notifications: false,
            notification_sound: true,
            do_not_disturb: true,
            copy_local_files: false,
            ..Settings::default()
        };
        settings.shortcuts.set(Shortcut::NewTab, "ctrl-alt-j");

        let texto = settings.to_json();
        assert!(
            serde_json::from_str::<serde_json::Value>(&texto).is_ok(),
            "config.json precisa ser JSON válido:\n{texto}"
        );

        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("config.json");
        std::fs::write(&caminho, &texto).expect("escrever");
        let (lido, gravavel, aviso) = Settings::load_de(&caminho);

        assert_eq!(lido, settings);
        assert!(gravavel);
        assert_eq!(aviso, None);
        assert!(!dir.path().join("config.json.corrupt").exists());
    }

    #[test]
    fn todos_os_temas_de_terminal_sobrevivem_ao_config() {
        for tema in TerminalTheme::ALL {
            let settings = Settings {
                terminal_theme: tema,
                ..Settings::default()
            };
            let texto = settings.to_json();
            assert!(serde_json::from_str::<serde_json::Value>(&texto).is_ok());
            assert_eq!(Settings::parse(&texto).terminal_theme, tema);
        }
    }

    #[test]
    fn politica_de_acao_automatizada_ida_e_volta() {
        for politica in control::Politica::ALL {
            let settings = Settings {
                automated_action_policy: politica,
                ..Settings::default()
            };
            assert_eq!(
                Settings::parse(&settings.to_json()).automated_action_policy,
                politica
            );
        }

        assert_eq!(
            Settings::default().automated_action_policy,
            control::Politica::CliOnly
        );
    }

    #[test]
    fn politica_desconhecida_cai_no_padrao() {
        let texto = r#"{ "theme": "dark", "automatedActionPolicy": "quem-sabe" }"#;
        let settings = Settings::parse(texto);

        assert_eq!(settings.theme, ThemePref::Dark);
        assert_eq!(settings.automated_action_policy, control::Politica::CliOnly);
    }

    #[test]
    fn atalho_trocado_sobrevive_ao_arquivo() {
        let mut settings = Settings::default();
        assert!(settings.shortcuts.set(Shortcut::NewTab, "ctrl-alt-j"));
        assert!(settings.shortcuts.set(Shortcut::OpenSettings, "ctrl-alt-,"));

        let parsed = Settings::parse(&settings.to_json());

        assert_eq!(parsed.shortcuts.chord(Shortcut::NewTab), "ctrl-alt-j");
        assert_eq!(parsed.shortcuts.chord(Shortcut::OpenSettings), "ctrl-alt-,");
        assert_eq!(parsed, settings);
    }

    #[test]
    fn atalho_que_nao_se_lê_fica_no_padrao() {
        let settings = Settings::parse(
            "{\"shortcut.new_tab\": \"t\", \"shortcut.close_tab\": \"nada-a-ver\"}",
        );

        assert_eq!(settings.shortcuts, Shortcuts::default());
    }

    #[test]
    fn atalho_repetido_no_arquivo_mantem_o_primeiro() {
        // `new_tab` vem antes de `close_tab` em `Shortcut::ALL` e fica com o chord.
        let settings = Settings::parse(
            "{\"shortcut.new_tab\": \"ctrl-alt-y\", \"shortcut.close_tab\": \"ctrl-alt-y\"}",
        );

        assert_eq!(settings.shortcuts.chord(Shortcut::NewTab), "ctrl-alt-y");
        assert_eq!(settings.shortcuts.chord(Shortcut::CloseTab), "ctrl-alt-w");
    }

    #[test]
    fn configuracao_sem_atalhos_usa_os_padroes() {
        let settings = Settings::parse("{\"theme\": \"dark\"}");

        assert_eq!(settings.shortcuts, Shortcuts::default());
    }

    #[test]
    fn caminho_com_aspas_sobrevive() {
        let settings = Settings {
            default_path: Some(PathBuf::from("/tmp/minha \"pasta\"\n\t\\fim")),
            ..Settings::default()
        };

        let texto = settings.to_json();
        assert!(
            serde_json::from_str::<serde_json::Value>(&texto).is_ok(),
            "escapes precisam gerar JSON válido:\n{texto}"
        );
        assert_eq!(Settings::parse(&texto), settings);
    }

    #[test]
    fn arquivo_parcial_usa_default_no_que_falta() {
        let settings = Settings::parse("{\n  \"theme\": \"dark\"\n}");

        assert_eq!(settings.theme, ThemePref::Dark);
        assert_eq!(settings.terminal_theme, TerminalTheme::Xterm);
        assert_eq!(settings.font_size, theme::TERMINAL_FONT_SIZE);
        assert_eq!(settings.default_path, None);
        assert!(!settings.show_fps);
    }

    #[test]
    fn config_corrompida_e_rotacionada_e_ilegivel_nao_grava() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("config.json");

        let (lido, gravavel, aviso) = Settings::load_de(&caminho);
        assert_eq!(lido, Settings::default());
        assert!(gravavel, "arquivo ausente pode ser criado");
        assert_eq!(aviso, None);

        std::fs::write(&caminho, r#"{"theme":"dark"}"#).expect("válido");
        let (lido, gravavel, aviso) = Settings::load_de(&caminho);
        assert_eq!(lido.theme, ThemePref::Dark);
        assert!(gravavel);
        assert_eq!(aviso, None);

        std::fs::write(&caminho, r#"{ isto não é json"#).expect("corrompido");
        let (lido, gravavel, aviso) = Settings::load_de(&caminho);
        assert_eq!(lido, Settings::default());
        assert!(gravavel, "bytes antigos já estão preservados em .corrupt");
        assert!(aviso.is_some_and(|texto| texto.contains("corrompida")));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("config.json.corrupt")).expect("bytes"),
            r#"{ isto não é json"#
        );

        let pasta = dir.path().join("pasta.json");
        std::fs::create_dir(&pasta).expect("dir no lugar do arquivo");
        let (lido, gravavel, aviso) = Settings::load_de(&pasta);
        assert_eq!(lido, Settings::default());
        assert!(!gravavel, "arquivo ilegível não pode ser sobrescrito");
        assert!(aviso.is_some_and(|texto| texto.contains("ilegível")));
        assert!(pasta.is_dir());
    }

    #[test]
    fn nan_e_infinito_caem_no_default_em_vez_de_envenenar_medidas() {
        let settings = Settings::parse(
            r#"{"font_size": NaN, "app_font_size": inf, "sidebar_width": 1e999, "inspector_width": -inf}"#,
        );

        assert_eq!(settings.font_size, theme::TERMINAL_FONT_SIZE);
        assert_eq!(settings.app_font_size, APP_FONT_SIZE_DEFAULT);
        assert_eq!(settings.sidebar_width, theme::SIDEBAR_WIDTH);
        assert_eq!(settings.inspector_width, theme::INSPECTOR_WIDTH);
    }

    #[test]
    fn lixo_nao_derruba_o_app() {
        for text in [
            "",
            "{",
            "nada a ver",
            "{\"theme\": 42}",
            "{\"font_size\": \"grande\"}",
        ] {
            assert_eq!(
                Settings::parse(text),
                Settings::default(),
                "texto: {text:?}"
            );
        }
    }

    #[test]
    fn valor_desconhecido_cai_no_default_da_chave() {
        let settings = Settings::parse("{\"theme\": \"neon\", \"terminal_theme\": \"gruvbox\"}");

        assert_eq!(settings.theme, ThemePref::System);
        assert_eq!(settings.terminal_theme, TerminalTheme::Xterm);
    }

    #[test]
    fn preferencias_da_fase_9_ida_e_volta() {
        let settings = Settings {
            default_agent: Some("codex".to_owned()),
            auto_archive_days: 14,
            auto_archive_merged: true,
            auto_prune_days: 60,
            tray_enabled: true,
            show_token_usage: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&settings.to_json()), settings);

        let torto = Settings::parse(
            r#"{"autoArchiveDays": 999, "autoPruneDays": 5, "defaultAgent": "  "}"#,
        );
        assert_eq!(torto.auto_archive_days, 0);
        assert_eq!(torto.auto_prune_days, 0);
        assert_eq!(torto.default_agent, None);
    }

    #[test]
    fn fonte_e_limitada_ao_intervalo() {
        let mut settings = Settings::default();

        settings.set_font_size(100.0);
        assert_eq!(settings.font_size, FONT_SIZE_MAX);

        settings.set_font_size(1.0);
        assert_eq!(settings.font_size, FONT_SIZE_MIN);

        settings.set_font_size(13.6);
        assert_eq!(settings.font_size, 14.0);
    }

    #[test]
    fn fonte_do_app_e_limitada_ao_intervalo() {
        let mut settings = Settings::default();

        settings.set_app_font_size(100.0);
        assert_eq!(settings.app_font_size, APP_FONT_SIZE_MAX);

        settings.set_app_font_size(1.0);
        assert_eq!(settings.app_font_size, APP_FONT_SIZE_MIN);
    }

    #[test]
    fn configuracao_antiga_sem_fonte_do_app_usa_o_padrao() {
        let settings = Settings::parse("{\"theme\": \"dark\", \"font_size\": 16}");

        assert_eq!(settings.theme, ThemePref::Dark);
        assert_eq!(settings.font_size, 16.0);
        assert_eq!(settings.app_font_size, APP_FONT_SIZE_DEFAULT);
    }

    #[test]
    fn chaves_de_agente_e_notificacao_vao_e_voltem() {
        let settings = Settings {
            agent_presence_badges: false,
            in_app_notifications: false,
            mute_notifications_for_active_surface: false,
            rich_agent_notifications: false,
            notification_retention: 500,
            ..Settings::default()
        };

        let lido = Settings::parse(&settings.to_json());
        assert_eq!(lido, settings);
        assert_eq!(lido.retention_limit(), Some(500));
    }

    #[test]
    fn retencao_invalida_cai_no_padrao_e_zero_e_ilimitado() {
        assert_eq!(
            Settings::parse("{\"notificationRetentionLimit\": 42}").notification_retention,
            200
        );
        assert_eq!(
            Settings::parse("{\"notificationRetentionLimit\": 0}").retention_limit(),
            None
        );
        assert_eq!(Settings::default().retention_limit(), Some(200));
    }

    #[test]
    fn notificacao_do_sistema_som_e_fonte_do_terminal_vao_e_voltam() {
        let settings = Settings {
            system_notifications: false,
            notification_sound: true,
            do_not_disturb: true,
            copy_local_files: false,
            terminal_font: Some("Fira Code".to_owned()),
            ..Settings::default()
        };
        let lido = Settings::parse(&settings.to_json());
        assert_eq!(lido, settings);
        assert_eq!(lido.terminal_font_family(), "Fira Code");
        assert_eq!(
            Settings::default().terminal_font_family(),
            theme::TERMINAL_FONT_FAMILY
        );

        let vazio = Settings::parse(r#"{"terminal_font": "  "}"#);
        assert_eq!(vazio.terminal_font, None);
    }

    #[test]
    fn caminho_do_arquivo_usa_xdg_quando_existe() {
        // `path()` lê o ambiente do processo: aqui só garantimos o formato do fim.
        if let Some(path) = Settings::path() {
            assert!(path.ends_with("arapua/config.json"), "caminho: {path:?}");
        }
    }
}
