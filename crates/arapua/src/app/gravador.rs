//! Escritor dos arquivos do app fora da thread de UI.
//!
//! `state.json`, `config.json`, `routes.json` e a recência são pequenos, mas a escrita atômica
//! passa por `fsync` e num disco lento pode custar um quadro. As tarefas entram numa fila, um
//! thread só grava em ordem, e `Drop` espera o que já foi pedido.

use std::sync::mpsc::{Receiver, Sender, channel};

/// Tarefa de gravação: leva os dados prontos, nunca uma referência ao `Root`.
type Tarefa = Box<dyn FnOnce() + Send>;

/// Fila única de gravação com um thread dedicado.
pub(super) struct Gravador {
    fila: Option<Sender<Tarefa>>,
    envio_erro: Sender<String>,
    erros: Receiver<String>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl std::fmt::Debug for Gravador {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gravador")
            .field("ativa", &self.fila.is_some())
            .finish()
    }
}

impl Gravador {
    /// Sobe o thread e devolve o gravador pronto.
    pub(super) fn novo() -> Self {
        let (fila, tarefas) = channel::<Tarefa>();
        let (envio_erro, erros) = channel::<String>();
        let thread = std::thread::spawn(move || {
            while let Ok(tarefa) = tarefas.recv() {
                tarefa();
            }
        });
        Self {
            fila: Some(fila),
            envio_erro,
            erros,
            thread: Some(thread),
        }
    }

    /// Envia uma gravação. Se o thread caiu, grava na thread chamadora em vez de perder o dado.
    pub(super) fn enviar(&self, tarefa: impl FnOnce() + Send + 'static) {
        if let Some(fila) = &self.fila {
            // O `SendError` devolve a tarefa dentro: executa na thread chamadora.
            if let Err(erro) = fila.send(Box::new(tarefa)) {
                (erro.0)();
            }
        }
    }

    /// Canal de erro para uma tarefa avisar a UI (o tick drena).
    pub(super) fn envio_erro(&self) -> Sender<String> {
        self.envio_erro.clone()
    }

    /// Erros de gravação que chegaram desde a última chamada.
    pub(super) fn drenar_erros(&self) -> Vec<String> {
        std::iter::from_fn(|| self.erros.try_recv().ok()).collect()
    }
}

impl Drop for Gravador {
    fn drop(&mut self) {
        // Fecha a fila (o thread termina o que já estava nela) e espera: o quit não pode
        // perder a última gravação.
        self.fila.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Gravador;
    use std::sync::{Arc, Mutex};

    #[test]
    fn tarefas_rodam_em_ordem_e_o_drop_espera_a_fila() {
        let ordem = Arc::new(Mutex::new(Vec::new()));
        let gravador = Gravador::novo();
        for nome in ["a", "b", "c"] {
            let ordem = Arc::clone(&ordem);
            gravador.enviar(move || ordem.lock().unwrap().push(nome));
        }
        let envio = gravador.envio_erro();
        gravador.enviar(move || envio.send("falhou".to_owned()).unwrap());

        drop(gravador);

        assert_eq!(*ordem.lock().unwrap(), vec!["a", "b", "c"]);
    }

    #[test]
    fn erro_de_gravacao_chega_pelo_canal() {
        let gravador = Gravador::novo();
        let envio = gravador.envio_erro();
        let (pronto_tx, pronto_rx) = std::sync::mpsc::channel();
        gravador.enviar(move || {
            envio.send("sem disco".to_owned()).unwrap();
            pronto_tx.send(()).unwrap();
        });

        pronto_rx.recv().unwrap();
        assert_eq!(gravador.drenar_erros(), vec!["sem disco".to_owned()]);
    }
}
