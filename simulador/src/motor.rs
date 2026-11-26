use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorDeSimulacion {
    #[error("se superaron {0} mensajes: probable bucle de eventos")]
    Desbordado(usize),
}

enum Item { Mensaje(Mensaje), Tick }

const MAX_MENSAJES: usize = 100_000;

pub struct Simulador<'a> {
    mapa: &'a MapaDeLima,
    doctrina: &'a Doctrina,
    agentes: Vec<Box<dyn Agente>>,
    tick_s: f64,
    duracion_s: f64,
    cola: BTreeMap<(u64, u64), Item>,
    secuencia: u64,
    registro: Vec<Mensaje>,
}

fn en_ms(segundos: f64) -> u64 { (segundos * 1000.0).round().max(0.0) as u64 }

impl<'a> Simulador<'a> {
    pub fn nuevo(mapa: &'a MapaDeLima, doctrina: &'a Doctrina, tick_s: f64, duracion_s: f64) -> Self {
        Self { mapa, doctrina, agentes: Vec::new(), tick_s, duracion_s, cola: BTreeMap::new(), secuencia: 0, registro: Vec::new() }
    }

    pub fn registrar(&mut self, agente: Box<dyn Agente>) { self.agentes.push(agente); }

    /// Mete un mensaje de entrada en su instante `t`.
    pub fn inyectar(&mut self, mensaje: Mensaje) {
        let t = en_ms(mensaje.t);
        self.encolar(t, Item::Mensaje(mensaje));
    }

    fn encolar(&mut self, t_ms: u64, item: Item) {
        self.secuencia += 1;
        self.cola.insert((t_ms, self.secuencia), item);
    }

    /// Corre hasta `duracion_s` y devuelve todos los mensajes en orden.
    pub fn ejecutar(mut self) -> Result<Vec<Mensaje>, ErrorDeSimulacion> {
        let ticks = (self.duracion_s / self.tick_s).floor() as u64;
        for k in 0..=ticks { self.encolar(en_ms(k as f64 * self.tick_s), Item::Tick); }
        let limite = en_ms(self.duracion_s);
        while let Some(((t_ms, _), item)) = self.cola.pop_first() {
            if t_ms > limite { break; }
            let ahora_s = t_ms as f64 / 1000.0;
            let salidas = self.despachar(item, ahora_s);
            for mensaje in salidas { self.inyectar(mensaje); }
            if self.registro.len() > MAX_MENSAJES { return Err(ErrorDeSimulacion::Desbordado(MAX_MENSAJES)); }
        }
        Ok(self.registro)
    }

    fn despachar(&mut self, item: Item, ahora_s: f64) -> Vec<Mensaje> {
        let ctx = Contexto { ahora_s, mapa: self.mapa, doctrina: self.doctrina };
        let mut salidas = Vec::new();
        let mut publicar = |origen: String, eventos: Vec<Evento>| {
            salidas.extend(eventos.into_iter().map(|evento| Mensaje { t: ahora_s, origen: origen.clone(), evento }));
        };
        match item {
            Item::Tick => {
                for agente in self.agentes.iter_mut() { publicar(agente.id().0, agente.al_tick(&ctx)); }
            }
            Item::Mensaje(mensaje) => {
                for agente in self.agentes.iter_mut().filter(|a| a.escucha(&mensaje.evento)) {
                    publicar(agente.id().0, agente.manejar(&mensaje, &ctx));
                }
                self.registro.push(mensaje);
            }
        }
        salidas
    }
}
