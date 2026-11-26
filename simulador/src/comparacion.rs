//! Comparación de órdenes de atención sobre una misma entrada.
//!
//! Modelo: `unidades` iguales; cada una queda ocupada `servicio_s` al tomar un incidente. Cuando
//! una se libera, el priorizador elige entre los incidentes que ya llegaron. La espera de un
//! incidente es el tiempo desde su llegada hasta que una unidad lo toma. La cola que recibe el
//! priorizador está en orden de llegada, así que un FIFO devuelve la cola tal cual.

use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Incidente, IncidenteId};

#[derive(Debug, Clone)]
pub struct Llegada {
    pub t: f64,
    pub incidente: Incidente,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Atencion {
    pub incidente: IncidenteId,
    pub gravedad: u8,
    pub espera_s: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumen {
    pub espera_media_s: f64,
    /// Cada espera pesa su gravedad: premia atender antes lo más grave.
    pub espera_ponderada_s: f64,
}

pub fn atender(
    llegadas: &[Llegada],
    unidades: usize,
    servicio_s: f64,
    orden: &dyn PriorizadorDeIncidentes,
) -> Vec<Atencion> {
    let mut proximas: Vec<&Llegada> = llegadas.iter().collect();
    proximas.sort_by(|a, b| a.t.total_cmp(&b.t));
    let mut libres = vec![0.0_f64; unidades];
    let (mut cola, mut atendidas, mut siguiente): (Vec<&Llegada>, Vec<Atencion>, usize) = (Vec::new(), Vec::new(), 0);
    while atendidas.len() < proximas.len() {
        let Some((unidad, &libre)) = libres.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)) else { break };
        let mut ahora = libre;
        if cola.is_empty() { ahora = ahora.max(proximas[siguiente].t); }
        while siguiente < proximas.len() && proximas[siguiente].t <= ahora {
            cola.push(proximas[siguiente]);
            siguiente += 1;
        }
        let pendientes: Vec<Incidente> = cola.iter().map(|l| l.incidente.clone()).collect();
        let Some((elegido, _)) = orden.priorizar(&pendientes).into_iter().next() else { break };
        let Some(posicion) = cola.iter().position(|l| l.incidente.id == elegido) else { break };
        let llegada = cola.remove(posicion);
        atendidas.push(Atencion { incidente: elegido, gravedad: llegada.incidente.gravedad, espera_s: ahora - llegada.t });
        libres[unidad] = ahora + servicio_s;
    }
    atendidas
}

pub fn resumir(atenciones: &[Atencion]) -> Option<Resumen> {
    if atenciones.is_empty() { return None; }
    let n = atenciones.len() as f64;
    let peso: f64 = atenciones.iter().map(|a| f64::from(a.gravedad)).sum();
    let ponderada: f64 = atenciones.iter().map(|a| f64::from(a.gravedad) * a.espera_s).sum();
    Some(Resumen {
        espera_media_s: atenciones.iter().map(|a| a.espera_s).sum::<f64>() / n,
        espera_ponderada_s: ponderada / peso,
    })
}
