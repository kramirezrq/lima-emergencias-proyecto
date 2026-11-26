use crate::doctrina::Doctrina;
use crate::evento::{Evento, Mensaje};
use crate::ids::AgenteId;
use crate::mapa::MapaDeLima;

/// Lo que el simulador le da al agente en cada llamada.
pub struct Contexto<'a> {
    /// Segundos de simulación.
    pub ahora_s: f64,
    pub mapa: &'a MapaDeLima,
    pub doctrina: &'a Doctrina,
}

/// Todo agente (E1 a E10) implementa este trait. Es una máquina de estados sin tokio:
/// recibe un mensaje, devuelve los eventos que publica. El simulador les pone `t` y `origen`.
pub trait Agente {
    fn id(&self) -> AgenteId;

    /// Filtro de suscripción; por defecto escucha todo.
    fn escucha(&self, _evento: &Evento) -> bool { true }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento>;

    /// Se llama cada `tick_s` segundos de simulación (por ejemplo, para publicar `UnidadEn`).
    fn al_tick(&mut self, _ctx: &Contexto) -> Vec<Evento> { Vec::new() }
}
