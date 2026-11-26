//! A* propio. El costo g y la heurística h se expresan en segundos.
//! El agente no usa `petgraph`: lee `MapaDeLima` y arma sus propias listas de vecinos.
use lima_contratos::mapa::Nodo;
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{MapaDeLima, NodoId, Ruta};
use std::collections::HashMap;

pub struct AEstrella;

/// Calles como lista de vecinos: por cada nodo, (vecino, segundos de recorrido).
struct Calles {
    vecinos: Vec<Vec<(usize, f64)>>,
    velocidad_max_ms: f64,
    escala: f64,
}

fn distancia(a: &Nodo, b: &Nodo) -> f64 {
    let lat = (b.lat - a.lat).to_radians();
    let lon = (b.lon - a.lon).to_radians();
    let h = (lat / 2.0).sin().powi(2)
        + a.lat.to_radians().cos() * b.lat.to_radians().cos() * (lon / 2.0).sin().powi(2);
    6_371_000.0 * 2.0 * h.clamp(0.0, 1.0).sqrt().asin()
}

impl Calles {
    /// `None` si una calle es inválida o apunta a un nodo que no existe.
    fn desde(mapa: &MapaDeLima, indices: &HashMap<NodoId, usize>) -> Option<Self> {
        let mut vecinos = vec![Vec::new(); mapa.nodos.len()];
        let mut velocidad_max_ms: f64 = 0.0;
        let mut escala: f64 = 1.0;
        for calle in &mapa.aristas {
            // Las ambulancias también pueden recorrer calles cerradas.
            if !calle.largo_m.is_finite() || calle.largo_m < 0.0 {
                return None;
            }
            if !calle.vel_kmh.is_finite() || calle.vel_kmh <= 0.0 {
                return None;
            }
            let (&u, &v) = (indices.get(&calle.u)?, indices.get(&calle.v)?);
            vecinos[u].push((v, calle.costo_s()));
            vecinos[v].push((u, calle.costo_s()));
            velocidad_max_ms = velocidad_max_ms.max(calle.vel_kmh / 3.6);
            let directa = distancia(&mapa.nodos[u], &mapa.nodos[v]);
            // Protege la admisibilidad si un mapa sintético tiene largos menores
            // que la distancia geográfica entre sus extremos.
            if directa > 0.0 {
                escala = escala.min(calle.largo_m / directa);
            }
        }
        Some(Self {
            vecinos,
            velocidad_max_ms,
            escala,
        })
    }
}

/// Recorre `anterior` hacia atrás desde `fin` hasta `inicio`.
fn camino(anterior: &[Option<usize>], inicio: usize, fin: usize) -> Option<Vec<usize>> {
    let mut nodos = vec![fin];
    let mut cursor = fin;
    while cursor != inicio {
        cursor = anterior[cursor]?;
        nodos.push(cursor);
    }
    nodos.reverse();
    Some(nodos)
}

/// A* sobre posiciones del vector de nodos. Devuelve el camino y su costo en segundos.
fn buscar(
    calles: &Calles,
    mapa: &MapaDeLima,
    inicio: usize,
    fin: usize,
) -> Option<(Vec<usize>, f64)> {
    let h = |i: usize| {
        distancia(&mapa.nodos[i], &mapa.nodos[fin]) * calles.escala
            / calles.velocidad_max_ms.max(1.0)
    };
    let mut costo = vec![f64::INFINITY; calles.vecinos.len()];
    let mut anterior: Vec<Option<usize>> = vec![None; calles.vecinos.len()];
    let mut abiertos = vec![inicio];
    costo[inicio] = 0.0;
    while !abiertos.is_empty() {
        // Una búsqueda lineal facilita explicar A*. Complejidad O(V² + E).
        let posicion = (0..abiertos.len()).min_by(|&i, &j| {
            (costo[abiertos[i]] + h(abiertos[i])).total_cmp(&(costo[abiertos[j]] + h(abiertos[j])))
        })?;
        let actual = abiertos.swap_remove(posicion);
        if actual == fin {
            return Some((camino(&anterior, inicio, fin)?, costo[fin]));
        }
        for &(vecino, peso) in &calles.vecinos[actual] {
            let candidato = costo[actual] + peso;
            if candidato >= costo[vecino] {
                continue;
            }
            costo[vecino] = candidato;
            anterior[vecino] = Some(actual);
            if !abiertos.contains(&vecino) {
                abiertos.push(vecino);
            }
        }
    }
    None
}

impl PlanificadorDeRuta for AEstrella {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        let indices: HashMap<_, _> = mapa
            .nodos
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id, i))
            .collect();
        let (&inicio, &fin) = (indices.get(&de)?, indices.get(&a)?);
        let calles = Calles::desde(mapa, &indices)?;
        let (indices_ruta, costo_s) = buscar(&calles, mapa, inicio, fin)?;
        let nodos = indices_ruta.into_iter().map(|i| mapa.nodos[i].id).collect();
        Some(Ruta { nodos, costo_s })
    }
}
