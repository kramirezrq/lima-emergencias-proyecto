use crate::{viaje::Viaje, Bomberos, ErrorBomberos, PlanificadorBomberos};
use lima_contratos::*;

impl Bomberos {
    pub(crate) fn iniciar(
        &mut self,
        incidente: &IncidenteId,
        ctx: &Contexto,
    ) -> Result<Vec<Evento>, ErrorBomberos> {
        let propia = self.unidad.clone().ok_or(ErrorBomberos::SinUnidad)?;
        let (reporte, origen) = {
            let control = self.central()?;
            let unidad = control
                .unidades
                .get(&propia)
                .ok_or_else(|| ErrorBomberos::UnidadDesconocida(propia.0.clone()))?;
            if unidad.incidente.as_ref() == Some(incidente)
                || control.atendidas.contains(&(propia.clone(), incidente.clone()))
            {
                return Ok(Vec::new());
            }
            if !unidad.disponible {
                return Err(ErrorBomberos::UnidadIndisponible(propia.0.clone()));
            }
            if unidad.incidente.is_some() {
                return Err(ErrorBomberos::UnidadOcupada(propia.0.clone()));
            }
            let reporte = control
                .incidentes
                .get(incidente)
                .ok_or_else(|| ErrorBomberos::IncidenteDesconocido(incidente.0.clone()))?;
            (reporte.clone(), unidad.unidad.nodo)
        };
        let pedidas = ctx.doctrina.demanda_para(&reporte).get(&TipoUnidad::Bomberos).copied().unwrap_or(0);
        if pedidas == 0 {
            return Err(ErrorBomberos::SinDemanda);
        }
        let ruta = PlanificadorBomberos
            .intentar_ruta(ctx.mapa, origen, reporte.nodo)?
            .ok_or(ErrorBomberos::SinRuta)?;
        let viaje = Viaje::nuevo(ctx.mapa, &ruta, ctx.ahora_s)?;
        {
            let mut control = self.central()?;
            if !control.reservar(&propia, incidente, pedidas)? {
                return Ok(Vec::new());
            }
            control.cerrar_lote(incidente)?;
        }
        self.viaje = Some(viaje);
        self.avanzar(ctx)
    }
}
