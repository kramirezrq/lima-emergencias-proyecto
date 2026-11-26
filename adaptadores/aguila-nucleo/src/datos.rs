//! Datos del Hito 0 incluidos en el binario: así el instalador de Windows no depende de rutas.

use lima_contratos::{Doctrina, ErrorDeContrato, MapaDeLima};

const DOCTRINA: &str = include_str!("../../../datos/doctrina.json");
const MAPA_SURCO: &str = include_str!("../../../datos/mapa_surco.json");
const MAPA_EJEMPLO: &str = include_str!("../../../datos/mapa_ejemplo.json");

/// Doctrina y mapas validados al cargar.
pub struct Datos {
    pub doctrina: Doctrina,
    /// Mapa real de Surco y vecinos: fondo de calles y validación de rutas.
    pub mapa_surco: MapaDeLima,
    /// Mapa sobre el que corren los escenarios dorados (como en `simulador/tests`).
    pub mapa_escenarios: MapaDeLima,
}

impl Datos {
    pub fn incluidos() -> Result<Self, ErrorDeContrato> {
        Ok(Self {
            doctrina: Doctrina::desde_json(DOCTRINA)?,
            mapa_surco: MapaDeLima::desde_json(MAPA_SURCO)?,
            mapa_escenarios: MapaDeLima::desde_json(MAPA_EJEMPLO)?,
        })
    }
}
