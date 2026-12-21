//! Componentes de interface.
//!
//! Regra: cada componente é uma função que devolve elemento (ou uma struct com `render`) e **não
//! guarda regra de negócio**. Estado e eventos vêm de fora — do `Root` (`crate::app`) hoje, do
//! store quando ele existir.

/// Id estável (FNV-1a) de um texto dinâmico sob uma família fixa, sem `format!` por quadro.
#[must_use]
pub fn id_de(familia: &'static str, texto: &str) -> gpui::ElementId {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in texto.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    gpui::ElementId::NamedInteger(gpui::SharedString::new_static(familia), hash)
}

pub mod about;
pub mod agent_badge;
pub mod attention;
pub mod box_draw;
pub mod broadcast;
pub mod checkpoints;
pub mod dialog;
pub mod divider;
pub mod icon;
pub mod inspector;
pub mod kit;
pub mod menu;
pub mod notifications;
pub mod palette;
pub mod review;
pub mod run_button;
pub mod script_dialog;
pub mod script_manager;
pub mod settings;
pub mod sidebar;
pub mod status_bar;
pub mod tab;
pub mod tab_strip;
pub mod terminal_images;
pub mod terminal_view;
pub mod title_bar;
pub mod tooltip;
