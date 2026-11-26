use crate::Serenazgo;
use lima_contratos::{IncidenteId, UnidadId};

impl Serenazgo {
    /// Confirmación local de fin de atención, sólo tras llegar; no la infiere del GPS.
    pub fn finalizar_atencion(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        if self.reservas.get(unidad) != Some(incidente)
            || !self.recorridos.get(unidad).is_some_and(|r| r.terminado())
        {
            return false;
        }
        self.reservas.remove(unidad);
        self.recorridos.remove(unidad);
        self.autorizadas.remove(unidad);
        self.atendidas.insert((unidad.clone(), incidente.clone()));
        if !self.reservas.values().any(|i| i == incidente) {
            self.finalizadas.insert(incidente.clone());
        }
        true
    }
}
