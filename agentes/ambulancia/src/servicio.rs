use crate::{AEstrella, Ambulancia, ErrorAmbulancia, Etapa, Viaje};
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::*;

impl Ambulancia {
    pub(crate) fn asignar(
        &mut self,
        id: &IncidenteId,
        tipo: Option<TipoAmbulancia>,
        plan: Option<PlanId>,
        ctx: &Contexto,
    ) -> Result<(), ErrorAmbulancia> {
        if tipo.is_none() {
            tracing::warn!(unidad = %self.unidad, "asignación sin tipo de ambulancia");
        }
        let incidente = self.incidentes.get(id).ok_or(ErrorAmbulancia::IncidenteDesconocido)?.clone();
        let ruta = AEstrella.ruta(ctx.mapa, self.nodo, incidente.nodo).ok_or(ErrorAmbulancia::SinRuta)?;
        let viaje = Viaje::nuevo(ctx.mapa, &ruta, ctx.ahora_s).ok_or(ErrorAmbulancia::SinRuta)?;
        self.incidente = Some(incidente);
        self.tipo = tipo;
        self.plan = plan;
        self.etapa = Etapa::Herido;
        self.viaje = Some(viaje);
        self.reserva = None;
        self.confirmadas.clear();
        self.ultima_posicion_s = f64::NEG_INFINITY;
        Ok(())
    }
    pub(crate) fn avanzar(&mut self, ctx: &Contexto) -> Vec<Evento> {
        if self.etapa == Etapa::EsperaCama {
            // Una cama anunciada como libre no equivale a una reserva.
            let Some(clinica) = self.reserva.as_ref() else {
                return Vec::new();
            };
            if !self.confirmadas.contains(clinica) {
                return Vec::new();
            }
            let Some(destino) = ctx.mapa.clinicas.iter().find(|c| &c.id == clinica) else {
                return Vec::new();
            };
            let Some(ruta) = AEstrella.ruta(ctx.mapa, self.nodo, destino.nodo) else {
                return Vec::new();
            };
            self.viaje = Viaje::nuevo(ctx.mapa, &ruta, ctx.ahora_s);
            self.etapa = Etapa::Clinica;
        }
        let Some(viaje) = &self.viaje else {
            return Vec::new();
        };
        // Viaje conserva el origen: nodo solo cambia al terminar el tramo completo.
        let (nodo, restante_m) = viaje.posicion(ctx.ahora_s, self.nodo);
        if restante_m > 0.0 && ctx.ahora_s - self.ultima_posicion_s < 5.0 {
            return Vec::new();
        }
        self.ultima_posicion_s = ctx.ahora_s;
        let mut salida = vec![Evento::UnidadEn { unidad: self.unidad.clone(), nodo, restante_m }];
        tracing::info!(unidad = %self.unidad, nodo = nodo.0, restante_m, "posición");
        if restante_m > 0.0 {
            return salida;
        }
        self.nodo = nodo;
        self.viaje = None;
        if self.etapa == Etapa::Herido {
            self.etapa = Etapa::EsperaCama;
            salida.extend(self.solicitar_cama());
        } else {
            self.etapa = Etapa::Libre;
            self.incidente = None;
            self.reserva = None;
            self.confirmadas.clear();
            self.plan = None;
        }
        salida
    }
}
