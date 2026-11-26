use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Incidente, IncidenteId};

/// Referencia para comparar: atiende en orden de llegada, que es el orden de la cola.
pub struct PriorizadorFifo;

impl PriorizadorDeIncidentes for PriorizadorFifo {
    fn priorizar(&self, cola: &[Incidente]) -> Vec<(IncidenteId, f32)> {
        let total = cola.len().max(1) as f32;
        cola.iter().enumerate().map(|(i, inc)| (inc.id.clone(), 1.0 - i as f32 / total)).collect()
    }
}

/// Hace de E6 sin aproximación: mayor gravedad primero y, a igual gravedad, el que llegó antes.
pub struct PriorizadorPorGravedad;

impl PriorizadorDeIncidentes for PriorizadorPorGravedad {
    fn priorizar(&self, cola: &[Incidente]) -> Vec<(IncidenteId, f32)> {
        let mut orden: Vec<&Incidente> = cola.iter().collect();
        orden.sort_by(|a, b| b.gravedad.cmp(&a.gravedad));
        orden.into_iter().map(|inc| (inc.id.clone(), f32::from(inc.gravedad) / 5.0)).collect()
    }
}
