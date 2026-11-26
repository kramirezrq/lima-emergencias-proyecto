use super::{doctrina, mapa, patrulla, robo};
use agente_policia::{Policia, ReplicaPolicial};
use lima_adaptadores_canales_tokio::{Configuracion, Ejecutor};
use lima_contratos::*;
use lima_simulador::ComandanteSimulado;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

pub enum Receptor {
    Nuevo(ReplicaPolicial),
    Anterior(Box<Policia>),
}
struct Sonda {
    nombre: String,
    real: Arc<Mutex<Receptor>>,
    retirados: Arc<AtomicUsize>,
    recibidas: Arc<AtomicUsize>,
}
impl Drop for Sonda {
    fn drop(&mut self) {
        self.retirados.fetch_add(1, Ordering::SeqCst);
    }
}
impl Agente for Sonda {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.nombre)
    }
    fn escucha(&self, e: &Evento) -> bool {
        match &*self.real.lock().unwrap() {
            Receptor::Nuevo(r) => r.escucha(e),
            Receptor::Anterior(r) => r.escucha(e),
        }
    }
    fn manejar(&mut self, m: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        if m.origen == "policia"
            && matches!(m.evento, Evento::UnidadEn { .. } | Evento::UnidadAveriada { .. })
        {
            self.recibidas.fetch_add(1, Ordering::SeqCst);
        }
        match &mut *self.real.lock().unwrap() {
            Receptor::Nuevo(r) => r.manejar(m, ctx),
            Receptor::Anterior(r) => r.manejar(m, ctx),
        }
    }
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        match &mut *self.real.lock().unwrap() {
            Receptor::Nuevo(r) => r.al_tick(ctx),
            Receptor::Anterior(r) => r.al_tick(ctx),
        }
    }
}
pub struct Corrida {
    pub log: Vec<Mensaje>,
    pub replicas: Vec<Arc<Mutex<Receptor>>>,
    pub retirados: usize,
    pub recibidas: Vec<Arc<AtomicUsize>>,
}
pub async fn ejecutar(
    cap: usize,
    invertido: bool,
    productor: bool,
    anterior: bool,
    duracion: f64,
) -> Corrida {
    let flota = vec![patrulla("PAT-01", 0), patrulla("PAT-02", 0)];
    let mut cfg = Configuracion::nueva(1.0, duracion);
    cfg.capacidad_bandeja = cap;
    let mut e = Ejecutor::nuevo(Arc::new(mapa()), Arc::new(doctrina()), cfg);
    let mut actores: Vec<Box<dyn Agente + Send>> = vec![
        Box::new(agente_despachador::Despachador::nuevo(flota.clone()).unwrap()),
        Box::new(ComandanteSimulado),
    ];
    if productor {
        actores.push(Box::new(Policia::con_patrullas(&flota).con_averia(
            "PAT-01",
            20.0,
            "avería inyectada en la patrulla real",
        )));
    }
    let retirados = Arc::new(AtomicUsize::new(0));
    let mut replicas = Vec::new();
    let mut recibidas = Vec::new();
    for n in 0..5 {
        let nombre = format!("replica-policia-{n}");
        let real = Arc::new(Mutex::new(if anterior {
            Receptor::Anterior(Box::default())
        } else {
            Receptor::Nuevo(ReplicaPolicial::nueva(&nombre).unwrap())
        }));
        let cuenta = Arc::new(AtomicUsize::new(0));
        recibidas.push(cuenta.clone());
        replicas.push(real.clone());
        actores.push(Box::new(Sonda { nombre, real, retirados: retirados.clone(), recibidas: cuenta }));
    }
    if invertido {
        actores.reverse();
    }
    for a in actores {
        e.registrar(a);
    }
    e.inyectar(Mensaje { t: 1.0, origen: "entrada-incidente-simulada".into(), evento: robo("RPL-1", 11) });
    let log = tokio::time::timeout(std::time::Duration::from_secs(60), e.ejecutar()).await.unwrap().unwrap();
    Corrida { log, replicas, recibidas, retirados: retirados.load(Ordering::SeqCst) }
}
