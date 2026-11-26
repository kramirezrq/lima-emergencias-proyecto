use agente_policia::Policia;
use lima_contratos::*;
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug)]
pub struct Recepcion {
    pub origen: String,
    pub cerrada: bool,
    pub evento: Evento,
}
pub struct Replica {
    pub nombre: String,
    pub real: Arc<Mutex<Policia>>,
    pub recibos: Arc<Mutex<Vec<Recepcion>>>,
}
impl Agente for Replica {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.nombre)
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.real.lock().unwrap().escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        let mut p = self.real.lock().unwrap();
        let salida = p.manejar(m, c);
        if matches!(m.evento, Evento::CalleCerrada { .. } | Evento::CalleReabierta { .. }) {
            self.recibos.lock().unwrap().push(Recepcion {
                origen: m.origen.clone(),
                cerrada: p.transito().esta_cerrada(AristaId(0)),
                evento: m.evento.clone(),
            });
        }
        salida
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        self.real.lock().unwrap().al_tick(c)
    }
}
