//! Marca de agente: um chip curto com a inicial do agente, colorido pelo estado de atenção.
//!
//! Não há asset de marca por agente (e não vale desenhar marca de terceiro): o que carrega
//! informação é o **estado**, então a inicial + a cor dizem tudo num espaço de 14 px.
//! A não lida aparece no **ponto agregado da linha** (com contagem) e na dica do chip; a cor do
//! chip continua sendo só a presença. `specs/001-arapua/02-interface-e-aparencia.md` §2.3.

use gpui::{
    Div, InteractiveElement, ParentElement, SharedString, Stateful, StatefulInteractiveElement,
    Styled, div, px, rgb,
};

use core_state::agente::{Agente, Presenca};

use crate::{
    theme::{self, Palette},
    ui::{
        icon::{IconName, icon},
        tooltip,
    },
};

/// Cor do estado. A cor é só a presença (`exibicao`, que já desconta o que foi reconhecido).
#[must_use]
pub fn cor(palette: &Palette, presenca: Presenca) -> u32 {
    match presenca {
        Presenca::Erro => palette.danger,
        Presenca::Aguardando => palette.warning,
        Presenca::Concluido => palette.success,
        Presenca::Trabalhando | Presenca::Compactando => palette.info,
        Presenca::Ocioso => palette.text_muted,
    }
}

/// Rótulo do estado na dica e na acessibilidade.
#[must_use]
pub fn rotulo(presenca: Presenca) -> &'static str {
    match presenca {
        Presenca::Trabalhando => "trabalhando",
        Presenca::Aguardando => "aguardando você",
        Presenca::Concluido => "terminou",
        Presenca::Erro => "erro",
        Presenca::Ocioso => "ocioso",
        Presenca::Compactando => "compactando",
    }
}

/// Id estável da marca de um agente dentro de um dono (worktree ou aba), sem `format!` por
/// quadro: FNV-1a do id do dono e do id do agente sob uma família fixa.
pub fn id_da_marca(familia: &'static str, dono: u64, agente: &str) -> gpui::ElementId {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in dono.to_le_bytes().iter().chain(agente.as_bytes()) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    gpui::ElementId::NamedInteger(SharedString::new_static(familia), hash)
}

/// Marca de um agente. `id` já vem montado (único na tela por [`id_da_marca`]).
/// `nao_lida` só aparece na dica (a cor é o estado); quem monta a linha liga o clique.
pub fn marca(
    palette: &Palette,
    id: gpui::ElementId,
    agente: &Agente,
    nao_lida: bool,
) -> Stateful<Div> {
    let estado = agente.exibicao();
    let cor = rgb(cor(palette, estado));
    let inicial = agente
        .id
        .chars()
        .next()
        .filter(|_| !agente.id.is_empty())
        .map(|letra| SharedString::from(letra.to_uppercase().to_string()));
    let mut dica = format!(
        "{} · {}",
        if agente.id.is_empty() {
            "programa"
        } else {
            &agente.id
        },
        rotulo(estado)
    );
    if nao_lida {
        dica.push_str(" · não lida");
    }

    // Anel discreto: o estado é a borda e o glifo, não um bloco colorido competindo com o texto.
    let chip = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::AGENT_BADGE_SIZE))
        .rounded(px(theme::AGENT_BADGE_SIZE / 2.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(cor)
        .text_size(px(theme::MICRO_TEXT))
        .text_color(cor);

    let chip = match (IconName::do_agente(&agente.id), inicial) {
        (Some(marca), _) => chip.child(icon(marca, 10.0, cor)),
        // `OSC 7501` não diz qual agente falou: o registro vira ponto de estado.
        (None, None) => chip,
        (None, Some(inicial)) => chip.child(inicial),
    };

    // Alvo de 24 px (WCAG 2.5.8); a chave visual continua com 14 px.
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::CONTROL_SM))
        .rounded_full()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .tooltip(tooltip::hint(dica, *palette))
        .child(chip)
}

#[cfg(test)]
mod tests {
    use super::cor;
    use crate::theme::Palette;
    use core_state::agente::Presenca;

    #[test]
    fn cor_e_so_o_estado() {
        let palette = Palette::DARK;

        assert_eq!(cor(&palette, Presenca::Ocioso), palette.text_muted);
        assert_eq!(cor(&palette, Presenca::Trabalhando), palette.info);
        assert_eq!(cor(&palette, Presenca::Compactando), palette.info);
        assert_eq!(cor(&palette, Presenca::Aguardando), palette.warning);
        assert_eq!(cor(&palette, Presenca::Concluido), palette.success);
        assert_eq!(cor(&palette, Presenca::Erro), palette.danger);
    }
}
