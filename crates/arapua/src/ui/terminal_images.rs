//! Imagens do protocolo kitty gráfico virando textura do GPUI.
//!
//! O `terminal` entrega o RGBA cru e o recorte; aqui ele vira `RenderImage` uma vez por geração
//! de pixels. O cache é obrigatório: o GPUI indexa o sprite atlas pelo id do `RenderImage`,
//! então recriar a textura a cada quadro reenviaria a imagem a cada 16 ms — e a prévia do
//! yazi/superfile muda o tempo todo.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{RenderImage, Window};

use terminal::ImagePlacement;

/// Teto de texturas vivas (cada uma ocupa um tile do atlas).
///
/// Uma imagem presa a células placeholder vira uma textura por linha de célula: um print de tela
/// inteiro gasta ~40–60, então o teto tem folga para uma prévia por painel.
const MAXIMO: usize = 256;

/// Orçamento de atlas em bytes de RGBA. Contar texturas não basta: um print 2059×1406 ocupa
/// ~11,6 MB de pixels — e é justamente o caso que motivou subir o armazenamento do emulador.
const ORCAMENTO_BYTES: usize = 128 * 1024 * 1024;

/// Recorte da imagem, em pixels: entra na chave porque uma imagem presa a células placeholder
/// (o caso do superfile) chega fatiada em uma faixa por linha.
type Source = (u32, u32, u32, u32);

/// Chave do cache: a aba compõe porque o id da imagem é do terminal, não do processo (duas abas
/// podem ter a imagem `1` com pixels diferentes).
type Key = (u64, u32, u64, Source);

/// Uma textura viva no atlas.
#[derive(Debug)]
struct Textura {
    imagem: Arc<RenderImage>,
    /// Aba dona; `None` nas entradas dos testes, que não têm aba.
    aba: Option<u64>,
    /// Bytes de RGBA que ela ocupa no atlas.
    bytes: usize,
    /// Ordem de uso: a de menor `uso` sai primeiro.
    uso: u64,
}

/// Cache de texturas por `(aba, id da imagem, geração dos pixels, recorte)`, com expulsão LRU.
#[derive(Debug, Default)]
pub struct TerminalImages {
    cache: HashMap<Key, Textura>,
    /// Soma dos `bytes` das texturas vivas.
    bytes: usize,
    /// Relógio de uso: cresce a cada textura pedida.
    relogio: u64,
}

impl TerminalImages {
    /// Handle compartilhado com o `Root` (o `canvas` do GPUI exige um `'static`).
    pub fn shared() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::default()))
    }

    /// A textura da imagem, criada na primeira vez que a geração e o recorte aparecem.
    pub fn texture(
        &mut self,
        tab: u64,
        placement: &ImagePlacement,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        let key = (tab, placement.id, placement.generation, placement.source);

        // Acertar o cache é usar: sem o carimbo de uso a expulsão seria arbitrária e poderia
        // derrubar justamente a textura do quadro que está sendo pintado.
        if let Some(textura) = self.cache.get_mut(&key) {
            self.relogio += 1;
            textura.uso = self.relogio;
            return Some(Arc::clone(&textura.imagem));
        }

        let imagem = Arc::new(render_image(placement)?);
        let (_, _, width, height) = placement.source;
        let bytes = width as usize * height as usize * 4;
        self.inserir(key, Some(tab), Arc::clone(&imagem), bytes);
        self.expulsar(window, key);

        Some(imagem)
    }

    /// Larga as texturas de abas que não existem mais (aba fechada).
    ///
    /// Chamado quando uma aba fecha, não a cada quadro: sem isso, cada arquivo navegado no
    /// gerenciador com prévia deixaria a textura para sempre no atlas — o `drop_image` só
    /// aconteceria na expulsão por orçamento.
    pub fn podar(&mut self, vivo: impl Fn(u64) -> bool, window: &mut Window) {
        for key in self.mortas(vivo) {
            self.remover(key, window);
        }
    }

    /// As chaves cuja aba já não existe.
    fn mortas(&self, vivo: impl Fn(u64) -> bool) -> Vec<Key> {
        self.cache
            .iter()
            .filter(|(_, textura)| textura.aba.is_some_and(|aba| !vivo(aba)))
            .map(|(key, _)| *key)
            .collect()
    }

    /// Texturas vivas no cache (o que o orçamento limita).
    #[cfg(test)]
    fn texturas(&self) -> usize {
        self.cache.len()
    }

    fn inserir(&mut self, key: Key, aba: Option<u64>, imagem: Arc<RenderImage>, bytes: usize) {
        self.relogio += 1;
        self.bytes += bytes;
        // Reinserir a mesma chave troca a textura: os bytes da antiga saem da conta junto.
        if let Some(antiga) = self.cache.insert(
            key,
            Textura {
                imagem,
                aba,
                bytes,
                uso: self.relogio,
            },
        ) {
            self.bytes -= antiga.bytes;
        }
    }

    /// Tira do atlas o que passou do teto, do mais antigo para o mais novo.
    ///
    /// `atual` é a textura pedida agora: ela nunca sai, senão uma imagem grande sozinha na tela
    /// seria recriada e reenviada a cada quadro.
    ///
    /// shortcut: só a textura do placement corrente fica presa; as outras do mesmo quadro são
    /// evictáveis. Num quadro com imagens somando mais que `ORCAMENTO_BYTES` o churn volta —
    /// pine o conjunto do quadro se isso aparecer.
    fn expulsar(&mut self, window: &mut Window, atual: Key) {
        while let Some(key) = self.excedente(atual) {
            self.remover(key, window);
        }
    }

    fn remover(&mut self, key: Key, window: &mut Window) {
        if let Some(textura) = self.cache.remove(&key) {
            self.bytes -= textura.bytes;
            window.drop_image(textura.imagem).ok();
        }
    }

    /// A textura mais antiga a sair, se o cache passou do teto de contagem ou de bytes.
    fn excedente(&self, atual: Key) -> Option<Key> {
        if self.cache.len() <= MAXIMO && self.bytes <= ORCAMENTO_BYTES {
            return None;
        }

        self.cache
            .iter()
            .filter(|(key, _)| **key != atual)
            .min_by_key(|(_, textura)| textura.uso)
            .map(|(key, _)| *key)
    }
}

/// Recorte dos pixels → `RenderImage`.
///
/// O GPUI espera **BGRA** nos bytes do buffer (ele faz esse mesmo swap ao carregar arquivo, no
/// `img.rs`), por isso a troca por pixel.
fn render_image(placement: &ImagePlacement) -> Option<RenderImage> {
    let (source_x, source_y, width, height) = placement.source;
    if width == 0 || height == 0 {
        return None;
    }

    let stride = placement.image_width as usize;
    let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
    for row in source_y..source_y + height {
        let start = (row as usize * stride + source_x as usize) * 4;
        bytes.extend_from_slice(placement.rgba.get(start..start + width as usize * 4)?);
    }

    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }

    let buffer = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(width, height, bytes)?;

    Some(RenderImage::new([image::Frame::new(buffer)]))
}

#[cfg(test)]
mod tests {
    use super::{Key, TerminalImages};
    use gpui::RenderImage;
    use std::sync::Arc;

    fn textura() -> Arc<RenderImage> {
        let buffer = image::ImageBuffer::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]));
        Arc::new(RenderImage::new([image::Frame::new(buffer)]))
    }

    fn chave(aba: u64, id: u32) -> Key {
        (aba, id, 1, (0, 0, 1, 1))
    }

    /// Preenche o cache pela porta de dentro (o `texture` precisa de `Window` para o `drop_image`).
    fn encher(images: &mut TerminalImages, quantas: u32, aba: u64) {
        for id in 0..quantas {
            images.inserir(chave(aba, id), Some(aba), textura(), 4);
        }
    }

    #[test]
    fn excedente_e_o_mais_antigo_e_nunca_a_textura_do_quadro() {
        let mut images = TerminalImages::default();
        encher(&mut images, super::MAXIMO as u32 + 2, 7);
        let atual = chave(7, super::MAXIMO as u32 + 1);

        assert_eq!(images.texturas(), super::MAXIMO + 2);
        // O mais antigo sai; a textura deste quadro fica.
        assert_eq!(images.excedente(atual), Some(chave(7, 0)));

        // Só a textura do quadro no cache: nada a expulsar (senão ela voltaria a cada quadro).
        let mut so = TerminalImages::default();
        so.inserir(atual, Some(7), textura(), 1);
        assert_eq!(so.excedente(atual), None);
    }

    #[test]
    fn orcamento_em_bytes_conta_o_peso_e_nao_o_numero_de_texturas() {
        let mut images = TerminalImages::default();

        // Uma única textura acima do orçamento não sai sozinha: é o que está na tela.
        images.inserir(chave(7, 0), Some(7), textura(), super::ORCAMENTO_BYTES + 1);
        assert_eq!(images.excedente(chave(7, 0)), None);

        // Com uma segunda textura, sai a mais antiga (a grande), não a do quadro.
        images.inserir(chave(7, 1), Some(7), textura(), 4);
        assert_eq!(images.excedente(chave(7, 1)), Some(chave(7, 0)));
    }

    #[test]
    fn reinserir_a_mesma_chave_nao_soma_o_peso_duas_vezes() {
        let mut images = TerminalImages::default();
        images.inserir(chave(7, 0), Some(7), textura(), 10);
        images.inserir(chave(7, 0), Some(7), textura(), 10);

        assert_eq!(images.bytes, 10);
        assert_eq!(images.texturas(), 1);
    }

    #[test]
    fn mortas_sao_as_da_aba_que_sumiu() {
        let mut images = TerminalImages::default();
        encher(&mut images, 3, 7);
        encher(&mut images, 2, 8);

        // A aba 7 fechou: as três texturas dela saem, as da 8 ficam.
        assert_eq!(images.mortas(|aba| aba == 8).len(), 3);
        assert!(images.mortas(|_| true).is_empty());
    }
}
