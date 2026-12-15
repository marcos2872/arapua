//! Marca de agente: um chip curto com a inicial do agente, colorido pelo estado de atenção.
//!
//! Não há asset de marca por agente (e não vale desenhar marca de terceiro): o que carrega
//! informação é o **estado**, então a inicial + a cor dizem tudo num espaço de 14 px.
//! A não lida aparece no **ponto agregado da linha** (com contagem) e na dica do chip; a cor do
//! chip continua sendo só a presença. `specs/001-arapua/02-interface-e-aparencia.md` §2.3.

use gpui::{
    Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb,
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

/// Marca de um agente. `chave` compõe o id do elemento (precisa ser única na tela).
/// `nao_lida` só aparece na dica (a cor é o estado); quem monta a linha liga o clique.
pub fn marca(
    palette: &Palette,
    chave: impl Into<SharedString>,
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
    let chave = chave.into();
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

    let chip = div()
        .id(ElementId::Name(
            format!("agente-{chave}-{}", agente.id).into(),
        ))
        .flex()
        .items_center()
        .justify_center()
        .size(px(theme::AGENT_BADGE_SIZE))
        .rounded(px(theme::AGENT_BADGE_SIZE / 2.0))
        .bg(cor)
        .text_size(px(theme::MICRO_TEXT))
        .text_color(rgb(palette.background))
        .tooltip(tooltip::hint(dica, *palette));

    match (IconName::do_agente(&agente.id), inicial) {
        // Marca do agente, na cor do fundo do chip (o chip já carrega o estado).
        (Some(marca), _) => chip.child(icon(marca, 10.0, rgb(palette.background))),
        // `OSC 7501` não diz qual agente falou: o registro vira ponto de estado.
        (None, None) => chip,
        (None, Some(inicial)) => chip.child(inicial),
    }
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
