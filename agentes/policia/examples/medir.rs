//! Mediciones para el informe de E3: A* propio contra Dijkstra en el mapa real de Surco.
//!
//! ```text
//! cargo run --release -p agente-policia --example medir
//! ```
use agente_policia::{buscar, ruta_minima, GrafoDeCalles, Transito};
use lima_contratos::{MapaDeLima, NodoId};
use std::time::Instant;

const PARES: usize = 1000;

/// Generador congruencial con semilla fija: las mismas consultas en cada corrida.
struct Azar(u64);
impl Azar {
    fn hasta(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

struct Medida {
    expandidos: usize,
    micros: f64,
    con_ruta: usize,
    costo_s: f64,
}

fn medir(grafo: &GrafoDeCalles, transito: &Transito, pares: &[(NodoId, NodoId)], escala: f64) -> Medida {
    let inicio = Instant::now();
    let (mut expandidos, mut con_ruta, mut costo_s) = (0, 0, 0.0);
    for &(de, a) in pares {
        if let Ok(r) = buscar(grafo, |t| transito.costo_policial(t), escala, de, a) {
            expandidos += r.expandidos;
            con_ruta += 1;
            costo_s += r.ruta.costo_s;
        }
    }
    Medida { expandidos, micros: inicio.elapsed().as_secs_f64() * 1e6 / pares.len() as f64, con_ruta, costo_s }
}

fn main() {
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_surco.json")).expect("mapa de Surco");
    let inicio = Instant::now();
    let grafo = GrafoDeCalles::desde_mapa(&mapa);
    let armado_ms = inicio.elapsed().as_secs_f64() * 1e3;
    println!("Mapa: {} nodos, {} aristas. Grafo armado en {armado_ms:.2} ms.", mapa.nodos.len(), mapa.aristas.len());
    println!("Escala de la heurística: {:.5} s por metro de línea recta.", grafo.escala_s_por_m());

    let mut azar = Azar(2026);
    let nodo = |azar: &mut Azar| mapa.nodos[azar.hasta(mapa.nodos.len())].id;
    let pares: Vec<(NodoId, NodoId)> = (0..PARES).map(|_| (nodo(&mut azar), nodo(&mut azar))).collect();

    for cerradas in [0usize, 331, 662] {
        let mut transito = Transito::default();
        while (0..mapa.aristas.len()).filter(|&i| transito.esta_cerrada(mapa.aristas[i].id)).count() < cerradas {
            transito.cerrar(mapa.aristas[azar.hasta(mapa.aristas.len())].id);
        }
        let a_estrella = medir(&grafo, &transito, &pares, grafo.escala_s_por_m());
        let dijkstra = medir(&grafo, &transito, &pares, 0.0);
        assert_eq!(a_estrella.con_ruta, dijkstra.con_ruta);
        assert!((a_estrella.costo_s - dijkstra.costo_s).abs() <= 1e-6 * dijkstra.costo_s.max(1.0), "costos distintos");
        let usa_cerrada =
            pares.iter().filter_map(|&(de, a)| ruta_minima(&grafo, |t| transito.costo_policial(t), de, a).ok());
        let rutas_con_cerrada = usa_cerrada.filter(|r| r.pasos.iter().any(|p| transito.esta_cerrada(p.arista))).count();
        let n = PARES as f64;
        println!(
            "\n{cerradas} calles cerradas ({:.0} %), {PARES} consultas:",
            100.0 * cerradas as f64 / mapa.aristas.len() as f64
        );
        println!(
            "  con ruta: {} · inalcanzables: {} · rutas con calle cerrada: {rutas_con_cerrada}",
            a_estrella.con_ruta,
            PARES - a_estrella.con_ruta
        );
        println!(
            "  A*:       {:>7.0} nodos expandidos por consulta, {:>7.1} µs por consulta",
            a_estrella.expandidos as f64 / n,
            a_estrella.micros
        );
        println!(
            "  Dijkstra: {:>7.0} nodos expandidos por consulta, {:>7.1} µs por consulta",
            dijkstra.expandidos as f64 / n,
            dijkstra.micros
        );
        println!(
            "  A* expande {:.1} % menos nodos; el costo total de las rutas es idéntico.",
            100.0 * (1.0 - a_estrella.expandidos as f64 / dijkstra.expandidos as f64)
        );
    }
}
