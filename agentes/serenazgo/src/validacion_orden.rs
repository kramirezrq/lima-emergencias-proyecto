use crate::{grafo::Tramo, Serenazgo};
use lima_contratos::{Contexto, IncidenteId, NodoId, UnidadId};
impl Serenazgo {
    pub(crate) fn preparar_orden(
        &self,
        unidad: &UnidadId,
        incidente: &IncidenteId,
        autorizada: bool,
        ctx: &Contexto,
    ) -> Result<(NodoId, Vec<Tramo>), String> {
        let patrulla = self.flota.get(unidad).ok_or("unidad desconocida")?;
        let reporte = self.incidentes.get(incidente).ok_or("incidente desconocido")?;
        let rutas =
            self.rutas_del_incidente(unidad, incidente, ctx).ok_or("distrito sin acuerdo autorizado")?;
        if self.reserva_incompatible(unidad, incidente, autorizada) {
            return Err("unidad con asignación firme incompatible".into());
        }
        let (_, tramos) = rutas
            .detallada(ctx.mapa, patrulla.nodo, reporte.nodo)
            .map_err(|e| e.to_string())?
            .ok_or("sin ruta autorizada")?;
        Ok((patrulla.nodo, tramos))
    }
}
