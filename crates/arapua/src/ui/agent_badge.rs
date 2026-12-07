//! Marca de agente: um chip curto com a inicial do agente, colorido pelo estado de atenção.
//!
//! Não há asset de marca por agente (e não vale desenhar marca de terceiro): o que carrega
//! informação é o **estado**, então a inicial + a cor dizem tudo num espaço de 14 px.
//! Toda notificação é aviso do próprio agente, então ela também vira **cor do chip** (não há
//! ponto separado na linha). `specs/001-arapua/02-interface-e-aparencia.md` §2.3 e §3.2.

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

/// Cor do estado. Erro vence tudo; notificação não lida vence a presença (é o que pede ação).
#[must_use]
pub fn cor(palette: &Palette, presenca: Presenca, nao_lida: bool) -> u32 {
    match presenca {
        Presenca::Erro => palette.danger,
        _ if nao_lida => palette.info,
        Presenca::Trabalhando => palette.accent,
        Presenca::Aguardando => palette.warning,
        Presenca::Ocioso => palette.text_muted,
        Presenca::Compactando => palette.text_muted,
    }
}

/// Rótulo do estado na dica e na acessibilidade.
#[must_use]
pub fn rotulo(presenca: Presenca) -> &'static str {
    match presenca {
        Presenca::Trabalhando => "trabalhando",
        Presenca::Aguardando => "aguardando você",
        Presenca::Erro => "erro",
        Presenca::Ocioso => "ocioso",
        Presenca::Compactando => "compactando",
    }
}

/// Marca de um agente. `chave` compõe o id do elemento (precisa ser única na tela).
/// `nao_lida` acende o chip na cor de aviso novo; quem monta a linha liga o clique.
pub fn marca(
    palette: &Palette,
    chave: impl Into<SharedString>,
    agente: &Agente,
    nao_lida: bool,
) -> Stateful<Div> {
    let cor = rgb(cor(palette, agente.estado, nao_lida));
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
        rotulo(agente.estado)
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
        .text_size(px(9.0))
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
