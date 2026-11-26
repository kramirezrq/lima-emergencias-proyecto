use crate::{grafo_rutas::GrafoBomberos, ErrorBomberos};
use lima_contratos::{NodoId, Ruta};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap},
};

#[derive(Debug, Clone, Copy)]
struct Candidato {
    nodo: NodoId,
    g: f64,
    f: f64,
}
impl Ord for Candidato {
    fn cmp(&self, otro: &Self) -> Ordering {
        otro.f
            .total_cmp(&self.f)
            .then_with(|| otro.g.total_cmp(&self.g))
            .then_with(|| otro.nodo.cmp(&self.nodo))
    }
}
impl PartialOrd for Candidato {
    fn partial_cmp(&self, otro: &Self) -> Option<Ordering> {
        Some(self.cmp(otro))
    }
}
impl PartialEq for Candidato {
    fn eq(&self, otro: &Self) -> bool {
        self.cmp(otro) == Ordering::Equal
    }
}
impl Eq for Candidato {}

pub(crate) fn buscar(grafo: &GrafoBomberos, de: NodoId, a: NodoId) -> Result<Option<Ruta>, ErrorBomberos> {
    grafo.nodo(de)?;
    grafo.nodo(a)?;
    let mut mejores = BTreeMap::from([(de, 0.0)]);
    let mut anterior = BTreeMap::new();
    let mut cola = BinaryHeap::from([Candidato { nodo: de, g: 0.0, f: grafo.heuristica(de, a) }]);
    while let Some(actual) = cola.pop() {
        if mejores.get(&actual.nodo).is_some_and(|g| actual.g > *g) {
            continue;
        }
        if actual.nodo == a {
            return reconstruir(de, a, actual.g, &anterior).map(Some);
        }
        for (siguiente, peso) in grafo.vecinos.get(&actual.nodo).into_iter().flatten() {
            let costo = actual.g + peso;
            if !costo.is_finite() || mejores.get(siguiente).is_some_and(|g| costo >= *g) {
                continue;
            }
            mejores.insert(*siguiente, costo);
            anterior.insert(*siguiente, actual.nodo);
            cola.push(Candidato { nodo: *siguiente, g: costo, f: costo + grafo.heuristica(*siguiente, a) });
        }
    }
    Ok(None)
}

fn reconstruir(
    de: NodoId,
    a: NodoId,
    costo_s: f64,
    anterior: &BTreeMap<NodoId, NodoId>,
) -> Result<Ruta, ErrorBomberos> {
    let mut nodos = vec![a];
    let mut actual = a;
    while actual != de {
        if nodos.len() > anterior.len() {
            return Err(ErrorBomberos::RutaInvalida);
        }
        actual = *anterior.get(&actual).ok_or(ErrorBomberos::RutaInvalida)?;
        nodos.push(actual);
    }
    nodos.reverse();
    Ok(Ruta { nodos, costo_s })
}
