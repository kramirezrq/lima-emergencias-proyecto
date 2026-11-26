//! E5: flujo máximo propio, doctrina y aprobación explícita; sin rutas ni cambios de contratos.
mod agente;
mod error;
mod estado;
mod flujo;
mod planes;
mod planificador;
mod politica;
mod red;

pub use error::ErrorDespacho;
use lima_contratos::*;
pub use planificador::PlanificadorDespacho;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Despachador {
    flota: BTreeMap<UnidadId, Unidad>,
    incidentes: BTreeMap<IncidenteId, Incidente>,
    prioridades: BTreeMap<IncidenteId, (f32, u32)>,
    averiadas: BTreeSet<UnidadId>,
    sin_senal: BTreeSet<UnidadId>,
    sin_acuse: BTreeMap<UnidadId, IncidenteId>,
    aprobados: BTreeMap<PlanId, Plan>,
    candidato: Option<Plan>,
    ultima_propuesta: Option<Plan>,
    secuencia: u32,
}

impl Despachador {
    /// La identidad, tipo y posición inicial de cada unidad vienen de una flota explícita.
    pub fn nuevo(unidades: Vec<Unidad>) -> Result<Self, ErrorDespacho> {
        let mut flota = BTreeMap::new();
        for u in unidades {
            if u.id.0.trim().is_empty() {
                return Err(ErrorDespacho::UnidadSinId);
            }
            let id = u.id.clone();
            if flota.insert(id.clone(), u).is_some() {
                return Err(ErrorDespacho::UnidadDuplicada(id));
            }
        }
        Ok(Self {
            flota,
            ..Self::default()
        })
    }

    pub fn plan_pendiente(&self) -> Option<&Plan> {
        self.candidato.as_ref()
    }
}
