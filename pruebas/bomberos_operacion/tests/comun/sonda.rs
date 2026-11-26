use agente_bomberos::Bomberos;
use lima_contratos::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};
pub struct Vista {
    pub real: Arc<Mutex<Bomberos>>,
    pub falla: Option<f64>,
    pub ordenes: Arc<AtomicUsize>,
}
impl Agente for Vista {
    fn id(&self) -> AgenteId {
        self.real.lock().unwrap().id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.real.lock().unwrap().escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        if matches!(&m.evento,Evento::UnidadAsignada{unidad,..}if self.real.lock().unwrap().unidad_id()==Some(unidad))
        {
            self.ordenes.fetch_add(1, Ordering::SeqCst);
        }
        self.real.lock().unwrap().manejar(m, c)
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        let mut a = self.real.lock().unwrap();
        let mut salida = Vec::new();
        if self.falla.is_some_and(|t| c.ahora_s >= t) {
            self.falla = None;
            salida.extend(a.averiar("falla mecánica sintética por API").unwrap());
        }
        salida.extend(a.al_tick(c));
        salida
    }
}
pub struct Vigilar(pub Box<dyn Agente + Send>, pub Arc<AtomicUsize>);
impl Drop for Vigilar {
    fn drop(&mut self) {
        self.1.fetch_add(1, Ordering::SeqCst);
    }
}
impl Agente for Vigilar {
    fn id(&self) -> AgenteId {
        self.0.id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.0.escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        self.0.manejar(m, c)
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        self.0.al_tick(c)
    }
}
