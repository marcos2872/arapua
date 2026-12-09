//! Medição do `update` puro: os eventos do dia a dia e a troca de worktree.
//!
//! `update` roda na thread da UI a cada evento (título, `OSC 7`, foco, troca de worktree). Se ele
//! passar de alguns microssegundos, vira engasgo de digitação. `#[ignore]`: rode com `make bench`.
//! Referência em `docs/desempenho.md`.

use std::time::Instant;

use core_state::{Command, Event, RepoKind, State, WorktreeEntry, update};

/// Eventos do caminho de cada prompt (título e diretório).
const EVENTOS: usize = 100_000;
/// Worktrees do repositório de referência.
const WORKTREES: usize = 20;
/// Trocas de worktree na medição.
const TROCAS: usize = 5_000;

/// Estado com um repositório de `WORKTREES` worktrees e um terminal.
fn state_de_referencia() -> (State, core_state::TabId, Vec<core_state::WorktreeId>) {
    let mut state = State::new();
    let painel = state.layout.panes()[0].id;
    let aba = state.layout.panes()[0].selected.expect("aba inicial");

    let mut comandos = update(
        &mut state,
        Event::OpenRepository {
            path: "/tmp/projeto".into(),
            kind: RepoKind::Git,
        },
    );
    let repositorio = comandos
        .iter()
        .find_map(|comando| match comando {
            Command::LoadWorktrees { repository, .. } => Some(*repository),
            _ => None,
        })
        .expect("abrir repositório pede a lista de worktrees");
    comandos.clear();

    update(
        &mut state,
        Event::WorktreesLoaded {
            repository: repositorio,
            entries: (0..WORKTREES)
                .map(|indice| WorktreeEntry {
                    name: format!("worktree-{indice}"),
                    path: format!("/tmp/projeto/worktree-{indice}").into(),
                    branch: Some(format!("branch-{indice}")),
                    is_main: indice == 0,
                })
                .collect(),
        },
    );

    let worktrees = state
        .repositories
        .iter()
        .flat_map(|repositorio| repositorio.worktrees.iter())
        .map(|worktree| worktree.id)
        .collect();

    let _ = painel;
    (state, aba, worktrees)
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn update_do_caminho_de_prompt() {
    let (mut state, aba, _) = state_de_referencia();

    // Aquece (alocador, cache do `String` de caminho).
    for indice in 0..100 {
        let _ = update(
            &mut state,
            Event::SetTabTitle {
                tab: aba,
                title: format!("terminal {indice}"),
            },
        );
    }

    let inicio = Instant::now();
    for indice in 0..EVENTOS {
        let _ = update(
            &mut state,
            Event::DiretorioDaAba {
                tab: aba,
                caminho: format!("/tmp/projeto/src/modulo-{indice}"),
            },
        );
        let _ = update(
            &mut state,
            Event::SetTabTitle {
                tab: aba,
                title: format!("terminal {indice}"),
            },
        );
    }
    let por_evento = inicio.elapsed().as_secs_f64() * 1e6 / (EVENTOS * 2) as f64;
    println!("DESEMPENHO core-state::evento_de_prompt {por_evento:.3} us/evento");
    assert!(
        por_evento < 20.0,
        "canário: {por_evento:.2} us por evento (referência: <2 us)"
    );
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn update_troca_de_worktree() {
    let (mut state, _, worktrees) = state_de_referencia();
    assert!(worktrees.len() >= 2, "precisa de duas worktrees");

    let (primeira, segunda) = (worktrees[0], worktrees[1]);
    for _ in 0..10 {
        let _ = update(&mut state, Event::SelectWorktree(primeira));
    }

    let inicio = Instant::now();
    for indice in 0..TROCAS {
        let alvo = if indice % 2 == 0 { segunda } else { primeira };
        let _ = update(&mut state, Event::SelectWorktree(alvo));
    }
    let por_troca = inicio.elapsed().as_secs_f64() * 1e6 / TROCAS as f64;
    println!("DESEMPENHO core-state::troca_de_worktree {por_troca:.3} us/evento");
    assert!(
        por_troca < 100.0,
        "canário: {por_troca:.1} us por troca (referência: <10 us)"
    );
}
