//! Cómo reacciona la ambulancia a cada evento que escucha.
use crate::{Ambulancia, ErrorAmbulancia, Etapa};
use lima_contratos::*;

/// Una orden de asignación: se guarda si llega antes que el reporte de su incidente.
pub(crate) struct AsignacionPendiente {
    pub incidente: IncidenteId,
    pub tipo: Option<TipoAmbulancia>,
    pub plan: Option<PlanId>,
}

impl Ambulancia {
    pub(crate) fn al_derivar(&self, de: &ClinicaId, a: &ClinicaId, ctx: &Contexto) -> Vec<Evento> {
        let conocida = |id: &ClinicaId| ctx.mapa.clinicas.iter().any(|c| &c.id == id);
        if de == a || !conocida(de) || !conocida(a) {
            return Vec::new();
        }
        self.solicitar_cama()
    }

    /// El pedido es propio e idempotente para E9; sólo se confirma mientras esperamos cama.
    pub(crate) fn solicitar_cama(&self) -> Vec<Evento> {
        if self.etapa != Etapa::EsperaCama || self.reserva.is_some() {
            return Vec::new();
        }
        let Some(incidente) = self.incidente.as_ref() else {
            return Vec::new();
        };
        // Política de simulación de E1: gravedad 5 pide UCI; las demás, EMERG.
        vec![Evento::ReservaSolicitud {
            unidad: self.unidad.clone(),
            incidente: incidente.id.clone(),
            especialidad: if incidente.gravedad == 5 { Especialidad::Uci } else { Especialidad::Emerg },
            riesgo_vital: incidente.gravedad >= 4,
        }]
    }

    pub(crate) fn al_incidente(&mut self, incidente: &Incidente, ctx: &Contexto) {
        self.incidentes.insert(incidente.id.clone(), incidente.clone());
        let esperada = self.pendiente.take_if(|p| p.incidente == incidente.id);
        if let Some(orden) = esperada.filter(|_| self.etapa == Etapa::Libre) {
            self.pedir(orden, ctx);
        }
    }

    /// Solo atiende órdenes si está libre: un duplicado no reinicia el servicio.
    pub(crate) fn al_asignar(&mut self, orden: AsignacionPendiente, ctx: &Contexto) {
        if self.etapa == Etapa::Libre {
            self.pedir(orden, ctx);
        }
    }

    fn pedir(&mut self, orden: AsignacionPendiente, ctx: &Contexto) {
        match self.asignar(&orden.incidente, orden.tipo, orden.plan, ctx) {
            Ok(()) => {}
            Err(ErrorAmbulancia::IncidenteDesconocido) => {
                tracing::info!(incidente = %orden.incidente, "espera el reporte del incidente");
                self.pendiente = Some(orden);
            }
            Err(error) => tracing::warn!(%error, "asignación rechazada"),
        }
    }

    pub(crate) fn al_reservar(&mut self, clinica: &ClinicaId, incidente: &IncidenteId) {
        let actual = self.incidente.as_ref().is_some_and(|i| &i.id == incidente);
        if self.etapa != Etapa::EsperaCama || !actual || self.reserva.is_some() {
            return;
        }
        self.reserva = Some(clinica.clone());
        if self.regulador_automatico {
            self.confirmar_destino(clinica.clone());
        }
    }

    /// Libera la asignación del plan, pero una ambulancia averiada sigue averiada.
    pub(crate) fn al_invalidar(&mut self, plan_id: PlanId) {
        if self.pendiente.as_ref().is_some_and(|p| p.plan == Some(plan_id)) {
            self.pendiente = None;
        }
        if self.plan != Some(plan_id) {
            return;
        }
        if self.etapa != Etapa::Averiada {
            self.etapa = Etapa::Libre;
        }
        self.viaje = None;
        self.incidente = None;
        self.plan = None;
        self.reserva = None;
        self.confirmadas.clear();
    }
}
