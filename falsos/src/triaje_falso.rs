use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje};

/// Hace de E6: prioriza cada incidente con la prioridad base de la doctrina, en orden de llegada.
#[derive(Default)]
pub struct TriajeFalso { atendidos: u32 }

impl Agente for TriajeFalso {
    fn id(&self) -> AgenteId { AgenteId::nuevo("triaje-falso") }

    fn escucha(&self, evento: &Evento) -> bool { matches!(evento, Evento::IncidenteReportado { .. }) }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let Evento::IncidenteReportado { incidente } = &entrada.evento else { return Vec::new() };
        self.atendidos += 1;
        let base = ctx.doctrina.prioridad_base(incidente);
        vec![Evento::PrioridadIncidente {
            id: incidente.id.clone(),
            prioridad_base: base,
            prioridad: f32::from(base) / 5.0,
            orden: self.atendidos,
        }]
    }
}
