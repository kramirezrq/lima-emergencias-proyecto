use crate::grafo::Tramo;
use lima_contratos::NodoId;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Posicion {
    pub nodo: NodoId,
    pub restante_m: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct Recorrido {
    origen: NodoId,
    inicio_s: f64,
    tramos: Vec<Tramo>,
    ultimo: Option<Posicion>,
    ultimo_t: f64,
}

impl Recorrido {
    pub fn nuevo(origen: NodoId, inicio_s: f64, tramos: Vec<Tramo>) -> Self {
        Self { origen, inicio_s, tramos, ultimo: None, ultimo_t: inicio_s }
    }

    pub fn terminado(&self) -> bool {
        self.ultimo.is_some_and(|p| p.restante_m == 0.0)
    }

    pub fn avanzar(&mut self, ahora_s: f64) -> Option<Posicion> {
        if !ahora_s.is_finite() || ahora_s < self.ultimo_t {
            return None;
        }
        self.ultimo_t = ahora_s;
        let mut elapsed = (ahora_s - self.inicio_s).max(0.0);
        let mut nodo = self.origen;
        let mut restante_m: f64 = self.tramos.iter().map(|t| t.largo_m).sum();
        let mut llegada = true;
        for tramo in &self.tramos {
            if elapsed >= tramo.costo_s {
                elapsed -= tramo.costo_s;
                restante_m -= tramo.largo_m;
                nodo = tramo.a;
            } else {
                llegada = false;
                restante_m -= tramo.largo_m * (elapsed / tramo.costo_s);
                break;
            }
        }
        if llegada {
            restante_m = 0.0;
        }
        let posicion = Posicion { nodo, restante_m: restante_m.max(0.0) };
        if self.ultimo == Some(posicion) {
            return None;
        }
        self.ultimo = Some(posicion);
        Some(posicion)
    }
}
