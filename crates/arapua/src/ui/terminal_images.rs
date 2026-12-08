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

/// Quantas texturas ficam vivas antes de a mais velha sair (cada uma ocupa espaço no atlas).
/// Uma imagem presa a células placeholder vira uma textura por linha: um print de tela inteiro
/// gasta ~30, então o teto tem folga para uma prévia por vez.
const MAXIMO: usize = 64;

/// Recorte da imagem, em pixels: entra na chave porque uma imagem presa a células placeholder
/// (o caso do superfile) chega fatiada em uma faixa por linha.
type Source = (u32, u32, u32, u32);

/// Cache de texturas por `(aba, id da imagem, geração dos pixels, recorte)`.
///
/// A aba compõe a chave porque o id da imagem é do terminal, não do processo: duas abas podem ter
/// a imagem `1` com pixels diferentes.
#[derive(Debug, Default)]
pub struct TerminalImages {
    cache: HashMap<(u64, u32, u64, Source), Arc<RenderImage>>,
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
        if let Some(image) = self.cache.get(&key) {
            return Some(Arc::clone(image));
        }

        let image = Arc::new(render_image(placement)?);
        self.cache.insert(key, Arc::clone(&image));

        // A textura sai do atlas junto: sem isso, cada arquivo navegado no gerenciador (com
        // prévia) deixaria a sua para sempre na memória da GPU.
        while self.cache.len() > MAXIMO {
            let Some(oldest) = self.cache.keys().next().copied() else {
                break;
            };
            if let Some(old) = self.cache.remove(&oldest) {
                window.drop_image(old).ok();
            }
        }

        Some(image)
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
