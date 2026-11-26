use crate::{ErrorDeCobertura, Sector};
use lima_contratos::{MapaDeLima, NodoId};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap},
};

#[derive(Debug, Clone, Copy)]
struct Distancia {
    nodo: u32,
    segundos: f64,
}
impl PartialEq for Distancia {
    fn eq(&self, otra: &Self) -> bool {
        self.cmp(otra) == Ordering::Equal
    }
}
impl Eq for Distancia {}
impl PartialOrd for Distancia {
    fn partial_cmp(&self, otra: &Self) -> Option<Ordering> {
        Some(self.cmp(otra))
    }
}
impl Ord for Distancia {
    fn cmp(&self, otra: &Self) -> Ordering {
        otra.segundos.total_cmp(&self.segundos).then_with(|| otra.nodo.cmp(&self.nodo))
    }
}

pub(crate) struct RedVial {
    vecinos: BTreeMap<u32, Vec<(u32, f64)>>,
}

impl RedVial {
    pub fn construir(
        mapa: &MapaDeLima,
        sector: &Sector,
        cambios: &BTreeMap<u32, bool>,
    ) -> Result<Self, ErrorDeCobertura> {
        let mut vecinos: BTreeMap<_, Vec<_>> = sector.nodos.iter().map(|n| (*n, Vec::new())).collect();
        for arista in &mapa.aristas {
            if !sector.contiene(arista.u)
                || !sector.contiene(arista.v)
                || !cambios.get(&arista.id.0).copied().unwrap_or(arista.abierta)
            {
                continue;
            }
            let costo = arista.costo_s();
            if !arista.largo_m.is_finite()
                || arista.largo_m < 0.0
                || !arista.vel_kmh.is_finite()
                || arista.vel_kmh <= 0.0
                || !costo.is_finite()
                || costo < 0.0
            {
                return Err(ErrorDeCobertura::CostoInvalido(arista.id.0));
            }
            for (de, hasta) in [(arista.u.0, arista.v.0), (arista.v.0, arista.u.0)] {
                if let Some(salidas) = vecinos.get_mut(&de) {
                    salidas.push((hasta, costo));
                }
            }
        }
        for vecinos in vecinos.values_mut() {
            vecinos.sort_by_key(|(id, _)| *id);
        }
        Ok(Self { vecinos })
    }

    pub fn costos(&self, origen: NodoId) -> BTreeMap<u32, f64> {
        if !self.vecinos.contains_key(&origen.0) {
            return BTreeMap::new();
        }
        let mut costos = BTreeMap::from([(origen.0, 0.0)]);
        let mut cola = BinaryHeap::from([Distancia { nodo: origen.0, segundos: 0.0 }]);
        while let Some(actual) = cola.pop() {
            if costos.get(&actual.nodo).is_some_and(|c| actual.segundos > *c) {
                continue;
            }
            for (vecino, peso) in self.vecinos.get(&actual.nodo).into_iter().flatten() {
                let nuevo = actual.segundos + peso;
                if !nuevo.is_finite() || costos.get(vecino).is_some_and(|c| nuevo >= *c) {
                    continue;
                }
                costos.insert(*vecino, nuevo);
                cola.push(Distancia { nodo: *vecino, segundos: nuevo });
            }
        }
        costos
    }
}
