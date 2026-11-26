//! Cómo aplica Policía los `CalleCerrada` y `CalleReabierta` que publica Infraestructura.
use crate::Policia;
use lima_contratos::{Contexto, Evento, Mensaje};

impl Policia {
    /// Un evento repetido no cambia nada. Un evento con `t` anterior al último ya aplicado a esa
    /// calle (llegada desordenada, por ejemplo desde una réplica) se descarta: gana el más reciente.
    /// Con el mismo `t` gana el que llega después, que es el orden en que los publicó el bus.
    pub(crate) fn novedad_de_calle(&mut self, entrada: &Mensaje, ctx: &Contexto) {
        let (arista, cierra) = match &entrada.evento {
            Evento::CalleCerrada { arista, .. } => (*arista, true),
            Evento::CalleReabierta { arista } => (*arista, false),
            _ => return,
        };
        if self.ultimo_cambio.get(&arista).is_some_and(|&t| entrada.t < t) {
            tracing::warn!(
                t = entrada.t,
                arista = arista.0,
                cierra,
                "evento de calle anterior al último aplicado: se descarta"
            );
            return;
        }
        self.ultimo_cambio.insert(arista, entrada.t);
        let cambio = if cierra { self.transito.cerrar(arista) } else { self.transito.reabrir(arista) };
        if !cambio {
            return;
        }
        let nombre = entrada.evento.nombre();
        tracing::info!(t = ctx.ahora_s, arista = arista.0, "recibe {nombre}: revisa las rutas");
        self.al_cambiar_calles(ctx);
    }
}
