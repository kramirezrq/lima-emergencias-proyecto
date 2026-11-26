//! Mapas pequeños hechos a mano para las pruebas.
use lima_contratos::mapa::{Arista, Nodo};
use lima_contratos::{AristaId, MapaDeLima, NodoId};

/// Recta 0-1 y dos caminos de 1 a 3: el atajo (arista 3) y el rodeo por 2. Todo a 10 m/s.
pub fn mapa_con_atajo() -> MapaDeLima {
    let nodo = |id: u32, lat: f64, lon: f64| Nodo { id: NodoId(id), lat, lon, nombre: String::new() };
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
            nodo(2, -12.087, -76.976),
            nodo(3, -12.090, -76.972),
        ],
        aristas: vec![arista(0, 0, 1, 440.0), arista(1, 1, 2, 340.0), arista(2, 2, 3, 560.0), arista(3, 1, 3, 440.0)],
        zonas: Vec::new(),
        clinicas: Vec::new(),
    }
}
