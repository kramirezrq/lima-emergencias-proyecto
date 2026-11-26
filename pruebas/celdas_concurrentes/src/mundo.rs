use lima_adaptadores_canales_tokio::{Configuracion, Ejecutor};
use lima_contratos::*;
use std::sync::Arc;
pub fn mundo() -> (Arc<MapaDeLima>, Arc<Doctrina>) {
    (
        Arc::new(MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap()),
        Arc::new(Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap()),
    )
}
pub fn ejecutor(capacidad: usize, duracion: f64) -> Ejecutor {
    let (m, d) = mundo();
    let mut c = Configuracion::nueva(1.0, duracion);
    c.capacidad_bandeja = capacidad;
    Ejecutor::nuevo(m, d, c)
}
pub fn medico(i: u8) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(&format!("I-{i}")),
        tipo: Tipo::Medico,
        nodo: NodoId(1),
        distrito: "Surco".into(),
        gravedad: 1 + i % 5,
        nivel_emergencia: 1,
        codigo_incendio: None,
        triaje: None,
        heridos: 1,
        demanda: Demanda::new(),
    }
}
