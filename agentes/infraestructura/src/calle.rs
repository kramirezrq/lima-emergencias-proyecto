//! Una calle del mapa: su peso base (que nunca cambia), sus recargos y su cierre vigente.
use lima_contratos::mapa::Arista;
use lima_contratos::{AristaId, Emisor};

/// Por qué una calle cuesta más que su peso base. Cada causa guarda su propio factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CausaDePeso {
    Trafico,
    Inundacion,
}

/// Cierre vigente de una calle.
#[derive(Debug, Clone, PartialEq)]
pub struct Cierre {
    /// `None` si el mapa ya la traía cerrada (no hubo `OrdenCierre`).
    pub emisor: Option<Emisor>,
    pub motivo: String,
    /// Instante de simulación en que se reabre sola; `None` es un cierre indefinido.
    pub vence_s: Option<f64>,
}

/// Peso de una arista del `StableGraph`. Cerrar no la borra: solo le pone un `Cierre`.
#[derive(Debug, Clone, PartialEq)]
pub struct Calle {
    id: AristaId,
    largo_m: f64,
    base_s: f64,
    trafico: f64,
    inundacion: f64,
    cierre: Option<Cierre>,
}

impl Calle {
    pub fn nueva(arista: &Arista) -> Self {
        let de_origen = Cierre { emisor: None, motivo: "cerrada en el mapa".into(), vence_s: None };
        Self {
            id: arista.id,
            largo_m: arista.largo_m,
            base_s: arista.costo_s(),
            trafico: 1.0,
            inundacion: 1.0,
            cierre: (!arista.abierta).then_some(de_origen),
        }
    }

    pub fn id(&self) -> AristaId {
        self.id
    }

    pub fn largo_m(&self) -> f64 {
        self.largo_m
    }

    /// Tiempo de recorrido original, en segundos. Ninguna operación lo modifica.
    pub fn peso_base_s(&self) -> f64 {
        self.base_s
    }

    /// Tiempo de recorrido vigente: la base por el recargo de tráfico y por el de inundación.
    pub fn peso_s(&self) -> f64 {
        self.base_s * self.trafico * self.inundacion
    }

    pub fn factor(&self, causa: CausaDePeso) -> f64 {
        match causa {
            CausaDePeso::Trafico => self.trafico,
            CausaDePeso::Inundacion => self.inundacion,
        }
    }

    pub(crate) fn fijar_factor(&mut self, causa: CausaDePeso, factor: f64) {
        match causa {
            CausaDePeso::Trafico => self.trafico = factor,
            CausaDePeso::Inundacion => self.inundacion = factor,
        }
    }

    pub fn cierre(&self) -> Option<&Cierre> {
        self.cierre.as_ref()
    }

    pub fn esta_cerrada(&self) -> bool {
        self.cierre.is_some()
    }

    pub(crate) fn cierre_mut(&mut self) -> &mut Option<Cierre> {
        &mut self.cierre
    }
}
