//! Ayudas compartidas por las pruebas de integración de Infraestructura.
#![allow(dead_code)]
use agente_infraestructura::{exceptuada, Calle, Infraestructura, RedVial};
use lima_contratos::mapa::{Arista, Nodo};
use lima_contratos::{Agente, AristaId, Contexto, Doctrina, Emisor, Evento, MapaDeLima, Mensaje, NodoId};
use lima_contratos::{Ruta, TipoUnidad};
use petgraph::algo::astar;
use petgraph::visit::EdgeFiltered;

pub fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).expect("mapa de ejemplo")
}

pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).expect("doctrina")
}

/// Triángulo 0-1-2 y un callejón: al nodo 3 solo se llega por la arista 3 (2-3).
pub fn mapa_con_callejon() -> MapaDeLima {
    let nodo = |id: u32, lat: f64, lon: f64| Nodo { id: NodoId(id), lat, lon, nombre: format!("N{id}") };
    let arista = |id: u32, u: u32, v: u32, largo_m: f64| Arista {
        id: AristaId(id),
        u: NodoId(u),
        v: NodoId(v),
        largo_m,
        vel_kmh: 36.0,
        abierta: true,
    };
    MapaDeLima {
        nodos: vec![
            nodo(0, -12.090, -76.980),
            nodo(1, -12.090, -76.976),
            nodo(2, -12.087, -76.978),
            nodo(3, -12.084, -76.978),
        ],
        aristas: vec![arista(0, 0, 1, 440.0), arista(1, 1, 2, 400.0), arista(2, 0, 2, 400.0), arista(3, 2, 3, 340.0)],
        zonas: Vec::new(),
        clinicas: Vec::new(),
    }
}

pub fn orden(arista: u32, duracion_s: Option<f64>, emisor: Emisor) -> Evento {
    Evento::OrdenCierre { arista: AristaId(arista), motivo: "prueba".into(), duracion_s, emisor }
}

/// Banco de pruebas a mano: le pasa mensajes y ticks al agente, sin simulador.
pub struct Banco {
    pub mapa: MapaDeLima,
    pub doctrina: Doctrina,
    pub agente: Infraestructura,
}

impl Banco {
    pub fn nuevo(mapa: MapaDeLima) -> Self {
        Self { mapa, doctrina: doctrina(), agente: Infraestructura::default() }
    }

    pub fn enviar(&mut self, t: f64, evento: Evento) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.manejar(&Mensaje { t, origen: "prueba".into(), evento }, &ctx)
    }

    pub fn tick(&mut self, t: f64) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.al_tick(&ctx)
    }

    pub fn cerradas(&self) -> Vec<u32> {
        self.agente.red().map(|r| r.cerradas().iter().map(|a| a.0).collect()).unwrap_or_default()
    }
}

/// Oráculo: ruta más rápida para ese tipo de unidad con los pesos vigentes, o `None` si no hay
/// camino. Usa `petgraph::algo::astar` con heurística cero, solo en pruebas (regla del curso).
pub fn ruta_para(red: &RedVial, tipo: TipoUnidad, de: NodoId, a: NodoId) -> Option<Ruta> {
    let (inicio, meta) = (red.indice_de(de)?, red.indice_de(a)?);
    let grafo = red.grafo();
    let pasa = |c: &Calle| exceptuada(tipo) || !c.esta_cerrada();
    let transitables = EdgeFiltered::from_fn(grafo, |e| pasa(e.weight()));
    let (costo_s, camino) = astar(&transitables, inicio, |n| n == meta, |e| e.weight().peso_s(), |_| 0.0)?;
    Some(Ruta { nodos: camino.into_iter().map(|n| grafo[n]).collect(), costo_s })
}
