//! E8 simulado: el Comandante que aprueba todo plan propuesto.
//!
//! En el sistema real el plan lo aprueba una persona desde Águila (DS 115-2025-PCM, art. 28.11).
//! Aquí se aprueba solo, para poder probar a E5 y a las unidades sin consola.
use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje};

#[derive(Default)]
pub struct ComandanteSimulado;

impl Agente for ComandanteSimulado {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("comandante-simulado")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(evento, Evento::PlanPropuesto { .. })
    }

    fn manejar(&mut self, entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> {
        let Evento::PlanPropuesto { plan } = &entrada.evento else {
            return Vec::new();
        };
        vec![Evento::PlanAprobado {
            plan_id: plan.plan_id,
        }]
    }
}
