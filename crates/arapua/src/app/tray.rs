//! Tray opcional (StatusNotifierItem + DBusMenu) via D-Bus, desligado por padrão.
//!
//! A thread do tray só existe quando `tray_enabled` está ligado. Sem sessão D-Bus ou sem
//! `org.kde.StatusNotifierWatcher`, `iniciar` devolve `None` em silêncio: o app funciona igual.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{Receiver, Sender},
    },
    time::Duration,
};

use zbus::{
    blocking::{Connection, Proxy, connection::Builder},
    interface,
    zvariant::{ObjectPath, OwnedObjectPath, Value},
};

use super::*;

/// Evento que o tray manda para a thread de UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EventoTray {
    /// Clique esquerdo: traz a janela para frente.
    Abrir,
    /// Menu: abre a fila de atenção.
    Atencao,
    /// Menu: fecha o app.
    Sair,
}

/// Handle vivo do tray no `Root`.
pub(super) struct TrayAtivo {
    envio_contagem: Sender<usize>,
    eventos: Receiver<EventoTray>,
    ultima_contagem: usize,
    estado: Receiver<Result<(), String>>,
    conectado: bool,
}

impl TrayAtivo {
    /// Manda a contagem atual para a thread do tray, se mudou.
    pub(super) fn atualizar(&mut self, contagem: usize) {
        if contagem != self.ultima_contagem {
            self.ultima_contagem = contagem;
            let _ = self.envio_contagem.send(contagem);
        }
    }

    /// A conexão D-Bus/registro no watcher falhou? Consumido uma vez (logado pelo `Root`).
    pub(super) fn falhou(&mut self) -> bool {
        if self.conectado {
            return false;
        }
        match self.estado.try_recv() {
            Ok(Ok(())) => {
                self.conectado = true;
                false
            }
            Ok(Err(erro)) => {
                crate::log_warn!("tray indisponível: {erro}");
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                crate::log_warn!("tray indisponível");
                true
            }
        }
    }

    /// Recolhe eventos pendentes sem bloquear.
    pub(super) fn eventos(&self) -> Vec<EventoTray> {
        std::iter::from_fn(|| self.eventos.try_recv().ok()).collect()
    }
}

/// Contagem compartilhada entre o `Root` e a interface D-Bus.
type Contagem = Arc<AtomicUsize>;
/// Pixmap ARGB32 no formato `(largura, altura, bytes)` do StatusNotifierItem.
type Icone = (i32, i32, Vec<u8>);
/// ToolTip do StatusNotifierItem: ícone, pixmaps, título e descrição.
type ToolTip = (String, Vec<Icone>, String, String);
/// Layout de um item do DBusMenu (`ia{sv}av`).
type ItemMenu = (i32, HashMap<String, Value<'static>>, Vec<Value<'static>>);
/// Resposta de `GetLayout`: revisão e árvore do menu.
type RespostaLayout = (u32, ItemMenu);

struct Item {
    contagem: Contagem,
    eventos: Mutex<Sender<EventoTray>>,
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "arapua"
    }

    #[zbus(property)]
    fn title(&self) -> String {
        let contagem = self.contagem.load(Ordering::Relaxed);
        if contagem == 0 {
            "arapua".to_owned()
        } else {
            format!("arapua — {contagem} esperando")
        }
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn window_id(&self) -> u32 {
        0
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        "arapua"
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<Icone> {
        vec![(22, 22, icone_argb(22))]
    }

    #[zbus(property)]
    fn overlay_icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn overlay_icon_pixmap(&self) -> Vec<Icone> {
        Vec::new()
    }

    #[zbus(property)]
    fn attention_icon_name(&self) -> &str {
        "dialog-information"
    }

    #[zbus(property)]
    fn attention_icon_pixmap(&self) -> Vec<Icone> {
        Vec::new()
    }

    #[zbus(property)]
    fn attention_movie_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn tool_tip(&self) -> ToolTip {
        let contagem = self.contagem.load(Ordering::Relaxed);
        let titulo = if contagem == 0 {
            "arapua".to_owned()
        } else {
            format!("arapua — {contagem} esperando você")
        };
        (
            "dialog-information".to_owned(),
            Vec::new(),
            titulo,
            "clique para abrir · botão direito para opções".to_owned(),
        )
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        ObjectPath::try_from("/StatusNotifierItem/Menu")
            .expect("caminho fixo válido")
            .into()
    }

    fn activate(&self, _x: i32, _y: i32) {
        self.enviar(EventoTray::Abrir);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        self.enviar(EventoTray::Atencao);
    }

    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

impl Item {
    fn enviar(&self, evento: EventoTray) {
        if let Ok(tx) = self.eventos.lock() {
            tx.send(evento).ok();
        }
    }
}

struct Menu {
    eventos: Mutex<Sender<EventoTray>>,
}

#[interface(name = "com.canonical.dbusmenu")]
impl Menu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    fn get_layout(
        &self,
        parent_id: i32,
        _recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> RespostaLayout {
        let children = if parent_id == 0 {
            [1, 2, 3]
                .into_iter()
                .map(|id| Value::from(item_menu(id)))
                .collect()
        } else {
            Vec::new()
        };
        (1, (parent_id, HashMap::new(), children))
    }

    fn get_group_properties(
        &self,
        ids: Vec<i32>,
        _property_names: Vec<String>,
    ) -> Vec<(i32, HashMap<String, Value<'static>>)> {
        ids.into_iter().map(|id| (id, HashMap::new())).collect()
    }

    fn get_property(&self, id: i32, _name: &str) -> Value<'static> {
        Value::from(id)
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), ids)
    }

    fn event(&self, id: i32, event_id: &str, _data: Value<'_>, _timestamp: u32) {
        if event_id != "clicked" {
            return;
        }
        let evento = match id {
            1 => EventoTray::Abrir,
            2 => EventoTray::Atencao,
            3 => EventoTray::Sair,
            _ => return,
        };
        if let Ok(tx) = self.eventos.lock() {
            tx.send(evento).ok();
        }
    }
}

/// Layout de um item do menu DBusMenu (`ia{sv}av`).
fn item_menu(id: i32) -> ItemMenu {
    let label = match id {
        1 => "Abrir arapua",
        2 => "Atenção",
        3 => "Sair",
        _ => "",
    };
    let mut props = HashMap::new();
    props.insert("label".to_owned(), Value::from(label));
    props.insert("enabled".to_owned(), Value::from(true));
    props.insert("visible".to_owned(), Value::from(true));
    (id, props, Vec::new())
}

/// Ícone argb32 22×22: quadrado âmbar arredondado com um traço escuro (a marca minimalista).
fn icone_argb(tamanho: usize) -> Vec<u8> {
    // Na ordem do StatusNotifierItem: ARGB32 em network byte order (big endian).
    let mut bytes = Vec::with_capacity(tamanho * tamanho * 4);
    let centro = (tamanho as f32 - 1.0) / 2.0;
    let raio = tamanho as f32 * 0.42;
    for y in 0..tamanho {
        for x in 0..tamanho {
            let dx = x as f32 - centro;
            let dy = y as f32 - centro;
            let dentro = dx * dx + dy * dy <= raio * raio;
            let traco = dentro && (dy.abs() <= 1.4 || (dx.abs() <= 1.4 && dy <= 0.0));
            let (a, r, g, b) = if traco {
                (255, 0x0E, 0x0E, 0x10)
            } else if dentro {
                (255, 0xF2, 0xA3, 0x3C)
            } else {
                (0, 0, 0, 0)
            };
            bytes.extend_from_slice(&[a, r, g, b]);
        }
    }
    bytes
}

fn contagem_de(itens: usize) -> Contagem {
    Arc::new(AtomicUsize::new(itens))
}

/// Sobe o tray numa thread; `None` quando o D-Bus já não existe. Se o serviço de bandeja/
/// watcher falhar depois, `TrayAtivo::falhou` avisa o `Root` para não sobrou um handle morto.
pub(super) fn iniciar(contagem_inicial: usize) -> Option<TrayAtivo> {
    let contagem = contagem_de(contagem_inicial);
    let (tx_eventos, rx_eventos) = std::sync::mpsc::channel();
    let (tx_contagem, rx_contagem) = std::sync::mpsc::channel::<usize>();
    let (tx_estado, rx_estado) = std::sync::mpsc::channel::<Result<(), String>>();

    let contagem_thread = Arc::clone(&contagem);
    std::thread::spawn(move || {
        let contagem = contagem_thread;
        let resultado = (|| -> Result<Connection, String> {
            let conn = Builder::session()
                .map_err(|e| e.to_string())?
                .serve_at(
                    "/StatusNotifierItem",
                    Item {
                        contagem: Arc::clone(&contagem),
                        eventos: Mutex::new(tx_eventos.clone()),
                    },
                )
                .map_err(|e| e.to_string())?
                .serve_at(
                    "/StatusNotifierItem/Menu",
                    Menu {
                        eventos: Mutex::new(tx_eventos.clone()),
                    },
                )
                .map_err(|e| e.to_string())?
                .build()
                .map_err(|e| e.to_string())?;

            // Watcher é quem integra o ícone na bandeja; sem ele não há tray.
            let proxy = Proxy::new(
                &conn,
                "org.kde.StatusNotifierWatcher",
                "/StatusNotifierWatcher",
                "org.kde.StatusNotifierWatcher",
            )
            .map_err(|e| e.to_string())?;
            let nome = conn
                .unique_name()
                .map(ToString::to_string)
                .ok_or_else(|| "conexão sem nome único".to_owned())?;
            proxy
                .call::<_, _, ()>("RegisterStatusNotifierItem", &(nome.as_str(),))
                .map_err(|e| e.to_string())?;
            Ok(conn)
        })();
        let conn = match resultado {
            Ok(conn) => {
                let _ = tx_estado.send(Ok(()));
                conn
            }
            Err(erro) => {
                let _ = tx_estado.send(Err(erro));
                return;
            }
        };

        let mut ultima = contagem.load(Ordering::Relaxed);
        loop {
            match rx_contagem.recv_timeout(Duration::from_secs(1)) {
                Ok(nova) => {
                    if nova != ultima {
                        ultima = nova;
                        contagem.store(nova, Ordering::Relaxed);
                        let _ = conn.emit_signal(
                            None::<&str>,
                            "/StatusNotifierItem",
                            "org.kde.StatusNotifierItem",
                            "NewTitle",
                            &(),
                        );
                        let _ = conn.emit_signal(
                            None::<&str>,
                            "/StatusNotifierItem",
                            "org.kde.StatusNotifierItem",
                            "NewToolTip",
                            &(),
                        );
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    Some(TrayAtivo {
        envio_contagem: tx_contagem,
        eventos: rx_eventos,
        ultima_contagem: contagem_inicial,
        estado: rx_estado,
        conectado: false,
    })
}

impl Root {
    /// Sincroniza o tray com a configuração e a contagem de quem espera você.
    pub(super) fn atualizar_tray(&mut self, _cx: &mut Context<Self>) {
        if !self.settings.tray_enabled {
            self.tray = None;
            self.tray_falhou = false;
            return;
        }
        if self.tray_falhou {
            return;
        }
        let contagem = core_state::atencao::itens(&self.state).len();
        if self.tray.is_none() {
            self.tray = iniciar(contagem);
        }
        let falhou = self.tray.as_mut().is_some_and(|tray| tray.falhou());
        if falhou {
            self.tray = None;
            self.tray_falhou = true;
            return;
        }
        if let Some(tray) = &mut self.tray {
            tray.atualizar(contagem);
        }
    }

    /// Recolhe cliques/menu do tray.
    pub(super) fn atender_tray(&mut self, cx: &mut Context<Self>) {
        let eventos = self
            .tray
            .as_ref()
            .map(TrayAtivo::eventos)
            .unwrap_or_default();
        for evento in eventos {
            match evento {
                EventoTray::Abrir => self.ativar_janela(cx),
                EventoTray::Atencao => {
                    self.abrir_atencao(cx);
                    self.ativar_janela(cx);
                }
                EventoTray::Sair => {
                    crate::log_info!("sair pelo tray");
                    cx.quit();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icone_argb_tem_tamanho_e_alpha() {
        let bytes = icone_argb(22);
        assert_eq!(bytes.len(), 22 * 22 * 4);
        // O centro é aceso; o canto é transparente.
        let centro = ((11 * 22) + 11) * 4;
        assert_eq!(bytes[centro], 255);
        assert_eq!(*bytes.last().expect("canto"), 0);
    }

    #[test]
    fn falha_de_conexao_marca_tray_indisponivel() {
        let (tx_estado, rx_estado) = std::sync::mpsc::channel();
        tx_estado
            .send(Err("sem barramento de sessão".to_owned()))
            .expect("envia erro");
        let (tx_contagem, _rx) = std::sync::mpsc::channel();
        let (_tx_eventos, rx_eventos) = std::sync::mpsc::channel();
        let mut tray = TrayAtivo {
            envio_contagem: tx_contagem,
            eventos: rx_eventos,
            ultima_contagem: 0,
            estado: rx_estado,
            conectado: false,
        };
        assert!(tray.falhou());
        assert!(!tray.falhou(), "erro já foi consumido");
    }
}
