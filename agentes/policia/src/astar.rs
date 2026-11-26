//! A* propio de Policía. Función pura: grafo, costo de cada tramo y dos nodos.
use crate::calles::{GrafoDeCalles, Tramo};
use crate::error::ErrorDeRuta;
use lima_contratos::{AristaId, NodoId, Ruta};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Un tramo ya elegido de la ruta: por qué arista se va, a qué nodo se llega y cuánto cuesta.
#[derive(Debug, Clone, PartialEq)]
pub struct Paso {
    pub arista: AristaId,
    pub hasta: NodoId,
    pub largo_m: f64,
    pub costo_s: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recorrido {
    pub ruta: Ruta,
    /// Un paso por cada arista de la ruta, en orden.
    pub pasos: Vec<Paso>,
    /// Nodos expandidos por la búsqueda (para medir cuánto ayuda la heurística).
    pub expandidos: usize,
}

/// Entrada de la lista abierta. El orden va invertido para que `BinaryHeap` saque la menor `f`.
struct Candidato {
    f: f64,
    g: f64,
    nodo: usize,
}

impl PartialEq for Candidato {
    fn eq(&self, otro: &Self) -> bool {
        self.cmp(otro) == Ordering::Equal
    }
}
impl Eq for Candidato {}
impl Ord for Candidato {
    fn cmp(&self, otro: &Self) -> Ordering {
        otro.f.total_cmp(&self.f).then_with(|| otro.nodo.cmp(&self.nodo))
    }
}
impl PartialOrd for Candidato {
    fn partial_cmp(&self, otro: &Self) -> Option<Ordering> {
        Some(self.cmp(otro))
    }
}

/// De dónde se llegó a cada nodo: nodo anterior, tramo usado y su costo.
type Previo = Option<(usize, usize, f64)>;

/// Ruta de menor costo con la heurística del grafo. `costo` devuelve `None` si el tramo no se
/// puede usar (calle cerrada) y, si no, un costo mayor o igual que el costo base del tramo.
pub fn ruta_minima(
    grafo: &GrafoDeCalles,
    costo: impl Fn(&Tramo) -> Option<f64>,
    de: NodoId,
    a: NodoId,
) -> Result<Recorrido, ErrorDeRuta> {
    buscar(grafo, costo, grafo.escala_s_por_m(), de, a)
}

/// A* con `h(n) = escala · recta(n, meta)`. Con `escala = 0` es Dijkstra.
pub fn buscar(
    grafo: &GrafoDeCalles,
    costo: impl Fn(&Tramo) -> Option<f64>,
    escala: f64,
    de: NodoId,
    a: NodoId,
) -> Result<Recorrido, ErrorDeRuta> {
    let indice = |n: NodoId| grafo.indice(n).ok_or(ErrorDeRuta::NodoInexistente(n.0));
    let (inicio, meta) = (indice(de)?, indice(a)?);
    let h = |i: usize| if escala > 0.0 { grafo.recta_m(i, meta) * escala } else { 0.0 };
    let mut g = vec![f64::INFINITY; grafo.nodos()];
    let mut previo: Vec<Previo> = vec![None; grafo.nodos()];
    let mut abiertos = BinaryHeap::new();
    let mut expandidos = 0;
    g[inicio] = 0.0;
    abiertos.push(Candidato { f: h(inicio), g: 0.0, nodo: inicio });

    while let Some(Candidato { g: g_al_entrar, nodo, .. }) = abiertos.pop() {
        if g_al_entrar > g[nodo] {
            continue; // entrada vieja: ya se llegó a este nodo por un camino mejor
        }
        if nodo == meta {
            return Ok(armar(grafo, &previo, inicio, meta, g[meta], expandidos));
        }
        expandidos += 1;
        for (k, tramo) in grafo.vecinos(nodo).iter().enumerate() {
            let Some(c) = costo(tramo).filter(|c| c.is_finite() && *c >= 0.0) else { continue };
            let nuevo = g[nodo] + c;
            if nuevo < g[tramo.hacia] {
                g[tramo.hacia] = nuevo;
                previo[tramo.hacia] = Some((nodo, k, c));
                abiertos.push(Candidato { f: nuevo + h(tramo.hacia), g: nuevo, nodo: tramo.hacia });
            }
        }
    }
    Err(ErrorDeRuta::SinCamino(de.0, a.0))
}

fn armar(
    grafo: &GrafoDeCalles,
    previo: &[Previo],
    inicio: usize,
    meta: usize,
    costo_s: f64,
    expandidos: usize,
) -> Recorrido {
    let mut pasos = Vec::new();
    let mut actual = meta;
    while let Some((anterior, k, costo_s)) = previo[actual].filter(|_| actual != inicio) {
        let tramo = &grafo.vecinos(anterior)[k];
        pasos.push(Paso { arista: tramo.arista, hasta: grafo.nodo(actual), largo_m: tramo.largo_m, costo_s });
        actual = anterior;
    }
    pasos.reverse();
    let nodos = std::iter::once(grafo.nodo(inicio)).chain(pasos.iter().map(|p| p.hasta)).collect();
    Recorrido { ruta: Ruta { nodos, costo_s }, pasos, expandidos }
}
