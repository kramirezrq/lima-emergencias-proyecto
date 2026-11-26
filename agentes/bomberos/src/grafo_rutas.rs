use crate::ErrorBomberos;
use lima_contratos::{mapa::Nodo, MapaDeLima, NodoId};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct GrafoBomberos<'a> {
    posiciones: BTreeMap<NodoId, &'a Nodo>,
    pub vecinos: BTreeMap<NodoId, Vec<(NodoId, f64)>>,
    escala: f64,
}

impl<'a> GrafoBomberos<'a> {
    pub fn nuevo(mapa: &'a MapaDeLima) -> Result<Self, ErrorBomberos> {
        let posiciones: BTreeMap<_, _> = mapa.nodos.iter().map(|n| (n.id, n)).collect();
        if posiciones.len() != mapa.nodos.len() {
            return Err(ErrorBomberos::Mapa("nodo repetido".into()));
        }
        let mut grafo = Self { posiciones, vecinos: BTreeMap::new(), escala: f64::INFINITY };
        let mut ids = BTreeSet::new();
        // Excepción del profesor: no se filtra por abierta, tampoco al calibrar h.
        for a in &mapa.aristas {
            if !ids.insert(a.id) {
                return Err(ErrorBomberos::Mapa("arista repetida".into()));
            }
            let peso = a.costo_s();
            if !a.largo_m.is_finite()
                || a.largo_m < 0.0
                || !a.vel_kmh.is_finite()
                || a.vel_kmh <= 0.0
                || !peso.is_finite()
                || peso < 0.0
            {
                return Err(ErrorBomberos::CostoInvalido(a.id.0));
            }
            let metros = distancia_geo_m(grafo.nodo(a.u)?, grafo.nodo(a.v)?);
            if !metros.is_finite() {
                grafo.escala = 0.0;
            } else if metros > 0.0 {
                grafo.escala = grafo.escala.min(peso / metros);
            }
            grafo.vecinos.entry(a.u).or_default().push((a.v, peso));
            grafo.vecinos.entry(a.v).or_default().push((a.u, peso));
        }
        if !grafo.escala.is_finite() {
            grafo.escala = 0.0;
        }
        for vecinos in grafo.vecinos.values_mut() {
            vecinos.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
        }
        Ok(grafo)
    }

    pub fn nodo(&self, id: NodoId) -> Result<&Nodo, ErrorBomberos> {
        self.posiciones.get(&id).copied().ok_or(ErrorBomberos::NodoInexistente(id.0))
    }

    pub fn heuristica(&self, de: NodoId, a: NodoId) -> f64 {
        let (Ok(de), Ok(a)) = (self.nodo(de), self.nodo(a)) else {
            return 0.0;
        };
        let h = self.escala * distancia_geo_m(de, a);
        if h.is_finite() {
            h
        } else {
            0.0
        }
    }
}

fn distancia_geo_m(a: &Nodo, b: &Nodo) -> f64 {
    let (lat1, lat2) = (a.lat.to_radians(), b.lat.to_radians());
    let dlat = lat2 - lat1;
    let dlon = (b.lon - a.lon).to_radians();
    let seno = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * 6_371_000.0 * seno.clamp(0.0, 1.0).sqrt().asin()
}
