use crate::ErrorBomberos;
use lima_contratos::{MapaDeLima, NodoId, Ruta};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Posicion {
    pub nodo: NodoId,
    pub restante_m: f64,
}
struct Tramo {
    hasta: NodoId,
    metros: f64,
    segundos: f64,
}
pub(crate) struct Viaje {
    origen: NodoId,
    inicio_s: f64,
    tramos: Vec<Tramo>,
}

impl Viaje {
    pub fn nuevo(mapa: &MapaDeLima, ruta: &Ruta, inicio_s: f64) -> Result<Self, ErrorBomberos> {
        let origen = ruta.nodos.first().copied().ok_or(ErrorBomberos::RutaInvalida)?;
        if !inicio_s.is_finite() || inicio_s < 0.0 || !ruta.costo_s.is_finite() {
            return Err(ErrorBomberos::RutaInvalida);
        }
        let mut tramos = Vec::new();
        for par in ruta.nodos.windows(2) {
            let arista = mapa
                .aristas
                .iter()
                .filter(|a| (a.u == par[0] && a.v == par[1]) || (a.v == par[0] && a.u == par[1]))
                .min_by(|a, b| a.costo_s().total_cmp(&b.costo_s()))
                .ok_or(ErrorBomberos::RutaInvalida)?;
            tramos.push(Tramo { hasta: par[1], metros: arista.largo_m, segundos: arista.costo_s() });
        }
        let total: f64 = tramos.iter().map(|t| t.segundos).sum();
        if (total - ruta.costo_s).abs() > 1e-7 * total.abs().max(1.0) {
            return Err(ErrorBomberos::RutaInvalida);
        }
        Ok(Self { origen, inicio_s, tramos })
    }

    pub fn posicion(&self, ahora_s: f64) -> Result<Posicion, ErrorBomberos> {
        if !ahora_s.is_finite() || ahora_s < self.inicio_s {
            return Err(ErrorBomberos::RutaInvalida);
        }
        let mut tiempo = ahora_s - self.inicio_s;
        let mut nodo = self.origen;
        let mut restante: f64 = self.tramos.iter().map(|t| t.metros).sum();
        for tramo in &self.tramos {
            if tiempo < tramo.segundos {
                restante -= tramo.metros * tiempo / tramo.segundos;
                return Ok(Posicion { nodo, restante_m: restante.max(0.0) });
            }
            tiempo -= tramo.segundos;
            restante -= tramo.metros;
            nodo = tramo.hasta;
        }
        Ok(Posicion { nodo, restante_m: 0.0 })
    }
}
