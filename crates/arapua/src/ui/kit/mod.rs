//! Kit de componentes reutilizáveis (`specs/001-arapua/componentizacao-ui.md`).
//!
//! Regra: cada componente recebe dados prontos e devolve elemento; nada aqui lê `State`, guarda
//! regra de negócio ou abre processo. Cor vem de [`Palette`](crate::theme::Palette), medida de
//! [`theme`](crate::theme) — `px` solto num componente do kit é bug.

pub mod button;
pub mod chip;
pub mod field;
pub mod gallery;
pub mod icon_button;
pub mod list;
pub mod modal;
pub mod section;
pub mod segmented;
pub mod spinner;
pub mod stepper;
