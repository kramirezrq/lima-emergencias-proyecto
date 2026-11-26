//! Tiempos de viaje desde cada clínica (Dijkstra propio con `BinaryHeap` de `std`).
//! Se usan todas las aristas, también las cerradas: la ambulancia está exceptuada de los
//! cierres (documento de E1). Peso de cada arista: `costo_s()`.
use lima_contratos::{ClinicaId, MapaDeLima, NodoId};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

/// Segundos desde el nodo de cada clínica hasta cada nodo del mapa.
#[derive(Debug, Clone, Default)]
pub struct MatrizDeTiempos {
    desde: BTreeMap<ClinicaId, HashMap<NodoId, f64>>,
}

impl MatrizDeTiempos {
    /// Corre un Dijkstra por clínica (con 4 clínicas son 4 corridas, una sola vez).
    pub fn calcular(mapa: &MapaDeLima, clinicas: &[(ClinicaId, NodoId)]) -> Self {
        let vecinos = vecinos(mapa);
        let desde = clinicas.iter().map(|(id, nodo)| (id.clone(), dijkstra(&vecinos, *nodo))).collect();
        Self { desde }
    }

    /// Tiempo de la clínica `de` al nodo; infinito si no hay camino o no se conoce.
    pub fn hasta_nodo(&self, de: &ClinicaId, nodo: NodoId) -> f64 {
        self.desde.get(de).and_then(|d| d.get(&nodo)).copied().unwrap_or(f64::INFINITY)
    }
}

/// Lista de vecinos no dirigida.
fn vecinos(mapa: &MapaDeLima) -> HashMap<NodoId, Vec<(NodoId, f64)>> {
    let mut v: HashMap<NodoId, Vec<(NodoId, f64)>> = HashMap::new();
    for a in &mapa.aristas {
        let costo = a.costo_s();
        v.entry(a.u).or_default().push((a.v, costo));
        v.entry(a.v).or_default().push((a.u, costo));
    }
    v
}

/// Elemento de la cola de prioridad: el de menor costo sale primero.
#[derive(PartialEq)]
struct Pendiente {
    costo: f64,
    nodo: NodoId,
}

impl Eq for Pendiente {}

impl Ord for Pendiente {
    fn cmp(&self, otro: &Self) -> Ordering {
        // al revés: BinaryHeap es de máximos y queremos el mínimo
        otro.costo.total_cmp(&self.costo).then_with(|| otro.nodo.cmp(&self.nodo))
    }
}

impl PartialOrd for Pendiente {
    fn partial_cmp(&self, otro: &Self) -> Option<Ordering> {
        Some(self.cmp(otro))
    }
}

fn dijkstra(vecinos: &HashMap<NodoId, Vec<(NodoId, f64)>>, origen: NodoId) -> HashMap<NodoId, f64> {
    let mut mejor: HashMap<NodoId, f64> = HashMap::from([(origen, 0.0)]);
    let mut cola = BinaryHeap::from([Pendiente { costo: 0.0, nodo: origen }]);
    while let Some(Pendiente { costo, nodo }) = cola.pop() {
        if costo > mejor.get(&nodo).copied().unwrap_or(f64::INFINITY) {
            continue; // ya encontramos un camino mejor a este nodo
        }
        for (siguiente, paso) in vecinos.get(&nodo).into_iter().flatten() {
            let nuevo = costo + paso;
            if nuevo < mejor.get(siguiente).copied().unwrap_or(f64::INFINITY) {
                mejor.insert(*siguiente, nuevo);
                cola.push(Pendiente { costo: nuevo, nodo: *siguiente });
            }
        }
    }
    mejor
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mapa() -> MapaDeLima {
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap()
    }

    #[test]
    fn de_una_clinica_a_su_nodo_es_cero() {
        let m = mapa();
        let c: Vec<_> = m.clinicas.iter().map(|c| (c.id.clone(), c.nodo)).collect();
        let t = MatrizDeTiempos::calcular(&m, &c);
        for (id, nodo) in &c {
            assert_eq!(t.hasta_nodo(id, *nodo), 0.0);
        }
    }

    #[test]
    fn es_simetrica_entre_clinicas() {
        let m = mapa();
        let c: Vec<_> = m.clinicas.iter().map(|c| (c.id.clone(), c.nodo)).collect();
        let t = MatrizDeTiempos::calcular(&m, &c);
        let (a, b) = (&c[0], &c[1]);
        assert!((t.hasta_nodo(&a.0, b.1) - t.hasta_nodo(&b.0, a.1)).abs() < 1e-9);
        assert!(t.hasta_nodo(&a.0, b.1).is_finite());
    }

    #[test]
    fn clinica_desconocida_esta_infinitamente_lejos() {
        let t = MatrizDeTiempos::default();
        assert!(t.hasta_nodo(&ClinicaId::nuevo("CLI-99"), NodoId(1)).is_infinite());
    }
}
