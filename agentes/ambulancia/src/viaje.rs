use lima_contratos::{MapaDeLima, NodoId, Ruta};

/// Conserva los tramos elegidos para no recalcularlos por un cierre.
pub struct Viaje {
    tramos: Vec<(NodoId, f64, f64)>, // llegada, metros, segundos
    inicio_s: f64,
}
impl Viaje {
    pub fn nuevo(mapa: &MapaDeLima, ruta: &Ruta, inicio_s: f64) -> Option<Self> {
        let mut tramos = Vec::new();
        for par in ruta.nodos.windows(2) {
            // Si hay calles paralelas, usamos la de menor tiempo, igual que A*.
            let calle = mapa
                .aristas
                .iter()
                .filter(|c| (c.u == par[0] && c.v == par[1]) || (c.v == par[0] && c.u == par[1]))
                .min_by(|a, b| a.costo_s().total_cmp(&b.costo_s()))?;
            tramos.push((par[1], calle.largo_m, calle.costo_s()));
        }
        Some(Self { tramos, inicio_s })
    }
    pub fn posicion(&self, ahora_s: f64, origen: NodoId) -> (NodoId, f64) {
        let mut segundos = (ahora_s - self.inicio_s).max(0.0);
        let mut nodo = origen;
        let mut restante: f64 = self.tramos.iter().map(|t| t.1).sum();
        for &(llegada, metros, duracion) in &self.tramos {
            if segundos < duracion {
                restante -= metros * segundos / duracion;
                break;
            }
            segundos -= duracion;
            restante -= metros;
            nodo = llegada;
        }
        if segundos >= 0.0 && nodo == self.tramos.last().map(|t| t.0).unwrap_or(origen) {
            restante = 0.0;
        }
        (nodo, restante.max(0.0))
    }
}
