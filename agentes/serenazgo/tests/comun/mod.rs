#![allow(dead_code)]
use agente_serenazgo::{Serenazgo, Territorio};
use lima_contratos::{
    mapa::{Arista, Nodo, Zona},
    *,
};

pub fn mapa() -> MapaDeLima {
    let nodos = (0..11)
        .map(|id| Nodo {
            id: NodoId(id),
            lat: f64::from(id),
            lon: f64::from(id % 3),
            nombre: format!("Nodo {id}"),
        })
        .collect();
    let mut aristas: Vec<_> = (0..9).map(|id| arista(id, id, id + 1, 100.0)).collect();
    aristas.extend([
        arista(20, 0, 4, 250.0),
        arista(21, 3, 8, 300.0),
        arista(22, 0, 10, 1.0),
        arista(23, 10, 9, 1.0),
    ]);
    MapaDeLima {
        nodos,
        aristas,
        zonas: vec![Zona { id: ZonaId(0), nodo: NodoId(0), distrito: "Distrito de prueba".into() }],
        clinicas: Vec::new(),
    }
}

pub fn arista(id: u32, u: u32, v: u32, largo_m: f64) -> Arista {
    Arista { id: AristaId(id), u: NodoId(u), v: NodoId(v), largo_m, vel_kmh: 36.0, abierta: true }
}

pub fn territorio() -> Territorio {
    Territorio::nuevo("Distrito de prueba", (0..10).map(NodoId)).expect("territorio sintético")
}

pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).expect("doctrina del curso")
}

pub fn unidad(id: &str, nodo: u32) -> Unidad {
    Unidad {
        id: UnidadId::nuevo(id),
        nodo: NodoId(nodo),
        tipo: TipoUnidad::Serenazgo,
        distrito: "Distrito de prueba".into(),
        tipo_ambulancia: None,
    }
}

pub fn agente() -> Serenazgo {
    Serenazgo::con_flota(territorio(), vec![unidad("SER-1", 0)])
}

pub fn incidente(id: &str, nodo: u32) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id),
        tipo: Tipo::Rina,
        nodo: NodoId(nodo),
        distrito: "Distrito de prueba".into(),
        gravedad: 2,
        nivel_emergencia: 1,
        codigo_incendio: None,
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    }
}

pub fn mensaje(t: f64, evento: Evento) -> Mensaje {
    Mensaje { t, origen: "prueba".into(), evento }
}

pub fn reporte(id: &str, nodo: u32) -> Mensaje {
    mensaje(0.0, Evento::IncidenteReportado { incidente: incidente(id, nodo) })
}

pub fn orden(t: f64, id: &str) -> Mensaje {
    mensaje(
        t,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-1"),
            incidente: IncidenteId::nuevo(id),
            plan_id: None,
            destino: None,
            tipo_ambulancia: None,
        },
    )
}
