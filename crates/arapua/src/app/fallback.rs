//! Fallback de presença de agente: processo em primeiro plano, título e texto da tela.

use super::*;

/// Resultado da leitura de fallback por aba (vem da thread para o laço de 8 ms).
pub(super) type ResultadoFallback = Vec<(TabId, Option<core_state::agente::Detectado>)>;

/// De quanto em quanto o fallback relê título/tela/processo.
const FALLBACK_TICK: Duration = Duration::from_secs(1);

impl Root {
    /// Atualiza a presença inferida das abas vivas (sem hook/OSC), fora da thread de UI.
    pub(super) fn atualizar_fallback_presenca(&mut self, cx: &mut Context<Self>) {
        if let Some(rx) = &self.fallback_rx {
            match rx.try_recv() {
                Ok(resultados) => {
                    self.fallback_rx = None;
                    for (tab, detectado) in resultados {
                        if self.fallback_mudou(tab, detectado.as_ref()) {
                            self.dispatch(Event::PresencaDeProcesso { tab, detectado }, cx);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.fallback_rx = None;
                }
            }
            return;
        }

        let agora = Instant::now();
        if self
            .fallback_check
            .is_some_and(|ultima| agora.duration_since(ultima) < FALLBACK_TICK)
        {
            return;
        }
        self.fallback_check = Some(agora);

        let mut trabalhos = Vec::new();
        for (tab, terminal) in &mut self.terminals {
            let titulo = terminal.title();
            let tty = terminal.tty_name();
            let grid = terminal.grid();
            let tela = texto_do_grid(&grid);
            trabalhos.push((TabId::from_raw(*tab), titulo, tela, tty));
        }
        if trabalhos.is_empty() {
            return;
        }

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let resultados: ResultadoFallback = trabalhos
                .into_iter()
                .map(|(tab, titulo, tela, tty)| {
                    let processo = tty
                        .as_deref()
                        .and_then(terminal::processo_em_primeiro_plano);
                    let detectado = core_state::agente::detectar_fallback(
                        titulo.as_deref(),
                        Some(&tela),
                        processo.as_deref(),
                    );
                    (tab, detectado)
                })
                .collect();
            tx.send(resultados).ok();
        });
        self.fallback_rx = Some(rx);
    }

    /// O resultado da thread só muda algo? Evita despachar evento todo segundo sem mudança
    /// (e evita que o fallback dispute com um hook/OSC real da aba).
    fn fallback_mudou(
        &self,
        tab: TabId,
        detectado: Option<&core_state::agente::Detectado>,
    ) -> bool {
        let Some(aba) = self.aba(tab) else {
            return false;
        };
        if aba
            .agents
            .iter()
            .any(|agente| agente.origem == core_state::agente::Origem::Osc3008)
        {
            return false;
        }
        let atual = aba
            .agents
            .iter()
            .find(|agente| agente.origem == core_state::agente::Origem::Processo);
        match (atual, detectado) {
            (None, None) => false,
            (Some(_), None) | (None, Some(_)) => true,
            (Some(atual), Some(detectado)) => {
                let pids_iguais = match detectado.pid {
                    Some(pid) => atual.pids.as_slice() == [pid],
                    None => atual.pids.is_empty(),
                };
                atual.id != detectado.agente || atual.estado != detectado.estado || !pids_iguais
            }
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
