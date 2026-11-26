use crate::{
    grafo::{GrafoDistrital, Tramo},
    ErrorDeSerenazgo,
};
use lima_contratos::{NodoId, Ruta};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap},
};

#[derive(Debug, Clone, Copy)]
struct Candidato {
    nodo: u32,
    g: f64,
    f: f64,
}

impl PartialEq for Candidato {
    fn eq(&self, other: &Self) -> bool {
        self.nodo == other.nodo
            && self.g.total_cmp(&other.g) == Ordering::Equal
            && self.f.total_cmp(&other.f) == Ordering::Equal
    }
}
impl Eq for Candidato {}
impl PartialOrd for Candidato {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Candidato {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .total_cmp(&self.f)
            .then_with(|| other.g.total_cmp(&self.g))
            .then_with(|| other.nodo.cmp(&self.nodo))
    }
}

pub(crate) fn buscar(
    grafo: &GrafoDistrital,
    de: NodoId,
    a: NodoId,
) -> Result<Option<(Ruta, Vec<Tramo>)>, ErrorDeSerenazgo> {
    let mut cola = BinaryHeap::from([Candidato { nodo: de.0, g: 0.0, f: grafo.heuristica(de.0, a.0) }]);
    let mut costos = BTreeMap::from([(de.0, 0.0)]);
    let mut padres = BTreeMap::new();
    while let Some(actual) = cola.pop() {
        if costos.get(&actual.nodo).is_some_and(|g| actual.g > *g) {
            continue;
        }
        if actual.nodo == a.0 {
            return reconstruir(de, a, actual.g, &padres).map(Some);
        }
        for tramo in grafo.vecinos.get(&actual.nodo).into_iter().flatten() {
            let nuevo = actual.g + tramo.costo_s;
            if !nuevo.is_finite() {
                return Err(ErrorDeSerenazgo::CostoAcumuladoInvalido);
            }
            if costos.get(&tramo.a.0).is_some_and(|g| nuevo >= *g) {
                continue;
            }
            costos.insert(tramo.a.0, nuevo);
            padres.insert(tramo.a.0, tramo.clone());
            cola.push(Candidato { nodo: tramo.a.0, g: nuevo, f: nuevo + grafo.heuristica(tramo.a.0, a.0) });
        }
    }
    Ok(None)
}

fn reconstruir(
    de: NodoId,
    a: NodoId,
    costo_s: f64,
    padres: &BTreeMap<u32, Tramo>,
) -> Result<(Ruta, Vec<Tramo>), ErrorDeSerenazgo> {
    let mut nodo = a;
    let mut tramos = Vec::new();
    while nodo != de {
        let Some(tramo) = padres.get(&nodo.0) else {
            return Err(ErrorDeSerenazgo::CadenaInconsistente);
        };
        if tramos.len() >= padres.len() {
            return Err(ErrorDeSerenazgo::CadenaInconsistente);
        }
        nodo = tramo.de;
        tramos.push(tramo.clone());
    }
    tramos.reverse();
    let mut nodos = vec![de];
    nodos.extend(tramos.iter().map(|t| t.a));
    Ok((Ruta { nodos, costo_s }, tramos))
}
