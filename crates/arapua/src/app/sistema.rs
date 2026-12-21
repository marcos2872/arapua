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

/// Envia uma notificação pelo `org.freedesktop.Notifications` (D-Bus direto, sem processo
/// externo: sem zumbis e sem texto do terminal virar opção de `notify-send`).
fn notificar_desktop(titulo: &str, corpo: &str) {
    let (titulo, corpo) = (titulo.to_owned(), corpo.to_owned());
    std::thread::spawn(move || {
        let resultado = (|| -> Result<(), String> {
            let conexao = zbus::blocking::Connection::session().map_err(|erro| erro.to_string())?;
            let proxy = zbus::blocking::Proxy::new(
                &conexao,
                "org.freedesktop.Notifications",
                "/org/freedesktop/Notifications",
                "org.freedesktop.Notifications",
            )
            .map_err(|erro| erro.to_string())?;
            let acoes: Vec<&str> = Vec::new();
            let dicas: std::collections::HashMap<&str, zbus::zvariant::Value<'_>> =
                std::collections::HashMap::new();
            proxy
                .call::<_, _, u32>(
                    "Notify",
                    &(
                        "arapua",
                        0u32,
                        "",
                        titulo.as_str(),
                        corpo.as_str(),
                        acoes,
                        dicas,
                        -1i32,
                    ),
                )
                .map_err(|erro| erro.to_string())?;
            Ok(())
        })();
        if let Err(erro) = resultado {
            crate::log_warn!("notificação do sistema não enviada: {erro}");
        }
    });
}

/// Toca o som de notificação do tema do desktop (libcanberra, com fallback `paplay`).
fn tocar_som() {
    std::thread::spawn(|| {
        if std::process::Command::new("canberra-gtk-play")
            .args(["-i", "message"])
            .status()
            .is_ok_and(|status| status.success())
        {
            return;
        }
        for caminho in [
            "/usr/share/sounds/freedesktop/stereo/message-new-instant.oga",
            "/usr/share/sounds/freedesktop/stereo/bell.oga",
        ] {
            if std::path::Path::new(caminho).is_file() {
                let _ = std::process::Command::new("paplay").arg(caminho).status();
                break;
            }
        }
    });
}
