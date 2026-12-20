//! Fallback de presença de agente: processo em primeiro plano, título e texto da tela.

use super::*;

/// De quanto em quanto o fallback relê título/tela/processo.
const FALLBACK_TICK: Duration = Duration::from_secs(1);

impl Root {
    /// Atualiza a presença inferida das abas vivas (sem hook/OSC).
    pub(super) fn atualizar_fallback_presenca(&mut self, cx: &mut Context<Self>) {
        let agora = Instant::now();
        if self
            .fallback_check
            .is_some_and(|ultima| agora.duration_since(ultima) < FALLBACK_TICK)
        {
            return;
        }
        self.fallback_check = Some(agora);

        let mut eventos = Vec::new();
        for (tab, terminal) in &mut self.terminals {
            let titulo = terminal.title();
            let processo = terminal.foreground_process();
            let grid = terminal.grid();
            let tela = texto_do_grid(&grid);
            let detectado = core_state::agente::detectar_fallback(
                titulo.as_deref(),
                Some(&tela),
                processo.as_deref(),
            );
            eventos.push((*tab, detectado));
        }

        for (tab, detectado) in eventos {
            self.dispatch(
                Event::PresencaDeProcesso {
                    tab: TabId::from_raw(tab),
                    detectado,
                },
                cx,
            );
        }
    }
}

/// Texto das últimas linhas úteis do snapshot (o suficiente para a heurística de estado).
fn texto_do_grid(grid: &terminal::Grid) -> String {
    grid.lines
        .iter()
        .rev()
        .take(20)
        .map(|linha| {
            let mut texto = String::new();
            for cell in linha.iter() {
                if cell.text.is_empty() {
                    texto.push(' ');
                } else {
                    cell.text.push_to(&mut texto);
                }
            }
            texto.trim_end().to_owned()
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::texto_do_grid;

    #[test]
    fn texto_do_grid_junta_as_linhas_visiveis() {
        let grid = terminal::Grid {
            lines: vec![std::rc::Rc::new(vec![]), std::rc::Rc::new(vec![])],
            ..terminal::Grid::default()
        };
        assert_eq!(texto_do_grid(&grid), "\n");
    }
}
