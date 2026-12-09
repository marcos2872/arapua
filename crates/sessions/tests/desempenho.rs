//! Medição da varredura de OSC do stream da sessão.
//!
//! O app passa **todos** os bytes da PTY por dois parsers: o emulador (`ghostty-vt`) e este
//! scanner, que extrai sino, `OSC 9`, `3008`, `7501` e `133`. Isto mede quanto custa a segunda
//! passada. `#[ignore]`: roda com `make bench` (release). Referência em `docs/desempenho.md`.

use std::time::Instant;

use sessions::osc::Scanner;

/// Chunk de referência: um quadro de TUI de 200×50 com cor por célula (~90 KB).
fn chunk() -> Vec<u8> {
    let mut saida = Vec::new();
    for linha in 0..50 {
        for coluna in 0..200 {
            saida.extend_from_slice(
                format!("\x1b[38;5;{}m", 20 + (linha + coluna) % 200).as_bytes(),
            );
            saida.push(b'a' + ((linha + coluna) % 26) as u8);
        }
        // Uma notificação de verdade no meio, para o scanner ter trabalho de sequência.
        if linha == 10 {
            saida.extend_from_slice(b"\x1b]9;acabou o build\x07");
        }
        saida.extend_from_slice(b"\r\n");
    }
    saida
}

#[test]
#[ignore = "medição: rode com `make bench`"]
fn scanner_de_osc() {
    const CHUNKS: usize = 200;
    let chunk = chunk();
    let mut scanner = Scanner::new();

    for _ in 0..10 {
        let _ = scanner.alimentar(&chunk);
    }

    let inicio = Instant::now();
    let mut eventos = 0;
    for _ in 0..CHUNKS {
        eventos += scanner.alimentar(&chunk).len();
    }
    let total = inicio.elapsed();

    let mb_por_s = (chunk.len() * CHUNKS) as f64 / total.as_secs_f64() / 1e6;
    println!("DESEMPENHO sessions::scanner {mb_por_s:.0} MB/s ({eventos} eventos)");
    assert!(
        mb_por_s > 20.0,
        "canário: {mb_por_s:.0} MB/s de varredura (referência: ~851 MB/s)"
    );
}
