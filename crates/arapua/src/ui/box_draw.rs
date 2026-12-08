//! Molduras e blocos do terminal desenhados pelo próprio app.
//!
//! Fonte monoespaçada desenha `─`/`│` menor que a célula (ou só com folga nas laterais), e numa TUI
//! isso vira moldura tracejada — o `line-height` da célula é maior que a altura do glifo. Aqui os
//! caracteres de moldura e bloco (`U+2500`–`U+259F`) saem do texto e viram retângulos na célula
//! inteira: a vertical emenda com a de baixo e a horizontal cobre a largura exata, como no Ghostty.
//!
//! O desenho é uma função pura (`molduras`/`sombra`), testável sem janela.

/// Retângulo em fração da célula: `(x, y, largura, altura)`.
pub type Ret = (f32, f32, f32, f32);

/// Lados de cada moldura de `U+2500` a `U+257F`: `(cima, baixo, esquerda, direita, tracejado)`.
///
/// Peso: `0` = sem traço, `1` = leve, `2` = pesado, `3` = duplo. A tabela é a mesma do Unicode
/// (`BOX DRAWINGS …`), com os quatro lados lidos do nome de cada caractere.
#[rustfmt::skip]
const LADOS: [(u8, u8, u8, u8, u8); 128] = [
    (0, 0, 1, 1, 0), // ─
    (0, 0, 2, 2, 0), // ━
    (1, 1, 0, 0, 0), // │
    (2, 2, 0, 0, 0), // ┃
    (0, 0, 1, 1, 1), // ┄
    (0, 0, 2, 2, 1), // ┅
    (1, 1, 0, 0, 1), // ┆
    (2, 2, 0, 0, 1), // ┇
    (0, 0, 1, 1, 1), // ┈
    (0, 0, 2, 2, 1), // ┉
    (1, 1, 0, 0, 1), // ┊
    (2, 2, 0, 0, 1), // ┋
    (0, 1, 0, 1, 0), // ┌
    (0, 1, 0, 1, 0), // ┍
    (0, 1, 0, 2, 0), // ┎
    (0, 2, 0, 2, 0), // ┏
    (0, 1, 1, 0, 0), // ┐
    (0, 1, 1, 0, 0), // ┑
    (0, 1, 2, 0, 0), // ┒
    (0, 2, 2, 0, 0), // ┓
    (1, 0, 0, 1, 0), // └
    (1, 0, 0, 1, 0), // ┕
    (1, 0, 0, 2, 0), // ┖
    (2, 0, 0, 2, 0), // ┗
    (1, 0, 1, 0, 0), // ┘
    (1, 0, 1, 0, 0), // ┙
    (1, 0, 2, 0, 0), // ┚
    (2, 0, 2, 0, 0), // ┛
    (1, 1, 0, 1, 0), // ├
    (1, 1, 0, 1, 0), // ┝
    (1, 2, 0, 2, 0), // ┞
    (2, 1, 0, 2, 0), // ┟
    (1, 1, 0, 2, 0), // ┠
    (1, 1, 0, 1, 0), // ┡
    (1, 1, 0, 1, 0), // ┢
    (2, 2, 0, 2, 0), // ┣
    (1, 1, 1, 0, 0), // ┤
    (1, 1, 1, 0, 0), // ┥
    (1, 2, 2, 0, 0), // ┦
    (2, 1, 2, 0, 0), // ┧
    (1, 1, 2, 0, 0), // ┨
    (1, 1, 1, 0, 0), // ┩
    (1, 1, 1, 0, 0), // ┪
    (2, 2, 2, 0, 0), // ┫
    (0, 1, 1, 1, 0), // ┬
    (0, 2, 1, 2, 0), // ┭
    (0, 2, 2, 1, 0), // ┮
    (0, 1, 1, 1, 0), // ┯
    (0, 1, 2, 2, 0), // ┰
    (0, 1, 1, 1, 0), // ┱
    (0, 1, 1, 1, 0), // ┲
    (0, 2, 2, 2, 0), // ┳
    (1, 0, 1, 1, 0), // ┴
    (2, 0, 1, 2, 0), // ┵
    (2, 0, 2, 1, 0), // ┶
    (1, 0, 1, 1, 0), // ┷
    (1, 0, 2, 2, 0), // ┸
    (1, 0, 1, 1, 0), // ┹
    (1, 0, 1, 1, 0), // ┺
    (2, 0, 2, 2, 0), // ┻
    (1, 1, 1, 1, 0), // ┼
    (2, 2, 1, 2, 0), // ┽
    (2, 2, 2, 1, 0), // ┾
    (1, 1, 1, 1, 0), // ┿
    (1, 2, 2, 2, 0), // ╀
    (2, 1, 2, 2, 0), // ╁
    (1, 1, 2, 2, 0), // ╂
    (1, 2, 1, 2, 0), // ╃
    (1, 2, 2, 1, 0), // ╄
    (2, 1, 1, 2, 0), // ╅
    (2, 1, 2, 1, 0), // ╆
    (1, 1, 1, 1, 0), // ╇
    (1, 1, 1, 1, 0), // ╈
    (1, 1, 1, 1, 0), // ╉
    (1, 1, 1, 1, 0), // ╊
    (2, 2, 2, 2, 0), // ╋
    (0, 0, 3, 3, 1), // ╌
    (0, 0, 3, 3, 1), // ╍
    (3, 3, 0, 0, 1), // ╎
    (3, 3, 0, 0, 1), // ╏
    (0, 0, 3, 3, 0), // ═
    (3, 3, 0, 0, 0), // ║
    (0, 1, 0, 1, 0), // ╒
    (0, 1, 0, 3, 0), // ╓
    (0, 3, 0, 3, 0), // ╔
    (0, 1, 1, 0, 0), // ╕
    (0, 1, 3, 0, 0), // ╖
    (0, 3, 3, 0, 0), // ╗
    (1, 0, 0, 1, 0), // ╘
    (1, 0, 0, 3, 0), // ╙
    (3, 0, 0, 3, 0), // ╚
    (1, 0, 1, 0, 0), // ╛
    (1, 0, 3, 0, 0), // ╜
    (3, 0, 3, 0, 0), // ╝
    (1, 1, 0, 1, 0), // ╞
    (1, 1, 0, 3, 0), // ╟
    (3, 3, 0, 3, 0), // ╠
    (1, 1, 1, 0, 0), // ╡
    (1, 1, 3, 0, 0), // ╢
    (3, 3, 3, 0, 0), // ╣
    (0, 1, 1, 1, 0), // ╤
    (0, 1, 3, 3, 0), // ╥
    (0, 3, 3, 3, 0), // ╦
    (1, 0, 1, 1, 0), // ╧
    (1, 0, 3, 3, 0), // ╨
    (3, 0, 3, 3, 0), // ╩
    (1, 1, 1, 1, 0), // ╪
    (1, 1, 3, 3, 0), // ╫
    (3, 3, 3, 3, 0), // ╬
    (0, 1, 0, 1, 0), // ╭
    (0, 1, 1, 0, 0), // ╮
    (1, 0, 1, 0, 0), // ╯
    (1, 0, 0, 1, 0), // ╰
    (0, 0, 0, 0, 0), // ╱ (diagonal: a fonte desenha)
    (0, 0, 0, 0, 0), // ╲ (diagonal: a fonte desenha)
    (0, 0, 0, 0, 0), // ╳ (diagonal: a fonte desenha)
    (0, 0, 1, 0, 0), // ╴
    (1, 0, 0, 0, 0), // ╵
    (0, 0, 0, 1, 0), // ╶
    (0, 1, 0, 0, 0), // ╷
    (0, 0, 2, 0, 0), // ╸
    (2, 0, 0, 0, 0), // ╹
    (0, 0, 0, 2, 0), // ╺
    (0, 2, 0, 0, 0), // ╻
    (0, 0, 1, 2, 0), // ╼
    (1, 2, 0, 0, 0), // ╽
    (0, 0, 2, 1, 0), // ╾
    (2, 1, 0, 0, 0), // ╿
];

/// Espessura do traço pesado, em múltiplos do leve (é o que os tipos usam em `━` e `┃`).
const PESADO: f32 = 2.5;

/// Traços que desenham `c`, em fração da célula. `None` = deixa a fonte desenhar.
///
/// `tx`/`ty` são a espessura do traço leve em fração da largura/altura da célula: passar
/// `traco / largura` e `traco / altura` deixa o traço com a mesma espessura em pixels nos dois
/// eixos.
#[must_use]
#[allow(
    clippy::needless_pass_by_ref_mut,
    reason = "o buffer é do chamador: é ele que evita o `Vec` por célula"
)]
pub fn molduras(c: char, tx: f32, ty: f32, saida: &mut Vec<Ret>) -> bool {
    if bloco(c, saida) {
        return true;
    }

    let Some(&(cima, baixo, esquerda, direita, tracejado)) =
        LADOS.get((c as usize).wrapping_sub(0x2500))
    else {
        return false;
    };

    if cima | baixo | esquerda | direita == 0 {
        return false;
    }

    let cortado = tracejado != 0;
    for (horizontal, peso, positivo) in [
        (false, cima, false),
        (false, baixo, true),
        (true, esquerda, false),
        (true, direita, true),
    ] {
        lado(saida, horizontal, peso, positivo, cortado, tx, ty);
    }

    true
}

/// Opacidade dos blocos de sombreado (`░▒▓`), que são a célula inteira com alfa.
#[must_use]
pub fn sombra(c: char) -> Option<f32> {
    match c {
        '░' => Some(0.25),
        '▒' => Some(0.5),
        '▓' => Some(0.75),
        _ => None,
    }
}

/// Traço de um lado da moldura: espessura do lado e o quanto ele entra no centro da célula.
fn lado(
    saida: &mut Vec<Ret>,
    horizontal: bool,
    peso: u8,
    positivo: bool,
    tracejado: bool,
    tx: f32,
    ty: f32,
) {
    // `esp` corre no eixo transversal ao traço; `t` no eixo do próprio traço (a emenda do centro).
    let (esp, t) = if horizontal { (ty, tx) } else { (tx, ty) };

    // (deslocamento no eixo transversal, espessura relativa): duplo são dois traços lado a lado.
    let faixas: &[(f32, f32)] = match peso {
        1 => &[(0.0, 1.0)],
        2 => &[(0.0, PESADO)],
        3 => &[(-1.0, 1.0), (1.0, 1.0)],
        _ => return,
    };

    // Do centro para fora, com meia espessura de sobreposição — é o que fecha o canto.
    let (inicio, fim) = if positivo {
        (0.5 - t / 2.0, 1.0)
    } else {
        (0.0, 0.5 + t / 2.0)
    };

    for &(faixa, fator) in faixas {
        let grossura = esp * fator;
        let posicao = 0.5 + faixa * esp - grossura / 2.0;
        let traco = if horizontal {
            (inicio, posicao, fim - inicio, grossura)
        } else {
            (posicao, inicio, grossura, fim - inicio)
        };
        if tracejado {
            riscos(saida, traco);
        } else {
            saida.push(traco);
        }
    }
}

/// Corta um traço no padrão do tracejado (`┄┅┆┇┈┉┊┋`): três riscos por célula, medidos na célula
/// inteira — assim dois meios-traços (esquerda + direita) não viram seis riscos.
fn riscos(saida: &mut Vec<Ret>, (x, y, w, h): Ret) {
    const RISCOS: [(f32, f32); 3] = [
        (0.0, 1.0 / 6.0),
        (2.0 / 6.0, 3.0 / 6.0),
        (4.0 / 6.0, 5.0 / 6.0),
    ];

    let horizontal = w >= h;
    for (de, ate) in RISCOS {
        if horizontal {
            let inicio = x.max(de);
            let fim = (x + w).min(ate);
            if fim > inicio {
                saida.push((inicio, y, fim - inicio, h));
            }
        } else {
            let inicio = y.max(de);
            let fim = (y + h).min(ate);
            if fim > inicio {
                saida.push((x, inicio, w, fim - inicio));
            }
        }
    }
}

/// Blocos (`U+2580`–`U+259F`, menos os sombreados): retângulos de fração da célula.
fn bloco(c: char, saida: &mut Vec<Ret>) -> bool {
    /// A partir daqui a lista tem mais de um retângulo.
    const QUADRANTE: f32 = 0.5;

    let rets: &[Ret] = match c {
        '▀' => &[(0.0, 0.0, 1.0, QUADRANTE)],
        '▁' => &[(0.0, 0.875, 1.0, 0.125)],
        '▂' => &[(0.0, 0.75, 1.0, 0.25)],
        '▃' => &[(0.0, 0.625, 1.0, 0.375)],
        '▄' => &[(0.0, QUADRANTE, 1.0, QUADRANTE)],
        '▅' => &[(0.0, 0.375, 1.0, 0.625)],
        '▆' => &[(0.0, 0.25, 1.0, 0.75)],
        '▇' => &[(0.0, 0.125, 1.0, 0.875)],
        '█' => &[(0.0, 0.0, 1.0, 1.0)],
        '▉' => &[(0.0, 0.0, 0.875, 1.0)],
        '▊' => &[(0.0, 0.0, 0.75, 1.0)],
        '▋' => &[(0.0, 0.0, 0.625, 1.0)],
        '▌' => &[(0.0, 0.0, QUADRANTE, 1.0)],
        '▍' => &[(0.0, 0.0, 0.375, 1.0)],
        '▎' => &[(0.0, 0.0, 0.25, 1.0)],
        '▏' => &[(0.0, 0.0, 0.125, 1.0)],
        '▐' => &[(QUADRANTE, 0.0, QUADRANTE, 1.0)],
        '▔' => &[(0.0, 0.0, 1.0, 0.125)],
        '▕' => &[(0.875, 0.0, 0.125, 1.0)],
        '▖' => &[(0.0, QUADRANTE, QUADRANTE, QUADRANTE)],
        '▗' => &[(QUADRANTE, QUADRANTE, QUADRANTE, QUADRANTE)],
        '▘' => &[(0.0, 0.0, QUADRANTE, QUADRANTE)],
        '▝' => &[(QUADRANTE, 0.0, QUADRANTE, QUADRANTE)],
        '▚' => &[
            (0.0, 0.0, QUADRANTE, QUADRANTE),
            (QUADRANTE, QUADRANTE, QUADRANTE, QUADRANTE),
        ],
        '▞' => &[
            (QUADRANTE, 0.0, QUADRANTE, QUADRANTE),
            (0.0, QUADRANTE, QUADRANTE, QUADRANTE),
        ],
        '▙' => &[
            (0.0, 0.0, QUADRANTE, 1.0),
            (QUADRANTE, QUADRANTE, QUADRANTE, QUADRANTE),
        ],
        '▛' => &[
            (0.0, 0.0, 1.0, QUADRANTE),
            (0.0, QUADRANTE, QUADRANTE, QUADRANTE),
        ],
        '▜' => &[
            (0.0, 0.0, 1.0, QUADRANTE),
            (QUADRANTE, QUADRANTE, QUADRANTE, QUADRANTE),
        ],
        '▟' => &[
            (0.0, QUADRANTE, 1.0, QUADRANTE),
            (QUADRANTE, 0.0, QUADRANTE, QUADRANTE),
        ],
        _ => return false,
    };

    saida.extend_from_slice(rets);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Espessura de traço usada nos testes: 1 px numa célula de 8 × 16.
    const TX: f32 = 1.0 / 8.0;
    const TY: f32 = 1.0 / 16.0;

    fn molduras_de(c: char) -> Vec<Ret> {
        let mut saida = Vec::new();
        assert!(
            molduras(c, TX, TY, &mut saida),
            "o caractere devia virar traço"
        );
        saida
    }

    /// O caractere é desenhado pelo app?
    fn e_moldura(c: char) -> bool {
        molduras(c, TX, TY, &mut Vec::new())
    }

    /// Um retângulo cobre `x` (ou `y`)? Usa o meio do eixo como sonda.
    fn cobre(rets: &[Ret], horizontal: bool, alvo: f32, sonda: f32) -> bool {
        rets.iter().any(|&(x, y, w, h)| {
            if horizontal {
                x <= alvo && alvo <= x + w && y <= sonda && sonda <= y + h
            } else {
                y <= alvo && alvo <= y + h && x <= sonda && sonda <= x + w
            }
        })
    }

    #[test]
    fn horizontal_atravessa_a_celula_inteira() {
        let rets = molduras_de('─');
        assert!(cobre(&rets, true, 0.0, 0.5), "falta a borda esquerda");
        assert!(cobre(&rets, true, 0.5, 0.5), "falta o meio");
        assert!(cobre(&rets, true, 1.0, 0.5), "falta a borda direita");
    }

    #[test]
    fn vertical_atravessa_a_altura_inteira() {
        // É o defeito que deixava a moldura tracejada: o glifo não chegava às bordas da célula.
        let rets = molduras_de('│');
        assert!(cobre(&rets, false, 0.0, 0.5), "falta a borda de cima");
        assert!(cobre(&rets, false, 0.5, 0.5), "falta o meio");
        assert!(cobre(&rets, false, 1.0, 0.5), "falta a borda de baixo");
    }

    #[test]
    fn canto_toca_as_duas_bordas_do_lado_que_abre() {
        let rets = molduras_de('┌');
        assert!(cobre(&rets, true, 1.0, 0.5), "┌ devia ir até a direita");
        assert!(cobre(&rets, false, 1.0, 0.5), "┌ devia ir até embaixo");
        assert!(!cobre(&rets, true, 0.0, 0.5), "┌ não tem lado esquerdo");
        assert!(!cobre(&rets, false, 0.0, 0.5), "┌ não tem lado de cima");
    }

    #[test]
    fn cruz_abre_nos_quatro_lados() {
        assert_eq!(molduras_de('┼').len(), 4);
    }

    #[test]
    fn pesado_e_mais_grosso_que_leve() {
        let grosso = |c| molduras_de(c).iter().map(|r| r.3).fold(0.0_f32, f32::max);
        assert!(grosso('━') > grosso('─'));
    }

    #[test]
    fn duplo_sao_dois_tracos_paralelos() {
        // Cada lado entra no centro, então são dois traços por lado — mas só duas alturas.
        let alturas: std::collections::BTreeSet<i32> = molduras_de('═')
            .iter()
            .map(|r| (r.1 * 1000.0) as i32)
            .collect();
        let larguras: std::collections::BTreeSet<i32> = molduras_de('║')
            .iter()
            .map(|r| (r.0 * 1000.0) as i32)
            .collect();
        assert_eq!(alturas.len(), 2, "═ são duas linhas");
        assert_eq!(larguras.len(), 2, "║ são duas colunas");
    }

    #[test]
    fn tracejado_deixa_fresta() {
        let rets = molduras_de('┄');
        assert!(cobre(&rets, true, 0.0, 0.5), "o risco começa na borda");
        assert!(!cobre(&rets, true, 0.25, 0.5), "0,25 é fresta, não risco");
        assert!(!cobre(&rets, true, 0.6, 0.5), "0,6 é fresta, não risco");

        let em_pe = molduras_de('┊');
        assert!(cobre(&em_pe, false, 0.0, 0.5), "o risco começa no topo");
        assert!(!cobre(&em_pe, false, 0.25, 0.5), "0,25 é fresta, não risco");
    }

    #[test]
    fn bloco_preenche_a_celula() {
        assert_eq!(molduras_de('█'), vec![(0.0, 0.0, 1.0, 1.0)]);
        assert_eq!(molduras_de('▌'), vec![(0.0, 0.0, 0.5, 1.0)]);
        assert_eq!(molduras_de('▀'), vec![(0.0, 0.0, 1.0, 0.5)]);
    }

    #[test]
    fn sombreado_e_alfa_e_nao_traco() {
        assert_eq!(sombra('░'), Some(0.25));
        assert_eq!(sombra('▒'), Some(0.5));
        assert_eq!(sombra('▓'), Some(0.75));
        assert!(!e_moldura('▒'), "▒ é preenchimento, não traço");
    }

    #[test]
    fn o_que_nao_e_moldura_fica_para_a_fonte() {
        assert!(!e_moldura('a'));
        assert!(!e_moldura('╱'), "diagonal fica na fonte");
        assert!(!e_moldura('🦀'));
    }
}
