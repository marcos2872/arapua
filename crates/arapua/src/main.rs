//! arapua — centro de comando de agentes de código em terminal persistente.
//!
//! Este binário faz o boot: monta a aplicação GPUI com os assets do app, abre a janela principal
//! e entrega o controle para a view raiz (`app::Root`). Regra de arquitetura herdada de
//! `specs/001-arapua/01-conceitos-e-arquitetura.md` §6: nenhum I/O aqui.
//!
//! O mesmo binário é o CLI (`arapua tab new …`): o primeiro argumento decide o modo
//! (`specs/001-arapua/fase-5-plano.md` §4.2).

mod about;
mod actions;
mod agente;
mod app;
mod assets;
mod github;
mod keymap;
mod log;
mod mcp;
mod settings;
mod theme;
mod ui;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Instalador dos agentes: mexe em arquivo de terceiro, não fala com o socket nem abre janela.
    if args.first().map(String::as_str) == Some("agents") {
        std::process::exit(agente::cli(&args[1..]));
    }

    // Servidor MCP local por stdio: fino, fala pelo CLI/socket existente.
    if args.first().map(String::as_str) == Some("mcp") {
        std::process::exit(mcp::servir());
    }

    // Um binário só: subcomando ou URL é o CLI (não toca no GPUI); sem argumento, a janela.
    if control::cli::e_comando(&args) {
        match control::cli::executar(&args) {
            control::cli::Saida::Codigo(codigo) => std::process::exit(codigo),
            control::cli::Saida::AbrirApp { url } => {
                app::abrir_janela(url);
                std::process::exit(0);
            }
        }
    }

    // Uma janela por usuário: duas dividem o `state.json` (last-writer-wins) e as sessões
    // `app-*` (o `reap` de uma mataria as sessões da outra). A segunda entrega o pedido e sai.
    let instancia = control::socket::travar_instancia();
    if let control::socket::Instancia::Outra(_) = &instancia {
        match std::env::var("ARAPUA_DEEPLINK") {
            Ok(url) => {
                if let control::cli::Saida::Codigo(codigo) = control::cli::executar(&[url])
                    && codigo != 0
                {
                    eprintln!("arapua: não deu para entregar o link à janela aberta");
                }
            }
            Err(_) => {
                if !control::cli::trazer_instancia_viva() {
                    eprintln!("arapua: a janela aberta não respondeu");
                }
            }
        }
        std::process::exit(0);
    }

    gpui::Application::new()
        .with_assets(app::assets())
        .run(app::open);
}
