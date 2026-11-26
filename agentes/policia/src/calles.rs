//! Grafo de calles de Policía: lista de adyacencia armada una sola vez desde `MapaDeLima`.
//! Las aristas son no dirigidas (el mapa no trae sentido) y su costo base es `costo_s()`.
use lima_contratos::{AristaId, MapaDeLima, NodoId};
use std::collections::HashMap;

/// Una calle vista desde uno de sus extremos.
#[derive(Debug, Clone, PartialEq)]
pub struct Tramo {
    /// Índice interno del nodo al que lleva.
    pub hacia: usize,
    pub arista: AristaId,
    /// Costo base en segundos: nunca cambia; los recargos los lleva `Transito`.
    pub costo_s: f64,
    pub largo_m: f64,
    pub cerrada_en_mapa: bool,
}

pub struct GrafoDeCalles {
    ids: Vec<NodoId>,
    indices: HashMap<NodoId, usize>,
    coords: Vec<(f64, f64)>,
    vecinos: Vec<Vec<Tramo>>,
    escala_s_por_m: f64,
}

/// Distancia en metros sobre la esfera entre dos puntos (lat, lon) en grados (haversine).
pub fn distancia_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    const RADIO_M: f64 = 6_371_000.0;
    let (fa, fb) = (a.0.to_radians(), b.0.to_radians());
    let (dfi, dlam) = (fb - fa, (b.1 - a.1).to_radians());
    let x = (dfi / 2.0).sin().powi(2) + fa.cos() * fb.cos() * (dlam / 2.0).sin().powi(2);
    2.0 * RADIO_M * x.clamp(0.0, 1.0).sqrt().asin()
}

impl GrafoDeCalles {
    /// Arma el grafo en O(V + E). Una arista con costo no finito o negativo, o con un extremo
    /// que no existe, no entra: no se puede recorrer.
    pub fn desde_mapa(mapa: &MapaDeLima) -> Self {
        let ids: Vec<NodoId> = mapa.nodos.iter().map(|n| n.id).collect();
        let indices: HashMap<NodoId, usize> = ids.iter().enumerate().map(|(i, &n)| (n, i)).collect();
        let coords: Vec<(f64, f64)> = mapa.nodos.iter().map(|n| (n.lat, n.lon)).collect();
        let mut vecinos = vec![Vec::new(); ids.len()];
        let mut escala = f64::INFINITY;
        for a in &mapa.aristas {
            let (Some(&u), Some(&v)) = (indices.get(&a.u), indices.get(&a.v)) else { continue };
            let costo_s = a.costo_s();
            if !costo_s.is_finite() || costo_s < 0.0 {
                continue;
            }
            let recta_m = distancia_m(coords[u], coords[v]);
            if recta_m > 0.0 {
                escala = escala.min(costo_s / recta_m);
            }
            let tramo = |hacia| Tramo { hacia, arista: a.id, costo_s, largo_m: a.largo_m, cerrada_en_mapa: !a.abierta };
            vecinos[u].push(tramo(v));
            vecinos[v].push(tramo(u));
        }
        // Un margen mínimo evita que el redondeo de punto flotante sobreestime por un ULP.
        let escala_s_por_m = if escala.is_finite() { escala * (1.0 - 1e-12) } else { 0.0 };
        Self { ids, indices, coords, vecinos, escala_s_por_m }
    }

    pub fn indice(&self, nodo: NodoId) -> Option<usize> {
        self.indices.get(&nodo).copied()
    }

    pub fn nodo(&self, indice: usize) -> NodoId {
        self.ids[indice]
    }

    pub fn nodos(&self) -> usize {
        self.ids.len()
    }

    pub fn vecinos(&self, indice: usize) -> &[Tramo] {
        &self.vecinos[indice]
    }

    /// Distancia en línea recta, en metros, entre dos nodos por su índice interno.
    pub fn recta_m(&self, a: usize, b: usize) -> f64 {
        distancia_m(self.coords[a], self.coords[b])
    }

    /// Segundos por metro de línea recta que ninguna calle mejora: el mínimo de
    /// `costo_s / recta_m` sobre todas las aristas. Con esta escala, `h(n) = escala · recta(n, meta)`
    /// nunca sobreestima (admisible) y cumple `h(u) − h(v) ≤ costo(u, v)` (consistente).
    pub fn escala_s_por_m(&self) -> f64 {
        self.escala_s_por_m
    }
}
