use crate::bus::Bus;
use crate::error::ErrorDeEjecucion;
use crate::orden::en_ms;
use crate::tarea::correr;
use lima_contratos::{Agente, Doctrina, MapaDeLima, Mensaje};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Copy)]
pub struct Configuracion {
    pub tick_s: f64,
    pub duracion_s: f64,
    /// Tamaño de la bandeja de entrada de cada agente.
    pub capacidad_bandeja: usize,
    /// Tope de mensajes registrados, contra bucles de eventos.
    pub max_mensajes: usize,
}

impl Configuracion {
    pub fn nueva(tick_s: f64, duracion_s: f64) -> Self {
        Self { tick_s, duracion_s, capacidad_bandeja: 64, max_mensajes: 100_000 }
    }
}

/// Instante virtual: qué entradas llegan y si toca tick.
#[derive(Default)]
pub(crate) struct Instante {
    pub(crate) entradas: Vec<Mensaje>,
    pub(crate) tick: bool,
}

pub struct Ejecutor {
    mapa: Arc<MapaDeLima>,
    doctrina: Arc<Doctrina>,
    config: Configuracion,
    agentes: Vec<Box<dyn Agente + Send>>,
    entradas: Vec<Mensaje>,
}

impl Ejecutor {
    pub fn nuevo(mapa: Arc<MapaDeLima>, doctrina: Arc<Doctrina>, config: Configuracion) -> Self {
        Self { mapa, doctrina, config, agentes: Vec::new(), entradas: Vec::new() }
    }

    pub fn registrar(&mut self, agente: Box<dyn Agente + Send>) {
        self.agentes.push(agente);
    }

    /// Mete un mensaje de entrada en su instante `t`.
    pub fn inyectar(&mut self, mensaje: Mensaje) {
        self.entradas.push(mensaje);
    }

    /// Línea de tiempo virtual: entradas y ticks, ordenados por milisegundo.
    fn linea_de_tiempo(&mut self) -> BTreeMap<u64, Instante> {
        let mut lineas: BTreeMap<u64, Instante> = BTreeMap::new();
        let limite = en_ms(self.config.duracion_s);
        let ticks = (self.config.duracion_s / self.config.tick_s).floor() as u64;
        for k in 0..=ticks {
            lineas.entry(en_ms(k as f64 * self.config.tick_s)).or_default().tick = true;
        }
        for m in std::mem::take(&mut self.entradas) {
            let t = en_ms(m.t);
            if t <= limite {
                lineas.entry(t).or_default().entradas.push(m);
            }
        }
        lineas
    }

    fn lanzar(&mut self) -> (Bus, Vec<(String, JoinHandle<()>)>) {
        let (salida, respuestas) = mpsc::unbounded_channel();
        let (mut bandejas, mut tareas) = (Vec::new(), Vec::new());
        for agente in std::mem::take(&mut self.agentes) {
            let nombre = agente.id().0;
            let (envio, bandeja) = mpsc::channel(self.config.capacidad_bandeja.max(1));
            let tarea = tokio::spawn(correr(
                agente,
                bandeja,
                salida.clone(),
                self.mapa.clone(),
                self.doctrina.clone(),
            ));
            bandejas.push((nombre.clone(), envio));
            tareas.push((nombre, tarea));
        }
        (Bus::nuevo(bandejas, respuestas, self.config.max_mensajes), tareas)
    }

    /// Abre una ejecución persistente: el mismo bus y agentes sobreviven a cada paso humano.
    pub fn iniciar(mut self) -> Result<crate::EjecucionViva, ErrorDeEjecucion> {
        let c = self.config;
        if !c.tick_s.is_finite()
            || c.tick_s <= 0.0
            || !c.duracion_s.is_finite()
            || c.duracion_s < 0.0
            || c.duracion_s > 604_800.0
            || c.duracion_s / c.tick_s > 100_000.0
            || c.max_mensajes == 0
            || self.entradas.len() > c.max_mensajes
            || self.entradas.iter().any(|m| !m.t.is_finite() || m.t < 0.0)
        {
            return Err(ErrorDeEjecucion::TiempoInvalido("límites de ejecución".into()));
        }
        let lineas = self.linea_de_tiempo();
        let (bus, tareas) = self.lanzar();
        Ok(crate::EjecucionViva::nueva(bus, tareas, lineas, c))
    }

    /// Corre hasta `duracion_s` y devuelve el registro (sin ordenar; ver `ordenar_canonico`).
    /// Siempre apaga las tareas, también si hubo error.
    pub async fn ejecutar(mut self) -> Result<Vec<Mensaje>, ErrorDeEjecucion> {
        let lineas = self.linea_de_tiempo();
        let (mut bus, tareas) = self.lanzar();
        let resultado = recorrer(&mut bus, lineas).await;
        let registro = bus.apagar(tareas).await;
        resultado.and(registro)
    }
}

async fn recorrer(bus: &mut Bus, lineas: BTreeMap<u64, Instante>) -> Result<(), ErrorDeEjecucion> {
    for (t_ms, instante) in lineas {
        let ahora_s = t_ms as f64 / 1000.0;
        for m in instante.entradas {
            bus.publicar(m, ahora_s).await?;
        }
        bus.reposar().await?;
        if instante.tick {
            bus.tick(ahora_s).await?;
            bus.reposar().await?;
        }
    }
    Ok(())
}
