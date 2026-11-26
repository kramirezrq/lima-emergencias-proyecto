use crate::Despachador;
use lima_contratos::*;

impl Agente for Despachador {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("despachador")
    }

    fn escucha(&self, e: &Evento) -> bool {
        matches!(
            e,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadEn { .. }
                | Evento::UnidadAveriada { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
                | Evento::CamasDisponibles { .. }
                | Evento::PrioridadIncidente { .. }
                | Evento::PlanAprobado { .. }
                | Evento::PlanRechazado { .. }
                | Evento::PlanInvalidado { .. }
                | Evento::UnidadSinSenal { .. }
                | Evento::SenalRecuperada { .. }
                | Evento::OrdenSinRespuesta { .. }
                | Evento::OrdenConfirmada { .. }
                | Evento::ReporteDeCampo { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        if ctx.doctrina.validar().is_err() {
            return vec![];
        }
        let mut salida = vec![];
        if self.gestionar_plan(&entrada.evento, ctx, &mut salida) {
            return salida;
        }
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => {
                self.registrar_incidente(incidente, &mut salida);
            }
            Evento::PrioridadIncidente {
                id,
                prioridad,
                orden,
                ..
            } => {
                if !prioridad.is_finite() {
                    return salida;
                }
                self.prioridades.insert(id.clone(), (*prioridad, *orden));
            }
            e => self.observar(e, ctx, &mut salida),
        }
        self.proponer(ctx, &mut salida);
        salida
    }
}

impl Despachador {
    fn observar(&mut self, e: &Evento, ctx: &Contexto, salida: &mut Vec<Evento>) {
        match e {
            Evento::UnidadEn { unidad, nodo, .. } | Evento::SenalRecuperada { unidad, nodo } => {
                if let Some(u) = self.flota.get_mut(unidad) {
                    u.nodo = *nodo;
                }
                self.sin_senal.remove(unidad);
            }
            Evento::UnidadSinSenal { unidad, .. } => {
                self.sin_senal.insert(unidad.clone());
                self.bloquear(unidad, salida);
            }
            Evento::OrdenSinRespuesta {
                unidad, incidente, ..
            } => {
                self.sin_acuse.insert(unidad.clone(), incidente.clone());
                self.bloquear(unidad, salida);
            }
            Evento::OrdenConfirmada {
                unidad, incidente, ..
            } => {
                if self.sin_acuse.get(unidad) == Some(incidente) {
                    self.sin_acuse.remove(unidad);
                }
            }
            Evento::UnidadAveriada { unidad, .. } => {
                self.averiadas.insert(unidad.clone());
                self.bloquear(unidad, salida);
            }
            Evento::ReporteDeCampo {
                unidad,
                categoria: CategoriaRadio::Averia,
                detalle,
                confianza,
                ..
            } if confianza.is_finite()
                && *confianza >= ctx.doctrina.enlace.confianza_min
                && !detalle.trim_start().starts_with("DUDOSO:") =>
            {
                self.averiadas.insert(unidad.clone());
                self.bloquear(unidad, salida);
            }
            _ => {}
        }
    }
}
