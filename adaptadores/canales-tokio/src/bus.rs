use crate::error::ErrorDeEjecucion;
use crate::tarea::{Orden, Respuesta};
use lima_contratos::Mensaje;
use tokio::sync::mpsc::{Sender, UnboundedReceiver};
use tokio::task::JoinHandle;

/// Enrutador: registra cada mensaje publicado y lo entrega a las bandejas.
/// Cuenta las respuestas pendientes; con cero pendientes el instante está en reposo.
/// Las respuestas viajan por un canal sin tope para que un agente nunca se bloquee
/// al contestar (si no, bandeja llena + bus esperando podría trabarse).
pub(crate) struct Bus {
    bandejas: Vec<(String, Sender<Orden>)>,
    respuestas: UnboundedReceiver<Respuesta>,
    pendientes: usize,
    registro: Vec<Mensaje>,
    maximo: usize,
}

fn caido(nombre: &str) -> ErrorDeEjecucion {
    ErrorDeEjecucion::AgenteCaido(nombre.to_string())
}

impl Bus {
    pub(crate) fn registro(&self) -> &[Mensaje] {
        &self.registro
    }

    pub fn nuevo(
        bandejas: Vec<(String, Sender<Orden>)>,
        respuestas: UnboundedReceiver<Respuesta>,
        maximo: usize,
    ) -> Self {
        Self { bandejas, respuestas, pendientes: 0, registro: Vec::new(), maximo }
    }

    /// Registra el mensaje y lo ofrece a todos los agentes (cada uno aplica su `escucha`).
    pub async fn publicar(&mut self, mensaje: Mensaje, ahora_s: f64) -> Result<(), ErrorDeEjecucion> {
        if self.registro.len() >= self.maximo {
            return Err(ErrorDeEjecucion::Desbordado(self.maximo));
        }
        self.registro.push(mensaje.clone());
        for (nombre, bandeja) in &self.bandejas {
            let orden = Orden::Mensaje { mensaje: mensaje.clone(), ahora_s };
            bandeja.send(orden).await.map_err(|_| caido(nombre))?;
            self.pendientes += 1;
        }
        Ok(())
    }

    pub async fn tick(&mut self, ahora_s: f64) -> Result<(), ErrorDeEjecucion> {
        for (nombre, bandeja) in &self.bandejas {
            bandeja.send(Orden::Tick { ahora_s }).await.map_err(|_| caido(nombre))?;
            self.pendientes += 1;
        }
        Ok(())
    }

    /// Procesa respuestas (publicando lo que los agentes emiten) hasta que no queda nada en vuelo.
    pub async fn reposar(&mut self) -> Result<(), ErrorDeEjecucion> {
        while self.pendientes > 0 {
            let r = self.respuestas.recv().await.ok_or_else(|| caido("todos"))?;
            for evento in r.eventos {
                self.publicar(Mensaje { t: r.ahora_s, origen: r.origen.clone(), evento }, r.ahora_s).await?;
            }
            self.pendientes -= 1;
        }
        Ok(())
    }

    /// Apagado: suelta las bandejas, espera a las tareas y devuelve el registro.
    pub async fn apagar(
        self,
        tareas: Vec<(String, JoinHandle<()>)>,
    ) -> Result<Vec<Mensaje>, ErrorDeEjecucion> {
        drop(self.bandejas);
        for (nombre, tarea) in tareas {
            tarea.await.map_err(|_| caido(&nombre))?;
        }
        Ok(self.registro)
    }
}
