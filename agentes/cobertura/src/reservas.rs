use crate::Cobertura;
use lima_contratos::{IncidenteId, UnidadId};

impl Cobertura {
    /// Orden de E5 todavía sin evidencia de ejecución por Serenazgo.
    pub(crate) fn orden_pendiente(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        if !self.unidades.contains_key(unidad)
            || self.liberadas.contains(&(unidad.clone(), incidente.clone()))
        {
            return false;
        }
        if self.confirmadas.contains(unidad) || self.en_recorrido.contains(unidad) {
            return false;
        }
        self.pendientes.insert(unidad.clone(), incidente.clone()).as_ref() != Some(incidente)
    }

    pub(crate) fn confirmar_orden(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        if !self.unidades.contains_key(unidad)
            || self.liberadas.contains(&(unidad.clone(), incidente.clone()))
        {
            return false;
        }
        let distinta = self.ocupadas.get(unidad).is_some_and(|i| i != incidente);
        if distinta && (self.confirmadas.contains(unidad) || self.en_recorrido.contains(unidad)) {
            return false;
        }
        let descartadas = self.descartar_sugerencias(unidad, incidente);
        let anterior = self.ocupadas.insert(unidad.clone(), incidente.clone());
        let nueva = self.confirmadas.insert(unidad.clone());
        descartadas || anterior.as_ref() != Some(incidente) || nueva
    }

    fn descartar_sugerencias(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        let borrar: Vec<_> = self
            .ocupadas
            .iter()
            .filter(|(id, actual)| {
                !self.confirmadas.contains(*id)
                    && ((*id != unidad && *actual == incidente) || (*id == unidad && *actual != incidente))
            })
            .map(|(id, actual)| (id.clone(), actual.clone()))
            .collect();
        for (id, actual) in &borrar {
            self.ocupadas.remove(id);
            self.descartadas.insert((id.clone(), actual.clone()));
        }
        !borrar.is_empty()
    }
}
