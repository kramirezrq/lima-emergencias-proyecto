//! Falla de transporte declarada por el escenario: pierde GPS, no inventa posiciones.
use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje};
use lima_simulador::Falla;

pub(crate) struct PerdidaGps {
    pub agente: Box<dyn Agente + Send>,
    pub fallas: Vec<Falla>,
}
impl PerdidaGps {
    fn entregar(&self, eventos: Vec<Evento>, t: f64) -> Vec<Evento> {
        eventos
            .into_iter()
            .filter(|e| match e {
                Evento::UnidadEn { unidad, .. } => !self.fallas.iter().any(|f| {
                    f.unidad.as_deref() == Some(&unidad.0) && t >= f.t && f.hasta_s.is_none_or(|fin| t < fin)
                }),
                _ => true,
            })
            .collect()
    }
}
impl Agente for PerdidaGps {
    fn id(&self) -> AgenteId {
        self.agente.id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.agente.escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let e = self.agente.manejar(m, ctx);
        self.entregar(e, ctx.ahora_s)
    }
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let e = self.agente.al_tick(ctx);
        self.entregar(e, ctx.ahora_s)
    }
}
