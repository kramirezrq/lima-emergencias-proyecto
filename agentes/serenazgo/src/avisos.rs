use crate::Serenazgo;
use lima_contratos::{IncidenteId, UnidadId};

/// Diagnóstico operacional; no convierte un fallo de ruta en una avería o una orden del bus.
#[derive(Debug, Clone, PartialEq)]
pub struct AvisoOrden {
    pub unidad: UnidadId,
    pub incidente: IncidenteId,
    pub causa: String,
    pub t_s: f64,
}
impl Serenazgo {
    pub fn ultimo_aviso(&self) -> Option<&AvisoOrden> {
        self.aviso.as_ref()
    }
    pub fn tomar_aviso(&mut self) -> Option<AvisoOrden> {
        self.aviso.take()
    }
    pub(crate) fn avisar_orden(
        &mut self,
        unidad: &UnidadId,
        incidente: &IncidenteId,
        causa: String,
        t_s: f64,
    ) {
        if self
            .aviso
            .as_ref()
            .is_some_and(|a| a.unidad == *unidad && a.incidente == *incidente && a.causa == causa)
        {
            return;
        }
        tracing::warn!(unidad=%unidad,incidente=%incidente,causa=%causa,t_s,"orden_no_ejecutable");
        self.aviso = Some(AvisoOrden { unidad: unidad.clone(), incidente: incidente.clone(), causa, t_s });
    }
}
