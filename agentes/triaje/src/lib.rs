//! E6 · Priorización clínica estable, cartera aproximada explícita y revisión de planes.
mod aproximado;
mod cola_emergencias;
pub mod comparacion;
pub mod mochila;
pub mod priorizador_base;
mod rechazo;
mod validacion;
pub use aproximado::{ConfiguracionTriaje, EvaluacionTriaje, PriorizadorAproximado};
pub use mochila::{Cartera, ErrorDeTriajeAproximado, Estimacion};

use cola_emergencias::ColaEmergencias;
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje};
pub use priorizador_base::PriorizadorBase;
use std::cmp::Reverse;

#[derive(Default)]
pub struct Triaje {
    cola: ColaEmergencias,
    config: Option<ConfiguracionTriaje>,
    revision: rechazo::RevisionDePlanes,
    cartera: Option<Cartera>,
    error: Option<ErrorDeTriajeAproximado>,
}

impl Triaje {
    pub fn configurado(config: ConfiguracionTriaje) -> Self {
        Self { config: Some(config), ..Self::default() }
    }
    pub fn cartera(&self) -> Option<&Cartera> {
        self.cartera.as_ref()
    }
    pub fn ultimo_error(&self) -> Option<&ErrorDeTriajeAproximado> {
        self.error.as_ref()
    }
    fn prioridades(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let cola = self.cola.cola_cronologica();
        let mut orden = PriorizadorBase::nuevo(ctx.doctrina).priorizar(&cola);
        self.error = None;
        self.cartera = None;
        if let Some(config) = &self.config {
            match PriorizadorAproximado::nuevo(ctx.doctrina, config).evaluar(&cola) {
                Ok(e) => {
                    orden = e.orden;
                    self.cartera = Some(e.cartera);
                }
                Err(e) => self.error = Some(e),
            }
        }
        // Rotar sólo dentro de la misma prioridad clínica; conservar el orden estable restante.
        let bases: std::collections::BTreeMap<_, _> =
            cola.iter().map(|i| (i.id.clone(), ctx.doctrina.prioridad_base(i))).collect();
        orden.sort_by_key(|(id, _)| (Reverse(bases[id]), self.revision.veces(id)));
        self.cola.publicar_orden(orden, ctx.doctrina)
    }
}

impl Agente for Triaje {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("triaje")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadEn { .. }
                | Evento::CamasDisponibles { .. }
                | Evento::PlanPropuesto { .. }
                | Evento::PlanRechazado { .. }
                | Evento::PlanAprobado { .. }
                | Evento::PlanInvalidado { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        if validacion::validar_instante(entrada.t).is_err() {
            return Vec::new();
        }
        match &entrada.evento {
            Evento::PlanPropuesto { plan } => {
                self.revision.propuesto(plan);
                return Vec::new();
            }
            Evento::PlanAprobado { plan_id } | Evento::PlanInvalidado { plan_id, .. } => {
                self.revision.aprobar(*plan_id);
                return Vec::new();
            }
            Evento::PlanRechazado { plan_id, .. } => {
                return if self.revision.rechazar(*plan_id) { self.prioridades(ctx) } else { Vec::new() };
            }
            _ => {}
        }
        let Evento::IncidenteReportado { incidente } = &entrada.evento else {
            return Vec::new();
        };
        let span = tracing::info_span!("triaje", t = entrada.t, origen = %entrada.origen);
        let _entrada = span.enter();
        let validacion = validacion::validar_instante(entrada.t)
            .and_then(|()| validacion::prioridad_validada(incidente, ctx.doctrina));
        if let Err(error) = validacion {
            tracing::warn!(incidente = %incidente.id, t = entrada.t, %error, "reporte rechazado");
            return Vec::new();
        }
        if !self.cola.registrar(incidente.clone(), entrada.t) {
            tracing::debug!(incidente = %incidente.id, "reporte duplicado ignorado");
            return Vec::new();
        }
        self.prioridades(ctx)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Triaje::default();
        for json in [
            r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
            r#"{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}"#,
            r#"{"ev":"CamasDisponibles","clinica":"CLI-1","libres":{"UCI":1,"EMERG":1,"GEN":1}}"#,
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(r#"{"ev":"LlamadaDescartada","motivo":"falsa"}"#)));
    }

    #[test]
    fn criterios_de_aceptacion() {
        let casos = vec![
            Estimacion { id: lima_contratos::IncidenteId::nuevo("corto"), costo: 1, valor: 2 },
            Estimacion { id: lima_contratos::IncidenteId::nuevo("grande"), costo: 100, valor: 199 },
        ];
        let cartera = mochila::aproximar(&casos, 100).unwrap();
        assert_eq!(cartera.valor, 199, "el greedy solo no basta: criterios completos en tests/H3 y H5");
    }
}
