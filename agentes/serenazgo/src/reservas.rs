use crate::Serenazgo;
use lima_contratos::{IncidenteId, UnidadId};

impl Serenazgo {
    pub(crate) fn reserva_incompatible(
        &self,
        unidad: &UnidadId,
        incidente: &IncidenteId,
        firme: bool,
    ) -> bool {
        self.reservas
            .get(unidad)
            .is_some_and(|actual| actual != incidente && (!firme || self.autorizadas.contains(unidad)))
    }

    /// La decisión válida de despacho sustituye sugerencias, nunca trabajo en ejecución.
    pub(crate) fn descartar_preselecciones(&mut self, unidad: &UnidadId, incidente: &IncidenteId) {
        let firmes = &self.autorizadas;
        self.reservas.retain(|id, actual| id == unidad || actual != incidente || firmes.contains(id));
    }
}
