//! Arma los eventos que publica E9. Junta las clínicas que cambiaron y, al cerrar, agrega un
//! solo `CamasDisponibles` por clínica, después de los demás eventos.
use crate::red::RedDeClinicas;
use lima_contratos::{CamaId, ClinicaId, Evento, IncidenteId};
use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct Salida {
    eventos: Vec<Evento>,
    cambiadas: BTreeSet<ClinicaId>,
}

impl Salida {
    pub fn cama_reservada(&mut self, clinica: &ClinicaId, cama: &CamaId, incidente: &IncidenteId) {
        self.eventos.push(Evento::CamaReservada {
            clinica: clinica.clone(),
            cama: cama.clone(),
            incidente: incidente.clone(),
        });
    }

    pub fn derivacion(&mut self, de: &ClinicaId, a: &ClinicaId, motivo: String) {
        self.eventos.push(Evento::Derivacion { de: de.clone(), a: a.clone(), motivo });
    }

    /// Marca que las camas de la clínica cambiaron: se republica `CamasDisponibles` al cerrar.
    pub fn cambio(&mut self, clinica: &ClinicaId) {
        self.cambiadas.insert(clinica.clone());
    }

    /// Todas las clínicas cambiaron (por ejemplo, al arrancar o al restaurar).
    pub fn todas(&mut self, red: &RedDeClinicas) {
        self.cambiadas.extend(red.iter().map(|c| c.id.clone()));
    }

    /// Cierra la salida: eventos en orden y luego un `CamasDisponibles` por clínica cambiada,
    /// en el orden de la red (estable).
    pub fn cerrar(mut self, red: &RedDeClinicas) -> Vec<Evento> {
        for c in red.iter().filter(|c| self.cambiadas.contains(&c.id)) {
            self.eventos.push(Evento::CamasDisponibles { clinica: c.id.clone(), libres: c.camas.libres() });
        }
        self.eventos
    }
}
