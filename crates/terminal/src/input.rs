//! Tradução de tecla para bytes do shell.
//!
//! Puro de propósito: recebe um `KeyChord` (o mínimo que o teclado informa) e devolve a sequência
//! que o shell espera. O encoder completo do `libghostty-vt` ainda não é usado; quando for, esta é
//! a única função a trocar.

/// Uma tecla com os modificadores que importam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyChord {
    /// Tecla física (ex.: `"a"`, `"enter"`, `"up"`).
    pub key: String,
    /// Caractere digitável, quando existe (layout com acento, por exemplo).
    pub key_char: Option<String>,
    /// Ctrl.
    pub control: bool,
    /// Shift.
    pub shift: bool,
    /// Alt.
    pub alt: bool,
}

impl KeyChord {
    /// Atalho simples para os testes e para o app.
    pub fn new(key: &str, key_char: Option<&str>) -> Self {
        Self {
            key: key.to_owned(),
            key_char: key_char.map(str::to_owned),
            control: false,
            shift: false,
            alt: false,
        }
    }

    /// Marca Ctrl (builder).
    pub fn with_control(mut self) -> Self {
        self.control = true;
        self
    }

    /// Marca Shift (builder).
    pub fn with_shift(mut self) -> Self {
        self.shift = true;
        self
    }
}

/// Combos que são atalhos do app e não podem vazar para o shell.
const APP_SHORTCUTS: [&str; 4] = ["t", "w", "d", "tab"];

/// Converte o chord na sequência de bytes do shell, ou `None` se não há o que enviar.
pub fn key_to_bytes(chord: &KeyChord) -> Option<Vec<u8>> {
    if chord.control && APP_SHORTCUTS.contains(&chord.key.as_str()) {
        return None;
    }

    let sequence: Option<Vec<u8>> = match chord.key.as_str() {
        "enter" => Some(b"\r".to_vec()),
        "tab" => Some(b"\t".to_vec()),
        "backspace" => Some(b"\x7f".to_vec()),
        "escape" => Some(b"\x1b".to_vec()),
        "up" => Some(b"\x1b[A".to_vec()),
        "down" => Some(b"\x1b[B".to_vec()),
        "right" => Some(b"\x1b[C".to_vec()),
        "left" => Some(b"\x1b[D".to_vec()),
        "home" => Some(b"\x1b[H".to_vec()),
        "end" => Some(b"\x1b[F".to_vec()),
        "delete" => Some(b"\x1b[3~".to_vec()),
        _ => None,
    };

    if sequence.is_some() {
        return sequence;
    }

    let text = chord.key_char.clone().or_else(|| {
        let key = chord.key.as_str();
        (key.chars().count() == 1).then(|| key.to_owned())
    })?;

    if chord.control {
        let byte = text.as_bytes().first().copied()?;
        if byte.is_ascii_alphabetic() {
            return Some(vec![byte.to_ascii_lowercase() & 0x1f]);
        }
        return None;
    }

    Some(text.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sem_controle(key: &str) -> Option<Vec<u8>> {
        key_to_bytes(&KeyChord::new(key, None))
    }

    #[test]
    fn teclas_de_controle_viram_sequencia() {
        assert_eq!(sem_controle("enter"), Some(b"\r".to_vec()));
        assert_eq!(sem_controle("tab"), Some(b"\t".to_vec()));
        assert_eq!(sem_controle("backspace"), Some(b"\x7f".to_vec()));
        assert_eq!(sem_controle("escape"), Some(b"\x1b".to_vec()));
    }

    #[test]
    fn setas_e_navegacao_viram_csi() {
        assert_eq!(sem_controle("up"), Some(b"\x1b[A".to_vec()));
        assert_eq!(sem_controle("down"), Some(b"\x1b[B".to_vec()));
        assert_eq!(sem_controle("right"), Some(b"\x1b[C".to_vec()));
        assert_eq!(sem_controle("left"), Some(b"\x1b[D".to_vec()));
        assert_eq!(sem_controle("home"), Some(b"\x1b[H".to_vec()));
        assert_eq!(sem_controle("end"), Some(b"\x1b[F".to_vec()));
        assert_eq!(sem_controle("delete"), Some(b"\x1b[3~".to_vec()));
    }

    #[test]
    fn caractere_digitado_vai_como_utf8() {
        assert_eq!(
            key_to_bytes(&KeyChord::new("a", Some("a"))),
            Some(b"a".to_vec())
        );
        assert_eq!(
            key_to_bytes(&KeyChord::new("a", Some("ã"))),
            Some("ã".as_bytes().to_vec())
        );
    }

    #[test]
    fn ctrl_letra_vira_byte_de_controle() {
        assert_eq!(
            key_to_bytes(&KeyChord::new("c", Some("c")).with_control()),
            Some(vec![0x03])
        );
        assert_eq!(
            key_to_bytes(&KeyChord::new("C", Some("C")).with_control()),
            Some(vec![0x03])
        );
    }

    #[test]
    fn atalhos_do_app_nao_vazam_para_o_shell() {
        for key in APP_SHORTCUTS {
            assert_eq!(
                key_to_bytes(&KeyChord::new(key, Some(key)).with_control()),
                None
            );
        }
    }

    #[test]
    fn ctrl_com_simbolo_e_ignorado() {
        assert_eq!(
            key_to_bytes(&KeyChord::new("=", Some("=")).with_control()),
            None
        );
    }

    #[test]
    fn tecla_desconhecida_e_no_op() {
        assert_eq!(key_to_bytes(&KeyChord::new("f13", None)), None);
    }

    #[test]
    fn shift_nao_muda_o_texto_digitado() {
        assert_eq!(
            key_to_bytes(&KeyChord::new("a", Some("A")).with_shift()),
            Some(b"A".to_vec())
        );
    }
}
