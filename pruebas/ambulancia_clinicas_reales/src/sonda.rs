use agente_clinicas::{Clinicas, Paciente, Reserva};
use lima_contratos::*;
use std::sync::{Arc, Mutex};
pub struct Sonda<T>(pub Arc<Mutex<T>>);
impl<T: Agente> Agente for Sonda<T> {
    fn id(&self) -> AgenteId {
        self.0.lock().unwrap().id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.0.lock().unwrap().escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        self.0.lock().unwrap().manejar(m, c)
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        self.0.lock().unwrap().al_tick(c)
    }
}
pub type Historial = Arc<Mutex<Vec<(f64, Option<Reserva>)>>>;
pub struct SondaClinicas {
    pub real: Arc<Mutex<Clinicas>>,
    pub historial: Historial,
}
impl SondaClinicas {
    fn observar(&self, t: f64) {
        let p = Paciente { incidente: IncidenteId::nuevo("INC-REAL-1"), unidad: UnidadId::nuevo("AMB-01") };
        let reserva = self.real.lock().unwrap().estado().and_then(|e| e.libro.de(&p)).cloned();
        let mut h = self.historial.lock().unwrap();
        if h.last().is_none_or(|(_, anterior)| *anterior != reserva) {
            h.push((t, reserva));
        }
    }
}
impl Agente for SondaClinicas {
    fn id(&self) -> AgenteId {
        self.real.lock().unwrap().id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.real.lock().unwrap().escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        let salida = self.real.lock().unwrap().manejar(m, c);
        self.observar(c.ahora_s);
        salida
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        let salida = self.real.lock().unwrap().al_tick(c);
        self.observar(c.ahora_s);
        salida
    }
}
