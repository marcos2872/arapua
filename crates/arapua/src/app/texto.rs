//! Edição de um campo de texto de uma linha: cursor em byte, inserir, apagar e navegar.
//!
//! O app não tem `InputElement`: os campos são `String` + teclado (`AGENTS.md`). Estas funções são
//! puras para o `Root` só cuidar de escolher o campo e dos redraws.

/// Divide o texto no cursor, garantindo limite de caractere (nunca corta acento no meio).
#[must_use]
pub fn dividir(texto: &str, cursor: usize) -> (&str, &str) {
    let mut cursor = cursor.min(texto.len());
    while !texto.is_char_boundary(cursor) {
        cursor -= 1;
    }

    texto.split_at(cursor)
}

/// Anda um caractere para a esquerda.
pub fn recuar(texto: &str, cursor: &mut usize) {
    let (antes, _) = dividir(texto, *cursor);
    if let Some((indice, _)) = antes.char_indices().next_back() {
        *cursor = indice;
    }
}

/// Anda um caractere para a direita.
pub fn avancar(texto: &str, cursor: &mut usize) {
    let (_, depois) = dividir(texto, *cursor);
    if let Some(caractere) = depois.chars().next() {
        *cursor += caractere.len_utf8();
    }
}

/// Insere no cursor e deixa o cursor depois do que entrou.
pub fn inserir(texto: &mut String, cursor: &mut usize, novo: &str) {
    let (antes, depois) = dividir(texto, *cursor);
    let mut resultado = String::with_capacity(texto.len() + novo.len());
    resultado.push_str(antes);
    resultado.push_str(novo);
    resultado.push_str(depois);
    *cursor = antes.len() + novo.len();
    *texto = resultado;
}

/// Apaga o caractere antes do cursor (backspace).
pub fn apagar(texto: &mut String, cursor: &mut usize) {
    let (antes, depois) = dividir(texto, *cursor);
    let Some((indice, _)) = antes.char_indices().next_back() else {
        return;
    };

    let mut resultado = String::with_capacity(texto.len());
    resultado.push_str(&antes[..indice]);
    resultado.push_str(depois);
    *cursor = indice;
    *texto = resultado;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_anda_por_caractere_nao_por_byte() {
        let texto = "ação";
        let mut cursor = texto.len();

        // "ação": a(1) ç(2, dois bytes) ã(2) o(1) = 6 bytes.
        recuar(texto, &mut cursor);
        assert_eq!(cursor, 5, "antes do `o`");
        recuar(texto, &mut cursor);
        assert_eq!(cursor, 3, "antes do `ã`, que tem dois bytes");
        recuar(texto, &mut cursor);
        assert_eq!(cursor, 1, "antes do `ç`");
        recuar(texto, &mut cursor);
        assert_eq!(cursor, 0);
        recuar(texto, &mut cursor);
        assert_eq!(cursor, 0, "no começo não anda");

        avancar(texto, &mut cursor);
        assert_eq!(cursor, 1);
        avancar(texto, &mut cursor);
        assert_eq!(cursor, 3);
        avancar(texto, &mut cursor);
        assert_eq!(cursor, 5);
        avancar(texto, &mut cursor);
        assert_eq!(cursor, texto.len(), "no fim não passa");
    }

    #[test]
    fn inserir_no_meio_e_apagar_antes_do_cursor() {
        let mut texto = "cargo test".to_owned();
        let mut cursor = "cargo ".len();

        inserir(&mut texto, &mut cursor, "build && ");
        assert_eq!(texto, "cargo build && test");
        assert_eq!(cursor, "cargo build && ".len());

        apagar(&mut texto, &mut cursor);
        assert_eq!(texto, "cargo build &&test");
        assert_eq!(cursor, "cargo build &&".len());

        cursor = 0;
        apagar(&mut texto, &mut cursor);
        assert_eq!(texto, "cargo build &&test", "nada antes do cursor");
    }

    #[test]
    fn cursor_fora_do_texto_e_grampeado() {
        let mut texto = "aç".to_owned();
        let mut cursor = 999;

        inserir(&mut texto, &mut cursor, "!");
        assert_eq!(texto, "aç!");

        let mut cursor = 2; // meio do ç: recua para o limite antes dele e anda um caractere
        recuar(&texto, &mut cursor);
        assert_eq!(cursor, 0);
    }
}
