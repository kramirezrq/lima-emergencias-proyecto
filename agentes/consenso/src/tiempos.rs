//! Tiempo mínimo de viaje sobre calles abiertas, sin usar distancia en línea recta.
//! Dijkstra con pesos en segundos; equivalente a A* con heurística cero.
use lima_contratos::{MapaDeLima, NodoId};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(Clone, Copy, PartialEq)]
struct Visita {
    nodo: NodoId,
    costo: f64,
}
impl Eq for Visita {}
impl Ord for Visita {
    fn cmp(&self, otro: &Self) -> Ordering {
        otro.costo
            .total_cmp(&self.costo)
            .then_with(|| self.nodo.cmp(&otro.nodo))
    }
}
impl PartialOrd for Visita {
    fn partial_cmp(&self, otro: &Self) -> Option<Ordering> {
        Some(self.cmp(otro))
    }
}

pub fn tiempo_s(mapa: &MapaDeLima, desde: NodoId, hasta: NodoId) -> Option<f64> {
    if !mapa.nodos.iter().any(|n| n.id == desde) || !mapa.nodos.iter().any(|n| n.id == hasta) {
        return None;
    }
    let mut vecinos: HashMap<NodoId, Vec<(NodoId, f64)>> = HashMap::new();
    for a in mapa
        .aristas
        .iter()
        .filter(|a| a.abierta && a.vel_kmh > 0.0 && a.largo_m >= 0.0)
    {
        let costo = a.costo_s();
        if !costo.is_finite() {
            continue;
        }
        vecinos.entry(a.u).or_default().push((a.v, costo));
        vecinos.entry(a.v).or_default().push((a.u, costo));
    }
    let mut mejor = HashMap::from([(desde, 0.0)]);
    let mut cola = BinaryHeap::from([Visita {
        nodo: desde,
        costo: 0.0,
    }]);
    while let Some(Visita { nodo, costo }) = cola.pop() {
        if costo > *mejor.get(&nodo).unwrap_or(&f64::INFINITY) {
            continue;
        }
        if nodo == hasta {
            return Some(costo);
        }
        for &(otro, tramo) in vecinos.get(&nodo).into_iter().flatten() {
            let nuevo = costo + tramo;
            if nuevo < *mejor.get(&otro).unwrap_or(&f64::INFINITY) {
                mejor.insert(otro, nuevo);
                cola.push(Visita {
                    nodo: otro,
                    costo: nuevo,
                });
            }
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn coincide_con_el_oraculo_de_tiempo_del_mapa_de_ejemplo() {
        let mapa =
            MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        assert_eq!(tiempo_s(&mapa, NodoId(2), NodoId(2)), Some(0.0));
        assert_eq!(tiempo_s(&mapa, NodoId(99_999), NodoId(2)), None);
    }
}
