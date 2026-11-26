//! Conversión de referencia de `MapaDeLima` a `petgraph`.
//!
//! Las aristas se tratan como no dirigidas (el JSON no trae sentido) y solo entran las abiertas.
//! El peso de cada arista es su `costo_s()`.

use lima_contratos::{MapaDeLima, NodoId, Ruta};
use petgraph::algo::astar;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ErrorDeRuta {
    #[error("el nodo {0} no existe en el mapa")]
    NodoInexistente(u32),
    #[error("no hay camino entre {0} y {1}")]
    SinCamino(u32, u32),
}

pub struct GrafoDeLima {
    grafo: UnGraph<NodoId, f64>,
    indices: HashMap<NodoId, NodeIndex>,
}

impl GrafoDeLima {
    pub fn desde_mapa(mapa: &MapaDeLima) -> Self {
        let mut grafo = UnGraph::new_undirected();
        let indices: HashMap<NodoId, NodeIndex> =
            mapa.nodos.iter().map(|n| (n.id, grafo.add_node(n.id))).collect();
        for a in mapa.aristas.iter().filter(|a| a.abierta) {
            grafo.add_edge(indices[&a.u], indices[&a.v], a.costo_s());
        }
        Self { grafo, indices }
    }

    /// Ruta más rápida según `petgraph::algo::astar` con heurística cero (Dijkstra).
    pub fn ruta(&self, origen: NodoId, destino: NodoId) -> Result<Ruta, ErrorDeRuta> {
        let busca = |n: NodoId| self.indices.get(&n).copied().ok_or(ErrorDeRuta::NodoInexistente(n.0));
        let (i, f) = (busca(origen)?, busca(destino)?);
        let (costo_s, camino) = astar(&self.grafo, i, |n| n == f, |e| *e.weight(), |_| 0.0)
            .ok_or(ErrorDeRuta::SinCamino(origen.0, destino.0))?;
        let nodos = camino.into_iter().map(|n| self.grafo[n]).collect();
        Ok(Ruta { nodos, costo_s })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mapa() -> MapaDeLima {
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap()
    }

    #[test]
    fn la_ruta_va_de_esan_al_jockey_plaza() {
        let ruta = GrafoDeLima::desde_mapa(&mapa()).ruta(NodoId(0), NodoId(3)).unwrap();
        assert_eq!(ruta.nodos.first(), Some(&NodoId(0)));
        assert_eq!(ruta.nodos.last(), Some(&NodoId(3)));
        assert!(ruta.costo_s > 0.0);
    }

    #[test]
    fn cerrar_una_calle_no_acorta_la_ruta() {
        let mut m = mapa();
        let antes = GrafoDeLima::desde_mapa(&m).ruta(NodoId(0), NodoId(3)).unwrap();
        for a in m.aristas.iter_mut().filter(|a| antes.nodos.contains(&a.u) && antes.nodos.contains(&a.v)) {
            a.abierta = false;
        }
        match GrafoDeLima::desde_mapa(&m).ruta(NodoId(0), NodoId(3)) {
            Ok(despues) => assert!(despues.costo_s >= antes.costo_s),
            Err(e) => assert_eq!(e, ErrorDeRuta::SinCamino(0, 3)),
        }
    }

    #[test]
    fn un_nodo_aislado_no_tiene_camino() {
        let mut m = mapa();
        m.aristas.iter_mut().for_each(|a| a.abierta = false);
        let e = GrafoDeLima::desde_mapa(&m).ruta(NodoId(0), NodoId(3)).unwrap_err();
        assert_eq!(e, ErrorDeRuta::SinCamino(0, 3));
    }

    #[test]
    fn un_nodo_inexistente_es_un_error_tipado() {
        let e = GrafoDeLima::desde_mapa(&mapa()).ruta(NodoId(0), NodoId(999)).unwrap_err();
        assert_eq!(e, ErrorDeRuta::NodoInexistente(999));
    }

    #[test]
    fn el_mapa_real_conecta_zonas_y_clinicas() {
        let m = MapaDeLima::desde_json(include_str!("../../../datos/mapa_surco.json")).unwrap();
        let grafo = GrafoDeLima::desde_mapa(&m);
        for z in &m.zonas {
            for c in &m.clinicas {
                let ruta = grafo.ruta(z.nodo, c.nodo).unwrap();
                assert!(ruta.costo_s < 3600.0, "{} a {}", z.distrito, c.nombre);
            }
        }
    }
}
