use lima_contratos::{Doctrina, Evento, Incidente, MapaDeLima, Mensaje, Tipo};

pub fn datos() -> (Doctrina, MapaDeLima) {
    let doctrina = Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap();
    let mapa = MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap();
    (doctrina, mapa)
}

pub fn reporte(id: &str, t: f64, gravedad: u8) -> Mensaje {
    Mensaje {
        t,
        origen: "admision-prueba".into(),
        evento: Evento::IncidenteReportado {
            incidente: Incidente {
                id: lima_contratos::IncidenteId::nuevo(id),
                tipo: Tipo::Medico,
                nodo: lima_contratos::NodoId(1),
                distrito: "Surco".into(),
                gravedad,
                nivel_emergencia: 1,
                codigo_incendio: None,
                triaje: None,
                heridos: 0,
                demanda: Default::default(),
            },
        },
    }
}
