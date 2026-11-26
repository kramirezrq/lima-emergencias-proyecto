use crate::{ErrorDeSerenazgo, Territorio};
use lima_contratos::{mapa::Arista, AristaId, MapaDeLima, NodoId};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub(crate) struct Tramo {
    pub arista: AristaId,
    pub de: NodoId,
    pub a: NodoId,
    pub largo_m: f64,
    pub costo_s: f64,
}

pub(crate) struct GrafoDistrital {
    pub vecinos: BTreeMap<u32, Vec<Tramo>>,
    coordenadas: BTreeMap<u32, (f64, f64)>,
    escala: f64,
}

impl GrafoDistrital {
    pub fn construir(
        mapa: &MapaDeLima,
        territorio: &Territorio,
        cambios: &BTreeMap<u32, bool>,
    ) -> Result<Self, ErrorDeSerenazgo> {
        territorio.validar(mapa)?;
        let coordenadas: BTreeMap<_, _> = mapa
            .nodos
            .iter()
            .filter(|n| territorio.contiene(n.id))
            .map(|n| (n.id.0, (n.lat, n.lon)))
            .collect();
        let vecinos = coordenadas.keys().map(|id| (*id, Vec::new())).collect();
        let mut grafo = Self { vecinos, coordenadas, escala: 0.0 };
        for arista in &mapa.aristas {
            let abierta = cambios.get(&arista.id.0).copied().unwrap_or(arista.abierta);
            if abierta && territorio.contiene(arista.u) && territorio.contiene(arista.v) {
                grafo.agregar(arista)?;
            }
        }
        for tramos in grafo.vecinos.values_mut() {
            tramos.sort_by_key(|t| (t.a.0, t.arista.0));
        }
        grafo.calibrar();
        Ok(grafo)
    }

    fn agregar(&mut self, a: &Arista) -> Result<(), ErrorDeSerenazgo> {
        let costo = a.costo_s();
        if !a.largo_m.is_finite()
            || a.largo_m < 0.0
            || !a.vel_kmh.is_finite()
            || a.vel_kmh <= 0.0
            || !costo.is_finite()
            || costo < 0.0
        {
            return Err(ErrorDeSerenazgo::CostoInvalido(a.id.0));
        }
        for (de, hasta) in [(a.u, a.v), (a.v, a.u)] {
            let Some(salidas) = self.vecinos.get_mut(&de.0) else {
                return Err(ErrorDeSerenazgo::NodoInexistente(de.0));
            };
            salidas.push(Tramo { arista: a.id, de, a: hasta, largo_m: a.largo_m, costo_s: costo });
        }
        Ok(())
    }

    fn distancia(&self, a: u32, b: u32) -> f64 {
        let (Some((x, y)), Some((u, v))) = (self.coordenadas.get(&a), self.coordenadas.get(&b)) else {
            return 0.0;
        };
        (x - u).hypot(y - v)
    }

    fn calibrar(&mut self) {
        if self.coordenadas.values().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return;
        }
        let mut escala = f64::INFINITY;
        for tramo in self.vecinos.values().flatten() {
            let d = self.distancia(tramo.de.0, tramo.a.0);
            if !d.is_finite() {
                return;
            }
            if d > 0.0 {
                escala = escala.min(tramo.costo_s / d);
            }
        }
        if escala.is_finite() {
            self.escala = escala;
        }
    }

    pub fn heuristica(&self, de: u32, a: u32) -> f64 {
        let h = self.escala * self.distancia(de, a);
        if h.is_finite() {
            h
        } else {
            0.0
        }
    }
}
