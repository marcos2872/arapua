//! arapua — centro de comando de agentes de código em terminal persistente.
//!
//! Este binário só faz o boot: monta a aplicação GPUI, abre a janela principal e entrega o
//! controle para a view raiz (`app::Root`). Regra de arquitetura herdada de
//! `specs/001-arapua/01-conceitos-e-arquitetura.md` §6: nenhum I/O aqui.

mod app;
mod theme;

fn main() {
    gpui::Application::new().run(app::open);
}
