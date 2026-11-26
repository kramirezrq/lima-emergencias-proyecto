use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje};
use std::sync::Arc;
use tokio::sync::mpsc::{Receiver, UnboundedSender};

/// Lo que el bus pone en la bandeja de un agente.
pub(crate) enum Orden {
    Mensaje { mensaje: Mensaje, ahora_s: f64 },
    Tick { ahora_s: f64 },
}

/// Respuesta de un agente a una orden; se envía siempre, aunque no publique nada,
/// para que el bus sepa cuándo no queda trabajo pendiente.
pub(crate) struct Respuesta {
    pub origen: String,
    pub ahora_s: f64,
    pub eventos: Vec<Evento>,
}

/// Bucle de un agente. Termina cuando el bus suelta su `Sender` (apagado limpio).
/// El filtro `escucha` se evalúa aquí porque el agente es dueño de su estado.
pub(crate) async fn correr(
    mut agente: Box<dyn Agente + Send>,
    mut bandeja: Receiver<Orden>,
    salida: UnboundedSender<Respuesta>,
    mapa: Arc<MapaDeLima>,
    doctrina: Arc<Doctrina>,
) {
    let origen = agente.id().0;
    while let Some(orden) = bandeja.recv().await {
        let (ahora_s, eventos) = match orden {
            Orden::Tick { ahora_s } => {
                let ctx = Contexto {
                    ahora_s,
                    mapa: &mapa,
                    doctrina: &doctrina,
                };
                (ahora_s, agente.al_tick(&ctx))
            }
            Orden::Mensaje { mensaje, ahora_s } if agente.escucha(&mensaje.evento) => {
                let ctx = Contexto {
                    ahora_s,
                    mapa: &mapa,
                    doctrina: &doctrina,
                };
                (ahora_s, agente.manejar(&mensaje, &ctx))
            }
            Orden::Mensaje { ahora_s, .. } => (ahora_s, Vec::new()),
        };
        if salida
            .send(Respuesta {
                origen: origen.clone(),
                ahora_s,
                eventos,
            })
            .is_err()
        {
            break;
        }
    }
}
