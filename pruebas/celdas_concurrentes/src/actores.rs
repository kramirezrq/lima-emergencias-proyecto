use lima_contratos::*;
use std::sync::{Arc, Mutex};
/// Observador que delega todo al agente real; nombre distinto para réplicas, no cambia salidas.
pub struct Sonda<T> {
    pub real: Arc<Mutex<T>>,
    pub nombre: String,
}
impl<T: Agente> Agente for Sonda<T> {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.nombre)
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.real.lock().unwrap().escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        self.real.lock().unwrap().manejar(m, c)
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        self.real.lock().unwrap().al_tick(c)
    }
}
/// Productor de entradas del banco: no reserva camas ni calcula prioridades.
pub struct Entrada {
    pub nombre: String,
    pub evento: Option<Evento>,
}
impl Agente for Entrada {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.nombre)
    }
    fn escucha(&self, _: &Evento) -> bool {
        false
    }
    fn manejar(&mut self, _: &Mensaje, _: &Contexto) -> Vec<Evento> {
        vec![]
    }
    fn al_tick(&mut self, _: &Contexto) -> Vec<Evento> {
        self.evento.take().into_iter().collect()
    }
}
