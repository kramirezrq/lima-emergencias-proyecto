#![allow(dead_code)]
use agente_cobertura::{PlanificadorCobertura, Sector};
use lima_contratos::{
    mapa::{Arista, Nodo, Zona},
    *,
};

pub fn mapa(n: u32) -> MapaDeLima {
    let nodos = (0..n)
        .map(|id| Nodo { id: NodoId(id), lat: f64::from(id), lon: 0.0, nombre: format!("Cruce {id}") })
        .collect();
    let aristas = (1..n).map(|id| arista(id, id - 1, id, 100.0)).collect();
    let zonas =
        (0..n).map(|id| Zona { id: ZonaId(id), nodo: NodoId(id), distrito: "Surco".into() }).collect();
    MapaDeLima { nodos, aristas, zonas, clinicas: vec![] }
}

pub fn arista(id: u32, de: u32, a: u32, largo_m: f64) -> Arista {
    Arista { id: AristaId(id), u: NodoId(de), v: NodoId(a), largo_m, vel_kmh: 36.0, abierta: true }
}

pub fn sector(n: u32) -> Sector {
    Sector::nuevo("Surco", (0..n).map(NodoId)).unwrap()
}
pub fn planificador(mapa: &MapaDeLima) -> PlanificadorCobertura {
    PlanificadorCobertura::nuevo(mapa.clone(), vec![sector(mapa.nodos.len() as u32)]).unwrap()
}
pub fn flota(n: u32) -> Vec<Unidad> {
    (0..n)
        .map(|id| Unidad {
            id: UnidadId::nuevo(&format!("SER-{id:02}")),
            tipo: TipoUnidad::Serenazgo,
            nodo: NodoId(0),
            distrito: "Surco".into(),
            tipo_ambulancia: None,
        })
        .collect()
}
pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap()
}
pub fn mensaje(evento: Evento) -> Mensaje {
    Mensaje { t: 0.0, origen: "prueba".into(), evento }
}
pub fn gps(nodo: u32, restante_m: f64) -> Mensaje {
    mensaje(Evento::UnidadEn { unidad: UnidadId::nuevo("SER-00"), nodo: NodoId(nodo), restante_m })
}
