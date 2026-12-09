//! Medição do caminho quente do terminal: parse do emulador e snapshot da grade.
//!
//! Isto não é teste de correção: são `#[ignore]`, e rodam com `make bench` (perfil `release` — em
//! `dev` o número não significa nada). Os tetos são **canário**: pegam regressão de ordem de
//! grandeza, não uma diferença de 10%. O número de referência está em `docs/desempenho.md`.

use std::time::{Duration, Instant};

use terminal::Screen;

/// Células de um quadro de referência (o mesmo do `make quadro`).
const COLUNAS: u16 = 200;
/// Linhas de um quadro de referência.
const LINHAS: u16 = 50;
/// Quadros por medição (o suficiente para o ruído sumir sem demorar).
const QUADROS: usize = 200;

/// Um quadro de TUI: moldura, cor por célula e texto — o pior caso do desenho.
fn quadro_de_tui() -> Vec<u8> {
    let mut saida = Vec::new();
    for linha in 0..LINHAS {
        for coluna in 0..COLUNAS {
            saida.extend_from_slice(
                format!("\x1b[38;5;{}m", 20 + (linha + coluna) % 200).as_bytes(),
            );
            let caractere = match coluna % 10 {
                0 => '│',
                5 => '─',
                9 => '┼',
                _ => char::from(b'a' + ((linha + coluna) % 26) as u8),
            };
            let mut texto = [0_u8; 4];
            saida.extend_from_slice(caractere.encode_utf8(&mut texto).as_bytes());
        }
        saida.extend_from_slice(b"\r\n");
    }
    saida
}

/// Imprime o número no formato que o `make bench` e o CI leem.
fn imprime(nome: &str, total: Duration, iteracoes: usize) {
    let por_iteracao = total.as_secs_f64() * 1000.0 / iteracoes as f64;
    println!("DESEMPENHO terminal::{nome} {por_iteracao:.3} ms/quadro");
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn feed_e_snapshot_de_quadro_cheio() {
    let quadros = quadro_de_tui();
    let mut screen = Screen::new(COLUNAS, LINHAS).expect("tela");

    // Aquece: primeira passada paga página fria e cache do decodificador.
    for _ in 0..10 {
        screen.feed(&quadros);
        let _ = screen.grid();
    }

    let inicio = Instant::now();
    for _ in 0..QUADROS {
        screen.feed(&quadros);
        let _ = screen.grid();
    }
    imprime("feed_e_snapshot", inicio.elapsed(), QUADROS);

    let por_quadro = inicio.elapsed().as_secs_f64() * 1000.0 / QUADROS as f64;
    assert!(
        por_quadro < 12.0,
        "canário: {por_quadro:.2} ms por quadro de {COLUNAS}x{LINHAS} (referência: ~1,3 ms)"
    );
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn feed_sem_snapshot() {
    let quadros = quadro_de_tui();
    let mut screen = Screen::new(COLUNAS, LINHAS).expect("tela");

    for _ in 0..10 {
        screen.feed(&quadros);
    }

    let inicio = Instant::now();
    for _ in 0..QUADROS {
        screen.feed(&quadros);
    }
    imprime("feed", inicio.elapsed(), QUADROS);

    let mb_por_s = (quadros.len() * QUADROS) as f64 / inicio.elapsed().as_secs_f64() / 1e6;
    println!("DESEMPENHO terminal::feed_taxa {mb_por_s:.0} MB/s");
    assert!(
        mb_por_s > 15.0,
        "canário: {mb_por_s:.0} MB/s de parse (referência: ~136 MB/s)"
    );
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn snapshot_sem_mudanca_e_barato() {
    let quadros = quadro_de_tui();
    let mut screen = Screen::new(COLUNAS, LINHAS).expect("tela");
    screen.feed(&quadros);
    let _ = screen.grid();

    // Sem `feed` entre os snapshots nada está sujo: é o quadro de pisca de cursor.
    let contagem = 10_000;
    let inicio = Instant::now();
    for _ in 0..contagem {
        let _ = screen.grid();
    }
    let por_snapshot = inicio.elapsed().as_secs_f64() * 1000.0 / contagem as f64;
    println!("DESEMPENHO terminal::snapshot_parado {por_snapshot:.4} ms/quadro");
    assert!(
        por_snapshot < 0.5,
        "canário: {por_snapshot:.3} ms por snapshot sem linha suja (referência: ~0,008 ms)"
    );
}
