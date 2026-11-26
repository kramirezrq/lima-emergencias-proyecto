//! Estado local de incidentes; prepara la entrada cronologica para el puerto oficial.
use lima_contratos::{Doctrina, Evento, Incidente, IncidenteId};
use std::collections::BTreeMap;

struct Pendiente {
    incidente: Incidente,
    llegada_s: f64,
}

#[derive(Default)]
pub(crate) struct ColaEmergencias {
    pendientes: BTreeMap<IncidenteId, Pendiente>,
}

impl ColaEmergencias {
    /// Un reporte repetido no altera el incidente ni la hora de llegada originales.
    pub(crate) fn registrar(&mut self, incidente: Incidente, llegada_s: f64) -> bool {
        if self.pendientes.contains_key(&incidente.id) {
            return false;
        }
        self.pendientes.insert(incidente.id.clone(), Pendiente { incidente, llegada_s });
        true
    }

    /// El puerto no recibe tiempo: la entrada conserva FIFO en caso de igualdad.
    pub(crate) fn cola_cronologica(&self) -> Vec<Incidente> {
        let mut pendientes: Vec<_> = self.pendientes.values().collect();
        pendientes.sort_by(|a, b| {
            a.llegada_s.total_cmp(&b.llegada_s).then_with(|| a.incidente.id.cmp(&b.incidente.id))
        });
        pendientes.into_iter().map(|p| p.incidente.clone()).collect()
    }

    /// Transforma el orden calculado en eventos, sin asignar unidades concretas.
    pub(crate) fn publicar_orden(&self, orden: Vec<(IncidenteId, f32)>, doctrina: &Doctrina) -> Vec<Evento> {
        orden
            .into_iter()
            .enumerate()
            .filter_map(|(posicion, (id, prioridad))| {
                let pendiente = self.pendientes.get(&id)?;
                Some(Evento::PrioridadIncidente {
                    prioridad_base: doctrina.prioridad_base(&pendiente.incidente),
                    id,
                    prioridad,
                    orden: (posicion + 1) as u32,
                })
            })
            .collect()
    }
}
