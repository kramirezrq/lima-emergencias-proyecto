#![allow(dead_code)]
mod sonda;
use agente_bomberos::{Bomberos, EstadoFlota};
use agente_consenso::Consenso;
use agente_despachador::Despachador;
use lima_contratos::*;
use lima_simulador::{ComandanteSimulado, Escenario, Simulador};
pub use sonda::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};
#[derive(Clone)]
pub struct Caso {
    pub momento_averia: f64,
    pub unidades: usize,
    pub e7: bool,
    pub aprobar: bool,
    pub averia: bool,
    pub api: bool,
    pub duplicar: bool,
    pub invertir: bool,
}
impl Default for Caso {
    fn default() -> Self {
        Self {
            momento_averia: 20.0,
            unidades: 3,
            e7: true,
            aprobar: true,
            averia: true,
            api: false,
            duplicar: false,
            invertir: false,
        }
    }
}
pub fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap()
}
pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap()
}
pub fn escenario() -> Escenario {
    serde_json::from_str(include_str!("../../escenarios/averia_reasigna.json")).unwrap()
}
pub struct Instrumento {
    pub actores: Vec<Box<dyn Agente + Send>>,
    pub entradas: Vec<Mensaje>,
    pub unidad: Arc<Mutex<Bomberos>>,
    pub ordenes: Arc<AtomicUsize>,
}
fn escenario_configurado(c: &Caso) -> Escenario {
    let mut esc = escenario();
    for m in &mut esc.entradas {
        if matches!(m.evento, Evento::UnidadAveriada { .. }) {
            m.t = c.momento_averia;
        }
    }
    esc.unidades.truncate(c.unidades);
    esc.entradas.retain(|m| !matches!(m.evento, Evento::UnidadAveriada { .. }) || (c.averia && !c.api));
    if c.duplicar && c.averia && !c.api {
        let mut m = esc.entradas.last().unwrap().clone();
        m.t = c.momento_averia + 1.0;
        esc.entradas.push(m);
    }
    assert!(esc
        .entradas
        .iter()
        .all(|m| matches!(m.evento, Evento::IncidenteReportado { .. } | Evento::UnidadAveriada { .. })));
    esc
}
pub fn construir(c: &Caso) -> Instrumento {
    let esc = escenario_configurado(c);
    let incidentes = esc
        .entradas
        .iter()
        .filter_map(|m| {
            if let Evento::IncidenteReportado { incidente } = &m.evento {
                Some(incidente.clone())
            } else {
                None
            }
        })
        .collect();
    let miembros = Bomberos::flota_disponible(esc.unidades.clone(), incidentes).unwrap();
    let mut actores: Vec<Box<dyn Agente + Send>> =
        vec![Box::new(Despachador::nuevo(esc.unidades.clone()).unwrap())];
    let (mut unidad, ordenes) = (None, Arc::new(AtomicUsize::new(0)));
    for a in miembros {
        let falla = if c.averia && c.api && a.unidad_id().is_some_and(|u| u.0 == "BOM-000") {
            Some(c.momento_averia)
        } else {
            None
        };
        let real = Arc::new(Mutex::new(a));
        if unidad.is_none() {
            unidad = Some(real.clone());
        }
        actores.push(Box::new(Vista { real, falla, ordenes: ordenes.clone() }));
    }
    if c.e7 {
        actores.push(Box::new(Consenso::nuevo(5, 42).con_flota(esc.unidades)));
    }
    if c.aprobar {
        actores.push(Box::new(ComandanteSimulado));
    }
    if c.invertir {
        actores.reverse();
    }
    Instrumento { actores, entradas: esc.entradas, unidad: unidad.unwrap(), ordenes }
}
pub struct Resultado {
    pub log: Vec<Mensaje>,
    pub estado: EstadoFlota,
    pub ordenes: usize,
}
pub fn simular(c: Caso) -> Resultado {
    let (m, d) = (mapa(), doctrina());
    let i = construir(&c);
    let mut s = Simulador::nuevo(&m, &d, 1.0, 180.0);
    for a in i.actores {
        s.registrar(a);
    }
    for m in i.entradas {
        s.inyectar(m);
    }
    let log = s.ejecutar().unwrap();
    let estado = i.unidad.lock().unwrap().estado_flota().unwrap();
    Resultado { log, estado, ordenes: i.ordenes.load(Ordering::SeqCst) }
}
pub fn validar_reemplazo(r: &Resultado) {
    validar_reemplazo_desde(r, 20.0);
}
pub fn validar_reemplazo_desde(r: &Resultado, desde: f64) {
    let nuevas: Vec<_> = r
        .log
        .iter()
        .filter(|m| m.origen == "consenso" && matches!(m.evento, Evento::UnidadAsignada { .. }))
        .collect();
    assert_eq!(nuevas.len(), 1);
    assert!(matches!(&nuevas[0].evento,Evento::UnidadAsignada{unidad,..}if unidad.0=="BOM-002"));
    assert!(
        !r.log
            .iter()
            .any(|m| m.t >= desde && matches!(&m.evento,Evento::UnidadEn{unidad,..}if unidad.0=="BOM-000")),
        "la unidad averiada sigue publicando GPS"
    );
    assert!(r.log.iter().any(|m|m.t>=desde&&matches!(&m.evento,Evento::UnidadEn{unidad,nodo:NodoId(2),restante_m:0.0}if unidad.0=="BOM-002")),"el reemplazo real no llega");
    assert_eq!(r.estado.indisponibles, vec![UnidadId::nuevo("BOM-000")]);
    assert!(r.log.iter().filter(|m| matches!(m.evento, Evento::Deficit { .. })).count() <= 1);
}
