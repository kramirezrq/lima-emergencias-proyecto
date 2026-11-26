//! Edmonds–Karp: BFS sobre capacidades residuales, sin librerías de grafos.
use std::collections::VecDeque;

pub(crate) fn maximo(
    capacidad: &[Vec<u32>],
    fuente: usize,
    destino: usize,
) -> (u32, Vec<Vec<u32>>) {
    let mut residual = capacidad.to_vec();
    let mut total = 0;
    while let Some(padres) = camino(&residual, fuente, destino) {
        let mut aumento = u32::MAX;
        let mut v = destino;
        while v != fuente {
            let u = padres[v];
            aumento = aumento.min(residual[u][v]);
            v = u;
        }
        v = destino;
        while v != fuente {
            let u = padres[v];
            residual[u][v] -= aumento;
            residual[v][u] += aumento;
            v = u;
        }
        total += aumento;
    }
    (total, residual)
}

fn camino(red: &[Vec<u32>], fuente: usize, destino: usize) -> Option<Vec<usize>> {
    let mut padres = vec![usize::MAX; red.len()];
    let mut cola = VecDeque::from([fuente]);
    padres[fuente] = fuente;
    while let Some(u) = cola.pop_front() {
        for v in 0..red.len() {
            if red[u][v] == 0 || padres[v] != usize::MAX {
                continue;
            }
            padres[v] = u;
            if v == destino {
                return Some(padres);
            }
            cola.push_back(v);
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use petgraph::{algo::ford_fulkerson, graph::DiGraph};

    #[test]
    fn coincide_con_oraculo_en_mil_redes_con_semilla() {
        let mut semilla = 20261122u64;
        for _ in 0..1000 {
            let mut red = vec![vec![0; 9]; 9];
            let mut grafo = DiGraph::<(), u32>::new();
            let nodos: Vec<_> = (0..9).map(|_| grafo.add_node(())).collect();
            for (u, fila) in red.iter_mut().enumerate() {
                for (v, valor) in fila.iter_mut().enumerate().skip(u + 1) {
                    semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1);
                    *valor = ((semilla >> 32) % 5) as u32;
                    if *valor > 0 {
                        grafo.add_edge(nodos[u], nodos[v], *valor);
                    }
                }
            }
            assert_eq!(
                maximo(&red, 0, 8).0,
                ford_fulkerson(&grafo, nodos[0], nodos[8]).0
            );
        }
    }

    #[test]
    fn camino_residual_rectifica_una_asignacion_previa() {
        let mut r = vec![vec![0; 6]; 6];
        for (u, v) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 3), (3, 5), (4, 5)] {
            r[u][v] = 1;
        }
        assert_eq!(maximo(&r, 0, 5).0, 2);
    }
}
