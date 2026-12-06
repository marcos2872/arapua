//! Enquadramento do socket de sessão do `zmx`.
//!
//! Cabeçalho de 8 bytes: `tag: u8`, `protocol_version: u8`, `reservado: u16`, `len: u32` little
//! endian, seguido do payload. Chunks chegam partidos em qualquer ponto, então o decodificador é
//! um acumulador: alimenta-se o que veio e pede-se o próximo frame.
//!
//! `specs/001-arapua/05-integracoes-e-protocolos.md` §2.3.

/// Tamanho do cabeçalho.
pub const CABECALHO: usize = 8;

/// Teto de payload. Acima disso o stream está desalinhado (ou é outro protocolo).
pub const TETO_PAYLOAD: usize = 1024 * 1024;

/// Versão do protocolo que este app sabe ler. Outra versão derruba a conexão em vez de virar lixo
/// na tela.
pub const VERSAO: u8 = 1;

/// Tag de frame. Só `Output` interessa ao leitor passivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// Saída do PTY (o que o leitor passivo escuta).
    Output,
    /// Replay do estado da tela ao conectar.
    Init,
    /// Qualquer outra (labels, resize, ack…): ignorada.
    Outra(u8),
}

impl Tag {
    /// Tag pedida ao daemon para receber só tráfego vivo, sem replay de tela.
    pub const TAIL: u8 = 23;
}

/// Um frame lido do socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Tag do frame.
    pub tag: Tag,
    /// Conteúdo.
    pub payload: Vec<u8>,
}

/// O stream não é deste protocolo (versão diferente ou tamanho absurdo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Desalinhado {
    /// Versão anunciada pelo daemon, quando o problema foi ela.
    pub versao: u8,
}

/// Acumula bytes e devolve frames completos, na ordem.
#[derive(Debug, Default)]
pub struct Decodificador {
    buffer: Vec<u8>,
}

impl Decodificador {
    /// Decodificador vazio.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adiciona bytes vindos do socket (podem ser meios frames).
    pub fn alimentar(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// Próximo frame completo, se já houver.
    ///
    /// # Erros
    /// `Desalinhado` quando a versão de protocolo ou o tamanho do payload não são deste protocolo.
    pub fn proximo(&mut self) -> Result<Option<Frame>, Desalinhado> {
        if self.buffer.len() < CABECALHO {
            return Ok(None);
        }

        let versao = self.buffer[1];
        if versao != VERSAO {
            return Err(Desalinhado { versao });
        }

        let tag = self.buffer[0];
        let len = u32::from_le_bytes([
            self.buffer[4],
            self.buffer[5],
            self.buffer[6],
            self.buffer[7],
        ]) as usize;
        if len > TETO_PAYLOAD {
            return Err(Desalinhado { versao });
        }

        if self.buffer.len() < CABECALHO + len {
            return Ok(None);
        }

        let payload = self.buffer[CABECALHO..CABECALHO + len].to_vec();
        self.buffer.drain(..CABECALHO + len);

        Ok(Some(Frame {
            tag: match tag {
                1 => Tag::Output,
                7 => Tag::Init,
                outra => Tag::Outra(outra),
            },
            payload,
        }))
    }
}

/// Cabeçalho de um pedido (o leitor passivo só manda `Tail`, sem payload).
#[must_use]
pub fn cabecalho(tag: u8) -> [u8; CABECALHO] {
    let mut bytes = [0_u8; CABECALHO];
    bytes[0] = tag;
    bytes[1] = VERSAO;
    bytes
}

#[cfg(test)]
mod tests {
    use super::{CABECALHO, Decodificador, Desalinhado, TETO_PAYLOAD, Tag, cabecalho};

    fn frame(tag: u8, payload: &[u8]) -> Vec<u8> {
        let mut bytes = cabecalho(tag).to_vec();
        bytes[4..8].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    #[test]
    fn cabecalho_do_tail_e_o_que_o_daemon_espera() {
        assert_eq!(cabecalho(Tag::TAIL), [23, 1, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn le_um_frame_inteiro() {
        let mut dec = Decodificador::new();
        dec.alimentar(&frame(1, b"oi"));

        let lido = dec.proximo().expect("sem desalinhamento").expect("frame");

        assert_eq!(lido.tag, Tag::Output);
        assert_eq!(lido.payload, b"oi");
        assert_eq!(dec.proximo().expect("fim"), None);
    }

    #[test]
    fn le_frame_partido_em_dois_chunks() {
        let bytes = frame(1, b"texto");
        let mut dec = Decodificador::new();

        dec.alimentar(&bytes[..3]);
        assert_eq!(dec.proximo().expect("parcial"), None);

        dec.alimentar(&bytes[3..]);
        assert_eq!(
            dec.proximo().expect("completo").expect("frame").payload,
            b"texto"
        );
    }

    #[test]
    fn le_dois_frames_no_mesmo_chunk() {
        let mut bytes = frame(1, b"a");
        bytes.extend(frame(1, b"b"));
        let mut dec = Decodificador::new();
        dec.alimentar(&bytes);

        assert_eq!(dec.proximo().expect("1").expect("frame").payload, b"a");
        assert_eq!(dec.proximo().expect("2").expect("frame").payload, b"b");
        assert_eq!(dec.proximo().expect("fim"), None);
    }

    #[test]
    fn tag_desconhecida_vira_outra_e_init_e_reconhecida() {
        let mut dec = Decodificador::new();
        dec.alimentar(&frame(7, b""));
        dec.alimentar(&frame(99, b""));

        assert_eq!(dec.proximo().expect("init").expect("frame").tag, Tag::Init);
        assert_eq!(
            dec.proximo().expect("outra").expect("frame").tag,
            Tag::Outra(99)
        );
    }

    #[test]
    fn versao_diferente_desalinha_em_vez_de_virar_lixo() {
        let mut bytes = frame(1, b"x");
        bytes[1] = 9;
        let mut dec = Decodificador::new();
        dec.alimentar(&bytes);

        assert_eq!(dec.proximo(), Err(Desalinhado { versao: 9 }));
    }

    #[test]
    fn tamanho_absurdo_desalinha() {
        let mut bytes = cabecalho(1).to_vec();
        bytes[4..8].copy_from_slice(&((TETO_PAYLOAD + 1) as u32).to_le_bytes());
        let mut dec = Decodificador::new();
        dec.alimentar(&bytes);

        assert!(dec.proximo().is_err(), "payload acima do teto derruba");
    }

    #[test]
    fn payload_vazio_e_frame_valido() {
        let mut dec = Decodificador::new();
        dec.alimentar(&frame(1, b""));

        let lido = dec.proximo().expect("ok").expect("frame");
        assert!(lido.payload.is_empty());
        assert_eq!(CABECALHO, 8);
    }
}
