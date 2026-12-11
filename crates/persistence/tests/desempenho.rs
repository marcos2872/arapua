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

/// Referência de escrita desta máquina: uma escrita atômica pequena com os mesmos dois `sync_all`
/// do `state.json` (arquivo e diretório).
///
/// O `fsync` é do disco, não do nosso código: no runner do CI ele custa 10–40 ms e um teto
/// absoluto mediria o vizinho de hypervisor em vez de regressão. O canário da gravação é relativo a
/// esta referência; como em tmpfs o `fsync` é de graça, o teto tem piso.
fn referencia_de_escrita(dir: &std::path::Path) -> f64 {
    use std::io::Write;

    let caminho = dir.join("referencia.json");
    let temporario = dir.join(".referencia.json.tmp");
    let mut escrever = || {
        let mut arquivo = std::fs::File::create(&temporario).expect("criar temporário");
        arquivo
            .write_all(b"{\"schemaVersion\":2}")
            .expect("escrever");
        arquivo.sync_all().expect("sync do arquivo");
        drop(arquivo);
        std::fs::rename(&temporario, &caminho).expect("rename");
        if let Ok(diretorio) = std::fs::File::open(dir) {
            let _ = diretorio.sync_all();
        }
    };

    escrever(); // aquece

    let inicio = Instant::now();
    for _ in 0..VEZES {
        escrever();
    }
    inicio.elapsed().as_secs_f64() * 1000.0 / VEZES as f64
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

    let referencia = referencia_de_escrita(dir.path());
    println!("DESEMPENHO persistence::referencia {referencia:.3} ms (escrita atômica pequena)");

    // A leitura vem do page cache (teto absoluto basta); a gravação tem o `fsync` da máquina
    // dentro, então o teto é relativo à referência — com piso para o disco que não paga `fsync`.
    let teto_gravacao = (20.0 * referencia).max(1.0);
    assert!(
        por_gravacao < teto_gravacao && por_leitura < 20.0,
        "canário: gravar {por_gravacao:.2} ms (teto {teto_gravacao:.2}) / ler {por_leitura:.2} ms \
         (referência de escrita: {referencia:.3} ms)"
    );
}
