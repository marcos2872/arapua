//! Tradução de tecla do app para evento do encoder do `ghostty-vt`.
//!
//! O encoder da crate conhece o protocolo inteiro (xterm, kitty, DECCKM, modifyOtherKeys, Alt com
//! prefixo ESC), então aqui só mapeamos nome de tecla + modificadores. Nada de tabela de bytes.

use ghostty_vt::key::{self, Key};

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

    /// Marca Alt (builder).
    pub fn with_alt(mut self) -> Self {
        self.alt = true;
        self
    }
}

/// Converte o chord no evento que o `Screen` codifica. `None` só quando a crate falha.
pub fn key_event(chord: &KeyChord) -> Option<key::Event> {
    let mut event = key::Event::new().ok()?;

    let mut mods = key::Mods::empty();
    mods.set(key::Mods::CTRL, chord.control);
    mods.set(key::Mods::SHIFT, chord.shift);
    mods.set(key::Mods::ALT, chord.alt);

    event
        .set_action(key::Action::Press)
        .set_key(key_of(&chord.key))
        .set_mods(mods);

    // Com Ctrl o encoder deriva o byte de controle da própria tecla (Ctrl+C → 0x03); com Alt o
    // texto vai junto e o encoder prefixa ESC (Alt+B → ESC b).
    if !chord.control
        && let Some(text) = typed_text(chord)
    {
        event.set_utf8(Some(text));
    }

    Some(event)
}

/// Caractere que a tecla produz, se produz algum.
fn typed_text(chord: &KeyChord) -> Option<String> {
    chord
        .key_char
        .clone()
        .or_else(|| (chord.key.chars().count() == 1).then(|| chord.key.clone()))
}

/// Nome de tecla do GPUI no `Key` do encoder.
fn key_of(name: &str) -> Key {
    match name {
        "enter" => Key::Enter,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "insert" => Key::Insert,
        "escape" => Key::Escape,
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        single => key_of_char(single),
    }
}

/// Teclas de um caractere só (letras, dígitos e pontuação).
fn key_of_char(name: &str) -> Key {
    let mut chars = name.chars();
    let (Some(first), None) = (chars.next(), chars.next()) else {
        return Key::Unidentified;
    };

    match first {
        'a'..='z' | 'A'..='Z' => key_of_letter(first.to_ascii_lowercase()),
        '0' => Key::Digit0,
        '1' => Key::Digit1,
        '2' => Key::Digit2,
        '3' => Key::Digit3,
        '4' => Key::Digit4,
        '5' => Key::Digit5,
        '6' => Key::Digit6,
        '7' => Key::Digit7,
        '8' => Key::Digit8,
        '9' => Key::Digit9,
        '`' => Key::Backquote,
        '\\' => Key::Backslash,
        '[' => Key::BracketLeft,
        ']' => Key::BracketRight,
        ',' => Key::Comma,
        '=' => Key::Equal,
        '-' => Key::Minus,
        '.' => Key::Period,
        '\'' => Key::Quote,
        ';' => Key::Semicolon,
        '/' => Key::Slash,
        ' ' => Key::Space,
        _ => Key::Unidentified,
    }
}

/// Letra de uma tecla A–Z do encoder (o inverso de [`key_of_letter`]).
#[must_use]
pub fn letter_of(key: Key) -> Option<char> {
    Some(match key {
        Key::A => 'a',
        Key::B => 'b',
        Key::C => 'c',
        Key::D => 'd',
        Key::E => 'e',
        Key::F => 'f',
        Key::G => 'g',
        Key::H => 'h',
        Key::I => 'i',
        Key::J => 'j',
        Key::K => 'k',
        Key::L => 'l',
        Key::M => 'm',
        Key::N => 'n',
        Key::O => 'o',
        Key::P => 'p',
        Key::Q => 'q',
        Key::R => 'r',
        Key::S => 's',
        Key::T => 't',
        Key::U => 'u',
        Key::V => 'v',
        Key::W => 'w',
        Key::X => 'x',
        Key::Y => 'y',
        Key::Z => 'z',
        _ => return None,
    })
}

/// A–Z do encoder (o enum não guarda o caractere, então a tabela é a própria enum).
fn key_of_letter(letter: char) -> Key {
    match letter {
        'a' => Key::A,
        'b' => Key::B,
        'c' => Key::C,
        'd' => Key::D,
        'e' => Key::E,
        'f' => Key::F,
        'g' => Key::G,
        'h' => Key::H,
        'i' => Key::I,
        'j' => Key::J,
        'k' => Key::K,
        'l' => Key::L,
        'm' => Key::M,
        'n' => Key::N,
        'o' => Key::O,
        'p' => Key::P,
        'q' => Key::Q,
        'r' => Key::R,
        's' => Key::S,
        't' => Key::T,
        'u' => Key::U,
        'v' => Key::V,
        'w' => Key::W,
        'x' => Key::X,
        'y' => Key::Y,
        _ => Key::Z,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letras_digitos_e_pontuacao_tem_tecla() {
        for name in ["a", "z", "0", "9", "`", "\\", "[", "]", ",", "=", "-"] {
            assert_ne!(key_of(name), Key::Unidentified, "tecla {name}");
        }
    }

    #[test]
    fn tecla_desconhecida_fica_sem_identificacao() {
        assert_eq!(key_of("f13"), Key::Unidentified);
        assert_eq!(key_of("abelha"), Key::Unidentified);
    }

    #[test]
    fn chord_com_acento_leva_o_texto() {
        let mut event = key_event(&KeyChord::new("a", Some("ã"))).expect("evento");
        assert_eq!(event.utf8(), Some("ã"));
    }

    #[test]
    fn ctrl_nao_leva_texto_cru() {
        let mut event = key_event(&KeyChord::new("c", Some("c")).with_control()).expect("evento");
        assert_eq!(event.utf8(), None);
    }
}
