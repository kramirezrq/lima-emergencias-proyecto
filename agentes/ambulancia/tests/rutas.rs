use agente_ambulancia::AEstrella;
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{MapaDeLima, NodoId};
use petgraph::{algo::astar, graph::UnGraph};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    #[test]
    fn coincide_con_oraculo(pesos in prop::collection::vec(1u32..1000, 24),
        inicio in 0usize..16, fin in 0usize..16) {
        let mut mapa = MapaDeLima::desde_json(
            include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        let mut grafo = UnGraph::<(), f64>::new_undirected();
        let indices: Vec<_> = mapa.nodos.iter().map(|_| grafo.add_node(())).collect();
        for (i, calle) in mapa.aristas.iter_mut().enumerate() {
            calle.largo_m = pesos[i % pesos.len()] as f64;
            calle.abierta = i % 2 == 0; // El oráculo aplica la misma excepción de E1.
            grafo.add_edge(indices[calle.u.0 as usize], indices[calle.v.0 as usize], calle.costo_s());
        }
        let inicio = inicio % mapa.nodos.len();
        let fin = fin % mapa.nodos.len();
        let propia = AEstrella.ruta(&mapa, NodoId(inicio as u32), NodoId(fin as u32)).unwrap();
        let (costo, _) = astar(&grafo, indices[inicio], |n| n == indices[fin],
            |e| *e.weight(), |_| 0.0).unwrap();
        prop_assert!((propia.costo_s - costo).abs() < 1e-8);
    }
}
#[test]
fn destino_inexistente_y_desconectado() {
    let mut mapa =
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    assert!(AEstrella.ruta(&mapa, NodoId(0), NodoId(999)).is_none());
    mapa.aristas.clear();
    assert!(AEstrella.ruta(&mapa, NodoId(0), NodoId(1)).is_none());
    assert_eq!(
        AEstrella.ruta(&mapa, NodoId(0), NodoId(0)).unwrap().costo_s,
        0.0
    );
}
