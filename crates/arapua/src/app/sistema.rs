//! Notificações do sistema (freedesktop) e som: o que sai da janela quando um agente avisa.

use super::*;

impl Root {
    /// Dispara notificação de desktop e som para as notificações que acabaram de entrar.
    ///
    /// A notificação in-app continua sendo a fonte da verdade; isto é só o aviso do desktop,
    /// fora da thread de UI e silencioso quando o serviço não está disponível.
    pub(super) fn avisar_novas_notificacoes(&mut self) {
        let novas: Vec<(String, String)> = self
            .state
            .notificacoes
            .itens()
            .iter()
            .filter(|item| item.id > self.ultima_notificacao_id)
            .map(|item| (item.titulo.clone(), item.corpo.clone()))
            .collect();
        if let Some(maior) = self
            .state
            .notificacoes
            .itens()
            .iter()
            .map(|item| item.id)
            .max()
        {
            self.ultima_notificacao_id = self.ultima_notificacao_id.max(maior);
        }

        if novas.is_empty() || self.settings.do_not_disturb {
            return;
        }
        if self.settings.system_notifications {
            for (titulo, corpo) in novas {
                notificar_desktop(&titulo, &corpo);
            }
        }
        if self.settings.notification_sound {
            tocar_som();
        }
    }
}

/// Envia uma notificação pelo `org.freedesktop.Notifications`.
fn notificar_desktop(titulo: &str, corpo: &str) {
    let (titulo, corpo) = (titulo.to_owned(), corpo.to_owned());
    std::thread::spawn(move || {
        let mut comando = std::process::Command::new("notify-send");
        comando.args(["-a", "arapua", "-u", "normal", &titulo]);
        if !corpo.is_empty() {
            comando.arg(&corpo);
        }
        if comando.spawn().is_err() {
            // Sem `notify-send` (libnotify): fala D-Bus direto pelo `gdbus`, também sem
            // dependência nova no binário. Falha em silêncio se nem o `gdbus` existir.
            std::process::Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "--dest",
                    "org.freedesktop.Notifications",
                    "--object-path",
                    "/org/freedesktop/Notifications",
                    "--method",
                    "org.freedesktop.Notifications.Notify",
                    "arapua",
                    "0",
                    "",
                    &titulo,
                    &corpo,
                    "[]",
                    "{}",
                    "-1",
                ])
                .spawn()
                .ok();
        }
    });
}

/// Toca o som de notificação do tema do desktop (libcanberra, com fallback `paplay`).
fn tocar_som() {
    std::thread::spawn(|| {
        if std::process::Command::new("canberra-gtk-play")
            .args(["-i", "message"])
            .spawn()
            .is_err()
        {
            for caminho in [
                "/usr/share/sounds/freedesktop/stereo/message-new-instant.oga",
                "/usr/share/sounds/freedesktop/stereo/bell.oga",
            ] {
                if std::path::Path::new(caminho).exists() {
                    std::process::Command::new("paplay")
                        .arg(caminho)
                        .spawn()
                        .ok();
                    break;
                }
            }
        }
    });
}
