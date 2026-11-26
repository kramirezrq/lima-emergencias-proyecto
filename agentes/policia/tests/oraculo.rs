//! El A* propio contra el oráculo `petgraph::algo::astar` en el mapa real de Surco.
mod comun;
use agente_policia::{buscar, ruta_minima, ErrorDeRuta, GrafoDeCalles, Transito};
use comun::{mapa, mapa_surco};
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{AristaId, MapaDeLima, NodoId};
use petgraph::algo::astar;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::HashMap;

/// Generador congruencial fijo: los mismos pares en cada corrida, sin depender de `rand`.
struct Azar(u64);
impl Azar {
    fn hasta(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

struct Oraculo {
    grafo: UnGraph<NodoId, f64>,
    indices: HashMap<NodoId, NodeIndex>,
}

impl Oraculo {
    fn nuevo(mapa: &MapaDeLima, transito: &Transito) -> Self {
        let mut grafo = UnGraph::new_undirected();
        let indices: HashMap<NodoId, NodeIndex> = mapa.nodos.iter().map(|n| (n.id, grafo.add_node(n.id))).collect();
        for a in mapa.aristas.iter().filter(|a| a.abierta && !transito.esta_cerrada(a.id)) {
            grafo.add_edge(indices[&a.u], indices[&a.v], a.costo_s() * transito.factor(a.id));
        }
        Self { grafo, indices }
    }

    fn costo(&self, de: NodoId, a: NodoId) -> Option<f64> {
        let meta = self.indices[&a];
        astar(&self.grafo, self.indices[&de], |n| n == meta, |e| *e.weight(), |_| 0.0).map(|(costo, _)| costo)
    }
}

fn igual(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

/// Compara 100 pares al azar y devuelve cuántos nodos expandieron A* y Dijkstra en total.
fn comparar_100_pares(mapa: &MapaDeLima, transito: &Transito, semilla: u64) -> (usize, usize) {
    let (grafo, oraculo, mut azar) = (GrafoDeCalles::desde_mapa(mapa), Oraculo::nuevo(mapa, transito), Azar(semilla));
    let (mut con_heuristica, mut sin_heuristica) = (0, 0);
    for _ in 0..100 {
        let (de, a) = (mapa.nodos[azar.hasta(mapa.nodos.len())].id, mapa.nodos[azar.hasta(mapa.nodos.len())].id);
        let propio = ruta_minima(&grafo, |t| transito.costo_policial(t), de, a);
        let dijkstra = buscar(&grafo, |t| transito.costo_policial(t), 0.0, de, a);
        match (propio, dijkstra, oraculo.costo(de, a)) {
            (Ok(p), Ok(d), Some(esperado)) => {
                assert!(igual(p.ruta.costo_s, esperado), "{de:?} a {a:?}: {} contra {esperado}", p.ruta.costo_s);
                assert!(igual(d.ruta.costo_s, esperado));
                assert!(p.pasos.iter().all(|paso| !transito.esta_cerrada(paso.arista)), "usa una calle cerrada");
                assert!(igual(p.pasos.iter().map(|x| x.costo_s).sum(), esperado), "los pasos no suman el costo");
                assert!(p.expandidos <= d.expandidos, "la heurística no debe expandir más que Dijkstra");
                con_heuristica += p.expandidos;
                sin_heuristica += d.expandidos;
            }
            (Err(ErrorDeRuta::SinCamino(..)), Err(ErrorDeRuta::SinCamino(..)), None) => {}
            otro => panic!("{de:?} a {a:?}: no coincide con el oráculo: {otro:?}"),
        }
    }
    (con_heuristica, sin_heuristica)
}

#[test]
fn mismo_costo_que_el_oraculo_en_100_pares_del_mapa_real() {
    let (con, sin) = comparar_100_pares(&mapa_surco(), &Transito::default(), 2026);
    assert!(con < sin, "A* ({con}) debería expandir menos nodos que Dijkstra ({sin})");
}

#[test]
fn mismo_costo_que_el_oraculo_con_calles_cerradas_y_recargos() {
    let mapa = mapa_surco();
    let (mut transito, mut azar) = (Transito::default(), Azar(7));
    for _ in 0..600 {
        transito.cerrar(mapa.aristas[azar.hasta(mapa.aristas.len())].id);
    }
    for _ in 0..600 {
        let factor = 1.0 + azar.hasta(40) as f64 / 10.0;
        transito.ajustar(mapa.aristas[azar.hasta(mapa.aristas.len())].id, factor).unwrap();
    }
    comparar_100_pares(&mapa, &transito, 99);
}

#[test]
fn el_puerto_planificador_de_ruta_devuelve_la_ruta_o_none() {
    let (mapa, mut transito) = (mapa(), Transito::default());
    let directa = transito.ruta(&mapa, NodoId(9), NodoId(11)).expect("hay camino");
    assert_eq!(directa.nodos, vec![NodoId(9), NodoId(10), NodoId(11)]);
    assert!(igual(directa.costo_s, 760.0 / (40.0 / 3.6)));
    transito.cerrar(AristaId(8));
    transito.cerrar(AristaId(16));
    assert_eq!(transito.ruta(&mapa, NodoId(9), NodoId(11)), None, "las dos calles del hospital están cerradas");
    assert_eq!(transito.ruta(&mapa, NodoId(9), NodoId(999)), None, "nodo inexistente");
}

#[test]
fn casos_borde_del_a_estrella() {
    let mut mapa = mapa();
    let grafo = GrafoDeCalles::desde_mapa(&mapa);
    let libre = Transito::default();
    let en_sitio = ruta_minima(&grafo, |t| libre.costo_policial(t), NodoId(4), NodoId(4)).unwrap();
    assert_eq!((en_sitio.ruta.nodos, en_sitio.ruta.costo_s, en_sitio.pasos.len()), (vec![NodoId(4)], 0.0, 0));
    let inexistente = ruta_minima(&grafo, |t| libre.costo_policial(t), NodoId(4), NodoId(404));
    assert_eq!(inexistente, Err(ErrorDeRuta::NodoInexistente(404)));
    // Una calle que el mapa ya trae cerrada no se usa hasta que un evento la reabre.
    mapa.aristas[7].abierta = false;
    mapa.aristas[8].vel_kmh = 0.0; // costo infinito: la arista no entra al grafo
    let grafo = GrafoDeCalles::desde_mapa(&mapa);
    let mut transito = Transito::default();
    let rodeo = ruta_minima(&grafo, |t| transito.costo_policial(t), NodoId(9), NodoId(10)).unwrap();
    assert!(rodeo.pasos.iter().all(|p| p.arista != AristaId(7)) && rodeo.pasos.len() == 3);
    assert!(transito.reabrir(AristaId(7)));
    let directa = ruta_minima(&grafo, |t| transito.costo_policial(t), NodoId(9), NodoId(10)).unwrap();
    assert_eq!(directa.pasos.iter().map(|p| p.arista).collect::<Vec<_>>(), vec![AristaId(7)]);
    let al_hospital = ruta_minima(&grafo, |t| transito.costo_policial(t), NodoId(10), NodoId(11)).unwrap();
    assert!(al_hospital.pasos.iter().all(|p| p.arista != AristaId(8)), "la arista de velocidad 0 no existe");
}
