//! Estrategia del Hito 1: implementa el puerto oficial sin infraestructura.
use crate::validacion::prioridad_validada;
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Doctrina, Incidente, IncidenteId};
use std::cmp::Reverse;

/// Linea base reemplazable por la aproximacion del Hito 3.
///
/// Omite entradas fuera del dominio válido; el agente registra sus errores.
/// Los empates conservan el orden de entrada. El agente suministra
/// incidentes por instante de llegada y, ante igual instante, por ID.
pub struct PriorizadorBase<'a> {
    doctrina: &'a Doctrina,
}

impl<'a> PriorizadorBase<'a> {
    pub fn nuevo(doctrina: &'a Doctrina) -> Self {
        Self { doctrina }
    }
}

impl PriorizadorDeIncidentes for PriorizadorBase<'_> {
    fn priorizar(&self, cola: &[Incidente]) -> Vec<(IncidenteId, f32)> {
        let mut puntuados: Vec<_> = cola
            .iter()
            .filter_map(|incidente| {
                prioridad_validada(incidente, self.doctrina)
                    .ok()
                    .map(|base| (incidente, base))
            })
            .collect();

        // sort_by_key es estable: dos bases iguales conservan el orden recibido.
        puntuados.sort_by_key(|(_, base)| Reverse(*base));
        puntuados
            .into_iter()
            .map(|(incidente, base)| (incidente.id.clone(), f32::from(base) / 5.0))
            .collect()
    }
}
