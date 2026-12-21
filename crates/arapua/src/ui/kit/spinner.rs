//! Indicador de carregamento: arco girando, para botões e linhas que esperam I/O.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, ElementId, IntoElement, Rgba, Styled, Transformation, percentage,
    px, svg,
};

use crate::ui::icon::IconName;

/// Arco que gira continuamente no tamanho e na cor pedidos.
///
/// `id` precisa ser único na tela: é a identidade da animação no GPUI (o mesmo botão pode
/// aparecer em linhas diferentes). Com `ARAPUA_REDUCE_MOTION` definido, fica parado.
pub fn spinner(id: impl Into<ElementId>, size: f32, color: Rgba) -> impl IntoElement {
    let arco = svg()
        .flex_none()
        .size(px(size))
        .text_color(color)
        .path(IconName::Spinner.path());

    if reduzir_movimento() {
        return arco.into_any_element();
    }

    arco.with_animation(
        id,
        Animation::new(Duration::from_millis(800)).repeat(),
        |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
    )
    .into_any_element()
}

fn reduzir_movimento() -> bool {
    static REDUZ: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *REDUZ.get_or_init(|| {
        std::env::var_os("ARAPUA_REDUCE_MOTION")
            .is_some_and(|valor| !valor.is_empty() && valor != "0")
    })
}

#[cfg(test)]
mod tests {
    use super::IconName;
    use gpui::AssetSource as _;

    #[test]
    fn spinner_tem_asset() {
        assert!(
            crate::assets::Assets
                .load(IconName::Spinner.path())
                .expect("listar")
                .is_some()
        );
    }
}
