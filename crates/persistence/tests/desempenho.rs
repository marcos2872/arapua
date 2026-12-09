//! Medição do `state.json`: serializar, gravar e ler.
//!
//! A gravação é debounced (300 ms, teto de 2 s) e roda na thread da UI quando vence, então o custo
//! dela aparece como engasgo de quadro. `#[ignore]`: rode com `make bench`. Referência em
//! `docs/desempenho.md`.

use std::path::PathBuf;
use std::time::Instant;

use core_state::{Layout, Pane, PaneId, Tab, TabId};
use persistence::{Estado, Gravado};

/// Worktrees no arquivo de referência.
const WORKTREES: usize = 20;
/// Abas por worktree no arquivo de referência.
const ABAS: usize = 8;
/// Repetições de cada medição.
const VEZES: usize = 50;

/// Um layout com `ABAS` abas num painel só.
fn layout_de_referencia() -> Layout {
    let mut painel = Pane {
        id: PaneId::from_raw(1),
        tabs: Vec::new(),
        selected: None,
    };
    for indice in 0..ABAS {
        painel.push(Tab::new(
            TabId::from_raw(indice as u64 + 1),
            format!("terminal {indice}"),
        ));
    }

    Layout::Pane(painel)
}

/// O que o app grava numa sessão cheia: 20 worktrees com 8 abas cada.
fn estado_de_referencia() -> Estado {
    let layout = layout_de_referencia();
    let mut estado = Estado::default();

    for indice in 0..WORKTREES {
        estado.worktrees.insert(
            PathBuf::from(format!("/tmp/projeto/worktree-{indice}")),
            Gravado {
                layout: layout.clone(),
                focused: Some(PaneId::from_raw(1)),
            },
        );
    }
    estado.selected_worktree = Some(PathBuf::from("/tmp/projeto/worktree-0"));
    estado
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn state_json_ida_e_volta() {
    let dir = tempfile::tempdir().expect("tmpdir");
    let caminho = dir.path().join("state.json");
    let estado = estado_de_referencia();

    // Aquece (página fria do disco não entra na média).
    estado.salvar_em(&caminho).expect("aquecer a gravação");
    let _ = Estado::carregar_de(&caminho);

    let inicio = Instant::now();
    for _ in 0..VEZES {
        estado.salvar_em(&caminho).expect("gravar");
    }
    let por_gravacao = inicio.elapsed().as_secs_f64() * 1000.0 / VEZES as f64;
    println!("DESEMPENHO persistence::salvar {por_gravacao:.3} ms ({WORKTREES} worktrees)");

    let inicio = Instant::now();
    for _ in 0..VEZES {
        let (lido, _, aviso) = Estado::carregar_de(&caminho);
        assert!(
            aviso.is_none(),
            "o arquivo que acabamos de gravar é legível"
        );
        assert_eq!(lido.worktrees.len(), WORKTREES);
    }
    let por_leitura = inicio.elapsed().as_secs_f64() * 1000.0 / VEZES as f64;
    println!("DESEMPENHO persistence::carregar {por_leitura:.3} ms ({WORKTREES} worktrees)");

    assert!(
        por_gravacao < 20.0 && por_leitura < 20.0,
        "canário: gravar {por_gravacao:.2} ms / ler {por_leitura:.2} ms (referência: <1 ms cada)"
    );
}
