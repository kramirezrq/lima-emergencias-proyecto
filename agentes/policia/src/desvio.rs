//! El punto desde el que una patrulla en marcha puede cambiar de ruta.
use crate::astar::Paso;
use crate::viaje::Viaje;
use lima_contratos::NodoId;

/// Desde dónde y cuándo puede cambiar de ruta una patrulla.
pub(crate) struct Ancla {
    pub nodo: NodoId,
    pub salida_s: f64,
    /// Tramo que ya está recorriendo y debe terminar antes de desviarse: (desde, inicio, paso).
    pub en_curso: Option<(NodoId, f64, Paso)>,
}

impl Ancla {
    pub fn viaje(self, pasos: Vec<Paso>) -> Viaje {
        let Some((desde, inicio_s, paso)) = self.en_curso else { return Viaje::nuevo(self.nodo, self.salida_s, pasos) };
        Viaje::nuevo(desde, inicio_s, std::iter::once(paso).chain(pasos).collect())
    }
}
