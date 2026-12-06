//! arapua — centro de comando de agentes de código em terminal persistente.
//!
//! Este binário só faz o boot: monta a aplicação GPUI com os assets do app, abre a janela
//! principal e entrega o controle para a view raiz (`app::Root`). Regra de arquitetura herdada de
//! `specs/001-arapua/01-conceitos-e-arquitetura.md` §6: nenhum I/O aqui.

mod about;
mod actions;
mod app;
mod assets;
mod keymap;
mod log;
mod settings;
mod theme;
mod ui;

fn main() {
    gpui::Application::new()
        .with_assets(app::assets())
        .run(app::open);
}
