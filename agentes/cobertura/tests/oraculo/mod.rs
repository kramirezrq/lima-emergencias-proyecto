use lima_contratos::MapaDeLima;
use petgraph::{algo::dijkstra, graph::UnGraph};

/// Oráculo independiente: petgraph para tiempos y enumeración exhaustiva de familias.
pub fn conjuntos(mapa: &MapaDeLima, tmax_s: f64) -> Vec<u32> {
    assert!(mapa.zonas.len() <= 15 && mapa.nodos.len() <= 15);
    let mut grafo = UnGraph::<u32, f64>::new_undirected();
    let nodos: Vec<_> = mapa.nodos.iter().map(|n| grafo.add_node(n.id.0)).collect();
    for a in mapa.aristas.iter().filter(|a| a.abierta) {
        grafo.add_edge(nodos[a.u.0 as usize], nodos[a.v.0 as usize], a.costo_s());
    }
    nodos
        .iter()
        .map(|desde| {
            let distancias = dijkstra(&grafo, *desde, None, |e| *e.weight());
            mapa.zonas.iter().enumerate().fold(0, |mascara, (i, zona)| {
                if distancias.get(&nodos[zona.nodo.0 as usize]).is_some_and(|d| *d <= tmax_s) {
                    mascara | (1 << i)
                } else {
                    mascara
                }
            })
        })
        .collect()
}

pub fn optimo(conjuntos: &[u32], zonas: usize) -> usize {
    assert!(zonas <= 15 && conjuntos.len() <= 15);
    let universo = (1_u32 << zonas) - 1;
    let mut mejor = conjuntos.len() + 1;
    for familia in 0_u32..(1 << conjuntos.len()) {
        let cantidad = familia.count_ones() as usize;
        if cantidad >= mejor {
            continue;
        }
        let union = conjuntos
            .iter()
            .enumerate()
            .filter(|(i, _)| familia & (1 << i) != 0)
            .fold(0, |acumulado, (_, conjunto)| acumulado | conjunto);
        if union == universo {
            mejor = cantidad;
        }
    }
    mejor
}
