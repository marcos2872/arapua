//! Varredura incremental de OSC no stream da sessão.
//!
//! O leitor passivo não tem emulador: ele só precisa dos códigos que continuam valendo sem tela.
//! `specs/001-arapua/05-integracoes-e-protocolos.md` §2.3, itens 4 a 6.
//!
//! Terminador BEL (`0x07`) ou `ST` (`ESC \`), teto de 8 KiB por sequência — acima disso a sequência
//! é descartada sem engolir a próxima.

/// Maior sequência aceita, em bytes.
pub const TETO_SEQUENCIA: usize = 8 * 1024;

/// O que o leitor passivo consegue extrair sem renderizador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    /// Título da aba (`OSC 0` ou `OSC 2`).
    Titulo(String),
    /// Diretório de trabalho (`OSC 7`).
    Diretorio(String),
    /// Sino (`BEL` fora de sequência).
    Sino,
    /// Notificação (`OSC 9`).
    Notificacao(String),
    /// Contexto de agente (`OSC 3008`), cru: quem interpreta o metadata é o `core-state`.
    Presenca(String),
    /// Program status (`OSC 7501`), cru: `idle`/`done`/`working`/`blocked`/`error`/`clear`.
    Status(String),
    /// Fim de comando da integração de shell (`OSC 133`).
    FimDeComando(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    Texto,
    Escape,
    Sequencia,
    SequenciaEscape,
}

/// Acumula bytes e devolve os eventos que aparecem no caminho.
#[derive(Debug)]
pub struct Scanner {
    estado: Estado,
    atual: Vec<u8>,
    descartando: bool,
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

impl Scanner {
    /// Scanner no início do stream.
    #[must_use]
    pub fn new() -> Self {
        Self {
            estado: Estado::Texto,
            atual: Vec::new(),
            descartando: false,
        }
    }

    /// Consome bytes e entrega os eventos encontrados, na ordem.
    pub fn alimentar(&mut self, bytes: &[u8]) -> Vec<Evento> {
        let mut eventos = Vec::new();

        for &byte in bytes {
            match self.estado {
                Estado::Texto => match byte {
                    0x1b => self.estado = Estado::Escape,
                    0x07 => eventos.push(Evento::Sino),
                    _ => {}
                },
                Estado::Escape => {
                    if byte == b']' {
                        self.estado = Estado::Sequencia;
                        self.atual.clear();
                        self.descartando = false;
                    } else {
                        // Outra sequência (CSI, charset…): não interessa aqui.
                        self.estado = Estado::Texto;
                    }
                }
                Estado::Sequencia => match byte {
                    0x07 => {
                        self.concluir(&mut eventos);
                        self.estado = Estado::Texto;
                    }
                    0x1b => self.estado = Estado::SequenciaEscape,
                    _ => self.guardar(byte),
                },
                Estado::SequenciaEscape => {
                    if byte == b'\\' {
                        self.concluir(&mut eventos);
                        self.estado = Estado::Texto;
                    } else {
                        // ESC solto dentro da sequência: volta e trata o byte como conteúdo.
                        self.guardar(0x1b);
                        self.guardar(byte);
                        self.estado = Estado::Sequencia;
                    }
                }
            }
        }

        eventos
    }

    fn guardar(&mut self, byte: u8) {
        if self.descartando {
            return;
        }

        if self.atual.len() >= TETO_SEQUENCIA {
            self.descartando = true;
            self.atual.clear();
            return;
        }

        self.atual.push(byte);
    }

    fn concluir(&mut self, eventos: &mut Vec<Evento>) {
        if self.descartando {
            self.descartando = false;
            return;
        }

        let sequencia = String::from_utf8_lossy(&self.atual).into_owned();
        self.atual.clear();

        let (codigo, corpo) = sequencia
            .split_once(';')
            .map_or((sequencia.as_str(), ""), |(codigo, corpo)| (codigo, corpo));

        match codigo {
            "0" | "2" => eventos.push(Evento::Titulo(corpo.to_owned())),
            "7" => {
                if let Some(caminho) = caminho_do_osc7(corpo) {
                    eventos.push(Evento::Diretorio(caminho));
                }
            }
            "9" => eventos.push(Evento::Notificacao(corpo.to_owned())),
            "133" => eventos.push(Evento::FimDeComando(corpo.to_owned())),
            "3008" => eventos.push(Evento::Presenca(corpo.to_owned())),
            "7501" => eventos.push(Evento::Status(corpo.to_owned())),
            _ => {}
        }
    }
}

/// `file://<host>/<caminho>` → `<caminho>`. O host é descartado (é o da máquina).
fn caminho_do_osc7(corpo: &str) -> Option<String> {
    let resto = corpo.strip_prefix("file://")?;
    let barra = resto.find('/')?;

    Some(percent_decode(&resto[barra..]))
}

/// Desfaz o `%XX` do `OSC 7` (as integrações de prompt codificam espaço e afins).
///
/// `%` solto ou hexadecimal inválido fica como está: caminho estranho não pode derrubar nada.
fn percent_decode(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = |byte: u8| (byte as char).to_digit(16);
            if let (Some(alto), Some(baixo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                saida.push((alto * 16 + baixo) as u8);
                i += 3;
                continue;
            }
        }

        saida.push(bytes[i]);
        i += 1;
    }

    String::from_utf8_lossy(&saida).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{Evento, Scanner, TETO_SEQUENCIA};

    #[test]
    fn osc7_com_espaco_percent_encoded_vira_caminho() {
        let lidos = eventos(b"\x1b]7;file://fedora/home/ana/Meu%20Projeto\x1b\\");

        assert_eq!(
            lidos,
            vec![Evento::Diretorio("/home/ana/Meu Projeto".to_owned())]
        );
    }

    #[test]
    fn osc7_desfaz_o_porcento_escapado_uma_vez_so() {
        // O prompt manda `%` como `%25` e espaço como `%20` (nessa ordem): `100% ok` chega certo.
        let lidos = eventos(b"\x1b]7;file://fedora/home/ana/100%25%20ok\x1b\\");

        assert_eq!(
            lidos,
            vec![Evento::Diretorio("/home/ana/100% ok".to_owned())]
        );
    }

    fn eventos(bytes: &[u8]) -> Vec<Evento> {
        Scanner::new().alimentar(bytes)
    }

    #[test]
    fn titulo_com_bel() {
        assert_eq!(
            eventos(b"\x1b]2;meu titulo\x07"),
            vec![Evento::Titulo("meu titulo".into())]
        );
    }

    #[test]
    fn titulo_com_st() {
        assert_eq!(
            eventos(b"\x1b]0;outro\x1b\\"),
            vec![Evento::Titulo("outro".into())]
        );
    }

    #[test]
    fn sino_fora_de_sequencia() {
        assert_eq!(eventos(b"texto\x07 mais"), vec![Evento::Sino]);
    }

    #[test]
    fn osc7_vira_diretorio_sem_host() {
        assert_eq!(
            eventos(b"\x1b]7;file://fedora/home/ana/api\x07"),
            vec![Evento::Diretorio("/home/ana/api".into())]
        );
        assert_eq!(
            eventos(b"\x1b]7;file:///srv/x\x07"),
            vec![Evento::Diretorio("/srv/x".into())]
        );
    }

    #[test]
    fn notificacao_presenca_status_e_fim_de_comando() {
        assert_eq!(
            eventos(
                b"\x1b]9;acabou\x07\x1b]3008;start=x;kind=agent\x07\x1b]7501;working\x07\x1b]133;C\x07"
            ),
            vec![
                Evento::Notificacao("acabou".into()),
                Evento::Presenca("start=x;kind=agent".into()),
                Evento::Status("working".into()),
                Evento::FimDeComando("C".into()),
            ]
        );
    }

    #[test]
    fn sequencia_partida_entre_chamadas() {
        let mut scanner = Scanner::new();

        assert!(scanner.alimentar(b"\x1b]2;par").is_empty());
        assert_eq!(
            scanner.alimentar(b"cial\x07"),
            vec![Evento::Titulo("parcial".into())]
        );
    }

    #[test]
    fn sequencia_gigante_e_descartada_sem_engolir_a_seguinte() {
        let mut scanner = Scanner::new();
        let mut grande = b"\x1b]2;".to_vec();
        grande.extend(std::iter::repeat_n(b'a', TETO_SEQUENCIA + 10));
        grande.push(0x07);
        grande.extend_from_slice(b"\x1b]2;depois\x07");

        assert_eq!(
            scanner.alimentar(&grande),
            vec![Evento::Titulo("depois".into())]
        );
    }

    #[test]
    fn csi_e_escape_solto_sao_ignorados() {
        assert_eq!(
            eventos(b"\x1b[1;31m\x1b]2;depois\x07"),
            vec![Evento::Titulo("depois".into())]
        );
    }

    #[test]
    fn escape_dentro_da_sequencia_nao_termina_errado() {
        assert_eq!(
            eventos(b"\x1b]2;com\x1bx dentro\x07"),
            vec![Evento::Titulo("com\x1bx dentro".into())]
        );
    }

    #[test]
    fn codigo_desconhecido_nao_gera_evento() {
        assert!(eventos(b"\x1b]8;;http://x\x07").is_empty());
    }
}
