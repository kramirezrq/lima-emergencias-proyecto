//! Ejecutar: cargo run -p agente-bomberos --example demo_rutas
use agente_bomberos::PlanificadorBomberos;
use lima_contratos::{
    mapa::{Arista, Nodo},
    puertos::PlanificadorDeRuta,
    AristaId, MapaDeLima, NodoId,
};

fn mapa_ejemplo() -> MapaDeLima {
    let coords = [(0.0, 0.0), (0.0, 0.001), (0.001, 0.0), (0.001, 0.001)];
    MapaDeLima {
        nodos: coords
            .iter()
            .enumerate()
            .map(|(i, &(lat, lon))| Nodo { id: NodoId(i as u32), lat, lon, nombre: format!("N{i}") })
            .collect(),
        aristas: [(0, 1, 100.0), (1, 3, 100.0), (0, 2, 150.0), (2, 3, 200.0)]
            .iter()
            .enumerate()
            .map(|(i, &(u, v, largo_m))| Arista {
                id: AristaId(i as u32),
                u: NodoId(u),
                v: NodoId(v),
                largo_m,
                vel_kmh: 36.0,
                abierta: true,
            })
            .collect(),
        zonas: vec![],
        clinicas: vec![],
    }
}

fn mostrar(nombre: &str, mapa: &MapaDeLima) {
    print!("{nombre}: ");
    match PlanificadorBomberos.ruta(mapa, NodoId(0), NodoId(3)) {
        Some(ruta) => println!("ruta {:?}, costo {:.1} s", ruta.nodos, ruta.costo_s),
        None => println!("destino inalcanzable (None)"),
    }
}

fn main() {
    let mut mapa = mapa_ejemplo();
    mostrar("Calles abiertas", &mapa);
    mapa.aristas[1].abierta = false;
    mostrar("Cierre de calle 1--3", &mapa);
    mapa.aristas[3].abierta = false;
    mostrar("Ambos accesos cerrados (excepción Bomberos)", &mapa);
    mapa.aristas.retain(|a| a.u != NodoId(3) && a.v != NodoId(3));
    mostrar("Destino sin aristas físicas", &mapa);
}
